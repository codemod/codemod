//! The end of a step that changes files from several callbacks: what each
//! callback committed (`commitChanges()` from `codemod/workflow`, and its own file's
//! `write`, `rename` and `delete`) merged into one change per file.
//!
//! Callbacks saw the files as the step started, and their edits are on that
//! text, so they merge in one strict splice per file, in the order of the
//! callbacks' files: identical edits count once, insertions at one point are
//! all kept, and the same file created with the same text counts once. A
//! whole-file `write` is an edit of the whole file. Anything else that
//! collides fails both callbacks, naming the file, the range and every
//! other callback it collides with; each change is checked against every
//! other, so the outcome doesn't depend on file order. The merge then runs
//! again without them, so the others' changes are kept.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use codemod_sandbox::commit::{apply_resolved, Committed, Resolved};
use sha2::{Digest, Sha256};

use super::changes::{Change, PlannedChange};
use super::TaskContext;

/// What one callback (or a batch of them, or a step or reducer) committed.
pub(crate) struct Unit {
    /// Who it is, for the other side's message: "the callback for src/a.ts".
    pub label: String,
    /// `commitChanges()` calls, separate from `write`, `rename` and `delete`.
    pub changes: Vec<Committed>,
    pub own_changes: Vec<Committed>,
}

/// One change per file, and the units that failed, with why.
#[derive(Debug, Default)]
pub(crate) struct Merged {
    pub planned: Vec<PlannedChange>,
    pub failed: BTreeMap<usize, String>,
}

/// A file's bytes as the step started, by its path from the target: a
/// `NotFound` error when there is no file.
pub(crate) type Base<'a> = dyn Fn(&str) -> std::io::Result<Vec<u8>> + 'a;

/// Merge `units`. `base` gives a file's bytes as the step started.
pub(crate) fn merge(units: &[Unit], base: &Base<'_>) -> Merged {
    merge_linked(units, base, &Links::default())
}

/// What else decides which units fail, besides their changes.
#[derive(Debug, Default)]
pub(crate) struct Links {
    /// Units that failed before the merge, with why.
    pub failed: BTreeMap<usize, String>,
    /// Units that are kept together or not at all: when one of a group
    /// fails, so do the others.
    pub together: Vec<Vec<usize>>,
    /// Why those others fail.
    pub because: &'static str,
}

/// [`merge`], with units that `links` fails too.
pub(crate) fn merge_linked(units: &[Unit], base: &Base<'_>, links: &Links) -> Merged {
    let mut merged = Merged {
        failed: links.failed.clone(),
        ..Merged::default()
    };
    loop {
        for group in &links.together {
            if group.iter().any(|unit| merged.failed.contains_key(unit)) {
                for &unit in group {
                    merged
                        .failed
                        .entry(unit)
                        .or_insert_with(|| links.because.to_string());
                }
            }
        }
        let alive = |unit: usize| !merged.failed.contains_key(&unit);
        match attempt(units, &alive, base) {
            Ok(planned) => {
                merged.planned = planned;
                return merged;
            }
            Err(clashes) => {
                for (unit, message) in clashes {
                    merged.failed.entry(unit).or_insert(message);
                }
            }
        }
    }
}

/// What one unit committed, alone (a function step's): its changes, or why
/// they don't go together.
pub(crate) fn alone(
    label: &str,
    changes: Vec<Committed>,
    base: &Base<'_>,
) -> Result<Vec<PlannedChange>, String> {
    let units = [Unit {
        label: label.to_string(),
        changes,
        own_changes: Vec::new(),
    }];
    let merged = merge(&units, base);
    match merged.failed.into_values().next() {
        Some(error) => Err(error),
        None => Ok(merged.planned),
    }
}

/// A file's bytes as the step started (in a dry run, as earlier steps left
/// it), by its path from the target. A file that is there but can't be read
/// is an error, not a missing file.
pub(crate) fn step_start<'a>(
    task: &'a TaskContext<'_>,
) -> impl Fn(&str) -> std::io::Result<Vec<u8>> + 'a {
    move |path| {
        let file = path
            .split('/')
            .fold(task.run.target.clone(), |file, part| file.join(part));
        match task.run.overlay.as_deref() {
            Some(overlay) => overlay.read_bytes(path, &file),
            None => std::fs::read(&file),
        }
    }
}

