//! Lazy-initialized semantic provider.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use language_core::{
    ByteRange, CallGraphOptions, CallGraphResult, DefinitionOptions, DefinitionResult, FlowOptions,
    FlowResult, MutationOptions, MutationsResult, ProviderMode, ReferencesResult, SemanticProvider,
    SemanticResult,
};
use vfs::VfsPath;

use crate::config::SemanticConfig;
use crate::factory::SemanticFactory;

/// A lazy-initialized semantic provider that creates the underlying
/// provider on first use.
///
/// This provider defers the creation of the actual semantic provider
/// until the first semantic operation is requested. This is useful for:
///
/// - Reducing startup time when semantic analysis may not be needed
/// - Automatically detecting the language from the first file processed
/// - Providing a simple default behavior (FileScope) without configuration
///
/// # Example
///
/// ```
/// use semantic_factory::{LazySemanticProvider, SemanticConfig};
/// use language_core::SemanticProvider;
/// use std::path::Path;
///
/// // Create a lazy provider with default (FileScope) configuration
/// let provider = LazySemanticProvider::new(SemanticConfig::default());
///
/// // The actual provider is created on first use
/// // provider.get_definition(Path::new("test.ts"), ByteRange::new(0, 5));
/// ```
pub struct LazySemanticProvider {
    /// One provider per language family, each created on first use: a step
    /// that looks up Python and TypeScript gets the Python provider for the
    /// `.py` files and the OXC one for the `.ts` files.
    inner: [OnceLock<Option<Arc<dyn SemanticProvider>>>; FAMILIES],
    config: SemanticConfig,
    /// Set before the provider exists; handed to it when it is created.
    entry_point_rules: std::sync::Mutex<Vec<language_core::EntryPointRule>>,
}

impl LazySemanticProvider {
    /// Create a new lazy semantic provider with the given configuration.
    pub fn new(config: SemanticConfig) -> Self {
        Self {
            inner: Default::default(),
            config,
            entry_point_rules: Default::default(),
        }
    }

    /// Create a lazy provider with default FileScope configuration.
    ///
    /// Uses the real filesystem (PhysicalFS) with the current directory as root.
    pub fn file_scope() -> Self {
        Self::new(SemanticConfig::file_scope())
    }

    /// Create a lazy provider with FileScope configuration and a custom virtual filesystem.
    ///
    /// This is useful for:
    /// - Testing with in-memory filesystems
    /// - Running in environments without real filesystem access (e.g., pg_ast_grep)
    ///
    /// # Arguments
    ///
    /// * `fs_root` - The virtual filesystem root to use for file operations
    ///
    /// # Example
    ///
    /// ```rust,ignore
    /// use semantic_factory::LazySemanticProvider;
    /// use language_core::{MemoryFS, VfsPath};
    /// use std::io::Write;
    ///
    /// // Create in-memory filesystem
    /// let memory_fs: VfsPath = MemoryFS::new().into();
    /// let file = memory_fs.join("test.ts").unwrap();
    /// file.create_file().unwrap().write_all(b"const x = 1;").unwrap();
    ///
    /// // Create provider with memory filesystem
    /// let provider = LazySemanticProvider::file_scope_with_fs(memory_fs);
    /// ```
    pub fn file_scope_with_fs(fs_root: VfsPath) -> Self {
        Self::new(SemanticConfig::file_scope_with_fs(fs_root))
    }

    /// Create a lazy provider with WorkspaceScope configuration.
    ///
    /// Uses the real filesystem (PhysicalFS) with the workspace root.
    pub fn workspace_scope(root: std::path::PathBuf) -> Self {
        Self::new(SemanticConfig::workspace_scope(root))
    }

    /// Workspace scope with a type source (`SemanticTypes::Ts7`: the
    /// TypeScript 7 checker).
    pub fn workspace_scope_with_types(
        root: std::path::PathBuf,
        types: crate::config::SemanticTypes,
    ) -> Self {
        Self::new(SemanticConfig::workspace_scope(root).with_types(types))
    }

    /// Create a lazy provider with WorkspaceScope configuration and a custom virtual filesystem.
    ///
    /// # Arguments
    ///
    /// * `workspace_root` - The workspace root path for module resolution
    /// * `fs_root` - The virtual filesystem root to use for file operations
    pub fn workspace_scope_with_fs(workspace_root: std::path::PathBuf, fs_root: VfsPath) -> Self {
        Self::new(SemanticConfig::workspace_scope_with_fs(
            workspace_root,
            fs_root,
        ))
    }

