//! Applying file changes: every task that edits files plans its changes,
//! then commits them here in one go, after conflict checks. Diffs and
//! counters go to the run summary.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use butterflow_core::diff::{generate_unified_diff, DiffConfig, DiffMetadata, FileDiff};
use serde_json::{json, Value};

use super::{parallel_map, TaskContext};
use crate::write_gate::executable_bits;

/// What this batch actually installed: relative path, bytes and executable
/// bits, or `None` for a removed entry.
pub(crate) type AppliedWrites<'a> = HashMap<&'a str, Option<(&'a [u8], u8)>>;

/// What happens to one file.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Change {
    /// The file stays where it is, with this text.
    Edit(String),
    Create(String),
    /// The file moves to `to` (relative to the target), with these bytes:
    /// its new text, or a file that is not text as it was.
    Move {
        to: String,
        bytes: Vec<u8>,
    },
    Delete,
}

/// Changes steps planned and have not committed yet, by step position (see
/// `RunContext::staged`).
#[derive(Debug, Default)]
pub(crate) struct Staged(std::sync::Mutex<HashMap<u64, Vec<PlannedChange>>>);

impl Staged {
    /// Keep `planned` for the step at `position`, in place of what it had.
    pub fn put(&self, position: u64, planned: Vec<PlannedChange>) {
        self.lock().insert(position, planned);
    }

    /// What the step at `position` staged, taken: `None` when it staged
    /// nothing, or it was taken or discarded.
    pub fn take(&self, position: u64) -> Option<Vec<PlannedChange>> {
        self.lock().remove(&position)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Vec<PlannedChange>>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PlannedChange {
    /// Relative to the target, with `/` separators.
    pub path: String,
    /// The file's bytes when the task read it: text, except for a file
    /// that is deleted, moved as it is, or replaced, which may be any bytes.
    pub original: Vec<u8>,
    pub change: Change,
}

impl PlannedChange {
    pub fn create(path: String, text: String) -> Self {
        Self {
            path,
            original: Vec::new(),
            change: Change::Create(text),
        }
    }

    pub fn edit(path: String, original: String, text: String) -> Self {
        Self {
            path,
            original: original.into_bytes(),
            change: Change::Edit(text),
        }
    }

    /// The file with `text`, at `to` when that is another path.
    pub fn moved(path: String, original: String, text: String, to: Option<String>) -> Self {
        let change = match to.filter(|to| *to != path) {
            Some(to) => Change::Move {
                to,
                bytes: text.into_bytes(),
            },
            None => Change::Edit(text),
        };
        Self {
            path,
            original: original.into_bytes(),
            change,
        }
    }
}

/// `path` relative to `target`, with `/` separators; `None` if outside it.
pub(crate) fn relative(target: &Path, path: &Path) -> Option<String> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        target.join(path)
    };
    let target = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let path = fs::canonicalize(&path)
        .or_else(|_| {
            // A rename target does not exist yet: canonicalize its parent.
            let parent = path.parent().map(fs::canonicalize).transpose()?;
            Ok::<_, std::io::Error>(match (parent, path.file_name()) {
                (Some(parent), Some(name)) => parent.join(name),
                _ => path.clone(),
            })
        })
        .unwrap_or(path);
    path.strip_prefix(&target)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
}

/// `relative` (with `/` separators) under `target`, joined part by part so
/// the separators are the platform's: on Windows, a `\\?\` target does not
/// take `/`.
pub(crate) fn under(target: &Path, relative: &str) -> PathBuf {
    relative
        .split('/')
        .filter(|part| !part.is_empty())
        .fold(target.to_path_buf(), |path, part| path.join(part))
}

