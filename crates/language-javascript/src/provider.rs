//! Main OXC semantic provider implementation.

use crate::accurate::{AccurateAnalyzer, WorkspaceWalker};
use crate::cache::SymbolCache;
use crate::lightweight::LightweightAnalyzer;
use language_core::{
    filesystem, ByteRange, CallGraphOptions, CallGraphResult, DefinitionOptions, DefinitionResult,
    FileSnapshot, FlowOptions, FlowResult, MutationOptions, MutationsResult, ProviderMode,
    ReferencesResult, SemanticError, SemanticProvider, SemanticResult, SpecifierOptions,
    SymbolKind,
};
use std::path::{Path, PathBuf};
use vfs::VfsPath;

/// Inner analyzer type for the provider.
#[allow(clippy::large_enum_variant)]
enum AnalyzerKind {
    /// FileScope mode analyzer (single-file analysis)
    FileScope(LightweightAnalyzer),
    /// WorkspaceScope mode analyzer (workspace-wide analysis)
    WorkspaceScope(AccurateAnalyzer),
}

/// Semantic analysis provider for JavaScript and TypeScript using OXC.
///
/// This provider supports two modes:
/// - **FileScope**: Single-file analysis with no cross-file resolution. Fast startup,
///   only finds references within the same file.
/// - **WorkspaceScope**: Workspace-wide lazy indexing. Full cross-file support but
///   higher resource usage.
///
/// The provider uses a virtual filesystem abstraction, allowing it to work with
/// either real filesystems or in-memory filesystems (useful for testing or
/// environments like pg_ast_grep).
pub struct OxcSemanticProvider {
    /// The analyzer implementation
    analyzer: AnalyzerKind,
    /// Virtual filesystem root for file operations
    fs_root: VfsPath,
    /// Physical root path for converting absolute paths to relative paths.
    /// Only used when fs_root is PhysicalFS.
    physical_root: Option<PathBuf>,
    /// File texts as they were when the step started.
    snapshot: FileSnapshot,
}

