//! A rust-analyzer database for one workspace: loaded once from the Cargo
//! project (or, without one, from the `.rs` files as standalone files), with
//! file texts kept in step with what the codemod sees.

use crate::facts::ViewCalls;
use crate::{cfg_views::ConditionalFile, facts, macro_expansions};
use parking_lot::{Mutex, RwLock};
use ra_ap_ide::{AnalysisHost, FileId};
use ra_ap_ide_db::{base_db::SourceDatabase, RootDatabase};
use ra_ap_load_cargo::{LoadCargoConfig, ProcMacroServerChoice};
use ra_ap_paths::{AbsPathBuf, Utf8PathBuf};
use ra_ap_project_model::{
    CargoConfig, ManifestPath, ProjectManifest, ProjectWorkspace, ProjectWorkspaceKind,
    RustLibSource, Sysroot,
};
use ra_ap_vfs::{Vfs, VfsPath};
use rustc_hash::FxHashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// How many workspaces (not conditional views) this process has loaded.
pub(crate) static LOADS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Directories never searched for workspace files.
pub(crate) const SKIPPED_DIRS: &[&str] = &["target", "node_modules", ".git"];

/// How the workspace was loaded, for logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoadedAs {
    /// `cargo metadata` with dependencies (from the local cache, offline).
    Cargo,
    /// `cargo metadata --no-deps`: the workspace's own crates only.
    CargoNoDeps,
    /// Crate roots and local path dependencies read from Cargo manifests.
    Manifests,
    /// No Cargo project: each file on its own, with the standard library.
    Detached,
}

pub(crate) struct RaWorkspace {
    /// Changes go through the host; queries use clones of its database.
    host: Mutex<AnalysisHost>,
    paths: RwLock<FxHashMap<PathBuf, FileId>>,
    by_id: RwLock<FxHashMap<FileId, PathBuf>>,
    /// The files of the workspace's own crates (not dependencies, not std).
    local: RwLock<Vec<PathBuf>>,
    /// The files of every local crate, under the root or not: workspace
    /// members and path dependencies outside it too.
    sources: Vec<PathBuf>,
    project: Option<(ProjectWorkspace, LoadedAs)>,
    /// The conditional views (see [`Self::view_calls`]), for the input
    /// version they were made from.
    conditional: Mutex<Views>,
    macro_references: Mutex<Option<Arc<macro_expansions::ReferenceIndex>>>,
    block_impls: Mutex<Option<Arc<facts::BlockImpls>>>,
    /// Working texts, to replay into a newly constructed conditional view.
    updates: RwLock<FxHashMap<PathBuf, Arc<str>>>,
    /// How many of this workspace's conditional views are loaded.
    views_loaded: Arc<ViewCount>,
    /// In a conditional view: its workspace's count, which it is in.
    counted_in: Option<Arc<ViewCount>>,
}

