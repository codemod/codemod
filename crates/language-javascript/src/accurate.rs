//! Accurate mode implementation for workspace-wide lazy indexing.

use crate::cache::{
    ExportedSymbol, FileSymbols, ImportedSymbol, Symbol, SymbolCache, EXPORT_EQUALS,
};
use crate::dataflow::{CallFact, CalleeFact, FileFlow, FlowCache};
use crate::error::JsSemanticError;
use crate::flow_query::{self, CallerIndexSlot, FlowHost};
use crate::oxc_adapter::{analyze, find_symbol_at_range};
use crate::ts_api::{self, TsDecl, TsTypes};
use crate::vfs_fs::VfsFileSystem;
use crate::workspace_packages::{self, normalize_lexically, BuildLayout, WorkspacePackages};
use language_core::{
    filesystem, ByteRange, CallGraphOptions, CallGraphResult, DefinitionKind, DefinitionOptions,
    DefinitionResult, EntryPoint, EntryPointRule, FileReferences, FlowOptions, FlowResult,
    FunctionEntry, FunctionRef, MutationOptions, MutationsResult, ReferencesResult, SemanticResult,
    SpecifierOptions, SpecifierStyle, SymbolLocation, UnparsedFile,
};
use oxc_resolver::{
    Resolution, ResolveError, ResolveOptions, Resolver, ResolverGeneric, TsconfigDiscovery,
    TsconfigOptions, TsconfigReferences,
};
use parking_lot::RwLock;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use vfs::{VfsFileType, VfsPath};

/// Strategy for discovering workspace files during indexing.
///
/// The choice depends entirely on where the source of truth lives:
///
/// - Use [`WorkspaceWalker::Ignore`] when the fs_root is a real disk
///   (the CLI's `PhysicalFS`). `.gitignore` is honored, hidden
///   directories are skipped — the sensible default for on-disk codemod
///   runs.
/// - Use [`WorkspaceWalker::Vfs`] when the fs_root is a virtual
///   filesystem (e.g. pg_ast_grep's `MemoryFS` seeded from a database
///   manifest). `ignore::WalkBuilder` can't see entries that only exist
///   in memory, so we recurse through `VfsPath::read_dir` instead.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WorkspaceWalker {
    #[default]
    Ignore,
    Vfs,
}

/// Module-resolution pair (primary + fallback) dispatched by the backing
/// storage. The real-disk variant is the historical default; the VFS
/// variant wires a [`VfsFileSystem`] into [`oxc_resolver::ResolverGeneric`]
/// so tsconfig discovery, `extends` chains, path aliases, and target
/// existence checks all observe the virtual filesystem instead of the
/// real disk. Needed for pg_ast_grep, which runs the analyzer against a
/// `MemoryFS` seeded from a database snapshot at a specific commit.
///
/// `nearest` discovers the tsconfig closest to the importing file. It is
/// consulted for bare specifiers the primary (root-tsconfig) resolver
/// can't resolve, so `paths` declared in a nested tsconfig (e.g.
/// `packages/tsconfig.json` in a monorepo whose root tsconfig only covers
/// tooling) still apply.
/// tsconfig `paths`: each alias pattern with its target patterns.
type TsconfigPaths = Vec<(String, Vec<String>)>;

enum DualResolver {
    Physical {
        primary: Resolver,
        fallback: Resolver,
        nearest: Resolver,
    },
    Vfs {
        primary: ResolverGeneric<VfsFileSystem>,
        fallback: ResolverGeneric<VfsFileSystem>,
        nearest: ResolverGeneric<VfsFileSystem>,
    },
}

impl DualResolver {
    fn options(&self) -> &ResolveOptions {
        match self {
            Self::Physical { primary, .. } => primary.options(),
            Self::Vfs { primary, .. } => primary.options(),
        }
    }

    /// The existing 2.1 compatibility resolver disables extension aliases.
    fn is_2_1_compatible(&self) -> bool {
        self.options().extension_alias.is_empty()
    }

    fn resolve_primary(
        &self,
        directory: &Path,
        specifier: &str,
    ) -> Result<Resolution, ResolveError> {
        match self {
            Self::Physical { primary, .. } => primary.resolve(directory, specifier),
            Self::Vfs { primary, .. } => primary.resolve(directory, specifier),
        }
    }

    fn resolve_fallback(
        &self,
        directory: &Path,
        specifier: &str,
    ) -> Result<Resolution, ResolveError> {
        match self {
            Self::Physical { fallback, .. } => fallback.resolve(directory, specifier),
            Self::Vfs { fallback, .. } => fallback.resolve(directory, specifier),
        }
    }

    fn resolve_nearest_tsconfig(
        &self,
        directory: &Path,
        specifier: &str,
    ) -> Result<Resolution, ResolveError> {
        match self {
            Self::Physical { nearest, .. } => nearest.resolve(directory, specifier),
            Self::Vfs { nearest, .. } => nearest.resolve(directory, specifier),
        }
    }

    /// The `paths` of the tsconfig file at `path` (after `extends`), with
    /// the directory relative targets are resolved against. None when there
    /// is no such file.
    fn tsconfig_paths(&self, path: &Path) -> Option<(PathBuf, TsconfigPaths)> {
        let tsconfig = match self {
            Self::Physical { nearest, .. } => nearest.resolve_tsconfig(path),
            Self::Vfs { nearest, .. } => nearest.resolve_tsconfig(path),
        }
        .ok()?;
        let base = tsconfig
            .compiler_options
            .base_url
            .clone()
            .unwrap_or_else(|| path.parent().unwrap_or(path).to_path_buf());
        let paths = tsconfig
            .compiler_options
            .paths
            .as_ref()
            .map(|paths| {
                paths
                    .iter()
                    .map(|(key, targets)| (key.clone(), targets.clone()))
                    .collect()
            })
            .unwrap_or_default();
        Some((base, paths))
    }
}

/// Accurate semantic analyzer with workspace-wide lazy indexing.
pub struct AccurateAnalyzer {
    /// Symbol cache for indexed files
    cache: SymbolCache,
    /// Workspace root directory
    workspace_root: PathBuf,
    /// Module resolver pair (primary with tsconfig, plus a tsconfig-free
    /// fallback for relative imports when tsconfig `extends` is broken).
    resolver: DualResolver,
    /// Files that have been fully indexed
    indexed_files: RwLock<HashSet<PathBuf>>,
    /// Files currently being indexed (to prevent cycles)
    indexing_in_progress: RwLock<HashSet<PathBuf>>,
    /// Virtual filesystem root for file operations
    fs_root: VfsPath,
    /// Strategy for discovering workspace files during bulk indexing.
    walker: WorkspaceWalker,
    /// Value-flow facts per file, built on the first data-flow or call-graph query.
    flows: FlowCache,
    /// Every call in the workspace, built on the first callers query.
    callers: CallerIndexSlot,
    /// Every module reference in the workspace, by the file it resolves to:
    /// built on the first `importers()` query and kept, like the callers
    /// table, so files rewritten later in the run still count as importers.
    importers_index: language_flow::once::BuildOnce<ImportersIndex>,
    /// Files that failed to parse, with the parser's message. A file here is
    /// not parsed again until new content for it arrives through `process_file`.
    parse_errors: RwLock<HashMap<PathBuf, String>>,
    /// Set once a query needs facts for every workspace file (the callers
    /// table): from then on, indexing a file builds its facts in the same parse.
    flow_everywhere: AtomicBool,
    /// `canonicalize()` results, so a path is resolved once per run rather
    /// than on every lookup. Only successes are kept: a path that does not
    /// exist yet is tried again.
    canonical_paths: RwLock<HashMap<PathBuf, PathBuf>>,
    /// Files whose content could not be read; not tried again until `clear()`.
    unreadable_files: RwLock<HashSet<PathBuf>>,
    /// Workspace packages by name, read on the first bare specifier the
    /// resolver cannot find (no `node_modules`, or an unbuilt `dist/`).
    workspace_packages: RwLock<Option<Arc<WorkspacePackages>>>,
    build_layouts: RwLock<HashMap<PathBuf, BuildLayout>>,
    /// `resolve_import` answers by (importing directory, specifier, name). Emptied
    /// whenever a file gets new content, since exports may have moved.
    import_targets: RwLock<HashMap<ImportKey, Option<(PathBuf, ByteRange)>>>,
    /// `resolve_module` answers by (importing directory, specifier).
    module_paths: RwLock<HashMap<(PathBuf, String), Option<PathBuf>>>,
    /// `declaration_file` answers by module: each reads files and
    /// `package.json`s, and a type lookup asks for every import it crosses.
    declaration_files: RwLock<HashMap<PathBuf, Option<PathBuf>>>,
    /// The TypeScript checker, found on first use (spike: `ts_api`).
    types: std::sync::OnceLock<Option<TsTypes>>,
    /// Types were turned on (`types: "ts7"`).
    types_enabled: AtomicBool,
    /// Why types are on but no checker answers, for `get_type` to say.
    types_unavailable: std::sync::OnceLock<String>,
    /// Texts the run told this analyzer about, for the TypeScript checker.
    type_texts: Arc<ts_api::FileTexts>,
    /// The rules given to `entryPoints(lang, { rules })`.
    entry_point_rules: RwLock<Vec<EntryPointRule>>,
    /// By package directory: the declarations its public entry modules
    /// export (file, name range), with each one's label (`@acme/ui#Button`).
    package_exports: RwLock<HashMap<PathBuf, Arc<PackageExports>>>,
    /// Set for a provider whose state is kept for the next provider of the
    /// same workspace (see [`crate::kept`]): what it is kept under, and the
    /// walk it started with.
    kept: Option<KeptInfo>,
    /// Symbols and texts an earlier provider left (see [`crate::kept`]): a
    /// file is taken from here instead of parsed when its text is the same.
    pool: RwLock<HashMap<PathBuf, crate::kept::Pooled>>,
    /// The workspace's script files, walked once when the provider started,
    /// for a provider whose state is kept. Answers describe the workspace as
    /// it was when the step started, so a file written later is not walked
    /// to (it is still read when a lookup reaches it).
    catalog: Option<Arc<Vec<PathBuf>>>,
    /// Complete once all catalog paths have been tried. The live symbol
    /// cache still supplies the domain (including dependencies added later).
    catalog_indexed: parking_lot::Mutex<bool>,
    #[cfg(test)]
    exhaustive_calls: bool,
    /// The cache generation at which every re-export source of the cached
    /// files was last known to be cached (see `index_reexport_sources`).
    reexports_closed_at: std::sync::atomic::AtomicU64,
}

/// What a kept provider's state is kept under (see [`crate::kept`]).
struct KeptInfo {
    key: crate::kept::Key,
    epoch: u64,
    walk: Arc<crate::kept::Walk>,
}

/// Importing file's directory, module specifier, export name.
type ImportKey = (PathBuf, String, String);