/// A relative path in one spelling: `/` separators, no `.` parts. `None`
/// when it is empty, absolute, or climbs out with `..`.
pub(crate) fn normalize(path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    let mut parts = Vec::new();
    for component in Path::new(&path).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Check existing path components, including the last one if it exists.
/// A dangling symlink is not a missing component that we may create.
fn check_containment(target: &Path, path: &str) -> Result<(), String> {
    let mut prefix = target.to_path_buf();
    for component in Path::new(path).components() {
        prefix.push(component);
        if !prefix.starts_with(target) {
            return Err(format!(
                "refusing to change '{path}': the path must stay inside the target"
            ));
        }
        match fs::symlink_metadata(&prefix) {
            Ok(metadata) => {
                // A link inside the target can alias a different dirty file
                // just as easily as a link pointing outside it can.
                let linked = metadata.is_symlink();
                #[cfg(windows)]
                let linked = linked || {
                    use std::os::windows::fs::MetadataExt;
                    metadata.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
                };
                if linked {
                    return Err(format!(
                        "refusing to change '{path}': the path must stay inside the target and not traverse symbolic links"
                    ));
                }
                #[cfg(unix)]
                if metadata.is_file() && std::os::unix::fs::MetadataExt::nlink(&metadata) > 1 {
                    return Err(format!("refusing to change hard-linked file '{path}'"));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) => return Err(format!("cannot inspect '{}': {e}", prefix.display())),
        }
    }
    Ok(())
}

/// Check the plan, then apply it: to disk, or in a dry run to the run's
/// overlay, which later steps read. Returns `{ written, renamed, deleted }`.
///
/// Nothing is applied when a path leaves the target, two changes collide, a
/// file changed on disk since the task read it (another step edited it), or
/// the run was canceled. A write that fails part-way is rolled back.
pub(crate) fn commit(
    task: &TaskContext<'_>,
    planned: &[PlannedChange],
    dry_run: bool,
) -> Result<Value, String> {
    let run = task.run;
    let target = &run.target;
    let planned = normalized(planned)?;

    // One commit at a time: the checks below must still hold when we write.
    let _guard = run
        .commit_lock
        .lock()
        .map_err(|_| "commit lock poisoned".to_string())?;
    if task.canceled() {
        return Err("canceled".to_string());
    }
    let root = if !planned.is_empty() {
        let root = fs::canonicalize(target)
            .map_err(|e| format!("cannot resolve target '{}': {e}", target.display()))?;
        for plan in &planned {
            check_containment(&root, &plan.path)?;
            if let Change::Move { to, .. } = &plan.change {
                check_containment(&root, to)?;
            }
        }
        root
    } else {
        target.to_path_buf()
    };
    let overlay = run.overlay.as_deref();
    let exists = |path: &str| match overlay {
        Some(overlay) => overlay.exists(path),
        None => target.join(path).exists(),
    };
    check_case_conflicts(&planned, &|dir| files_in(target, overlay, dir))?;
    check_conflicts(target, &planned, &exists)?;
    if let Some(overlay) = overlay {
        let destinations: Vec<&str> = planned
            .iter()
            .filter_map(|plan| match &plan.change {
                Change::Move { to, .. } => Some(to.as_str()),
                Change::Create(_) => Some(plan.path.as_str()),
                _ => None,
            })
            .collect();
        overlay.check_destinations(&destinations)?;
    }
    // A file created by the step (`createFile`) started empty and does not
    // exist yet: unchanged too.
    let unchanged = parallel_map(&planned, |plan| match overlay {
        _ if matches!(plan.change, Change::Create(_)) => !exists(&plan.path),
        Some(overlay) => match overlay.read_bytes(&plan.path, &target.join(&plan.path)) {
            Ok(now) => now == plan.original,
            Err(_) => plan.original.is_empty() && !overlay.exists(&plan.path),
        },
        None => match fs::read(target.join(&plan.path)) {
            Ok(on_disk) => on_disk == plan.original,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound && plan.original.is_empty(),
        },
    });
    if let Some((plan, _)) = planned.iter().zip(unchanged).find(|(_, same)| !same) {
        // In a dry run the disk is never written: what changed is the
        // overlay, by another step (or another callback of this one).
        if let Some(other) = overlay.and_then(|overlay| overlay.writer(&plan.path)) {
            return Err(overlay_conflict(
                &plan.path,
                (task.position, &task.label),
                (other.0, &other.1),
            ));
        }
        return Err(format!(
            "'{}' changed on disk while this step ran (another step or command edited it); nothing was written",
            plan.path
        ));
    }

    match overlay {
        Some(overlay) => overlay.apply(&planned, task.position, &task.label),
        None if !dry_run => {
            if !planned.is_empty() {
                let files: Vec<&str> = planned
                    .iter()
                    .flat_map(|plan| match &plan.change {
                        Change::Move { to, .. } => vec![plan.path.as_str(), to.as_str()],
                        _ => vec![plan.path.as_str()],
                    })
                    .collect();
                run.before_write(Some(&files))?;
                if fs::canonicalize(target).as_ref().ok() != Some(&root) {
                    return Err(
                        "the target changed while this step ran; nothing was written".into(),
                    );
                }
            }
            if let Some(gate) = &run.write_gate {
                gate.commit(&planned, || apply(&root, &planned))?;
            } else {
                apply(&root, &planned)?;
            }
        }
        None => {}
    }

    let mut written = Vec::new();
    let mut renamed = Vec::new();
    let mut deleted = Vec::new();
    // (path, before, after, the path it was moved from) of each file whose
    // text changed, for the diffs.
    let mut diffs: Vec<(&str, &str, &str, Option<&str>)> = Vec::new();
    for plan in &planned {
        // Only a deleted file may be other than text; it has no diff.
        let original = std::str::from_utf8(&plan.original).ok();
        match &plan.change {
            Change::Delete => {
                deleted.push(plan.path.clone());
                if let Some(original) = original {
                    diffs.push((&plan.path, original, "", None));
                }
            }
            Change::Move { to, bytes } => {
                renamed.push(json!({ "from": plan.path, "to": to }));
                // Even a move without an edit: a later step's diff of `to`
                // shows what `plan.path` held.
                run.services.summary.note_move(&plan.path, to);
                // A file that is not text only moves as it is: no diff.
                if *bytes != plan.original {
                    written.push(to.clone());
                    if let Ok(text) = std::str::from_utf8(bytes) {
                        diffs.push((to, original.unwrap_or_default(), text, Some(&plan.path)));
                    }
                }
            }
            Change::Edit(text) if text.as_bytes() != plan.original => {
                written.push(plan.path.clone());
                diffs.push((&plan.path, original.unwrap_or_default(), text, None));
            }
            Change::Create(text) => {
                written.push(plan.path.clone());
                diffs.push((&plan.path, "", text, None));
            }
            Change::Edit(_) => {}
        }
    }
    let summary = &run.services.summary;
    // A real run reports each file as it changes; a dry run reports what it
    // would have changed when it ends.
    let report = overlay.is_none() && !dry_run;
    for diff in parallel_map(&diffs, |(path, before, after, moved_from)| {
        let mut diff = task.diff(path, before, after);
        // Moving `.env` to `config.txt` shows `.env`'s lines too: the
        // shared report withholds the diff if either path may hold secrets,
        // here or in any later step.
        diff.sensitive |= moved_from.is_some_and(butterflow_core::report::is_sensitive_share_path)
            || run.services.summary.holds_moved_secrets(path);
        diff
    }) {
        if report {
            let (text, diff_omitted) = if diff.diff_text.len() <= crate::events::STEP_DIFF_LIMIT {
                (diff.diff_text.clone(), None)
            } else {
                (
                    String::new(),
                    Some(crate::events::Omitted {
                        bytes: diff.diff_text.len(),
                        limit: crate::events::STEP_DIFF_LIMIT,
                    }),
                )
            };
            run.events.emit(crate::events::Event::StepDiff {
                at: task.at(),
                path: diff.path.clone(),
                diff: text,
                additions: diff.additions,
                deletions: diff.deletions,
                diff_omitted,
            });
        }
        // Sensitivity is decided on the actual path. Report redaction
        // happens once the report can use secrets learned in any step.
        let mut diff = diff;
        diff.sensitive |= butterflow_core::report::is_sensitive_share_path(&diff.path);
        summary.add_diff(diff, std::sync::Arc::clone(&run.redactor));
    }
    summary.add_modified(written.len() + renamed.len() + deleted.len());
    Ok(json!({ "written": written, "renamed": renamed, "deleted": deleted }))
}

/// A dry-run commit whose file another step changed in the run's overlay
/// after this step read it. The disk was not touched. Steps are told apart
/// by position (labels repeat: one `step("Format", ...)` per package), and
/// named by label, with the position when the two labels are the same.
fn overlay_conflict(path: &str, step: (u64, &str), other: (u64, &str)) -> String {
    let (position, label) = step;
    let (other_position, other_label) = other;
    if other_position == position {
        return format!(
            "conflicting edits to '{path}' in the dry-run overlay: a callback of step '{label}' \
             read it, then another callback of that step changed it before the first committed \
             (the files on disk were not touched); nothing was written"
        );
    }
    let (this, that) = if other_label == label {
        (
            format!("step '{label}' (step {position})"),
            format!("step '{other_label}' (step {other_position})"),
        )
    } else {
        (format!("step '{label}'"), format!("step '{other_label}'"))
    };
    format!(
        "conflicting edits to '{path}' in the dry-run overlay: {this} read it, then {that} \
         changed it before {this} committed (the files on disk were not touched; the two steps \
         ran at the same time: make one depend on the other); nothing was written"
    )
}

/// The plan with every path in one spelling, refusing paths outside the
/// target and files planned twice.
fn normalized(planned: &[PlannedChange]) -> Result<Vec<PlannedChange>, String> {
    let outside =
        |path: &str| format!("refusing to change '{path}': the path must stay inside the target");
    let mut seen = HashSet::new();
    let mut result = Vec::with_capacity(planned.len());
    for plan in planned {
        let path = normalize(&plan.path).ok_or_else(|| outside(&plan.path))?;
        if !seen.insert(path.clone()) {
            return Err(format!(
                "conflicting changes: '{path}' is changed more than once in this step"
            ));
        }
        let change = match &plan.change {
            Change::Move { to, bytes } => {
                let to = normalize(to).ok_or_else(|| outside(to))?;
                if to != path {
                    Change::Move {
                        to,
                        bytes: bytes.clone(),
                    }
                } else if let Ok(text) = String::from_utf8(bytes.clone()) {
                    Change::Edit(text)
                } else {
                    // A file that is not text, moved onto itself: nothing
                    // changes.
                    continue;
                }
            }
            other => other.clone(),
        };
        result.push(PlannedChange {
            path,
            original: plan.original.clone(),
            change,
        });
    }
    Ok(result)
}

/// The files in `dir` (relative, `""` for the target) as they are now:
/// on disk, else in the dry-run overlay. Relative paths, `/`-separated.
fn files_in(target: &Path, overlay: Option<&super::overlay::Overlay>, dir: &str) -> Vec<String> {
    let join = |name: &str| {
        if dir.is_empty() {
            name.to_string()
        } else {
            format!("{dir}/{name}")
        }
    };
    let mut files: Vec<String> = fs::read_dir(under(target, dir))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| !kind.is_dir()))
        .filter_map(|entry| entry.file_name().to_str().map(join))
        .collect();
    if let Some(overlay) = overlay {
        files.extend(overlay.files_in(dir));
        files.retain(|path| overlay.exists(path));
    }
    files.sort();
    files.dedup();
    files
}