impl Drop for RaWorkspace {
    fn drop(&mut self) {
        if let Some(count) = &self.counted_in {
            count.now.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// Conditional views loaded now, and the most at once: each holds a whole
/// database, so this is what their memory scales with.
#[derive(Default)]
struct ViewCount {
    now: AtomicUsize,
    most: AtomicUsize,
    #[cfg(test)]
    loads: AtomicUsize,
}

impl ViewCount {
    fn add(&self) {
        let now = self.now.fetch_add(1, Ordering::Relaxed) + 1;
        self.most.fetch_max(now, Ordering::Relaxed);
        #[cfg(test)]
        self.loads.fetch_add(1, Ordering::Relaxed);
    }
}

/// The conditional views of a workspace: loaded for lookups, or once every
/// file was asked about, only the answers.
#[derive(Default)]
struct Views {
    loaded: Option<Arc<Vec<RaWorkspace>>>,
    calls: Option<Arc<FxHashMap<PathBuf, Vec<ViewCalls>>>>,
    /// The files the loaded views were asked about.
    asked: std::collections::HashSet<PathBuf>,
}

/// How many files lookups may ask the loaded views about before every
/// file is asked at once, one view at a time ([`RaWorkspace::prepare_views`]).
/// Below it a few lookups stay cheap; above it the views would hold a
/// database each filled with the analysis of most of the workspace.
const LAZY_VIEW_FILES: usize = 32;

/// Reuse unchanged analysis across adjacent variants, but periodically drop
/// the database so memoized work from old variants cannot accumulate.
const VARIANTS_PER_DB: usize = 3;

/// Give memory freed on other threads back to the system. glibc keeps freed
/// memory in the arena of the thread that allocated it.
fn release_freed_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim only releases free memory; it has no
    // preconditions.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// `answer` for each of `files` that has one, on a few threads at once.
fn each_file<T: Send>(
    files: &[PathBuf],
    answer: impl Fn(&Path) -> Option<T> + Sync,
) -> Vec<(PathBuf, T)> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(files.len())
        .max(1);
    let mut found: Vec<(usize, T)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(path) = files.get(index) else {
                            break mine;
                        };
                        if let Some(value) = answer(path) {
                            mine.push((index, value));
                        }
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    found.sort_by_key(|(index, _)| *index);
    found
        .into_iter()
        .map(|(index, value)| (files[index].clone(), value))
        .collect()
}

fn cargo_config(no_deps: bool) -> CargoConfig {
    CargoConfig {
        sysroot: Some(RustLibSource::Discover),
        all_targets: true,
        set_test: true,
        no_deps,
        // Never touch the network: dependencies come from the local cache.
        metadata_extra_args: vec!["--offline".to_string()],
        ..CargoConfig::default()
    }
}

fn warn_cargo_fallback(root: &Path, error: impl std::fmt::Display) {
    log::warn!(
        "Rust analysis for {} is falling back to local source because offline Cargo metadata was unavailable. Some answers may be incomplete. If dependencies are missing, run `cargo fetch` in that workspace. {error}",
        root.display()
    );
}

fn load_config() -> LoadCargoConfig {
    LoadCargoConfig {
        // No `cargo check`: build scripts are not run.
        load_out_dirs_from_check: false,
        // Proc macros (derives) are not expanded: no server process.
        with_proc_macro_server: ProcMacroServerChoice::None,
        prefill_caches: false,
        num_worker_threads: 1,
        proc_macro_processes: 1,
    }
}

pub(crate) fn abs(path: &Path) -> Option<AbsPathBuf> {
    let utf8 = Utf8PathBuf::from_path_buf(path.to_path_buf()).ok()?;
    AbsPathBuf::try_from(utf8).ok()
}

fn installed_sysroot(root: &Path) -> Option<Sysroot> {
    // `load_inline` does not discover a sysroot. Without core's lang items
    // rust-analyzer can lose both the call inside `.await?` and the successful
    // value's receiver type in `make()?.run()`. Prefer the project's sources;
    // if its toolchain is missing, try the invoking and then default toolchain.
    // Discover only installed sources, without asking rustup to install them.
    // Like rust-analyzer's tool discovery, honor an explicit compiler even
    // when there are no Rust toolchain proxies (or Cargo) on PATH.
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    [
        Some(root.to_path_buf()),
        std::env::current_dir().ok(),
        Some(std::env::temp_dir()),
    ]
    .into_iter()
    .flatten()
    .find_map(|dir| {
        let output = Command::new(&rustc)
            .args(["--print", "sysroot"])
            .env("RUSTUP_AUTO_INSTALL", "0")
            .current_dir(dir)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let path = Path::new(std::str::from_utf8(&output.stdout).ok()?.trim());
        let sysroot = Sysroot::discover_rust_lib_src_dir(abs(path)?);
        sysroot.rust_lib_src_root().is_some().then_some(sysroot)
    })
}

/// The files that decide how a workspace loads, besides `.rs` files.
const MANIFESTS: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain",
    "rust-toolchain.toml",
    // A non-Cargo project's crate graph and cfgs: `discover_single` takes
    // it before a Cargo.toml.
    "rust-project.json",
    ".rust-project.json",
];

/// The `.rs` files and the Cargo manifests and lockfiles under `root`,
/// skipping `target/` and hidden directories.
pub(crate) fn scan(root: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let mut found = Vec::new();
    let mut manifests = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_dir() {
                if !SKIPPED_DIRS.contains(&name.as_ref()) && !name.starts_with('.') {
                    stack.push(path);
                }
            } else if kind.is_file() && name.ends_with(".rs") {
                found.push(path);
            } else if kind.is_file() && MANIFESTS.contains(&name.as_ref()) {
                manifests.push(path);
            }
        }
    }
    found.sort();
    manifests.sort();
    (found, manifests)
}

