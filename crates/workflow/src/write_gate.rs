//! Snapshot uncommitted paths before a workflow's first write. Later
//! steps check that snapshot, not the worktree the run has changed.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use butterflow_state::run_store::RunStore;

use crate::interaction::{Approval, Ask, Decision, Interaction};

pub(crate) struct WriteGate {
    target: PathBuf,
    run_id: String,
    store: Arc<dyn RunStore>,
    // Take, check, and save the snapshot under the same lock. No writer
    // gets through while another is still taking or recording it.
    state: Mutex<State>,
}

enum State {
    Unchecked(Option<BTreeSet<String>>),
    Snapshot(BTreeSet<String>),
    Approved,
}

#[derive(Debug)]
enum GitError {
    Unavailable,
    NotARepository,
    Unknown,
}

impl WriteGate {
    pub(crate) fn new(
        target: &Path,
        run_id: &str,
        store: Arc<dyn RunStore>,
        saved: Option<BTreeSet<String>>,
    ) -> Self {
        Self {
            target: target.to_path_buf(),
            run_id: run_id.to_owned(),
            store,
            state: Mutex::new(State::Unchecked(saved)),
        }
    }

    /// `files` are the paths being written, or `None` for a step whose
    /// effects are not confined to particular files.
    pub(crate) fn check(
        &self,
        interaction: &dyn Interaction,
        stop: &Arc<AtomicBool>,
        files: Option<&[&str]>,
    ) -> Result<(), String> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let path = self.target.display();
        let captured;
        let dirty = match &*state {
            State::Approved => return Ok(()),
            State::Snapshot(dirty) => Some(dirty),
            State::Unchecked(saved) => {
                captured = match saved {
                    // Nothing to drop, even if this run's worktree is now dirty.
                    Some(saved) if saved.is_empty() => Some(BTreeSet::new()),
                    _ => match tree_status(&self.target, false) {
                        Ok(mut now) => {
                            if let Some(saved) = saved {
                                // A user can commit or stash pre-existing work
                                // before resuming. Never adopt any new paths.
                                now = saved.iter().filter(|path| overlaps(&now, path)).cloned().collect();
                            }
                            Some(now)
                        }
                        Err(GitError::Unavailable) => Some(saved.clone().unwrap_or_default()),
                        Err(GitError::NotARepository) => None,
                        Err(GitError::Unknown) => return Err(format!(
                            "Could not determine Git status for '{path}', and this step would change it; nothing was written. Fix the Git error or use --allow-dirty to proceed anyway."
                        )),
                    },
                };
                captured.as_ref()
            }
        };
        let blocked: BTreeSet<&str> = match (dirty, files) {
            (Some(dirty), Some(files)) => files
                .iter()
                .copied()
                .filter(|file| overlaps(dirty, file))
                .collect(),
            (Some(dirty), None) => dirty
                .iter()
                .map(|path| if path.is_empty() { "." } else { path.as_str() })
                .collect(),
            (None, _) => BTreeSet::new(),
        };
        if let Some(dirty) = dirty.filter(|_| blocked.is_empty()) {
            if let State::Unchecked(saved) = &*state {
                if saved.as_ref() != Some(dirty) {
                    self.save(Some(dirty.clone()))?;
                }
                *state = State::Snapshot(dirty.clone());
            }
            return Ok(());
        }

        let approval = Approval::UncommittedChanges {
            path: path.to_string(),
            not_a_repository: dirty.is_none(),
        };
        let ask = Ask {
            id: approval.question_id(None),
            step: None,
            stop: Some(Arc::clone(stop)),
            trusted: false,
        };
        if interaction.ask(&ask, &approval) == Decision::Approved {
            self.save(None)?;
            *state = State::Approved;
            return Ok(());
        }
        // No snapshot or answer is saved for a refused first write. The
        // user may stash or commit their work before retrying it.
        let mut named = blocked
            .iter()
            .take(5)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        if blocked.len() > 5 {
            named.push_str(&format!(" and {} more", blocked.len() - 5));
        }
        if dirty.is_none() {
            Err(format!(
                "The target path '{path}' is not tracked by Git, and this step would change it; nothing was written. Use --allow-dirty to proceed anyway."
            ))
        } else if files.is_some() {
            Err(format!(
                "You have uncommitted changes in {path} to files this step would change ({named}); nothing was written. Commit or stash them, or use --allow-dirty to proceed anyway."
            ))
        } else {
            Err(format!(
                "You have uncommitted changes in {path} ({named}), and this step may change any file there; nothing was written. Commit or stash them, or use --allow-dirty to proceed anyway."
            ))
        }
    }

    /// `None` records a real approval, not a scoped check that was clean.
    fn save(&self, dirty: Option<BTreeSet<String>>) -> Result<(), String> {
        let save = || -> butterflow_state::run_store::StoreResult<()> {
            let _state = self.store.lock_run_state(&self.run_id)?;
            let mut run = self.store.get_run(&self.run_id)?.ok_or_else(|| {
                butterflow_state::run_store::StoreError::NotFound(self.run_id.clone())
            })?;
            run.settings.check_uncommitted = dirty.is_some();
            run.settings.dirty_paths = dirty;
            self.store.put_run(&run)
        };
        save().map_err(|e| {
            format!("Could not save the uncommitted-changes check: {e}; nothing was written.")
        })
    }
}

