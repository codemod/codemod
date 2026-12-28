//! Main Ruff semantic provider implementation for Python.

use crate::analyzer::{FileScopeAnalyzer, WorkspaceScopeAnalyzer};
use crate::flow_host::{MethodOrMember, PyFlow};
use language_core::{
    filesystem, ByteRange, CallGraphOptions, CallGraphResult, DefinitionOptions, DefinitionResult,
    FileReferences, FileSnapshot, FlowOptions, FlowResult, MutationOptions, MutationsResult,
    ProviderMode, ReferencesResult, SemanticProvider, SemanticResult, SymbolKind, SymbolLocation,
};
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

    /// Keep the Python resolution behavior of Codemod 2.1.
    #[doc(hidden)]
    pub fn with_2_1_resolution(mut self, enabled: bool) -> Self {
        if let AnalyzerKind::WorkspaceScope(analyzer) = &mut self.analyzer {
            analyzer.set_2_1_resolution(enabled);
        }
        if self.flow.resolution_2_1 != enabled {
            self.flow.resolution_2_1 = enabled;
            self.flow.clear();
        }
        self
    }

    /// Keep the flow host's whole-workspace lookups (callers, importers,
    /// entry points) to the `.py` files of `files` (a step's selection)
    /// instead of every `.py` under the root; `None` keeps the walk. A
    /// file outside the set is read only to resolve to it. `references()`
    /// goes through ty, which still searches the whole root.
    pub fn with_selection(mut self, files: Option<&[PathBuf]>) -> Self {
        let selection = files.map(|files| {
            let mut files: Vec<PathBuf> = files
                .iter()
                .filter(|file| file.extension().is_some_and(|ext| ext == "py"))
                .map(|file| file.canonicalize().unwrap_or_else(|_| file.clone()))
                .collect();
            files.sort();
            files.dedup();
            files
        });
        if self.flow.selection != selection {
            self.flow.selection = selection;
            self.flow.clear();
        }
        self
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
        // We need the file content for analysis
        let content = self.read_file(file_path)?;

        self.get_definition_with_content(file_path, &content, range, options)
    }

    fn find_references(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        let content = self.read_file(file_path)?;

        self.find_references_with_content(file_path, &content, range)
    }

    /// The type ty infers (with types on), else the declared one, from
    /// annotations and literals.
    fn get_type(&self, file_path: &Path, range: ByteRange) -> SemanticResult<Option<String>> {
        let content = self.read_file(file_path)?;
        Ok(self.flow.type_of(file_path, &content, range))
    }

    fn get_data_flow(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        let content = self.read_file(file_path)?;
        self.flow.data_flow(file_path, &content, range, options)
    }

    fn get_call_graph(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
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
                if found.is_none() && !self.flow.resolution_2_1 && !crate::factory::symbols_2_1() {
                    return Ok(self
                        .flow
                        .member_definition(file_path, content, range, options));
                }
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
            AnalyzerKind::WorkspaceScope(analyzer) => {
                let mut found = analyzer.find_references(file_path, content, range)?;
                if !self.flow.resolution_2_1 && !crate::factory::symbols_2_1() {
                    self.add_member_uses(file_path, content, range, &mut found);
                }
                Ok(found)
            }
        }
    }

    /// Add the uses of a method that `definition` resolves but ty's
    /// references leave out (`self.m()`, `cls.m()`, `super().m()`), so
    /// every use whose definition is the method is one of its references.
    /// The query is the method's name or one of its uses; a use counts when
    /// [`Self::get_definition_with_content`] lands on that name.
    fn add_member_uses(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        found: &mut ReferencesResult,
    ) {
        let options = DefinitionOptions::default();
        let lands = |path: &Path, content: &str, range: ByteRange| {
            self.get_definition_with_content(path, content, range, options)
                .ok()
                .flatten()
                .map(|found| (canonical(&found.location.file_path), found.location.range))
        };
        let (target, name_range) = match self.flow.method_or_member_at(file_path, content, range) {
            Some(MethodOrMember::Method(path, range)) => (path, range),
            Some(MethodOrMember::Member) => match lands(file_path, content, range) {
                Some(found) => found,
                None => return,
            },
            None => return,
        };
        let uses = self.flow.member_uses(&target, name_range);
        if uses.is_empty() {
            return;
        }
        let mut known: std::collections::HashSet<(PathBuf, u32)> = found
            .files
            .iter()
            .flat_map(|file| {
                file.locations
                    .iter()
                    .map(|at| (canonical(&file.file_path), at.range.start))
            })
            .collect();
        for (path, at) in std::iter::once((target.clone(), name_range)).chain(uses) {
            if known.contains(&(path.clone(), at.start)) {
                continue;
            }
            let Ok(text) = self.read_file(&path) else {
                continue;
            };
            // The declaration itself, and each use whose definition is it.
            if (path != target || at != name_range)
                && lands(&path, &text, at) != Some((target.clone(), name_range))
            {
                continue;
            }
            known.insert((path.clone(), at.start));
            let name = text
                .get(at.start as usize..at.end as usize)
                .unwrap_or("")
                .to_string();
            let location = SymbolLocation::new(path.clone(), at, SymbolKind::Unknown, name);
            match found
                .files
                .iter_mut()
                .find(|file| canonical(&file.file_path) == path)
            {
                Some(file) => file.locations.push(location),
                None => {
                    found
                        .files
                        .push(FileReferences::new(path, Arc::clone(&text), vec![location]))
                }
            }
        }
    }
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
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

    /// Following a definition past its import parses each file once per
    /// step, not once per lookup: on a 700 KB module that parse was most of
    /// every lookup's time.
    #[test]
    fn definitions_parse_each_file_once() {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir_all(root.join("pkg")).unwrap();
        fs::write(root.join("pkg/__init__.py"), "").unwrap();
        fs::write(
            root.join("pkg/models.py"),
            "from pkg.base import Base\n\nclass User(Base):\n    pass\n",
        )
        .unwrap();
        fs::write(root.join("pkg/base.py"), "class Base:\n    pass\n").unwrap();
        let uses = 20;
        let mut app = String::from("from pkg.models import User\nfrom pkg import models\n");
        for _ in 0..uses {
            app.push_str("User()\nmodels.Base\n");
        }
        let app_path = root.join("app.py");
        fs::write(&app_path, &app).unwrap();
        let provider = RuffSemanticProvider::workspace_scope(root.clone());

        let options = DefinitionOptions::default();
        let mut answers = Vec::new();
        for (at, _) in app.match_indices("User").chain(app.match_indices("Base")) {
            let range = ByteRange::new(at as u32, at as u32 + 4);
            let found = provider
                .get_definition(&app_path, range, options)
                .unwrap()
                .map(|found| (found.location.file_path, found.location.range));
            answers.push(found);
        }
        assert_eq!(answers.len(), 2 * uses + 1);
        let user = answers[1].clone().expect("User resolves");
        assert!(user.0.ends_with("pkg/models.py"), "{user:?}");
        assert!(answers[1..=uses]
            .iter()
            .all(|found| found.as_ref() == Some(&user)));
        let base = answers[uses + 1].clone().expect("models.Base resolves");
        assert!(base.0.ends_with("pkg/base.py"), "{base:?}");
        assert!(answers[uses + 1..]
            .iter()
            .all(|found| found.as_ref() == Some(&base)));

        let parses = provider.flow.modules.binding_parses();
        assert!(parses > 0, "lookups follow imports");
        assert!(parses <= 4, "{parses} parses for 4 files");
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
