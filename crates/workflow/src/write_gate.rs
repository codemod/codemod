//! The check for uncommitted changes, made before a step changes its
//! target instead of before it starts, so a run that only reads (a check, a
//! report) never stops at it.
//!
//! What counts as changing the target: a step committing files (a
//! `forEachFile`, function, `dependencyGraph` or `astGrep` step that wrote,
//! renamed or deleted something; nested codemods' steps too), a `shell`,
//! `agent`, `installSkill` or git step, and any step whose code may use `fs`
//! or `child_process`. Dry runs and tests are not checked.
//!
//! A step committing files is only stopped by uncommitted changes to the
//! files it writes: an untracked `package-lock.json` from `npm install`
//! doesn't stop a codemod that edits `src/`. Steps that may change any file
//! (`shell`, `agent`, ...) are stopped by any.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use butterflow_state::run_store::RunStore;
use sha2::{Digest, Sha256};

use crate::interaction::{Approval, Ask, Decision, Interaction};
use crate::tasks::changes::{Change, PlannedChange};

/// Asks once per run; every later write gets the same answer.
pub(crate) struct WriteGate {
    target: PathBuf,
    /// The run whose record says whether the check is still to come
    /// (`RunSettings::check_uncommitted`): the outermost one.
    run_id: String,
    store: Arc<dyn RunStore>,
    allow_ignored: AtomicBool,
    answer: Mutex<Option<Result<(), String>>>,
    /// Only the exact contents we committed are ours. Never learn these by
    /// rereading disk after writing: an editor could have saved by then.
    written: Mutex<HashMap<String, Option<[u8; 32]>>>,
}

#[derive(Debug, PartialEq)]
enum GitError {
    NotARepository,
    Unknown,
}

impl WriteGate {
    pub(crate) fn new(
        target: &Path,
        run_id: &str,
        store: Arc<dyn RunStore>,
        resumed: bool,
    ) -> Self {
        Self {
            target: target.to_path_buf(),
            run_id: run_id.to_string(),
            store,
            allow_ignored: AtomicBool::new(!resumed),
            answer: Mutex::new(None),
            written: Mutex::default(),
        }
    }

    /// Called under the commit lock after a successful disk commit. Moves
    /// can form chains or cycles, so destinations win over removals.
    pub(crate) fn record(&self, planned: &[PlannedChange]) {
        let mut written = self.written.lock().unwrap_or_else(|e| e.into_inner());
        for plan in planned {
            // A newly generated ignore file may even ignore itself. Git
            // status then has no record of the change in ignore rules.
            if Path::new(&plan.path).ends_with(".gitignore")
                || matches!(&plan.change, Change::Move { to, .. } if Path::new(to).ends_with(".gitignore"))
            {
                self.allow_ignored.store(false, Ordering::Relaxed);
            }
            if matches!(plan.change, Change::Delete | Change::Move { .. }) {
                written.insert(plan.path.clone(), None);
            }
        }
        for plan in planned {
            let (path, bytes) = match &plan.change {
                Change::Move { to, bytes } => (to, bytes.as_slice()),
                Change::Edit(text) | Change::Create(text) => (&plan.path, text.as_bytes()),
                Change::Delete => continue,
            };
            written.insert(path.clone(), Some(Sha256::digest(bytes).into()));
        }
    }

    /// None if the run never wrote this path.
    fn matches_write(&self, file: &str) -> Option<bool> {
        let expected = *self
            .written
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(file)?;
        Some(match std::fs::read(self.target.join(file)) {
            Ok(bytes) => expected == Some(Sha256::digest(bytes).into()),
            Err(e) => expected.is_none() && e.kind() == std::io::ErrorKind::NotFound,
        })
    }

    /// Whether the person approved writing over uncommitted changes.
    pub(crate) fn passed(&self) -> bool {
        matches!(
            *self.answer.lock().unwrap_or_else(|e| e.into_inner()),
            Some(Ok(()))
        )
    }