/// The `.rs` files under `root`, skipping `target/` and hidden directories.
pub(crate) fn rust_files(root: &Path) -> Vec<PathBuf> {
    scan(root).0
}

/// An explicit Cargo workspace root inside the analysis target, with the
/// directories its `[workspace] exclude` keeps out of it.
pub(crate) struct NestedWorkspace {
    pub(crate) dir: PathBuf,
    excluded: Vec<PathBuf>,
}

impl NestedWorkspace {
    /// Whether `path` belongs to this workspace rather than an enclosing
    /// one. As in Cargo, a package the workspace excludes is not its member:
    /// it belongs to the next workspace up that has it (`members` of the
    /// target's own workspace, say).
    pub(crate) fn owns(&self, path: &Path) -> bool {
        path.starts_with(&self.dir) && !self.excluded.iter().any(|dir| path.starts_with(dir))
    }
}

/// Explicit Cargo workspace roots inside the analysis target. A package
/// manifest on its own is not a workspace boundary: it can be a member of
/// the enclosing workspace.
pub(crate) fn nested_workspaces(root: &Path) -> Vec<NestedWorkspace> {
    scan(root)
        .1
        .into_iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "Cargo.toml"))
        .filter_map(|path| {
            let directory = path.parent()?;
            if directory == root {
                return None;
            }
            let manifest = cargo_toml::Manifest::from_slice(&std::fs::read(&path).ok()?).ok()?;
            let workspace = manifest.workspace?;
            // `exclude` entries are paths relative to the workspace root
            // (no globs, unlike `members`).
            let excluded = workspace
                .exclude
                .iter()
                .flat_map(|entry| {
                    let joined = directory.join(entry);
                    // As given and canonical: the paths asked about may be either.
                    let canonical = joined.canonicalize().ok().filter(|c| *c != joined);
                    std::iter::once(joined).chain(canonical)
                })
                .collect();
            Some(NestedWorkspace {
                dir: directory.to_path_buf(),
                excluded,
            })
        })
        .collect()
}