/// How many files workspace analyses parsed for their symbols, for tests.
pub(crate) static PARSES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(test)]
thread_local! {
    /// Search every file for references, as before the name postings.
    static POSTINGS_OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// How many reference searches fell back to every file.
    static REFERENCE_FALLBACKS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Whether reference searches skip the name postings (tests compare both).
fn postings_off() -> bool {
    #[cfg(test)]
    {
        POSTINGS_OFF.with(|off| off.get())
    }
    #[cfg(not(test))]
    {
        false
    }
}

impl AccurateAnalyzer {
    /// Create a new accurate analyzer for a workspace.
    ///
    /// Uses the real filesystem (PhysicalFS) with the workspace root.
    #[allow(dead_code)]
    pub fn new(workspace_root: PathBuf) -> Self {
        // Canonicalize workspace root to handle symlinks (e.g., /var -> /private/var on macOS)
        let canonical_root = workspace_root
            .canonicalize()
            .unwrap_or_else(|_| workspace_root.clone());
        let fs_root = filesystem::physical_path(&canonical_root);
        Self::new_with_fs(canonical_root, fs_root)
    }

    /// Create a new accurate analyzer with a custom virtual filesystem.
    ///
    /// # Arguments
    ///
    /// * `workspace_root` - The workspace root path for module resolution
    /// * `fs_root` - The virtual filesystem root to use for file operations
    pub fn new_with_fs(workspace_root: PathBuf, fs_root: VfsPath) -> Self {
        Self::new_with_fs_and_walker(workspace_root, fs_root, WorkspaceWalker::default())
    }

    /// Create a new accurate analyzer with a custom virtual filesystem and
    /// an explicit workspace walker strategy. Pick [`WorkspaceWalker::Vfs`]
    /// when `fs_root` is a MemoryFS (or any other virtual fs whose entries
    /// aren't visible on disk). Under `Vfs`, tsconfig discovery and all
    /// `oxc_resolver` file I/O go through `fs_root` as well — drop
    /// tsconfig blobs into that VFS before instantiating the analyzer and
    /// path aliases / `extends` chains will resolve correctly.
    pub fn new_with_fs_and_walker(
        workspace_root: PathBuf,
        fs_root: VfsPath,
        walker: WorkspaceWalker,
    ) -> Self {
        let resolver = Self::build_resolver(&workspace_root, &fs_root, walker, true);

        Self {
            cache: SymbolCache::new(),
            workspace_root,
            resolver,
            indexed_files: RwLock::new(HashSet::new()),
            indexing_in_progress: RwLock::new(HashSet::new()),
            fs_root,
            walker,
            flows: FlowCache::default(),
            callers: CallerIndexSlot::default(),
            importers_index: Default::default(),
            parse_errors: RwLock::new(HashMap::new()),
            flow_everywhere: AtomicBool::new(false),
            canonical_paths: RwLock::new(HashMap::new()),
            unreadable_files: RwLock::new(HashSet::new()),
            workspace_packages: RwLock::new(None),
            build_layouts: RwLock::new(HashMap::new()),
            import_targets: RwLock::new(HashMap::new()),
            module_paths: RwLock::new(HashMap::new()),
            declaration_files: RwLock::new(HashMap::new()),
            types: std::sync::OnceLock::new(),
            types_enabled: AtomicBool::new(false),
            types_unavailable: std::sync::OnceLock::new(),
            type_texts: Default::default(),
            entry_point_rules: Default::default(),
            package_exports: Default::default(),
            kept: None,
            pool: Default::default(),
            catalog: None,
            catalog_indexed: Default::default(),
            #[cfg(test)]
            exhaustive_calls: false,
            reexports_closed_at: std::sync::atomic::AtomicU64::new(u64::MAX),
        }
    }

    /// Keep this provider's state for the next provider of the same
    /// workspace and settings, and take what the previous one kept (see
    /// [`crate::kept`]). Call it after the settings (types, 2.1
    /// resolution), before the first query. Only for a workspace on the real
    /// filesystem, walked with ignore rules.
    pub fn keep_between_providers(&mut self) {
        if !matches!(self.walker, WorkspaceWalker::Ignore) {
            return;
        }
        let key = crate::kept::Key {
            root: self.workspace_root.clone(),
            resolution_2_1: self.resolver.is_2_1_compatible(),
        };
        let types = self.types_enabled.load(Ordering::Relaxed);
        let epoch = crate::kept::epoch();
        let walk = Arc::new(crate::kept::Walk::read(&self.workspace_root));
        if let Some(state) = crate::kept::take(&key) {
            let crate::kept::State {
                files,
                flows,
                types: types_then,
                walk: then,
                derived,
            } = state;
            // Facts are looked up by a hash of the text: always safe to keep.
            self.flows = flows;
            let unchanged = then.unchanged(&walk, |path| {
                files.get(path).map(|(_, text)| Arc::clone(text))
            });
            *self.pool.get_mut() = files;
            if unchanged {
                *self.module_paths.get_mut() = derived.module_paths;
                *self.declaration_files.get_mut() = derived.declaration_files;
                // The callers table holds the calls types found.
                if types_then == types {
                    self.callers.offer(derived.callers);
                }
                if let Some(importers) = derived.importers {
                    self.importers_index.offer(importers);
                }
            }
        }
        self.catalog = Some(Arc::new(walk.scripts()));
        self.kept = Some(KeptInfo { key, epoch, walk });
    }

    /// The pooled symbols and text of `path` if its text is `content`. The
    /// entry leaves the pool either way: a stale one is never used.
    fn take_pooled(&self, path: &Path, content: &str) -> Option<crate::kept::Pooled> {
        self.kept.as_ref()?;
        let pooled = self.pool.write().remove(path)?;
        (*pooled.1 == *content).then_some(pooled)
    }

    /// The resolvers for `walker`. `alias`: `./a.js` also names `./a.ts`
    /// (and the other TypeScript extensions), as TypeScript ESM imports do.
    fn build_resolver(
        workspace_root: &Path,
        fs_root: &VfsPath,
        walker: WorkspaceWalker,
        alias: bool,
    ) -> DualResolver {
        match walker {
            WorkspaceWalker::Ignore => Self::build_physical_resolver(workspace_root, alias),
            WorkspaceWalker::Vfs => Self::build_vfs_resolver(workspace_root, fs_root, alias),
        }
    }

    /// Resolve modules as codemod 2.1 did, for 2.1 compatibility mode: no
    /// extension alias, so `./a.js` names only `a.js` (and `a.js.ts` and
    /// the like), not `a.ts`. Call it before the first query.
    pub fn use_2_1_resolution(&mut self) {
        self.resolver =
            Self::build_resolver(&self.workspace_root, &self.fs_root, self.walker, false);
        self.import_targets.write().clear();
        self.module_paths.write().clear();
        self.flows.use_2_1_syntax();
    }

    /// Build the real-disk resolver pair. Keeps the historical behavior:
    /// tsconfig is discovered on real disk via `PathBuf::exists`, and the
    /// fallback strips tsconfig entirely so relative imports still
    /// resolve even when `extends` points to a missing package.
    fn build_physical_resolver(workspace_root: &Path, alias: bool) -> DualResolver {
        let tsconfig_path = workspace_root.join("tsconfig.json");
        let tsconfig = if tsconfig_path.exists() {
            Some(TsconfigDiscovery::Manual(TsconfigOptions {
                config_file: tsconfig_path,
                references: TsconfigReferences::Auto,
            }))
        } else {
            Some(TsconfigDiscovery::Auto)
        };

        let primary = Resolver::new(ResolveOptions {
            tsconfig,
            ..resolve_options(alias)
        });
        let fallback = Resolver::new(resolve_options(alias));
        let nearest = Resolver::new(ResolveOptions {
            tsconfig: Some(TsconfigDiscovery::Auto),
            ..resolve_options(alias)
        });

        DualResolver::Physical {
            primary,
            fallback,
            nearest,
        }
    }

    /// Build a VFS-backed resolver pair. Tsconfig discovery checks the
    /// passed-in `fs_root` rather than real disk; when a
    /// `<workspace_root>/tsconfig.json` entry exists in the VFS, the
    /// primary resolver is configured to parse it through
    /// [`VfsFileSystem`]. The fallback remains VFS-backed too — any file
    /// the analyzer touches must live somewhere in `fs_root`, including
    /// package.json siblings consulted during module resolution.
    fn build_vfs_resolver(workspace_root: &Path, fs_root: &VfsPath, alias: bool) -> DualResolver {
        let tsconfig = vfs_tsconfig_discovery(workspace_root, fs_root);

        let primary_opts = ResolveOptions {
            tsconfig,
            ..resolve_options(alias)
        };
        let fallback_opts = resolve_options(alias);

        let primary = ResolverGeneric::new_with_file_system(
            VfsFileSystem::with_root(fs_root.clone()),
            primary_opts,
        );
        let fallback = ResolverGeneric::new_with_file_system(
            VfsFileSystem::with_root(fs_root.clone()),
            fallback_opts,
        );
        let nearest = ResolverGeneric::new_with_file_system(
            VfsFileSystem::with_root(fs_root.clone()),
            ResolveOptions {
                tsconfig: Some(TsconfigDiscovery::Auto),
                ..resolve_options(alias)
            },
        );

        DualResolver::Vfs {
            primary,
            fallback,
            nearest,
        }
    }

    /// The canonical form of a path (symlinks resolved), or the path itself
    /// when it cannot be canonicalized.
    fn canonical_path(&self, path: &Path) -> PathBuf {
        if let Some(canonical) = self.canonical_paths.read().get(path) {
            return canonical.clone();
        }
        match path.canonicalize() {
            Ok(canonical) => {
                self.canonical_paths
                    .write()
                    .insert(path.to_path_buf(), canonical.clone());
                canonical
            }
            Err(_) => path.to_path_buf(),
        }
    }

    /// Read file content using the virtual filesystem.
    ///
    /// Path handling is dispatched by [`Self::walker`] because the two
    /// supported backings have opposite conventions:
    ///
    /// * [`WorkspaceWalker::Ignore`] pairs with a `PhysicalFS` rooted
    ///   at `workspace_root`. PhysicalFS rebases every path to its
    ///   root, so `/home/user/project/src/foo.ts` must be stripped
    ///   down to `src/foo.ts` before being joined — otherwise
    ///   PhysicalFS ends up reading `<root>/<root>/src/foo.ts`.
    ///
    /// * [`WorkspaceWalker::Vfs`] pairs with an in-memory VFS seeded
    ///   by pg_ast_grep at absolute sandboxed paths (e.g.
    ///   `/app/src/foo.ts`). Here the absolute form IS the storage
    ///   key; stripping `workspace_root` would cause every cross-file
    ///   `ensure_indexed` to miss, silently losing barrel re-export
    ///   chains (the insights/CLI parity bug we're fixing).
    fn read_file(&self, file_path: &Path) -> Result<String, JsSemanticError> {
        let vfs_path = self.vfs_path(file_path).ok_or_else(|| {
            JsSemanticError::Internal(format!("Failed to join path: {}", file_path.display()))
        })?;

        filesystem::read_to_string(&vfs_path)
            .map_err(|e| JsSemanticError::Internal(format!("Failed to read file: {}", e)))
    }

    /// Where a path lives in the analyzer's filesystem (see [`Self::read_file`]).
    fn vfs_path(&self, file_path: &Path) -> Option<VfsPath> {
        let path_str: std::borrow::Cow<str> = match self.walker {
            WorkspaceWalker::Ignore => {
                let relative_path = file_path
                    .strip_prefix(&self.workspace_root)
                    .unwrap_or(file_path);
                relative_path.to_string_lossy().into_owned().into()
            }
            WorkspaceWalker::Vfs => file_path.to_string_lossy(),
        };
        self.fs_root.join(&*path_str).ok()
    }

    /// Index a file and its dependencies lazily.
    fn ensure_indexed(&self, file_path: &Path) -> SemanticResult<()> {
        self.ensure_indexed_with(file_path, false)
    }

    /// Index a file and its dependencies lazily. `with_flow` also builds the
    /// file's value-flow facts from the same parse (its dependencies get
    /// theirs only when every file needs them, see `flow_everywhere`).
    fn ensure_indexed_with(&self, file_path: &Path, with_flow: bool) -> SemanticResult<()> {
        let canonical = self.canonical_path(file_path);

        // Claim the file. Another thread may be parsing it: that holds no
        // locks and waits on nothing, so wait for it to finish.
        let mut waits = 0u32;
        loop {
            if self.indexed_files.read().contains(&canonical) {
                return Ok(());
            }
            // A file that could not be read is never retried.
            if self.unreadable_files.read().contains(&canonical) {
                return Ok(());
            }
            // Known not to parse: say so again without re-reading it.
            if let Some(message) = self.parse_errors.read().get(&canonical) {
                return Err(JsSemanticError::ParseError {
                    path: canonical,
                    message: message.clone(),
                }
                .into());
            }
            if self.indexing_in_progress.write().insert(canonical.clone()) {
                break;
            }
            // A parse takes microseconds to milliseconds: yield first, then
            // sleep, so a long wait does not hold a core.
            waits += 1;
            if waits < 64 {
                std::thread::yield_now();
            } else {
                std::thread::sleep(std::time::Duration::from_micros(200));
            }
        }
        // If the parse panics, give the file up (as if unreadable) rather
        // than leave it claimed for threads waiting on it.
        let claim = Claim {
            analyzer: self,
            path: &canonical,
        };

        // Read and parse the file using the virtual filesystem
        let content = match self.read_file(&canonical) {
            Ok(content) => content,
            Err(error) => {
                std::mem::forget(claim);
                self.unreadable_files.write().insert(canonical.clone());
                self.indexing_in_progress.write().remove(&canonical);
                return Err(error.into());
            }
        };

        // The same text an earlier provider parsed: take its symbols (its
        // facts are in the facts cache, by the text's hash).
        if let Some((file_symbols, text)) = self.take_pooled(&canonical, &content) {
            std::mem::forget(claim);
            let imports: Vec<String> = file_symbols
                .imports
                .iter()
                .map(|import| import.module_specifier.clone())
                .collect();
            self.cache
                .insert_shared(canonical.clone(), file_symbols, text);
            self.indexed_files.write().insert(canonical.clone());
            self.indexing_in_progress.write().remove(&canonical);
            for specifier in &imports {
                if let Ok(resolved) = self.resolve_module(specifier, &canonical) {
                    let _ = self.ensure_indexed(&resolved);
                }
            }
            return Ok(());
        }

        let with_flow = with_flow || self.flow_everywhere.load(Ordering::Relaxed);
        PARSES.fetch_add(1, Ordering::Relaxed);
        let (file_symbols, flow) = match analyze(
            &canonical,
            &content,
            with_flow,
            self.resolver.is_2_1_compatible(),
        ) {
            Ok(analyzed) => analyzed,
            Err(error) => {
                if let JsSemanticError::ParseError { message, .. } = &error {
                    self.parse_errors
                        .write()
                        .insert(canonical.clone(), message.clone());
                }
                std::mem::forget(claim);
                self.indexing_in_progress.write().remove(&canonical);
                return Err(error.into());
            }
        };
        std::mem::forget(claim);
        let imports: Vec<String> = file_symbols
            .imports
            .iter()
            .map(|import| import.module_specifier.clone())
            .collect();

        // Store in cache and mark as indexed before following imports, so
        // an import cycle (or another thread) finds this file done.
        if let Some(flow) = flow {
            self.flows
                .insert(canonical.clone(), file_symbols.content_hash, flow);
        }
        self.cache.insert(canonical.clone(), file_symbols, content);
        self.indexed_files.write().insert(canonical.clone());
        self.indexing_in_progress.write().remove(&canonical);

        // Index imported files
        for specifier in &imports {
            if let Ok(resolved) = self.resolve_module(specifier, &canonical) {
                let _ = self.ensure_indexed(&resolved);
            }
        }

        Ok(())
    }

    /// Resolve a module specifier to a file path.
    ///
    /// Tries the primary resolver (with tsconfig) first. For relative or absolute
    /// specifiers, falls back to plain file-system resolution when the primary
    /// resolver fails — this handles cases where tsconfig `extends` references
    /// missing packages (e.g., when `node_modules` is not installed) which would
    /// otherwise break resolution of simple local imports like `./utils`.
    ///
    /// Bare specifiers (e.g., `lodash`, `@acme/utils`) are NOT retried with the
    /// tsconfig-free fallback because their resolution intentionally depends on
    /// tsconfig `paths` or `node_modules`. They are retried with the tsconfig
    /// nearest to the importing file, so nested `paths` aliases resolve.
    pub fn resolve_module(
        &self,
        specifier: &str,
        from_path: &Path,
    ) -> Result<PathBuf, JsSemanticError> {
        let from_dir = from_path.parent().unwrap_or(&self.workspace_root);
        let key = (from_dir.to_path_buf(), specifier.to_string());
        let remembered = self.module_paths.read().get(&key).cloned();
        let resolved = match remembered {
            Some(resolved) => resolved,
            None => {
                let resolved = self.resolve_module_uncached(specifier, from_path).ok();
                self.module_paths.write().insert(key, resolved.clone());
                resolved
            }
        };
        resolved.ok_or_else(|| JsSemanticError::ModuleResolution {
            specifier: specifier.to_string(),
            from_path: from_path.to_path_buf(),
        })
    }

    /// [`Self::resolve_module`] without the memo. The answer depends on the
    /// importing file's directory only; the resolvers cache what they read
    /// from disk, so remembering the answer changes nothing.
    fn resolve_module_uncached(
        &self,
        specifier: &str,
        from_path: &Path,
    ) -> Result<PathBuf, JsSemanticError> {
        let from_dir = from_path.parent().unwrap_or(&self.workspace_root);

        match self.resolver.resolve_primary(from_dir, specifier) {
            Ok(resolution) => Ok(resolution.into_path_buf()),
            Err(_) if specifier.starts_with('.') || specifier.starts_with('/') => {
                match self.resolver.resolve_fallback(from_dir, specifier) {
                    Ok(resolution) => Ok(resolution.into_path_buf()),
                    Err(_) => Err(JsSemanticError::ModuleResolution {
                        specifier: specifier.to_string(),
                        from_path: from_path.to_path_buf(),
                    }),
                }
            }
            Err(primary) => match self.resolver.resolve_nearest_tsconfig(from_dir, specifier) {
                Ok(resolution) => Ok(resolution.into_path_buf()),
                Err(_) => self
                    .resolve_unbuilt_self_reference(from_path, specifier, &primary)
                    .or_else(|| self.resolve_workspace_package(specifier))
                    .ok_or_else(|| JsSemanticError::ModuleResolution {
                        specifier: specifier.to_string(),
                        from_path: from_path.to_path_buf(),
                    }),
            },
        }
    }

    /// An exact self-reference whose root export names missing build output.
    /// Never search other export conditions or private subpaths for a source.
    fn resolve_unbuilt_self_reference(
        &self,
        from: &Path,
        specifier: &str,
        error: &ResolveError,
    ) -> Option<PathBuf> {
        if self.resolver.is_2_1_compatible()
            || !matches!(error, ResolveError::NotFound(missing) if missing == specifier)
        {
            return None;
        }
        let (mut dir, manifest) = self.package_manifest(&self.canonical_path(from))?;
        let conditions = &self.resolver.options().condition_names;
        let target = if let Some(target) =
            workspace_packages::self_export_target(&manifest, specifier, conditions)
        {
            target
        } else {
            // A package's private examples can have a separate manifest that
            // declares the enclosing package as a dependency. Use the checkout
            // only after normal resolution finds no built or installed package.
            let json: serde_json::Value = serde_json::from_str(&manifest).ok()?;
            if json.get("private").and_then(|private| private.as_bool()) != Some(true)
                || json.get("name").and_then(|name| name.as_str()) == Some(specifier)
                || ![
                    "dependencies",
                    "devDependencies",
                    "optionalDependencies",
                    "peerDependencies",
                ]
                .iter()
                .any(|key| {
                    json.get(*key)
                        .and_then(|deps| deps.get(specifier))
                        .is_some()
                })
            {
                return None;
            }
            let (parent, manifest) = self.package_manifest(&dir)?;
            dir = parent;
            workspace_packages::self_export_target(&manifest, specifier, conditions)?
        };
        let layout = self.build_layout(&dir);
        let source = workspace_packages::source_of_build_target(&dir, &target, layout.as_ref())?;
        self.resolver
            .resolve_fallback(&dir, &format!("./{source}"))
            .ok()
            .map(Resolution::into_path_buf)
    }

    /// A bare specifier naming a package of this workspace (root
    /// `package.json` `workspaces`, `pnpm-workspace.yaml`, or `tsconfig.json`
    /// project references), resolved to its source when nothing is installed
    /// or built.
    fn resolve_workspace_package(&self, specifier: &str) -> Option<PathBuf> {
        let packages = self.workspace_packages();
        let (dir, subpath) = packages.find(specifier)?;
        let read = |path: &Path| self.read_file(path).ok();
        let layout = self.build_layout(dir);
        workspace_packages::entry_candidates(dir, subpath, &read, layout.as_ref())
            .into_iter()
            .find_map(|candidate| {
                self.resolver
                    .resolve_fallback(dir, &format!("./{candidate}"))
                    .ok()
                    .map(|resolution| resolution.into_path_buf())
            })
    }

    fn build_layout(&self, dir: &Path) -> Option<BuildLayout> {
        if self.resolver.is_2_1_compatible() {
            return None;
        }
        if let Some(layout) = self.build_layouts.read().get(dir) {
            return Some(layout.clone());
        }
        let layout = BuildLayout::read(dir, &|path| self.read_file(path).ok());
        self.build_layouts
            .write()
            .insert(dir.to_path_buf(), layout.clone());
        Some(layout)
    }

    fn workspace_packages(&self) -> Arc<WorkspacePackages> {
        if let Some(packages) = self.workspace_packages.read().as_ref() {
            return Arc::clone(packages);
        }
        let read = |path: &Path| self.read_file(path).ok();
        let list_dirs = |path: &Path| self.list_dirs(path);
        let packages = Arc::new(WorkspacePackages::discover(
            &self.workspace_root,
            &read,
            &list_dirs,
            !self.resolver.is_2_1_compatible(),
        ));
        *self.workspace_packages.write() = Some(Arc::clone(&packages));
        packages
    }

    /// The directories directly inside `dir`, through the analyzer's
    /// filesystem.
    fn list_dirs(&self, dir: &Path) -> Vec<PathBuf> {
        let Some(vfs_dir) = self.vfs_path(dir) else {
            return Vec::new();
        };
        let Ok(children) = vfs_dir.read_dir() else {
            return Vec::new();
        };
        children
            .filter(|child| {
                child
                    .metadata()
                    .is_ok_and(|meta| meta.file_type == VfsFileType::Directory)
            })
            .filter_map(|child| {
                let name = child.filename();
                (!name.is_empty()).then(|| dir.join(name))
            })
            .collect()
    }

    /// Process a file notification (updates the cache).
    ///
    /// Early-outs when the canonical path is already indexed AND the
    /// cached content matches the incoming content. This is what makes
    /// repeated `get_definition` / `find_references` queries on the
    /// same file cheap — otherwise every cross-file query re-runs the
    /// full oxc parse + semantic pass on the originating file, which
    /// on a 7k-file workspace batch stacks up to seconds of redundant
    /// work in the rayon par_iter.
    ///
    /// Content comparison uses [`SymbolCache::content_matches`] so the
    /// byte check happens under the cache's read lock — no clone of
    /// `FileSymbols` or the cached `String` on the hot path. Mismatched
    /// content still triggers a re-parse, preserving the "this
    /// notification is authoritative" contract for callers that
    /// legitimately hand new content in (e.g. editor-driven LSP use).
    pub fn process_file(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        self.type_texts
            .set(&self.canonical_path(file_path), content);
        self.process_file_with(file_path, content, false)
    }

    /// [`Self::process_file`] for a data-flow or call-graph query: new
    /// content gets its value-flow facts from the same parse.
    fn process_file_with(
        &self,
        file_path: &Path,
        content: &str,
        with_flow: bool,
    ) -> SemanticResult<()> {
        let canonical = self.canonical_path(file_path);

        if self.indexed_files.read().contains(&canonical)
            && self.cache.content_matches(&canonical, content)
        {
            return Ok(());
        }
        if let Some((file_symbols, text)) = self.take_pooled(&canonical, content) {
            self.parse_errors.write().remove(&canonical);
            self.cache
                .insert_shared(canonical.clone(), file_symbols, text);
            self.indexed_files.write().insert(canonical);
            // New content may move exports.
            self.import_targets.write().clear();
            return Ok(());
        }

        PARSES.fetch_add(1, Ordering::Relaxed);
        let (mut file_symbols, flow) = analyze(
            file_path,
            content,
            with_flow,
            self.resolver.is_2_1_compatible(),
        )?;
        // A symlink can have a different extension. If cached flow facts
        // are evicted, the rebuild uses the canonical file's syntax.
        if file_path.extension() != canonical.extension() {
            file_symbols.call_sites = None;
        }
        self.parse_errors.write().remove(&canonical);
        if let Some(flow) = flow {
            self.flows
                .insert(canonical.clone(), file_symbols.content_hash, flow);
        }
        self.cache
            .insert(canonical.clone(), file_symbols, content.to_string());
        self.indexed_files.write().insert(canonical);
        // New content may move exports.
        self.import_targets.write().clear();
        Ok(())
    }

    /// Get the definition of a symbol at the given range.
    pub fn get_definition(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        // Ensure the file is indexed
        self.process_file(file_path, content)?;

        let canonical = self.canonical_path(file_path);
        let (file_symbols, _) =
            self.cache
                .get(&canonical)
                .ok_or_else(|| JsSemanticError::FileNotCached {
                    path: canonical.clone(),
                })?;

        // Check if this is a reference
        let reference = file_symbols
            .references
            .iter()
            .find(|r| r.range.start <= range.start && r.range.end >= range.end);

        if let Some(ref_info) = reference {
            if let Some(symbol) = file_symbols.find_symbol_by_id(ref_info.symbol_id) {
                return Ok(Some(DefinitionResult::new(
                    SymbolLocation::new(
                        canonical.clone(),
                        symbol.range,
                        symbol.kind,
                        symbol.name.clone(),
                    ),
                    content.to_string(),
                    DefinitionKind::Local,
                )));
            }
        }

        // Check if this is an import
        if let Some(import) = file_symbols.find_import_at(range) {
            // If resolve_external is false, return the import statement directly
            if !options.resolve_external {
                return Ok(Some(DefinitionResult::new(
                    SymbolLocation::new(
                        canonical,
                        import.range,
                        language_core::SymbolKind::Import,
                        import.local_name.clone(),
                    ),
                    content.to_string(),
                    DefinitionKind::Import,
                )));
            }

            // Try to resolve the import, following re-export chains
            let import_site = || {
                DefinitionResult::new(
                    SymbolLocation::new(
                        canonical.clone(),
                        import.range,
                        language_core::SymbolKind::Import,
                        import.local_name.clone(),
                    ),
                    content.to_string(),
                    DefinitionKind::Import,
                )
            };
            return Ok(match self.resolve_import_target(&canonical, import) {
                ImportTarget::Found(target) => Some(
                    self.target_definition(target, DefinitionKind::External)
                        .unwrap_or_else(import_site),
                ),
                // The module does not export it (or two `export *` disagree):
                // there is no definition to give.
                ImportTarget::NotExported => None,
                // A namespace import, or a module outside what can be read:
                // the import statement is as far as it goes.
                ImportTarget::Unknown => Some(import_site()),
            });
        }

        // Check if this is a name inside a re-export (`export { a as b } from './x'`)
        if let Some(export) = file_symbols.find_reexport_specifier_at(range) {
            let site = DefinitionResult::new(
                SymbolLocation::new(
                    canonical.clone(),
                    export.specifier_range.unwrap_or(export.range),
                    language_core::SymbolKind::Export,
                    export.name.clone(),
                ),
                content.to_string(),
                DefinitionKind::Import,
            );
            if !options.resolve_external {
                return Ok(Some(site));
            }
            let mut visited = HashSet::new();
            return Ok(
                match self.follow_export(&canonical, &file_symbols, export, &mut visited) {
                    Some(ExportTarget::Symbol { path, symbol }) => Some(
                        self.target_definition(
                            ExportTarget::Symbol { path, symbol },
                            DefinitionKind::External,
                        )
                        .unwrap_or(site),
                    ),
                    // Could not follow the source module: stay on the specifier.
                    Some(ExportTarget::Site { .. }) => Some(site),
                    // The source module does not export the name.
                    None => None,
                },
            );
        }

        // Check if this is a direct symbol
        if let Some(symbol) = find_symbol_at_range(&file_symbols, range) {
            return Ok(Some(DefinitionResult::new(
                SymbolLocation::new(canonical, symbol.range, symbol.kind, symbol.name.clone()),
                content.to_string(),
                DefinitionKind::Local,
            )));
        }

        if options.resolve_external && !self.resolver.is_2_1_compatible() {
            if let Some(found) = self.namespace_member_definition(&canonical, range) {
                return Ok(Some(found));
            }
        }
        Ok(crate::members::definition(self, &canonical, range, options))
    }

    /// A member of `import * as ns` names an ESM export, not a class or
    /// object property declaration. Use the receiver's actual binding so
    /// another value shadowing `ns` does not resolve through the import.
    fn namespace_member_definition(
        &self,
        path: &Path,
        range: ByteRange,
    ) -> Option<DefinitionResult> {
        let flow = FlowHost::flow(self, path)?;
        let access = flow
            .member_accesses
            .iter()
            .find(|access| access.range == range || range.is_within(&access.name_range))?;
        let binding = flow.in_edges[access.receiver as usize]
            .iter()
            .find_map(|(binding, via)| {
                (*via == language_core::FlowEdgeKind::Read)
                    .then(|| flow.imports.get(binding))
                    .flatten()
            })
            .filter(|import| import.namespace)?;
        let module = self.resolve_module_path(path, &binding.module)?;
        self.resolve_export_definition(&module, &access.name)
    }

    /// Find all references to a symbol at the given range.
    /// Returns references grouped by file.
    pub fn find_references(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        // Ensure the file is indexed
        self.process_file(file_path, content)?;

        let canonical = self.canonical_path(file_path);
        let (file_symbols, _) =
            self.cache
                .get(&canonical)
                .ok_or_else(|| JsSemanticError::FileNotCached {
                    path: canonical.clone(),
                })?;

        // Group locations by file path
        let mut files_map: HashMap<PathBuf, Vec<SymbolLocation>> = HashMap::new();

        // Find the symbol at the given range
        let symbol = find_symbol_at_range(&file_symbols, range);

        // A name inside `export { a } from './x'` has no local symbol: answer
        // for the declaration it re-exports instead.
        if symbol.is_none() {
            if let Some(export) = file_symbols.find_reexport_specifier_at(range) {
                let mut visited = HashSet::new();
                if let Some(ExportTarget::Symbol { path, symbol }) =
                    self.follow_export(&canonical, &file_symbols, export, &mut visited)
                {
                    if path != canonical {
                        if let Some((_, target_content)) = self.cache.get(&path) {
                            return self.find_references(&path, &target_content, symbol.range);
                        }
                    }
                }
            }
            return Ok(crate::members::references(self, &canonical, range));
        }

        if let Some(sym) = symbol {
            // Find all local references (excluding the definition itself)
            for reference in file_symbols.find_references_to(sym.symbol_id) {
                files_map
                    .entry(canonical.clone())
                    .or_default()
                    .push(SymbolLocation::new(
                        canonical.clone(),
                        reference.range,
                        sym.kind,
                        sym.name.clone(),
                    ));
            }

            // Check if this symbol is exported
            let is_exported = file_symbols
                .exports
                .iter()
                .any(|e| e.local_symbol_id == Some(sym.symbol_id));

            if is_exported {
                // Index all files in workspace that might import this
                self.index_workspace_files()?;

                let mut memo: HashMap<(PathBuf, String), Option<ExportTarget>> = HashMap::new();
                let lands_on_sym = |target: Option<ExportTarget>| {
                    matches!(
                        target,
                        Some(ExportTarget::Symbol { path, symbol })
                            if path == canonical && symbol.symbol_id == sym.symbol_id
                    )
                };

                // Search the indexed files for imports / re-exports that
                // reach this symbol, directly or through barrels: first only
                // the files whose imports or re-exports can name it (see
                // `SymbolCache::reference_candidates`). If a file was indexed
                // meanwhile (a barrel the names did not know about), search
                // every file again, as without the names.
                // The files searched are the ones cached now, as in a full
                // search. The names are complete only if every module a
                // cached file re-exports from is cached too: index those
                // (a full search reaches them through the re-exports, after
                // taking its list of files).
                let files = self.cache.files();
                if !postings_off() {
                    self.index_reexport_sources();
                }
                let generation = self.cache.generation();
                let names: Vec<String> = file_symbols
                    .exports
                    .iter()
                    .filter(|e| e.local_symbol_id == Some(sym.symbol_id))
                    .map(|e| e.name.clone())
                    .collect();
                let candidates = self.cache.reference_candidates(&names);
                let before = files_map.clone();
                let mut only = (!postings_off()).then_some(&candidates);
                loop {
                    for cached_path in files.iter().cloned() {
                        if cached_path == canonical {
                            continue;
                        }
                        if only.is_some_and(|only| !only.contains(&cached_path)) {
                            continue;
                        }

                        let Some((other_symbols, _)) = self.cache.get(&cached_path) else {
                            continue;
                        };

                        // `const { a } = await import('./x')` binds `a` as
                        // `import { a } from './x'` does.
                        for import in other_symbols
                            .imports
                            .iter()
                            .chain(&other_symbols.dynamic_imports)
                        {
                            let Ok(module) =
                                self.resolve_module(&import.module_specifier, &cached_path)
                            else {
                                continue;
                            };
                            // `import * as ns`: each `ns.name` / `ns["name"]`
                            // whose export lands on this symbol.
                            if import.is_namespace {
                                let Some((_, other_content)) = self.cache.get(&cached_path) else {
                                    continue;
                                };
                                let ns_symbol = other_symbols.symbols.iter().find(|s| {
                                    s.name == import.local_name
                                        && import.range.start <= s.range.start
                                        && import.range.end >= s.range.end
                                });
                                let Some(ns_symbol) = ns_symbol else {
                                    continue;
                                };
                                for use_site in
                                    other_symbols.find_references_to(ns_symbol.symbol_id)
                                {
                                    let Some((name, name_range)) =
                                        member_after(&other_content, use_site.range.end)
                                    else {
                                        continue;
                                    };
                                    if lands_on_sym(
                                        self.resolve_export_memo(&module, &name, &mut memo),
                                    ) {
                                        files_map.entry(cached_path.clone()).or_default().push(
                                            SymbolLocation::new(
                                                cached_path.clone(),
                                                name_range,
                                                sym.kind,
                                                name,
                                            ),
                                        );
                                    }
                                }
                                continue;
                            }
                            let name = import_export_name(import);
                            if !lands_on_sym(self.resolve_export_memo(&module, name, &mut memo)) {
                                continue;
                            }

                            files_map.entry(cached_path.clone()).or_default().push(
                                SymbolLocation::new(
                                    cached_path.clone(),
                                    import.range,
                                    language_core::SymbolKind::Import,
                                    import.local_name.clone(),
                                ),
                            );

                            // Also find references to this import in the file
                            let import_symbol = other_symbols.symbols.iter().find(|s| {
                                s.name == import.local_name
                                    && import.range.start <= s.range.start
                                    && import.range.end >= s.range.end
                            });

                            if let Some(imp_sym) = import_symbol {
                                for ref_in_other in
                                    other_symbols.find_references_to(imp_sym.symbol_id)
                                {
                                    files_map.entry(cached_path.clone()).or_default().push(
                                        SymbolLocation::new(
                                            cached_path.clone(),
                                            ref_in_other.range,
                                            sym.kind,
                                            import.local_name.clone(),
                                        ),
                                    );
                                }
                            }
                        }

                        // Re-exports (`export { a } from './x'`) that forward this symbol
                        for export in &other_symbols.exports {
                            let (Some(source), Some(local_name), Some(local_range)) = (
                                &export.re_export_from,
                                &export.local_name,
                                export.local_range,
                            ) else {
                                continue;
                            };
                            let Ok(module) = self.resolve_module(source, &cached_path) else {
                                continue;
                            };
                            if lands_on_sym(
                                self.resolve_export_memo(&module, local_name, &mut memo),
                            ) {
                                files_map.entry(cached_path.clone()).or_default().push(
                                    SymbolLocation::new(
                                        cached_path.clone(),
                                        local_range,
                                        language_core::SymbolKind::Export,
                                        local_name.clone(),
                                    ),
                                );
                            }
                        }
                    }
                    if only.is_none() || self.cache.generation() == generation {
                        break;
                    }
                    files_map = before.clone();
                    only = None;
                    #[cfg(test)]
                    REFERENCE_FALLBACKS.with(|count| count.set(count.get() + 1));
                }
            }
        }

        // `constructor(private x: T)`: the parameter is also the field `x`.
        if symbol.is_some() && crate::members::declares_member(self, &canonical, range) {
            for (path, locations) in crate::members::accesses(self, &canonical, range) {
                files_map.entry(path).or_default().extend(locations);
            }
        }

        // `{ a }` in an object literal: the use is also the property `a`, so
        // `obj.a` reaches the symbol through it, and renaming the use renames
        // the property.
        if symbol.is_some() {
            let uses: Vec<(PathBuf, ByteRange)> = files_map
                .iter()
                .flat_map(|(path, locations)| {
                    locations
                        .iter()
                        .filter(|location| location.range != range)
                        .map(|location| (path.clone(), location.range))
                })
                .collect();
            for (path, use_range) in uses {
                if !crate::members::declares_member(self, &path, use_range) {
                    continue;
                }
                for (file, locations) in crate::members::accesses(self, &path, use_range) {
                    let known = files_map.entry(file).or_default();
                    for location in locations {
                        if !known.iter().any(|seen| seen.range == location.range) {
                            known.push(location);
                        }
                    }
                }
            }
        }

        // Convert to ReferencesResult
        let mut result = ReferencesResult::new();
        for (path, locations) in files_map {
            // Get content for each file
            let file_content = if path == canonical {
                content.to_string()
            } else {
                self.cache
                    .get(&path)
                    .map(|(_, c)| c.to_string())
                    .unwrap_or_default()
            };

            result.add_file(FileReferences::new(path, file_content, locations));
        }

        Ok(result)
    }

    /// Index all JavaScript/TypeScript files in the workspace. Dispatches
    /// to the real-disk `ignore` walker or a VFS-backed recursion based
    /// on [`Self::walker`].
    fn index_workspace_files(&self) -> SemanticResult<()> {
        match self.walker {
            WorkspaceWalker::Ignore => self.index_workspace_files_ignore(),
            WorkspaceWalker::Vfs => self.index_workspace_files_vfs(),
        }
    }

    /// Real-disk walk using `ignore::WalkBuilder`. Honors `.gitignore` and
    /// hidden-file exclusion. Only useful when the underlying fs_root is
    /// a PhysicalFS whose tree matches `self.workspace_root` on disk.
    fn index_workspace_files_ignore(&self) -> SemanticResult<()> {
        if let Some(files) = &self.catalog {
            let mut indexed = self.catalog_indexed.lock();
            if !*indexed {
                // Do not ask the calling rayon pool to help: another job
                // on it can be waiting for the same catalog.
                let workers = std::thread::available_parallelism().map_or(1, usize::from);
                let chunk_size = files.len().div_ceil(workers).max(1);
                std::thread::scope(|scope| {
                    for chunk in files.chunks(chunk_size) {
                        scope.spawn(move || {
                            for path in chunk {
                                let _ = self.ensure_indexed(path);
                            }
                        });
                    }
                });
                *indexed = true;
            }
            return Ok(());
        }
        // The same walk, on several threads: directories are read in
        // parallel, the set of files is the same.
        let files = parking_lot::Mutex::new(Vec::new());
        ignore::WalkBuilder::new(&self.workspace_root)
            .hidden(true)
            .git_ignore(true)
            .git_exclude(true)
            .build_parallel()
            .run(|| {
                Box::new(|entry| {
                    if let Ok(entry) = entry {
                        let path = entry.path();
                        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                        if path.is_file()
                            && matches!(ext, "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs")
                        {
                            files.lock().push(entry.into_path());
                        }
                    }
                    ignore::WalkState::Continue
                })
            });
        self.index_files(&files.into_inner());

        Ok(())
    }

    /// Virtual-filesystem walk. Recurses from `self.fs_root` via
    /// `read_dir`, matches indexable extensions, and rebuilds absolute
    /// paths keyed under `self.workspace_root` so downstream cache keys
    /// line up with `ensure_indexed`. Silently skips entries whose
    /// metadata can't be read — a stub created without content still
    /// counts as a file for indexing purposes once the fetcher fills it.
    fn index_workspace_files_vfs(&self) -> SemanticResult<()> {
        let workspace_prefix = self.workspace_root.to_string_lossy().into_owned();
        // Resolve the VFS entry that corresponds to `workspace_root`. We
        // prefer a VFS-aware prefix so codemods seeded from a database
        // manifest whose paths are `/app/src/foo.ts` etc. still line up.
        let start = self
            .fs_root
            .join(workspace_prefix.trim_start_matches('/'))
            .unwrap_or_else(|_| self.fs_root.clone());
        let mut files = Vec::new();
        walk_vfs_tree(&start, &workspace_prefix, &mut |path: &Path| {
            files.push(path.to_path_buf());
        });
        self.index_files(&files);
        Ok(())
    }

    /// `.mdx` and `.md` files in the workspace (honoring `.gitignore`), for
    /// the imports they hold. Only on the real filesystem; a VFS workspace
    /// answers none.
    fn markup_files(&self) -> Vec<PathBuf> {
        if !matches!(self.walker, WorkspaceWalker::Ignore) {
            return Vec::new();
        }
        ignore::WalkBuilder::new(&self.workspace_root)
            .hidden(true)
            .git_ignore(true)
            .git_exclude(true)
            .build()
            .flatten()
            .map(|entry| entry.into_path())
            .filter(|path| {
                let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                path.is_file() && matches!(ext, "mdx" | "md")
            })
            .map(|path| self.canonical_path(&path))
            .collect()
    }

    /// Index the modules the cached files re-export from (`export … from`,
    /// `export * from`), and theirs, until no new file comes. Indexing a file
    /// follows its imports but not its re-exports.
    fn index_reexport_sources(&self) {
        loop {
            let generation = self.cache.generation();
            if self.reexports_closed_at.load(Ordering::SeqCst) == generation {
                return;
            }
            let mut sources: Vec<(PathBuf, String)> = Vec::new();
            for path in self.cache.files() {
                let Some((symbols, _)) = self.cache.get(&path) else {
                    continue;
                };
                for export in &symbols.exports {
                    if let Some(source) = &export.re_export_from {
                        sources.push((path.clone(), source.clone()));
                    }
                }
            }
            for (from, source) in sources {
                if let Ok(module) = self.resolve_module(&source, &from) {
                    let _ = self.ensure_indexed(&module);
                }
            }
            if self.cache.generation() == generation {
                self.reexports_closed_at.store(generation, Ordering::SeqCst);
                return;
            }
        }
    }

    /// Index files in parallel. Each file is parsed once, whichever thread
    /// gets to it first.
    fn index_files(&self, files: &[PathBuf]) {
        files.par_iter().for_each(|path| {
            let _ = self.ensure_indexed(path);
        });
    }

    /// [`Self::resolve_module`] for codemods: the canonical path, or None.
    pub fn resolve_module_path(&self, from_file: &Path, specifier: &str) -> Option<PathBuf> {
        let from = self.canonical_path(from_file);
        self.resolve_module(specifier, &from)
            .ok()
            .map(|path| self.canonical_path(&path))
    }

    /// What `export_name` of the module at `module_path` lands on, following
    /// re-exports: the declaration, or the export site where the chain stops.
    pub fn resolve_export_definition(
        &self,
        module_path: &Path,
        export_name: &str,
    ) -> Option<DefinitionResult> {
        let target = self.resolve_export(module_path, export_name, &mut HashSet::new())?;
        self.target_definition(target, DefinitionKind::External)
    }

    /// The type declarations for a JavaScript module: `foo.d.ts` beside
    /// `foo.js`, else the `types` (or `typings`) entry of the package it is
    /// in. None for a TypeScript module, or when there are none.
    fn declaration_file(&self, module: &Path) -> Option<PathBuf> {
        if let Some(found) = self.declaration_files.read().get(module) {
            return found.clone();
        }
        let found = self.find_declaration_file(module);
        self.declaration_files
            .write()
            .insert(module.to_path_buf(), found.clone());
        found
    }

    fn find_declaration_file(&self, module: &Path) -> Option<PathBuf> {
        let name = module.file_name()?.to_str()?;
        let (stem, declaration) = [
            (".mjs", ".d.mts"),
            (".cjs", ".d.cts"),
            (".jsx", ".d.ts"),
            (".js", ".d.ts"),
        ]
        .into_iter()
        .find_map(|(ext, declaration)| Some((name.strip_suffix(ext)?, declaration)))?;
        let exists = |path: &Path| self.read_file(path).is_ok();
        let beside = module.with_file_name(format!("{stem}{declaration}"));
        if exists(&beside) {
            return Some(beside);
        }
        // The package the file is in, inside node_modules or the workspace.
        let mut dir = module.parent();
        for _ in 0..8 {
            let current = dir?;
            if let Ok(text) = self.read_file(&current.join("package.json")) {
                let json: serde_json::Value = serde_json::from_str(&text).ok()?;
                let entry = ["types", "typings"]
                    .iter()
                    .find_map(|field| json.get(*field).and_then(|v| v.as_str()))?;
                let path = current.join(entry.trim_start_matches("./"));
                return exists(&path).then_some(path);
            }
            dir = current.parent();
        }
        None
    }

    /// The workspace package a file belongs to: the nearest `package.json`
    /// at or below the workspace root, read through the analyzer's
    /// filesystem. None outside any package.
    fn package_of(&self, file: &Path) -> Option<PackageInfo> {
        let (dir, text) = self.package_manifest(file)?;
        let json: serde_json::Value = serde_json::from_str(&text).ok()?;
        Some(PackageInfo {
            dir,
            name: json
                .get("name")
                .and_then(|n| n.as_str())
                .map(str::to_string),
            exports: json.get("exports").cloned(),
            entries: ["main", "module", "types", "typings", "source"]
                .iter()
                .filter_map(|field| json.get(*field).and_then(|v| v.as_str()))
                .map(str::to_string)
                .collect(),
        })
    }

    fn package_manifest(&self, file: &Path) -> Option<(PathBuf, String)> {
        // Paths here are canonical; compare with the canonical root.
        let root = self.canonical_path(&self.workspace_root);
        let mut dir = file.parent();
        while let Some(current) = dir {
            if !current.starts_with(&root) {
                return None;
            }
            if let Ok(text) = self.read_file(&current.join("package.json")) {
                return Some((current.to_path_buf(), text));
            }
            if current == root.as_path() {
                return None;
            }
            dir = current.parent();
        }
        None
    }

    /// Every place in the workspace that refers to the module at `target`.
    ///
    /// Answers from a table of every module reference in the workspace,
    /// built on the first query (in parallel, from the cached facts) and
    /// kept until the cache is cleared: a snapshot of the workspace at that
    /// moment, as for `callers()`. A file a codemod rewrites later still
    /// counts as importing what it imported.
    pub fn importers(&self, target: &Path) -> language_core::ImportersResult {
        let target = self.canonical_path(target);
        let index = self.importers_index();
        let files = index
            .by_target
            .get(&target)
            .map(|refs| {
                let mut by_file: Vec<language_core::ImportersFile> = Vec::new();
                for (file, ordinal) in refs {
                    let file: &Path = file;
                    let (_, importer) = &index.by_file[file][*ordinal];
                    match by_file.last_mut() {
                        Some(last) if last.file_path == file => {
                            last.importers.push(importer.clone())
                        }
                        _ => by_file.push(language_core::ImportersFile {
                            file_path: file.to_path_buf(),
                            content: index
                                .contents
                                .get(file)
                                .map(|c| c.to_string())
                                .unwrap_or_default(),
                            importers: vec![importer.clone()],
                        }),
                    }
                }
                by_file
            })
            .unwrap_or_default();
        language_core::ImportersResult {
            files,
            unparsed: index.unparsed.clone(),
        }
    }

    /// The workspace modules `file` refers to, from the importers table:
    /// installed packages (anything under `node_modules`) are left out.
    pub fn imports(&self, file: &Path) -> Vec<language_core::Import> {
        let file = self.canonical_path(file);
        let root = self.canonical_path(&self.workspace_root);
        let index = self.importers_index();
        index
            .by_file
            .get(&file)
            .into_iter()
            .flatten()
            .filter(|(target, _)| {
                target.strip_prefix(&root).is_ok_and(|relative| {
                    !relative
                        .components()
                        .any(|part| part.as_os_str() == "node_modules")
                })
            })
            .map(|(target, importer)| language_core::Import {
                range: importer.range,
                kind: importer.kind,
                specifier: importer.specifier.clone(),
                target: target.clone(),
            })
            .collect()
    }

    /// The importers table, built on first use.
    fn importers_index(&self) -> Arc<ImportersIndex> {
        self.importers_index.get_or_build_stamped(
            || FlowHost::domain_stamp(self),
            || self.build_importers_index(),
        )
    }

    fn build_importers_index(&self) -> ImportersIndex {
        use language_core::{ImportKind, Importer};
        use rayon::prelude::*;

        let mut files = FlowHost::workspace_files(self);
        files.sort();
        let per_file: Vec<FileRefs> = files
            .into_par_iter()
            .filter_map(|file| {
                let flow = FlowHost::flow(self, &file)?;
                let content = FlowHost::content(self, &file)?;
                let text = |range: ByteRange| {
                    content
                        .get(range.start as usize..range.end as usize)
                        .unwrap_or_default()
                };
                let mut candidates: Vec<(ByteRange, ImportKind, String)> = Vec::new();
                for (&node, import) in &flow.imports {
                    candidates.push((
                        flow.nodes[node as usize].range,
                        ImportKind::Import,
                        import.module.clone(),
                    ));
                }
                for (&node, module) in &flow.requires {
                    candidates.push((
                        flow.nodes[node as usize].range,
                        ImportKind::Require,
                        module.clone(),
                    ));
                }
                for (&node, module) in &flow.dynamic_imports {
                    candidates.push((
                        flow.nodes[node as usize].range,
                        ImportKind::Dynamic,
                        module.clone(),
                    ));
                }
                // `type X = import("m").Foo`: not a value, so not in the
                // facts above. Same kind as a static import.
                for (range, module) in &flow.type_imports {
                    candidates.push((*range, ImportKind::Import, module.clone()));
                }
                for call in &flow.calls {
                    if !MOCK_CALLS.contains(&&*call.callee_text) {
                        continue;
                    }
                    let Some(&first) = call.args.first() else {
                        continue;
                    };
                    let literal = text(flow.nodes[first as usize].range);
                    let quoted = literal.len() >= 2
                        && matches!(literal.as_bytes()[0], b'"' | b'\'' | b'`')
                        && literal.as_bytes()[0] == literal.as_bytes()[literal.len() - 1];
                    if quoted {
                        candidates.push((
                            call.range,
                            ImportKind::Mock,
                            literal[1..literal.len() - 1].to_string(),
                        ));
                    }
                }
                if let Some((symbols, _)) = self.cache.get(&file) {
                    for export in &symbols.exports {
                        if let Some(module) = &export.re_export_from {
                            candidates.push((export.range, ImportKind::Export, module.clone()));
                        }
                    }
                }
                // `import "./x"`: no binding, so not in the facts.
                for (range, module) in side_effect_imports(&content) {
                    candidates.push((range, ImportKind::Import, module));
                }

                let mut resolved: HashMap<String, Option<PathBuf>> = HashMap::new();
                let mut refs: Vec<(PathBuf, Importer)> = candidates
                    .into_iter()
                    .filter_map(|(range, kind, specifier)| {
                        let target = resolved
                            .entry(specifier.clone())
                            .or_insert_with(|| self.resolve_module_path(&file, &specifier))
                            .clone()?;
                        Some((
                            target,
                            Importer {
                                range,
                                kind,
                                specifier,
                            },
                        ))
                    })
                    .collect();
                refs.sort_by_key(|(_, i)| (i.range.start, i.range.end));
                refs.dedup_by_key(|(t, i)| (t.clone(), i.range.start, i.range.end));
                Some((file, content, refs))
            })
            .collect();
        // MDX and Markdown import components with ESM lines.
        let markup: Vec<FileRefs> = self
            .markup_files()
            .into_par_iter()
            .filter_map(|file| {
                let content: Arc<str> = self.read_file(&file).ok()?.into();
                let refs = esm_import_lines(&content)
                    .into_iter()
                    .filter_map(|(range, specifier)| {
                        let target = self.resolve_module_path(&file, &specifier)?;
                        Some((
                            target,
                            Importer {
                                range,
                                kind: ImportKind::Import,
                                specifier,
                            },
                        ))
                    })
                    .collect();
                Some((file, content, refs))
            })
            .collect();
        let mut index = ImportersIndex::default();
        for (file, content, refs) in per_file.into_iter().chain(markup) {
            if refs.is_empty() {
                continue;
            }
            let file_key: Arc<Path> = Arc::from(file.as_path());
            for (ordinal, (target, _)) in refs.iter().enumerate() {
                index
                    .by_target
                    .entry(target.clone())
                    .or_default()
                    .push((Arc::clone(&file_key), ordinal));
            }
            index.by_file.insert(file.clone(), refs);
            index.contents.insert(file, content);
        }
        index.unparsed = FlowHost::parse_failures(self);
        index
    }

    /// The specifiers another package can import `file` with: its package's
    /// name and `exports` subpaths that resolve to it (checked by resolving
    /// them from the file). Empty outside a named package or when the file
    /// is not public.
    pub fn public_specifiers_of(&self, file: &Path) -> Vec<String> {
        let file = self.canonical_path(file);
        let Some(package) = self.package_of(&file) else {
            return Vec::new();
        };
        let Some(name) = &package.name else {
            return Vec::new();
        };
        let forms = specifier_forms(&file.to_string_lossy().replace('\\', "/"));
        let aliases = self.package_source_aliases(&package);
        // For an explicitly mapped source, don't also infer a raw subpath
        // under the unbuilt source directory (e.g. pkg/src/private). That
        // spelling can evade an exclusion on the actual public subpath.
        let mapped_source = aliases.wildcards.iter().any(|pattern| {
            forms
                .iter()
                .any(|form| wildcard_capture(pattern, form).is_some())
        });
        let mut out: Vec<String> = public_specifiers(name, &package, &forms, mapped_source)
            .into_iter()
            .filter(|specifier| self.resolve_module_path(&file, specifier).as_ref() == Some(&file))
            .collect();
        // Named as an entry in package.json: public by declaration, even
        // when the name does not resolve here (no workspace config, no install).
        let declared = package.entries.iter().any(|entry| {
            let path = normalize_lexically(&package.dir.join(entry));
            let path = path.to_string_lossy().replace('\\', "/");
            forms.contains(&path)
        });
        let layout = self.build_layout(&package.dir);
        let matches_source = |target| {
            workspace_packages::source_of_build_target(&package.dir, target, layout.as_ref())
                .is_some_and(|source| {
                    let path = normalize_lexically(&package.dir.join(source));
                    forms.contains(&path.to_string_lossy().replace('\\', "/"))
                })
        };
        if package.exports.is_none()
            && (declared
                || (layout.is_some()
                    && package.entries.iter().any(|target| matches_source(target))))
        {
            out.push(name.clone());
        }
        // An `exports` entry pointing at build output (`./dist/index.js`)
        // names its source (`src/index.ts`) on a clone with no build: public
        // by declaration too.
        for (subpath, target) in export_targets(&package) {
            // A declaration file (a `types` condition) is where `tsc` puts
            // the declarations of some source, not build output named after
            // one: `dist/types/index.d.ts` is not `src/types/index.ts`.
            if target.contains('*') || is_declaration_file(target) {
                continue;
            }
            if matches_source(target) {
                out.push(format!("{name}{subpath}"));
            }
        }
        if !self.resolver.is_2_1_compatible() {
            for (subpath, target) in export_targets(&package) {
                let Some(pattern) =
                    workspace_packages::source_target(&package.dir, target, layout.as_ref())
                        .filter(|pattern| pattern.contains('*'))
                else {
                    continue;
                };
                self.build_pattern_specifiers(
                    &package, name, &forms, subpath, target, &pattern, &mut out,
                );
            }
            for pattern in &aliases.wildcards {
                for form in &forms {
                    let Some(middle) = wildcard_capture(pattern, form) else {
                        continue;
                    };
                    let subpath = format!("/{middle}");
                    if !package_pattern_is_selected(&package, "/*", &subpath) {
                        continue;
                    }
                    let specifier = format!("{name}{subpath}");
                    let manifest = package.dir.join("package.json");
                    if self.resolve_module_path(&manifest, &specifier).as_ref() == Some(&file) {
                        out.push(specifier);
                    }
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// A package publishing files from its root can name their source
    /// counterparts through its own exact `name` / `name/*` tsconfig paths.
    /// Don't treat unrelated aliases or an exports map's private names as
    /// public.
    fn package_source_aliases(&self, package: &PackageInfo) -> PackageSourceAliases {
        let Some(name) = &package.name else {
            return PackageSourceAliases::default();
        };
        let targets = export_targets(package);
        if self.resolver.is_2_1_compatible()
            || !targets.iter().any(|(subpath, target)| {
                *subpath == "/*" && matches!(*target, "./*.js" | "./*.mjs" | "./*.cjs")
            })
        {
            return PackageSourceAliases::default();
        }
        let Some((base, paths)) = self
            .resolver
            .tsconfig_paths(&package.dir.join("tsconfig.json"))
        else {
            return PackageSourceAliases::default();
        };
        let has_root_export = targets.iter().any(|(subpath, _)| subpath.is_empty());
        let wildcard = format!("{name}/*");
        let mut aliases = PackageSourceAliases::default();
        for (key, targets) in paths {
            if has_root_export && &key == name {
                aliases.root = true;
            }
            if key == wildcard {
                aliases
                    .wildcards
                    .extend(targets.iter().filter_map(|target| {
                        let pattern = normalize_lexically(&base.join(target));
                        if !pattern.starts_with(&package.dir) {
                            return None;
                        }
                        Some(pattern.to_str()?.replace('\\', "/"))
                    }));
            }
        }
        aliases
    }

    /// Reverse a build-output pattern, then confirm its concrete subpath
    /// isn't shadowed by an exact or more specific export (including null).
    #[allow(clippy::too_many_arguments)]
    fn build_pattern_specifiers(
        &self,
        package: &PackageInfo,
        name: &str,
        forms: &[String],
        subpath: &str,
        target: &str,
        source_pattern: &str,
        out: &mut Vec<String>,
    ) {
        let Some((key_head, key_tail)) = subpath.split_once('*') else {
            return;
        };
        if key_tail.contains('*') {
            return;
        }
        let source_pattern = normalize_lexically(&package.dir.join(source_pattern));
        let pattern = source_pattern.to_string_lossy().replace('\\', "/");
        for form in forms {
            let Some(middle) = wildcard_capture(&pattern, form) else {
                continue;
            };
            let concrete = format!("{key_head}{middle}{key_tail}");
            if !package_pattern_is_selected(package, subpath, &concrete) {
                continue;
            }
            let specifier = format!("{name}{concrete}");
            let built = target.replace('*', middle);
            let manifest = package.dir.join("package.json");
            // If this particular build target really resolves, preserve its
            // result; the mapped source is the fallback on a fresh clone.
            if self.resolve_module_path(&manifest, &built).is_none() {
                out.push(specifier);
            }
        }
    }

    /// A specifier an import in `from_file` can use to reach `target`.
    ///
    /// Candidates are the relative path and every tsconfig `paths` alias
    /// (from the tsconfig nearest to `from_file` up to the workspace root)
    /// whose target directory holds `target`. Each is checked by resolving
    /// it from `from_file`, so a candidate only survives if it reaches
    /// `target`. Then the style of `options.like` (or `options.prefer`)
    /// wins, then the alias sharing the longest prefix with `like`, then the
    /// shortest.
    pub fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &SpecifierOptions,
    ) -> Option<String> {
        let from = self.canonical_path(from_file);
        let target = self.canonical_path(target);
        let from_dir = from.parent()?.to_path_buf();

        let target_str = target.to_string_lossy().replace('\\', "/");
        let forms = specifier_forms(&target_str);

        let mut candidates: Vec<(String, bool)> = Vec::new();
        for form in &forms {
            candidates.push((relative_specifier(&from_dir, Path::new(form)), false));
        }
        // Paths here are canonical (`/private/var/...` for `/var/...` on
        // macOS); compare with the canonical root.
        let root = self.canonical_path(&self.workspace_root);
        let mut dir = Some(from_dir.as_path());
        while let Some(current) = dir {
            if let Some((base, paths)) =
                self.resolver.tsconfig_paths(&current.join("tsconfig.json"))
            {
                for (key, targets) in &paths {
                    for pattern in targets {
                        let pattern_path = normalize_lexically(&base.join(pattern));
                        let pattern_str = pattern_path.to_string_lossy().replace('\\', "/");
                        match (key.split_once('*'), pattern_str.split_once('*')) {
                            (Some((key_head, key_tail)), Some((head, tail))) => {
                                for form in &forms {
                                    if let Some(middle) = form
                                        .strip_prefix(head)
                                        .and_then(|rest| rest.strip_suffix(tail))
                                    {
                                        candidates
                                            .push((format!("{key_head}{middle}{key_tail}"), true));
                                    }
                                }
                            }
                            (None, None) => candidates.push((key.clone(), true)),
                            _ => {}
                        }
                    }
                }
            }
            if current == root.as_path() {
                break;
            }
            dir = current.parent().filter(|p| p.starts_with(&root));
        }

        // Another workspace package: only what it makes public. A relative
        // path or alias into its files would cross its export boundary.
        if let Some(package) = self.package_of(&target) {
            let same_package = self
                .package_of(&from)
                .is_some_and(|own| own.dir == package.dir);
            if !same_package {
                if let Some(name) = &package.name {
                    candidates = public_specifiers(name, &package, &forms, false)
                        .into_iter()
                        .map(|specifier| (specifier, true))
                        .collect();
                }
            }
        }

        let mut seen = HashSet::new();
        candidates.retain(|(specifier, _)| {
            seen.insert(specifier.clone())
                && self.resolve_module_path(&from, specifier).as_ref() == Some(&target)
        });

        let like = options.like.as_deref();
        let want_alias = match (like, options.prefer) {
            (Some(like), _) => Some(!like.starts_with('.')),
            (None, Some(style)) => Some(style == SpecifierStyle::Alias),
            (None, None) => None,
        };
        let like_has_extension = like.is_some_and(|like| strip_js_extension(like).is_some());
        let common = |specifier: &str| {
            like.map_or(0, |like| {
                specifier
                    .chars()
                    .zip(like.chars())
                    .take_while(|(a, b)| a == b)
                    .count()
            })
        };
        candidates
            .into_iter()
            .min_by_key(|(specifier, alias)| {
                (
                    want_alias.is_some_and(|want| want != *alias),
                    like_has_extension != strip_js_extension(specifier).is_some(),
                    std::cmp::Reverse(common(specifier)),
                    specifier.len(),
                    specifier.clone(),
                )
            })
            .map(|(specifier, _)| specifier)
    }

    /// Resolve an import to the declaration it ultimately binds to,
    /// following re-export chains through barrels.
    fn resolve_import_target(&self, from_path: &Path, import: &ImportedSymbol) -> ImportTarget {
        if import.is_namespace {
            return ImportTarget::Unknown;
        }
        let Ok(module) = self.resolve_module(&import.module_specifier, from_path) else {
            return ImportTarget::Unknown;
        };
        match self.resolve_export(&module, import_export_name(import), &mut HashSet::new()) {
            Some(target) => ImportTarget::Found(target),
            None if !self.has_module_exports(&module) => ImportTarget::Unknown,
            None => ImportTarget::NotExported,
        }
    }

    /// Whether the module parses and declares exports with `export`. A
    /// CommonJS file (`module.exports = …`) or one that does not parse
    /// says nothing about what it exports here.
    fn has_module_exports(&self, module: &Path) -> bool {
        let path = self.canonical_path(module);
        let _ = self.ensure_indexed(&path);
        self.cache
            .get(&path)
            .is_some_and(|(symbols, _)| !symbols.exports.is_empty())
    }

    /// Like [`Self::resolve_export`] with a per-query memo, used when many
    /// imports across the workspace are checked against one symbol.
    fn resolve_export_memo(
        &self,
        module_path: &Path,
        export_name: &str,
        memo: &mut HashMap<(PathBuf, String), Option<ExportTarget>>,
    ) -> Option<ExportTarget> {
        let key = (module_path.to_path_buf(), export_name.to_string());
        if let Some(hit) = memo.get(&key) {
            return hit.clone();
        }
        let result = self.resolve_export(module_path, export_name, &mut HashSet::new());
        memo.insert(key, result.clone());
        result
    }

    /// Find what `export_name` of the module at `module_path` refers to,
    /// following named re-exports (`export { a as b } from`), `export *`,
    /// local re-exports of imported bindings (`import { a } …; export { a }`)
    /// and TypeScript's `export =` / `import x = require()`.
    /// Returns `None` when the module does not export the name, when the
    /// chain dies on the way, or when two `export *` give it two
    /// declarations: it does not guess.
    fn resolve_export(
        &self,
        module_path: &Path,
        export_name: &str,
        visited: &mut HashSet<(PathBuf, String)>,
    ) -> Option<ExportTarget> {
        let path = self.canonical_path(module_path);
        if !visited.insert((path.clone(), export_name.to_string())) {
            return None; // re-export cycle
        }

        let _ = self.ensure_indexed(&path);
        let (symbols, _) = self.cache.get(&path)?;

        if let Some(export) = symbols
            .exports
            .iter()
            .find(|e| e.name == export_name && e.name != "*")
        {
            return self.follow_export(&path, &symbols, export, visited);
        }

        // `export *` forwards neither `default` nor `export =`. A default
        // import of a module with no default but `export =` binds that
        // (TypeScript's interop).
        if export_name == "default" || export_name == EXPORT_EQUALS {
            let export = symbols
                .exports
                .iter()
                .find(|e| export_name == "default" && e.name == EXPORT_EQUALS)?;
            return self.follow_export(&path, &symbols, export, visited);
        }

        // `export * from './x'`: every star that has the name must agree.
        let mut found: Option<ExportTarget> = None;
        for export in symbols.exports.iter().filter(|e| e.name == "*") {
            let Some(source) = &export.re_export_from else {
                continue;
            };
            let Ok(target) = self.resolve_module(source, &path) else {
                continue;
            };
            // A (module, name) already visited answers the same as the first
            // time, so skipping it cannot hide a second declaration.
            let Some(next) = self.resolve_export(&target, export_name, visited) else {
                continue;
            };
            match &found {
                None => found = Some(next),
                Some(previous) if previous.lands_at() == next.lands_at() => {}
                Some(_) => return None,
            }
        }
        found
    }

    /// Follow a single export entry of the module at `path` to its
    /// declaration. Stays on the export site when that is the value or the
    /// chain leaves the workspace (an unresolvable module, `export * as ns`,
    /// `export default <expression>`). `None` when a module it reaches does
    /// not export the name.
    fn follow_export(
        &self,
        path: &Path,
        symbols: &FileSymbols,
        export: &ExportedSymbol,
        visited: &mut HashSet<(PathBuf, String)>,
    ) -> Option<ExportTarget> {
        let site = ExportTarget::Site {
            path: path.to_path_buf(),
            range: export.specifier_range.unwrap_or(export.range),
            name: export.name.clone(),
        };

        if let Some(source) = &export.re_export_from {
            let Some(local_name) = &export.local_name else {
                return Some(site); // `export * as ns from './x'`
            };
            let Ok(target) = self.resolve_module(source, path) else {
                return Some(site);
            };
            if !self.has_module_exports(&target) {
                return Some(site); // CommonJS, or does not parse
            }
            return self.resolve_export(&target, local_name, visited);
        }

        let Some(symbol) = export
            .local_symbol_id
            .and_then(|id| symbols.find_symbol_by_id(id))
        else {
            return Some(site);
        };

        // `import { a } from './x'; export { a };` and
        // `import a = require('./x'); export = a;` — keep following.
        let import = symbols.imports.iter().find(|i| {
            i.local_name == symbol.name
                && i.range.start <= symbol.range.start
                && i.range.end >= symbol.range.end
        });
        if let Some(import) = import.filter(|i| !i.is_namespace) {
            if let Ok(target) = self.resolve_module(&import.module_specifier, path) {
                if self.has_module_exports(&target) {
                    return self.resolve_export(&target, import_export_name(import), visited);
                }
            }
        }

        Some(ExportTarget::Symbol {
            path: path.to_path_buf(),
            symbol: symbol.clone(),
        })
    }

    /// Turn a resolved export target into a [`DefinitionResult`].
    fn target_definition(
        &self,
        target: ExportTarget,
        kind: DefinitionKind,
    ) -> Option<DefinitionResult> {
        let (path, location) = match target {
            ExportTarget::Symbol { path, symbol } => {
                let loc = SymbolLocation::new(path.clone(), symbol.range, symbol.kind, symbol.name);
                (path, loc)
            }
            ExportTarget::Site { path, range, name } => {
                let loc = SymbolLocation::new(
                    path.clone(),
                    range,
                    language_core::SymbolKind::Export,
                    name,
                );
                (path, loc)
            }
        };
        let (_, content) = self.cache.get(&path)?;
        Some(DefinitionResult::new(location, content.to_string(), kind))
    }

    /// Get the symbol cache (for testing/debugging).
    pub fn cache(&self) -> &SymbolCache {
        &self.cache
    }

    /// Clear all caches and indexed files.
    pub fn clear(&self) {
        let mut indexed = self.catalog_indexed.lock();
        *indexed = false;
        self.cache.clear();
        self.indexed_files.write().clear();
        self.indexing_in_progress.write().clear();
        self.flows.clear();
        self.callers.clear();
        self.importers_index.clear();
        self.parse_errors.write().clear();
        self.flow_everywhere.store(false, Ordering::Relaxed);
        self.canonical_paths.write().clear();
        self.unreadable_files.write().clear();
        self.import_targets.write().clear();
        self.module_paths.write().clear();
        self.declaration_files.write().clear();
        *self.workspace_packages.write() = None;
        self.build_layouts.write().clear();
        self.pool.write().clear();
    }

    /// The type of the expression or declaration name at exactly this
    /// range, printed by the TypeScript checker. None without a checker,
    /// or when no expression has this range.
    pub fn get_type(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
    ) -> SemanticResult<Option<String>> {
        let Some(types) = self.types() else {
            // Types were asked for and cannot be answered: an empty answer
            // would read as "no type", and a codemod might act on it.
            if let Some(reason) = self.types_unavailable.get() {
                return Err(language_core::SemanticError::Unsupported {
                    operation: "typeOf".to_string(),
                    reason: reason.clone(),
                });
            }
            return Ok(None);
        };
        Ok(types.type_at(&self.canonical_path(file_path), content, range))
    }

    /// Why types are on but no checker answers (none found, or the wrong
    /// version); `None` when types are off or a checker answers.
    pub fn types_unavailable(&self) -> Option<String> {
        if !self.types_enabled.load(Ordering::Relaxed) {
            return None;
        }
        let _ = self.types();
        self.types_unavailable.get().cloned()
    }

    /// Turn types on: the TypeScript 7 checker answers `typeInfo()` and
    /// resolves method calls the values do not. Takes effect if called
    /// before the first question that needs types.
    pub fn enable_types(&self) {
        self.types_enabled.store(true, Ordering::Relaxed);
    }

    pub(crate) fn types(&self) -> Option<&TsTypes> {
        self.types
            .get_or_init(|| {
                let enabled = self.types_enabled.load(Ordering::Relaxed);
                match TsTypes::discover(&self.workspace_root, enabled, Arc::clone(&self.type_texts))
                {
                    Ok(types) => Some(types),
                    Err(ts_api::NoChecker::Off) => None,
                    Err(ts_api::NoChecker::NotFound) => {
                        let reason = format!(
                            "no TypeScript 7 checker was found: install typescript@{}.x in the \
                             target (npm install -D typescript@{}) or set CODEMOD_TS_API to its \
                             tsc",
                            ts_api::PINNED_VERSION,
                            ts_api::PINNED_VERSION
                        );
                        log::warn!("types: {reason}");
                        let _ = self.types_unavailable.set(reason);
                        None
                    }
                    Err(ts_api::NoChecker::WrongVersion { exe, version }) => {
                        let reason = format!(
                            "{} is TypeScript {version}, and types need {}.x: install that \
                             version in the target or set CODEMOD_TS_API to its tsc",
                            exe.display(),
                            ts_api::PINNED_VERSION
                        );
                        log::warn!("types: {reason}");
                        let _ = self.types_unavailable.set(reason);
                        None
                    }
                }
            })
            .as_ref()
    }

    /// Where the property name of a member call starts, for the checker.
    fn member_name_start(content: &str, flow: &FileFlow, call: &CallFact) -> Option<u32> {
        let CalleeFact::Member { object, property } = &call.callee else {
            return None;
        };
        let object_end = flow.nodes[*object as usize].range.end;
        property_name_start(content, object_end, property)
    }

    /// Get the checker ready for questions about `files` (see
    /// [`TsTypes::open_ahead`]), when types are on.
    pub fn prepare_types(&self, files: &[PathBuf]) {
        if let Some(types) = self.types() {
            types.open_ahead(files);
        }
    }

    /// The declarations the checker gives for a member call, asking for
    /// every member call of the file in one round trip the first time.
    fn typed_declarations(&self, path: &Path, flow: &FileFlow, call: &CallFact) -> Vec<TsDecl> {
        if call.is_jsx {
            return Vec::new();
        }
        let Some(types) = self.types() else {
            return Vec::new();
        };
        let Some(content) = self.cache.content(path) else {
            return Vec::new();
        };
        let Some(name_start) = Self::member_name_start(&content, flow, call) else {
            return Vec::new();
        };
        types.prefetch(path, &content, || {
            flow.calls
                .iter()
                .filter(|c| !c.is_jsx)
                .filter_map(|c| Self::member_name_start(&content, flow, c))
                .collect()
        });
        types.declarations_at(path, &content, name_start)
    }

    /// The workspace functions a declaration the checker pointed at stands
    /// for (see [`flow_query::declaration_functions`]).
    fn functions_in_declaration(&self, decl: &TsDecl) -> Vec<(PathBuf, u32)> {
        let path = self.canonical_path(&decl.path);
        if FlowHost::flow(self, &path).is_none() {
            return Vec::new();
        }
        let Some(content) = self.cache.content(&path) else {
            return Vec::new();
        };
        let start = ts_api::skip_trivia(&content, ts_api::byte_of(&content, decl.pos16));
        let range = ByteRange::new(start, ts_api::byte_of(&content, decl.end16));
        flow_query::declaration_functions(self, &path, range)
    }
}

/// Where the property name of `object.property` starts: after the object,
/// `!`, `?.` or `.`, and trivia.
fn property_name_start(content: &str, object_end: u32, property: &str) -> Option<u32> {
    let bytes = content.as_bytes();
    let mut i = ts_api::skip_trivia(content, object_end) as usize;
    while bytes.get(i) == Some(&b'!') {
        i = ts_api::skip_trivia(content, i as u32 + 1) as usize;
    }
    if content.get(i..)?.starts_with("?.") {
        i += 2;
    } else if bytes.get(i) == Some(&b'.') {
        i += 1;
    } else {
        return None;
    }
    let i = ts_api::skip_trivia(content, i as u32) as usize;
    let rest = content.get(i..)?;
    (rest.starts_with(property)
        || rest
            .strip_prefix('#')
            .is_some_and(|r| r.starts_with(property)))
    .then_some(i as u32)
}

impl AccurateAnalyzer {
    /// Follow the value at `range` backward or forward within its module.
    pub fn data_flow(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        self.process_file_with(file_path, content, true)?;
        flow_query::applicable(self, file_path, range, flow_query::QueryKind::Flow)?;
        Ok(flow_query::data_flow(self, file_path, range, options))
    }

    /// Walk the workspace call graph from the function or call at `range`.
    pub fn call_graph(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        self.process_file_with(file_path, content, true)?;
        if options.direction == language_core::CallGraphDirection::Callers {
            flow_query::applicable(self, file_path, range, flow_query::QueryKind::Callers)?;
        }
        Ok(flow_query::call_graph(self, file_path, range, options))
    }

    /// Why the function at `range` is called from outside the workspace's
    /// code: its package exports it, or a selector rule declares it.
    pub fn entry_points(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
    ) -> SemanticResult<Vec<EntryPoint>> {
        self.process_file_with(file_path, content, true)?;
        flow_query::applicable(self, file_path, range, flow_query::QueryKind::Callers)?;
        Ok(flow_query::entry_points(self, file_path, range))
    }

    /// Every function in the workspace that is called from outside its code.
    pub fn all_entry_points(&self) -> Vec<language_core::FunctionEntryPoints> {
        flow_query::all_entry_points(self)
            .into_iter()
            .map(
                |(file_path, range, entry_points)| language_core::FunctionEntryPoints {
                    file_path,
                    range,
                    entry_points,
                },
            )
            .collect()
    }

    pub fn set_entry_point_rules(&self, rules: Vec<EntryPointRule>) {
        *self.entry_point_rules.write() = rules;
    }

    /// `path` relative to the workspace root, with `/` separators.
    fn workspace_relative(&self, path: &Path) -> String {
        let root = self.canonical_path(&self.workspace_root);
        path.strip_prefix(&root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }

    /// The name `export_name` of `module` lands on, as (file, range).
    fn export_lands_on(&self, module: &Path, export_name: &str) -> Option<(PathBuf, ByteRange)> {
        let found = self.resolve_export_definition(module, export_name)?;
        Some((
            self.canonical_path(&found.location.file_path),
            found.location.range,
        ))
    }

    /// Candidate public names, including names reached through star barrels.
    /// The caller still resolves each name, so explicit overrides and
    /// ambiguous star exports get the same treatment as named imports.
    fn export_names(&self, module: &Path, follow_stars: bool) -> Vec<String> {
        let mut names = Vec::new();
        let mut visited = HashSet::new();
        let mut pending = vec![module.to_path_buf()];
        while let Some(path) = pending.pop() {
            let path = self.canonical_path(&path);
            if !visited.insert(path.clone()) {
                continue;
            }
            let _ = self.ensure_indexed(&path);
            let Some((symbols, _)) = self.cache.get(&path) else {
                continue;
            };
            for export in &symbols.exports {
                match export.name.as_str() {
                    "*" => {
                        if !follow_stars {
                            continue;
                        }
                        if let Some(target) = export
                            .re_export_from
                            .as_ref()
                            .and_then(|source| self.resolve_module_path(&path, source))
                        {
                            pending.push(target);
                        }
                    }
                    "default" | EXPORT_EQUALS if path != module => {}
                    _ => names.push(export.name.clone()),
                }
            }
        }
        names.sort();
        names.dedup();
        names
    }

    /// What the public entry modules of the package in `dir` export: the
    /// modules its `exports` or, without `exports`, its legacy entry fields name.
    fn package_exports(&self, package: &PackageInfo) -> Arc<PackageExports> {
        if let Some(found) = self.package_exports.read().get(&package.dir) {
            return Arc::clone(found);
        }
        let mut targets: Vec<&str> = Vec::new();
        match &package.exports {
            Some(exports) => string_leaves(exports, &mut targets),
            None => targets.extend(package.entries.iter().map(String::as_str)),
        }
        let manifest = package.dir.join("package.json");
        let layout = self.build_layout(&package.dir);
        let mut modules: Vec<PathBuf> = targets
            .iter()
            .filter(|target| !target.contains('*'))
            .filter_map(|target| {
                let source_module = || {
                    let source = workspace_packages::source_of_build_target(
                        &package.dir,
                        target,
                        layout.as_ref(),
                    )?;
                    self.resolve_module_path(&manifest, &format!("./{source}"))
                };
                if target.ends_with(".d.ts") {
                    // A legacy `types` entry can be the only way to find a
                    // source barrel (e.g. `main` names a bundled index.cjs.js).
                    // Follow the source, not the declarations themselves.
                    return if package.exports.is_none() && layout.is_some() {
                        source_module()
                    } else {
                        None
                    };
                }
                let relative = format!("./{}", target.trim_start_matches("./"));
                self.resolve_module_path(&manifest, &relative)
                    .or_else(source_module)
            })
            .collect();
        if !self.resolver.is_2_1_compatible() {
            let aliases = self.package_source_aliases(package);
            if aliases.root {
                if let Some(module) = package
                    .name
                    .as_ref()
                    .and_then(|name| self.resolve_module_path(&manifest, name))
                {
                    if module.starts_with(&package.dir) {
                        modules.push(module);
                    }
                }
            }
            let mut source_patterns: Vec<String> = export_targets(package)
                .into_iter()
                .filter(|(subpath, target)| subpath.contains('*') && target.contains('*'))
                .filter_map(|(_, target)| {
                    let source =
                        workspace_packages::source_target(&package.dir, target, layout.as_ref())?;
                    Some(
                        normalize_lexically(&package.dir.join(source))
                            .to_string_lossy()
                            .replace('\\', "/"),
                    )
                })
                .collect();
            source_patterns.extend(aliases.wildcards);
            if !source_patterns.is_empty() {
                // Wildcard entry modules can themselves be barrels. Look for
                // source matches rather than walking the unbuilt output dir.
                let _ = self.index_workspace_files();
                modules.extend(self.cache.files().into_iter().filter(|file| {
                    if !file.starts_with(&package.dir) {
                        return false;
                    }
                    let forms = specifier_forms(&file.to_string_lossy().replace('\\', "/"));
                    source_patterns.iter().any(|pattern| {
                        forms
                            .iter()
                            .any(|form| wildcard_capture(pattern, form).is_some())
                    })
                }));
            }
        }
        modules.sort();
        modules.dedup();
        let mut found = Vec::new();
        for module in modules {
            let specifiers = self.public_specifiers_of(&module);
            if specifiers.is_empty() {
                continue;
            }
            for name in self.export_names(&module, !self.resolver.is_2_1_compatible()) {
                if let Some((file, range)) = self.export_lands_on(&module, &name) {
                    for specifier in &specifiers {
                        found.push((file.clone(), range, format!("{specifier}#{name}")));
                    }
                }
            }
        }
        let found = Arc::new(found);
        self.package_exports
            .write()
            .insert(package.dir.clone(), Arc::clone(&found));
        found
    }

    /// The `export` entry points of a declaration named at `name_range` in
    /// `path`: the package's entry modules that export it, and its own file
    /// when that file is public itself (an `exports` pattern).
    fn export_entry_points(&self, path: &Path, name_range: ByteRange) -> Vec<EntryPoint> {
        let Some(package) = self.package_of(path) else {
            return Vec::new();
        };
        let mut labels: Vec<String> = self
            .package_exports(&package)
            .iter()
            .filter(|(file, range, _)| file == path && *range == name_range)
            .map(|(_, _, label)| label.clone())
            .collect();
        // Its own file, imported directly.
        if let Some(own) = self.cache.export_name_at(path, name_range) {
            for specifier in self.public_specifiers_of(path) {
                labels.push(format!("{specifier}#{own}"));
            }
        }
        labels.sort();
        labels.dedup();
        labels
            .into_iter()
            .map(|label| EntryPoint {
                kind: "export".to_string(),
                label,
            })
            .collect()
    }

    /// Places that change the binding at `range` or the value it holds.
    pub fn mutations(
        &self,
        file_path: &Path,
        content: &str,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        self.process_file_with(file_path, content, true)?;
        flow_query::applicable(self, file_path, range, flow_query::QueryKind::Mutations)?;
        Ok(flow_query::mutations(self, file_path, range, options))
    }
}

impl FlowHost for AccurateAnalyzer {
    fn parameter_inputs(&self) -> bool {
        true
    }

    fn refine_guarded_returns(&self) -> bool {
        !self.resolver.is_2_1_compatible()
    }

    fn contextual_callbacks(&self) -> bool {
        !self.resolver.is_2_1_compatible()
    }

    fn fluent_receiver_chains(&self) -> bool {
        !self.resolver.is_2_1_compatible()
    }

    fn canonical(&self, path: &Path) -> PathBuf {
        self.canonical_path(path)
    }

    fn flow(&self, path: &Path) -> Option<Arc<FileFlow>> {
        // A query reaches every file through here: when the process is
        // stopping, it ends at the next file instead of finishing.
        if language_core::analyses_stopping() {
            return None;
        }
        let _ = self.ensure_indexed_with(path, true);
        let hash = self.cache.content_hash(path)?;
        self.flows
            .get_or_build(path, hash, || self.cache.content(path))
    }

    fn content(&self, path: &Path) -> Option<Arc<str>> {
        self.cache.content(path)
    }

    /// Imports are resolved by the same module and re-export resolution that
    /// answers go-to-definition.
    fn resolve_import(
        &self,
        from: &Path,
        specifier: &str,
        export_name: &str,
    ) -> Option<(PathBuf, ByteRange)> {
        // Resolution depends on the importing file's directory only.
        let key = (
            from.parent().unwrap_or(&self.workspace_root).to_path_buf(),
            specifier.to_string(),
            export_name.to_string(),
        );
        if let Some(found) = self.import_targets.read().get(&key) {
            return found.clone();
        }
        let found = self
            .resolve_module(specifier, from)
            .ok()
            .and_then(|module| self.resolve_export(&module, export_name, &mut HashSet::new()))
            .map(|target| match target {
                ExportTarget::Symbol { path, symbol } => (path, symbol.range),
                ExportTarget::Site { path, range, .. } => (path, range),
            });
        self.import_targets.write().insert(key, found.clone());
        found
    }

    fn resolve_type_import(
        &self,
        from: &Path,
        specifier: &str,
        export_name: &str,
    ) -> Option<(PathBuf, ByteRange)> {
        let module = self.resolve_module(specifier, from).ok()?;
        let Some(declarations) = self.declaration_file(&module) else {
            return self.resolve_import(from, specifier, export_name);
        };
        // Cached with the value imports, under a name no export has.
        let key = (
            from.parent().unwrap_or(&self.workspace_root).to_path_buf(),
            specifier.to_string(),
            format!("\0type {export_name}"),
        );
        if let Some(found) = self.import_targets.read().get(&key) {
            return found.clone();
        }
        let found = self
            .resolve_export(&declarations, export_name, &mut HashSet::new())
            .map(|target| match target {
                ExportTarget::Symbol { path, symbol } => (path, symbol.range),
                ExportTarget::Site { path, range, .. } => (path, range),
            });
        self.import_targets.write().insert(key, found.clone());
        found.or_else(|| self.resolve_import(from, specifier, export_name))
    }

    fn module_path(&self, from: &Path, specifier: &str) -> Option<PathBuf> {
        let module = self.resolve_module(specifier, from).ok()?;
        Some(self.canonical(&module))
    }

    fn namespace_exports(&self, from: &Path, specifier: &str) -> Vec<(PathBuf, ByteRange)> {
        let Ok(module) = self.resolve_module(specifier, from) else {
            return Vec::new();
        };
        let names = self.export_names(&self.canonical(&module), false);
        if names.len() > 64 {
            return Vec::new();
        }
        names
            .iter()
            .filter_map(|name| self.resolve_import(from, specifier, name))
            .collect()
    }

    fn workspace_files(&self) -> Vec<PathBuf> {
        // Every file's facts are about to be needed: build them in the
        // indexing parse.
        self.flow_everywhere.store(true, Ordering::Relaxed);
        let _ = self.index_workspace_files();
        self.cache.files()
    }

    fn may_have_caller_sites(&self, path: &Path) -> bool {
        #[cfg(test)]
        if self.exhaustive_calls {
            return true;
        }
        self.cache
            .call_sites(path)
            .is_none_or(|sites| sites.callers)
    }

    fn may_have_incoming_sites(&self, path: &Path) -> bool {
        #[cfg(test)]
        if self.exhaustive_calls {
            return true;
        }
        self.cache
            .call_sites(path)
            .is_none_or(|sites| sites.incoming)
    }

    fn import_parse_error(&self, from: &Path, specifier: &str) -> Option<UnparsedFile> {
        let module = self.resolve_module(specifier, from).ok()?;
        let path = self.canonical(&module);
        let _ = self.ensure_indexed(&path);
        let message = self.parse_errors.read().get(&path)?.clone();
        Some(UnparsedFile {
            file_path: path,
            message,
        })
    }

    fn parse_failures(&self) -> Vec<UnparsedFile> {
        let mut failures: Vec<UnparsedFile> = self
            .parse_errors
            .read()
            .iter()
            .map(|(path, message)| UnparsedFile {
                file_path: path.clone(),
                message: message.clone(),
            })
            .collect();
        failures.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        failures
    }

    /// Callers answers are a snapshot: the table of every call is built once.
    fn caller_index(&self) -> Option<&CallerIndexSlot> {
        Some(&self.callers)
    }

    /// The workspace files with a hash of each one's text, and the parse
    /// failures: for a provider whose state is kept, so the next one can
    /// tell whether a table it kept is the one it would build.
    fn domain_stamp(&self) -> Option<u64> {
        use std::hash::{Hash, Hasher};
        self.kept.as_ref()?;
        let mut files: Vec<(PathBuf, u64)> = FlowHost::workspace_files(self)
            .into_iter()
            .filter_map(|file| {
                let hash = self.cache.content_hash(&file)?;
                Some((file, hash))
            })
            .collect();
        files.sort_unstable();
        let mut failures: Vec<(PathBuf, String)> = self
            .parse_errors
            .read()
            .iter()
            .map(|(path, message)| (path.clone(), message.clone()))
            .collect();
        failures.sort_unstable();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        files.hash(&mut hasher);
        failures.hash(&mut hasher);
        Some(hasher.finish())
    }

    fn entry_points_of(&self, path: &Path, flow: &FileFlow, function: u32) -> Vec<EntryPoint> {
        let Some(fact) = flow.functions.get(function as usize) else {
            return Vec::new();
        };
        let entry_binding = if self.resolver.is_2_1_compatible() {
            None
        } else {
            self.cache.entry_function_binding(path, fact.range)
        };
        let Some(name_range) = entry_binding
            .as_ref()
            .map(|(range, _)| *range)
            .or(fact.name_range)
        else {
            return Vec::new();
        };
        let mut found = self.export_entry_points(path, name_range);
        let rules = self.entry_point_rules.read();
        if !rules.is_empty() {
            let file = self.workspace_relative(path);
            let exports: Vec<String> = self
                .cache
                .export_name_at(path, name_range)
                .into_iter()
                .collect();
            found.extend(language_core::declared_entry_points(
                &rules,
                &FunctionEntry {
                    file: &file,
                    name: entry_binding
                        .as_ref()
                        .map(|(_, name)| name.as_str())
                        .or(fact.name.as_deref()),
                    exports: &exports,
                    decorators: flow
                        .decorators
                        .get(&function)
                        .map(|d| d.iter().map(|n| n.to_string()).collect::<Vec<_>>())
                        .as_deref()
                        .unwrap_or(&[]),
                },
            ));
        }
        found
    }

    fn relative_path(&self, path: &Path) -> String {
        self.workspace_relative(path)
    }

    fn typed_method_targets(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Vec<(PathBuf, u32)> {
        let decls = self.typed_declarations(path, flow, call);
        let Some(types) = self.types() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for decl in decls.iter().filter(|d| !d.library) {
            let found = self.functions_in_declaration(decl);
            if found.is_empty() {
                // A signature with no body (interface, abstract, overload):
                // the members that implement it, unless there are too many.
                for related in types.related_declarations(path, decl).decls {
                    out.extend(self.functions_in_declaration(&related));
                }
            } else {
                out.extend(found);
            }
        }
        out.sort();
        out.dedup();
        out
    }

    fn typed_declaration(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Option<FunctionRef> {
        let decl = self
            .typed_declarations(path, flow, call)
            .into_iter()
            .next()?;
        let content: Arc<str> = if decl.library {
            Arc::from(std::fs::read_to_string(&decl.path).ok()?)
        } else {
            self.cache.content(&self.canonical_path(&decl.path))?
        };
        let start = ts_api::skip_trivia(&content, ts_api::byte_of(&content, decl.pos16));
        let mut end = ts_api::byte_of(&content, decl.end16);
        // The checker's member nodes end with their `;` or `,`; the syntax
        // tree's do not.
        while end > start && matches!(content.as_bytes()[end as usize - 1], b';' | b',') {
            end -= 1;
        }
        let name = match &call.callee {
            CalleeFact::Member { property, .. } => Some(property.to_string()),
            CalleeFact::Node(_) => None,
        };
        Some(FunctionRef {
            file_path: if decl.library {
                decl.path
            } else {
                self.canonical_path(&decl.path)
            },
            range: ByteRange::new(start, end),
            name,
        })
    }
}

/// A file claimed for indexing. Dropped only while unwinding from a panic in
/// the parse (the normal paths `forget` it): the file is then given up as
/// unreadable and released, so threads waiting for it go on.
struct Claim<'a> {
    analyzer: &'a AccurateAnalyzer,
    path: &'a PathBuf,
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        self.analyzer
            .unreadable_files
            .write()
            .insert(self.path.clone());
        self.analyzer.indexing_in_progress.write().remove(self.path);
    }
}

/// Where an exported name lands after following re-exports.
#[derive(Debug, Clone)]
enum ExportTarget {
    /// A declaration in `path`.
    Symbol { path: PathBuf, symbol: Symbol },
    /// The chain stops at an export site in `path` (e.g. the source module
    /// can't be resolved, or `export default <expression>`).
    Site {
        path: PathBuf,
        range: ByteRange,
        name: String,
    },
}

/// What an import binds, for go-to-definition.
enum ImportTarget {
    Found(ExportTarget),
    /// The module was read and does not give the name one declaration.
    NotExported,
    /// A namespace import, or a module that does not resolve or parse.
    Unknown,
}

impl ExportTarget {
    /// Where it lands: two targets at the same place are one answer.
    fn lands_at(&self) -> (&Path, ByteRange) {
        match self {
            ExportTarget::Symbol { path, symbol } => (path, symbol.range),
            ExportTarget::Site { path, range, .. } => (path, *range),
        }
    }
}

/// The property read right after an expression that ends at `end`:
/// `.name`, `?.name` or `["name"]`, with the property's range.
fn member_after(content: &str, end: u32) -> Option<(String, ByteRange)> {
    let bytes = content.as_bytes();
    let mut at = end as usize;
    let skip_space = |mut at: usize| {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        at
    };
    at = skip_space(at);
    // `?.name` reads like `.name`; `?.["name"]` like `["name"]`.
    let mut dotted = false;
    if bytes.get(at) == Some(&b'?') && bytes.get(at + 1) == Some(&b'.') {
        at = skip_space(at + 2);
        dotted = bytes.get(at) != Some(&b'[');
    } else if bytes.get(at) == Some(&b'.') {
        at = skip_space(at + 1);
        dotted = true;
    }
    match bytes.get(at)? {
        _ if dotted => {
            let start = at;
            let mut stop = start;
            while stop < bytes.len()
                && (bytes[stop].is_ascii_alphanumeric()
                    || bytes[stop] == b'_'
                    || bytes[stop] == b'$'
                    || bytes[stop] >= 0x80)
            {
                stop += 1;
            }
            let name = content.get(start..stop)?;
            (!name.is_empty())
                .then(|| (name.to_string(), ByteRange::new(start as u32, stop as u32)))
        }
        b'[' => {
            let open = skip_space(at + 1);
            let quote = *bytes.get(open)?;
            if quote != b'"' && quote != b'\'' && quote != b'`' {
                return None;
            }
            let start = open + 1;
            let close = start + content.get(start..)?.find(quote as char)?;
            let name = content.get(start..close)?;
            Some((name.to_string(), ByteRange::new(start as u32, close as u32)))
        }
        _ => None,
    }
}

/// The name an import binding asks its source module for.
/// `.d.ts`, `.d.mts` or `.d.cts`: declarations, never a module's source.
fn is_declaration_file(path: &str) -> bool {
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

fn import_export_name(import: &ImportedSymbol) -> &str {
    if import.is_default {
        "default"
    } else {
        import
            .imported_name
            .as_deref()
            .unwrap_or(&import.local_name)
    }
}

/// A provider whose state is kept leaves it for the next one (see
/// [`crate::kept`]). Not with a running TypeScript checker: it holds texts
/// of its own.
impl Drop for AccurateAnalyzer {
    fn drop(&mut self) {
        let Some(info) = self.kept.take() else {
            return;
        };
        if matches!(self.types.get(), Some(Some(_))) {
            return;
        }
        let mut files = std::mem::take(self.pool.get_mut());
        files.extend(self.cache.drain());
        let state = crate::kept::State {
            files,
            flows: std::mem::take(&mut self.flows),
            types: self.types_enabled.load(Ordering::Relaxed),
            walk: info.walk,
            derived: crate::kept::Derived {
                module_paths: std::mem::take(self.module_paths.get_mut()),
                declaration_files: std::mem::take(self.declaration_files.get_mut()),
                callers: self.callers.kept(),
                importers: self.importers_index.kept(),
            },
        };
        crate::kept::keep(info.key, info.epoch, state);
    }
}

impl std::fmt::Debug for AccurateAnalyzer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccurateAnalyzer")
            .field("workspace_root", &self.workspace_root)
            .field("indexed_files_count", &self.indexed_files.read().len())
            .finish()
    }
}

/// Shared `oxc_resolver` settings used by both the physical- and
/// VFS-backed resolver pairs. Kept in one place so the two variants
/// behave identically for everything except filesystem access. Without
/// `alias`, as codemod 2.1 resolved (2.1 compatibility mode).
fn resolve_options(alias: bool) -> ResolveOptions {
    let options = default_resolve_options();
    if alias {
        options
    } else {
        ResolveOptions {
            extension_alias: Vec::new(),
            // 2.1 did not try `.mts`/`.cts` for an extensionless specifier.
            extensions: options
                .extensions
                .into_iter()
                .filter(|ext| ext != ".mts" && ext != ".cts")
                .collect(),
            ..options
        }
    }
}

fn default_resolve_options() -> ResolveOptions {
    ResolveOptions {
        extensions: vec![
            ".ts".to_string(),
            ".tsx".to_string(),
            ".js".to_string(),
            ".jsx".to_string(),
            ".mjs".to_string(),
            ".cjs".to_string(),
            ".mts".to_string(),
            ".cts".to_string(),
        ],
        // TypeScript ESM imports name the emitted file: `./a.js` is
        // `./a.ts` in the source tree.
        extension_alias: vec![
            (
                ".js".to_string(),
                vec![".ts".to_string(), ".tsx".to_string(), ".js".to_string()],
            ),
            (
                ".jsx".to_string(),
                vec![".tsx".to_string(), ".jsx".to_string()],
            ),
            (
                ".mjs".to_string(),
                vec![".mts".to_string(), ".mjs".to_string()],
            ),
            (
                ".cjs".to_string(),
                vec![".cts".to_string(), ".cjs".to_string()],
            ),
        ],
        main_fields: vec!["module".to_string(), "main".to_string()],
        condition_names: vec![
            "import".to_string(),
            "require".to_string(),
            "node".to_string(),
            "default".to_string(),
        ],
        ..Default::default()
    }
}

/// VFS-side analogue of `let p = root.join("tsconfig.json"); if p.exists()`.
/// Returns a `TsconfigDiscovery::Manual` pointing at the absolute path
/// that the VFS-backed resolver will then read through `VfsFileSystem`.
/// Falls back to `Auto` (resolver walks up from each file) when no root
/// tsconfig exists — `Auto` still queries via `VfsFileSystem`, so
/// per-package tsconfigs seeded into the VFS are still discovered.
fn vfs_tsconfig_discovery(workspace_root: &Path, fs_root: &VfsPath) -> Option<TsconfigDiscovery> {
    // Build the `/`-joined relative VFS key from `workspace_root`'s
    // components rather than string-slicing its stringified form. The
    // stringified approach broke on Windows (`C:\app\...` stripped only
    // a missing leading `/`, then `VfsPath::join` rejected the drive
    // prefix and we silently fell back to `Auto`, skipping any root
    // tsconfig the repo actually declared).
    let trimmed = workspace_root_to_vfs_key(workspace_root);
    let root_vp = if trimmed.is_empty() {
        fs_root.clone()
    } else {
        match fs_root.join(&trimmed) {
            Ok(p) => p,
            Err(_) => return Some(TsconfigDiscovery::Auto),
        }
    };

    let candidate = match root_vp.join("tsconfig.json") {
        Ok(p) => p,
        Err(_) => return Some(TsconfigDiscovery::Auto),
    };

    if candidate.exists().unwrap_or(false) {
        Some(TsconfigDiscovery::Manual(TsconfigOptions {
            config_file: workspace_root.join("tsconfig.json"),
            references: TsconfigReferences::Auto,
        }))
    } else {
        Some(TsconfigDiscovery::Auto)
    }
}

/// Collapse a filesystem `workspace_root` (possibly with a drive prefix
/// or backslash separators on Windows) into the `/`-joined relative
/// string VFS keys use. Shared with `VfsFileSystem::resolve_path` in
/// intent but lives here to avoid the crate's module-boundary cycle.
fn workspace_root_to_vfs_key(path: &Path) -> String {
    use std::path::Component;
    let mut out = String::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                if !out.is_empty() {
                    out.push('/');
                }
                out.push_str(&part.to_string_lossy());
            }
            Component::ParentDir => {
                if !out.is_empty() {
                    out.push('/');
                }
                out.push_str("..");
            }
            Component::Prefix(_) | Component::RootDir | Component::CurDir => {}
        }
    }
    out
}

/// Recursively walk `start` (a VFS directory) and invoke `on_file` for
/// every leaf whose extension is an indexable JS/TS flavor. `prefix` is
/// the absolute path prefix we hand back to callers (typically the
/// workspace root), so cache keys match what `ensure_indexed` expects.
fn walk_vfs_tree(start: &VfsPath, prefix: &str, on_file: &mut dyn FnMut(&Path)) {
    // Treat the root specially: empty-string path needs to stay empty so
    // vfs::join doesn't end up with a leading slash we can't strip.
    fn recurse(entry: &VfsPath, prefix: &str, on_file: &mut dyn FnMut(&Path)) {
        let Ok(meta) = entry.metadata() else {
            return;
        };
        match meta.file_type {
            VfsFileType::Directory => {
                let Ok(children) = entry.read_dir() else {
                    return;
                };
                for child in children {
                    recurse(&child, prefix, on_file);
                }
            }
            VfsFileType::File => {
                let path_str = entry.as_str();
                let ext = Path::new(path_str)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("");
                if matches!(ext, "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs") {
                    // Map the VFS path ("/app/src/foo.ts" or "src/foo.ts")
                    // back to the absolute form that matches the analyzer's
                    // cache keys. If the VFS already gave us the absolute
                    // form (starts with `/`), use it verbatim; otherwise
                    // prepend `prefix`.
                    let absolute = if path_str.starts_with('/') {
                        path_str.to_string()
                    } else if prefix.ends_with('/') {
                        format!("{prefix}{path_str}")
                    } else {
                        format!("{prefix}/{path_str}")
                    };
                    on_file(Path::new(&absolute));
                }
            }
        }
    }
    recurse(start, prefix, on_file);
}

/// Every module reference in the workspace, by the file it resolves to (see
/// `AccurateAnalyzer::importers`). References of one target are in file order.
/// One file's module references: the file, its content, and (target, reference) pairs.
type FileRefs = (PathBuf, Arc<str>, Vec<(PathBuf, language_core::Importer)>);

#[derive(Default)]
pub(crate) struct ImportersIndex {
    /// Canonical resolution target -> (source file, ordinal in by_file).
    /// Importer records are stored once, shared with the forward query.
    by_target: HashMap<PathBuf, Vec<(Arc<Path>, usize)>>,
    /// The same references by the file that makes them, with their targets.
    by_file: HashMap<PathBuf, Vec<(PathBuf, language_core::Importer)>>,
    contents: HashMap<PathBuf, Arc<str>>,
    unparsed: Vec<UnparsedFile>,
}

/// Calls that name a module for a test framework's mocks.
const MOCK_CALLS: [&str; 10] = [
    "jest.mock",
    "jest.doMock",
    "jest.unmock",
    "jest.requireActual",
    "jest.requireMock",
    "vi.mock",
    "vi.doMock",
    "vi.unmock",
    "vi.importActual",
    "vi.importMock",
];

/// ESM `import … from "m"` and `import "m"` lines of an MDX or Markdown
/// file: each line's range and specifier. Only single-line imports at the
/// start of a line.
fn esm_import_lines(content: &str) -> Vec<(ByteRange, String)> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_end();
        if trimmed.starts_with("import ") {
            let quoted = trimmed
                .rfind(" from ")
                .map(|at| &trimmed[at + 6..])
                .unwrap_or_else(|| trimmed["import ".len()..].trim_start())
                .trim_end_matches(';')
                .trim();
            let quote = quoted.chars().next();
            if matches!(quote, Some('"') | Some('\''))
                && quoted.len() >= 2
                && quoted.ends_with(quote.unwrap())
            {
                out.push((
                    ByteRange::new(offset as u32, (offset + trimmed.len()) as u32),
                    quoted[1..quoted.len() - 1].to_string(),
                ));
            }
        }
        offset += line.len();
    }
    out
}