    /// `Ok` when the run may change the target: it has no uncommitted
    /// changes, or the person said yes. Held while asking, so steps writing
    /// at the same time wait for the one answer. `files`: the files (from
    /// the target) a step is about to write, rename or delete; `None` when
    /// the step may change any file.
    pub(crate) fn check(
        &self,
        interaction: &dyn Interaction,
        stop: &std::sync::Arc<std::sync::atomic::AtomicBool>,
        files: Option<&[&str]>,
    ) -> Result<(), String> {
        let mut answer = self.answer.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(answer) = answer.as_ref() {
            return answer.clone();
        }
        // A second edit to our own output only needs a byte comparison.
        // Git may not even see an ignored output. Don't scan an entire
        // repository again to verify a file we know exactly.
        let mut dirty = BTreeSet::new();
        let pending = files.map(|files| {
            let mut pending = Vec::new();
            for &file in files {
                match self.matches_write(file) {
                    None => pending.push(file),
                    Some(false) => {
                        dirty.insert(file.to_owned());
                    }
                    Some(true) => {}
                }
            }
            pending
        });
        let path = self.target.display().to_string();
        let is_ours = |file: &str| self.matches_write(file) == Some(true);
        let git = dirty_paths(
            &self.target,
            pending.as_deref(),
            &is_ours,
            self.allow_ignored.load(Ordering::Relaxed),
        );
        let (not_a_repository, mut changes) = match git {
            Ok(paths) => (false, paths),
            Err(GitError::NotARepository) => (true, BTreeSet::new()),
            Err(GitError::Unknown) => return Err(format!(
                "Could not determine Git status for '{path}', and this step would change it; nothing was written. Fix the Git error or use --allow-dirty to proceed anyway."
            )),
        };
        if files.is_none() {
            changes.retain(|file| !is_ours(file));
        }
        dirty.append(&mut changes);
        if !not_a_repository && dirty.is_empty() {
            return Ok(());
        }
        let approval = Approval::UncommittedChanges {
            path: path.clone(),
            not_a_repository,
        };
        let ask = Ask {
            id: approval.question_id(None),
            step: None,
            stop: Some(std::sync::Arc::clone(stop)),
            trusted: false,
        };
        let named = || {
            const SHOWN: usize = 5;
            let mut text = dirty
                .iter()
                .take(SHOWN)
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            if dirty.len() > SHOWN {
                text.push_str(&format!(" and {} more", dirty.len() - SHOWN));
            }
            text
        };
        let result = match interaction.ask(&ask, &approval) {
            Decision::Approved => Ok(()),
            Decision::Denied | Decision::Deferred if not_a_repository => Err(format!(
                "The target path '{path}' is not tracked by Git, and this step would change it; nothing was written. Use --allow-dirty to proceed anyway."
            )),
            Decision::Denied | Decision::Deferred if files.is_some() => Err(format!(
                "You have uncommitted changes in {path} to files this step would change ({}); nothing was written. Commit or stash them, or use --allow-dirty to proceed anyway.",
                named()
            )),
            Decision::Denied | Decision::Deferred => Err(format!(
                "You have uncommitted changes in {path} ({}), and this step may change any file there; nothing was written. Commit or stash them, or use --allow-dirty to proceed anyway.",
                named()
            )),
        };
        if result.is_ok() {
            // Persist only a real yes. A clean write authorizes neither
            // another file nor a later resume.
            self.mark_passed();
        }
        *answer = Some(result.clone());
        result
    }

    fn mark_passed(&self) {
        let Ok(_state) = self.store.lock_run_state(&self.run_id) else {
            return;
        };
        if let Ok(Some(mut record)) = self.store.get_run(&self.run_id) {
            if record.settings.check_uncommitted {
                record.settings.check_uncommitted = false;
                let _ = self.store.put_run(&record);
            }
        }
    }
}

/// Ask the worktree containing each file, not just the outer repository:
/// the latter only sees a gitlink or `?? nested/`. One batch per repository,
/// including when the target is above several worktrees. A `.git` file
/// (linked worktrees and submodules) counts just like a directory.
fn dirty_paths(
    target: &Path,
    files: Option<&[&str]>,
    is_ours: &dyn Fn(&str) -> bool,
    allow_ignored: bool,
) -> Result<BTreeSet<String>, GitError> {
    let Some(files) = files else {
        return status(target, None, is_ours, false);
    };
    let mut roots = HashMap::new();
    let mut batches = HashMap::<&str, Vec<&str>>::new();
    for &file in files {
        let mut root = "";
        for (slash, _) in file.rmatch_indices('/') {
            let parent = &file[..slash];
            let nested = roots
                .entry(parent)
                .or_insert_with(|| target.join(parent).join(".git").try_exists());
            if *nested.as_ref().map_err(|_| GitError::Unknown)? {
                root = &file[..=slash];
                break;
            }
        }
        batches.entry(root).or_default().push(&file[root.len()..]);
    }
    let mut dirty = BTreeSet::new();
    for (root, paths) in batches {
        for path in status(
            &target.join(root),
            Some(&paths),
            &|path| is_ours(&format!("{root}{path}")),
            allow_ignored,
        )? {
            dirty.insert(format!("{root}{path}"));
        }
    }
    Ok(dirty)
}