impl RaWorkspace {
    /// Load the Cargo project at (or above) `root`; without one, `files`
    /// as standalone files.
    pub(crate) fn load(
        root: &Path,
        scope: &Path,
        files: &[PathBuf],
        extended: bool,
    ) -> Result<Self, String> {
        let nested_target = (extended && root != scope).then_some(scope);
        let progress = |_: String| {};
        let manifest = abs(root)
            .ok_or_else(|| format!("{} is not an absolute UTF-8 path", root.display()))
            .and_then(|path| {
                if root == scope {
                    ProjectManifest::discover_single(&path).map_err(|e| e.to_string())
                } else {
                    // This root came from an explicit nested Cargo manifest;
                    // a parent rust-project.json must not shadow it.
                    ManifestPath::try_from(path.join("Cargo.toml"))
                        .map(ProjectManifest::CargoToml)
                        .map_err(|e| e.to_string())
                }
            });
        if let Ok(manifest) = manifest {
            let config = cargo_config(false);
            match ProjectWorkspace::load(manifest.clone(), &config, &progress) {
                Ok(mut workspace) => {
                    let loaded_as = match &workspace.kind {
                        // RA falls back internally to `--no-deps` when the offline
                        // resolve fails. That metadata has no crate-to-crate edges.
                        ProjectWorkspaceKind::Cargo {
                            cargo,
                            error: Some(error),
                            ..
                        } => {
                            if extended {
                                warn_cargo_fallback(root, error);
                            }
                            if let Some(project) = crate::manifest_graph::project(
                                Path::new(cargo.manifest_path().as_str()),
                                None,
                                extended,
                                nested_target,
                            ) {
                                workspace.kind = ProjectWorkspaceKind::Json(project);
                                LoadedAs::Manifests
                            } else {
                                LoadedAs::CargoNoDeps
                            }
                        }
                        _ => LoadedAs::Cargo,
                    };
                    match Self::load_project(workspace, scope, loaded_as) {
                        Ok(workspace) => return Ok(workspace),
                        Err(e) => log::debug!("rust-analyzer: loading {root:?} failed: {e}"),
                    }
                }
                Err(e) => {
                    if extended && matches!(&manifest, ProjectManifest::CargoToml(_)) {
                        warn_cargo_fallback(root, format_args!("{e:#}"));
                    } else {
                        log::debug!("rust-analyzer: loading project at {root:?} failed: {e:#}");
                    }
                }
            }
            // No metadata at all, e.g. the pinned toolchain isn't installed or
            // Cargo doesn't recognize an unstable manifest feature.
            if let ProjectManifest::CargoToml(path) = manifest {
                let sysroot = installed_sysroot(path.parent().as_ref());
                if let Some(project) = crate::manifest_graph::project(
                    Path::new(path.as_str()),
                    sysroot.as_ref(),
                    extended,
                    nested_target,
                ) {
                    // The only Cargo metadata load in this JSON path is for
                    // the sysroot itself. Keep its crate dependencies so the
                    // standard prelude can resolve `Result` and `Option`.
                    let workspace = ProjectWorkspace::load_inline(project, &config, &progress);
                    match Self::load_project(workspace, scope, LoadedAs::Manifests) {
                        Ok(workspace) => return Ok(workspace),
                        Err(e) => {
                            log::debug!("rust-analyzer: loading manifests for {root:?} failed: {e}")
                        }
                    }
                }
            }
        }
        Self::load_detached(scope, files)
    }

    pub(crate) fn load_detached(root: &Path, files: &[PathBuf]) -> Result<Self, String> {
        let config = cargo_config(true);
        let manifests: Vec<ManifestPath> = files
            .iter()
            .filter_map(|file| abs(file))
            .filter_map(|file| ManifestPath::try_from(file).ok())
            .collect();
        let mut workspaces = ProjectWorkspace::load_detached_files(manifests, &config)
            .into_iter()
            .filter_map(Result::ok);
        let Some(first) = workspaces.next() else {
            return Err(format!("no Rust files to analyze under {}", root.display()));
        };
        // One detached workspace holds all the files.
        Self::load_project(first, root, LoadedAs::Detached)
    }

    fn load_project(
        project: ProjectWorkspace,
        root: &Path,
        loaded_as: LoadedAs,
    ) -> Result<Self, String> {
        LOADS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (db, vfs, _) = ra_ap_load_cargo::load_workspace(
            project.clone(),
            &FxHashMap::default(),
            &load_config(),
        )
        .map_err(|e| e.to_string())?;
        let mut workspace = Self::new(db, vfs, root, loaded_as);
        workspace.project = Some((project, loaded_as));
        Ok(workspace)
    }

