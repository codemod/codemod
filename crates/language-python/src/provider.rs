//! Main Ruff semantic provider implementation for Python.

use crate::analyzer::{FileScopeAnalyzer, WorkspaceScopeAnalyzer};
use crate::flow_host::PyFlow;
use language_core::{
    filesystem, ByteRange, CallGraphOptions, CallGraphResult, DefinitionKind, DefinitionOptions,
    DefinitionResult, FileReferences, FileSnapshot, FlowOptions, FlowResult, MutationOptions,
    MutationsResult, ProviderMode, ReferencesResult, SemanticProvider, SemanticResult, SymbolKind,
    SymbolLocation,
};
use language_flow::query as flow_query;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use vfs::VfsPath;

/// Inner analyzer type for the provider.
enum AnalyzerKind {
    /// FileScope mode analyzer (single-file analysis)
    FileScope(FileScopeAnalyzer),
    /// WorkspaceScope mode analyzer (workspace-wide analysis)
    WorkspaceScope(WorkspaceScopeAnalyzer),
}

/// Semantic analysis provider for Python using Ruff's ty_ide.
///
/// This provider supports two modes:
/// - **FileScope**: Single-file analysis with no cross-file resolution.
/// - **WorkspaceScope**: Workspace-wide analysis with cross-file support.
///
/// Under the hood, both modes use Ruff's ty_ide crate which provides
/// battle-tested semantic analysis with Salsa-based incremental computation.
///
/// The provider uses a virtual filesystem abstraction, allowing it to work with
/// either real filesystems or in-memory filesystems (useful for testing or
/// environments like pg_ast_grep).
pub struct RuffSemanticProvider {
    /// The analyzer implementation
    analyzer: AnalyzerKind,
    /// Virtual filesystem root for file operations
    fs_root: VfsPath,
    /// Physical root path for converting absolute paths to relative paths.
    /// Only used when fs_root is PhysicalFS.
    physical_root: Option<PathBuf>,
    /// Value flow, mutations, the call graph and annotation types.
    flow: PyFlow,
    /// File texts as they were when the step started.
    snapshot: Arc<FileSnapshot>,
}