/// Paths that name one file on a case-insensitive file system (macOS and
/// Windows defaults) but two on Linux are refused on every OS, so a run
/// does the same everywhere: two files moved or created at paths that differ
/// only by letter case, or one moved or created at a path that differs only
/// by case from a file that stays. `files_in`: the files in a directory now
/// (see [`files_in`]).
fn check_case_conflicts(
    planned: &[PlannedChange],
    files_in: &dyn Fn(&str) -> Vec<String>,
) -> Result<(), String> {
    let vacated: HashSet<&str> = planned
        .iter()
        .filter(|p| matches!(p.change, Change::Delete | Change::Move { .. }))
        .map(|p| p.path.as_str())
        .collect();
    let destinations: Vec<&str> = planned
        .iter()
        .filter_map(|plan| match &plan.change {
            Change::Move { to, .. } => Some(to.as_str()),
            Change::Create(_) => Some(plan.path.as_str()),
            _ => None,
        })
        .collect();
    let mut folded: HashMap<String, &str> = HashMap::new();
    for to in &destinations {
        if let Some(other) = folded.insert(to.to_lowercase(), to) {
            if other != *to {
                return Err(format!(
                    "conflicting changes: '{other}' and '{to}' differ only by letter case, \
                     which is one file on macOS and Windows; nothing was written"
                ));
            }
        }
    }
    for to in &destinations {
        let dir = to.rsplit_once('/').map_or("", |(dir, _)| dir);
        let lower = to.to_lowercase();
        if let Some(existing) = files_in(dir).into_iter().find(|path| {
            path.to_lowercase() == lower && path != to && !vacated.contains(path.as_str())
        }) {
            return Err(format!(
                "conflicting changes: '{to}' differs only by letter case from '{existing}', \
                 which already exists (one file on macOS and Windows); nothing was written"
            ));
        }
    }
    Ok(())
}