    fn new(db: RootDatabase, vfs: Vfs, root: &Path, loaded_as: LoadedAs) -> Self {
        let mut paths = FxHashMap::default();
        let mut by_id = FxHashMap::default();
        let mut local = Vec::new();
        let mut sources = Vec::new();
        for (file_id, vfs_path) in vfs.iter() {
            let Some(path) = vfs_path.as_path() else {
                continue;
            };
            let path = PathBuf::from(path.as_str());
            if path.extension().is_some_and(|e| e == "rs") {
                let source_root = db.file_source_root(file_id).source_root_id(&db);
                let is_library = db.source_root(source_root).source_root(&db).is_library;
                if !is_library {
                    sources.push(path.clone());
                    if path.starts_with(root) {
                        local.push(path.clone());
                    }
                }
            }
            paths.insert(path.clone(), file_id);
            by_id.insert(file_id, path);
        }
        local.sort();
        sources.sort();
        log::debug!("rust-analyzer: {} loaded as {loaded_as:?}", root.display());
        RaWorkspace {
            host: Mutex::new(AnalysisHost::with_database(db)),
            paths: RwLock::new(paths),
            by_id: RwLock::new(by_id),
            local: RwLock::new(local),
            sources,
            project: None,
            conditional: Mutex::default(),
            macro_references: Mutex::new(None),
            block_impls: Mutex::new(None),
            updates: RwLock::default(),
            views_loaded: Arc::default(),
            counted_in: None,
        }
    }

    /// How the conditional views resolve the calls of `path`, one entry per
    /// view. The views are additional name-resolution views (cfg gates
    /// removed, same-name siblings one at a time), built once per input
    /// version without running Cargo again or changing the checkout or its
    /// original symbols.
    ///
    /// After [`Self::prepare_views`] every file's answer is kept and no view
    /// is loaded. Before it, the views are loaded together and asked about
    /// the files one at a time, which suits a few lookups but holds a full
    /// database per view.
    pub(crate) fn view_calls(
        &self,
        path: &Path,
        root: &Path,
        resolution_2_1: bool,
    ) -> Vec<ViewCalls> {
        let views = {
            let mut cached = self.conditional.lock();
            if let Some(calls) = &cached.calls {
                return calls.get(path).cloned().unwrap_or_default();
            }
            cached.asked.insert(path.to_path_buf());
            if cached.asked.len() > LAZY_VIEW_FILES {
                // Lookups are going through the workspace file by file:
                // every view would end up analyzing all of it at once.
                drop(cached);
                self.prepare_views(root, resolution_2_1);
                return self.view_calls(path, root, resolution_2_1);
            }
            Arc::clone(
                cached
                    .loaded
                    .get_or_insert_with(|| Arc::new(self.load_conditional_views(root))),
            )
        };
        views
            .iter()
            .filter_map(|view| crate::facts::view_calls(view, path, resolution_2_1))
            .collect()
    }

    /// Ask the conditional views about every file of the workspace now, one
    /// view at a time, and keep only the answers: before a walk of the whole
    /// workspace (the callers table), which would otherwise fill a full
    /// database per view and hold them all at once. Reuse one database for
    /// adjacent variants so unchanged files can keep their analysis.
    pub(crate) fn prepare_views(&self, root: &Path, resolution_2_1: bool) {
        let mut cached = self.conditional.lock();
        if cached.calls.is_some() {
            return;
        }
        // Views loaded for earlier lookups go first: their answers are the
        // same, and the memory is what this is for.
        cached.loaded = None;
        let files = self.local_files();
        let (conditional, count) = self.conditional_inputs();
        let mut calls: FxHashMap<PathBuf, Vec<ViewCalls>> = FxHashMap::default();
        for start in (0..count).step_by(VARIANTS_PER_DB) {
            let mut view: Option<Self> = None;
            for index in start..count.min(start + VARIANTS_PER_DB) {
                if let Some(view) = &mut view {
                    view.apply_variant(&conditional, index, Some(index - 1), Default::default());
                } else {
                    view = self.load_conditional_view(root, &conditional, index);
                }
                let Some(view) = &view else { continue };
                for (path, answer) in each_file(&files, |path| {
                    crate::facts::view_calls(view, path, resolution_2_1)
                }) {
                    calls.entry(path).or_default().push(answer);
                }
            }
            drop(view);
            // The view was filled on threads of its own, whose freed memory
            // no other thread allocates from: give it back now.
            release_freed_memory();
        }
        cached.calls = Some(Arc::new(calls));
    }