/// `import "m";` statements (no bindings), by a scan of the source: their
/// range (the statement) and specifier. Comments and strings are skipped by
/// requiring the statement to start a line.
fn side_effect_imports(content: &str) -> Vec<(ByteRange, String)> {
    let mut out = Vec::new();
    let mut offset = 0usize;
    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        if let Some(rest) = trimmed.strip_prefix("import") {
            let rest_trimmed = rest.trim_start();
            if let Some(quote) = rest_trimmed
                .chars()
                .next()
                .filter(|c| *c == '"' || *c == '\'')
            {
                if let Some(end) = rest_trimmed[1..].find(quote) {
                    let specifier = &rest_trimmed[1..1 + end];
                    let start = offset + indent;
                    let stmt_len = trimmed.trim_end().len();
                    out.push((
                        ByteRange::new(start as u32, (start + stmt_len) as u32),
                        specifier.to_string(),
                    ));
                }
            }
        }
        offset += line.len();
    }
    out
}

/// Forms of a file a specifier can name: with its extension, without it,
/// its directory when it is an index file, and the `.js` output name of a
/// TypeScript file.
fn specifier_forms(target_str: &str) -> Vec<String> {
    let mut forms = vec![target_str.to_string()];
    if let Some(stem) = strip_js_extension(target_str) {
        forms.push(stem.to_string());
        for (source, output) in [
            (".tsx", ".js"),
            (".ts", ".js"),
            (".mts", ".mjs"),
            (".cts", ".cjs"),
        ] {
            if target_str.ends_with(source) && !target_str.ends_with(".d.ts") {
                forms.push(format!("{stem}{output}"));
                break;
            }
        }
        if let Some(dir) = stem.strip_suffix("/index") {
            forms.push(dir.to_string());
        }
    }
    forms
}