/// Two files moved to one path, or a file moved onto one that stays.
/// `exists`: whether a path (relative) is a file now.
fn check_conflicts(
    target: &Path,
    planned: &[PlannedChange],
    exists: &dyn Fn(&str) -> bool,
) -> Result<(), String> {
    let vacated: HashSet<&str> = planned
        .iter()
        .filter(|p| matches!(p.change, Change::Delete | Change::Move { .. }))
        .map(|p| p.path.as_str())
        .collect();
    let planned_paths: HashSet<&str> = planned.iter().map(|p| p.path.as_str()).collect();
    let mut claimed: HashMap<&str, &str> = HashMap::new();
    for plan in planned {
        let Change::Move { to, .. } = &plan.change else {
            continue;
        };
        if let Some(other) = claimed.insert(to, plan.path.as_str()) {
            return Err(format!(
                "conflicting changes: '{other}' and '{}' are both renamed to '{to}'",
                plan.path
            ));
        }
        let stays_planned = planned_paths.contains(to.as_str()) && !vacated.contains(to.as_str());
        let stays_on_disk = !vacated.contains(to.as_str())
            && exists(to)
            && !same_file(&target.join(&plan.path), &target.join(to));
        if stays_planned || stays_on_disk {
            return Err(format!(
                "conflicting changes: '{}' is renamed to '{to}', which already exists",
                plan.path
            ));
        }
    }
    Ok(())
}

