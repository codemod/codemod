//! Workspace analyses kept across providers in one process.
//!
//! A workflow makes a new provider for each step, and each one used to
//! parse every file of the workspace again and rebuild the callers, inputs
//! and importers tables from scratch. Now, when a workspace-scope provider
//! made by the semantic factory is dropped, what it built is kept here, and
//! the next provider for the same root and settings takes it:
//!
//! - Each file's symbols and text go into a pool. A file is taken out of the
//!   pool, instead of parsed, only when its text read now is the same.
//! - Value-flow facts are kept as they are: they are looked up by a hash of
//!   the file's text, so a changed file never gets the old facts.
//! - Module resolution answers and the workspace tables (the tables only
//!   between providers with the same types setting) are kept only when
//!   the workspace walk (every listed file with its size and modification
//!   time, the `node_modules` folders, the manifests above the root) is the
//!   same as when the earlier provider started. Even then a table is used
//!   only when the new provider would build it from the same files, texts
//!   and parse failures (`FlowHost::domain_stamp`), at the moment it would
//!   build it; otherwise it is built as before.
//!
//! So answers are the ones a new provider would give; the kept state only
//! saves the parsing and the table builds. A provider with a running
//! TypeScript checker keeps nothing (the checker holds texts of its own).
//! A kept state belongs to one provider at a time: a provider takes it out
//! and puts it back when dropped, so two providers alive at once never
//! share it (the second starts empty, as without the cache).

use crate::cache::FileSymbols;
use crate::dataflow::FlowCache;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// Bumped by [`clear`]: a state taken before it is not kept again.
static EPOCH: AtomicU64 = AtomicU64::new(0);

/// The kept state, at most one: a workflow works on one target.
static KEPT: Mutex<Option<Kept>> = Mutex::new(None);

/// How many providers took a kept state, for tests.
pub(crate) static TAKEN: AtomicU64 = AtomicU64::new(0);

/// Files and folders written this close to (or after) the start of a walk
/// may change again without their size or time changing: their text is
/// compared instead (as git does for racily clean files).
const RACY: Duration = Duration::from_secs(2);

/// What a kept state may be used for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Key {
    pub root: PathBuf,
    pub resolution_2_1: bool,
}

/// A file's symbols and text, as the analyzer's cache holds them.
pub(crate) type Pooled = (Arc<FileSymbols>, Arc<str>);

/// What a dropped provider leaves for the next one.
pub(crate) struct State {
    /// Symbols and text by file: the cache, and pooled files the provider
    /// never asked for.
    pub files: HashMap<PathBuf, Pooled>,
    pub flows: FlowCache,
    /// Types were on (`types: "ts7"`): the callers table holds calls found
    /// through types, so tables are used only by a provider with the same
    /// setting.
    pub types: bool,
    /// The walk taken when the provider started: what its resolution
    /// answers and tables were built against.
    pub walk: Arc<Walk>,
    /// Resolution answers and tables; dropped unless the walk is the same.
    pub derived: Derived,
}

/// The parts of a state that hold only while the workspace is as it was.
pub(crate) struct Derived {
    pub module_paths: HashMap<(PathBuf, String), Option<PathBuf>>,
    pub declaration_files: HashMap<PathBuf, Option<PathBuf>>,
    pub callers: language_flow::KeptCallerTables,
    pub importers: Option<(u64, Arc<crate::accurate::ImportersIndex>)>,
}

struct Kept {
    key: Key,
    epoch: u64,
    state: State,
}

/// Keep `state` for the next provider with `key`, unless [`clear`] ran
/// since `epoch`.
pub(crate) fn keep(key: Key, epoch: u64, state: State) {
    let previous = {
        let mut kept = KEPT.lock();
        if EPOCH.load(Ordering::SeqCst) != epoch {
            return;
        }
        kept.replace(Kept { key, epoch, state })
    };
    // Dropped outside the lock: freeing a large state takes a while.
    drop(previous);
}

/// The kept state for `key`, if there is one. A state kept for another
/// key is dropped: this provider can't use it and will keep its own, and
/// until then it would hold a second copy of the workspace.
pub(crate) fn take(key: &Key) -> Option<State> {
    let kept = KEPT.lock().take()?;
    if kept.key != *key || kept.epoch != EPOCH.load(Ordering::SeqCst) {
        return None;
    }
    TAKEN.fetch_add(1, Ordering::SeqCst);
    Some(kept.state)
}

/// The current epoch, for a provider taking or starting a state.
pub(crate) fn epoch() -> u64 {
    EPOCH.load(Ordering::SeqCst)
}

/// Drop the kept state. A host that outlives its runs calls this when a
/// run ends.
pub fn clear() {
    EPOCH.fetch_add(1, Ordering::SeqCst);
    let kept = KEPT.lock().take();
    drop(kept);
}