/// A workspace package: its directory, `name` and `exports`.
/// The declarations a package's entry modules export: (file, name range,
/// label such as `@acme/ui#Button`).
type PackageExports = Vec<(PathBuf, ByteRange, String)>;

struct PackageInfo {
    dir: PathBuf,
    name: Option<String>,
    exports: Option<serde_json::Value>,
    /// `main`, `module`, `types`, `typings` and `source`, as written.
    entries: Vec<String>,
}

#[derive(Default)]
struct PackageSourceAliases {
    root: bool,
    wildcards: Vec<String>,
}

/// TypeScript paths and package subpaths use a single `*`, which may
/// include directory separators but cannot match an empty package subpath.
fn wildcard_capture<'a>(pattern: &str, value: &'a str) -> Option<&'a str> {
    let (head, tail) = pattern.split_once('*')?;
    if tail.contains('*') {
        return None;
    }
    let captured = value.strip_prefix(head)?.strip_suffix(tail)?;
    (!captured.is_empty()).then_some(captured)
}

/// An exact export or a more specific wildcard shadows a broad export.
/// Include blocked (null) exports when deciding which key wins.
fn package_pattern_is_selected(package: &PackageInfo, pattern: &str, concrete: &str) -> bool {
    let Some(map) = package
        .exports
        .as_ref()
        .and_then(|exports| exports.as_object())
    else {
        return false;
    };
    let concrete = format!(".{concrete}");
    let pattern = format!(".{pattern}");
    let precedence = |key: &str| {
        key.split_once('*')
            .map(|(prefix, _)| (prefix.len(), key.len()))
    };
    !map.contains_key(&concrete)
        && !map.keys().any(|other| {
            precedence(other) > precedence(&pattern) && wildcard_capture(other, &concrete).is_some()
        })
}

