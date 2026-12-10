//! Property tests for `forEachFile` callbacks that call `commitChanges()`
//! (tear-pbt). Each case is a random plan: a few callbacks, each committing
//! edits to two shared files and creating, moving or deleting files, in one
//! or two commits, and sometimes throwing after a commit. The model of the
//! target is a map from path to text. Each test checks one rule.
//!
//! The order callbacks finish in is part of the plan: before each commit a
//! callback awaits a generated number of times. With `concurrency` the
//! callbacks of a batch run in one sandbox, so those awaits decide the order
//! their commits happen in, and tear can shrink and replay it. Without
//! `concurrency` each file runs on its own worker thread, in whatever order
//! the threads finish.
//!
//! Runs 100 cases per rule, since each case runs whole workflows. Nightly,
//! `PBT_PROFILE=nightly PBT_MAX_RUNS=5000` runs more: the default profile
//! stops a rule after 30 seconds. A failure prints `PBT_REPLAY=tpbt1_…`,
//! which replays it exactly.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use common::{output, Harness};
use serde_json::{json, Value};
use tear_pbt::prelude::*;

const RUNS: usize = 100;

/// The files callbacks change. Callbacks run on `src/c{i}.js`.
const LIBS: [&str; 2] = ["lib/l0.js", "lib/l1.js"];
/// Paths that don't exist until a callback creates a file or moves one there.
const OUTS: [&str; 2] = ["out/o0.js", "out/o1.js"];
/// Letters no JavaScript keyword is made of, `;` and newlines: whatever the
/// edits make, it parses (the tests commit with `check: false` anyway).
const CHARS: [char; 5] = ['x', 'y', 'z', ';', '\n'];
const TEXTS: [&str; 3] = ["", "q", "qq"];
const INSERTS: [&str; 2] = ["q", "qq"];