/// Size and modification time of a file or folder; None when missing.
type Stat = Option<(u64, SystemTime)>;

fn stat(path: &Path) -> Stat {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
}

/// Manifests above the root that change how modules resolve.
const ABOVE: &[&str] = &[
    "package.json",
    "tsconfig.json",
    "tsconfig.base.json",
    "jsconfig.json",
    "pnpm-workspace.yaml",
];

/// A walk of the workspace, with what it found.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Walk {
    /// When the walk started.
    started: SystemTime,
    /// Every file the walk lists (any extension, ignore rules honored),
    /// sorted, with its size and modification time.
    files: Vec<(PathBuf, u64, SystemTime)>,
    /// `node_modules` folders beside the root and each `package.json`, and
    /// the manifests above the root.
    others: Vec<(PathBuf, Stat)>,
}

/// Script files the workspace analysis indexes.
pub(crate) fn is_script(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    matches!(ext, "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs")
}

impl Walk {
    /// Walk `root` as the workspace analysis does (hidden files and
    /// git-ignored ones left out), on several threads.
    pub(crate) fn read(root: &Path) -> Self {
        let started = SystemTime::now();
        let found = parking_lot::Mutex::new(Vec::new());
        ignore::WalkBuilder::new(root)
            .hidden(true)
            .git_ignore(true)
            .git_exclude(true)
            .build_parallel()
            .run(|| {
                Box::new(|entry| {
                    if let Ok(entry) = entry {
                        let path = entry.path();
                        // Follows links, as `is_file()` does.
                        if let Ok(meta) = std::fs::metadata(path) {
                            if meta.is_file() {
                                if let Ok(modified) = meta.modified() {
                                    found.lock().push((entry.into_path(), meta.len(), modified));
                                }
                            }
                        }
                    }
                    ignore::WalkState::Continue
                })
            });
        let mut files = found.into_inner();
        files.sort();
        let mut others: Vec<(PathBuf, Stat)> = Vec::new();
        let mut package_dirs = vec![root.to_path_buf()];
        package_dirs.extend(
            files
                .iter()
                .filter(|(path, ..)| path.file_name().is_some_and(|name| name == "package.json"))
                .filter_map(|(path, ..)| Some(path.parent()?.to_path_buf())),
        );
        package_dirs.sort();
        package_dirs.dedup();
        for dir in package_dirs {
            let modules = dir.join("node_modules");
            let found = stat(&modules);
            others.push((modules, found));
        }
        for dir in root.ancestors().skip(1) {
            for name in ABOVE {
                let path = dir.join(name);
                let found = stat(&path);
                others.push((path, found));
            }
        }
        Walk {
            started,
            files,
            others,
        }
    }

    /// The script files, in path order: what the workspace index parses.
    pub(crate) fn scripts(&self) -> Vec<PathBuf> {
        self.files
            .iter()
            .filter(|(path, ..)| is_script(path))
            .map(|(path, ..)| path.clone())
            .collect()
    }

    /// Whether the workspace is still as this walk found it, by `now`, a
    /// later walk. A file written close to when this walk started counts as
    /// unchanged only if `text` (the text a provider read for it) is the
    /// same as on disk now.
    pub(crate) fn unchanged(&self, now: &Walk, text: impl Fn(&Path) -> Option<Arc<str>>) -> bool {
        if self.files.len() != now.files.len() || self.others != now.others {
            return false;
        }
        let racy = self.started.checked_sub(RACY).unwrap_or(self.started);
        let racy_dir = |stat: &Stat| stat.is_some_and(|(_, time)| time >= racy);
        if self.others.iter().any(|(_, stat)| racy_dir(stat)) {
            return false;
        }
        self.files.iter().zip(&now.files).all(
            |((path, len, time), (now_path, now_len, now_time))| {
                if path != now_path || len != now_len || time != now_time {
                    return false;
                }
                if *time < racy {
                    return true;
                }
                match (text(path), std::fs::read_to_string(path)) {
                    (Some(then), Ok(on_disk)) => *then == *on_disk,
                    _ => false,
                }
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_sees_added_and_changed_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("a.ts"), "export const a = 1;\n").unwrap();
        std::fs::write(root.join("notes.md"), "x").unwrap();
        let first = Walk::read(&root);
        assert_eq!(first.scripts(), vec![root.join("a.ts")]);
        let text = |path: &Path| std::fs::read_to_string(path).ok().map(Arc::from);
        // Written just now: racy, so compared by text, which is the same.
        assert!(first.unchanged(&Walk::read(&root), text));
        // A text that differs from the disk's is a change.
        let stale = |_: &Path| Some(Arc::from("old"));
        assert!(!first.unchanged(&Walk::read(&root), stale));
        std::fs::write(root.join("b.ts"), "").unwrap();
        assert!(!first.unchanged(&Walk::read(&root), text));
    }
}
