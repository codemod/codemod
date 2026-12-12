//! The walks of the target steps select files with, kept for the steps
//! after them while nothing changes the target.
//!
//! Selecting files walks the target (honouring `.gitignore`), which on a big
//! repository takes long, and every `forEachFile` and `shard` step did it
//! again. A walk is kept by what it selected with (directory, include and
//! exclude globs) for as long as the target stays the same: an epoch ends
//! whenever a commit writes to it, or a step that may change it without a
//! commit (a shell command, an agent, git, a nested codemod) starts or
//! ends. A walk made while such a step runs is not kept.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// How many different selections are kept at once.
const KEPT: usize = 8;

#[derive(Default)]
pub(crate) struct Walks {
    kept: Mutex<Vec<Kept>>,
    /// Ends with each change to the target.
    epoch: AtomicU64,
    /// Steps changing the target now.
    writers: AtomicUsize,
    /// Nothing is kept: a host whose code may change the target directly
    /// (the Node.js host).
    off: AtomicBool,
    /// Walks made, for tests.
    walked: AtomicUsize,
}

struct Kept {
    key: Key,
    epoch: u64,
    files: Arc<Vec<PathBuf>>,
}

#[derive(PartialEq, Eq)]
struct Key {
    base: PathBuf,
    include: Vec<String>,
    exclude: Vec<String>,
}

impl Walks {
    /// The files under `base` the globs select, sorted (see
    /// [`butterflow_core::execution::select_files`]): kept from an earlier
    /// walk in this epoch, or walked now.
    pub fn select(
        &self,
        base: &Path,
        include: &[String],
        exclude: &[String],
    ) -> Result<Arc<Vec<PathBuf>>, String> {
        let key = Key {
            base: base.to_path_buf(),
            include: include.to_vec(),
            exclude: exclude.to_vec(),
        };
        let epoch = self.epoch.load(Ordering::SeqCst);
        let steady = || {
            !self.off.load(Ordering::SeqCst)
                && self.writers.load(Ordering::SeqCst) == 0
                && self.epoch.load(Ordering::SeqCst) == epoch
        };
        if steady() {
            let kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(hit) = kept.iter().find(|k| k.key == key && k.epoch == epoch) {
                return Ok(Arc::clone(&hit.files));
            }
        }
        let files = Arc::new(butterflow_core::execution::select_files(
            base, include, exclude,
        )?);
        self.walked.fetch_add(1, Ordering::SeqCst);
        // Nothing changed the target while it was walked.
        if steady() {
            let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
            kept.retain(|k| k.epoch == epoch && k.key != key);
            if kept.len() >= KEPT {
                kept.remove(0);
            }
            kept.push(Kept {
                key,
                epoch,
                files: Arc::clone(&files),
            });
        }
        Ok(files)
    }

    /// The target is being changed until the guard is dropped: walks are
    /// neither kept nor reused meanwhile, and none made before are reused
    /// after.
    pub fn changing(&self) -> Changing<'_> {
        self.writers.fetch_add(1, Ordering::SeqCst);
        self.epoch.fetch_add(1, Ordering::SeqCst);
        Changing(self)
    }

    /// Keep no walks from now on.
    pub fn turn_off(&self) {
        self.off.store(true, Ordering::SeqCst);
        self.kept.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// Walks made so far.
    #[cfg(test)]
    pub fn walked(&self) -> usize {
        self.walked.load(Ordering::SeqCst)
    }
}

pub(crate) struct Changing<'a>(&'a Walks);

impl Drop for Changing<'_> {
    fn drop(&mut self) {
        self.0.epoch.fetch_add(1, Ordering::SeqCst);
        self.0.writers.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Whether a step of this kind may change the target other than through a
/// commit (which ends the epoch itself).
pub(crate) fn changes_target(kind: &str) -> bool {
    !matches!(
        kind,
        "forEachFile"
            | "astGrep"
            | "shard"
            | "function"
            | "dependencyGraph"
            | "http"
            | "approval"
            | "choose"
            | "sleep"
            | "waitForEvent"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/a.ts"), "a").unwrap();
        std::fs::write(dir.path().join("src/b.js"), "b").unwrap();
        dir
    }

    fn ts() -> Vec<String> {
        vec!["**/*.ts".to_string()]
    }

    #[test]
    fn one_walk_per_selection_per_epoch() {
        let dir = tree();
        let walks = Walks::default();
        let first = walks.select(dir.path(), &ts(), &[]).unwrap();
        let second = walks.select(dir.path(), &ts(), &[]).unwrap();
        assert_eq!(first, second);
        assert_eq!(walks.walked(), 1);
        // Another selection walks once too.
        let js = vec!["**/*.js".to_string()];
        walks.select(dir.path(), &js, &[]).unwrap();
        walks.select(dir.path(), &js, &[]).unwrap();
        walks.select(dir.path(), &ts(), &[]).unwrap();
        assert_eq!(walks.walked(), 2);
        assert_eq!(
            first.as_slice(),
            butterflow_core::execution::select_files(dir.path(), &ts(), &[])
                .unwrap()
                .as_slice()
        );
    }

    #[test]
    fn a_change_to_the_target_ends_the_epoch() {
        let dir = tree();
        let walks = Walks::default();
        assert_eq!(walks.select(dir.path(), &ts(), &[]).unwrap().len(), 1);
        {
            let _changing = walks.changing();
            std::fs::write(dir.path().join("src/c.ts"), "c").unwrap();
            // Not reused, nor kept, while the target changes.
            assert_eq!(walks.select(dir.path(), &ts(), &[]).unwrap().len(), 2);
            walks.select(dir.path(), &ts(), &[]).unwrap();
            assert_eq!(walks.walked(), 3);
        }
        assert_eq!(walks.select(dir.path(), &ts(), &[]).unwrap().len(), 2);
        walks.select(dir.path(), &ts(), &[]).unwrap();
        assert_eq!(walks.walked(), 4);
    }

    #[test]
    fn nothing_is_kept_when_turned_off() {
        let dir = tree();
        let walks = Walks::default();
        walks.select(dir.path(), &ts(), &[]).unwrap();
        walks.turn_off();
        walks.select(dir.path(), &ts(), &[]).unwrap();
        walks.select(dir.path(), &ts(), &[]).unwrap();
        assert_eq!(walks.walked(), 3);
    }

    #[test]
    fn steps_that_may_change_the_target() {
        for kind in [
            "shell",
            "agent",
            "codemod",
            "branch",
            "commit",
            "installSkill",
        ] {
            assert!(changes_target(kind), "{kind}");
        }
        for kind in ["forEachFile", "astGrep", "shard", "function"] {
            assert!(!changes_target(kind), "{kind}");
        }
    }
}