#[derive(Clone, Debug, PartialEq)]
enum Action {
    /// `(start, end, text)` in bytes of `LIBS[lib]`; `start == end` inserts.
    Edit(usize, usize, usize, &'static str),
    Create(usize, &'static str),
    Move(usize, usize),
    Delete(usize),
}

#[derive(Clone, Debug)]
struct Callback {
    commits: Vec<Vec<Action>>,
    /// Throws after this commit.
    throws_after: Option<usize>,
}

impl Callback {
    fn actions(&self) -> impl Iterator<Item = &Action> {
        self.commits.iter().flatten()
    }
}

#[derive(Clone, Debug)]
struct Plan {
    libs: [String; 2],
    callbacks: Vec<Callback>,
}

/// How many times each callback awaits before each of its commits.
type Waits = Vec<Vec<usize>>;

fn path(i: usize) -> String {
    format!("src/c{i}.js")
}

// ---------------------------------------------------------------------------
// Which changes clash

/// Two edits from different callbacks to one file that can't both land: two
/// replacements that share a byte, or an insertion strictly inside a
/// replacement. The same edit twice lands once.
fn edits_clash(a: (usize, usize, &str), b: (usize, usize, &str)) -> bool {
    if a == b {
        return false;
    }
    let insert = |e: (usize, usize, &str)| e.0 == e.1;
    match (insert(a), insert(b)) {
        (true, true) => false,
        (false, false) => a.0.max(b.0) < a.1.min(b.1),
        (true, false) => b.0 < a.0 && a.0 < b.1,
        (false, true) => a.0 < b.0 && b.0 < a.1,
    }
}

/// Whether two changes, from different callbacks, can't both be kept.
fn changes_clash(a: &Action, b: &Action) -> bool {
    use Action::*;
    match (a, b) {
        (Edit(l, s, e, t), Edit(m, s2, e2, t2)) => {
            l == m && edits_clash((*s, *e, t), (*s2, *e2, t2))
        }
        (Edit(l, ..), Delete(m)) | (Delete(m), Edit(l, ..)) => l == m,
        (Move(l, _), Delete(m)) | (Delete(m), Move(l, _)) => l == m,
        (Move(l, o), Move(m, p)) => (l == m) != (o == p),
        (Create(o, t), Create(p, u)) => o == p && t != u,
        (Create(o, _), Move(_, p)) | (Move(_, p), Create(o, _)) => o == p,
        _ => false,
    }
}

/// The callbacks that throw no error of their own, in pairs whose changes
/// clash.
fn clashing_pairs(plan: &Plan) -> Vec<(usize, usize)> {
    let alive: Vec<usize> = (0..plan.callbacks.len())
        .filter(|&i| plan.callbacks[i].throws_after.is_none())
        .collect();
    let mut pairs = Vec::new();
    for (n, &i) in alive.iter().enumerate() {
        for &j in &alive[n + 1..] {
            let (a, b) = (&plan.callbacks[i], &plan.callbacks[j]);
            if a.actions()
                .any(|x| b.actions().any(|y| changes_clash(x, y)))
            {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

// ---------------------------------------------------------------------------
// Generating plans

/// A change before it is checked: `(kind, lib, a, b, text)`, where `a` and
/// `b` are positions (clamped to the file) and `text` picks a text.
type RawAction = (u8, usize, usize, usize, usize);

fn raw_action() -> Gen<RawAction> {
    gen::tuple((
        gen::frequency([
            (4, gen::constant_from([0u8])),
            (3, gen::constant_from([1u8])),
            (1, gen::constant_from([2u8])),
            (1, gen::constant_from([3u8])),
            (1, gen::constant_from([4u8])),
        ]),
        gen::usize_range(0..=1),
        gen::usize_range(0..=7),
        gen::usize_range(0..=7),
        gen::usize_range(0..=2),
    ))
}

/// A callback's changes, valid on their own: commitChanges() takes each
/// commit, and the callback's commits don't clash with each other.
fn callback(libs: &[String; 2], raw: Vec<(RawAction, usize)>, throws: Option<usize>) -> Callback {
    let mut kept: Vec<(Action, usize)> = Vec::new();
    let mut touched: BTreeSet<String> = BTreeSet::new();
    let mut edited: BTreeSet<usize> = BTreeSet::new();
    for ((kind, lib, a, b, t), commit) in raw {
        let len = libs[lib].len();
        let (a, b) = (a.min(len), b.min(len));
        let (s, e) = (a.min(b), a.max(b));
        let action = match kind {
            0 if s < e || !TEXTS[t].is_empty() => Action::Edit(lib, s, e, TEXTS[t]),
            0 => continue,
            1 => Action::Edit(lib, a, a, INSERTS[t % 2]),
            2 => Action::Create(a % 2, ["x;", "y;"][b % 2]),
            3 => Action::Move(lib, a % 2),
            _ => Action::Delete(lib),
        };
        let paths: Vec<String> = match &action {
            Action::Edit(lib, ..) => {
                if touched.contains(LIBS[*lib]) {
                    continue;
                }
                let mine = (action_edit(&action), *lib);
                let clash = kept.iter().any(|(k, _)| match k {
                    Action::Edit(l, ..) if *l == mine.1 => {
                        action_edit(k) == mine.0 || edits_clash(action_edit(k), mine.0)
                    }
                    _ => false,
                });
                if clash {
                    continue;
                }
                edited.insert(*lib);
                Vec::new()
            }
            Action::Create(o, _) => vec![OUTS[*o].to_string()],
            Action::Move(l, o) if !edited.contains(l) => {
                vec![LIBS[*l].to_string(), OUTS[*o].to_string()]
            }
            Action::Delete(l) if !edited.contains(l) => vec![LIBS[*l].to_string()],
            _ => continue,
        };
        if paths.iter().any(|p| touched.contains(p)) {
            continue;
        }
        touched.extend(paths);
        kept.push((action, commit));
    }
    let count = kept.iter().map(|(_, c)| c + 1).max().unwrap_or(0);
    let mut commits = vec![Vec::new(); count];
    for (action, commit) in kept {
        commits[commit].push(action);
    }
    commits.retain(|c| !c.is_empty());
    // An insertion made before a replacement at the same place lands in
    // front of it; made after, it would overlap it.
    for commit in &mut commits {
        commit.sort_by_key(|a| match a {
            Action::Edit(_, s, e, _) => (0, *s, s < e),
            _ => (1, 0, false),
        });
    }
    let throws_after = throws.filter(|&k| k < commits.len());
    Callback {
        commits,
        throws_after,
    }
}

fn action_edit(action: &Action) -> (usize, usize, &'static str) {
    match action {
        Action::Edit(_, s, e, t) => (*s, *e, t),
        _ => unreachable!(),
    }
}

fn plan() -> Gen<Plan> {
    let lib =
        || gen::vec(gen::constant_from(CHARS), 1..=6).map(|c| c.into_iter().collect::<String>());
    let one = gen::tuple((
        gen::vec(gen::tuple((raw_action(), gen::usize_range(0..=1))), 0..=4),
        gen::frequency([
            (4, gen::constant_from([None])),
            (1, gen::usize_range(0..=1).map(Some)),
        ]),
    ));
    gen::tuple((lib(), lib(), gen::vec(one, 2..=4))).map(|(l0, l1, raw)| {
        let libs = [l0, l1];
        let callbacks = raw
            .into_iter()
            .map(|(actions, throws)| callback(&libs, actions, throws))
            .collect();
        Plan { libs, callbacks }
    })
}

fn waits() -> Gen<Waits> {
    gen::vec(gen::vec(gen::usize_range(0..=3), 2), 4)
}

// ---------------------------------------------------------------------------
// Running a plan

#[derive(Debug, PartialEq)]
struct Outcome {
    /// Every file of the target, by path.
    tree: BTreeMap<String, String>,
    /// The callbacks that failed.
    failed: BTreeSet<usize>,
    /// Why, by callback.
    errors: BTreeMap<usize, String>,
}

const WORKFLOW: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files, createFile, moveFile, deleteFile } from "codemod/files";

export default async function main({ params }) {
  const plan = params.plan;
  let result;
  try {
    result = await step(forEachFile({ include: "src/*.js" SELECTOR }, async (file) => {
      const mine = plan[file.path];
      const roots = {};
      const make = (a) => {
        if (a.kind === "create") return createFile(a.path, a.text);
        if (a.kind === "move") return moveFile(a.from, a.to);
        if (a.kind === "delete") return deleteFile(a.path);
        if (!roots[a.path]) roots[a.path] = parse({ path: a.path, text: files.read(a.path) }).root();
        const edit = roots[a.path].replace(a.text);
        edit.startPos = a.start;
        edit.endPos = a.end;
        return edit;
      };
      for (let k = 0; k < mine.commits.length; k++) {
        for (let i = 0; i < mine.waits[k]; i++) await null;
        commitChanges(mine.commits[k].map(make), { check: false });
        if (mine.throwsAfter === k) throw new Error("planned failure");
      }
    }));
  } catch (error) {
    return { stepError: String(error) };
  }
  return { failures: result.failures.map((f) => ({ path: f.path, error: f.error ?? f.message })) };
}
"#;

fn action_json(action: &Action) -> Value {
    match action {
        Action::Edit(l, s, e, t) => {
            json!({ "kind": "edit", "path": LIBS[*l], "start": s, "end": e, "text": t })
        }
        Action::Create(o, t) => json!({ "kind": "create", "path": OUTS[*o], "text": t }),
        Action::Move(l, o) => json!({ "kind": "move", "from": LIBS[*l], "to": OUTS[*o] }),
        Action::Delete(l) => json!({ "kind": "delete", "path": LIBS[*l] }),
    }
}

/// Run `plan`, with `concurrency` if given, each callback awaiting `waits`
/// before its commits. Callbacks not in `only` (when given) do nothing.
fn run(
    plan: &Plan,
    concurrency: Option<usize>,
    waits: &Waits,
    only: Option<&BTreeSet<usize>>,
) -> Outcome {
    let h = Harness::new();
    for (i, lib) in plan.libs.iter().enumerate() {
        h.write(LIBS[i], lib);
    }
    let mut params = serde_json::Map::new();
    for (i, cb) in plan.callbacks.iter().enumerate() {
        h.write(&path(i), "x;\n");
        let active = only.is_none_or(|only| only.contains(&i));
        let commits: Vec<Vec<Value>> = if active {
            cb.commits
                .iter()
                .map(|c| c.iter().map(action_json).collect())
                .collect()
        } else {
            Vec::new()
        };
        params.insert(
            path(i),
            json!({
                "commits": commits,
                "waits": waits[i],
                "throwsAfter": if active { cb.throws_after } else { None },
            }),
        );
    }
    let selector = concurrency.map_or(String::new(), |n| format!(", concurrency: {n}"));
    let report = h.start(
        &WORKFLOW.replace("SELECTOR", &selector),
        json!({ "plan": Value::Object(params) }),
    );
    let value = output(&report).unwrap_or_else(|error| panic!("the workflow failed: {error}"));
    let mut errors = BTreeMap::new();
    if let Some(error) = value.get("stepError") {
        // Every callback failed.
        for i in 0..plan.callbacks.len() {
            errors.insert(i, error.to_string());
        }
    } else {
        for failure in value["failures"].as_array().unwrap() {
            let path = failure["path"].as_str().unwrap();
            let i: usize = path["src/c".len()..path.len() - ".js".len()]
                .parse()
                .unwrap();
            errors.insert(i, failure["error"].to_string());
        }
    }
    Outcome {
        tree: tree(h.target.path()),
        failed: errors.keys().copied().collect(),
        errors,
    }
}

fn tree(root: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                files.insert(relative, fs::read_to_string(&path).unwrap());
            }
        }
    }
    files
}

fn label(cx: &mut PropCx, plan: &Plan) {
    cx.collect(&format!("{} callbacks", plan.callbacks.len()));
    cx.collect(if clashing_pairs(plan).is_empty() {
        "no clash"
    } else {
        "a clash"
    });
    if plan.callbacks.iter().any(|c| c.throws_after.is_some()) {
        cx.collect("a callback throws");
    }
}

// ---------------------------------------------------------------------------
// The rules

#[test]
fn the_final_tree_is_the_same_for_every_finish_order() {
    property(
        gen::tuple((plan(), waits(), waits())),
        |cx, (plan, first, second)| {
            label(cx, &plan);
            let a = run(&plan, None, &first, None);
            let b = run(&plan, None, &second, None);
            prop_assert_eq!(&a.tree, &b.tree);
            prop_assert_eq!(&a.failed, &b.failed);
        },
    )
    .runs(RUNS)
    .check();
}

#[test]
#[ignore = "fails: engine bug 1 in REPORT.md (with concurrency, the order commits happen in decides the text)"]
fn with_concurrency_the_final_tree_is_the_same_for_every_finish_order() {
    property(
        gen::tuple((plan(), waits(), waits())),
        |cx, (plan, first, second)| {
            label(cx, &plan);
            let n = Some(plan.callbacks.len());
            let a = run(&plan, n, &first, None);
            let b = run(&plan, n, &second, None);
            prop_assert_eq!(&a.tree, &b.tree, "waits {:?} then {:?}", first, second);
            prop_assert_eq!(&a.failed, &b.failed);
        },
    )
    .runs(RUNS)
    .check();
}

/// A callback that failed left nothing behind: running only the callbacks
/// that succeeded gives the same tree, and none of them fails.
#[test]
fn a_failed_callback_keeps_none_of_its_commits() {
    property(gen::tuple((plan(), waits())), |cx, (plan, waits)| {
        label(cx, &plan);
        let all = run(&plan, None, &waits, None);
        cx.collect(&format!("{} failed", all.failed.len()));
        let succeeded: BTreeSet<usize> = (0..plan.callbacks.len())
            .filter(|i| !all.failed.contains(i))
            .collect();
        let alone = run(&plan, None, &waits, Some(&succeeded));
        prop_assert_eq!(&alone.errors, &BTreeMap::new());
        prop_assert_eq!(&all.tree, &alone.tree, "failed: {:?}", all.errors);
    })
    .runs(RUNS)
    .check();
}

#[test]
#[ignore = "fails: engine bug 2 in REPORT.md (a change is checked for clashes against one other change only)"]
fn a_real_clash_fails_both_callbacks() {
    property(gen::tuple((plan(), waits())), |cx, (plan, waits)| {
        label(cx, &plan);
        let outcome = run(&plan, None, &waits, None);
        for (i, j) in clashing_pairs(&plan) {
            prop_assert!(
                outcome.failed.contains(&i) && outcome.failed.contains(&j),
                "callbacks {} and {} clash; failed: {:?}",
                i,
                j,
                outcome.errors
            );
        }
    })
    .runs(RUNS)
    .check();
}

#[test]
fn a_callback_in_no_clash_does_not_fail() {
    property(gen::tuple((plan(), waits())), |cx, (plan, waits)| {
        label(cx, &plan);
        let outcome = run(&plan, None, &waits, None);
        let clashing: BTreeSet<usize> = clashing_pairs(&plan)
            .into_iter()
            .flat_map(|(i, j)| [i, j])
            .collect();
        for (i, callback) in plan.callbacks.iter().enumerate() {
            if callback.throws_after.is_none() && !clashing.contains(&i) {
                prop_assert!(
                    !outcome.failed.contains(&i),
                    "callback {} clashes with none; failed: {:?}",
                    i,
                    outcome.errors
                );
            }
        }
    })
    .runs(RUNS)
    .check();
}
