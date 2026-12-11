//! Loaded rust-analyzer workspaces kept across providers in one process.
//!
//! A workflow makes a new provider for each step. Loading a workspace
//! (`cargo metadata`, the standard library, the first name resolution)
//! costs seconds, so when a workspace-scope provider is dropped its
//! database is kept here, and the next provider for the same root takes it
//! instead of loading again: it re-reads each file's text from the disk,
//! and loads again only when the `.rs` files or a Cargo manifest, lockfile
//! or toolchain file changed.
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

/// What a workspace was loaded from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Inputs {
    /// The `.rs` files under the root.
    pub(crate) rs_files: Vec<PathBuf>,
    /// Cargo manifests, lockfiles and toolchain files under the root and
    /// the manifests above it (a workspace root), each with a hash of its
    /// bytes (None when it can't be read).
    manifests: Vec<(PathBuf, Option<u64>)>,
}

impl Inputs {
    pub(crate) fn read(root: &Path) -> Self {
        let (rs_files, mut paths) = scan(root);
        for dir in root.ancestors().skip(1) {
            for name in ["Cargo.toml", "Cargo.lock"] {
                let path = dir.join(name);
                if path.is_file() {
                    paths.push(path);
                }
            }
        }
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
            rs_files,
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

/// The workspace kept for `root`, if it was loaded from the same `inputs`,
/// with each file's text read again from the disk.
pub(crate) fn take(root: &Path, inputs: &Inputs) -> Option<Loaded> {
    let kept = {
        let mut kept = KEPT.lock();
        let index = kept.iter().position(|k| k.root == root)?;
        kept.remove(index)
    };
    if kept.inputs != *inputs {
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
    Some(kept.workspace)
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