/// Whether two paths name one file: a rename that only changes letter case on
/// a case-insensitive file system.
fn same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (fs::metadata(a), fs::metadata(b)) {
            (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        match (fs::canonicalize(a), fs::canonicalize(b)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }
}

#[cfg(all(test, unix))]
mod containment_tests {
    use super::*;

    #[test]
    fn containment_checks_existing_ancestors_of_new_paths() {
        let target = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let root = target.path().canonicalize().unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("outside")).unwrap();
        std::os::unix::fs::symlink(root.join("missing"), root.join("dangling")).unwrap();
        assert!(check_containment(&root, "outside/new/file").is_err());
        assert!(check_containment(&root, "dangling").is_err());
        assert!(check_containment(&root, "new/file").is_ok());
    }
}

/// Taking back changes to files that are not text.
#[cfg(test)]
mod not_text_tests {
    use super::*;

    /// Bytes that are not UTF-8 text, as in an image.
    const BINARY: &[u8] = &[0x89, b'P', b'N', b'G', 0xff, 0xfe, 0x00, 0x01, b'\n', 0x80];

    /// A plan that fails at its last step: removing a file that is not
    /// there. Everything before it is taken back.
    fn failing_after(target: &Path, plan: PlannedChange) -> Result<(), String> {
        let gone = PlannedChange {
            path: "gone.txt".into(),
            original: b"x".to_vec(),
            change: Change::Delete,
        };
        assert!(!target.join("gone.txt").exists());
        apply(target, &[plan, gone]).map(|_| ())
    }

    #[test]
    fn undoing_a_delete_of_a_file_that_is_not_text_restores_its_bytes() {
        let target = tempfile::tempdir().unwrap();
        fs::write(target.path().join("a.bin"), BINARY).unwrap();
        let delete = PlannedChange {
            path: "a.bin".into(),
            original: BINARY.to_vec(),
            change: Change::Delete,
        };
        assert!(failing_after(target.path(), delete).is_err());
        assert_eq!(fs::read(target.path().join("a.bin")).unwrap(), BINARY);
    }

    #[test]
    fn undoing_a_move_of_a_file_that_is_not_text_puts_it_back() {
        let target = tempfile::tempdir().unwrap();
        fs::write(target.path().join("a.bin"), BINARY).unwrap();
        let moved = PlannedChange {
            path: "a.bin".into(),
            original: BINARY.to_vec(),
            change: Change::Move {
                to: "img/b.bin".into(),
                bytes: BINARY.to_vec(),
            },
        };
        assert!(failing_after(target.path(), moved.clone()).is_err());
        assert_eq!(fs::read(target.path().join("a.bin")).unwrap(), BINARY);
        assert!(!target.path().join("img/b.bin").exists());

        // And without the failure, it moves with its bytes.
        apply(target.path(), &[moved]).unwrap();
        assert!(!target.path().join("a.bin").exists());
        assert_eq!(fs::read(target.path().join("img/b.bin")).unwrap(), BINARY);
    }

    #[test]
    fn undoing_a_replacement_restores_the_old_bytes() {
        let target = tempfile::tempdir().unwrap();
        fs::write(target.path().join("a.bin"), BINARY).unwrap();
        let replaced = PlannedChange {
            path: "a.bin".into(),
            original: BINARY.to_vec(),
            change: Change::Edit("now text\n".into()),
        };
        assert!(failing_after(target.path(), replaced).is_err());
        assert_eq!(fs::read(target.path().join("a.bin")).unwrap(), BINARY);
    }
}

#[cfg(all(test, unix))]
mod partial_write_tests {
    use super::*;

