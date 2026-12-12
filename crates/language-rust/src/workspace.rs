//! A rust-analyzer database for one workspace: loaded once from the Cargo
//! project (or, without one, from the `.rs` files as standalone files), with
//! file texts kept in step with what the codemod sees.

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
    conditional: Mutex<Option<Arc<Vec<Self>>>>,
    macro_references: Mutex<Option<Arc<macro_expansions::ReferenceIndex>>>,
    block_impls: Mutex<Option<Arc<facts::BlockImpls>>>,
    /// Working texts, to replay into a newly constructed conditional view.
    updates: RwLock<FxHashMap<PathBuf, Arc<str>>>,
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

/// Explicit Cargo workspace roots inside the analysis target. A package
/// manifest on its own is not a workspace boundary: it can be a member of
/// the enclosing workspace.
pub(crate) fn nested_workspaces(root: &Path) -> Vec<PathBuf> {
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
            manifest
                .workspace
                .is_some()
                .then(|| directory.to_path_buf())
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
            conditional: Mutex::new(None),
            macro_references: Mutex::new(None),
            block_impls: Mutex::new(None),
            updates: RwLock::default(),
        }
    }

    /// Additional name-resolution views, built once per input version without
    /// running Cargo again or changing the checkout or its original symbols.
    pub(crate) fn conditional_views(&self, root: &Path) -> Arc<Vec<Self>> {
        let mut cached = self.conditional.lock();
        Arc::clone(cached.get_or_insert_with(|| Arc::new(self.load_conditional_views(root))))
    }

    fn load_conditional_views(&self, root: &Path) -> Vec<Self> {
        let Some((project, loaded_as)) = &self.project else {
            return Vec::new();
        };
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
        let updates = self.updates.read();
        (0..count)
            .filter_map(|index| {
                let (db, vfs, _) = match ra_ap_load_cargo::load_workspace(
                    project.clone(),
                    &FxHashMap::default(),
                    &load_config(),
                ) {
                    Ok(loaded) => loaded,
                    Err(e) => {
                        log::debug!(
                            "rust-analyzer: loading conditional view of {root:?} failed: {e}"
                        );
                        return None;
                    }
                };
                let view = Self::new(db, vfs, root, *loaded_as);
                let mut change = ra_ap_hir::ChangeWithProcMacros::default();
                for (path, text) in updates.iter() {
                    if let Some(id) = view.file_id(path) {
                        change.change_file(id, Some(text.to_string()));
                    }
                }
                for (path, file) in &files {
                    if let Some(id) = view.file_id(path) {
                        change.change_file(id, Some(file.view(index)));
                    }
                }
                view.host.lock().apply_change(change);
                Some(view)
            })
            .collect()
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
        *conditional = None;
        *macro_references = None;
        *block_impls = None;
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
