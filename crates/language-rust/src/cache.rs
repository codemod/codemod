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
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// How many workspaces stay loaded between providers. One: a workflow
/// works on one target, and a database holds the standard library.
const KEEP: usize = 1;

/// Files above a scanned folder (or in its hidden `.cargo`) that change how
/// Cargo or rustup load the workspace.
const ABOVE: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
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
}

impl Inputs {
    /// The inputs of `root` alone, before the workspace is loaded.
    pub(crate) fn read(root: &Path) -> Self {
        Self::read_dirs(vec![root.to_path_buf()])
    }

    /// These inputs, with the folders of the local crates `ws` loaded from
    /// outside the root added.
    pub(crate) fn with_crates_of(self, ws: &RaWorkspace) -> Self {
        let outside = ws.package_dirs_outside(&self.dirs[0]);
        if outside.is_empty() {
            return self;
        }
        let mut dirs = self.dirs;
        dirs.extend(outside);
        Self::read_dirs(dirs)
    }

    /// The same folders, read again.
    fn reread(&self) -> Self {
        Self::read_dirs(self.dirs.clone())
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
        }
    }
}

pub(crate) type Loaded = Arc<Result<RaWorkspace, String>>;

struct Kept {
    root: PathBuf,
    inputs: Inputs,
    workspace: Loaded,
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
    if kept.inputs.reread() != kept.inputs {
        log::debug!(
            "rust-analyzer: {} changed its files or manifests, loading again",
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

/// Keep `workspace`, loaded at `root` from `inputs`, for the next provider.
pub(crate) fn put(root: PathBuf, inputs: Inputs, workspace: Loaded) {
    if workspace.is_err() {
        return;
    }
    let evicted: Vec<Kept> = {
        let mut kept = KEPT.lock();
        let mut evicted: Vec<Kept> = Vec::new();
        if let Some(index) = kept.iter().position(|k| k.root == root) {
            evicted.push(kept.remove(index));
        }
        kept.push(Kept {
            root,
            inputs,
            workspace,
        });
        while kept.len() > KEEP {
            evicted.push(kept.remove(0));
        }
        evicted
    };
    // Databases are dropped outside the lock.
    drop(evicted);
}

/// Drop every kept workspace.
pub fn clear() {
    let kept = std::mem::take(&mut *KEPT.lock());
    drop(kept);
}

/// How many workspaces this process has loaded (not reused), for tests.
#[doc(hidden)]
pub fn workspace_loads() -> usize {
    crate::workspace::LOADS.load(Ordering::Relaxed)
}
