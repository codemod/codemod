//! Loaded rust-analyzer workspaces kept across providers in one process.
//!
//! A workflow makes a new provider for each step. Loading a workspace
//! (`cargo metadata`, the standard library, the first name resolution)
//! costs seconds, so when a workspace-scope provider is dropped its
//! database is kept here, and the next provider for the same root takes it
//! instead of loading again: it re-reads the text of every local crate's
//! files from the disk (path dependencies and workspace members outside
//! the root too), and loads again only when one of those crates gained or
//! lost a `.rs` file, or a Cargo manifest, lockfile, Cargo config or
//! toolchain file in or above one of them changed.
//!
//! A kept database belongs to one provider at a time: a provider takes it
//! out and puts it back when dropped, so two providers alive at once never
//! share texts (the second loads its own, as without the cache).

use crate::workspace::{scan, RaWorkspace};
use parking_lot::Mutex;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

/// Bumped by [`clear`]: a workspace taken before it is not kept again.
static EPOCH: AtomicU64 = AtomicU64::new(0);

/// How many workspaces stay loaded between providers. One: a workflow
/// works on one target, and a database holds the standard library.
const KEEP: usize = 1;

/// Files above a scanned folder (or in its hidden `.cargo`) that change how
/// Cargo or rustup load the workspace.
const ABOVE: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "rust-project.json",
    ".rust-project.json",
    "rust-toolchain",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    ".cargo/config",
];

/// What a workspace was loaded from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Inputs {
    /// The folders scanned: the root, then the folders of local crates
    /// outside it (path dependencies, sibling workspace members).
    dirs: Vec<PathBuf>,
    /// The `.rs` files under the root (the first folder).
    pub(crate) rs_files: Vec<PathBuf>,
    /// The `.rs` files under the other folders.
    outside: Vec<PathBuf>,
    /// Cargo manifests, lockfiles, toolchain files and Cargo configs in and
    /// above every folder, each with a hash of its bytes (None when it
    /// can't be read).
    manifests: Vec<(PathBuf, Option<u64>)>,
    /// For a degraded load (dependencies or the toolchain missing, so
    /// `cargo metadata` failed offline): when the Cargo registry and the
    /// rustup toolchains last changed, so a `cargo fetch` or a toolchain
    /// install loads again. None for a full load: a full load doesn't
    /// depend on them.
    downloads: Option<Vec<(PathBuf, Option<SystemTime>)>>,
    /// [`EPOCH`] when these inputs were first read.
    epoch: u64,
}

/// The folders `cargo fetch` and `rustup toolchain install` add to, with
/// their modification times (None when missing).
fn downloads() -> Vec<(PathBuf, Option<SystemTime>)> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let env_or = |name: &str, default: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .or_else(|| home.as_ref().map(|home| home.join(default)))
    };
    let mut dirs = Vec::new();
    if let Some(cargo) = env_or("CARGO_HOME", ".cargo") {
        for top in ["registry/cache", "registry/index", "registry/src", "git/db"] {
            let top = cargo.join(top);
            // A fetch adds a file to one registry's folder: its time changes.
            if let Ok(entries) = std::fs::read_dir(&top) {
                dirs.extend(entries.flatten().map(|entry| entry.path()));
            }
            dirs.push(top);
        }
    }
    if let Some(rustup) = env_or("RUSTUP_HOME", ".rustup") {
        dirs.push(rustup.join("toolchains"));
    }
    dirs.sort();
    dirs.into_iter()
        .map(|dir| {
            let modified = std::fs::metadata(&dir).and_then(|m| m.modified()).ok();
            (dir, modified)
        })
        .collect()
}

impl Inputs {
    /// The inputs of `root` alone, before the workspace is loaded.
    pub(crate) fn read(root: &Path) -> Self {
        let mut inputs = Self::read_dirs(vec![root.to_path_buf()]);
        inputs.downloads = Some(downloads());
        inputs.epoch = EPOCH.load(Ordering::SeqCst);
        inputs
    }

    /// These inputs, completed with what `ws` loaded: the folders of its
    /// local crates outside the root, and whether the load was degraded.
    pub(crate) fn with_crates_of(mut self, ws: &RaWorkspace) -> Self {
        let downloads = self.downloads.take().filter(|_| ws.degraded());
        let outside = ws.package_dirs_outside(&self.dirs[0]);
        let mut inputs = if outside.is_empty() {
            self
        } else {
            let mut dirs = self.dirs.clone();
            dirs.extend(outside);
            Inputs {
                epoch: self.epoch,
                ..Self::read_dirs(dirs)
            }
        };
        inputs.downloads = downloads;
        inputs
    }

    /// The same inputs, read again.
    fn reread(&self) -> Self {
        let mut inputs = Self::read_dirs(self.dirs.clone());
        inputs.downloads = self.downloads.as_ref().map(|_| downloads());
        inputs.epoch = self.epoch;
        inputs
    }