/// A dirty file, its parent (which may be replacing a directory), or a
/// dirty entry above it (a deleted file or an unreadable nested repo).
fn overlaps(paths: &BTreeSet<String>, file: &str) -> bool {
    if file.is_empty() {
        return !paths.is_empty();
    }
    let below = format!("{file}/");
    paths.contains(file)
        || paths.contains("")
        || file
            .match_indices('/')
            .any(|(i, _)| paths.contains(&file[..i]))
        || paths
            .range(below.clone()..)
            .next()
            .is_some_and(|path| path.starts_with(&below))
}

fn git(target: &Path, args: &[&str]) -> std::io::Result<Output> {
    Command::new("git")
        .args(["--no-optional-locks", "-c", "core.fsmonitor=false"])
        .args(args)
        .current_dir(target)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
}

fn tree_status(target: &Path, nested: bool) -> Result<BTreeSet<String>, GitError> {
    let info = git(
        target,
        &["rev-parse", "--is-inside-work-tree", "--show-prefix"],
    )
    .map_err(|_| GitError::Unavailable)?;
    if !info.status.success() {
        return Err(GitError::NotARepository);
    }
    let info = std::str::from_utf8(&info.stdout).map_err(|_| GitError::Unknown)?;
    let (inside, prefix) = info.split_once('\n').ok_or(GitError::Unknown)?;
    if inside.trim_end_matches('\r') != "true" {
        return Err(GitError::NotARepository);
    }
    // Strip Git's line ending, not leading/trailing spaces in a path.
    let prefix = prefix
        .strip_suffix("\r\n")
        .or_else(|| prefix.strip_suffix('\n'))
        .ok_or(GitError::Unknown)?;
    if nested && !prefix.is_empty() {
        // A broken .git directory can make Git find the outer checkout.
        return Err(GitError::Unknown);
    }
    let out = git(
        target,
        &[
            "status",
            "--porcelain",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    )
    .map_err(|_| GitError::Unknown)?;
    if !out.status.success() {
        return Err(GitError::Unknown);
    }
    let mut dirty = BTreeSet::new();
    let mut repo_dirs = HashMap::new();
    let mut inspected = BTreeSet::new();
    for (path, entry_changed) in changed_paths(&out.stdout, prefix)? {
        // Git reports a dirty gitlink or an untracked nested repository
        // as one directory (or lists its files if it is broken).
        // A deletion or rename of the outer entry still blocks that path.
        let repo = Path::new(&path)
            .ancestors()
            .take_while(|dir| !dir.as_os_str().is_empty())
            .filter_map(Path::to_str)
            .find(|dir| {
                *repo_dirs.entry((*dir).to_owned()).or_insert_with(|| {
                    let full = target.join(dir);
                    full.symlink_metadata().is_ok_and(|m| m.is_dir())
                        && full.join(".git").symlink_metadata().is_ok()
                })
            });
        if let Some(repo) = repo {
            if inspected.insert(repo.to_owned()) {
                match tree_status(&target.join(repo), true) {
                    Ok(inner) if !inner.is_empty() => {
                        dirty.extend(inner.into_iter().map(|child| {
                            if child.is_empty() {
                                repo.to_owned()
                            } else {
                                format!("{repo}/{child}")
                            }
                        }));
                    }
                    _ => {
                        dirty.insert(repo.to_owned());
                    }
                }
            }
            if !entry_changed {
                continue;
            }
        }
        dirty.insert(path);
    }
    Ok(dirty)
}

/// Git's porcelain paths are root-relative. Keep both names of a rename
/// and keep a dirty entry replacing the target directory itself.
fn changed_paths(porcelain: &[u8], prefix: &str) -> Result<BTreeMap<String, bool>, GitError> {
    let mut paths = BTreeMap::new();
    let mut entries = porcelain
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty());
    while let Some(entry) = entries.next() {
        let Some(status) = entry.get(..2) else {
            return Err(GitError::Unknown);
        };
        let Some(name) = entry.get(3..) else {
            return Err(GitError::Unknown);
        };
        let renamed = status.contains(&b'R') || status.contains(&b'C');
        let entry_changed = renamed || status.contains(&b'D') || status.contains(&b'T');
        let mut read = |name: &[u8]| -> Result<(), GitError> {
            let name = std::str::from_utf8(name)
                .map_err(|_| GitError::Unknown)?
                .trim_end_matches('/');
            if let Some(relative) = name.strip_prefix(prefix) {
                *paths.entry(relative.to_owned()).or_default() |= entry_changed;
            } else if !prefix.is_empty() && name == prefix.trim_end_matches('/') {
                paths.insert(String::new(), true);
            }
            Ok(())
        };
        read(name)?;
        if renamed {
            read(entries.next().ok_or(GitError::Unknown)?)?;
        }
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_paths_are_from_the_target() {
        let out = b" M packages/app/src/a.ts\0?? packages/app/package-lock.json\0R  packages/app/new.ts\0packages/app/old.ts\0D  packages/app/deleted.ts\0?? other/x.ts\0";
        let paths = changed_paths(out, "packages/app/").unwrap();
        assert_eq!(
            paths.into_keys().collect::<Vec<_>>(),
            [
                "deleted.ts",
                "new.ts",
                "old.ts",
                "package-lock.json",
                "src/a.ts"
            ]
        );
    }

    #[test]
    fn a_dirty_file_or_directory_blocks_overlapping_paths_only() {
        let paths = ["lib".to_owned(), "app/edited.ts".to_owned()].into();
        assert!(overlaps(&paths, "lib/replacement.ts"));
        assert!(overlaps(&paths, "app"));
        assert!(!overlaps(&paths, "library/untouched.ts"));
        assert!(!overlaps(&paths, "app/untouched.ts"));
    }
}