    #[test]
    fn an_edit_keeps_the_inode_and_respects_write_permissions() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file");
        fs::write(&path, "before").unwrap();
        let original = path.metadata().unwrap();
        let edit = PlannedChange::edit("file".into(), "before".into(), "after".into());
        apply(dir.path(), &[edit]).unwrap();
        assert_eq!(path.metadata().unwrap().ino(), original.ino());
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
        if fs::OpenOptions::new().write(true).open(&path).is_err() {
            let edit = PlannedChange::edit("file".into(), "after".into(), "changed".into());
            assert!(apply(dir.path(), &[edit]).is_err());
            assert_eq!(fs::read(&path).unwrap(), b"after");
        }
    }

    #[test]
    fn a_write_that_fails_partway_is_rolled_back() {
        if std::env::var_os("PARTIAL_WRITE_CHILD").is_none() {
            // Run again in a process that cannot write past 1 KiB, with
            // SIGXFSZ ignored so the write fails (EFBIG) instead of killing it.
            // Its output is piped: the limit would also stop it writing to a
            // file it inherited.
            let child = std::process::Command::new("bash")
                .arg("-c")
                .arg(r#"ulimit -f 1; trap '' XFSZ; exec "$0" --exact tasks::changes::partial_write_tests::a_write_that_fails_partway_is_rolled_back --nocapture"#)
                .arg(std::env::current_exe().unwrap())
                .env("PARTIAL_WRITE_CHILD", "1")
                .output()
                .unwrap();
            assert!(
                child.status.success(),
                "{}{}",
                String::from_utf8_lossy(&child.stdout),
                String::from_utf8_lossy(&child.stderr)
            );
            return;
        }
        let target = tempfile::tempdir().unwrap();
        let original = "{\"a\": 1}\n";
        fs::write(target.path().join("config.json"), original).unwrap();
        let planned = [PlannedChange {
            path: "config.json".into(),
            original: original.into(),
            change: Change::Edit("x".repeat(64 * 1024)),
        }];

        assert!(apply(target.path(), &planned).is_err());
        let now = fs::read_to_string(target.path().join("config.json")).unwrap();
        assert_eq!(
            now,
            original,
            "left with {} bytes of the new text",
            now.len()
        );
    }
}

/// How to take one applied operation back.
enum Undo<'a> {
    /// Revert an entry only if it still contains what we installed.
    Entry {
        path: &'a str,
        before: Option<&'a [u8]>,
        after: Option<&'a [u8]>,
        permissions: Option<fs::Permissions>,
    },
    /// Rename back (a rename that only changed letter case).
    Rename { from: PathBuf, to: PathBuf },
}

/// Keep the inode (including ownership, ACLs, xattrs and open handles) on
/// Unix. Open without truncating and verify the *open file* is the single
/// regular entry we checked. Never reopen the path to write or roll back.
#[cfg(unix)]
fn change_existing(
    target: &Path,
    path: &str,
    before: &[u8],
    after: Option<&[u8]>,
    mode: Option<fs::Permissions>,
) -> Result<u8, String> {
    use std::io::{Read, Seek, Write};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let full = target.join(path);
    let io = |e: std::io::Error| format!("{}: {e}", full.display());
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(after.is_some())
        .open(&full)
        .map_err(io)?;
    let original = file.metadata().map_err(io)?;
    let changed = || format!("'{path}' changed on disk while this step ran");
    if !original.is_file() || original.len() != before.len() as u64 {
        return Err(changed());
    }
    let mut buffer = [0; 16384];
    for chunk in before.chunks(buffer.len()) {
        file.read_exact(&mut buffer[..chunk.len()]).map_err(io)?;
        if &buffer[..chunk.len()] != chunk {
            return Err(changed());
        }
    }
    check_containment(target, path)?;
    let entry = fs::symlink_metadata(&full).map_err(io)?;
    let opened = file.metadata().map_err(io)?;
    if opened.len() != original.len()
        || (opened.ctime(), opened.ctime_nsec()) != (original.ctime(), original.ctime_nsec())
        || opened.nlink() != 1
        || (entry.dev(), entry.ino()) != (opened.dev(), opened.ino())
    {
        return Err(changed());
    }
    let Some(after) = after else {
        return fs::remove_file(&full).map(|()| 0).map_err(io);
    };
    let write = |file: &mut fs::File, bytes: &[u8]| -> std::io::Result<()> {
        file.rewind()?;
        file.write_all(bytes)?;
        file.set_len(bytes.len() as u64)
    };
    if let Err(e) = write(&mut file, after).and_then(|_| {
        if let Some(mode) = mode
            .as_ref()
            .filter(|mode| opened.mode() & 0o777 != mode.mode() & 0o777)
        {
            file.set_permissions(mode.clone())?;
        }
        Ok(())
    }) {
        let _ = write(&mut file, before);
        return Err(io(e));
    }
    Ok(executable_bits(
        &mode.unwrap_or_else(|| opened.permissions()),
    ))
}