impl OxcSemanticProvider {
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
            analyzer: AnalyzerKind::FileScope(LightweightAnalyzer::new()),
            fs_root: filesystem::physical_path(&cwd),
            physical_root: Some(cwd),
            snapshot: FileSnapshot::new(),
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
            analyzer: AnalyzerKind::FileScope(LightweightAnalyzer::new()),
            fs_root,
            physical_root: None, // MemoryFS or other VFS - paths are virtual
            snapshot: FileSnapshot::new(),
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
        Self {
            analyzer: AnalyzerKind::WorkspaceScope(AccurateAnalyzer::new_with_fs(
                canonical_root.clone(),
                fs_root.clone(),
            )),
            fs_root,
            physical_root: Some(canonical_root),
            snapshot: FileSnapshot::new(),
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
            analyzer: AnalyzerKind::WorkspaceScope(AccurateAnalyzer::new_with_fs(
                workspace_root,
                fs_root.clone(),
            )),
            fs_root,
            physical_root: None, // Custom VFS - paths handled by VFS implementation
            snapshot: FileSnapshot::new(),
        }
    }

    /// Workspace-scope provider with an explicit walker strategy,
    /// defaulting the filesystem to PhysicalFS (same as
    /// [`Self::workspace_scope`]).
    pub fn workspace_scope_with_walker(workspace_root: PathBuf, walker: WorkspaceWalker) -> Self {
        let canonical_root = workspace_root
            .canonicalize()
            .unwrap_or_else(|_| workspace_root.clone());
        let fs_root = filesystem::physical_path(&canonical_root);
        Self {
            analyzer: AnalyzerKind::WorkspaceScope(AccurateAnalyzer::new_with_fs_and_walker(
                canonical_root.clone(),
                fs_root.clone(),
                walker,
            )),
            fs_root,
            physical_root: Some(canonical_root),
            snapshot: FileSnapshot::new(),
        }
    }

    /// Workspace-scope provider with a custom VFS and an explicit walker
    /// strategy. Use [`WorkspaceWalker::Vfs`] when `fs_root` is virtual
    /// so the workspace walker sees entries seeded into the VFS rather
    /// than falling back to `ignore::WalkBuilder` against the real disk.
    pub fn workspace_scope_with_fs_and_walker(
        workspace_root: PathBuf,
        fs_root: VfsPath,
        walker: WorkspaceWalker,
    ) -> Self {
        Self {
            analyzer: AnalyzerKind::WorkspaceScope(AccurateAnalyzer::new_with_fs_and_walker(
                workspace_root,
                fs_root.clone(),
                walker,
            )),
            fs_root,
            physical_root: None,
            snapshot: FileSnapshot::new(),
        }
    }

    /// Turn on types from the TypeScript 7 checker (`types: "ts7"`):
    /// `typeInfo()`, and method calls resolved by the receiver's type.
    /// Workspace scope only; a file-scope provider ignores it.
    pub fn with_types(self, enabled: bool) -> Self {
        if let (true, AnalyzerKind::WorkspaceScope(analyzer)) = (enabled, &self.analyzer) {
            analyzer.enable_types();
        }
        self
    }

    /// Resolve modules as codemod 2.1 did (2.1 compatibility mode): `./a.js`
    /// does not name `a.ts`. Workspace scope only; a file-scope provider
    /// resolves nothing.
    pub fn with_2_1_resolution(mut self, enabled: bool) -> Self {
        if let (true, AnalyzerKind::WorkspaceScope(analyzer)) = (enabled, &mut self.analyzer) {
            analyzer.use_2_1_resolution();
        }
        self
    }

    /// Keep what this provider builds for the next workspace-scope provider
    /// of the same root and settings, and take what the previous one kept:
    /// a workflow makes a provider per step, and the next step then parses
    /// only the files that changed and rebuilds the workspace tables only
    /// when the workspace changed. Answers are unchanged. Call it last, after
    /// the settings; only for a workspace on the real filesystem.
    pub fn keep_between_providers(mut self) -> Self {
        if let AnalyzerKind::WorkspaceScope(analyzer) = &mut self.analyzer {
            analyzer.keep_between_providers();
        }
        self
    }

    /// [`Self::keep_between_providers`] when `keep` is set.
    pub fn keep_between_providers_if(self, keep: bool) -> Self {
        if keep {
            self.keep_between_providers()
        } else {
            self
        }
    }

    /// Clear all cached data.
    pub fn clear_cache(&self) {
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer.clear_cache(),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer.clear(),
        }
    }

    /// Get the number of cached files.
    pub fn cached_file_count(&self) -> usize {
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer.cache().len(),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer.cache().len(),
        }
    }

    /// The text queries about `file_path` read: pinned on first read, so
    /// a step's answers never see what the step writes.
    fn read_file(&self, file_path: &Path) -> SemanticResult<std::sync::Arc<str>> {
        let text = self
            .snapshot
            .get_or_read(file_path, || self.read_disk(file_path))?;
        if let AnalyzerKind::WorkspaceScope(analyzer) = &self.analyzer {
            analyzer.adopt_content(file_path, &text);
        }
        Ok(text)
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
}

impl std::fmt::Debug for OxcSemanticProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => write!(f, "OxcSemanticProvider::FileScope"),
            AnalyzerKind::WorkspaceScope(_) => write!(f, "OxcSemanticProvider::WorkspaceScope"),
        }
    }
}

impl SemanticProvider for OxcSemanticProvider {
    fn resolve_module(&self, from_file: &Path, specifier: &str) -> SemanticResult<Option<PathBuf>> {
        Ok(self
            .workspace("resolveModule")?
            .resolve_module_path(from_file, specifier))
    }

    fn resolve_export(
        &self,
        module_path: &Path,
        export_name: &str,
    ) -> SemanticResult<Option<DefinitionResult>> {
        let analyzer = self.workspace("resolveExport")?;
        Ok(analyzer
            .resolve_export_definition(module_path, export_name)
            .map(|definition| with_export_name(definition, analyzer.cache())))
    }

    fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &SpecifierOptions,
    ) -> SemanticResult<Option<String>> {
        Ok(self
            .workspace("specifierFor")?
            .specifier_for(from_file, target, options))
    }

    fn public_specifiers(&self, file: &Path) -> SemanticResult<Vec<String>> {
        Ok(self
            .workspace("publicSpecifiers")?
            .public_specifiers_of(file))
    }

    fn importers(&self, target: &Path) -> SemanticResult<language_core::ImportersResult> {
        Ok(self.workspace("importers")?.importers(target))
    }

    fn imports(&self, file: &Path) -> SemanticResult<Vec<language_core::Import>> {
        Ok(self.workspace("imports")?.imports(file))
    }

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

        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => {
                analyzer.find_references(file_path, &content, range)
            }
            AnalyzerKind::WorkspaceScope(analyzer) => {
                analyzer.find_references(file_path, &content, range)
            }
        }
    }

    /// The TypeScript checker's type for the expression at range. Workspace
    /// scope only, and only when a TypeScript 7 checker is installed in the
    /// workspace or named by `CODEMOD_TS_API` (spike).
    fn types_unavailable(&self, _file_path: &Path) -> Option<String> {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => None,
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer.types_unavailable(),
        }
    }

    fn get_type(&self, file_path: &Path, range: ByteRange) -> SemanticResult<Option<String>> {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => Ok(None),
            AnalyzerKind::WorkspaceScope(analyzer) => {
                let content = self.read_file(file_path)?;
                analyzer.get_type(file_path, &content, range)
            }
        }
    }

    fn get_data_flow(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        let content = self.read_file(file_path)?;
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => {
                analyzer.data_flow(file_path, &content, range, options)
            }
            AnalyzerKind::WorkspaceScope(analyzer) => {
                analyzer.data_flow(file_path, &content, range, options)
            }
        }
    }

    fn prepare(&self, files: &[PathBuf]) {
        if let AnalyzerKind::WorkspaceScope(analyzer) = &self.analyzer {
            analyzer.prepare_types(files);
        }
    }

    fn get_call_graph(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        let content = self.read_file(file_path)?;
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => {
                analyzer.call_graph(file_path, &content, range, options)
            }
            AnalyzerKind::WorkspaceScope(analyzer) => {
                analyzer.call_graph(file_path, &content, range, options)
            }
        }
    }

    fn set_entry_point_rules(&self, rules: Vec<language_core::EntryPointRule>) {
        if let AnalyzerKind::WorkspaceScope(analyzer) = &self.analyzer {
            analyzer.set_entry_point_rules(rules);
        }
    }

    fn get_entry_points(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<Vec<language_core::EntryPoint>> {
        let content = self.read_file(file_path)?;
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => Err(needs_workspace("entryPoints")),
            AnalyzerKind::WorkspaceScope(analyzer) => {
                analyzer.entry_points(file_path, &content, range)
            }
        }
    }

    fn list_entry_points(
        &self,
        _language: &str,
    ) -> SemanticResult<Vec<language_core::FunctionEntryPoints>> {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => Err(needs_workspace("entryPoints")),
            AnalyzerKind::WorkspaceScope(analyzer) => Ok(analyzer.all_entry_points()),
        }
    }

    fn get_mutations(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        let content = self.read_file(file_path)?;
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => {
                analyzer.mutations(file_path, &content, range, options)
            }
            AnalyzerKind::WorkspaceScope(analyzer) => {
                analyzer.mutations(file_path, &content, range, options)
            }
        }
    }

    fn snapshot_content(&self, file_path: &Path) -> Option<std::sync::Arc<str>> {
        self.read_file(file_path).ok()
    }

    fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        self.snapshot.pin(file_path, content);
        match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => analyzer.process_file(file_path, content),
            AnalyzerKind::WorkspaceScope(analyzer) => analyzer.process_file(file_path, content),
        }
    }

    fn supports_language(&self, lang: &str) -> bool {
        matches!(
            lang.to_lowercase().as_str(),
            "javascript" | "typescript" | "js" | "ts" | "jsx" | "tsx" | "mjs" | "cjs"
        )
    }

    fn mode(&self) -> ProviderMode {
        match &self.analyzer {
            AnalyzerKind::FileScope(_) => ProviderMode::FileScope,
            AnalyzerKind::WorkspaceScope(_) => ProviderMode::WorkspaceScope,
        }
    }
}

