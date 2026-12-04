//! The end of a step that changes files from several callbacks: what each
//! callback committed (`commitChanges()` from `codemod/workflow`, and its own file's
//! `write`, `rename` and `delete`) merged into one change per file.
//!
//! Callbacks saw the files as the step started, and their edits are on that
//! text, so they merge in one strict splice per file, in the order of the
//! callbacks' files: identical edits count once, insertions at one point are
//! all kept, and the same file created with the same text counts once. A
//! whole-file `write` is an edit of the whole file. Anything else that
//! collides fails both callbacks, naming the file and the other callback;
//! the merge then runs again without them, so the others' changes are kept.

use std::collections::BTreeMap;

use codemod_sandbox::commit::{apply_resolved, Committed, Resolved};

use super::changes::{Change, PlannedChange};
use super::TaskContext;

/// What one callback (or a batch of them, or a step or reducer) committed.
pub(crate) struct Unit {
    /// Who it is, for the other side's message: "the callback for src/a.ts".
    pub label: String,
    pub changes: Vec<Committed>,
}

/// One change per file, and the units that failed, with why.
#[derive(Debug, Default)]
pub(crate) struct Merged {
    pub planned: Vec<PlannedChange>,
    pub failed: BTreeMap<usize, String>,
}

/// Merge `units`. `base` gives a file's text as the step started (relative
/// path), `None` when there is none.
pub(crate) fn merge(units: &[Unit], base: &dyn Fn(&str) -> Option<String>) -> Merged {
    let mut merged = Merged::default();
    loop {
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
    base: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<PlannedChange>, String> {
    let units = [Unit {
        label: label.to_string(),
        changes,
    }];
    let merged = merge(&units, base);
    match merged.failed.into_values().next() {
        Some(error) => Err(error),
        None => Ok(merged.planned),
    }
}

/// A file's text as the step started (in a dry run, as earlier steps left
/// it), by its path from the target.
pub(crate) fn step_start<'a>(task: &'a TaskContext<'_>) -> impl Fn(&str) -> Option<String> + 'a {
    move |path| {
        let file = path
            .split('/')
            .fold(task.run.target.clone(), |file, part| file.join(part));
        match task.run.overlay.as_deref() {
            Some(overlay) => overlay.read(path, &file).ok(),
            None => std::fs::read_to_string(&file).ok(),
        }
    }
}

/// The edits of whole-file changes as one unit's: the callback's own file
/// after `write`, `rename` and `delete`.
pub(crate) fn own_file(plan: PlannedChange) -> Vec<Committed> {
    let whole = |path: &str, original: &str, text: String| Committed::Edits {
        path: path.to_string(),
        edits: vec![Resolved {
            start: 0,
            end: original.len(),
            text,
            origins: Vec::new(),
        }],
        // `file.write` checked it already, unless told not to.
        check: false,
    };
    match plan.change {
        Change::Edit(text) => vec![whole(&plan.path, &plan.original, text)],
        Change::Move { to, text } => {
            let mut changes = vec![Committed::Move {
                from: plan.path.clone(),
                to,
            }];
            if text != plan.original {
                changes.push(whole(&plan.path, &plan.original, text));
            }
            changes
        }
        Change::Delete => vec![Committed::Delete { path: plan.path }],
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
}

#[derive(Default)]
struct File<'a> {
    edits: Vec<Placed<'a>>,
    creates: Vec<(usize, &'a str)>,
    moves: Vec<(usize, &'a str)>,
    deletes: Vec<usize>,
}

type Clashes = Vec<(usize, String)>;

fn attempt(
    units: &[Unit],
    alive: &dyn Fn(usize) -> bool,
    base: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<PlannedChange>, Clashes> {
    let mut files: BTreeMap<&str, File<'_>> = BTreeMap::new();
    let mut order: Vec<&str> = Vec::new();
    for (unit, Unit { changes, .. }) in units.iter().enumerate().filter(|(u, _)| alive(*u)) {
        for change in changes {
            let path = change.path();
            if !files.contains_key(path) {
                order.push(path);
            }
            let file = files.entry(path).or_default();
            match change {
                Committed::Edits { edits, check, .. } => {
                    file.edits.extend(edits.iter().map(|edit| Placed {
                        unit,
                        edit,
                        check: *check,
                    }))
                }
                Committed::Create { text, .. } => file.creates.push((unit, text)),
                Committed::Move { to, .. } => file.moves.push((unit, to)),
                Committed::Delete { .. } => file.deletes.push(unit),
            }
        }
    }

    let mut clashes = Clashes::new();
    let mut broken = Clashes::new();
    let mut clash = |a: usize, b: usize, path: &str, what: &str| {
        if a == b {
            clashes.push((
                a,
                format!("{path}: {what} by this callback itself; none of its changes were written"),
            ));
        } else {
            for (one, other) in [(a, b), (b, a)] {
                clashes.push((
                    one,
                    format!(
                        "{path}: {what}, with {}; neither callback's changes were written",
                        units[other].label
                    ),
                ));
            }
        }
    };

    // Where files move to, to catch two files moving to one place.
    let mut destinations: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    let mut planned = Vec::new();
    for path in order {
        let file = &files[path];
        if let Some(&(first, text)) = file.creates.first() {
            for &(unit, other) in &file.creates[1..] {
                if other != text {
                    clash(first, unit, path, "the file is created with different text");
                }
            }
            if let Some(&(unit, _)) = destinations.get(path) {
                clash(
                    first,
                    unit,
                    path,
                    "the file is created where another file moves",
                );
            }
        }
        if let Some(&deleter) = file.deletes.first() {
            let others = file
                .edits
                .iter()
                .map(|placed| placed.unit)
                .chain(file.moves.iter().map(|(unit, _)| *unit));
            for unit in others {
                clash(deleter, unit, path, "the file is deleted and changed");
            }
        }
        if let Some(&(first, to)) = file.moves.first() {
            for &(unit, other) in &file.moves[1..] {
                if other != to {
                    clash(first, unit, path, "the file is moved to two places");
                }
            }
            match destinations.get(to) {
                Some(&(unit, from)) if from != path => {
                    clash(first, unit, to, "two files move to this path")
                }
                _ => {
                    destinations.insert(to, (first, path));
                }
            }
            if let Some(files_to) = files.get(to) {
                if let Some(&(unit, _)) = files_to.creates.first() {
                    clash(first, unit, to, "a file moves where the file is created");
                }
            }
        }

        // One strict splice, in the order of the callbacks' files.
        let mut edits: Vec<&Placed<'_>> = file.edits.iter().collect();
        edits.sort_by_key(|placed| {
            (
                placed.edit.start,
                placed.edit.end > placed.edit.start,
                placed.unit,
            )
        });
        let mut kept: Vec<&Placed<'_>> = Vec::new();
        let mut done = 0;
        let text = base(path);
        let line = |at: usize| {
            text.as_deref().map_or(1, |text| {
                text[..at.min(text.len())].matches('\n').count() + 1
            })
        };
        for placed in edits {
            if let Some(last) = kept.last() {
                let (a, b) = (last.edit, placed.edit);
                if (a.start, a.end, &a.text) == (b.start, b.end, &b.text) {
                    continue;
                }
                if b.start < done {
                    let what = if a.start == 0 && text.as_ref().is_some_and(|t| a.end == t.len()) {
                        "the whole file is written (file.write) and also edited".to_string()
                    } else {
                        format!(
                            "edits overlap at line {} and line {}",
                            line(a.start),
                            line(b.start)
                        )
                    };
                    clash(last.unit, placed.unit, path, &what);
                    continue;
                }
            }
            done = placed.edit.end;
            kept.push(placed);
        }

        if file.creates.is_empty()
            && file.deletes.is_empty()
            && file.moves.is_empty()
            && kept.is_empty()
        {
            continue;
        }
        if let Some(&(_, created)) = file.creates.first() {
            // Deleted and created again in one commit: the file's text is
            // replaced.
            match text {
                Some(original) if !file.deletes.is_empty() => {
                    if original != created {
                        planned.push(PlannedChange::edit(
                            path.to_string(),
                            original,
                            created.to_string(),
                        ));
                    }
                }
                _ => planned.push(PlannedChange::create(path.to_string(), created.to_string())),
            }
            continue;
        }
        let Some(original) = text else {
            // commitChanges() saw the file; it is gone only if another step's
            // commit raced it, which the commit itself reports.
            continue;
        };
        if !file.deletes.is_empty() {
            planned.push(PlannedChange {
                path: path.to_string(),
                original,
                change: Change::Delete,
            });
            continue;
        }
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
        if !matches!(&plan.change, Change::Edit(text) if *text == plan.original) {
            planned.push(plan);
        }
    }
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
            edits: vec![Resolved {
                start,
                end,
                text: text.into(),
                origins: Vec::new(),
            }],
            check: true,
        }
    }

    fn unit(label: &str, changes: Vec<Committed>) -> Unit {
        Unit {
            label: label.into(),
            changes,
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

    fn base(path: &str) -> Option<String> {
        (path == "x.ts").then(|| BASE.to_string())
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
                .contains("x.ts: edits overlap at line 1 and line 1, with the callback for b.ts"),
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
                    text: "const aa = 1;\nconst b = 2;\n".into()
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
    fn deleting_and_creating_a_file_in_one_commit_replaces_its_text() {
        let replace = |text: &str| {
            vec![
                Committed::Delete {
                    path: "x.ts".into(),
                },
                Committed::Create {
                    path: "x.ts".into(),
                    text: text.into(),
                },
            ]
        };
        let merged = merge(&[unit("A", replace("const c = 3;\n"))], &base);
        assert!(merged.failed.is_empty());
        assert_eq!(
            texts(&merged),
            [("x.ts".into(), Change::Edit("const c = 3;\n".into()))]
        );
        // The same text again: nothing changes.
        let merged = merge(&[unit("A", replace(BASE))], &base);
        assert!(merged.failed.is_empty() && merged.planned.is_empty());
    }

    #[test]
    fn a_deleted_file_another_callback_edits_fails_both() {
        let units = [
            unit(
                "A",
                vec![Committed::Delete {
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
}
