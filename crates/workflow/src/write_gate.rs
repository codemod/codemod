//! Snapshot uncommitted paths before a workflow's first write. Later
//! steps check that snapshot, not the worktree the run has changed.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};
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
        // Shell and agent steps run in a file target's parent directory.
        // Use that same base for status and for the paths in the snapshot.
        let target = if self.target.is_file() {
            self.target.parent().unwrap_or(&self.target)
        } else {
            &self.target
        };
        let path = target.display();
        let captured;
        let dirty = match &*state {
            State::Approved => return Ok(()),
            State::Snapshot(dirty) => Some(dirty),
            State::Unchecked(saved) => {
                let mut inspected = BTreeSet::new();
                captured = match saved {
                    // Nothing to drop, even if this run's worktree is now dirty.
                    Some(saved) if saved.is_empty() => Some(BTreeSet::new()),
                    _ => match tree_status(target, false, &mut inspected) {
                        Ok((root, now)) => {
                            Some(match saved {
                                Some(saved) => refresh(target, &root, saved, &now, &inspected),
                                None => now,
                            })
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
/// `lib/` marks only the directory entry of a clean nested repo, not any
/// files below it: it matches `lib` through the range check, not `lib/a`.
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
        .env("LC_ALL", "C")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
}

fn git_missing(error: &std::io::Error) -> bool {
    use std::io::ErrorKind::NotFound;
    if error.kind() != NotFound
        || !Command::new("git")
            .arg("--version")
            .output()
            .is_err_and(|e| e.kind() == NotFound)
    {
        return false;
    }
    // ENOENT can also mean a present executable has a missing interpreter
    // or loader. Don't call that "Git isn't installed."
    let names: &[&str] = if cfg!(windows) {
        &["git", "git.exe", "git.com", "git.cmd", "git.bat"]
    } else {
        &["git"]
    };
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).all(|dir| {
            names.iter().all(|name| {
                dir.join(name)
                    .symlink_metadata()
                    .is_err_and(|e| e.kind() == NotFound)
            })
        })
    })
}

fn tree_status(
    target: &Path,
    nested: bool,
    inspected: &mut BTreeSet<PathBuf>,
) -> Result<(PathBuf, BTreeSet<String>), GitError> {
    if !target.is_dir() {
        return Err(GitError::Unknown);
    }
    let info = git(
        target,
        &["rev-parse", "--is-inside-work-tree", "--show-prefix"],
    )
    .map_err(|e| {
        if git_missing(&e) {
            GitError::Unavailable
        } else {
            GitError::Unknown
        }
    })?;
    if !info.status.success() {
        return Err(
            if info.status.code() == Some(128)
                && info.stderr.starts_with(b"fatal: not a git repository")
            {
                GitError::NotARepository
            } else {
                GitError::Unknown
            },
        );
    }
    let info = std::str::from_utf8(&info.stdout).map_err(|_| GitError::Unknown)?;
    let (inside, prefix) = info.split_once('\n').ok_or(GitError::Unknown)?;
    match inside.trim_end_matches('\r') {
        "true" => {}
        "false" => return Err(GitError::NotARepository),
        _ => return Err(GitError::Unknown),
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
    let root = target
        .ancestors()
        .nth(prefix.split_terminator('/').count())
        .ok_or(GitError::Unknown)?;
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
    let mut repos = BTreeSet::new();
    for (path, entry_changed) in changed_paths(&out.stdout)? {
        // Git reports a dirty gitlink or an untracked nested repository
        // as one directory (or lists its files if it is broken).
        // A deletion or rename of the outer entry still blocks that path.
        let repo = Path::new(&path)
            .ancestors()
            .take_while(|dir| !dir.as_os_str().is_empty())
            .filter_map(Path::to_str)
            .find(|dir| {
                *repo_dirs.entry((*dir).to_owned()).or_insert_with(|| {
                    let full = root.join(dir);
                    full.symlink_metadata().is_ok_and(|m| m.is_dir())
                        && full.join(".git").symlink_metadata().is_ok()
                })
            });
        if let Some(repo) = repo {
            if repos.insert(repo.to_owned()) {
                match tree_status(&root.join(repo), true, inspected) {
                    Ok((_, inner)) => {
                        if inner.is_empty() && path == repo {
                            dirty.insert(format!("{repo}/"));
                        }
                        dirty.extend(inner.into_iter().map(|child| {
                            if child.is_empty() {
                                repo.to_owned()
                            } else {
                                format!("{repo}/{child}")
                            }
                        }));
                    }
                    Err(_) => {
                        dirty.insert(repo.to_owned());
                    }
                }
            }
            // Only replace the outer placeholder, never an explicitly
            // dirty file the outer worktree tracks inside the inner one.
            if path == repo && !entry_changed {
                continue;
            }
        }
        dirty.insert(path);
    }
    inspected.insert(root.to_path_buf());
    Ok((
        root.to_path_buf(),
        dirty
            .into_iter()
            .map(|path| relative_git_path(prefix, path))
            .collect(),
    ))
}

/// Keep both names of a rename. These paths are relative to the root,
/// even if the workflow targets only one subdirectory of that worktree.
fn changed_paths(porcelain: &[u8]) -> Result<BTreeMap<String, bool>, GitError> {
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
            if name.is_empty()
                || !Path::new(name)
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                return Err(GitError::Unknown);
            }
            *paths.entry(name.to_owned()).or_default() |= entry_changed;
            Ok(())
        };
        read(name)?;
        if renamed {
            read(entries.next().ok_or(GitError::Unknown)?)?;
        }
    }
    Ok(paths)
}