    /// Get or create the underlying provider for the given language.
    /// Returns None for unsupported languages without touching the OnceLock,
    /// so unsupported files (json, yaml, etc.) remain no-ops and don't poison
    /// the lock for subsequent supported files.
    fn get_or_init(&self, language: &str) -> Option<&Arc<dyn SemanticProvider>> {
        if !SemanticFactory::supports_language(language) {
            return None;
        }
        self.inner[family(language)?]
            .get_or_init(|| {
                let provider = SemanticFactory::create(language, self.config.clone())?;
                let provider = match (&self.config.scope, &self.config.fs_root) {
                    (crate::config::SemanticScope::WorkspaceScope { root }, None) => {
                        crate::answer_cache::wrap(
                            provider,
                            root,
                            family(language)?,
                            format!("{:?}", self.config),
                        )
                    }
                    _ => provider,
                };
                let rules = self
                    .entry_point_rules
                    .lock()
                    .map(|r| r.clone())
                    .unwrap_or_default();
                if !rules.is_empty() {
                    provider.set_entry_point_rules(rules);
                }
                Some(provider)
            })
            .as_ref()
    }

    /// The providers created so far.
    fn created(&self) -> impl Iterator<Item = &Arc<dyn SemanticProvider>> {
        self.inner.iter().filter_map(|slot| slot.get()?.as_ref())
    }

    /// Whether any provider has been created yet.
    #[cfg(test)]
    fn initialized(&self) -> bool {
        self.inner.iter().any(|slot| slot.get().is_some())
    }

    /// Detect language from file extension.
    fn detect_language(file_path: &Path) -> &'static str {
        match file_path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_lowercase())
            .as_deref()
        {
            // TODO: probably a duplicate code? should we consolidate all the language detection code into one place?
            Some("js" | "mjs" | "cjs") => "javascript",
            Some("ts" | "mts" | "cts") => "typescript",
            Some("jsx") => "jsx",
            Some("tsx") => "tsx",
            Some("py" | "pyi") => "python",
            Some("rs") => "rust",
            Some("css") => "css",
            Some("html" | "htm") => "html",
            Some("json") => "json",
            Some("yaml" | "yml") => "yaml",
            Some("md" | "markdown") => "markdown",
            _ => "unknown",
        }
    }
}

impl std::fmt::Debug for LazySemanticProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LazySemanticProvider")
            .field(
                "initialized",
                &self
                    .inner
                    .iter()
                    .filter(|slot| slot.get().is_some())
                    .count(),
            )
            .field("config", &self.config)
            .finish()
    }
}

impl SemanticProvider for LazySemanticProvider {
    fn prepare(&self, files: &[PathBuf]) {
        let mut by_language: Vec<(&'static str, Vec<PathBuf>)> = Vec::new();
        for file in files {
            let lang = Self::detect_language(file);
            match by_language.iter_mut().find(|(l, _)| *l == lang) {
                Some((_, group)) => group.push(file.clone()),
                None => by_language.push((lang, vec![file.clone()])),
            }
        }
        for (lang, group) in by_language {
            if let Some(provider) = self.get_or_init(lang) {
                provider.prepare(&group);
            }
        }
    }

    fn get_definition(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.get_definition(file_path, range, options),
            None => Ok(None), // Unsupported language
        }
    }