/// Never truncate a path. A new destination must still be absent at
/// installation. On platforms without a stable link-count check, replace
/// the directory entry itself instead of following a possible hard link.
fn replace_entry(
    target: &Path,
    path: &str,
    before: Option<&[u8]>,
    after: Option<&[u8]>,
    permissions: Option<fs::Permissions>,
) -> Result<u8, String> {
    use std::io::Write;
    let full = target.join(path);
    let io = |e: std::io::Error| format!("{}: {e}", full.display());
    check_containment(target, path)?;
    #[cfg(unix)]
    if let Some(before) = before {
        return change_existing(target, path, before, after, permissions);
    }
    let (staged, mode) = if let Some(bytes) = after {
        let parent = full
            .parent()
            .ok_or_else(|| format!("invalid path '{path}'"))?;
        fs::create_dir_all(parent).map_err(io)?;
        let mut builder = tempfile::Builder::new();
        builder.prefix(".codemod-");
        #[cfg(unix)]
        if permissions.is_none() {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o666));
        }
        let mut file = builder.tempfile_in(parent).map_err(io)?;
        file.write_all(bytes).map_err(io)?;
        let mode = if let Some(permissions) = permissions {
            let mode = executable_bits(&permissions);
            file.as_file().set_permissions(permissions).map_err(io)?;
            mode
        } else {
            #[cfg(unix)]
            {
                executable_bits(&file.as_file().metadata().map_err(io)?.permissions())
            }
            #[cfg(not(unix))]
            {
                0
            }
        };
        (Some(file), mode)
    } else {
        (None, 0)
    };
    check_containment(target, path)?;
    if let Some(expected) = before {
        if fs::read(&full).map_err(io)? != expected {
            return Err(format!("'{path}' changed on disk while this step ran"));
        }
    }
    match staged {
        Some(file) if before.is_none() => file.persist_noclobber(&full).map_err(|e| io(e.error))?,
        Some(file) => file.persist(&full).map_err(|e| io(e.error))?,
        None => return fs::remove_file(&full).map(|()| 0).map_err(io),
    };
    Ok(mode)
}

/// Write the plan to disk: new contents first, then the files that moved
/// away or were deleted. If anything fails, what was done is undone.
fn apply<'a>(target: &Path, planned: &'a [PlannedChange]) -> Result<AppliedWrites<'a>, String> {
    let mut undo = Vec::new();
    let result = apply_steps(target, planned, &mut undo);
    if result.is_err() {
        for step in undo.into_iter().rev() {
            // Best effort: the original error is the one to report.
            match step {
                Undo::Entry {
                    path,
                    before,
                    after,
                    permissions,
                } => {
                    let _ = replace_entry(target, path, after, before, permissions);
                }
                Undo::Rename { from, to } => {
                    let _ = fs::rename(from, to);
                }
            };
        }
    }
    result
}

