//! Projects as rust-analyzer loads them: what Cargo says about one, and the
//! database of its files. What to load, and what to do when Cargo does not
//! know, is decided in `blood/semantic_rust`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use ra_ap_ide::{Analysis, AnalysisHost, Cancellable, FileId};
use ra_ap_ide_db::base_db::SourceDatabase;
use ra_ap_ide_db::RootDatabase;
use ra_ap_load_cargo::{LoadCargoConfig, ProcMacroServerChoice};
use ra_ap_paths::{AbsPath, AbsPathBuf, Utf8PathBuf};
use ra_ap_project_model::{
    CargoConfig, ManifestPath, ProjectJson, ProjectManifest, ProjectWorkspace,
    ProjectWorkspaceKind, RustLibSource, Sysroot,
};
use rustc_hash::FxHashMap;
use serde_json::Value;

use crate::lock;

/// A project that can be loaded, more than once if needed.
#[derive(Clone)]
pub struct Project(ProjectWorkspace);

impl Project {
    /// What Cargo says about the project of a `Cargo.toml`, or what a
    /// `rust-project.json` does.
    pub fn from_manifest(manifest: &Path) -> Result<Self, String> {
        let manifest = ProjectManifest::from_manifest_file(absolute(manifest)?)
            .map_err(|error| error.to_string())?;
        ProjectWorkspace::load(manifest, &cargo_config(false), &|_| {})
            .map(Project)
            .map_err(|error| format!("{error:#}"))
    }

    /// The manifest of a project whose crates do not know each other: when
    /// Cargo cannot resolve the dependencies offline, rust-analyzer asks it
    /// again without them.
    pub fn without_edges(&self) -> Option<&Path> {
        match &self.0.kind {
            ProjectWorkspaceKind::Cargo {
                cargo,
                error: Some(_),
                ..
            } => Some(Path::new(cargo.manifest_path().as_str())),
            _ => None,
        }
    }

    /// The same toolchain, with other crates: `json` is what a
    /// `rust-project.json` in the directory `base` would hold.
    pub fn with_crates(mut self, base: &Path, json: Value) -> Option<Self> {
        self.0.kind = ProjectWorkspaceKind::Json(described(base, json)?);
        Some(self)
    }

    /// A project from what a `rust-project.json` in the directory `base`
    /// would hold.
    pub fn from_crates(base: &Path, json: Value) -> Option<Self> {
        let project = described(base, json)?;
        // Cargo is asked about the standard library alone.
        let workspace = ProjectWorkspace::load_inline(project, &cargo_config(false), &|_| {});
        Some(Project(workspace))
    }

    /// `.rs` files that belong to no project. None without any.
    pub fn from_files(files: &[PathBuf]) -> Option<Self> {
        let files = files
            .iter()
            .filter_map(|file| ManifestPath::try_from(absolute(file).ok()?).ok())
            .collect();
        // One workspace holds all the files.
        ProjectWorkspace::load_detached_files(files, &cargo_config(true))
            .into_iter()
            .find_map(Result::ok)
            .map(Project)
    }
}

fn described(base: &Path, json: Value) -> Option<ProjectJson> {
    let data = serde_json::from_value(json).ok()?;
    Some(ProjectJson::new(None, &absolute(base).ok()?, data))
}