impl RuffSemanticProvider {
    /// Create a file-scope provider for single-file analysis.
    ///
    /// This mode is best for:
    /// - Quick dry runs
    /// - High-level analysis
    /// - Single-file transformations
    /// - When cross-file references are not needed
    ///
    /// Uses the real filesystem (PhysicalFS) with the current directory as root.
    pub fn file_scope() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self {
            analyzer: AnalyzerKind::FileScope(FileScopeAnalyzer::new()),
            fs_root: filesystem::physical_path(&cwd),
            physical_root: Some(cwd),
            snapshot: Arc::default(),
            flow: PyFlow::new(None),
        }
    }

    /// Create a file-scope provider with a custom virtual filesystem.
    ///
    /// This is useful for:
    /// - Testing with in-memory filesystems
    /// - Running in environments without real filesystem access (e.g., pg_ast_grep)
    ///
    /// # Arguments
    ///
    /// * `fs_root` - The virtual filesystem root to use for file operations
    pub fn file_scope_with_fs(fs_root: VfsPath) -> Self {
        Self {
            analyzer: AnalyzerKind::FileScope(FileScopeAnalyzer::new()),
            fs_root,
            physical_root: None, // MemoryFS or other VFS - paths are virtual
            snapshot: Arc::default(),
            flow: PyFlow::new(None),
        }
    }

    /// Create a workspace-scope provider for workspace-wide analysis.
    ///
    /// This mode is best for:
    /// - Full codemod runs requiring cross-file references
    /// - Precise symbol resolution
    /// - When you need to find all usages of a symbol across the workspace
    ///
    /// Uses the real filesystem (PhysicalFS) with the workspace root.
    pub fn workspace_scope(workspace_root: PathBuf) -> Self {
        // Canonicalize workspace root to handle symlinks (e.g., /var -> /private/var on macOS)
        let canonical_root = workspace_root
            .canonicalize()
            .unwrap_or_else(|_| workspace_root.clone());
        let fs_root = filesystem::physical_path(&canonical_root);
        let snapshot = Arc::new(FileSnapshot::new());
        Self {
            analyzer: AnalyzerKind::WorkspaceScope(WorkspaceScopeAnalyzer::over_snapshot(
                canonical_root.clone(),
                Arc::clone(&snapshot),
            )),
            fs_root,
            physical_root: Some(canonical_root.clone()),
            flow: PyFlow::with_snapshot(canonical_root, Arc::clone(&snapshot)),
            snapshot,
        }
    }

    /// Create a workspace-scope provider with a custom virtual filesystem.
    ///
    /// # Arguments
    ///
    /// * `workspace_root` - The workspace root path for module resolution
    /// * `fs_root` - The virtual filesystem root to use for file operations
    pub fn workspace_scope_with_fs(workspace_root: PathBuf, fs_root: VfsPath) -> Self {
        Self {
            analyzer: AnalyzerKind::WorkspaceScope(WorkspaceScopeAnalyzer::new(
                workspace_root.clone(),
            )),
            fs_root,
            physical_root: None, // Custom VFS - paths handled by VFS implementation
            snapshot: Arc::default(),
            flow: PyFlow::new(Some(workspace_root)),
        }
    }

    /// Turn on types from ty, Ruff's type checker (workspace scope on the
    /// real file system): `get_type` infers, and method calls the values
    /// leave unresolved resolve by the receiver's type. A step turns them on
    /// by importing `types("python")`.
    pub fn with_types(mut self, on: bool) -> Self {
        self.flow = self.flow.with_types(on);
        self
    }

    /// Clear all cached data.
    pub fn clear_cache(&self) {
        self.flow.clear();
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer.clear_cache(),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer.clear(),
        }
    }

    /// Get the number of cached files.
    /// With Salsa, this returns 1 if database is initialized, 0 otherwise.
    pub fn cached_file_count(&self) -> usize {
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer.cache().len(),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer.cache().len(),
        }
    }

    /// A file of ty's bundled typeshed stubs (`stdlib/builtins.pyi`), where
    /// the definition of a builtin or a standard library name lands. No
    /// analysis covers it, so a query about one of its nodes (the next step
    /// of a crawl over `definition`, the declaration a builtin's use asks
    /// `references` from) has no answer, rather than failing to read it.
    fn vendored_stub(file_path: &Path) -> bool {
        file_path.is_relative()
            && file_path.to_str().is_some_and(|path| {
                ty_vendored::file_system().exists(ruff_db::vendored::VendoredPath::new(path))
            })
    }

    /// The text queries about `file_path` read: pinned on first read, so
    /// a step's answers never see what the step writes.
    fn read_file(&self, file_path: &Path) -> SemanticResult<std::sync::Arc<str>> {
        self.snapshot
            .get_or_read(file_path, || self.read_disk(file_path))
    }

    /// Read file content using the virtual filesystem.
    fn read_disk(&self, file_path: &Path) -> SemanticResult<String> {
        // Canonicalize the file path to handle symlinks (e.g., /var -> /private/var on macOS)
        let canonical_file = file_path
            .canonicalize()
            .unwrap_or_else(|_| file_path.to_path_buf());

        // For PhysicalFS, try to convert to a path relative to the physical root.
        // If the file is outside the root, read it directly using its absolute path.
        let (vfs_root, relative_path) = if let Some(ref root) = self.physical_root {
            match canonical_file.strip_prefix(root) {
                Ok(rel) => (&self.fs_root, rel.to_path_buf()),
                Err(_) => {
                    // File is outside the VFS root, create a VFS at the file's parent directory
                    let parent = canonical_file.parent().unwrap_or(Path::new("/"));
                    let file_name = canonical_file.file_name().ok_or_else(|| {
                        language_core::SemanticError::FileRead {
                            path: file_path.to_path_buf(),
                            message: "Invalid file path".to_string(),
                        }
                    })?;
                    let temp_root = filesystem::physical_path(parent);
                    let path_str = file_name.to_string_lossy();
                    let vfs_path = temp_root.join(&*path_str).map_err(|e| {
                        language_core::SemanticError::FileRead {
                            path: file_path.to_path_buf(),
                            message: e.to_string(),
                        }
                    })?;
                    return filesystem::read_to_string(&vfs_path).map_err(|e| {
                        language_core::SemanticError::FileRead {
                            path: file_path.to_path_buf(),
                            message: e.to_string(),
                        }
                    });
                }
            }
        } else {
            (&self.fs_root, file_path.to_path_buf())
        };

        let path_str = relative_path.to_string_lossy();
        let vfs_path =
            vfs_root
                .join(&*path_str)
                .map_err(|e| language_core::SemanticError::FileRead {
                    path: file_path.to_path_buf(),
                    message: e.to_string(),
                })?;

        filesystem::read_to_string(&vfs_path).map_err(|e| language_core::SemanticError::FileRead {
            path: file_path.to_path_buf(),
            message: e.to_string(),
        })
    }

    /// Module queries (see [`crate::modules`]), reading through the snapshot.
    fn modules(
        &self,
        operation: &str,
    ) -> SemanticResult<
        crate::modules::Modules<'_, impl Fn(&Path) -> Option<std::sync::Arc<str>> + Sync + '_>,
    > {
        crate::modules::Modules::new(
            &self.flow,
            |path: &Path| self.read_file(path).ok(),
            operation,
        )
    }

    /// ty's answer, or, when it lands on an import binding (ty only sees
    /// the files the run told the provider about, so a module outside them
    /// does not resolve), where that import leads in the workspace: `y`'s
    /// declaration in `x` for `from x import y`, through re-exports. An
    /// import whose module is not in the workspace stays the import, as
    /// an `import` definition.
    fn past_import(
        &self,
        found: Option<DefinitionResult>,
        options: DefinitionOptions,
    ) -> Option<DefinitionResult> {
        let def = found?;
        if !options.resolve_external {
            return Some(def);
        }
        let past = self
            .modules("definition")
            .ok()
            .and_then(|modules| modules.follow_import(&def.location.file_path, def.location.range));
        Some(past.unwrap_or(def))
    }

    /// ty's references of the name at `range`, completed where the name is
    /// bound at the top of a module. ty only sees imports whose module
    /// resolves for it (not a package whose name another directory's
    /// package also has) and does not follow `__all__` or the order of star
    /// imports, so its answer is joined with its references from the
    /// declaration and with the importers the provider's own module
    /// resolution finds, and a star-imported use that lands elsewhere is
    /// dropped.
    fn with_importer_uses(
        &self,
        analyzer: &WorkspaceScopeAnalyzer,
        file_path: &Path,
        range: ByteRange,
        mut found: ReferencesResult,
    ) -> ReferencesResult {
        let Ok(modules) = self.modules("references") else {
            return found;
        };
        let file = file_path
            .canonicalize()
            .unwrap_or_else(|_| file_path.to_path_buf());
        let declaration = self
            .get_definition(&file, range, DefinitionOptions::default())
            .ok()
            .flatten()
            .filter(|def| {
                def.kind != DefinitionKind::Import && def.location.kind != SymbolKind::Namespace
            })
            .map(|def| {
                (
                    def.location.file_path,
                    def.location.range,
                    def.location.name,
                )
            })
            .or_else(|| {
                // Asked at the declaration itself.
                let content = self.read_file(&file).ok()?;
                let name = content.get(range.start as usize..range.end as usize)?;
                Some((file.clone(), range, name.to_string()))
            });
        let Some((declared_in, declared_at, name)) = declaration else {
            return found;
        };
        if !modules.is_top_level(&declared_in, &name, declared_at) {
            return found;
        }
        let mut more: Vec<(PathBuf, ByteRange)> = Vec::new();
        if declared_in != file || declared_at != range {
            let from_declaration = self.read_file(&declared_in).ok().and_then(|content| {
                analyzer
                    .find_references(&declared_in, &content, declared_at)
                    .ok()
            });
            for file in from_declaration.into_iter().flat_map(|r| r.files) {
                for at in file.locations {
                    more.push((file.file_path.clone(), at.range));
                }
            }
            more.push((declared_in.clone(), declared_at));
        }
        more.extend(modules.importer_uses(&declared_in, &name).iter().cloned());

        // A use a star import brings in from elsewhere is not one.
        let lands_here = |path: &Path, at: ByteRange| {
            path == declared_in
                || modules.follow_unbound(path, at).is_none_or(|lands| {
                    lands.is_some_and(|def| {
                        def.location.file_path == declared_in && def.location.range == declared_at
                    })
                })
        };
        for file in &mut found.files {
            let path = file.file_path.clone();
            file.locations.retain(|at| lands_here(&path, at.range));
        }
        found.files.retain(|file| !file.locations.is_empty());

        for (path, at) in more {
            if !lands_here(&path, at) {
                continue;
            }
            let index = match found.files.iter().position(|f| f.file_path == path) {
                Some(index) => index,
                None => {
                    let Ok(content) = self.read_file(&path) else {
                        continue;
                    };
                    found.files.push(FileReferences::new(
                        path.clone(),
                        content.to_string(),
                        Vec::new(),
                    ));
                    found.files.len() - 1
                }
            };
            let entry = &mut found.files[index];
            if entry.locations.iter().any(|known| known.range == at) {
                continue;
            }
            let text = entry
                .content
                .get(at.start as usize..at.end as usize)
                .unwrap_or("")
                .to_string();
            entry
                .locations
                .push(SymbolLocation::new(path, at, SymbolKind::Unknown, text));
        }
        found
    }

    /// The class member a member access ty leaves unresolved means, by the
    /// receiver's values and declared types (`self.repo.find` where ty
    /// types `self` as Unknown, `make_repo().find`, an ORM result's
    /// `conversation.name`): see `language_flow::query`. One declaration,
    /// or None.
    fn member_definition(&self, file_path: &Path, range: ByteRange) -> Option<DefinitionResult> {
        let file = file_path
            .canonicalize()
            .unwrap_or_else(|_| file_path.to_path_buf());
        let member = flow_query::class_member_definition(&self.flow, &file, range)
            .or_else(|| flow_query::member_of_call_result(&self.flow, &file, range))?;
        let content = self.read_file(&member.path).ok()?;
        let kind = if member.path == file {
            DefinitionKind::Local
        } else {
            DefinitionKind::External
        };
        Some(DefinitionResult::new(
            SymbolLocation::new(
                member.path,
                member.range,
                member.kind,
                member.name.unwrap_or_default(),
            ),
            content.to_string(),
            kind,
        ))
    }

    /// ty's references of a class member, joined with the uses the
    /// receiver's values and declared types find (`language_flow::query`'s
    /// class member references): uses ty leaves unresolved whose receiver
    /// gives this one declaration, and, for a protocol or abstract class
    /// with one concrete subclass, the other's declaration and the uses
    /// that land on it. A use ty resolves to something else, or whose
    /// receiver may be two classes, is not added. Asked at a use ty leaves unresolved, the
    /// declaration [`Self::member_definition`] finds answers.
    fn with_member_uses(
        &self,
        analyzer: &WorkspaceScopeAnalyzer,
        file_path: &Path,
        range: ByteRange,
        mut found: ReferencesResult,
    ) -> ReferencesResult {
        let file = file_path
            .canonicalize()
            .unwrap_or_else(|_| file_path.to_path_buf());
        let ty_definition = |path: &Path, at: ByteRange| {
            let content = self.read_file(path).ok()?;
            analyzer
                .get_definition(path, &content, at, DefinitionOptions::default())
                .ok()
                .flatten()
        };
        let mut declaration = None;
        let members = match flow_query::class_member_references(&self.flow, &file, range) {
            Some(members) => members,
            None => {
                if ty_definition(&file, range).is_some() {
                    return found;
                }
                let Some(def) = self.member_definition(&file, range) else {
                    return found;
                };
                let (path, at) = (def.location.file_path, def.location.range);
                let Some(members) = flow_query::class_member_references(&self.flow, &path, at)
                else {
                    return found;
                };
                declaration = Some((path, at));
                members
            }
        };
        let mut allowed: Vec<(PathBuf, ByteRange)> = members.uses.clone();
        allowed.push(declaration.clone().unwrap_or_else(|| (file.clone(), range)));
        let lands_on_allowed = |def: &DefinitionResult| {
            allowed.iter().any(|(path, at)| {
                *path == def.location.file_path
                    && (def.location.range.is_within(at) || at.is_within(&def.location.range))
            })
        };
        let mut more: Vec<(PathBuf, ByteRange)> = declaration.into_iter().collect();
        for (path, at) in &members.uses {
            let known = found
                .files
                .iter()
                .any(|f| f.file_path == *path && f.locations.iter().any(|l| l.range == *at));
            if known {
                continue;
            }
            // ty's answer, else the one declaration the receiver gives (a
            // receiver that may be two classes gives none).
            let lands = ty_definition(path, *at).or_else(|| self.member_definition(path, *at));
            if lands.is_some_and(|def| lands_on_allowed(&def)) {
                more.push((path.clone(), *at));
            }
        }
        for (path, at) in more {
            let index = match found.files.iter().position(|f| f.file_path == path) {
                Some(index) => index,
                None => {
                    let Ok(content) = self.read_file(&path) else {
                        continue;
                    };
                    found.files.push(FileReferences::new(
                        path.clone(),
                        content.to_string(),
                        Vec::new(),
                    ));
                    found.files.len() - 1
                }
            };
            let entry = &mut found.files[index];
            if entry.locations.iter().any(|known| known.range == at) {
                continue;
            }
            entry.locations.push(SymbolLocation::new(
                path,
                at,
                members.kind,
                members.name.clone(),
            ));
        }
        found
    }

    /// Get the virtual filesystem root used by this provider.
    pub fn fs_root(&self) -> &VfsPath {
        &self.fs_root
    }
}