fn apply_steps<'a>(
    target: &Path,
    planned: &'a [PlannedChange],
    undo: &mut Vec<Undo<'a>>,
) -> Result<AppliedWrites<'a>, String> {
    let mut writes = HashMap::new();
    let originals: HashMap<&str, &[u8]> = planned
        .iter()
        .map(|p| (p.path.as_str(), p.original.as_slice()))
        .collect();
    // Read every source mode before replacing any entry: the source of
    // one move may also be the destination of an earlier one.
    let mut moved_modes = HashMap::new();
    for plan in planned {
        if let Change::Move { to, .. } = &plan.change {
            moved_modes.insert(to.as_str(), permissions(&target.join(&plan.path))?);
        }
    }
    let mut rewritten: HashSet<&str> = HashSet::new();
    for plan in planned {
        let (to, bytes): (&str, &[u8]) = match &plan.change {
            Change::Edit(text) if text.as_bytes() == plan.original => continue,
            Change::Edit(text) | Change::Create(text) => (plan.path.as_str(), text.as_bytes()),
            Change::Move { to, bytes } => (to.as_str(), bytes),
            Change::Delete => continue,
        };
        let from = target.join(&plan.path);
        let full = target.join(to);
        let case_only = to != plan.path && same_file(&from, &full);
        if case_only {
            check_containment(target, &plan.path)?;
            check_containment(target, to)?;
            fs::rename(&from, &full).map_err(|e| format!("{}: {e}", from.display()))?;
            undo.push(Undo::Rename {
                from: full.clone(),
                to: from,
            });
            // The old spelling is gone with the rename; nothing to remove.
            rewritten.insert(plan.path.as_str());
            writes.insert(plan.path.as_str(), None);
        }
        // What the path held before: this file's own text after a case-only
        // rename, else the text of the planned file that is moving away.
        let before = if case_only {
            Some(plan.original.as_slice())
        } else if matches!(plan.change, Change::Create(_)) {
            None
        } else {
            originals.get(to).copied()
        };
        let permissions = before.map(|_| permissions(&full)).transpose()?;
        let mode = moved_modes.remove(to).or_else(|| permissions.clone());
        let mode = replace_entry(target, to, before, Some(bytes), mode)?;
        writes.insert(to, Some((bytes, mode)));
        undo.push(Undo::Entry {
            path: to,
            before,
            after: Some(bytes),
            permissions,
        });
        rewritten.insert(to);
    }
    for plan in planned {
        if matches!(plan.change, Change::Edit(_) | Change::Create(_))
            || rewritten.contains(plan.path.as_str())
        {
            continue;
        }
        let full = target.join(&plan.path);
        let permissions = permissions(&full)?;
        replace_entry(target, &plan.path, Some(&plan.original), None, None)?;
        writes.insert(plan.path.as_str(), None);
        undo.push(Undo::Entry {
            path: &plan.path,
            before: Some(&plan.original),
            after: None,
            permissions: Some(permissions),
        });
    }
    Ok(writes)
}

fn permissions(path: &Path) -> Result<fs::Permissions, String> {
    let permissions = fs::symlink_metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .permissions();
    // Never transfer setuid/setgid to a newly created file.
    #[cfg(unix)]
    let permissions = {
        use std::os::unix::fs::PermissionsExt;
        fs::Permissions::from_mode(permissions.mode() & 0o777)
    };
    Ok(permissions)
}

impl TaskContext<'_> {
    /// The diff of one file this task changed, for the run summary.
    fn diff(&self, path: &str, original: &str, text: &str) -> FileDiff {
        generate_unified_diff(
            Path::new(path),
            original,
            text,
            &DiffConfig {
                color: false,
                ..DiffConfig::default()
            },
            DiffMetadata {
                step_id: Some(self.position.to_string()),
                step_name: Some(self.label.clone()),
                ..DiffMetadata::default()
            },
        )
    }
}

/// Files a step's isolate changed with `jssgTransform`, as a plan for
/// [`commit`], refusing paths outside the target.
pub(crate) fn plan(
    task: &TaskContext<'_>,
    changes: &[butterflow_core::jssg_runner::JssgFileChange],
) -> Result<Vec<PlannedChange>, String> {
    let target = &task.run.target;
    // Changed files are kept under their canonical paths, so under the
    // canonical target they need no lookup of their own. Rename targets may
    // not be canonical (`..`, symbolic links) and are looked up in full.
    let root = fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
    let canonical = |path: &Path| {
        let inside = path.strip_prefix(&root).ok()?;
        inside
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
            .then(|| inside.to_string_lossy().replace('\\', "/"))
            .filter(|inside| !inside.is_empty())
    };
    let mut planned = Vec::new();
    for change in changes {
        let path = canonical(&change.path)
            .or_else(|| relative(target, &change.path))
            .ok_or_else(|| {
                format!(
                    "the step changed '{}', outside the target",
                    change.path.display()
                )
            })?;
        let rename_to = change
            .rename_to
            .as_ref()
            .map(|to| {
                relative(target, to).ok_or_else(|| {
                    format!(
                        "the step renamed '{path}' to '{}', outside the target",
                        to.display()
                    )
                })
            })
            .transpose()?;
        planned.push(match &change.original {
            Some(original) if change.deleted => PlannedChange {
                path,
                original: original.clone().into_bytes(),
                change: Change::Delete,
            },
            Some(original) => {
                PlannedChange::moved(path, original.clone(), change.content.clone(), rename_to)
            }
            None => PlannedChange::create(rename_to.unwrap_or(path), change.content.clone()),
        });
    }
    Ok(planned)
}