    fn find_references(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.find_references(file_path, range),
            None => Ok(ReferencesResult::new()), // Unsupported language
        }
    }

    fn types_unavailable(&self, file_path: &Path) -> Option<String> {
        let lang = Self::detect_language(file_path);
        self.get_or_init(lang)?.types_unavailable(file_path)
    }

    fn get_type(&self, file_path: &Path, range: ByteRange) -> SemanticResult<Option<String>> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.get_type(file_path, range),
            None => Ok(None), // Unsupported language
        }
    }

    fn get_data_flow(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.get_data_flow(file_path, range, options),
            None => Ok(FlowResult::default()), // Unsupported language
        }
    }

    fn get_call_graph(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.get_call_graph(file_path, range, options),
            None => Ok(CallGraphResult::default()), // Unsupported language
        }
    }

    fn get_mutations(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.get_mutations(file_path, range, options),
            None => Ok(MutationsResult::default()), // Unsupported language
        }
    }

    fn set_entry_point_rules(&self, rules: Vec<language_core::EntryPointRule>) {
        for provider in self.created() {
            provider.set_entry_point_rules(rules.clone());
        }
        if let Ok(mut kept) = self.entry_point_rules.lock() {
            *kept = rules;
        }
    }

    fn entry_point_rules(&self) -> Vec<language_core::EntryPointRule> {
        self.entry_point_rules
            .lock()
            .map(|kept| kept.clone())
            .unwrap_or_default()
    }

    fn get_entry_points(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<Vec<language_core::EntryPoint>> {
        match self.get_or_init(Self::detect_language(file_path)) {
            Some(provider) => provider.get_entry_points(file_path, range),
            None => Err(unsupported_language("entryPoints", file_path)),
        }
    }

    fn list_entry_points(
        &self,
        language: &str,
    ) -> SemanticResult<Vec<language_core::FunctionEntryPoints>> {
        match self.get_or_init(language) {
            Some(provider) => provider.list_entry_points(language),
            None => Err(language_core::SemanticError::Unsupported {
                operation: "entryPoints".to_string(),
                reason: format!("{language} has no semantic analysis"),
            }),
        }
    }

    fn resolve_module(
        &self,
        from_file: &Path,
        specifier: &str,
    ) -> SemanticResult<Option<std::path::PathBuf>> {
        match self.get_or_init(Self::detect_language(from_file)) {
            Some(provider) => provider.resolve_module(from_file, specifier),
            None => Err(unsupported_language("resolveModule", from_file)),
        }
    }

    fn resolve_export(
        &self,
        module_path: &Path,
        export_name: &str,
    ) -> SemanticResult<Option<language_core::DefinitionResult>> {
        match self.get_or_init(Self::detect_language(module_path)) {
            Some(provider) => provider.resolve_export(module_path, export_name),
            None => Err(unsupported_language("resolveExport", module_path)),
        }
    }

    fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &language_core::SpecifierOptions,
    ) -> SemanticResult<Option<String>> {
        match self.get_or_init(Self::detect_language(from_file)) {
            Some(provider) => provider.specifier_for(from_file, target, options),
            None => Err(unsupported_language("specifierFor", from_file)),
        }
    }

    fn importers(&self, target: &Path) -> SemanticResult<language_core::ImportersResult> {
        // CSS modules and JSON have no provider of their own, but JavaScript
        // imports them. Use that provider even if Python or Rust ran first.
        match self
            .get_or_init(Self::detect_language(target))
            .or_else(|| self.get_or_init("typescript"))
        {
            Some(provider) => provider.importers(target),
            None => Ok(language_core::ImportersResult::default()),
        }
    }

    fn imports(&self, file: &Path) -> SemanticResult<Vec<language_core::Import>> {
        match self.get_or_init(Self::detect_language(file)) {
            Some(provider) => provider.imports(file),
            // A module no provider analyzes (a CSS module, JSON) imports no
            // workspace modules: no edges, so a crawl of the graph walks on.
            None => Ok(Vec::new()),
        }
    }

    fn public_specifiers(&self, file: &Path) -> SemanticResult<Vec<String>> {
        match self.get_or_init(Self::detect_language(file)) {
            Some(provider) => provider.public_specifiers(file),
            None => Err(unsupported_language("publicSpecifiers", file)),
        }
    }

    fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        let lang = Self::detect_language(file_path);
        match self.get_or_init(lang) {
            Some(provider) => provider.notify_file_processed(file_path, content),
            None => Ok(()), // Unsupported language - no-op
        }
    }

    fn snapshot_content(&self, file_path: &Path) -> Option<std::sync::Arc<str>> {
        self.get_or_init(Self::detect_language(file_path))?
            .snapshot_content(file_path)
    }

    fn supports_language(&self, lang: &str) -> bool {
        SemanticFactory::supports_language(lang)
    }

    fn mode(&self) -> ProviderMode {
        // Return the mode based on config, even if not yet initialized
        match &self.config.scope {
            crate::config::SemanticScope::FileScope => ProviderMode::FileScope,
            crate::config::SemanticScope::WorkspaceScope { .. } => ProviderMode::WorkspaceScope,
        }
    }
}

/// Language families with a provider of their own. JavaScript and its
/// dialects share one: a `.ts` file imports `.js` and `.tsx` ones.
const FAMILIES: usize = 3;

fn family(language: &str) -> Option<usize> {
    match language.to_lowercase().as_str() {
        "javascript" | "typescript" | "js" | "ts" | "jsx" | "tsx" | "mjs" | "cjs" => Some(0),
        "python" | "py" => Some(1),
        "rust" | "rs" => Some(2),
        _ => None,
    }
}

// Implement Send + Sync for LazySemanticProvider
// OnceLock is already Send + Sync, and Arc<dyn SemanticProvider> is Send + Sync
unsafe impl Send for LazySemanticProvider {}
unsafe impl Sync for LazySemanticProvider {}