fn status(
    target: &Path,
    files: Option<&[&str]>,
    is_ours: &dyn Fn(&str) -> bool,
    allow_ignored: bool,
) -> Result<BTreeSet<String>, GitError> {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(target)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .map_err(|_| GitError::Unknown)
    };
    let info = git(&["rev-parse", "--is-inside-work-tree", "--show-prefix"])?;
    if !info.status.success() {
        return Err(GitError::NotARepository);
    }
    let info = std::str::from_utf8(&info.stdout).map_err(|_| GitError::Unknown)?;
    let prefix = info
        .strip_prefix("true\n")
        .and_then(|s| s.strip_suffix('\n'))
        .ok_or(GitError::Unknown)?;
    // Limit small steps to their literal pathspecs. For a large batch a
    // full scan avoids both argv limits and Git's per-entry pathspec cost.
    let scope = files
        .filter(|files| files.len() <= 32 && files.iter().map(|f| f.len()).sum::<usize>() <= 8192);
    let scoped = |args: &[&str]| {
        let Some(paths) = scope else { return git(args) };
        let mut command = vec!["--literal-pathspecs"];
        command.extend_from_slice(args);
        command.push("--");
        command.extend_from_slice(paths);
        git(&command)
    };
    let status_args = [
        "status",
        "--porcelain",
        "-z",
        "--untracked-files=all",
        "--ignore-submodules=none",
    ];
    let out = scoped(&status_args)?;
    if !out.status.success() {
        return Err(GitError::Unknown);
    }
    let dirty = changed_paths(&out.stdout, prefix);
    let Some(files) = files else { return Ok(dirty) };

    // Silence from status is not evidence of a clean file: ignored files,
    // assume-unchanged and skip-worktree entries can all be invisible. For
    // existing files require an exact, ordinary index entry as well. `-v`
    // lowercases assume-unchanged entries; skip-worktree has tag `S`.
    let index = scoped(&["ls-files", "-v", "-z"])?;
    if !index.status.success() {
        return Err(GitError::Unknown);
    }
    let mut unchecked: HashSet<&str> = files.iter().copied().collect();
    for entry in index.stdout.split(|b| *b == 0) {
        if let Some(name) = entry
            .strip_prefix(b"H ")
            .and_then(|p| std::str::from_utf8(p).ok())
        {
            unchecked.remove(name);
        }
    }
    let mut touched = BTreeSet::new();
    let mut unknown = Vec::new();
    for &file in files {
        if dirty.contains(file)
            || file
                .match_indices('/')
                .any(|(slash, _)| dirty.contains(&file[..slash]))
        {
            touched.insert(file.to_owned());
        } else if unchecked.contains(file)
            && target
                .join(file)
                .try_exists()
                .map_err(|_| GitError::Unknown)?
        {
            unknown.push(file);
            touched.insert(file.to_owned());
        }
    }
    // 2.2.1 allowed regenerating ignored files on an otherwise clean tree.
    // Require Git to identify them explicitly: absence from status alone
    // could also mean a hidden tracked change or an uninspected repository.
    // Never extend the exception to a resume: we no longer have hashes
    // for generated outputs which may have been edited in the meantime.
    if allow_ignored && !unknown.is_empty() {
        let out = if scope.is_some() {
            let all = git(&status_args)?;
            if !all.status.success() {
                return Err(GitError::Unknown);
            }
            all
        } else {
            out
        };
        // Even our own change to an ignore rule could have hidden a
        // previously untracked file. Check the whole tree, including
        // ignore files higher up than the target.
        for path in changed_paths(&out.stdout, "") {
            if Path::new(&path).ends_with(".gitignore")
                || !path.strip_prefix(prefix).is_some_and(is_ours)
            {
                return Ok(touched);
            }
        }
        for batch in unknown.chunks(64) {
            let mut args = vec![
                "--literal-pathspecs",
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
            ];
            args.extend_from_slice(batch);
            let ignored = git(&args)?;
            if !ignored.status.success() {
                return Err(GitError::Unknown);
            }
            for entry in ignored.stdout.split(|b| *b == 0) {
                if let Ok(name) = std::str::from_utf8(entry) {
                    touched.remove(name);
                }
            }
        }
    }
    Ok(touched)
}

/// The paths in `git status --porcelain -z` output, from the directory
/// `prefix` names (`"packages/app/"`; `""` for the root). A rename lists
/// both names.
fn changed_paths(porcelain: &[u8], prefix: &str) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    let mut entries = porcelain.split(|byte| *byte == 0);
    while let Some(entry) = entries.next() {
        if entry.len() < 4 {
            continue;
        }
        let status = &entry[..2];
        let mut names = vec![String::from_utf8_lossy(&entry[3..]).to_string()];
        // `R  new\0old\0`: the old name follows.
        if status.contains(&b'R') || status.contains(&b'C') {
            if let Some(old) = entries.next() {
                names.push(String::from_utf8_lossy(old).to_string());
            }
        }
        for name in names {
            if let Some(relative) = name.strip_prefix(prefix) {
                paths.insert(relative.trim_end_matches('/').to_string());
            }
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porcelain_paths_are_from_the_target() {
        let out = b" M packages/app/src/a.ts\0?? packages/app/package-lock.json\0R  packages/app/new.ts\0packages/app/old.ts\0?? other/x.ts\0";
        let paths = changed_paths(out, "packages/app/");
        assert_eq!(
            paths.into_iter().collect::<Vec<_>>(),
            ["new.ts", "old.ts", "package-lock.json", "src/a.ts"]
        );
    }
}