/// The edits of whole-file changes as one unit's: the callback's own file
/// after `write`, `rename` and `delete`.
pub(crate) fn own_file(plan: PlannedChange) -> Vec<Committed> {
    let whole = |path: &str, original: &[u8], text: String| Committed::Edits {
        path: path.to_string(),
        base_hash: Sha256::digest(original).into(),
        edits: vec![Resolved {
            start: 0,
            end: original.len(),
            text,
            origins: Vec::new(),
        }],
        // `file.write` checked it already, unless told not to.
        check: false,
        whole_file_write: true,
    };
    match plan.change {
        Change::Edit(text) => vec![whole(&plan.path, &plan.original, text)],
        Change::Move { to, bytes } => {
            let mut changes = vec![Committed::Move {
                base_hash: Some(Sha256::digest(&plan.original).into()),
                from: plan.path.clone(),
                to,
            }];
            if bytes != plan.original {
                // Only text is edited: `write` takes a string.
                let text = String::from_utf8(bytes)
                    .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
                changes.push(whole(&plan.path, &plan.original, text));
            }
            changes
        }
        Change::Delete => vec![Committed::Delete {
            base_hash: Some(Sha256::digest(&plan.original).into()),
            path: plan.path,
        }],
        Change::Create(text) => vec![Committed::Create {
            path: plan.path,
            text,
        }],
    }
}

/// An edit and who made it.
struct Placed<'a> {
    unit: usize,
    edit: &'a Resolved,
    check: bool,
    whole_file_write: bool,
}