/// Paths above or beside the target don't match scoped file writes, but
/// still block a shell or another step that can write anywhere.
fn relative_git_path(prefix: &str, path: String) -> String {
    if prefix.is_empty() {
        return path;
    }
    if let Some(relative) = path.strip_prefix(prefix) {
        return relative.to_owned();
    }
    if path == prefix.trim_end_matches('/') {
        return String::new();
    }
    let mut base = prefix.split_terminator('/').peekable();
    let mut name = path.split('/').peekable();
    while base.peek().is_some() && base.peek() == name.peek() {
        base.next();
        name.next();
    }
    base.map(|_| "..").chain(name).collect::<Vec<_>>().join("/")
}

/// Status alone can't tell a committed file from an ignored one. Keep a
/// saved path unless it is already absent or provably tracked and clean.
fn refresh(
    target: &Path,
    root: &Path,
    saved: &BTreeSet<String>,
    now: &BTreeSet<String>,
    inspected: &BTreeSet<PathBuf>,
) -> BTreeSet<String> {
    let mut keep = saved.clone();
    let mut batches = BTreeMap::<PathBuf, BTreeMap<String, &str>>::new();
    for path in saved {
        // A saved clean-nested-root marker still matters if the outer
        // entry now gets expanded to dirty paths beneath that root.
        if overlaps(now, path.trim_end_matches('/')) {
            continue;
        }
        let Some(full) = snapshot_path(target, root, path) else {
            continue;
        };
        match full.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                keep.remove(path);
            }
            Err(_) => {}
            Ok(_) => {
                let Some(repo) = enclosing_repo(root, &full) else {
                    continue;
                };
                let Some(relative) = full.strip_prefix(repo).ok().and_then(Path::to_str) else {
                    continue;
                };
                #[cfg(windows)]
                let relative = relative.replace('\\', "/");
                #[cfg(not(windows))]
                let relative = relative.to_owned();
                batches
                    .entry(repo.to_owned())
                    .or_default()
                    .insert(relative, path);
            }
        }
    }
    for (repo, mut paths) in batches {
        if !inspected.contains(&repo) {
            // A submodule can disappear from the parent's status after a
            // stash, or a repo may have become ignored. Check it directly.
            let Ok((_, status)) = tree_status(&repo, true, &mut BTreeSet::new()) else {
                continue;
            };
            paths.retain(|path, _| !overlaps(&status, path));
        }
        if paths.is_empty() {
            continue;
        }
        // Read the index once per worktree. Passing the whole saved set as
        // pathspecs can hit the system's argument limit on large resumes.
        let Ok(out) = git(&repo, &["ls-files", "-v", "-z"]) else {
            continue;
        };
        if out.status.success() {
            for entry in out.stdout.split(|byte| *byte == 0) {
                // H is normally tracked; -v gives assume-unchanged entries
                // lowercase tags, and skip-worktree entries have tag S.
                if let Some(path) = entry
                    .strip_prefix(b"H ")
                    .and_then(|p| std::str::from_utf8(p).ok())
                {
                    if let Some(saved) = paths.get(path) {
                        keep.remove(*saved);
                    }
                }
            }
        }
    }
    keep
}

fn snapshot_path(target: &Path, root: &Path, path: &str) -> Option<PathBuf> {
    let mut full = target.to_owned();
    for part in Path::new(path).components() {
        match part {
            Component::Normal(name) => full.push(name),
            Component::ParentDir if full != root => {
                full.pop();
            }
            _ => return None,
        }
    }
    full.starts_with(root).then_some(full)
}

fn enclosing_repo<'a>(root: &'a Path, full: &'a Path) -> Option<&'a Path> {
    for dir in full.parent()?.ancestors() {
        if dir == root {
            return Some(root);
        }
        match dir.join(".git").symlink_metadata() {
            Ok(_) => return Some(dir),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_paths_are_from_the_target() {
        let out = b" M packages/app/src/a.ts\0?? packages/app/package-lock.json\0R  packages/app/new.ts\0packages/app/old.ts\0D  packages/app/deleted.ts\0?? other/x.ts\0";
        let paths: BTreeSet<_> = changed_paths(out)
            .unwrap()
            .into_keys()
            .map(|path| relative_git_path("packages/app/", path))
            .collect();
        assert_eq!(
            paths.into_iter().collect::<Vec<_>>(),
            [
                "../../other/x.ts",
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

    #[test]
    fn a_clean_nested_root_blocks_replacing_the_root_but_not_its_files() {
        let paths = ["lib/".to_owned()].into();
        assert!(overlaps(&paths, "lib"));
        assert!(!overlaps(&paths, "lib/a.ts"));
        assert!(overlaps(&paths, ""));
    }
}