/// The specifiers a package makes public that could name one of `forms` (the
/// target with and without extension): the bare name, and each `exports`
/// subpath, with `*` patterns matched against the target. Without `exports`
/// only the bare name (its `main`) is public. Candidates are checked by
/// resolving them afterwards.
fn public_specifiers(
    name: &str,
    package: &PackageInfo,
    forms: &[String],
    skip_root_wildcard: bool,
) -> Vec<String> {
    let mut out = vec![name.to_string()];
    let Some(exports @ serde_json::Value::Object(map)) = &package.exports else {
        return out;
    };
    // Conditions (`{ "import": ..., "types": ... }`) at the top: one "." entry.
    let entries: Vec<(&str, &serde_json::Value)> = if map.keys().any(|k| k.starts_with('.')) {
        map.iter().map(|(k, v)| (k.as_str(), v)).collect()
    } else {
        vec![(".", exports)]
    };
    for (key, value) in entries {
        if skip_root_wildcard && key == "./*" {
            continue;
        }
        let Some(subpath) = key.strip_prefix('.') else {
            continue;
        };
        let mut targets = Vec::new();
        string_leaves(value, &mut targets);
        for target in targets {
            let pattern = normalize_lexically(&package.dir.join(target));
            let pattern = pattern.to_string_lossy().replace('\\', "/");
            match (subpath.split_once('*'), pattern.split_once('*')) {
                (Some((key_head, key_tail)), Some((head, tail))) => {
                    for form in forms {
                        if let Some(middle) = form
                            .strip_prefix(head)
                            .and_then(|rest| rest.strip_suffix(tail))
                        {
                            out.push(format!("{name}{key_head}{middle}{key_tail}"));
                        }
                    }
                }
                (None, None) => out.push(format!("{name}{subpath}")),
                _ => {}
            }
        }
    }
    out
}

/// Each `exports` subpath (`""` for `"."`, `"/button"`) with every target
/// it names.
fn export_targets(package: &PackageInfo) -> Vec<(&str, &str)> {
    let mut out = Vec::new();
    let entries: Vec<(&str, &serde_json::Value)> = match &package.exports {
        Some(exports @ serde_json::Value::Object(map)) => {
            if map.keys().any(|k| k.starts_with('.')) {
                map.iter().map(|(k, v)| (k.as_str(), v)).collect()
            } else {
                vec![(".", exports)]
            }
        }
        Some(exports @ serde_json::Value::String(_)) => vec![(".", exports)],
        _ => Vec::new(),
    };
    for (key, value) in entries {
        let Some(subpath) = key.strip_prefix('.') else {
            continue;
        };
        let mut targets = Vec::new();
        string_leaves(value, &mut targets);
        out.extend(targets.into_iter().map(|target| (subpath, target)));
    }
    out
}

/// Every string in an `exports` value (conditions and fallbacks included).
fn string_leaves<'a>(value: &'a serde_json::Value, out: &mut Vec<&'a str>) {
    match value {
        serde_json::Value::String(s) => out.push(s),
        serde_json::Value::Array(items) => items.iter().for_each(|v| string_leaves(v, out)),
        serde_json::Value::Object(map) => map.values().for_each(|v| string_leaves(v, out)),
        _ => {}
    }
}

/// The path without a JavaScript or TypeScript extension, if it has one.
fn strip_js_extension(path: &str) -> Option<&str> {
    const EXTENSIONS: [&str; 10] = [
        ".d.ts", ".tsx", ".ts", ".mts", ".cts", ".jsx", ".js", ".mjs", ".cjs", ".json",
    ];
    EXTENSIONS.iter().find_map(|ext| path.strip_suffix(ext))
}