impl std::fmt::Debug for RuffSemanticProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => write!(f, "RuffSemanticProvider::FileScope"),
            AnalyzerKind::WorkspaceScope(_) => write!(f, "RuffSemanticProvider::WorkspaceScope"),
        }
    }
}

impl SemanticProvider for RuffSemanticProvider {
    fn get_definition(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        if Self::vendored_stub(file_path) {
            return Ok(None);
        }
        // We need the file content for analysis
        let content = self.read_file(file_path)?;

        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer
                .get_definition(file_path, &content, range, options)
                .map_err(Into::into),
            AnalyzerKind::WorkspaceScope(analyzer) => {
                let found = analyzer.get_definition(file_path, &content, range, options)?;
                if options.resolve_external {
                    // A name brought in by `from m import *`: ty takes the
                    // first star import that has it and ignores `__all__`,
                    // and knows nothing when the module does not resolve
                    // for it.
                    if let Some(through_star) = self
                        .modules("definition")
                        .ok()
                        .and_then(|modules| modules.follow_unbound(file_path, range))
                    {
                        return Ok(match through_star {
                            Some(def) => Some(def),
                            // No star import brings it in: a builtin stays
                            // ty's answer, a workspace declaration does not.
                            None => {
                                found.filter(|def| !self.flow.in_workspace(&def.location.file_path))
                            }
                        });
                    }
                }
                if found.is_none() && options.resolve_external {
                    // ty knows nothing here when the module an import names
                    // does not resolve for it: the import's own name, or a
                    // member of an imported module (`h.get` after
                    // `import a.b as h`).
                    let modules = self.modules("definition").ok();
                    let through_modules = modules.and_then(|modules| {
                        modules
                            .follow_import(file_path, range)
                            .or_else(|| modules.follow_member(file_path, range))
                    });
                    return Ok(through_modules.or_else(|| self.member_definition(file_path, range)));
                }
                if found.is_none() {
                    return Ok(self.member_definition(file_path, range));
                }
                Ok(self.past_import(found, options))
            }
        }
    }

    fn find_references(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        if Self::vendored_stub(file_path) {
            return Ok(ReferencesResult::new());
        }
        let content = self.read_file(file_path)?;

        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer
                .find_references(file_path, &content, range)
                .map_err(Into::into),
            AnalyzerKind::WorkspaceScope(analyzer) => {
                let found = analyzer.find_references(file_path, &content, range)?;
                let found = self.with_importer_uses(analyzer, file_path, range, found);
                Ok(self.with_member_uses(analyzer, file_path, range, found))
            }
        }
    }

    /// The type ty infers (with types on), else the declared one, from
    /// annotations and literals.
    fn get_type(&self, file_path: &Path, range: ByteRange) -> SemanticResult<Option<String>> {
        if Self::vendored_stub(file_path) {
            return Ok(None);
        }
        let content = self.read_file(file_path)?;
        Ok(self.flow.type_of(file_path, &content, range))
    }

    fn get_data_flow(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        if Self::vendored_stub(file_path) {
            return Ok(FlowResult::default());
        }
        let content = self.read_file(file_path)?;
        self.flow.data_flow(file_path, &content, range, options)
    }

    fn get_call_graph(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        if Self::vendored_stub(file_path) {
            return Ok(CallGraphResult::default());
        }
        let content = self.read_file(file_path)?;
        self.flow.call_graph(file_path, &content, range, options)
    }

    fn set_entry_point_rules(&self, rules: Vec<language_core::EntryPointRule>) {
        self.flow.set_entry_point_rules(rules);
    }

    fn get_entry_points(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<Vec<language_core::EntryPoint>> {
        if Self::vendored_stub(file_path) {
            return Ok(Vec::new());
        }
        let content = self.read_file(file_path)?;
        self.flow.entry_points(file_path, &content, range)
    }

    fn list_entry_points(
        &self,
        _language: &str,
    ) -> SemanticResult<Vec<language_core::FunctionEntryPoints>> {
        Ok(self.flow.all_entry_points())
    }

    fn get_mutations(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        if Self::vendored_stub(file_path) {
            return Ok(MutationsResult::default());
        }
        let content = self.read_file(file_path)?;
        self.flow.mutations(file_path, &content, range, options)
    }

    fn resolve_module(&self, from_file: &Path, specifier: &str) -> SemanticResult<Option<PathBuf>> {
        Ok(self
            .modules("resolveModule")?
            .resolve_module(from_file, specifier))
    }

    fn resolve_export(
        &self,
        module_path: &Path,
        export_name: &str,
    ) -> SemanticResult<Option<DefinitionResult>> {
        Ok(self
            .modules("resolveExport")?
            .resolve_export(module_path, export_name))
    }

    fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &language_core::SpecifierOptions,
    ) -> SemanticResult<Option<String>> {
        Ok(self
            .modules("specifierFor")?
            .specifier_for(from_file, target, options))
    }

    fn importers(&self, target: &Path) -> SemanticResult<language_core::ImportersResult> {
        Ok(self.modules("importers")?.importers(target))
    }

    fn imports(&self, file: &Path) -> SemanticResult<Vec<language_core::Import>> {
        Ok(self.modules("imports")?.imports(file))
    }

    fn public_specifiers(&self, file: &Path) -> SemanticResult<Vec<String>> {
        Ok(self.modules("publicSpecifiers")?.public_specifiers(file))
    }

    fn snapshot_content(&self, file_path: &Path) -> Option<std::sync::Arc<str>> {
        self.read_file(file_path).ok()
    }

    fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        self.snapshot.pin(file_path, content);
        self.flow.update(file_path, content);
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer
                .process_file(file_path, content)
                .map_err(Into::into),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer
                .process_file(file_path, content)
                .map_err(Into::into),
        }
    }

    fn supports_language(&self, lang: &str) -> bool {
        matches!(lang.to_lowercase().as_str(), "python" | "py")
    }

    fn mode(&self) -> ProviderMode {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => ProviderMode::FileScope,
            AnalyzerKind::WorkspaceScope(_) => ProviderMode::WorkspaceScope,
        }
    }
}