    fn conditional_inputs(&self) -> (Vec<(PathBuf, ConditionalFile)>, usize) {
        let files: Vec<_> = self
            .local_files()
            .into_iter()
            .filter_map(|path| {
                // Use the original bytes for each view, including pending edits.
                ConditionalFile::parse(&self.text(&path)?).map(|file| (path, file))
            })
            .collect();
        let count = files
            .iter()
            .map(|(_, file)| file.view_count())
            .max()
            .unwrap_or(0);
        (files, count)
    }

    fn load_conditional_views(&self, root: &Path) -> Vec<Self> {
        let (files, count) = self.conditional_inputs();
        (0..count)
            .filter_map(|index| self.load_conditional_view(root, &files, index))
            .collect()
    }

    fn load_conditional_view(
        &self,
        root: &Path,
        files: &[(PathBuf, ConditionalFile)],
        index: usize,
    ) -> Option<Self> {
        let (project, loaded_as) = self.project.as_ref()?;
        let (db, vfs, _) = match ra_ap_load_cargo::load_workspace(
            project.clone(),
            &FxHashMap::default(),
            &load_config(),
        ) {
            Ok(loaded) => loaded,
            Err(e) => {
                log::debug!("rust-analyzer: loading conditional view of {root:?} failed: {e}");
                return None;
            }
        };
        let mut view = Self::new(db, vfs, root, *loaded_as);
        self.views_loaded.add();
        view.counted_in = Some(Arc::clone(&self.views_loaded));
        let mut change = ra_ap_hir::ChangeWithProcMacros::default();
        for (path, text) in self.updates.read().iter() {
            if let Some(id) = view.file_id(path) {
                change.change_file(id, Some(text.to_string()));
            }
        }
        view.apply_variant(files, index, None, change);
        Some(view)
    }

    fn apply_variant(
        &mut self,
        files: &[(PathBuf, ConditionalFile)],
        index: usize,
        previous: Option<usize>,
        mut change: ra_ap_hir::ChangeWithProcMacros,
    ) {
        for (path, file) in files {
            if previous.is_some_and(|old| !file.differs(old, index)) {
                continue;
            }
            if let Some(id) = self.file_id(path) {
                change.change_file(id, Some(file.view(index)));
            }
        }
        // The view is exclusively owned here. This index contains analyzer
        // IDs for its previous revision; the next query must rebuild it.
        *self.block_impls.get_mut() = None;
        self.host.get_mut().apply_change(change);
    }

    /// A database to query, for this thread.
    pub(crate) fn db(&self) -> RootDatabase {
        self.host.lock().raw_database().clone()
    }

    pub(crate) fn analysis(&self) -> ra_ap_ide::Analysis {
        self.host.lock().analysis()
    }

    /// Run `f` against a snapshot of the database. A file change made
    /// meanwhile (another step's text) cancels the run; it is run again on
    /// the new snapshot.
    pub(crate) fn with_db<T>(&self, f: impl Fn(&RootDatabase) -> T) -> T {
        loop {
            let db = self.db();
            let run = std::panic::AssertUnwindSafe(|| ra_ap_hir::attach_db(&db, || f(&db)));
            match ra_salsa::Cancelled::catch(run) {
                Ok(value) => return value,
                Err(_) => continue,
            }
        }
    }

    /// Ask the IDE layer, again if a change cancels the question.
    pub(crate) fn ask<T>(
        &self,
        f: impl Fn(&ra_ap_ide::Analysis) -> ra_ap_ide::Cancellable<T>,
    ) -> T {
        loop {
            if let Ok(value) = f(&self.analysis()) {
                return value;
            }
        }
    }

    pub(crate) fn file_id(&self, path: &Path) -> Option<FileId> {
        self.paths.read().get(path).copied()
    }

    pub(crate) fn path(&self, file_id: FileId) -> Option<PathBuf> {
        self.by_id.read().get(&file_id).cloned()
    }

    pub(crate) fn macro_references(&self) -> Arc<macro_expansions::ReferenceIndex> {
        let mut cached = self.macro_references.lock();
        Arc::clone(cached.get_or_insert_with(|| {
            Arc::new(self.with_db(|db| macro_expansions::references(db, self)))
        }))
    }