fn absolute(path: &Path) -> Result<AbsPathBuf, String> {
    Utf8PathBuf::from_path_buf(path.to_path_buf())
        .ok()
        .and_then(|path| AbsPathBuf::try_from(path).ok())
        .ok_or_else(|| format!("{} is not an absolute UTF-8 path", path.display()))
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

fn load_config() -> LoadCargoConfig {
    LoadCargoConfig {
        // No `cargo check`: build scripts are not run.
        load_out_dirs_from_check: false,
        // Derives are not expanded: no server process.
        with_proc_macro_server: ProcMacroServerChoice::None,
        prefill_caches: false,
        num_worker_threads: 1,
        proc_macro_processes: 1,
    }
}

/// The manifest of the project at (or above, or just below) `root`.
pub fn discover(root: &Path) -> Result<PathBuf, String> {
    let found =
        ProjectManifest::discover_single(&absolute(root)?).map_err(|error| error.to_string())?;
    Ok(PathBuf::from(found.manifest_path().as_str()))
}

/// The installed standard library for a project at `root`: the toolchain's
/// directory, and that of the library's sources. When the project's toolchain
/// is not installed it is the one of this process, or else the default one.
pub fn installed_library(root: &Path) -> Option<(PathBuf, PathBuf)> {
    // An explicit compiler counts, as it does for rust-analyzer.
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let directories = [
        Some(root.to_path_buf()),
        std::env::current_dir().ok(),
        Some(std::env::temp_dir()),
    ];
    directories.into_iter().flatten().find_map(|directory| {
        let output = Command::new(&rustc)
            .args(["--print", "sysroot"])
            // Only look for what is there.
            .env("RUSTUP_AUTO_INSTALL", "0")
            .current_dir(directory)
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let path = Path::new(std::str::from_utf8(&output.stdout).ok()?.trim());
        let sysroot = Sysroot::discover_rust_lib_src_dir(absolute(path).ok()?);
        let path = |path: &AbsPath| PathBuf::from(path.as_str());
        Some((path(sysroot.root()?), path(sysroot.rust_lib_src_root()?)))
    })
}

/// The files of a project in a rust-analyzer database.
pub struct Loaded {
    project: Project,
    /// Changes go through the host; questions use clones of its database.
    host: Mutex<AnalysisHost>,
    ids: FxHashMap<PathBuf, FileId>,
    paths: FxHashMap<FileId, PathBuf>,
}

impl Loaded {
    pub fn open(project: Project) -> Result<Self, String> {
        let (db, vfs, _) = ra_ap_load_cargo::load_workspace(
            project.0.clone(),
            &FxHashMap::default(),
            &load_config(),
        )
        .map_err(|error| error.to_string())?;
        let mut ids = FxHashMap::default();
        let mut paths = FxHashMap::default();
        for (id, path) in vfs.iter() {
            if let Some(path) = path.as_path() {
                let path = PathBuf::from(path.as_str());
                ids.insert(path.clone(), id);
                paths.insert(id, path);
            }
        }
        Ok(Loaded {
            project,
            host: Mutex::new(AnalysisHost::with_database(db)),
            ids,
            paths,
        })
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn id(&self, path: &Path) -> Option<FileId> {
        self.ids.get(path).copied()
    }

    pub fn path(&self, file: FileId) -> Option<&Path> {
        self.paths.get(&file).map(PathBuf::as_path)
    }

    /// The files that are not of a library.
    pub fn files(&self) -> Vec<&Path> {
        let db = self.db();
        self.paths
            .iter()
            .filter(|(file, _)| !is_library(&db, **file))
            .map(|(_, path)| path.as_path())
            .collect()
    }

    pub fn text(&self, file: &Path) -> Option<String> {
        let file = self.id(file)?;
        let db = self.db();
        let text = db.file_text(file).text(&db).to_string();
        Some(text)
    }

    /// Use other texts from now on, for the files that are known.
    pub fn change<'p>(&self, texts: impl IntoIterator<Item = (&'p Path, String)>) {
        let mut change = ra_ap_hir::ChangeWithProcMacros::default();
        for (path, text) in texts {
            if let Some(file) = self.id(path) {
                change.change_file(file, Some(text));
            }
        }
        lock(&self.host).apply_change(change);
    }

    /// A database to query, for this thread.
    fn db(&self) -> RootDatabase {
        lock(&self.host).raw_database().clone()
    }

    fn analysis(&self) -> Analysis {
        lock(&self.host).analysis()
    }

    /// Run `f` against a snapshot of the database, again if a change of the
    /// texts cancels it.
    pub fn with_db<T>(&self, f: impl Fn(&RootDatabase) -> T) -> T {
        loop {
            let db = self.db();
            let run = std::panic::AssertUnwindSafe(|| ra_ap_hir::attach_db(&db, || f(&db)));
            if let Ok(value) = ra_salsa::Cancelled::catch(run) {
                return value;
            }
        }
    }

    /// Ask the IDE layer, again if a change cancels the question.
    pub fn ask<T>(&self, f: impl Fn(&Analysis) -> Cancellable<T>) -> T {
        loop {
            if let Ok(value) = f(&self.analysis()) {
                return value;
            }
        }
    }
}

pub fn is_library(db: &RootDatabase, file: FileId) -> bool {
    let root = db.file_source_root(file).source_root_id(db);
    db.source_root(root).source_root(db).is_library
}