/// Helper to get definition with content provided (avoids re-reading file).
impl OxcSemanticProvider {
    /// Get definition with content already available.
    pub fn get_definition_with_content(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        let (definition, cache) = match &self.analyzer {
            AnalyzerKind::FileScope(analyzer) => (
                analyzer.get_definition(file_path, content, range, options)?,
                analyzer.cache(),
            ),
            AnalyzerKind::WorkspaceScope(analyzer) => (
                analyzer.get_definition(file_path, content, range, options)?,
                analyzer.cache(),
            ),
        };
        Ok(definition.map(|definition| with_export_name(definition, cache)))
    }

    /// The workspace analyzer, or why module queries need it.
    fn workspace(&self, operation: &str) -> SemanticResult<&AccurateAnalyzer> {
        match &self.analyzer {
            AnalyzerKind::WorkspaceScope(analyzer) => Ok(analyzer),
            AnalyzerKind::FileScope(_) => Err(SemanticError::Unsupported {
                operation: operation.to_string(),
                reason: "module resolution needs workspace scope: pass \
                         `--semantic-workspace <dir>` to `codemod jssg run` (workflows always \
                         have it)"
                    .to_string(),
            }),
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
            AnalyzerKind::FileScope(analyzer) => {
                analyzer.find_references(file_path, content, range)
            }
            AnalyzerKind::WorkspaceScope(analyzer) => {
                analyzer.find_references(file_path, content, range)
            }
        }
    }

    /// Get the virtual filesystem root used by this provider.
    pub fn fs_root(&self) -> &VfsPath {
        &self.fs_root
    }
}

/// Fill in how the definition is exported from its module.
fn with_export_name(mut definition: DefinitionResult, cache: &SymbolCache) -> DefinitionResult {
    let location = &definition.location;
    definition.export_name = match location.kind {
        // Resolution stopped at an export specifier: that is the name.
        SymbolKind::Export => Some(location.name.clone()),
        _ => cache.export_name_at(&location.file_path, location.range),
    };
    definition
}