/// `./x` / `../x` from `from_dir` to `target`.
fn relative_specifier(from_dir: &Path, target: &Path) -> String {
    let from: Vec<_> = from_dir.components().collect();
    let to: Vec<_> = target.components().collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_string(); from.len() - shared];
    parts.extend(
        to[shared..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().to_string()),
    );
    let joined = parts.join("/");
    if joined.starts_with("..") {
        joined
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        format!("./{joined}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_workspace() -> TempDir {
        let dir = TempDir::new().unwrap();

        // Create a simple test file
        let utils_content = r#"
export function add(a: number, b: number): number {
    return a + b;
}

export const PI = 3.14159;
"#;
        fs::write(dir.path().join("utils.ts"), utils_content).unwrap();

        let main_content = r#"
import { add, PI } from './utils';

const result = add(1, 2);
console.log(PI);
"#;
        fs::write(dir.path().join("main.ts"), main_content).unwrap();

        dir
    }

    #[test]
    fn test_accurate_process_file() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let content = fs::read_to_string(workspace.path().join("utils.ts")).unwrap();
        let result = analyzer.process_file(&workspace.path().join("utils.ts"), &content);

        assert!(result.is_ok());
        assert!(!analyzer.cache.is_empty());
    }

    #[test]
    fn test_accurate_process_file_early_out_on_same_content() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let path = workspace.path().join("utils.ts");

        let canonical = path.canonicalize().unwrap();
        let content = fs::read_to_string(&path).unwrap();

        analyzer.process_file(&path, &content).unwrap();
        let after_first = analyzer
            .cache
            .get(&canonical)
            .expect("cached after first call");

        analyzer.process_file(&path, &content).unwrap();
        let after_repeat = analyzer
            .cache
            .get(&canonical)
            .expect("still cached after repeat");
        assert_eq!(after_first.1, after_repeat.1, "content preserved on repeat");
        assert_eq!(
            after_first.0.symbols.len(),
            after_repeat.0.symbols.len(),
            "symbols preserved on repeat"
        );

        let modified = format!("{content}\nexport const added = 1;\n");
        analyzer.process_file(&path, &modified).unwrap();
        let after_mod = analyzer
            .cache
            .get(&canonical)
            .expect("still cached after modify");
        assert_eq!(
            &*after_mod.1, modified,
            "content replaced on modified input"
        );
        assert!(
            after_mod.0.symbols.len() > after_first.0.symbols.len(),
            "re-parsed symbols reflect the appended export (before={}, after={})",
            after_first.0.symbols.len(),
            after_mod.0.symbols.len(),
        );
    }

    #[test]
    fn test_accurate_resolve_module() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let main_path = workspace.path().join("main.ts");
        let result = analyzer.resolve_module("./utils", &main_path);

        assert!(result.is_ok());
        let resolved = result.unwrap();
        assert!(resolved.to_string_lossy().contains("utils"));
    }

    #[test]
    fn test_accurate_get_definition_local() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let file_path = workspace.path().join("utils.ts");
        let content = fs::read_to_string(&file_path).unwrap();

        // Find definition of 'add' function
        // "add" appears at byte 17 in "export function add"
        let result = analyzer.get_definition(
            &file_path,
            &content,
            ByteRange::new(17, 20),
            DefinitionOptions::default(),
        );

        assert!(result.is_ok());
        let definition = result.unwrap();
        assert!(definition.is_some());

        let def = definition.unwrap();
        assert_eq!(def.location.name, "add");
        assert_eq!(def.location.kind, language_core::SymbolKind::Function);
        assert!(!def.content.is_empty());
        assert_eq!(def.kind, DefinitionKind::Local);
    }

    #[test]
    fn a_definition_in_a_js_file_with_jsx_is_found() {
        let dir = TempDir::new().unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let content = "const Local = () => null;\nexport default <Local />;\n";
        for name in ["index.js", "index.jsx"] {
            let file_path = dir.path().join(name);
            fs::write(&file_path, content).unwrap();
            let start = content.rfind("Local").unwrap() as u32;
            let definition = analyzer
                .get_definition(
                    &file_path,
                    content,
                    ByteRange::new(start, start + 5),
                    DefinitionOptions::default(),
                )
                .unwrap_or_else(|e| panic!("{name}: {e}"))
                .unwrap_or_else(|| panic!("{name}: no definition"));
            assert_eq!(definition.location.name, "Local", "{name}");
            assert_eq!(definition.location.range.start, 6, "{name}");
        }
    }

    #[test]
    fn test_accurate_find_references_local() {
        let dir = TempDir::new().unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        let content = r#"
const x = 1;
const y = x + 2;
console.log(x);
        "#;
        let file_path = dir.path().join("test.ts");
        fs::write(&file_path, content).unwrap();

        // Find references to 'x' (definition at byte 7)
        let result = analyzer.find_references(&file_path, content, ByteRange::new(7, 8));

        assert!(result.is_ok());
        let references = result.unwrap();

        // Should find 2 references (not including the definition itself)
        assert!(
            references.total_count() >= 2,
            "Expected at least 2 references (usages only, not definition), got {}",
            references.total_count()
        );

        // Each file should have content
        for file in &references.files {
            assert!(!file.content.is_empty());
        }
    }

    #[test]
    fn test_accurate_get_definition_imported() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let main_path = workspace.path().join("main.ts");
        let content = fs::read_to_string(&main_path).unwrap();

        // Process main.ts first to populate cache
        analyzer.process_file(&main_path, &content).unwrap();

        // Find 'add' in the import statement
        // "add" appears in "import { add, PI } from './utils';"
        // Need to find the exact byte position
        let add_pos = content.find("add").unwrap();
        let result = analyzer.get_definition(
            &main_path,
            &content,
            ByteRange::new(add_pos as u32, (add_pos + 3) as u32),
            DefinitionOptions::default(),
        );

        assert!(result.is_ok());
        let definition = result.unwrap();

        if let Some(def) = definition {
            assert_eq!(def.location.name, "add");
            assert!(def.location.file_path.to_string_lossy().contains("utils"));
            assert!(!def.content.is_empty());
            assert_eq!(def.kind, DefinitionKind::External);
        }
    }

    #[test]
    fn test_accurate_find_references_cross_file() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let utils_path = workspace.path().join("utils.ts");
        let utils_content = fs::read_to_string(&utils_path).unwrap();

        // Process both files
        analyzer.process_file(&utils_path, &utils_content).unwrap();

        let main_path = workspace.path().join("main.ts");
        let main_content = fs::read_to_string(&main_path).unwrap();
        analyzer.process_file(&main_path, &main_content).unwrap();

        // Find references to 'add' function (defined in utils.ts)
        let add_pos = utils_content.find("add").unwrap();
        let result = analyzer.find_references(
            &utils_path,
            &utils_content,
            ByteRange::new(add_pos as u32, (add_pos + 3) as u32),
        );

        assert!(result.is_ok());
        let references = result.unwrap();

        // Should find at least the import in main.ts (definition is not included)
        assert!(
            references.total_count() >= 1,
            "Expected at least 1 reference (import), got {}",
            references.total_count()
        );

        // Each file should have content
        for file in &references.files {
            assert!(!file.content.is_empty());
        }
    }

    #[test]
    fn test_accurate_get_type() {
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());

        let file_path = workspace.path().join("utils.ts");
        let content = fs::read_to_string(&file_path).unwrap();

        // Get type of 'PI' constant
        let pi_pos = content.find("PI").unwrap();
        let result = analyzer.get_type(
            &file_path,
            &content,
            ByteRange::new(pi_pos as u32, (pi_pos + 2) as u32),
        );

        // Types come from the TypeScript 7 checker when one is configured
        // (CODEMOD_TS_API); without it there is no answer.
        let result = result.unwrap();
        if analyzer.types().is_some() {
            assert!(result.is_some(), "the checker answers for PI");
        } else {
            assert!(result.is_none());
        }
    }

    /// Types turned on with no checker to answer: typeOf says so instead of
    /// answering nothing, which read as "no floating promises".
    #[test]
    fn types_on_without_a_checker_is_an_error() {
        if std::env::var_os("CODEMOD_TS_API").is_some() {
            return;
        }
        let workspace = create_test_workspace();
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());
        analyzer.enable_types();
        let file_path = workspace.path().join("utils.ts");
        let content = fs::read_to_string(&file_path).unwrap();
        let pi_pos = content.find("PI").unwrap() as u32;

        let error = analyzer
            .get_type(&file_path, &content, ByteRange::new(pi_pos, pi_pos + 2))
            .unwrap_err();

        let message = error.to_string();
        assert!(
            message.starts_with("typeOf: no TypeScript 7 checker was found"),
            "{message}"
        );
        assert!(message.contains("CODEMOD_TS_API"), "{message}");
    }

    #[test]
    fn test_tsconfig_paths_scoped_package() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();

        // Create tsconfig with scoped package path mapping
        let tsconfig = r#"{
            "compilerOptions": {
                "baseUrl": ".",
                "paths": {
                    "@acme/package-b/*": ["./packages/package-b/src/*"]
                }
            }
        }"#;
        fs::write(root.join("tsconfig.json"), tsconfig).unwrap();

        // Create the package files
        fs::create_dir_all(root.join("packages/package-b/src/components")).unwrap();
        fs::write(
            root.join("packages/package-b/src/components/index.ts"),
            "export { Button } from './Button';",
        )
        .unwrap();
        fs::write(
            root.join("packages/package-b/src/components/Button.ts"),
            "export function Button() { return 'button'; }",
        )
        .unwrap();

        // Create consumer
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("src/App.ts"),
            "import { Button } from '@acme/package-b/components';",
        )
        .unwrap();

        let analyzer = AccurateAnalyzer::new(root.to_path_buf());

        // Test resolution
        let app_path = root.join("src/App.ts");
        let result = analyzer.resolve_module("@acme/package-b/components", &app_path);
        assert!(
            result.is_ok(),
            "Should resolve @acme/package-b/components, got: {:?}",
            result
        );
    }

    #[test]
    fn test_tsconfig_paths_tilde_alias() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();

        let tsconfig = r#"{
            "compilerOptions": {
                "baseUrl": ".",
                "paths": {
                    "~/*": ["./src/*"]
                }
            }
        }"#;
        fs::write(root.join("tsconfig.json"), tsconfig).unwrap();

        fs::create_dir_all(root.join("src/components")).unwrap();
        fs::write(
            root.join("src/components/index.ts"),
            "export { Button } from './Button';",
        )
        .unwrap();

        let analyzer = AccurateAnalyzer::new(root.to_path_buf());
        let app_path = root.join("src/App.ts");
        let result = analyzer.resolve_module("~/components", &app_path);
        assert!(
            result.is_ok(),
            "Should resolve ~/components, got: {:?}",
            result
        );
    }

    #[test]
    fn test_vfs_resolver_respects_tsconfig_paths() {
        use vfs::MemoryFS;

        // Stand up a MemoryFS snapshot of what pg_ast_grep would seed:
        // a single tsconfig at /app/tsconfig.json declaring a `~/*` alias
        // onto `./src/*`, plus the target file the alias should resolve to.
        // All paths are absolute under /app to mimic SANDBOX_ROOT usage.
        let fs_root: VfsPath = MemoryFS::new().into();
        fs_root.join("app/src").unwrap().create_dir_all().unwrap();

        let tsconfig = r#"{
            "compilerOptions": {
                "baseUrl": ".",
                "paths": {
                    "~/*": ["./src/*"]
                }
            }
        }"#;
        {
            use std::io::Write;
            let mut w = fs_root
                .join("app/tsconfig.json")
                .unwrap()
                .create_file()
                .unwrap();
            w.write_all(tsconfig.as_bytes()).unwrap();
        }
        {
            use std::io::Write;
            let mut w = fs_root
                .join("app/src/utils.ts")
                .unwrap()
                .create_file()
                .unwrap();
            w.write_all(b"export const x = 1;").unwrap();
        }

        let analyzer = AccurateAnalyzer::new_with_fs_and_walker(
            PathBuf::from("/app"),
            fs_root,
            WorkspaceWalker::Vfs,
        );

        // The analyzer should read tsconfig from the VFS, parse the `~`
        // alias, and resolve `~/utils` to `/app/src/utils.ts` — all
        // without touching the real disk.
        let from = PathBuf::from("/app/src/App.ts");
        let resolved = analyzer
            .resolve_module("~/utils", &from)
            .expect("~/utils should resolve via tsconfig.paths that was seeded into the VFS");
        assert!(
            resolved.to_string_lossy().contains("utils"),
            "unexpected resolution: {resolved:?}"
        );
    }

    #[test]
    fn test_vfs_walker_resolves_import_through_barrel() {
        use vfs::MemoryFS;

        // Mirrors pg_ast_grep's layout: `/app` is the workspace root
        // and all files are stored at their absolute sandboxed paths in
        // a MemoryFS. A consumer imports via a relative barrel
        // (`./utils`), the barrel re-exports from a sibling module
        // (`./math`), and the analyzer must successfully index the
        // barrel. Before the `read_file` path-mapping fix, the
        // analyzer's strip-prefix lookup couldn't find the barrel's
        // content in the VFS and `get_definition` returned `None` —
        // silently losing every cross-file query (the insights/CLI
        // parity bug).
        //
        // The definition follows the barrel's re-export through to the
        // declaration in `math.ts`, flagged as an external (cross-file) kind.
        let fs_root: VfsPath = MemoryFS::new().into();
        fs_root.join("app/utils").unwrap().create_dir_all().unwrap();

        let files = [
            (
                "app/utils/math.ts",
                "export function add(a: number, b: number): number { return a + b; }\n",
            ),
            ("app/utils/index.ts", "export { add } from './math';\n"),
            (
                "app/main.ts",
                "import { add } from './utils';\nconst x = add(1, 2);\n",
            ),
        ];
        for (path, content) in files {
            use std::io::Write;
            let mut w = fs_root.join(path).unwrap().create_file().unwrap();
            w.write_all(content.as_bytes()).unwrap();
        }

        let analyzer = AccurateAnalyzer::new_with_fs_and_walker(
            PathBuf::from("/app"),
            fs_root,
            WorkspaceWalker::Vfs,
        );

        let main_path = PathBuf::from("/app/main.ts");
        let main_content = "import { add } from './utils';\nconst x = add(1, 2);\n";
        let add_pos = main_content.find("add").unwrap();
        analyzer
            .process_file(&main_path, main_content)
            .expect("process_file on main.ts must succeed");

        let def = analyzer
            .get_definition(
                &main_path,
                main_content,
                ByteRange::new(add_pos as u32, (add_pos + 3) as u32),
                DefinitionOptions::default(),
            )
            .expect("get_definition must not error")
            .expect(
                "get_definition must find a cross-file definition for `add` — \
                 when this returns None the analyzer is unable to read the \
                 barrel from the VFS (the path-mapping regression)",
            );

        let file_str = def.location.file_path.to_string_lossy().into_owned();
        assert!(
            file_str.ends_with("utils/math.ts"),
            "expected definition followed through the barrel to utils/math.ts, got {file_str:?}"
        );
        assert_eq!(def.location.name, "add");
        assert_eq!(def.location.kind, language_core::SymbolKind::Function);
        assert_eq!(def.kind, DefinitionKind::External);
    }

    #[test]
    fn test_resolve_local_import_with_broken_tsconfig_extends() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();

        // tsconfig extends a package that doesn't exist (simulates missing node_modules)
        fs::create_dir_all(root.join("packages/api/src/utils")).unwrap();
        fs::write(
            root.join("packages/api/tsconfig.json"),
            r#"{
                "extends": "@acme/tsconfig/internal-package.json",
                "compilerOptions": {
                    "rootDir": "."
                }
            }"#,
        )
        .unwrap();

        fs::write(
            root.join("packages/api/src/utils/index.ts"),
            "export { helper } from './helper';",
        )
        .unwrap();
        fs::write(
            root.join("packages/api/src/utils/helper.ts"),
            "export function helper() { return 1; }",
        )
        .unwrap();
        fs::write(
            root.join("packages/api/src/main.ts"),
            "import { helper } from './utils';",
        )
        .unwrap();

        let analyzer = AccurateAnalyzer::new(root.to_path_buf());
        let main_path = root.join("packages/api/src/main.ts");

        // Should resolve even without node_modules thanks to fallback resolver
        let result = analyzer.resolve_module("./utils", &main_path);
        assert!(
            result.is_ok(),
            "Should resolve ./utils via fallback when tsconfig extends is broken, got: {:?}",
            result
        );
    }

    /// Lays out the demo monorepo shape: a root tsconfig without `paths`,
    /// `packages/tsconfig.json` mapping `@demo/shared` to the barrel, and a
    /// barrel re-exporting from `./dates`.
    fn create_monorepo(with_node_modules_link: bool, with_nested_paths: bool) -> TempDir {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::write(
            root.join("tsconfig.json"),
            r#"{ "compilerOptions": { "strict": true }, "include": ["workflows"] }"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("packages/shared/src")).unwrap();
        fs::create_dir_all(root.join("packages/web/src")).unwrap();
        if with_nested_paths {
            fs::write(
                root.join("packages/tsconfig.json"),
                r#"{
                    "compilerOptions": {
                        "baseUrl": ".",
                        "paths": { "@demo/shared": ["./shared/src/index.ts"] }
                    },
                    "include": ["*/src"]
                }"#,
            )
            .unwrap();
        }
        fs::write(
            root.join("packages/shared/package.json"),
            r#"{ "name": "@demo/shared", "main": "src/index.ts" }"#,
        )
        .unwrap();
        fs::write(
            root.join("packages/shared/src/dates.ts"),
            "export function toMoment(d: Date) { return d; }\n",
        )
        .unwrap();
        fs::write(
            root.join("packages/shared/src/index.ts"),
            "export { toMoment } from \"./dates\";\n",
        )
        .unwrap();
        fs::write(
            root.join("packages/web/src/app.ts"),
            "import { toMoment } from \"@demo/shared\";\ntoMoment(new Date());\n",
        )
        .unwrap();
        if with_node_modules_link {
            fs::create_dir_all(root.join("node_modules/@demo")).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(
                "../../packages/shared",
                root.join("node_modules/@demo/shared"),
            )
            .unwrap();
        }
        dir
    }

    fn assert_import_reaches_dates(workspace: &TempDir) {
        let analyzer = AccurateAnalyzer::new(workspace.path().to_path_buf());
        let app = workspace.path().join("packages/web/src/app.ts");
        let content = fs::read_to_string(&app).unwrap();
        let pos = content.find("toMoment").unwrap() as u32;
        let def = analyzer
            .get_definition(
                &app,
                &content,
                ByteRange::new(pos, pos + 8),
                DefinitionOptions::default(),
            )
            .unwrap()
            .expect("definition for imported toMoment");
        assert_eq!(def.kind, DefinitionKind::External, "{def:?}");
        assert!(
            def.location
                .file_path
                .ends_with("packages/shared/src/dates.ts"),
            "expected dates.ts, got {:?}",
            def.location.file_path
        );
        assert_eq!(def.location.kind, language_core::SymbolKind::Function);
    }

    #[test]
    #[cfg(unix)]
    fn test_workspace_package_name_follows_barrel() {
        let workspace = create_monorepo(true, false);
        assert_import_reaches_dates(&workspace);
    }

    #[test]
    fn test_nested_tsconfig_paths_follow_barrel() {
        let workspace = create_monorepo(false, true);
        assert_import_reaches_dates(&workspace);
    }

    #[test]
    fn project_references_resolve_unbuilt_workspace_packages() {
        let dir = TempDir::new().unwrap();
        let app = "import { serve } from '@demo/server/node';\nexport function run() { return serve(); }\n";
        let implementation = "export function serve() { return 1; }\n";
        for (path, source) in [
            (
                "tsconfig.json",
                r#"{
                    // A solution config, not a package-manager workspace.
                    "files": [],
                    "references": [{ "path": "./apps/web" }],
                }"#,
            ),
            (
                "apps/web/tsconfig.json",
                r#"{ "references": [{ "path": "../../packages/server/tsconfig.build.json" }] }"#,
            ),
            ("apps/web/src/main.ts", app),
            (
                "packages/server/package.json",
                r#"{ "name": "@demo/server", "exports": { "./node": {
                    "types": "./lib/node/main.d.ts", "node": "./lib/node/main.js"
                } } }"#,
            ),
            (
                "packages/server/tsconfig.build.json",
                r#"{ "compilerOptions": { "composite": true } }"#,
            ),
            (
                "packages/server/src/node/main.ts",
                "export { serve } from './impl';\n",
            ),
            ("packages/server/src/node/impl.ts", implementation),
            (
                "packages/unlinked/package.json",
                r#"{ "name": "@demo/unlinked", "main": "./index.ts" }"#,
            ),
            (
                "packages/unlinked/index.ts",
                "export const notLinked = true;",
            ),
        ] {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, source).unwrap();
        }
        let main = dir.path().join("apps/web/src/main.ts");
        let target = dir.path().join("packages/server/src/node/impl.ts");
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let call_at = app.find("serve()").unwrap() as u32;
        let definition =
            followed_definition(&analyzer, &main, app, ByteRange::new(call_at, call_at + 5))
                .expect("definition of referenced package export");
        assert_eq!(
            definition.location.file_path,
            target.canonicalize().unwrap()
        );
        assert_eq!(definition.location.range, range_of(implementation, "serve"));

        let callers = analyzer
            .call_graph(
                &target,
                implementation,
                range_of(implementation, "serve"),
                CallGraphOptions {
                    direction: language_core::CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap();
        let sites: Vec<_> = callers
            .files
            .iter()
            .flat_map(|file| &file.entries)
            .filter_map(|entry| entry.call_site.as_ref())
            .collect();
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].0, main.canonicalize().unwrap());
        assert!(analyzer
            .resolve_module_path(&main, "@demo/unlinked")
            .is_none());

        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert!(compat
            .resolve_module_path(&main, "@demo/server/node")
            .is_none());
    }

    #[test]
    fn test_reexport_cycle_terminates() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("a.ts"), "export * from './b';\n").unwrap();
        fs::write(dir.path().join("b.ts"), "export * from './a';\n").unwrap();
        let main = dir.path().join("main.ts");
        let content = "import { missing } from './a';\nmissing();\n";
        fs::write(&main, content).unwrap();

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let pos = content.find("missing").unwrap() as u32;
        let def = analyzer
            .get_definition(
                &main,
                content,
                ByteRange::new(pos, pos + 7),
                DefinitionOptions::default(),
            )
            .unwrap();
        // The cycle ends, and neither module exports the name.
        assert!(def.is_none(), "{def:?}");
    }

    #[test]
    fn test_reexport_ignores_same_named_local_in_barrel() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("impl.ts"), "export function thing() {}\n").unwrap();
        fs::write(
            dir.path().join("index.ts"),
            "function helper() { const thing = 1; return thing; }\nexport { thing } from './impl';\n",
        )
        .unwrap();
        let main = dir.path().join("main.ts");
        let content = "import { thing } from './index';\nthing();\n";
        fs::write(&main, content).unwrap();

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let pos = content.find("thing").unwrap() as u32;
        let def = analyzer
            .get_definition(
                &main,
                content,
                ByteRange::new(pos, pos + 5),
                DefinitionOptions::default(),
            )
            .unwrap()
            .unwrap();
        assert!(
            def.location.file_path.ends_with("impl.ts"),
            "{:?}",
            def.location.file_path
        );
    }

    /// TypeScript ESM style: `./impl.js` names the emitted file of `impl.ts`.
    #[test]
    fn js_extension_import_finds_the_ts_source() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("impl.ts"), "export function thing() {}\n").unwrap();
        fs::write(
            dir.path().join("view.tsx"),
            "export const View = () => null;\n",
        )
        .unwrap();
        let main = dir.path().join("main.ts");
        let content = "import { thing } from './impl.js';\nimport { View } from './view.jsx';\nfunction run() { thing(); View(); }\n";
        fs::write(&main, content).unwrap();

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        for (needle, file) in [("thing", "impl.ts"), ("View", "view.tsx")] {
            let def = analyzer
                .get_definition(
                    &main,
                    content,
                    range_of(content, needle),
                    DefinitionOptions::default(),
                )
                .unwrap()
                .unwrap();
            assert!(
                def.location.file_path.ends_with(file),
                "{needle}: {:?}",
                def.location.file_path
            );
        }
        let callees = analyzer
            .call_graph(
                &main,
                content,
                range_of(content, "run"),
                CallGraphOptions::default(),
            )
            .unwrap();
        assert_eq!(entry_names(&callees), ["thing", "View"]);
    }

    /// A dense call graph (each function calls the next several times, the
    /// last calls the first) multiplies call contexts. An interprocedural
    /// walk over it must stop quickly, bounded and marked truncated.
    #[test]
    fn interprocedural_fan_out_terminates() {
        let dir = TempDir::new().unwrap();
        let count = 30;
        let mut lib = String::new();
        for i in 0..count {
            let next = (i + 1) % count;
            let calls: Vec<String> = (0..6).map(|_| format!("f{next}(x)")).collect();
            lib.push_str(&format!(
                "export function f{i}(x) {{ return {} + sink(x); }}\n",
                calls.join(" + ")
            ));
        }
        fs::write(dir.path().join("lib.js"), &lib).unwrap();
        let main = dir.path().join("main.js");
        let mut content = String::from("import { f0, f5, f9 } from './lib.js';\n");
        for i in 0..20 {
            content.push_str(&format!(
                "const a{i} = f0(input{i}) + f5(a{i}) + f9(a{i});\n"
            ));
        }
        fs::write(&main, &content).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let range = range_of(&content, "input0");
        for direction in [
            language_core::FlowDirection::Forward,
            language_core::FlowDirection::Backward,
        ] {
            let started = std::time::Instant::now();
            let result = analyzer
                .data_flow(
                    &main,
                    &content,
                    range,
                    FlowOptions {
                        direction,
                        interprocedural: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            let steps: usize = result.files.iter().map(|f| f.steps.len()).sum();
            assert!(
                started.elapsed() < std::time::Duration::from_secs(20),
                "{direction:?} took {:?}",
                started.elapsed()
            );
            assert!(steps <= 50_000, "{direction:?}: {steps} steps");
        }
        // Backward from inside the cycle fans out to every caller.
        let lib_path = dir.path().join("lib.js");
        let started = std::time::Instant::now();
        let result = analyzer
            .data_flow(
                &lib_path,
                &lib,
                range_of(&lib, "sink(x)"),
                FlowOptions {
                    interprocedural: true,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(20));
        assert!(result.truncated, "the caps should have cut this answer");
    }

    /// A summary of g says what g passes through h. Once h changes, the
    /// argument step into g follows the new h, though g's file is unchanged.
    #[test]
    fn summaries_follow_an_edited_callee() {
        let dir = TempDir::new().unwrap();
        let write = |name: &str, content: &str| {
            let path = dir.path().join(name);
            fs::write(&path, content).unwrap();
            path
        };
        write(
            "g.ts",
            "import { h } from './h';\nexport function g(x) { return h(x); }\n",
        );
        let h = write("h.ts", "export function h(x) { return x; }\n");
        let main_content = "import { g } from './g';\nconst a = g(input);\n";
        let main = write("main.ts", main_content);
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let g_carries_input = || {
            let result = analyzer
                .data_flow(
                    &main,
                    main_content,
                    range_of(main_content, "input"),
                    FlowOptions {
                        direction: language_core::FlowDirection::Forward,
                        one_hop: true,
                        across_calls: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            let argument = result
                .files
                .iter()
                .flat_map(|f| &f.steps)
                .find(|s| s.via == language_core::FlowEdgeKind::Argument)
                .expect("an argument step");
            !argument.stop
        };
        assert!(g_carries_input());

        let new_h = "export function h(x) { return 1; }\n";
        fs::write(&h, new_h).unwrap();
        analyzer.process_file(&h, new_h).unwrap();

        assert!(!g_carries_input());
    }

    /// The stale-flags demo deleted a live email template: its only uses
    /// were through default imports, and references() did not see them.
    #[test]
    fn references_follow_default_imports() {
        let dir = TempDir::new().unwrap();
        let cases = [
            (
                "decl.tsx",
                "export default function WelcomeEmail() { return null; }\n",
                "WelcomeEmail",
            ),
            (
                "named.ts",
                "function resetEmail() { return 1; }\nexport default resetEmail;\n",
                "resetEmail",
            ),
            (
                "aliased.ts",
                "const invoiceEmail = () => 2;\nexport { invoiceEmail as default };\n",
                "invoiceEmail",
            ),
        ];
        for (file, source, _) in &cases {
            fs::write(dir.path().join(file), source).unwrap();
        }
        fs::write(
            dir.path().join("barrel.ts"),
            "export { default as Invoice } from './aliased';\nexport { default } from './named';\n",
        )
        .unwrap();
        let send = dir.path().join("send.tsx");
        fs::write(
            &send,
            "import Welcome from './decl';\nimport reset from './named';\nimport { Invoice } from './barrel';\nimport barrelDefault from './barrel';\nexport const a = <Welcome />;\nexport const b = reset();\nexport const c = Invoice();\nexport const d = barrelDefault();\n",
        )
        .unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let expected: [&[&str]; 3] = [
            &["Welcome", "Welcome"],
            &[
                "reset",
                "reset",
                "barrelDefault",
                "barrelDefault",
                "default",
            ],
            &["Invoice", "Invoice", "default"],
        ];
        for ((file, source, name), expected) in cases.iter().zip(expected) {
            let path = dir.path().join(file);
            let result = analyzer
                .find_references(&path, source, range_of(source, name))
                .unwrap();
            let mut found: Vec<String> = result
                .files
                .iter()
                .filter(|f| !f.file_path.ends_with(file))
                .flat_map(|f| {
                    f.locations.iter().map(|l| {
                        f.content[l.range.start as usize..l.range.end as usize].to_string()
                    })
                })
                .collect();
            found.sort();
            let mut expected: Vec<String> = expected.iter().map(|s| s.to_string()).collect();
            expected.sort();
            assert_eq!(found, expected, "references of {name}");
        }
    }

    /// Each reference to `name` outside `file`, as `file:text`, sorted.
    fn references_outside(
        analyzer: &AccurateAnalyzer,
        path: &Path,
        source: &str,
        name: &str,
    ) -> Vec<String> {
        let result = analyzer
            .find_references(path, source, range_of(source, name))
            .unwrap();
        let mut found: Vec<String> = result
            .files
            .iter()
            .filter(|f| f.file_path != path)
            .flat_map(|f| {
                let file = f
                    .file_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                f.locations.iter().map(move |l| {
                    format!(
                        "{file}:{}",
                        &f.content[l.range.start as usize..l.range.end as usize]
                    )
                })
            })
            .collect();
        found.sort();
        found
    }

    /// `export const Jwt = { sign }` (hono): `Jwt.sign(...)` uses `sign`
    /// through the shorthand, and a rename that missed it broke every call.
    #[test]
    fn references_follow_object_literal_shorthand() {
        let dir = TempDir::new().unwrap();
        let jwt = dir.path().join("jwt.ts");
        let source = "export const sign = (x: string) => x;\n";
        fs::write(&jwt, source).unwrap();
        fs::write(
            dir.path().join("index.ts"),
            "import { sign } from './jwt';\nexport const Jwt = { sign, other: 1 };\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("use.ts"),
            "import { Jwt } from './index';\nJwt.sign('a');\nJwt.other;\nexport const s = Jwt.sign;\n",
        )
        .unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        assert_eq!(
            references_outside(&analyzer, &jwt, source, "sign"),
            [
                "index.ts:sign",
                "index.ts:sign",
                "use.ts:sign",
                "use.ts:sign"
            ]
        );
    }

    /// `const { render } = await import('./lib')`, also through a helper
    /// that returns the import: hono's tests load renderers this way.
    #[test]
    fn references_follow_destructured_dynamic_imports() {
        let dir = TempDir::new().unwrap();
        let lib = dir.path().join("lib.ts");
        let source = "export const render = (x: string) => x;\nexport const other = 1;\n";
        fs::write(&lib, source).unwrap();
        fs::write(
            dir.path().join("use.ts"),
            "const load = () => import('./lib');\nasync function loader() { return import('./lib'); }\nexport async function a() {\n  const { render } = await import('./lib');\n  return render('a');\n}\nexport async function b() {\n  const { render: r, other } = await load();\n  return r('b') + other;\n}\nexport async function c() {\n  const { render } = await loader();\n  return render('c');\n}\n",
        )
        .unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        assert_eq!(
            references_outside(&analyzer, &lib, source, "render"),
            [
                "use.ts:r",
                "use.ts:render",
                "use.ts:render",
                "use.ts:render",
                "use.ts:render",
                "use.ts:render: r"
            ]
        );
    }

    /// The `export:` entry points of every function, as `file:label`.
    fn export_entries(analyzer: &AccurateAnalyzer) -> Vec<String> {
        let mut found: Vec<String> = analyzer
            .all_entry_points()
            .into_iter()
            .flat_map(|function| {
                let file = function
                    .file_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string();
                function
                    .entry_points
                    .into_iter()
                    .map(move |entry| format!("{file}:{}:{}", entry.kind, entry.label))
            })
            .collect();
        found.sort();
        found
    }

    /// A single-package library (hono's shape): `exports` names build
    /// output that is not there, an entry re-exports from another module,
    /// and a parameter elsewhere has an export's name.
    #[test]
    fn package_entry_points_without_a_build_or_workspace_config() {
        package_entry_points(false);
    }

    #[test]
    fn package_entry_points_with_a_workspace_config() {
        package_entry_points(true);
    }

    /// A `types` target (`dist/types/index.d.ts`) is where the declarations
    /// of `src/index.ts` go, not build output of `src/types/index.ts`.
    #[test]
    fn a_declaration_target_is_not_a_source_twin() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("package.json"),
            r#"{ "name": "pkg", "exports": { ".": { "types": "./dist/types/index.d.ts", "default": "./dist/esm/index.js" } } }"#,
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("src/types")).unwrap();
        fs::write(
            dir.path().join("src/index.ts"),
            "export * from './types';\n",
        )
        .unwrap();
        let types = dir.path().join("src/types/index.ts");
        fs::write(&types, "export type Id = string;\n").unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        assert_eq!(
            analyzer.public_specifiers_of(&dir.path().join("src/index.ts")),
            ["pkg"]
        );
        assert_eq!(
            analyzer.public_specifiers_of(&types),
            Vec::<String>::new(),
            "src/types/index.ts is not the package root"
        );
    }

    #[test]
    fn legacy_types_entry_follows_source_barrel() {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("src")).unwrap();
        for (file, source) in [
            (
                "package.json",
                r#"{ "name": "pkg", "main": "dist/index.cjs.js", "types": "dist/index.d.ts" }"#,
            ),
            (
                "src/index.ts",
                "export { named } from './named';\nexport * from './star';\nimport { local } from './local';\nexport { local as alias };\n",
            ),
            ("src/named.ts", "export function named() {}"),
            ("src/star.ts", "export function star() {}"),
            ("src/local.ts", "export function local() {}"),
        ] {
            fs::write(dir.path().join(file), source).unwrap();
        }
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(
            export_entries(&analyzer),
            [
                "local.ts:export:pkg#alias",
                "named.ts:export:pkg#named",
                "star.ts:export:pkg#star",
            ]
        );
        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert!(export_entries(&compat).is_empty());
    }

    fn package_entry_points(workspace_config: bool) {
        let dir = TempDir::new().unwrap();
        if workspace_config {
            fs::write(
                dir.path().join("pnpm-workspace.yaml"),
                "packages:\n  - '.'\n",
            )
            .unwrap();
        }
        fs::write(
            dir.path().join("package.json"),
            r#"{ "name": "pkg", "exports": { ".": { "types": "./dist/index.d.ts", "default": "./dist/index.js" } } }"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("tsconfig.json"),
            r#"{ "compilerOptions": { "rootDir": "./src", "outDir": "./dist" } }"#,
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("src")).unwrap();
        fs::write(
            dir.path().join("src/index.ts"),
            "function check(run: string) { return run.length }\nexport const run = () => check(\"x\")\nexport const stop = () => 0\nexport { viaBarrel } from './impl'\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("src/impl.ts"),
            "export const viaBarrel = () => 1\nexport const internal = () => 2\n",
        )
        .unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        assert_eq!(
            export_entries(&analyzer),
            [
                "impl.ts:export:pkg#viaBarrel",
                "index.ts:export:pkg#run",
                "index.ts:export:pkg#stop"
            ]
        );
    }

    #[test]
    fn package_entry_points_follow_star_barrels() {
        let dir = TempDir::new().unwrap();
        for (file, source) in [
            ("package.json", r#"{ "name": "pkg", "exports": "./index.ts" }"#),
            (
                "index.ts",
                "export * from './barrel'; export * from './other'; export { clash as picked } from './impl';",
            ),
            ("barrel.ts", "export * from './index'; export * from './impl';"),
            (
                "impl.ts",
                "export function viaStar() {} export function clash() {} export default function hidden() {}",
            ),
            ("other.ts", "export function clash() {}"),
        ] {
            fs::write(dir.path().join(file), source).unwrap();
        }

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(
            export_entries(&analyzer),
            ["impl.ts:export:pkg#picked", "impl.ts:export:pkg#viaStar"]
        );
        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert_eq!(export_entries(&compat), ["impl.ts:export:pkg#picked"]);
    }

    #[test]
    fn package_entry_points_map_tsconfig_output_to_source() {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("source")).unwrap();
        fs::write(
            dir.path().join("package.json"),
            r#"{ "name": "pkg", "exports": "./distribution/index.js" }"#,
        )
        .unwrap();
        fs::write(
            dir.path().join("source/index.ts"),
            "export function fromSource() {}",
        )
        .unwrap();
        for config in ["tsconfig.json", "tsconfig.dist.json"] {
            let path = dir.path().join(config);
            fs::write(
                &path,
                r#"{
                    // Build options can live in the distribution config.
                    "compilerOptions": { "rootDir": "./source", "outDir": "./distribution", },
                }"#,
            )
            .unwrap();
            let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
            assert_eq!(
                export_entries(&analyzer),
                ["index.ts:export:pkg#fromSource"]
            );

            let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
            compat.use_2_1_resolution();
            assert!(export_entries(&compat).is_empty());
            fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn package_entry_points_expand_build_output_patterns() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("src/utils")).unwrap();
        for (file, source) in [
            (
                "package.json",
                r#"{ "name": "pkg", "exports": { "./utils/*": "./dist/utils/*.js", "./utils/private": null } }"#,
            ),
            ("src/utils/url.ts", "export * from '../impl';"),
            ("src/utils/private.ts", "export function hidden() {}"),
            ("src/impl.ts", "export function getPath() {}"),
        ] {
            fs::write(dir.path().join(file), source).unwrap();
        }
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(
            export_entries(&analyzer),
            ["impl.ts:export:pkg/utils/url#getPath"]
        );

        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert!(export_entries(&compat).is_empty());
    }

    #[test]
    fn package_entry_points_label_the_overload_implementation() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("lib.ts");
        let source = "export function freeze<T>(value: T): T;\nexport function freeze(value: unknown) { return value; }";
        for (file, text) in [
            (
                "package.json",
                r#"{ "name": "pkg", "exports": "./index.ts" }"#,
            ),
            ("index.ts", "export { freeze } from './lib';"),
            ("lib.ts", source),
        ] {
            fs::write(dir.path().join(file), text).unwrap();
        }

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let start = source.rfind("freeze").unwrap() as u32;
        let entries = analyzer
            .entry_points(&path, source, ByteRange::new(start, start + 6))
            .unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.label.as_str())
                .collect::<Vec<_>>(),
            ["pkg#freeze"]
        );
        assert_eq!(export_entries(&analyzer), ["lib.ts:export:pkg#freeze"]);

        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert!(export_entries(&compat).is_empty());
    }

    #[test]
    fn package_entry_points_name_functions_under_parentheses_and_casts() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("index.ts");
        let source = "type F = () => number;\nexport const cast = (() => 3) as F;\nexport const direct = () => 4;\nexport const grouped = (() => 5);\nexport const called = invoke(() => 6);\ndeclare function invoke(f: F): F;";
        fs::write(
            dir.path().join("package.json"),
            r#"{ "name": "pkg", "exports": "./index.ts" }"#,
        )
        .unwrap();
        fs::write(&path, source).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(
            export_entries(&analyzer),
            [
                "index.ts:export:pkg#cast",
                "index.ts:export:pkg#direct",
                "index.ts:export:pkg#grouped"
            ]
        );
        for binding in ["cast", "grouped"] {
            let found = analyzer
                .entry_points(&path, source, range_of(source, binding))
                .unwrap();
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].label, format!("pkg#{binding}"));
        }

        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert_eq!(export_entries(&compat), ["index.ts:export:pkg#direct"]);
    }

    #[test]
    fn package_entry_points_follow_explicit_paths_for_root_wildcard() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("src/middleware")).unwrap();
        for (file, text) in [
            (
                "package.json",
                r#"{ "name": "pkg", "exports": { ".": "./index.js", "./*": "./*.js", "./private": null, "./middleware/*": null } }"#,
            ),
            (
                "tsconfig.json",
                r#"{ "compilerOptions": { "paths": { "pkg": ["./src/index.ts"], "pkg/*": ["./src/*.ts"], "internal/*": ["./src/middleware/*.ts"] } } }"#,
            ),
            ("src/index.ts", "export { launch } from './main';"),
            ("src/main.ts", "export function launch() {}"),
            ("src/middleware.ts", "export * from './middleware/storage';"),
            ("src/middleware/storage.ts", "export function storage() {}"),
            ("src/private.ts", "export function hidden() {}"),
        ] {
            fs::write(dir.path().join(file), text).unwrap();
        }
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let source = "export function storage() {}";
        let entries = analyzer
            .entry_points(
                &dir.path().join("src/middleware/storage.ts"),
                source,
                range_of(source, "storage"),
            )
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].label, "pkg/middleware#storage");
        let found = export_entries(&analyzer);
        assert!(found
            .iter()
            .any(|entry| entry == "main.ts:export:pkg#launch"));
        assert!(!found.iter().any(|entry| entry.starts_with("private.ts:")));

        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert!(export_entries(&compat).is_empty());
    }

    fn entry_names(result: &CallGraphResult) -> Vec<String> {
        result
            .files
            .iter()
            .flat_map(|file| file.entries.iter().filter_map(|e| e.name.clone()))
            .collect()
    }

    /// `get_definition`, then again from an import binding it lands on, as
    /// `symbols().definition` (`follow: true`) does.
    fn followed_definition(
        analyzer: &AccurateAnalyzer,
        path: &Path,
        source: &str,
        range: ByteRange,
    ) -> Option<DefinitionResult> {
        let options = DefinitionOptions::default();
        let mut found = analyzer
            .get_definition(path, source, range, options)
            .unwrap();
        for _ in 0..8 {
            let Some(def) = &found else { break };
            if def.kind != DefinitionKind::Local
                || def.location.kind != language_core::SymbolKind::Import
            {
                break;
            }
            let next = analyzer
                .get_definition(
                    &def.location.file_path,
                    &def.content,
                    def.location.range,
                    options,
                )
                .unwrap();
            match next {
                Some(next) if next.location != def.location => found = Some(next),
                Some(_) => break,
                None => return None,
            }
        }
        found
    }

    /// Where a definition landed, as `file:name`.
    fn landed(def: &Option<DefinitionResult>) -> Option<String> {
        def.as_ref().map(|d| {
            format!(
                "{}:{}",
                d.location.file_path.file_name().unwrap().to_string_lossy(),
                d.location.name
            )
        })
    }

    #[test]
    fn definition_follows_unbuilt_own_package_root_export() {
        for exports in [
            r#"{".":{"node":"./dist/_entries/node.mjs","default":"./dist/_entries/generic.mjs"},"./blocked":null}"#,
            r#"{".":"./dist/_entries/node.mjs","./blocked":null}"#,
        ] {
            let dir = TempDir::new().unwrap();
            let root = dir.path();
            fs::create_dir_all(root.join("src/_entries")).unwrap();
            fs::create_dir(root.join("examples")).unwrap();
            fs::write(
                root.join("package.json"),
                format!(r#"{{"name":"pkg","type":"module","exports":{exports}}}"#),
            )
            .unwrap();
            for name in ["_entries/node", "_entries/generic", "blocked"] {
                fs::write(
                    root.join(format!("src/{name}.ts")),
                    "export function serve() {}",
                )
                .unwrap();
            }
            let consumer = root.join("examples/main.mjs");
            let source = "import { serve } from 'pkg';\nserve();";
            fs::write(&consumer, source).unwrap();
            let analyzer = AccurateAnalyzer::new(root.to_path_buf());
            let start = source.rfind("serve").unwrap() as u32;
            let def = followed_definition(
                &analyzer,
                &consumer,
                source,
                ByteRange::new(start, start + 5),
            );
            assert_eq!(landed(&def).as_deref(), Some("node.ts:serve"));
            assert!(analyzer.resolve_module("pkg/blocked", &consumer).is_err());

            fs::write(
                root.join("examples/package.json"),
                r#"{"name":"pkg-examples","private":true,"dependencies":{"pkg":"latest"}}"#,
            )
            .unwrap();
            let nested = AccurateAnalyzer::new(root.to_path_buf());
            let def =
                followed_definition(&nested, &consumer, source, ByteRange::new(start, start + 5));
            assert_eq!(landed(&def).as_deref(), Some("node.ts:serve"));

            let mut compat = AccurateAnalyzer::new(root.to_path_buf());
            compat.use_2_1_resolution();
            assert!(compat.resolve_module("pkg", &consumer).is_err());

            fs::write(
                root.join("package.json"),
                r#"{"name":"pkg","exports":{"node":null,"default":"./dist/_entries/generic.mjs"}}"#,
            )
            .unwrap();
            let blocked = AccurateAnalyzer::new(root.to_path_buf());
            assert!(blocked.resolve_module("pkg", &consumer).is_err());
        }
    }

    #[test]
    fn definition_resolves_namespace_members_through_star_exports() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("lib.ts"), "export function foo() {}").unwrap();
        fs::write(dir.path().join("index.ts"), "export * from './lib';").unwrap();
        let path = dir.path().join("use.ts");
        let source = "import * as ns from './index';\nns.foo();\nns['foo']();\nfunction local(ns: any) { ns.foo(); }";
        fs::write(&path, source).unwrap();

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        for (index, (start, _)) in source.match_indices("foo").enumerate() {
            let range = ByteRange::new(start as u32, start as u32 + 3);
            let query = |analyzer: &AccurateAnalyzer, resolve_external| {
                analyzer
                    .get_definition(&path, source, range, DefinitionOptions { resolve_external })
                    .unwrap()
            };
            let expected = (index < 2).then(|| "lib.ts:foo".to_string());
            assert_eq!(landed(&query(&analyzer, true)), expected);
            assert!(query(&analyzer, false).is_none());
            assert!(query(&compat, true).is_none());
        }
    }

    /// `export =` and `import x = require()` go through the same re-export
    /// step as ESM: a use lands on the declaration, and references of the
    /// declaration find every import of it.
    #[test]
    fn export_equals_resolves_to_the_declaration() {
        let dir = TempDir::new().unwrap();
        let impl_source = "function origin() { return 1; }\nexport = origin;\n";
        fs::write(dir.path().join("impl.ts"), impl_source).unwrap();
        fs::write(
            dir.path().join("barrel-eq.ts"),
            "import origin = require(\"./impl\");\nexport = origin;\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("forward.ts"),
            "export = require(\"./barrel-eq\");\n",
        )
        .unwrap();
        let consumer = dir.path().join("consumer-eq.ts");
        let consumer_source = "import origin = require(\"./barrel-eq\");\nimport originFrom from \"./barrel-eq\";\nimport viaForward = require(\"./forward\");\nimport { origin as named } from \"./impl\";\norigin();\noriginFrom();\nviaForward();\nnamed();\n";
        fs::write(&consumer, consumer_source).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        for call in ["origin()", "originFrom()", "viaForward()"] {
            let name = &call[..call.len() - 2];
            let start = consumer_source.rfind(call).unwrap() as u32;
            let range = ByteRange::new(start, start + name.len() as u32);
            let def = followed_definition(&analyzer, &consumer, consumer_source, range);
            assert_eq!(
                landed(&def).as_deref(),
                Some("impl.ts:origin"),
                "definition of {call}"
            );
        }
        // A named import of an `export =` module binds nothing.
        let start = consumer_source.rfind("named()").unwrap() as u32;
        let def = followed_definition(
            &analyzer,
            &consumer,
            consumer_source,
            ByteRange::new(start, start + 5),
        );
        assert_eq!(landed(&def), None, "definition of named()");

        let result = analyzer
            .find_references(
                &dir.path().join("impl.ts"),
                impl_source,
                range_of(impl_source, "origin"),
            )
            .unwrap();
        let mut found: Vec<String> = result
            .files
            .iter()
            .flat_map(|f| {
                let file = f.file_path.file_name().unwrap().to_string_lossy();
                f.locations.iter().map(move |l| {
                    let text = &f.content[l.range.start as usize..l.range.end as usize];
                    format!("{file}:{}", text.lines().next().unwrap_or_default())
                })
            })
            .collect();
        found.sort();
        assert_eq!(
            found,
            [
                "barrel-eq.ts:import origin = require(\"./impl\");",
                "barrel-eq.ts:origin",
                "consumer-eq.ts:import origin = require(\"./barrel-eq\");",
                "consumer-eq.ts:import viaForward = require(\"./forward\");",
                "consumer-eq.ts:origin",
                "consumer-eq.ts:originFrom",
                "consumer-eq.ts:originFrom",
                "consumer-eq.ts:viaForward",
                "impl.ts:origin",
            ],
        );

        // Call and value flow take the same step.
        let host: &dyn FlowHost = &analyzer;
        let (path, range) = host
            .resolve_import(&consumer, "./barrel-eq", EXPORT_EQUALS)
            .unwrap();
        assert!(path.ends_with("impl.ts"));
        assert_eq!(
            &impl_source[range.start as usize..range.end as usize],
            "origin"
        );
    }

    /// A chain that cannot name one declaration has no definition: the
    /// module does not export the name, `export *` does not forward
    /// `default`, or two `export *` give two declarations. Stars that agree
    /// are one answer, and a CommonJS module stays on the import.
    #[test]
    fn dead_or_ambiguous_reexports_have_no_definition() {
        let dir = TempDir::new().unwrap();
        let files = [
            (
                "a.ts",
                "export function origin() { return 1; }\nexport default function originDefault() { return 2; }\n",
            ),
            ("other.ts", "export function origin() { return 3; }\n"),
            ("clash.ts", "export * from './a';\nexport * from './other';\n"),
            ("star-only.ts", "export * from './a';\n"),
            ("again.ts", "export * from './a';\n"),
            ("agree.ts", "export * from './star-only';\nexport * from './again';\n"),
            ("dead.ts", "export { missing } from './a';\n"),
            ("cjs.js", "module.exports = function legacy() {};\n"),
            (
                "barrel.ts",
                "export { origin } from './a';\nexport { origin as renamed } from './a';\nexport { default } from './a';\nexport { default as FromDefault } from './a';\n",
            ),
        ];
        for (file, source) in files {
            fs::write(dir.path().join(file), source).unwrap();
        }
        let consumer = dir.path().join("consumer.ts");
        let source = "import { origin as clashing } from './clash';\nimport star from './star-only';\nimport { origin as agreed } from './agree';\nimport { missing } from './dead';\nimport { nothing } from './a';\nimport legacy from './cjs';\nimport { origin, renamed, FromDefault } from './barrel';\nimport def from './barrel';\nclashing(); star(); agreed(); missing(); nothing(); legacy();\norigin(); renamed(); def(); FromDefault();\n";
        fs::write(&consumer, source).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        let call_line = source.find("clashing();").unwrap();
        let at = |name: &str| {
            let start =
                (call_line + source[call_line..].find(&format!("{name}()")).unwrap()) as u32;
            ByteRange::new(start, start + name.len() as u32)
        };
        let cases = [
            ("clashing", None),
            ("star", None),
            ("agreed", Some("a.ts:origin")),
            ("missing", None),
            ("nothing", None),
            ("legacy", Some("consumer.ts:legacy")),
            ("origin", Some("a.ts:origin")),
            ("renamed", Some("a.ts:origin")),
            ("def", Some("a.ts:originDefault")),
            ("FromDefault", Some("a.ts:originDefault")),
        ];
        for (name, expected) in cases {
            let def = followed_definition(&analyzer, &consumer, source, at(name));
            assert_eq!(landed(&def).as_deref(), expected, "definition of {name}()");
        }

        // The name inside a dead `export { … } from` has no definition
        // either, not the export clause itself.
        let dead = dir.path().join("dead.ts");
        let dead_source = files[6].1;
        let def = analyzer
            .get_definition(
                &dead,
                dead_source,
                range_of(dead_source, "missing"),
                DefinitionOptions::default(),
            )
            .unwrap();
        assert_eq!(landed(&def), None);
    }

    fn range_of(source: &str, needle: &str) -> ByteRange {
        let start = source.find(needle).unwrap() as u32;
        ByteRange::new(start, start + needle.len() as u32)
    }

    #[test]
    fn caller_candidates_match_the_full_scan() {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let source = "export function target(value: number) { return value; }\nexport default target;\nexport class Box { run() { return target(1); } }\ntarget(0);";
        let fixtures = [
            ("source.ts", source),
            (
                "barrel.ts",
                "export { target as renamed, default } from './source';",
            ),
            ("star.ts", "export * from './barrel';"),
            (
                "alias.ts",
                "import { renamed as alias } from './star'; alias(2);",
            ),
            (
                "namespace.ts",
                "import * as ns from './source'; ns['target'](3); new ns.Box().run();",
            ),
            ("default.ts", "import t from './barrel'; t(4);"),
            (
                "legacy.cjs",
                "const { target } = require('./source'); module.exports = target;",
            ),
            (
                "require.cjs",
                "const run = require('./legacy.cjs'); run(5);",
            ),
            (
                "dynamic.ts",
                "async function run() { const { target } = await import('./source'); target(6); }",
            ),
            (
                "member.ts",
                "import { target } from './source'; const obj = { run: target }; obj.run(7);",
            ),
            ("store.ts", "const obj: any = {}; obj.run = 123;"),
            ("empty.ts", "export interface Unrelated { p: string };"),
            ("broken.ts", "export const = ;"),
        ];
        for (path, text) in fixtures {
            fs::write(root.join(path), text).unwrap();
        }
        // A deterministic mix of irrelevant files, some of which still
        // contain call sites and must remain candidates despite their name.
        for n in 0..16 {
            let text = if (n * 31 + 7) % 11 < 4 {
                "const f = (n: number) => n; f(0);"
            } else {
                "export type Unrelated = string;"
            };
            fs::write(root.join(format!("noise{n}.ts")), text).unwrap();
        }
        let narrowed = AccurateAnalyzer::new(root.clone());
        let mut full = AccurateAnalyzer::new(root.clone());
        full.exhaustive_calls = true;
        // Index forwarding modules before flow is enabled: their lack of
        // contributions is provable from the original symbol parse.
        for name in ["barrel.ts", "star.ts"] {
            let path = root.join(name);
            narrowed.ensure_indexed(&path).unwrap();
            assert!(!narrowed.may_have_caller_sites(&path));
            assert!(!narrowed.may_have_incoming_sites(&path));
        }
        let answer = |analyzer: &AccurateAnalyzer| {
            let path = root.join("source.ts");
            let calls = analyzer
                .call_graph(
                    &path,
                    source,
                    range_of(source, "target"),
                    CallGraphOptions {
                        direction: language_core::CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap();
            let flow = analyzer
                .data_flow(
                    &path,
                    source,
                    range_of(source, "value"),
                    FlowOptions {
                        interprocedural: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            (calls, flow, analyzer.importers(&path))
        };
        let indexed = answer(&narrowed);
        assert_eq!(indexed, answer(&full));
        assert!(indexed
            .0
            .files
            .iter()
            .any(|file| file.file_path.ends_with("alias.ts")));
        assert!(indexed
            .0
            .unparsed
            .iter()
            .any(|file| file.file_path.ends_with("broken.ts")));
        assert!(!narrowed.may_have_caller_sites(&root.join("empty.ts")));
        assert!(!narrowed.may_have_incoming_sites(&root.join("empty.ts")));
        // A store is not a call, but incoming-input projection needs it.
        assert!(narrowed.may_have_incoming_sites(&root.join("store.ts")));
    }

    #[test]
    fn callers_specialize_conditional_factory_returns_for_known_arguments() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("factory.ts");
        let source = "function impl(s: number) { return () => s; }\nexport const create = (s?: number) => (s ? impl(s) : impl);\nconst useThing = create(1);\nuseThing();\nObject.assign(useThing, {});\nconst returnedImpl = create();\nreturnedImpl(2);\ndeclare const maybe: number;\nconst unknown = create(maybe);\nunknown(3);\n";
        fs::write(&path, source).unwrap();
        let ask = |analyzer: &AccurateAnalyzer| {
            let graph = analyzer
                .call_graph(
                    &path,
                    source,
                    range_of(source, "impl"),
                    CallGraphOptions {
                        direction: language_core::CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap();
            let mut calls: Vec<_> = graph
                .files
                .iter()
                .flat_map(|file| &file.entries)
                .filter_map(|entry| entry.call_site.as_ref())
                .map(|(_, range)| &source[range.start as usize..range.end as usize])
                .collect();
            calls.sort_unstable();
            calls
        };

        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(ask(&analyzer), ["impl(s)", "returnedImpl(2)", "unknown(3)"]);

        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert!(ask(&compat).contains(&"useThing()"));
    }

    #[test]
    fn constructor_value_survives_a_same_named_type_alias() {
        let dir = TempDir::new().unwrap();
        let api = r#"
import type { PublicApp } from "./types.ts";
export const App = (() => {
    class App { register(n: number) { return this; } }
    return App;
})() as unknown as { new (): PublicApp };
export type App = PublicApp;
"#;
        let path = dir.path().join("api.ts");
        fs::write(&path, api).unwrap();
        fs::write(
            dir.path().join("types.ts"),
            "export declare class PublicApp { register(n: number): this; }",
        )
        .unwrap();
        let consumer = dir.path().join("consumer.ts");
        let source = "import { App } from './api.ts';\nconst app = new App();\napp.register(1);";
        fs::write(&consumer, source).unwrap();
        let ask = |analyzer: &AccurateAnalyzer| {
            let def =
                followed_definition(analyzer, &consumer, source, range_of(source, "register"));
            let graph = analyzer
                .call_graph(
                    &path,
                    api,
                    range_of(api, "register"),
                    CallGraphOptions {
                        direction: language_core::CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap();
            (
                landed(&def),
                graph.files.iter().map(|f| f.entries.len()).sum::<usize>(),
            )
        };
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(ask(&analyzer), (Some("api.ts:register".to_string()), 1));
        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert_eq!(ask(&compat), (None, 0));
    }

    #[test]
    fn callers_infer_inline_callback_parameter_types_from_methods() {
        let dir = TempDir::new().unwrap();
        let api = r#"
export class App<T = {}> {
    group<R>(path: string, run: (app: App<T>) => R): this;
    group<R>(path: string, options: object, run: (app: App<T>) => R): this;
    group(...args: unknown[]): this { return this; }
    guard(run: (app: this) => unknown): this { return this; }
    use(plugin: (app: App) => unknown): this { return this; }
    decorate(name: string): App<T & { x: 1 }> { return this as any; }
}
"#;
        let path = dir.path().join("api.ts");
        fs::write(&path, api).unwrap();
        fs::write(
            dir.path().join("consumer.ts"),
            r#"
import { App } from "./api.ts";
new App().group("/v1", app => app.decorate("a"));
new App().guard(app => app.decorate("b"));
new App().use(function (app) { app.decorate("c"); });
new App().use(async app => app.decorate("d"));
new App().group("/v1", app => app.decorate("e"), {}, "wrong arity");
new App().group("/v1", (app: App) => app.decorate("explicit"));
"#,
        )
        .unwrap();
        let options = CallGraphOptions {
            direction: language_core::CallGraphDirection::Callers,
            ..Default::default()
        };
        let count = |analyzer: &AccurateAnalyzer| {
            analyzer
                .call_graph(&path, api, range_of(api, "decorate"), options)
                .unwrap()
                .files
                .iter()
                .map(|file| file.entries.len())
                .sum::<usize>()
        };
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(count(&analyzer), 5);
        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert_eq!(count(&compat), 1);
    }

    /// forEachFile workers share one analyzer and may all ask callers() at
    /// once: one table is built, everyone gets the answer a lone query gets.
    #[test]
    fn concurrent_callers_queries_share_one_table() {
        let dir = TempDir::new().unwrap();
        let mut sources = Vec::new();
        for index in 0..8 {
            let lib = dir.path().join(format!("lib{index}.js"));
            let lib_src = format!("export function target{index}() {{}}\n");
            fs::write(&lib, &lib_src).unwrap();
            for user in 0..5 {
                fs::write(
                    dir.path().join(format!("use{index}_{user}.js")),
                    format!(
                        "import {{ target{index} }} from './lib{index}.js';\nexport function caller{index}_{user}() {{ target{index}(); }}\n"
                    ),
                )
                .unwrap();
            }
            sources.push((lib, lib_src, format!("target{index}")));
        }
        let options = CallGraphOptions {
            direction: language_core::CallGraphDirection::Callers,
            ..Default::default()
        };
        let ask = |analyzer: &AccurateAnalyzer, (lib, src, name): &(PathBuf, String, String)| {
            let mut names = entry_names(
                &analyzer
                    .call_graph(lib, src, range_of(src, name), options)
                    .unwrap(),
            );
            names.sort();
            names
        };
        let alone: Vec<Vec<String>> = {
            let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
            sources.iter().map(|site| ask(&analyzer, site)).collect()
        };
        assert_eq!(
            alone[3],
            (0..5).map(|u| format!("caller3_{u}")).collect::<Vec<_>>()
        );

        for _ in 0..3 {
            let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
            let together: Vec<Vec<String>> = std::thread::scope(|scope| {
                let handles: Vec<_> = sources
                    .iter()
                    .map(|site| scope.spawn(|| ask(&analyzer, site)))
                    .collect();
                handles.into_iter().map(|h| h.join().unwrap()).collect()
            });
            assert_eq!(together, alone);
        }
    }

    #[test]
    fn callees_follow_an_export_that_moves_during_the_run() {
        let dir = TempDir::new().unwrap();
        let lib = dir.path().join("lib.js");
        fs::write(&lib, "export function target() {}\n").unwrap();
        let a = dir.path().join("a.js");
        let a_src = "import { target } from './lib.js';\nexport function first() { target(); }\n";
        fs::write(&a, a_src).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let callees = |analyzer: &AccurateAnalyzer| {
            let result = analyzer
                .call_graph(
                    &a,
                    a_src,
                    range_of(a_src, "first"),
                    CallGraphOptions::default(),
                )
                .unwrap();
            let resolved: Vec<bool> = result
                .files
                .iter()
                .flat_map(|f| f.entries.iter().map(|e| e.resolved))
                .collect();
            (entry_names(&result), resolved)
        };
        assert_eq!(callees(&analyzer), (vec!["target".to_string()], vec![true]));

        // lib.js stops exporting target; another function now sits where
        // target's name was, so a remembered answer would resolve to it.
        let edited = "export function zzzzzz() {}\n";
        fs::write(&lib, edited).unwrap();
        analyzer.process_file(&lib, edited).unwrap();
        assert_eq!(
            callees(&analyzer),
            (vec!["target".to_string()], vec![false])
        );
    }

    #[test]
    fn files_that_do_not_parse_are_reported() {
        let dir = TempDir::new().unwrap();
        let lib = dir.path().join("lib.js");
        let broken = "export function target( {\n";
        fs::write(&lib, broken).unwrap();
        let a = dir.path().join("a.js");
        let a_src = "import { target } from './lib.js';\nexport function run() { target(); }\n";
        fs::write(&a, a_src).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        // Asking about the file itself is an error, not an empty answer.
        let flow = analyzer.data_flow(
            &lib,
            broken,
            range_of(broken, "target"),
            FlowOptions::default(),
        );
        assert!(flow.is_err());

        // Its callees: the call into it is unresolved, and the file is listed.
        let callees = analyzer
            .call_graph(
                &a,
                a_src,
                range_of(a_src, "run"),
                CallGraphOptions::default(),
            )
            .unwrap();
        assert_eq!(entry_names(&callees), ["target"]);
        assert!(callees.files[0].entries.iter().all(|e| !e.resolved));
        assert_eq!(callees.unparsed.len(), 1);
        assert!(callees.unparsed[0].file_path.ends_with("lib.js"));
        assert!(!callees.unparsed[0].message.is_empty());

        // Callers walk the workspace, so they list it too.
        let callers = analyzer
            .call_graph(
                &a,
                a_src,
                range_of(a_src, "run"),
                CallGraphOptions {
                    direction: language_core::CallGraphDirection::Callers,
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(callers
            .unparsed
            .iter()
            .any(|u| u.file_path.ends_with("lib.js")));
    }

    /// Getter returns a class cached on a private field. Call sites use the getter.
    #[test]
    fn a_getter_that_returns_a_cached_class_is_the_callee() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("prov.js");
        let content = "\
function make() {\n\
  return class Box {\n\
    sign(key) { return lib.sign(key); }\n\
    static check(key) { return lib.verify(key); }\n\
  };\n\
}\n\
class Provider {\n\
  #Box;\n\
  get Box() {\n\
    this.#Box ||= make();\n\
    return this.#Box;\n\
  }\n\
  mint(secret) {\n\
    return new this.Box().sign(secret);\n\
  }\n\
  audit(secret) {\n\
    return this.Box.check(secret);\n\
  }\n\
}\n\
export function fromNew(secret) {\n\
  const provider = new Provider();\n\
  return new provider.Box().sign(secret);\n\
}\n";
        fs::write(&path, content).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        for (name, want) in [("fromNew", "sign"), ("mint", "sign"), ("audit", "check")] {
            let callees = analyzer
                .call_graph(
                    &path,
                    content,
                    range_of(content, name),
                    CallGraphOptions::default(),
                )
                .unwrap();
            let names = entry_names(&callees);
            assert!(
                names.iter().any(|n| n == want),
                "{name} did not call {want}: {names:?}"
            );
        }
    }

    #[test]
    fn constructor_installed_descriptors_resolve_instance_receivers() {
        let dir = TempDir::new().unwrap();
        let content = r#"
class Base { execute() { return 42; } }
class Child extends Base {}
class Other { execute() { return 99; } }
function invoke(receiver) { return receiver.execute(); }
function forward(receiver) { return invoke(receiver); }

class Data {
  constructor() { Object.defineProperty(this, "slot", { value: new Child() }); }
}
new Data().slot.execute();
class Getter {
  constructor() { Object.defineProperty(this, "slot", { get() { return new Child(); } }); }
}
new Getter().slot.execute();
class Arrow {
  constructor() { Object.defineProperty(this, "slot", { get: () => new Child() }); }
}
new Arrow().slot.execute();

function install(unused, target) {
  Object.defineProperty(target, "slot", {
    configurable: true,
    get() {
      const slot = new Child();
      Object.defineProperty(this, "slot", { value: slot });
      return this.slot;
    }
  });
}
class Lazy { constructor() { install(null, this); } }
new Lazy().slot.execute();
forward(new Lazy().slot);

class StaticOnly {}
Object.defineProperty(StaticOnly, "slot", { value: new Child() });
new StaticOnly().slot.execute();
Lazy.slot.execute();
class Unrelated { constructor() { install(this, {}); } }
new Unrelated().slot.execute();
class Dynamic {
  constructor(name) { Object.defineProperty(this, name, { value: new Other() }); }
}
new Dynamic(configuredName).slot.execute();
class Shadowed {
  constructor(Object) { Object.defineProperty(this, "slot", { value: new Other() }); }
}
new Shadowed(customObject).slot.execute();
class WrongReturn {
  constructor() {
    Object.defineProperty(this, "slot", {
      configurable: true,
      get() {
        Object.defineProperty(this, "different", { value: new Other() });
        return this.slot;
      }
    });
  }
}
new WrongReturn().slot.execute();
class NonConfigurable {
  constructor() {
    Object.defineProperty(this, "slot", {
      get() {
        Object.defineProperty(this, "slot", { value: new Other() });
        return this.slot;
      }
    });
  }
}
new NonConfigurable().slot.execute();
"#;
        for ext in ["js", "ts"] {
            let path = dir.path().join(format!("descriptors.{ext}"));
            fs::write(&path, content).unwrap();
            let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
            for (call, expected) in [
                ("new Data().slot.execute()", true),
                ("new Getter().slot.execute()", true),
                ("new Arrow().slot.execute()", true),
                ("new Lazy().slot.execute()", true),
                ("receiver.execute()", true),
                ("new StaticOnly().slot.execute()", false),
                ("Lazy.slot.execute()", false),
                ("new Unrelated().slot.execute()", false),
                ("new Dynamic(configuredName).slot.execute()", false),
                ("new Shadowed(customObject).slot.execute()", false),
                ("new WrongReturn().slot.execute()", false),
                ("new NonConfigurable().slot.execute()", false),
            ] {
                let result = analyzer
                    .call_graph(
                        &path,
                        content,
                        range_of(content, call),
                        CallGraphOptions::default(),
                    )
                    .unwrap();
                let definitions: Vec<_> = result
                    .files
                    .iter()
                    .flat_map(|file| &file.entries)
                    .filter(|entry| entry.resolved)
                    .map(|entry| &content[entry.range.start as usize..entry.range.end as usize])
                    .collect();
                assert_eq!(
                    definitions,
                    if expected {
                        vec!["() { return 42; }"]
                    } else {
                        vec![]
                    },
                    "{ext}: {call}"
                );
            }
            fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn local_descriptors_and_explicit_this_resolve_nested_receivers() {
        use language_core::FlowEdgeKind;

        let dir = TempDir::new().unwrap();
        let content = r#"
function make() { return class { static check() { return 42; } }; }
const provider = { get Token() { return make(); } };
const direct = { oidc: { provider } };
direct.oidc.provider.Token.check();
const ctx = {};
const alias = ctx;
Object.defineProperty(alias, 'oidc', { get: () => direct.oidc });
ctx.oidc.provider.Token.check();
const other = {};
other.oidc.provider.Token.check();
let changed = {};
Object.defineProperty(changed, 'oidc', { get: () => direct.oidc });
changed = {};
changed.oidc.provider.Token.check();

function respond() {
    const { Token } = this;
    return Token.check();
}
const run = respond;
run.call(provider);
function arrowOwner() {
    const nested = () => this.Token.check();
    return nested();
}
arrowOwner.apply(provider, []);
const lexical = () => this.Token.check('lexical');
lexical.call(provider);
"#;
        for ext in ["js", "ts"] {
            let path = dir.path().join(format!("receivers.{ext}"));
            fs::write(&path, content).unwrap();
            let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
            for (call, expected) in [
                ("direct.oidc.provider.Token.check()", true),
                ("ctx.oidc.provider.Token.check()", true),
                ("other.oidc.provider.Token.check()", false),
                ("changed.oidc.provider.Token.check()", false),
                ("Token.check()", true),
                ("this.Token.check()", true),
                ("this.Token.check('lexical')", false),
            ] {
                let range = if call == "Token.check()" {
                    let start = content.find("return Token.check()").unwrap() + "return ".len();
                    ByteRange::new(start as u32, (start + call.len()) as u32)
                } else {
                    range_of(content, call)
                };
                let result = analyzer
                    .call_graph(&path, content, range, CallGraphOptions::default())
                    .unwrap();
                assert_eq!(
                    result
                        .files
                        .iter()
                        .flat_map(|f| &f.entries)
                        .any(|entry| { entry.resolved && entry.name.as_deref() == Some("check") }),
                    expected,
                    "{ext}: {call}"
                );
                let result = analyzer
                    .data_flow(
                        &path,
                        content,
                        range,
                        FlowOptions {
                            one_hop: true,
                            call_steps: true,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                assert_eq!(
                    result.files.iter().flat_map(|f| &f.steps).any(|s| {
                        s.via == FlowEdgeKind::Return
                            && &content[s.range.start as usize..s.range.end as usize] == "42"
                    }),
                    expected,
                    "{ext}: {call}"
                );
            }
            fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn explicit_call_and_apply_cross_the_right_argument_slots() {
        use language_core::{Crossing, FlowDirection, FlowEdgeKind};

        let dir = TempDir::new().unwrap();
        let path = dir.path().join("call.js");
        let content = r#"
function f(first, second) { return this; }
f(directArg);
f.call(callReceiver, callFirst, callSecond);
f.apply(applyReceiver, [applyFirst, applySecond]);
f.apply(unknownReceiver, unknownList);
f.call(spreadReceiver, ...spreadArgs);
const ordinary = { call(methodFirst) {}, apply(methodArray, methodSecond) {} };
ordinary.call(normalArg);
ordinary.apply(normalFirst, [normalElement]);
"#;
        fs::write(&path, content).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let steps = |at, direction, crossing| {
            analyzer
                .data_flow(
                    &path,
                    content,
                    range_of(content, at),
                    FlowOptions {
                        direction,
                        one_hop: true,
                        call_steps: true,
                        ..Default::default()
                    },
                )
                .unwrap()
                .files
                .into_iter()
                .flat_map(|f| f.steps)
                .filter(move |s| s.crossing == Some(crossing))
                .map(|s| {
                    (
                        &content[s.range.start as usize..s.range.end as usize],
                        s.index,
                        s.via,
                    )
                })
                .collect::<Vec<_>>()
        };
        for (source, target, index, via) in [
            ("directArg", "first", Some(0), FlowEdgeKind::Parameter),
            ("callFirst", "first", Some(0), FlowEdgeKind::Parameter),
            ("callSecond", "second", Some(1), FlowEdgeKind::Parameter),
            ("applyFirst", "first", Some(0), FlowEdgeKind::Parameter),
            ("applySecond", "second", Some(1), FlowEdgeKind::Parameter),
            ("normalArg", "methodFirst", Some(0), FlowEdgeKind::Parameter),
            (
                "[normalElement]",
                "methodSecond",
                Some(1),
                FlowEdgeKind::Parameter,
            ),
            ("callReceiver", "this", None, FlowEdgeKind::Receiver),
            ("applyReceiver", "this", None, FlowEdgeKind::Receiver),
            ("unknownReceiver", "this", None, FlowEdgeKind::Receiver),
        ] {
            assert_eq!(
                steps(source, FlowDirection::Forward, Crossing::Into),
                [(target, index, via)],
                "{source}"
            );
            assert!(
                steps(target, FlowDirection::Backward, Crossing::Out)
                    .contains(&(source, index, via)),
                "{target} <- {source}"
            );
        }
        for source in ["unknownList", "spreadArgs", "normalElement"] {
            assert!(
                steps(source, FlowDirection::Forward, Crossing::Into).is_empty(),
                "{source}"
            );
        }
    }

    /// Next.js dynamic segments (`[id]`, `[[...slug]]`) and type-position
    /// `import("m")` are module references. A file under a bracket dir must
    /// show up as an importer and as an importee, and
    /// `type X = import("./a").Foo` must resolve like a value import.
    #[test]
    fn imports_follow_bracket_paths_and_type_imports() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("app/[[...slug]]")).unwrap();
        fs::create_dir_all(root.join("app/[id]")).unwrap();
        fs::create_dir_all(root.join("lib")).unwrap();
        fs::write(root.join("lib/util.ts"), "export const util = 1;\n").unwrap();
        fs::write(
            root.join("app/[[...slug]]/page.tsx"),
            "import { util } from \"../../lib/util\";\nexport default function Page() { return util; }\n",
        )
        .unwrap();
        fs::write(
            root.join("app/[id]/page.tsx"),
            "import { util } from \"../../lib/util\";\nexport default function IdPage() { return util; }\n",
        )
        .unwrap();
        fs::write(
            root.join("a.ts"),
            "export type Foo = { n: number };\nexport const foo = 1;\n",
        )
        .unwrap();
        fs::write(
            root.join("typed.ts"),
            "export type X = import(\"./a\").Foo;\nconst y: import(\"./a\").Foo = { n: 1 };\ntype Page = import(\"./app/[[...slug]]/page\").default;\n",
        )
        .unwrap();
        fs::write(
            root.join("consumer.ts"),
            "import Page from \"./app/[[...slug]]/page\";\nimport IdPage from \"./app/[id]/page\";\nexport const pages = [Page, IdPage];\n",
        )
        .unwrap();

        let analyzer = AccurateAnalyzer::new(root.to_path_buf());
        let catchall = root.join("app/[[...slug]]/page.tsx");
        let id_page = root.join("app/[id]/page.tsx");
        let util = root.join("lib/util.ts");
        let typed_path = root.join("typed.ts");
        let consumer = root.join("consumer.ts");
        let a = root.join("a.ts");

        let resolved_util = analyzer.resolve_module_path(&catchall, "../../lib/util");
        assert!(
            resolved_util
                .as_ref()
                .is_some_and(|p| p.ends_with("lib/util.ts")),
            "resolve from [[...slug]]: {resolved_util:?}"
        );
        let resolved_page = analyzer.resolve_module_path(&consumer, "./app/[[...slug]]/page");
        assert!(
            resolved_page
                .as_ref()
                .is_some_and(|p| p.ends_with("[[...slug]]/page.tsx")),
            "resolve into [[...slug]]: {resolved_page:?}"
        );
        let resolved_id = analyzer.resolve_module_path(&consumer, "./app/[id]/page");
        assert!(
            resolved_id
                .as_ref()
                .is_some_and(|p| p.ends_with("[id]/page.tsx")),
            "resolve into [id]: {resolved_id:?}"
        );

        let catchall_imports = analyzer.imports(&catchall);
        assert!(
            catchall_imports
                .iter()
                .any(|i| i.target.ends_with("lib/util.ts")),
            "[[...slug]]/page.tsx imports: {catchall_imports:?}"
        );
        let id_imports = analyzer.imports(&id_page);
        assert!(
            id_imports.iter().any(|i| i.target.ends_with("lib/util.ts")),
            "[id]/page.tsx imports: {id_imports:?}"
        );

        let util_importers = analyzer.importers(&util);
        let importer_files: Vec<String> = util_importers
            .files
            .iter()
            .map(|f| f.file_path.display().to_string())
            .collect();
        assert!(
            importer_files.iter().any(|p| p.contains("[[...slug]]")),
            "importers of util: {importer_files:?}"
        );
        assert!(
            importer_files.iter().any(|p| p.contains("[id]")),
            "importers of util missing [id]: {importer_files:?}"
        );

        let consumer_imports = analyzer.imports(&consumer);
        assert!(
            consumer_imports
                .iter()
                .any(|i| i.target.ends_with("[[...slug]]/page.tsx")),
            "consumer imports: {consumer_imports:?}"
        );
        assert!(
            consumer_imports
                .iter()
                .any(|i| i.target.ends_with("[id]/page.tsx")),
            "consumer imports missing [id]: {consumer_imports:?}"
        );

        let typed_imports = analyzer.imports(&typed_path);
        let type_hits: Vec<_> = typed_imports
            .iter()
            .filter(|i| i.specifier == "./a")
            .collect();
        assert_eq!(
            type_hits.len(),
            2,
            "type-position import(): {typed_imports:?}"
        );
        assert!(
            type_hits.iter().all(|i| {
                i.kind == language_core::ImportKind::Import && i.target.ends_with("a.ts")
            }),
            "type-position import(): {typed_imports:?}"
        );
        assert!(
            typed_imports.iter().any(|i| {
                i.specifier == "./app/[[...slug]]/page"
                    && i.kind == language_core::ImportKind::Import
                    && i.target.ends_with("[[...slug]]/page.tsx")
            }),
            "type import of a bracket path: {typed_imports:?}"
        );
        let a_importers = analyzer.importers(&a);
        assert!(
            a_importers
                .files
                .iter()
                .any(|f| f.file_path.ends_with("typed.ts")),
            "importers of a.ts: {:?}",
            a_importers
                .files
                .iter()
                .map(|f| &f.file_path)
                .collect::<Vec<_>>()
        );
    }

    /// Class members are found through `this.x` / `this.#x` / `this.m()`,
    /// whatever kind of declaration introduced them. An unknown receiver is
    /// never matched by name.
    #[test]
    fn test_accurate_find_references_class_members_through_this() {
        let dir = TempDir::new().unwrap();
        let content = r#"class Counter {
  #secret = 1;
  accessor auto = 2;
  constructor(private readonly start: number, plain: number) {
    this.start; plain;
  }
  get total() { return this.#secret + this.start; }
  set total(v: number) { this.#secret = v; }
  log(a: string): void;
  log(a: number): void;
  log(a: unknown) { this.total = 3; this.auto; }
  run() { const f = () => this.log(1); return this.total; }
}
function other(o: any) { o.total; o.log(1); o.start; }
"#;
        let file_path = dir.path().join("counter.ts");
        fs::write(&file_path, content).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());

        let refs_at = |start: usize, len: usize| -> Vec<String> {
            let range = ByteRange::new(start as u32, (start + len) as u32);
            let result = analyzer
                .find_references(&file_path, content, range)
                .unwrap();
            let mut found: Vec<String> = result
                .files
                .iter()
                .flat_map(|file| file.locations.iter())
                .map(|location| {
                    let start = location.range.start as usize;
                    let before = content[..start].rfind(char::is_whitespace).unwrap() + 1;
                    content[before..location.range.end as usize].to_string()
                })
                .collect();
            found.sort();
            found
        };
        let refs = |needle: &str| refs_at(content.find(needle).unwrap(), needle.len());

        assert_eq!(refs("#secret"), ["this.#secret", "this.#secret"]);
        assert_eq!(refs("auto"), ["this.auto"]);
        // The getter, the setter and both accesses are the same member.
        assert_eq!(refs("total"), ["this.total", "this.total"]);
        let setter = content.find("set total").unwrap() + "set ".len();
        assert_eq!(refs_at(setter, "total".len()), ["this.total", "this.total"]);
        // Overload signatures and the implementation are one method.
        assert_eq!(refs("log"), ["this.log"]);
        // A parameter property is both the parameter and the field.
        assert_eq!(refs("start"), ["this.start", "this.start"]);
    }

    /// `q = q.where(…)` written many times: each call's receiver may be the
    /// result of every other one. Resolving them must not multiply (it was
    /// n^8 walks: cal.com's bookings handler took minutes).
    #[test]
    fn callers_through_a_reassigned_query_builder() {
        let dir = TempDir::new().unwrap();
        let wheres = "  q = q.where(1);\n".repeat(30);
        let source = format!(
            "class Done {{ finish() {{}} }}\n\
             class Query {{\n  where(x) {{ return this; }}\n  done() {{ return new Done(); }}\n}}\n\
             export function build() {{\n  let q = new Query();\n{wheres}  const d = q.done();\n  d.finish();\n}}\n"
        );
        let path = dir.path().join("query.js");
        fs::write(&path, &source).unwrap();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        let callers = |name: &str| {
            let result = analyzer
                .call_graph(
                    &path,
                    &source,
                    range_of(&source, name),
                    CallGraphOptions {
                        direction: language_core::CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap();
            result.files.iter().map(|f| f.entries.len()).sum::<usize>()
        };
        assert_eq!(callers("where"), 30);
        // q.done() still resolves through the chain, and so does what it returns.
        assert_eq!(callers("done"), 1);
        assert_eq!(callers("finish"), 1);
    }

    #[test]
    fn callers_follow_long_explicit_receiver_chains() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("builder.ts");
        let chain: String = (1..=26).map(|n| format!("\n    .step({n})")).collect();
        let source = format!(
            "class Builder {{\n  step(n: number): this {{ return this; }}\n  finish() {{}}\n}}\n\
             new Builder(){chain}.finish();\n\
             new Builder().step(0).missing().finish();\n"
        );
        fs::write(&path, &source).unwrap();
        let count = |analyzer: &AccurateAnalyzer, name| {
            analyzer
                .call_graph(
                    &path,
                    &source,
                    range_of(&source, name),
                    CallGraphOptions {
                        direction: language_core::CallGraphDirection::Callers,
                        ..Default::default()
                    },
                )
                .unwrap()
                .files
                .iter()
                .map(|file| file.entries.len())
                .sum::<usize>()
        };
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(count(&analyzer, "step"), 27);
        assert_eq!(count(&analyzer, "finish"), 1);
        let mut compat = AccurateAnalyzer::new(dir.path().to_path_buf());
        compat.use_2_1_resolution();
        assert_eq!(count(&compat, "step"), 10);
        assert_eq!(count(&compat, "finish"), 0);
    }

    /// Name postings narrow the files a reference search resolves; answers
    /// are the same as searching every file, for every alias shape the
    /// resolver follows: renamed and star re-exports (with a star cycle),
    /// local re-exports of imports, default and `export =` imports,
    /// namespace members (also computed), dynamic imports, and a barrel the
    /// workspace walk leaves out, which only the search itself indexes.
    #[test]
    fn reference_postings_answer_as_a_full_search() {
        let dir = TempDir::new().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let root = base.join("ws");
        fs::create_dir_all(root.join("lib")).unwrap();
        fs::create_dir_all(root.join("gen")).unwrap();
        // `gen/` is left out of the workspace walk.
        fs::write(root.join(".ignore"), "gen/\n").unwrap();
        let files: &[(&str, &str)] = &[
            ("lib/p.ts", "export function foo() {}\nexport default function bar() {}\nexport const unused = 1;\nfoo();\n"),
            ("lib/eq.ts", "function q() {}\nexport = q;\n"),
            ("barrel.ts", "export { foo as renamed } from './lib/p';\nexport * from './lib/p';\n"),
            ("barrel2.ts", "export * from './barrel';\nexport * from './cycle';\n"),
            ("cycle.ts", "export * from './barrel2';\n"),
            ("reexp.ts", "import { foo as f } from './lib/p';\nexport { f as g };\nexport default f;\n"),
            ("use1.ts", "import { renamed, foo } from './barrel2';\nrenamed();\nfoo();\n"),
            ("use2.ts", "import * as ns from './lib/p';\nns.foo();\nns['foo']();\nns.default();\n"),
            ("use3.ts", "import { g } from './reexp';\nimport gd from './reexp';\ng();\ngd();\n"),
            ("use4.ts", "export async function load() {\n  const { foo } = await import('./lib/p');\n  foo();\n}\n"),
            ("use5.ts", "import def from './lib/p';\ndef();\n"),
            ("use6.ts", "import q = require('./lib/eq');\nimport qd from './lib/eq';\nq();\nqd();\n"),
            ("use7.ts", "import { d3 } from './barrel3';\nd3();\n"),
            ("barrel3.ts", "export { deepName as d3 } from './gen/deep';\n"),
            ("other.ts", "export function other() {}\n"),
            ("use8.ts", "import { other } from './other';\nother();\n"),
            ("use9.ts", "import { other as foo } from './other';\nfoo();\n"),
        ];
        for (path, text) in files {
            fs::write(root.join(path), text).unwrap();
        }
        fs::write(
            root.join("gen/deep.ts"),
            "export { foo as deepName } from '../lib/p';\n",
        )
        .unwrap();

        // Every reference, as (file, range) pairs in a stable order.
        // The name is `len` bytes at `skip` into the first `needle`.
        let answer =
            |analyzer: &AccurateAnalyzer, path: &str, (needle, skip, len): (&str, u32, u32)| {
                let path = root.join(path);
                let text = fs::read_to_string(&path).unwrap();
                let at = text.find(needle).unwrap() as u32 + skip;
                let found = analyzer
                    .find_references(&path, &text, ByteRange::new(at, at + len))
                    .unwrap();
                let mut pairs: Vec<(String, u32, u32)> = found
                    .files
                    .iter()
                    .flat_map(|file| {
                        file.locations.iter().map(|location| {
                            (
                                file.file_path.to_string_lossy().into_owned(),
                                location.range.start,
                                location.range.end,
                            )
                        })
                    })
                    .collect();
                pairs.sort();
                pairs
            };
        let foo = ("foo", 0, 3);
        let cases = [
            ("lib/p.ts", foo),
            ("lib/p.ts", ("bar", 0, 3)),
            ("lib/p.ts", ("unused", 0, 6)),
            ("lib/eq.ts", ("q()", 0, 1)),
            ("reexp.ts", ("as f", 3, 1)),
            ("other.ts", ("other", 0, 5)),
        ];
        for (path, name) in cases {
            let full = {
                let analyzer = AccurateAnalyzer::new(root.clone());
                POSTINGS_OFF.with(|off| off.set(true));
                let found = answer(&analyzer, path, name);
                POSTINGS_OFF.with(|off| off.set(false));
                found
            };
            let narrowed = answer(&AccurateAnalyzer::new(root.clone()), path, name);
            assert_eq!(narrowed, full, "references of {name:?} in {path}");
        }
        // The ignored barrel is indexed by the search itself: the
        // names did not know it, so the search ran again over every file.
        let analyzer = AccurateAnalyzer::new(root.clone());
        REFERENCE_FALLBACKS.with(|count| count.set(0));
        let found = answer(&analyzer, "lib/p.ts", foo);
        assert!(
            found.iter().any(|(file, ..)| file.ends_with("use7.ts")),
            "d3() in use7.ts reaches foo through the ignored barrel: {found:?}"
        );
        // Re-export sources are not followed when files are indexed: the
        // search indexed the ignored barrel before using the names.
        assert!(analyzer
            .cache
            .contains(&root.join("gen/deep.ts").canonicalize().unwrap()));
        let before = REFERENCE_FALLBACKS.with(|count| count.get());
        // The same search again now also searches the barrel, as a full
        // search would; nothing new is indexed, so no fallback.
        let again = answer(&analyzer, "lib/p.ts", foo);
        assert_eq!(REFERENCE_FALLBACKS.with(|count| count.get()), before);
        POSTINGS_OFF.with(|off| off.set(true));
        let full = answer(&analyzer, "lib/p.ts", foo);
        POSTINGS_OFF.with(|off| off.set(false));
        assert_eq!(again, full);
        assert!(again.len() > found.len());
        // `other` is named by two files only: the rest are never resolved.
        let candidates = analyzer.cache.reference_candidates(&["other".to_string()]);
        assert!(
            candidates.len() < analyzer.cache.len() / 2,
            "{candidates:?}"
        );
    }
}