fn unsupported_language(operation: &str, path: &Path) -> language_core::SemanticError {
    language_core::SemanticError::Unsupported {
        operation: operation.to_string(),
        reason: format!(
            "no semantic provider handles {} (JavaScript, TypeScript and Python are supported)",
            path.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_lazy_provider_not_initialized_until_use() {
        let provider = LazySemanticProvider::file_scope();
        assert!(!provider.initialized());
    }

    #[test]
    fn test_lazy_provider_initializes_on_first_use() {
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, "const x = 1;").unwrap();

        let provider = LazySemanticProvider::file_scope();

        // Not initialized yet
        assert!(!provider.initialized());

        // Trigger initialization
        let _ = provider.get_definition(
            &file_path,
            ByteRange::new(6, 7),
            DefinitionOptions::default(),
        );

        // Now initialized
        assert!(provider.initialized());
    }

    #[test]
    fn test_lazy_provider_returns_none_for_unsupported() {
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.css");
        fs::write(&file_path, ".body { color: red; }").unwrap();

        let provider = LazySemanticProvider::file_scope();
        let result = provider.get_definition(
            &file_path,
            ByteRange::new(0, 5),
            DefinitionOptions::default(),
        );

        assert!(result.is_ok());
        assert!(result.unwrap().is_none());
    }

    #[test]
    fn test_detect_language() {
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.js")),
            "javascript"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.ts")),
            "typescript"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.jsx")),
            "jsx"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.tsx")),
            "tsx"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.py")),
            "python"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.pyi")),
            "python"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.css")),
            "css"
        );
        assert_eq!(
            LazySemanticProvider::detect_language(Path::new("test.unknown")),
            "unknown"
        );
    }

    #[test]
    fn test_lazy_provider_mode() {
        let file_provider = LazySemanticProvider::file_scope();
        assert_eq!(file_provider.mode(), ProviderMode::FileScope);

        let workspace_provider =
            LazySemanticProvider::workspace_scope(std::path::PathBuf::from("/tmp"));
        assert_eq!(workspace_provider.mode(), ProviderMode::WorkspaceScope);
    }

    #[test]
    fn test_lazy_provider_supports_language() {
        let provider = LazySemanticProvider::file_scope();
        assert!(provider.supports_language("javascript"));
        assert!(provider.supports_language("typescript"));
        assert!(provider.supports_language("python"));
        assert!(!provider.supports_language("css"));
    }

    #[test]
    fn test_lazy_provider_initializes_for_python() {
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.py");
        fs::write(&file_path, "x = 1").unwrap();

        let provider = LazySemanticProvider::file_scope();

        // Not initialized yet
        assert!(!provider.initialized());

        // Trigger initialization with Python file
        let _ = provider.get_definition(
            &file_path,
            ByteRange::new(0, 1),
            DefinitionOptions::default(),
        );

        // Now initialized
        assert!(provider.initialized());
    }

    #[test]
    fn test_unsupported_file_first_does_not_poison_lock() {
        let dir = TempDir::new().unwrap();
        let json_path = dir.path().join("config.json");
        let ts_path = dir.path().join("test.ts");
        fs::write(&json_path, r#"{"key": "value"}"#).unwrap();
        fs::write(&ts_path, "const x = 1;").unwrap();

        let provider = LazySemanticProvider::file_scope();

        // Process unsupported file first — should be a no-op
        let result = provider.notify_file_processed(&json_path, r#"{"key": "value"}"#);
        assert!(result.is_ok());
        // OnceLock should NOT be initialized
        assert!(!provider.initialized());

        // Now process a supported file — should initialize the provider
        let result =
            provider.get_definition(&ts_path, ByteRange::new(6, 7), DefinitionOptions::default());
        assert!(result.is_ok());
        // OnceLock should now be initialized
        assert!(provider.initialized());
    }

    #[test]
    fn each_language_gets_its_own_provider_whichever_comes_first() {
        let dir = TempDir::new().unwrap();
        let py = dir.path().join("a.py");
        let ts = dir.path().join("b.ts");
        fs::write(&py, "x = 1").unwrap();
        fs::write(&ts, "const x = 1;").unwrap();

        let provider = LazySemanticProvider::file_scope();
        provider.notify_file_processed(&py, "x = 1").unwrap();
        provider.notify_file_processed(&ts, "const x = 1;").unwrap();

        let python = provider.get_or_init("python").unwrap();
        assert!(python.supports_language("python"));
        assert!(!python.supports_language("typescript"));
        let typescript = provider.get_or_init("typescript").unwrap();
        assert!(typescript.supports_language("typescript"));
        assert!(!typescript.supports_language("python"));
        // The JavaScript dialects share one provider.
        assert!(Arc::ptr_eq(
            typescript,
            provider.get_or_init("javascript").unwrap()
        ));
    }
}