/// Helper to get definition with content provided (avoids re-reading file).
impl RuffSemanticProvider {
    /// Get definition with content already available.
    pub fn get_definition_with_content(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer
                .get_definition(file_path, content, range, options)
                .map_err(Into::into),
            AnalyzerKind::WorkspaceScope(analyzer) => {
                let found = analyzer.get_definition(file_path, content, range, options)?;
                Ok(self.past_import(found, options))
            }
        }
    }

    /// Find references with content already available.
    pub fn find_references_with_content(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer
                .find_references(file_path, content, range)
                .map_err(Into::into),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer
                .find_references(file_path, content, range)
                .map_err(Into::into),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_file_scope_provider_supports_language() {
        let provider = RuffSemanticProvider::file_scope();
        assert!(provider.supports_language("python"));
        assert!(provider.supports_language("Python"));
        assert!(provider.supports_language("py"));
        assert!(!provider.supports_language("javascript"));
        assert!(!provider.supports_language("rust"));
    }

    #[test]
    fn test_file_scope_provider_mode() {
        let provider = RuffSemanticProvider::file_scope();
        assert_eq!(provider.mode(), ProviderMode::FileScope);
    }

    #[test]
    fn test_workspace_scope_provider_mode() {
        let dir = TempDir::new().unwrap();
        let provider = RuffSemanticProvider::workspace_scope(dir.path().to_path_buf());
        assert_eq!(provider.mode(), ProviderMode::WorkspaceScope);
    }

    #[test]
    fn test_provider_notify_file_processed() {
        let provider = RuffSemanticProvider::file_scope();

        let content = "x = 1";
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.py");
        fs::write(&file_path, content).unwrap();

        let result = provider.notify_file_processed(&file_path, content);
        assert!(result.is_ok());
    }

    #[test]
    fn test_provider_clear_cache() {
        let provider = RuffSemanticProvider::file_scope();

        let content = "x = 1";
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.py");
        fs::write(&file_path, content).unwrap();

        let _ = provider.notify_file_processed(&file_path, content);
        provider.clear_cache();
        assert_eq!(provider.cached_file_count(), 0);
    }

    // VFS (Virtual FileSystem) tests

    #[test]
    fn test_file_scope_with_memory_fs() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create a file in the memory filesystem
        let file = fs_root.join("test.py").unwrap();
        let content = "x = 1\ny = x + 2";
        file.create_file()
            .unwrap()
            .write_all(content.as_bytes())
            .unwrap();

        let provider = RuffSemanticProvider::file_scope_with_fs(fs_root);
        assert_eq!(provider.mode(), ProviderMode::FileScope);

        // Use a virtual path for the file
        let file_path = PathBuf::from("test.py");

        // Process the file
        let result = provider.notify_file_processed(&file_path, content);
        assert!(result.is_ok());

        // Get definition using the _with_content method (bypasses read_file)
        let def_result = provider.get_definition_with_content(
            &file_path,
            content,
            ByteRange::new(0, 1), // position of 'x'
            language_core::DefinitionOptions::default(),
        );
        assert!(def_result.is_ok());
        // Note: ty_ide may or may not find the definition depending on its internal state
        // The main thing is that it doesn't crash with MemoryFS

        // Find references using the _with_content method
        let refs_result =
            provider.find_references_with_content(&file_path, content, ByteRange::new(0, 1));
        assert!(refs_result.is_ok());
    }

    #[test]
    fn test_workspace_scope_with_memory_fs() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create files in the memory filesystem
        let utils_content = "def add(a, b):\n    return a + b";
        fs_root
            .join("utils.py")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(utils_content.as_bytes())
            .unwrap();

        let main_content = "from utils import add\nresult = add(1, 2)";
        fs_root
            .join("main.py")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(main_content.as_bytes())
            .unwrap();

        let workspace_root = PathBuf::from("/virtual/workspace");
        let provider = RuffSemanticProvider::workspace_scope_with_fs(workspace_root, fs_root);
        assert_eq!(provider.mode(), ProviderMode::WorkspaceScope);

        // Process the utils file
        let utils_path = PathBuf::from("utils.py");
        let result = provider.notify_file_processed(&utils_path, utils_content);
        assert!(result.is_ok());

        // Process the main file
        let main_path = PathBuf::from("main.py");
        let result = provider.notify_file_processed(&main_path, main_content);
        assert!(result.is_ok());

        // Get definition of 'add' in utils.py
        let def_result = provider.get_definition_with_content(
            &utils_path,
            utils_content,
            ByteRange::new(4, 7), // position of 'add' in "def add"
            language_core::DefinitionOptions::default(),
        );
        assert!(def_result.is_ok());
    }

    #[test]
    fn test_memory_fs_read_file() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create a file in the memory filesystem
        let content = "hello = 'world'";
        fs_root
            .join("test.py")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(content.as_bytes())
            .unwrap();

        let provider = RuffSemanticProvider::file_scope_with_fs(fs_root);

        // The read_file method should work with virtual paths
        let file_path = PathBuf::from("test.py");
        let read_result = provider.read_file(&file_path);
        assert!(read_result.is_ok());
        assert_eq!(&*read_result.unwrap(), content);
    }

    #[test]
    fn test_memory_fs_nested_paths() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create nested directory structure
        fs_root.join("src").unwrap().create_dir().unwrap();
        fs_root.join("src/models").unwrap().create_dir().unwrap();

        let content = "class User:\n    pass";
        fs_root
            .join("src/models/user.py")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(content.as_bytes())
            .unwrap();

        let provider = RuffSemanticProvider::file_scope_with_fs(fs_root);

        // Read the nested file
        let file_path = PathBuf::from("src/models/user.py");
        let read_result = provider.read_file(&file_path);
        assert!(read_result.is_ok());
        assert_eq!(&*read_result.unwrap(), content);
    }
}