    /// Take the impl index and its database revision together. An edit can
    /// cancel fact collection; in that case retry with both refreshed.
    pub(crate) fn with_facts_db<T>(
        &self,
        extended: bool,
        f: impl Fn(&RootDatabase, Option<&facts::BlockImpls>) -> T,
    ) -> T {
        if !extended {
            return self.with_db(|db| f(db, None));
        }
        loop {
            let (db, index) = {
                let mut cached = self.block_impls.lock();
                let index = cached.get_or_insert_with(|| {
                    let files: Vec<_> = self
                        .local_files()
                        .iter()
                        .filter_map(|path| self.file_id(path))
                        .collect();
                    Arc::new(self.with_db(|db| facts::block_impls(db, &files)))
                });
                (self.db(), Arc::clone(index))
            };
            let run =
                std::panic::AssertUnwindSafe(|| ra_ap_hir::attach_db(&db, || f(&db, Some(&index))));
            match ra_salsa::Cancelled::catch(run) {
                Ok(value) => return value,
                Err(_) => continue,
            }
        }
    }

    /// The workspace's own `.rs` files that rust-analyzer knows.
    pub(crate) fn local_files(&self) -> Vec<PathBuf> {
        self.local.read().clone()
    }

    pub(crate) fn is_local(&self, path: &Path) -> bool {
        self.local.read().binary_search(&path.to_path_buf()).is_ok()
    }

    /// The text rust-analyzer has for `path`.
    pub(crate) fn text(&self, path: &Path) -> Option<Arc<str>> {
        let file_id = self.file_id(path)?;
        let db = self.db();
        let text = db.file_text(file_id).text(&db);
        Some(Arc::from(&**text))
    }

    /// Make rust-analyzer see `text` for `path` (the file as the step
    /// started, which in a dry run differs from the disk).
    pub(crate) fn set_text(&self, path: &Path, text: &str) {
        let mut conditional = self.conditional.lock();
        let Some(file_id) = self.file_id(path) else {
            return;
        };
        if self.text(path).is_some_and(|old| &*old == text) {
            return;
        }
        let mut macro_references = self.macro_references.lock();
        let mut block_impls = self.block_impls.lock();
        let mut change = ra_ap_hir::ChangeWithProcMacros::default();
        change.change_file(file_id, Some(text.to_string()));
        self.host.lock().apply_change(change);
        self.updates
            .write()
            .insert(path.to_path_buf(), Arc::from(text));
        *conditional = Views::default();
        *macro_references = None;
        *block_impls = None;
    }

    /// Whether `cargo metadata` failed (offline, dependencies or the
    /// toolchain missing) and the crate graph came from the manifests or
    /// without dependencies.
    pub(crate) fn degraded(&self) -> bool {
        matches!(
            self.project,
            Some((_, LoadedAs::Manifests | LoadedAs::CargoNoDeps))
        )
    }

    /// Make rust-analyzer see the disk again for every file of a local crate
    /// (under the root or not) and every file a step gave a text (a reused database still holds the
    /// texts the previous step saw).
    pub(crate) fn sync_from_disk(&self) {
        let mut paths = self.sources.clone();
        paths.extend(self.updates.read().keys().cloned());
        paths.sort();
        paths.dedup();
        for path in paths {
            if let Ok(text) = std::fs::read_to_string(&path) {
                self.set_text(&path, &text);
            }
        }
    }

    /// The folders of the local crates outside `root` (path dependencies,
    /// sibling workspace members): each one's nearest folder with a
    /// `Cargo.toml`, or the file's folder without one.
    pub(crate) fn package_dirs_outside(&self, root: &Path) -> Vec<PathBuf> {
        let mut dirs: Vec<PathBuf> = self
            .sources
            .iter()
            .filter(|path| !path.starts_with(root))
            .filter_map(|path| {
                let parent = path.parent()?;
                Some(
                    parent
                        .ancestors()
                        .find(|dir| dir.join("Cargo.toml").is_file())
                        .unwrap_or(parent)
                        .to_path_buf(),
                )
            })
            .collect();
        dirs.sort();
        dirs.dedup();
        // A folder inside another one is scanned with it.
        let mut kept: Vec<PathBuf> = Vec::new();
        for dir in dirs {
            if !kept.iter().any(|k| dir.starts_with(k)) {
                kept.push(dir);
            }
        }
        kept
    }

