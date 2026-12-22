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

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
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
    answer: Mutex<Option<Result<(), String>>>,
    /// Only the exact contents we committed are ours. Never learn these by
    /// rereading disk after writing: an editor could have saved by then.
    written: Mutex<HashMap<String, Option<[u8; 32]>>>,
}

/// The target's git state, as far as the check goes.
#[derive(Debug, PartialEq)]
enum TreeState {
    Clean,
    Dirty,
    NotARepository,
    Unknown,
}

#[derive(Debug)]
struct Tree {
    state: TreeState,
    /// Changed and untracked files, relative to the target.
    dirty: BTreeSet<String>,
}

impl WriteGate {
    pub(crate) fn new(target: &Path, run_id: &str, store: Arc<dyn RunStore>) -> Self {
        Self {
            target: target.to_path_buf(),
            run_id: run_id.to_string(),
            store,
            answer: Mutex::new(None),
            written: Mutex::default(),
        }
    }

    /// Called under the commit lock after a successful disk commit. Moves
    /// can form chains or cycles, so destinations win over removals.
    pub(crate) fn record(&self, planned: &[PlannedChange]) {
        let mut written = self.written.lock().unwrap_or_else(|e| e.into_inner());
        for plan in planned {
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

    fn is_ours(&self, file: &str) -> bool {
        let written = self.written.lock().unwrap_or_else(|e| e.into_inner());
        let Some(expected) = written.get(file) else {
            return false;
        };
        match std::fs::read(self.target.join(file)) {
            Ok(bytes) => *expected == Some(Sha256::digest(bytes).into()),
            Err(e) => expected.is_none() && e.kind() == std::io::ErrorKind::NotFound,
        }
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
        let path = self.target.display().to_string();
        let result = match tree_state(&self.target) {
            None
            | Some(Tree {
                state: TreeState::Clean,
                ..
            }) => return Ok(()),
            Some(Tree {
                state: TreeState::Unknown,
                ..
            }) => Err(format!(
                "Could not determine Git status for '{path}', and this step would change it; nothing was written. Fix the Git error or use --allow-dirty to proceed anyway."
            )),
            Some(mut tree) => {
                let not_a_repository = tree.state == TreeState::NotARepository;
                if files.is_none() && !not_a_repository {
                    tree.dirty.retain(|file| !self.is_ours(file));
                    if tree.dirty.is_empty() {
                        return Ok(());
                    }
                }
                // Only the step's own files: changes elsewhere are left as
                // they are. Not remembered, since a later step may write
                // one of them.
                let touched: Vec<&str> = match files {
                    Some(files) if !not_a_repository => files
                        .iter()
                        .copied()
                        .filter(|file| tree.dirty.contains(*file) && !self.is_ours(file))
                        .collect(),
                    _ => Vec::new(),
                };
                if files.is_some() && !not_a_repository && touched.is_empty() {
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
                let named = |files: Vec<&str>| {
                    const SHOWN: usize = 5;
                    let mut text = files
                        .iter()
                        .take(SHOWN)
                        .copied()
                        .collect::<Vec<_>>()
                        .join(", ");
                    if files.len() > SHOWN {
                        text.push_str(&format!(" and {} more", files.len() - SHOWN));
                    }
                    text
                };
                match interaction.ask(&ask, &approval) {
                    Decision::Approved => Ok(()),
                    Decision::Denied | Decision::Deferred if not_a_repository => Err(format!(
                        "The target path '{path}' is not tracked by Git, and this step would change it; nothing was written. Use --allow-dirty to proceed anyway."
                    )),
                    Decision::Denied | Decision::Deferred if !touched.is_empty() => Err(format!(
                        "You have uncommitted changes in {path} to files this step would change ({}); nothing was written. Commit or stash them, or use --allow-dirty to proceed anyway.",
                        named(touched)
                    )),
                    Decision::Denied | Decision::Deferred => Err(format!(
                        "You have uncommitted changes in {path} ({}), and this step may change any file there; nothing was written. Commit or stash them, or use --allow-dirty to proceed anyway.",
                        named(tree.dirty.iter().map(String::as_str).collect())
                    )),
                }
            }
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

/// `None` when git is not installed: there is nothing to check with.
fn tree_state(target: &Path) -> Option<Tree> {
    let git = |args: &[&str]| Command::new("git").args(args).current_dir(target).output();
    if Command::new("git").arg("--version").output().is_err() {
        return None;
    }
    let inside = git(&["rev-parse", "--is-inside-work-tree"])
        .ok()
        .filter(|out| {
            out.status.success()
                && String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .eq_ignore_ascii_case("true")
        });
    if inside.is_none() {
        return Some(Tree {
            state: TreeState::NotARepository,
            dirty: BTreeSet::new(),
        });
    }
    let dirty = |state| Tree {
        state,
        dirty: BTreeSet::new(),
    };
    let Some(out) = git(&["status", "--porcelain", "-z", "--untracked-files=all"])
        .ok()
        .filter(|out| out.status.success())
    else {
        return Some(dirty(TreeState::Unknown));
    };
    if out.stdout.is_empty() {
        return Some(dirty(TreeState::Clean));
    }
    // Paths are from the repository's root; the step's are from the target.
    let Some(prefix) = git(&["rev-parse", "--show-prefix"])
        .ok()
        .filter(|out| out.status.success())
    else {
        return Some(dirty(TreeState::Unknown));
    };
    // Keep whitespace in directory names; Git only adds a line terminator.
    let prefix = String::from_utf8_lossy(&prefix.stdout);
    let prefix = prefix
        .strip_suffix("\r\n")
        .or_else(|| prefix.strip_suffix('\n'))
        .unwrap_or(&prefix);
    Some(Tree {
        state: TreeState::Dirty,
        dirty: changed_paths(&out.stdout, prefix),
    })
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
                paths.insert(relative.to_string());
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