#[derive(Default)]
struct File<'a> {
    sources: Vec<(usize, Option<&'a [u8; 32]>)>,
    edits: Vec<Placed<'a>>,
    creates: Vec<(usize, &'a str)>,
    moves: Vec<(usize, &'a str)>,
    deletes: Vec<usize>,
}

type Clashes = Vec<(usize, String)>;

fn attempt(
    units: &[Unit],
    alive: &dyn Fn(usize) -> bool,
    base: &Base<'_>,
) -> Result<Vec<PlannedChange>, Clashes> {
    let mut files: BTreeMap<&str, File<'_>> = BTreeMap::new();
    let mut order: Vec<&str> = Vec::new();
    for (unit, value) in units.iter().enumerate().filter(|(u, _)| alive(*u)) {
        for change in value.changes.iter().chain(&value.own_changes) {
            let path = change.path();
            if !files.contains_key(path) {
                order.push(path);
            }
            let file = files.entry(path).or_default();
            match change {
                Committed::Edits {
                    edits,
                    base_hash,
                    check,
                    whole_file_write,
                    ..
                } => {
                    file.sources.push((unit, Some(base_hash)));
                    file.edits.extend(edits.iter().map(|edit| Placed {
                        unit,
                        edit,
                        check: *check,
                        whole_file_write: *whole_file_write,
                    }));
                }
                Committed::Create { text, .. } => file.creates.push((unit, text)),
                Committed::Move { to, base_hash, .. } => {
                    file.sources.push((unit, base_hash.as_ref()));
                    file.moves.push((unit, to));
                }
                Committed::Delete { base_hash, .. } => {
                    file.sources.push((unit, base_hash.as_ref()));
                    file.deletes.push(unit);
                }
            }
        }
    }

    // Every pair of changes that can't both land, by unit; each unit
    // then fails naming everyone it clashed with. Checking each change
    // against only the first or last one kept let a third callback through
    // that clashed with a failed one, so the result hung on file order.
    let found: RefCell<BTreeMap<usize, Vec<String>>> = RefCell::default();
    let clash = |a: usize, b: usize, path: &str, what: &str| {
        let pairs: Vec<(usize, String)> = if a == b {
            vec![(a, format!("{path}: {what} by this callback itself"))]
        } else {
            vec![
                (a, format!("{path}: {what}, with {}", units[b].label)),
                (b, format!("{path}: {what}, with {}", units[a].label)),
            ]
        };
        let mut found = found.borrow_mut();
        for (unit, message) in pairs {
            let messages = found.entry(unit).or_default();
            if !messages.contains(&message) {
                messages.push(message);
            }
        }
    };
    let mut broken = Clashes::new();

    // Where files move to, to catch two files moving to one place.
    let mut destinations: BTreeMap<&str, Vec<(usize, &str)>> = BTreeMap::new();
    for path in &order {
        for &(unit, to) in &files[path].moves {
            destinations.entry(to).or_default().push((unit, path));
        }
    }
    for (to, movers) in &destinations {
        for (n, &(a, from)) in movers.iter().enumerate() {
            for &(b, other) in &movers[n + 1..] {
                if from != other {
                    clash(a, b, to, "two files move to this path");
                }
            }
            if let Some(file) = files.get(to) {
                for &(creator, _) in &file.creates {
                    clash(a, creator, to, "a file moves where the file is created");
                }
            }
        }
    }

    let mut planned = Vec::new();
    for path in order {
        let file = &files[path];
        for (n, &(a, text)) in file.creates.iter().enumerate() {
            for &(b, other) in &file.creates[n + 1..] {
                if other != text {
                    clash(a, b, path, "the file is created with different text");
                }
            }
        }
        for &deleter in &file.deletes {
            let others = file
                .edits
                .iter()
                .map(|placed| placed.unit)
                .chain(file.moves.iter().map(|(unit, _)| *unit));
            for unit in others {
                clash(deleter, unit, path, "the file is deleted and changed");
            }
        }
        // A standalone delete vacates the path for `file.rename()`, even
        // when both effects ended up in the same batch. Only an explicit
        // `commitChanges()` replacement clashes with a separate delete.
        if file.deletes.len() > 1 {
            let replacements: Vec<usize> = file
                .deletes
                .iter()
                .copied()
                .filter(|&unit| {
                    units[unit].changes.iter().any(|change| match change {
                        Committed::Create { path: to, .. } | Committed::Move { to, .. } => {
                            to == path
                        }
                        _ => false,
                    })
                })
                .collect();
            for &deleter in file.deletes.iter().filter(|d| !replacements.contains(d)) {
                for &unit in &replacements {
                    clash(deleter, unit, path, "the file is deleted and replaced");
                }
            }
        }
        for (n, &(a, to)) in file.moves.iter().enumerate() {
            for &(b, other) in &file.moves[n + 1..] {
                if other != to {
                    clash(a, b, path, "the file is moved to two places");
                }
            }
        }

        // In the order of the callbacks' files: at one place, insertions
        // before a replacement.
        let mut edits: Vec<&Placed<'_>> = file.edits.iter().collect();
        edits.sort_by_key(|placed| {
            (
                placed.edit.start,
                placed.edit.end > placed.edit.start,
                placed.unit,
            )
        });
        let bytes = match base(path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            // There but unreadable (permissions, a directory): every change
            // to it fails, saying why, rather than being dropped.
            Err(e) => {
                let mut touching: Vec<usize> = file
                    .edits
                    .iter()
                    .map(|placed| placed.unit)
                    .chain(file.creates.iter().map(|(unit, _)| *unit))
                    .chain(file.moves.iter().map(|(unit, _)| *unit))
                    .chain(file.deletes.iter().copied())
                    .collect();
                touching.sort_unstable();
                touching.dedup();
                for unit in touching {
                    broken.push((
                        unit,
                        format!(
                            "{path}: cannot read the file ({e}); none of its changes were written"
                        ),
                    ));
                }
                continue;
            }
        };
        // `base` may be a live disk read. Never apply stale byte offsets
        // (or even calculate their line numbers) on an editor's new text.
        if !file.sources.is_empty() {
            let now = bytes
                .as_deref()
                .map(|b| <[u8; 32]>::from(Sha256::digest(b)));
            let mut stale = false;
            for &(unit, expected) in &file.sources {
                if now.is_none() || expected.is_some_and(|hash| Some(hash) != now.as_ref()) {
                    broken.push((unit, format!("{path}: changed on disk after the change was queued; none of this callback's changes were written")));
                    stale = true;
                }
            }
            if stale {
                continue;
            }
        }
        let text = bytes.as_deref().and_then(|b| std::str::from_utf8(b).ok());
        let line = |at: usize| {
            text.map_or(1, |text| {
                text[..at.min(text.len())].matches('\n').count() + 1
            })
        };
        let range = |edit: &Resolved| {
            if edit.start == edit.end {
                format!("{} (line {})", edit.start, line(edit.start))
            } else {
                format!("{}..{} (line {})", edit.start, edit.end, line(edit.start))
            }
        };
        // The same edit from several callbacks lands once: group identical
        // edits (not only neighbors: another insertion at the same place can
        // sort between two copies), in sorted order, so many callbacks
        // making one edit cost one comparison, not one per pair.
        let mut groups: Vec<Vec<&Placed<'_>>> = Vec::new();
        let mut group_of: HashMap<(usize, usize, &str), usize> = HashMap::new();
        for placed in edits {
            let key = (
                placed.edit.start,
                placed.edit.end,
                placed.edit.text.as_str(),
            );
            match group_of.get(&key) {
                Some(&group) => groups[group].push(placed),
                None => {
                    group_of.insert(key, groups.len());
                    groups.push(vec![placed]);
                }
            }
        }
        const WRITE_CLASH: &str = "the whole file is written (file.write) and also edited";
        let whole_group =
            |group: &[&Placed<'_>]| group.iter().any(|placed| placed.whole_file_write);
        let clash_groups = |a: &[&Placed<'_>], b: &[&Placed<'_>]| {
            let (x, y) = (a[0].edit, b[0].edit);
            let what = if whole_group(a) || whole_group(b) {
                WRITE_CLASH.to_string()
            } else {
                format!("edits overlap at {} and {}", range(x), range(y))
            };
            for first in a {
                for second in b {
                    clash(first.unit, second.unit, path, &what);
                }
            }
        };
        // Each edit against every later one it reaches into: sorted by
        // start, the first that starts at or after its end ends the search.
        for (n, a) in groups.iter().enumerate() {
            for b in &groups[n + 1..] {
                if b[0].edit.start >= a[0].edit.end {
                    break;
                }
                clash_groups(a, b);
            }
        }
        // Unlike an AST replacement, file.write also clashes with
        // insertions at either end of its span. Identical AST replacements
        // grouped with the write aren't part of this clash.
        for w in &groups {
            let write = w[0].edit;
            if write.start == write.end || !whole_group(w) {
                continue;
            }
            for g in &groups {
                let edit = g[0].edit;
                if edit.start != edit.end || (edit.start != write.start && edit.start != write.end)
                {
                    continue;
                }
                for writer in w.iter().filter(|placed| placed.whole_file_write) {
                    for inserted in g {
                        clash(writer.unit, inserted.unit, path, WRITE_CLASH);
                    }
                }
            }
        }
        // One splice.
        let kept: Vec<&Placed<'_>> = groups.iter().map(|group| group[0]).collect();
        if !found.borrow().is_empty() {
            // The step fails these callbacks and merges again without them.
            continue;
        }

        if file.creates.is_empty()
            && file.deletes.is_empty()
            && file.moves.is_empty()
            && kept.is_empty()
        {
            continue;
        }
        if let Some(&(_, created)) = file.creates.first() {
            planned.push(match bytes {
                // Deleted and created again: the file is replaced, and
                // taking that back restores its bytes.
                Some(original) if !file.deletes.is_empty() => PlannedChange {
                    path: path.to_string(),
                    original,
                    change: Change::Edit(created.to_string()),
                },
                _ => PlannedChange::create(path.to_string(), created.to_string()),
            });
            continue;
        }
        let Some(bytes) = bytes else {
            // Missing sources were rejected above.
            continue;
        };
        if !file.deletes.is_empty() {
            planned.push(PlannedChange {
                path: path.to_string(),
                original: bytes,
                change: Change::Delete,
            });
            continue;
        }
        // A file that is not text is only deleted or moved as it is:
        // commitChanges() refuses to edit one.
        let original = match String::from_utf8(bytes) {
            Ok(original) => original,
            Err(e) => {
                if let Some(&(_, to)) = file.moves.first() {
                    let bytes = e.into_bytes();
                    planned.push(PlannedChange {
                        path: path.to_string(),
                        original: bytes.clone(),
                        change: Change::Move {
                            to: to.to_string(),
                            bytes,
                        },
                    });
                }
                continue;
            }
        };
        let resolved: Vec<Resolved> = kept.iter().map(|placed| placed.edit.clone()).collect();
        let after = apply_resolved(&original, &resolved);
        let mut contributors: Vec<usize> = kept.iter().map(|placed| placed.unit).collect();
        contributors.sort_unstable();
        contributors.dedup();
        // Each callback's commit parsed alone; together they must too.
        if contributors.len() > 1 && kept.iter().all(|placed| placed.check) {
            if let Some(problem) =
                codemod_sandbox::new_syntax_error(None, path, &original, &after.text)
            {
                let names: Vec<&str> = contributors
                    .iter()
                    .map(|&u| units[u].label.as_str())
                    .collect();
                for &unit in &contributors {
                    broken.push((
                        unit,
                        format!(
                            "{path}: the edits of {} together make a syntax error ({problem}); none of their changes were written",
                            names.join(" and ")
                        ),
                    ));
                }
                continue;
            }
        }
        let to = file.moves.first().map(|(_, to)| to.to_string());
        let plan = PlannedChange::moved(path.to_string(), original, after.text, to);
        if !matches!(&plan.change, Change::Edit(text) if text.as_bytes() == plan.original) {
            planned.push(plan);
        }
    }
    let mut clashes: Clashes = found
        .into_inner()
        .into_iter()
        .map(|(unit, messages)| {
            let alone = messages
                .iter()
                .all(|m| m.ends_with("by this callback itself"));
            let end = if alone {
                "none of its changes were written"
            } else if messages.len() == 1 {
                "neither callback's changes were written"
            } else {
                "none of these callbacks' changes were written"
            };
            (unit, format!("{}; {end}", messages.join("; ")))
        })
        .collect();
    clashes.extend(broken);
    if clashes.is_empty() {
        Ok(planned)
    } else {
        Err(clashes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(path: &str, start: usize, end: usize, text: &str) -> Committed {
        Committed::Edits {
            path: path.into(),
            base_hash: Sha256::digest(BASE.as_bytes()).into(),
            edits: vec![Resolved {
                start,
                end,
                text: text.into(),
                origins: Vec::new(),
            }],
            check: true,
            whole_file_write: false,
        }
    }

    fn unit(label: &str, changes: Vec<Committed>) -> Unit {
        Unit {
            label: label.into(),
            changes,
            own_changes: Vec::new(),
        }
    }

    fn texts(merged: &Merged) -> Vec<(String, Change)> {
        merged
            .planned
            .iter()
            .map(|plan| (plan.path.clone(), plan.change.clone()))
            .collect()
    }

    const BASE: &str = "const a = 1;\nconst b = 2;\n";

    fn base(path: &str) -> std::io::Result<Vec<u8>> {
        if path == "x.ts" {
            Ok(BASE.into())
        } else {
            Err(std::io::ErrorKind::NotFound.into())
        }
    }

    #[test]
    fn a_missing_or_changed_source_fails_the_whole_queued_commit() {
        for change in [
            Change::Delete,
            Change::Move {
                to: "moved.ts".into(),
                bytes: BASE.into(),
            },
        ] {
            let mut changes = own_file(PlannedChange {
                path: "x.ts".into(),
                original: BASE.into(),
                change,
            });
            changes.push(Committed::Create {
                path: "marker".into(),
                text: "migrated".into(),
            });
            let units = [unit("apply", changes)];
            for present in [false, true] {
                let merged = merge(&units, &|path| {
                    if present && path == "x.ts" {
                        Ok(b"user work".to_vec())
                    } else {
                        Err(std::io::ErrorKind::NotFound.into())
                    }
                });
                assert!(merged.planned.is_empty(), "{:?}", merged.planned);
                assert!(merged.failed[&0].contains("changed"));
            }
        }
    }

    #[test]
    fn an_edit_queued_before_an_editor_save_is_never_rebased_onto_new_text() {
        let units = [unit("rename", vec![edit("x.ts", 6, 7, "updated")])];
        let saved = |_: &str| Ok(b"const newName = 2;\n".to_vec());
        let merged = merge(&units, &saved);
        assert!(merged.planned.is_empty(), "{:?}", merged.planned);
        assert!(merged.failed[&0].contains("changed"));
    }

    #[test]
    fn edits_from_two_callbacks_to_one_file_both_land() {
        let units = [
            unit("A", vec![edit("x.ts", 6, 7, "aa")]),
            unit("B", vec![edit("x.ts", 19, 20, "bb")]),
        ];
        let merged = merge(&units, &base);
        assert!(merged.failed.is_empty());
        assert_eq!(
            texts(&merged),
            [(
                "x.ts".into(),
                Change::Edit("const aa = 1;\nconst bb = 2;\n".into())
            )]
        );
    }

    #[test]
    fn the_same_edit_from_two_callbacks_counts_once() {
        let units = [
            unit("A", vec![edit("x.ts", 0, 0, "import x;\n")]),
            unit("B", vec![edit("x.ts", 0, 0, "import x;\n")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(
            texts(&merged),
            [("x.ts".into(), Change::Edit(format!("import x;\n{BASE}")))]
        );
    }

    #[test]
    fn insertions_at_one_point_are_all_kept_in_file_order() {
        let units = [
            unit("A", vec![edit("x.ts", 0, 0, "// a\n")]),
            unit("B", vec![edit("x.ts", 0, 0, "// b\n")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(
            texts(&merged),
            [("x.ts".into(), Change::Edit(format!("// a\n// b\n{BASE}")))]
        );
    }

    #[test]
    fn overlapping_edits_fail_both_callbacks_and_keep_the_rest() {
        let units = [
            unit("the callback for a.ts", vec![edit("x.ts", 6, 7, "aa")]),
            unit("the callback for b.ts", vec![edit("x.ts", 6, 11, "z = 0")]),
            unit("the callback for c.ts", vec![edit("x.ts", 19, 20, "cc")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(merged.failed.keys().copied().collect::<Vec<_>>(), [0, 1]);
        assert!(
            merged.failed[&0]
                .contains("x.ts: edits overlap at 6..7 (line 1) and 6..11 (line 1), with the callback for b.ts; neither callback's changes were written"),
            "{}",
            merged.failed[&0]
        );
        assert!(merged.failed[&1].contains("with the callback for a.ts"));
        assert_eq!(
            texts(&merged),
            [(
                "x.ts".into(),
                Change::Edit("const a = 1;\nconst cc = 2;\n".into())
            )]
        );
    }

    #[test]
    fn a_whole_file_write_conflicts_with_another_callbacks_edit() {
        let mut units = vec![unit(
            "the callback for b.ts",
            vec![edit("x.ts", 6, 7, "aa")],
        )];
        units.insert(
            0,
            unit(
                "the callback for x.ts",
                own_file(PlannedChange::edit(
                    "x.ts".into(),
                    BASE.into(),
                    "rewritten\n".into(),
                )),
            ),
        );
        let merged = merge(&units, &base);
        assert_eq!(merged.failed.len(), 2);
        assert!(
            merged.failed[&0].contains("whole file is written"),
            "{}",
            merged.failed[&0]
        );
        assert!(merged.planned.is_empty());
    }

    #[test]
    fn edits_to_a_moved_file_land_at_its_new_path() {
        let units = [
            unit(
                "A",
                vec![Committed::Move {
                    base_hash: None,
                    from: "x.ts".into(),
                    to: "y.ts".into(),
                }],
            ),
            unit("B", vec![edit("x.ts", 6, 7, "aa")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(
            texts(&merged),
            [(
                "x.ts".into(),
                Change::Move {
                    to: "y.ts".into(),
                    bytes: "const aa = 1;\nconst b = 2;\n".into()
                }
            )]
        );
    }

    #[test]
    fn creating_a_file_with_the_same_text_counts_once_and_with_other_text_fails_both() {
        let create = |text: &str| {
            vec![Committed::Create {
                path: "new.ts".into(),
                text: text.into(),
            }]
        };
        let same = merge(&[unit("A", create("x")), unit("B", create("x"))], &base);
        assert!(same.failed.is_empty());
        assert_eq!(
            texts(&same),
            [("new.ts".into(), Change::Create("x".into()))]
        );
        let different = merge(&[unit("A", create("x")), unit("B", create("y"))], &base);
        assert_eq!(different.failed.len(), 2);
        assert!(different.planned.is_empty());
    }

    #[test]
    fn a_deleted_file_another_callback_edits_fails_both() {
        let units = [
            unit(
                "A",
                vec![Committed::Delete {
                    base_hash: None,
                    path: "x.ts".into(),
                }],
            ),
            unit("B", vec![edit("x.ts", 6, 7, "aa")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(merged.failed.len(), 2);
        assert!(merged.failed[&1].contains("deleted and changed"));
    }

    #[test]
    fn edits_that_parse_alone_but_not_together_fail_both() {
        // Without the `;` the newline ends the statement, and without the
        // newline the `;` does; without both, `1const` is no statement.
        let units = [
            unit("A", vec![edit("x.ts", 11, 12, "")]),
            unit("B", vec![edit("x.ts", 12, 13, "")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(merged.failed.len(), 2, "{:?}", merged.planned);
        assert!(merged.failed[&0].contains("together make a syntax error"));
    }
    // Bug 2 from the tear tests (dev/2.3-tear-engine-tests): every clash
    // counts, not only the one with the first or last change kept.

    #[test]
    fn a_callback_that_clashes_with_two_others_fails_all_three() {
        // A and C make the same edit; B replaces the same text. A and C
        // don't clash with each other, but each clashes with B.
        let units = [
            unit("the callback for c0.js", vec![edit("x.ts", 0, 12, "")]),
            unit(
                "the callback for c1.js",
                vec![edit("x.ts", 0, 12, "let q;")],
            ),
            unit("the callback for c2.js", vec![edit("x.ts", 0, 12, "")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(
            merged.failed.keys().copied().collect::<Vec<_>>(),
            [0, 1, 2],
            "{:?}",
            merged.failed
        );
        assert!(merged.planned.is_empty(), "{:?}", texts(&merged));
        let b = &merged.failed[&1];
        assert!(
            b.contains("x.ts: edits overlap at 0..12 (line 1) and 0..12 (line 1), with the callback for c0.js")
                && b.contains("with the callback for c2.js")
                && b.ends_with("none of these callbacks' changes were written"),
            "{b}"
        );
        assert!(merged.failed[&2].contains("with the callback for c1.js"));
    }

    #[test]
    fn the_outcome_does_not_depend_on_which_file_comes_first() {
        let a = || edit("x.ts", 0, 12, "");
        let b = || edit("x.ts", 0, 12, "let q;");
        for order in [[a(), b(), a()], [b(), a(), a()], [a(), a(), b()]] {
            let units: Vec<Unit> = order
                .into_iter()
                .enumerate()
                .map(|(i, change)| unit(&format!("c{i}"), vec![change]))
                .collect();
            let merged = merge(&units, &base);
            assert_eq!(merged.failed.len(), 3, "{:?}", merged.failed);
            assert!(merged.planned.is_empty());
        }
    }

    #[test]
    fn an_insertion_inside_a_later_callbacks_removal_fails_both() {
        // tear's chain: c0 removes byte 0, c1 inserts at byte 1, c2 removes
        // bytes 0..2. c1's insertion is inside c2's removal.
        let units = [
            unit("c0", vec![edit("x.ts", 0, 1, "")]),
            unit("c1", vec![edit("x.ts", 1, 1, "q")]),
            unit("c2", vec![edit("x.ts", 0, 2, "")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(
            merged.failed.keys().copied().collect::<Vec<_>>(),
            [0, 1, 2],
            "{:?}",
            merged.failed
        );
        assert!(
            merged.failed[&1].contains("edits overlap at 0..2 (line 1) and 1 (line 1), with c2"),
            "{}",
            merged.failed[&1]
        );
    }

    #[test]
    fn a_file_two_callbacks_delete_and_a_third_edits_fails_all_three() {
        let delete = || Committed::Delete {
            base_hash: None,
            path: "x.ts".into(),
        };
        let units = [
            unit("c0", vec![delete()]),
            unit("c1", vec![delete()]),
            unit("c2", vec![edit("x.ts", 0, 0, "q")]),
        ];
        let merged = merge(&units, &base);
        assert_eq!(merged.failed.len(), 3, "{:?}", merged.failed);
        assert!(merged.planned.is_empty());
        assert!(merged.failed[&2].contains("with c0") && merged.failed[&2].contains("with c1"));
    }

    #[test]
    fn a_delete_and_another_callbacks_replace_of_the_file_fail_both() {
        let delete = || Committed::Delete {
            base_hash: None,
            path: "x.ts".into(),
        };
        let replace = || {
            vec![
                delete(),
                Committed::Create {
                    path: "x.ts".into(),
                    text: "new".into(),
                },
            ]
        };
        let units = [unit("c0", vec![delete()]), unit("c1", replace())];
        let merged = merge(&units, &base);
        assert_eq!(merged.failed.len(), 2, "{:?}", texts(&merged));
        assert!(merged.planned.is_empty(), "{:?}", texts(&merged));
        assert!(merged.failed[&0].contains("deleted and replaced, with c1"));
        assert!(merged.failed[&1].contains("deleted and replaced, with c0"));
        // Two callbacks replacing it with the same text still count once.
        let units = [unit("c1", replace()), unit("c2", replace())];
        let merged = merge(&units, &base);
        assert!(merged.failed.is_empty(), "{:?}", merged.failed);
        assert_eq!(
            texts(&merged),
            [("x.ts".into(), Change::Edit("new".into()))]
        );
    }

    #[test]
    fn a_delete_and_another_callbacks_move_onto_the_file_fail_both() {
        let both = |path: &str| {
            if path == "y.ts" {
                Ok(b"y".to_vec())
            } else {
                base(path)
            }
        };
        let units = [
            unit(
                "c0",
                vec![
                    Committed::Delete {
                        base_hash: None,
                        path: "x.ts".into(),
                    },
                    Committed::Move {
                        base_hash: None,
                        from: "y.ts".into(),
                        to: "x.ts".into(),
                    },
                ],
            ),
            unit(
                "c1",
                vec![Committed::Delete {
                    base_hash: None,
                    path: "x.ts".into(),
                }],
            ),
        ];
        let merged = merge(&units, &both);
        assert_eq!(merged.failed.len(), 2, "{:?}", texts(&merged));
        assert!(merged.planned.is_empty(), "{:?}", texts(&merged));
        assert!(merged.failed[&1].contains("x.ts: the file is deleted and replaced, with c0"));
    }

    #[test]
    fn moves_and_creates_are_checked_against_every_other_one() {
        let mv = |from: &str, to: &str| Committed::Move {
            base_hash: None,
            from: from.into(),
            to: to.into(),
        };
        let create = |text: &str| Committed::Create {
            path: "new.ts".into(),
            text: text.into(),
        };
        // Same file moved to one place twice is fine; to a second place
        // clashes with both.
        let units = [
            unit("c0", vec![mv("x.ts", "y.ts")]),
            unit("c1", vec![mv("x.ts", "y.ts")]),
            unit("c2", vec![mv("x.ts", "z.ts")]),
        ];
        assert_eq!(merge(&units, &base).failed.len(), 3);
        // Two creates with the same text, and a third with other text.
        let units = [
            unit("c0", vec![create("a")]),
            unit("c1", vec![create("a")]),
            unit("c2", vec![create("b")]),
        ];
        assert_eq!(merge(&units, &base).failed.len(), 3);
    }

    #[test]
    fn the_same_insertion_counts_once_even_with_another_between() {
        let units = [
            unit("A", vec![edit("x.ts", 0, 0, "// x\n")]),
            unit("B", vec![edit("x.ts", 0, 0, "// y\n")]),
            unit("C", vec![edit("x.ts", 0, 0, "// x\n")]),
        ];
        let merged = merge(&units, &base);
        assert!(merged.failed.is_empty(), "{:?}", merged.failed);
        assert_eq!(
            texts(&merged),
            [("x.ts".into(), Change::Edit(format!("// x\n// y\n{BASE}")))]
        );
    }

    fn whole_write(text: &str) -> Committed {
        own_file(PlannedChange::edit("x.ts".into(), BASE.into(), text.into()))
            .pop()
            .unwrap()
    }

    #[test]
    fn a_whole_file_write_clashes_with_an_insertion_at_its_start_or_end() {
        for at in [0, BASE.len()] {
            let units = [
                unit("A", vec![whole_write("rewritten;\n")]),
                unit("B", vec![edit("x.ts", at, at, "import y;\n")]),
            ];
            let merged = merge(&units, &base);
            assert_eq!(merged.failed.len(), 2, "at {at}: {:?}", texts(&merged));
            assert!(
                merged.failed[&0].contains("the whole file is written"),
                "{:?}",
                merged.failed
            );
        }
        // The same write from two callbacks is still fine.
        let units = [
            unit("A", vec![whole_write("rewritten;\n")]),
            unit("B", vec![whole_write("rewritten;\n")]),
        ];
        assert!(merge(&units, &base).failed.is_empty());
    }

    #[test]
    fn a_boundary_insertion_clashes_with_the_write_but_not_an_identical_ast_replacement() {
        for at in [0, BASE.len()] {
            let replacement = "rewritten;\n";
            let units = [
                unit("writer", vec![whole_write(replacement)]),
                unit("ast", vec![edit("x.ts", 0, BASE.len(), replacement)]),
                unit("inserter", vec![edit("x.ts", at, at, "// comment\n")]),
            ];
            let merged = merge(&units, &base);
            assert_eq!(
                merged.failed.keys().copied().collect::<Vec<_>>(),
                [0, 2],
                "at {at}: {:?}",
                merged.failed
            );
            assert_eq!(
                texts(&merged),
                [("x.ts".into(), Change::Edit(replacement.into()))]
            );
        }
    }

    #[test]
    fn many_callbacks_making_the_same_edit_merge_quickly() {
        let units: Vec<Unit> = (0..40_000)
            .map(|i| unit(&format!("c{i}"), vec![edit("x.ts", 0, 5, "let ")]))
            .collect();
        let start = std::time::Instant::now();
        let merged = merge(&units, &base);
        assert!(merged.failed.is_empty());
        assert_eq!(
            texts(&merged),
            [("x.ts".into(), Change::Edit(format!("let {}", &BASE[5..])))]
        );
        // Pairwise this took seconds in a debug build; grouped, milliseconds.
        assert!(
            start.elapsed() < std::time::Duration::from_secs(3),
            "{:?}",
            start.elapsed()
        );
    }

    /// Bytes that are not UTF-8: a file that is not text.
    const BINARY: &[u8] = &[0x89, b'P', b'N', b'G', 0xff, 0xfe, 0x00, 0x01];

    fn with_binary(path: &str) -> std::io::Result<Vec<u8>> {
        if path == "a.bin" {
            Ok(BINARY.to_vec())
        } else {
            base(path)
        }
    }

    #[test]
    fn a_file_that_is_not_text_moves_with_its_bytes() {
        let units = [unit(
            "A",
            vec![Committed::Move {
                base_hash: None,
                from: "a.bin".into(),
                to: "b.bin".into(),
            }],
        )];
        let merged = merge(&units, &with_binary);
        assert!(merged.failed.is_empty(), "{:?}", merged.failed);
        assert_eq!(merged.planned.len(), 1);
        assert_eq!(merged.planned[0].original, BINARY);
        assert_eq!(
            merged.planned[0].change,
            Change::Move {
                to: "b.bin".into(),
                bytes: BINARY.to_vec()
            }
        );
    }

    #[test]
    fn a_file_deleted_and_created_in_one_commit_is_replaced() {
        for (path, original) in [("x.ts", BASE.as_bytes()), ("a.bin", BINARY)] {
            let units = [unit(
                "A",
                vec![
                    Committed::Delete {
                        base_hash: None,
                        path: path.into(),
                    },
                    Committed::Create {
                        path: path.into(),
                        text: "new\n".into(),
                    },
                ],
            )];
            let merged = merge(&units, &with_binary);
            assert!(merged.failed.is_empty(), "{:?}", merged.failed);
            assert_eq!(merged.planned.len(), 1, "{path}");
            // The old bytes are kept, so the commit's undo restores them.
            assert_eq!(merged.planned[0].original, original, "{path}");
            assert_eq!(merged.planned[0].change, Change::Edit("new\n".into()));
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_fails_every_change_to_it() {
        let unreadable = |path: &str| -> std::io::Result<Vec<u8>> {
            if path == "x.ts" {
                Err(std::io::ErrorKind::PermissionDenied.into())
            } else {
                base(path)
            }
        };
        for change in [
            Committed::Delete {
                base_hash: None,
                path: "x.ts".into(),
            },
            Committed::Move {
                base_hash: None,
                from: "x.ts".into(),
                to: "y.ts".into(),
            },
            edit("x.ts", 6, 7, "aa"),
        ] {
            let units = [
                unit("A", vec![change]),
                unit(
                    "B",
                    vec![Committed::Create {
                        path: "other.ts".into(),
                        text: "x".into(),
                    }],
                ),
            ];
            let merged = merge(&units, &unreadable);
            let error = &merged.failed[&0];
            assert!(error.contains("x.ts: cannot read the file"), "{error}");
            // The other callback's changes still land.
            assert_eq!(merged.failed.len(), 1);
            assert_eq!(
                texts(&merged),
                [("other.ts".into(), Change::Create("x".into()))]
            );
        }
    }
}