    fn read_dirs(dirs: Vec<PathBuf>) -> Self {
        let mut rs_files = Vec::new();
        let mut outside = Vec::new();
        let mut paths = Vec::new();
        for (index, dir) in dirs.iter().enumerate() {
            let (rs, manifests) = scan(dir);
            if index == 0 {
                rs_files = rs;
            } else {
                outside.extend(rs);
            }
            paths.extend(manifests);
            for above in dir.ancestors() {
                for name in ABOVE {
                    let path = above.join(name);
                    if path.is_file() {
                        paths.push(path);
                    }
                }
            }
        }
        outside.sort();
        paths.sort();
        paths.dedup();
        let manifests = paths
            .into_iter()
            .map(|path| {
                let hash = std::fs::read(&path).ok().map(|bytes| {
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    bytes.hash(&mut hasher);
                    hasher.finish()
                });
                (path, hash)
            })
            .collect();
        Inputs {
            dirs,
            rs_files,
            outside,
            manifests,
            downloads: None,
            epoch: 0,
        }
    }
}

pub(crate) type Loaded = Arc<Result<RaWorkspace, String>>;

struct Kept<W = Loaded> {
    root: PathBuf,
    inputs: Inputs,
    workspace: W,
}

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

/// The workspace kept for `root` and what it was loaded from, if none of
/// that changed (its folders: the root and the local crates outside it),
/// with each local file's text read again from the disk.
pub(crate) fn take(root: &Path) -> Option<(Loaded, Inputs)> {
    let kept = {
        let mut kept = KEPT.lock();
        let index = kept.iter().position(|k| k.root == root)?;
        kept.remove(index)
    };
    // Kept before a clear (it can't be, see `keep`): load again.
    if kept.inputs.epoch != EPOCH.load(Ordering::SeqCst) {
        return None;
    }
    if kept.inputs.reread() != kept.inputs {
        log::debug!(
            "rust-analyzer: {} changed its files or manifests (or a degraded load's downloads), loading again",
            root.display()
        );
        return None;
    }
    let Ok(ws) = &*kept.workspace else {
        return None;
    };
    ws.sync_from_disk();
    log::debug!("rust-analyzer: reusing the workspace of {}", root.display());
    Some((kept.workspace, kept.inputs))
}

/// Keep `workspace`, loaded at `root` from `inputs`, for the next provider,
/// unless [`clear`] ran since it was loaded.
pub(crate) fn put(root: PathBuf, inputs: Inputs, workspace: Loaded) {
    if workspace.is_err() {
        return;
    }
    keep(
        &KEPT,
        &EPOCH,
        Kept {
            root,
            inputs,
            workspace,
        },
        || {},
    );
}

/// Adds `entry` to `list`, unless `epoch` moved since its inputs were
/// read. The epoch is compared under the lock [`clear`] bumps it under, so
/// a clear between the caller's last look and the insert still wins.
/// `before_lock` runs just before the lock is taken (tests clear there).
fn keep<W>(
    list: &Mutex<Vec<Kept<W>>>,
    epoch: &AtomicU64,
    entry: Kept<W>,
    before_lock: impl FnOnce(),
) {
    before_lock();
    let evicted: Vec<Kept<W>> = {
        let mut kept = list.lock();
        if entry.inputs.epoch != epoch.load(Ordering::SeqCst) {
            vec![entry]
        } else {
            let mut evicted: Vec<Kept<W>> = Vec::new();
            if let Some(index) = kept.iter().position(|k| k.root == entry.root) {
                evicted.push(kept.remove(index));
            }
            kept.push(entry);
            while kept.len() > KEEP {
                evicted.push(kept.remove(0));
            }
            evicted
        }
    };
    // Databases are dropped outside the lock.
    drop(evicted);
}

/// Drop every kept workspace, and keep none that a provider alive now
/// loaded: a host calls this when a run ends.
pub fn clear() {
    let kept = {
        let mut kept = KEPT.lock();
        EPOCH.fetch_add(1, Ordering::SeqCst);
        std::mem::take(&mut *kept)
    };
    drop(kept);
}

/// How many workspaces are kept, for tests.
#[doc(hidden)]
pub fn kept_workspaces() -> usize {
    KEPT.lock().len()
}

/// How many workspaces this process has loaded (not reused), for tests.
#[doc(hidden)]
pub fn workspace_loads() -> usize {
    crate::workspace::LOADS.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clear_while_a_workspace_is_put_back_wins() {
        let list: Mutex<Vec<Kept<u32>>> = Mutex::new(Vec::new());
        let epoch = AtomicU64::new(0);
        let entry = |root: &str| Kept {
            root: PathBuf::from(root),
            inputs: Inputs::read_dirs(Vec::new()),
            workspace: 1,
        };
        // A host's clear lands after the provider looked at the epoch and
        // before it takes the lock.
        keep(&list, &epoch, entry("/a"), || {
            let _kept = list.lock();
            epoch.fetch_add(1, Ordering::SeqCst);
        });
        assert!(list.lock().is_empty());
        // Loaded after the clear: kept.
        let mut fresh = entry("/a");
        fresh.inputs.epoch = 1;
        keep(&list, &epoch, fresh, || {});
        assert_eq!(list.lock().len(), 1);
    }

    #[test]
    fn an_edited_rust_project_json_loads_again() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("crate");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
        for project in [
            root.join("rust-project.json"),
            dir.path().join("rust-project.json"),
        ] {
            std::fs::write(&project, r#"{"crates":[{"cfg":["a"]}]}"#).unwrap();
            let inputs = Inputs::read(&root);
            assert_eq!(inputs.reread(), inputs);
            // Only a cfg changes; the .rs files don't.
            std::fs::write(&project, r#"{"crates":[{"cfg":["b"]}]}"#).unwrap();
            assert_ne!(inputs.reread(), inputs, "{}", project.display());
            std::fs::remove_file(&project).unwrap();
        }
    }
}