/// Entry points are about the whole workspace: a package's exports, and
/// everything that calls a function.
fn needs_workspace(operation: &str) -> language_core::SemanticError {
    language_core::SemanticError::Unsupported {
        operation: operation.to_string(),
        reason: "it needs workspace scope (`--semantic-workspace <dir>` with `codemod jssg run`)"
            .to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_file_scope_provider_supports_language() {
        let provider = OxcSemanticProvider::file_scope();
        assert!(provider.supports_language("javascript"));
        assert!(provider.supports_language("JavaScript"));
        assert!(provider.supports_language("typescript"));
        assert!(provider.supports_language("TypeScript"));
        assert!(provider.supports_language("js"));
        assert!(provider.supports_language("ts"));
        assert!(provider.supports_language("jsx"));
        assert!(provider.supports_language("tsx"));
        assert!(!provider.supports_language("css"));
        assert!(!provider.supports_language("python"));
    }

    #[test]
    fn test_file_scope_provider_mode() {
        let provider = OxcSemanticProvider::file_scope();
        assert_eq!(provider.mode(), ProviderMode::FileScope);
    }

    #[test]
    fn test_workspace_scope_provider_mode() {
        let dir = TempDir::new().unwrap();
        let provider = OxcSemanticProvider::workspace_scope(dir.path().to_path_buf());
        assert_eq!(provider.mode(), ProviderMode::WorkspaceScope);
    }

    /// A bundle-sized file: many queries on it share its one text instead
    /// of copying or comparing all of it per query, which made a callback
    /// over a 1.4 MB `dist/index.js` take half a minute.
    #[test]
    fn queries_on_a_large_file_share_its_text() {
        use language_core::DefinitionOptions;

        let mut content = String::new();
        for i in 0..20_000 {
            content.push_str(&format!("function f{i}(a) {{ return a + {i}; }}\n"));
        }
        let mut uses = Vec::new();
        for i in (0..20_000).step_by(10) {
            let call = format!("f{i}(1);\n");
            uses.push(content.len() as u32);
            content.push_str(&call);
        }
        assert!(content.len() > 700_000);
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("bundle.js");
        fs::write(&file_path, &content).unwrap();
        let provider = OxcSemanticProvider::workspace_scope(dir.path().to_path_buf());

        // The first query indexes the file, from its own copy of the text.
        let first = ByteRange::new(uses[0], uses[0] + 2);
        provider
            .get_definition(&file_path, first, DefinitionOptions::default())
            .unwrap();
        let snapshot = provider.snapshot_content(&file_path).unwrap();
        for (n, at) in uses.iter().enumerate() {
            let name_len = format!("f{}", n * 10).len() as u32;
            let found = provider
                .get_definition(
                    &file_path,
                    ByteRange::new(*at, at + name_len),
                    DefinitionOptions::default(),
                )
                .unwrap()
                .expect("a local function");
            assert_eq!(found.location.name, format!("f{}", n * 10));
            assert!(
                std::sync::Arc::ptr_eq(&found.content, &snapshot),
                "answer {n} copied the file instead of sharing the snapshot"
            );
        }
    }

    #[test]
    fn test_provider_notify_file_processed() {
        let provider = OxcSemanticProvider::file_scope();

        let content = "const x = 1;";
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, content).unwrap();

        let result = provider.notify_file_processed(&file_path, content);
        assert!(result.is_ok());
        assert_eq!(provider.cached_file_count(), 1);
    }

    #[test]
    fn test_provider_clear_cache() {
        let provider = OxcSemanticProvider::file_scope();

        let content = "const x = 1;";
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, content).unwrap();

        provider.notify_file_processed(&file_path, content).unwrap();
        assert_eq!(provider.cached_file_count(), 1);

        provider.clear_cache();
        assert_eq!(provider.cached_file_count(), 0);
    }

    #[test]
    fn test_provider_get_definition() {
        use language_core::DefinitionOptions;

        let provider = OxcSemanticProvider::file_scope();

        let content = r#"const x = 1;
const y = x + 2;"#;
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, content).unwrap();

        // First notify about the file
        provider.notify_file_processed(&file_path, content).unwrap();

        // Get definition at the position of 'x' in 'const x'
        let result = provider.get_definition_with_content(
            &file_path,
            content,
            ByteRange::new(6, 7),
            DefinitionOptions::default(),
        );

        assert!(result.is_ok());
        let definition = result.unwrap();
        assert!(definition.is_some());
        let def = definition.unwrap();
        assert!(!def.content.is_empty());
    }

    #[test]
    fn test_provider_find_references() {
        let provider = OxcSemanticProvider::file_scope();

        let content = r#"const x = 1;
const y = x + 2;
console.log(x);"#;
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, content).unwrap();

        // First notify about the file
        provider.notify_file_processed(&file_path, content).unwrap();

        // Find references to 'x'
        let result =
            provider.find_references_with_content(&file_path, content, ByteRange::new(6, 7));

        assert!(result.is_ok());
        let refs = result.unwrap();
        // Should find at least the definition
        assert!(!refs.is_empty());
        // Each file should have content
        for file in &refs.files {
            assert!(!file.content.is_empty());
        }
    }

    #[test]
    fn test_provider_get_type_returns_none() {
        let provider = OxcSemanticProvider::file_scope();
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, "const x = 1;").unwrap();

        // Type info is not yet implemented
        let result = provider.get_type(&file_path, ByteRange::new(6, 7));
        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    // VFS (Virtual FileSystem) tests

    #[test]
    fn test_file_scope_with_memory_fs() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create a file in the memory filesystem
        let file = fs_root.join("test.ts").unwrap();
        let content = "const x = 1;\nconst y = x + 2;";
        file.create_file()
            .unwrap()
            .write_all(content.as_bytes())
            .unwrap();

        let provider = OxcSemanticProvider::file_scope_with_fs(fs_root);
        assert_eq!(provider.mode(), ProviderMode::FileScope);

        // Use a virtual path for the file
        let file_path = PathBuf::from("test.ts");

        // Process the file
        let result = provider.notify_file_processed(&file_path, content);
        assert!(result.is_ok());
        assert_eq!(provider.cached_file_count(), 1);

        // Get definition using the _with_content method (bypasses read_file)
        let def_result = provider.get_definition_with_content(
            &file_path,
            content,
            ByteRange::new(6, 7),
            language_core::DefinitionOptions::default(),
        );
        assert!(def_result.is_ok());
        assert!(def_result.unwrap().is_some());

        // Find references using the _with_content method
        let refs_result =
            provider.find_references_with_content(&file_path, content, ByteRange::new(6, 7));
        assert!(refs_result.is_ok());
        assert!(!refs_result.unwrap().is_empty());
    }

    #[test]
    fn test_workspace_scope_with_memory_fs() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create files in the memory filesystem
        fs_root.join("src").unwrap().create_dir().unwrap();

        let utils_content = "export function add(a, b) { return a + b; }";
        fs_root
            .join("src/utils.ts")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(utils_content.as_bytes())
            .unwrap();

        let main_content = "import { add } from './utils';\nconst result = add(1, 2);";
        fs_root
            .join("src/main.ts")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(main_content.as_bytes())
            .unwrap();

        let workspace_root = PathBuf::from("/virtual/workspace");
        let provider = OxcSemanticProvider::workspace_scope_with_fs(workspace_root, fs_root);
        assert_eq!(provider.mode(), ProviderMode::WorkspaceScope);

        // Process the utils file
        let utils_path = PathBuf::from("src/utils.ts");
        let result = provider.notify_file_processed(&utils_path, utils_content);
        assert!(result.is_ok());

        // Process the main file
        let main_path = PathBuf::from("src/main.ts");
        let result = provider.notify_file_processed(&main_path, main_content);
        assert!(result.is_ok());

        assert_eq!(provider.cached_file_count(), 2);

        // Get definition of 'add' in utils.ts
        let def_result = provider.get_definition_with_content(
            &utils_path,
            utils_content,
            ByteRange::new(16, 19), // position of 'add'
            language_core::DefinitionOptions::default(),
        );
        assert!(def_result.is_ok());
        let def = def_result.unwrap();
        assert!(def.is_some());
        assert_eq!(def.unwrap().location.name, "add");
    }

    #[test]
    fn test_memory_fs_read_file() {
        use std::io::Write;
        use std::path::PathBuf;

        let fs_root = filesystem::memory_fs();

        // Create a file in the memory filesystem
        let content = "const hello = 'world';";
        fs_root
            .join("test.js")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(content.as_bytes())
            .unwrap();

        let provider = OxcSemanticProvider::file_scope_with_fs(fs_root);

        // The read_file method should work with virtual paths
        let file_path = PathBuf::from("test.js");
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
        fs_root
            .join("src/components")
            .unwrap()
            .create_dir()
            .unwrap();

        let content = "export const Button = () => {};";
        fs_root
            .join("src/components/Button.tsx")
            .unwrap()
            .create_file()
            .unwrap()
            .write_all(content.as_bytes())
            .unwrap();

        let provider = OxcSemanticProvider::file_scope_with_fs(fs_root);

        // Read the nested file
        let file_path = PathBuf::from("src/components/Button.tsx");
        let read_result = provider.read_file(&file_path);
        assert!(read_result.is_ok());
        assert_eq!(&*read_result.unwrap(), content);
    }
}