    /// The `VfsPath` of a path, for messages.
    #[allow(dead_code)]
    pub(crate) fn vfs_path(path: &Path) -> Option<VfsPath> {
        abs(path).map(VfsPath::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A crate whose `Key` is one of three backends by feature (three
    /// conditional views), and `users` files that each call through it.
    fn conditional_crate(users: usize) -> (tempfile::TempDir, PathBuf, Vec<PathBuf>) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write(
            "Cargo.toml",
            "[package]\nname = \"views\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\
             [features]\na = []\nb = []\n",
        );
        let mut lib = String::from(
            "mod a;\nmod b;\nmod c;\n\
             #[cfg(feature = \"a\")]\ntype Key = a::Key;\n\
             #[cfg(feature = \"b\")]\ntype Key = b::Key;\n\
             #[cfg(not(any(feature = \"a\", feature = \"b\")))]\ntype Key = c::Key;\n",
        );
        for backend in ["a", "b", "c"] {
            write(
                &format!("src/{backend}.rs"),
                "pub struct Key;\nimpl Key { pub fn new() -> Self { Self } pub fn run(&self) {} }\n",
            );
        }
        let mut files = Vec::new();
        for user in 0..users {
            lib.push_str(&format!("mod user{user};\n"));
            write(
                &format!("src/user{user}.rs"),
                "pub fn call() { crate::Key::new().run(); }\n",
            );
            files.push(root.join(format!("src/user{user}.rs")));
        }
        write("src/lib.rs", &lib);
        (dir, root, files)
    }

    fn answers(ws: &RaWorkspace, root: &Path, files: &[PathBuf]) -> Vec<String> {
        files
            .iter()
            .map(|file| format!("{:?}", ws.view_calls(file, root, false)))
            .collect()
    }

    #[test]
    fn views_answer_the_same_one_at_a_time_and_only_one_is_loaded() {
        let (_dir, root, files) = conditional_crate(LAZY_VIEW_FILES + 8);
        let few = &files[..4];

        // A few lookups: the views are loaded together, and stay.
        let lazy = RaWorkspace::load(&root, &root, &rust_files(&root), true).unwrap();
        let lazily = answers(&lazy, &root, few);
        assert_eq!(lazy.views_loaded.most.load(Ordering::Relaxed), 3);
        assert_eq!(lazy.views_loaded.now.load(Ordering::Relaxed), 3);
        // Each call reaches all three backends through the views.
        for answer in &lazily {
            for backend in ["a.rs", "b.rs", "c.rs"] {
                assert!(answer.contains(backend), "{backend} not in {answer}");
            }
        }

        // A first callers lookup for a declaration goes straight to the
        // batch: only one database is built, none kept, same answers.
        let bulk = RaWorkspace::load(&root, &root, &rust_files(&root), true).unwrap();
        let call_name = language_core::ByteRange::new(7, 11); // `pub fn call()`
        facts::build(&bulk, &files[0], &root, false, Some(call_name)).unwrap();
        assert_eq!(bulk.views_loaded.loads.load(Ordering::Relaxed), 1);
        assert_eq!(bulk.views_loaded.most.load(Ordering::Relaxed), 1);
        assert_eq!(bulk.views_loaded.now.load(Ordering::Relaxed), 0);
        let all = answers(&bulk, &root, &files);
        assert_eq!(&all[..few.len()], lazily.as_slice());

        // Lookups past the limit switch to the same: the loaded views go.
        assert_eq!(answers(&lazy, &root, &files), all);
        assert_eq!(lazy.views_loaded.now.load(Ordering::Relaxed), 0);
    }
}
