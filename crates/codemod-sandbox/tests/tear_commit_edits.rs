//! Property tests for `commitEdits` (tear-pbt): random text, random edits
//! (replace, insert before, insert after, remove, the same edit twice) on the
//! root or on a node inside it. Each test checks one rule.
//!
//! Runs 300 cases per rule. Nightly, `PBT_PROFILE=nightly PBT_MAX_RUNS=5000`
//! runs more with no time limit. A failure prints `PBT_REPLAY=tpbt1_…`, which
//! replays it exactly.

use codemod_sandbox::matchers::splice_edits_with;
use tear_pbt::prelude::*;

const RUNS: usize = 300;

/// `(start, end, text)` in document bytes, as `node.replace()` makes them.
type Edit = (usize, usize, String);

#[derive(Clone, Debug)]
struct Case {
    doc: String,
    /// The node the edits are committed on: `doc[node.0..node.1]`.
    node: (usize, usize),
    edits: Vec<Edit>,
}

impl Case {
    fn old(&self) -> &str {
        &self.doc[self.node.0..self.node.1]
    }

    fn commit(&self, edits: &[Edit], overlaps: &str) -> Result<String, String> {
        splice_edits_with(self.old(), self.node.0, edits.to_vec(), Some(overlaps))
    }
}

/// What a codemod asks for, in boundary indexes of the node (so every
/// position is a char boundary, and positions collide often).
#[derive(Clone, Debug)]
enum Op {
    Replace(usize, usize, &'static str),
    InsertBefore(usize, usize, &'static str),
    InsertAfter(usize, usize, &'static str),
    Remove(usize, usize),
    /// The edit made `n` edits ago, made again.
    Again(usize),
    /// An edit outside the node: on another node's text.
    Outside(usize),
}

const CHARS: [char; 6] = ['a', 'b', ' ', '\n', 'é', '😀'];
const TEXTS: [&str; 4] = ["", "x", "yy", "é"];
const INSERTS: [&str; 3] = ["x", "yy", "é"];

fn op(outside: bool) -> Gen<Op> {
    let at = || gen::usize_range(0..=8);
    let mut ops = vec![
        (
            4,
            gen::tuple((at(), at(), gen::constant_from(TEXTS)))
                .map(|(a, b, t)| Op::Replace(a, b, t)),
        ),
        (
            2,
            gen::tuple((at(), at(), gen::constant_from(INSERTS)))
                .map(|(a, b, t)| Op::InsertBefore(a, b, t)),
        ),
        (
            2,
            gen::tuple((at(), at(), gen::constant_from(INSERTS)))
                .map(|(a, b, t)| Op::InsertAfter(a, b, t)),
        ),
        (2, gen::tuple((at(), at())).map(|(a, b)| Op::Remove(a, b))),
        (1, gen::usize_range(1..=3).map(Op::Again)),
    ];
    if outside {
        ops.push((1, at().map(Op::Outside)));
    }
    gen::frequency(ops)
}

/// A document, a node in it (the whole document half the time, as
/// `root.commitEdits`), and edits on it.
fn case(outside: bool) -> Gen<Case> {
    let doc =
        gen::vec(gen::constant_from(CHARS), 0..=10).map(|c| c.into_iter().collect::<String>());
    let node = gen::tuple((
        gen::bool(),
        gen::usize_range(0..=10),
        gen::usize_range(0..=10),
    ));
    gen::tuple((doc, node, gen::vec(op(outside), 0..=6))).map(|(doc, (root, a, b), ops)| {
        let bounds: Vec<usize> = doc
            .char_indices()
            .map(|(i, _)| i)
            .chain([doc.len()])
            .collect();
        let pick = |i: usize| bounds[i.min(bounds.len() - 1)];
        let node = if root {
            (0, doc.len())
        } else {
            let (a, b) = (pick(a), pick(b));
            (a.min(b), a.max(b))
        };
        // Positions inside the node, by boundary index.
        let inner: Vec<usize> = bounds
            .iter()
            .copied()
            .filter(|&p| node.0 <= p && p <= node.1)
            .collect();
        let at = |i: usize| inner[i.min(inner.len() - 1)];
        let range = |a: usize, b: usize| {
            let (a, b) = (at(a), at(b));
            (a.min(b), a.max(b))
        };
        let mut edits: Vec<Edit> = Vec::new();
        for op in ops {
            let edit = match op {
                Op::Replace(a, b, t) => {
                    let (s, e) = range(a, b);
                    (s, e, t.to_string())
                }
                Op::InsertBefore(a, b, t) => (range(a, b).0, range(a, b).0, t.to_string()),
                Op::InsertAfter(a, b, t) => (range(a, b).1, range(a, b).1, t.to_string()),
                Op::Remove(a, b) => {
                    let (s, e) = range(a, b);
                    (s, e, String::new())
                }
                Op::Again(n) if n <= edits.len() => edits[edits.len() - n].clone(),
                Op::Again(_) => continue,
                // One byte past the node's end, or before its start.
                Op::Outside(i) if i % 2 == 0 => (node.1 + 1, node.1 + 1, "o".into()),
                Op::Outside(_) if node.0 > 0 => (node.0 - 1, node.0, "o".into()),
                Op::Outside(_) => continue,
            };
            edits.push(edit);
        }
        Case { doc, node, edits }
    })
}

/// Whether edit `b`, made after edit `a`, takes a place `a` takes:
///
/// - two replacements that share a byte;
/// - an insertion strictly inside a replacement;
/// - an insertion at the start of a replacement made before it (an insert
///   made first lands in front; made after, it would land inside).
///
/// The same edit made twice is one edit. Two insertions never overlap.
fn overlap(a: &Edit, b: &Edit) -> bool {
    if a == b {
        return false;
    }
    let insert = |e: &Edit| e.0 == e.1;
    match (insert(a), insert(b)) {
        (true, true) => false,
        (false, false) => a.0.max(b.0) < a.1.min(b.1),
        (true, false) => a.0 > b.0 && a.0 < b.1,
        (false, true) => b.0 >= a.0 && b.0 < a.1,
    }
}

fn any_overlap(edits: &[Edit]) -> bool {
    edits
        .iter()
        .enumerate()
        .any(|(i, a)| edits[i + 1..].iter().any(|b| overlap(a, b)))
}

/// 2.1.2's `splice_edits` as it was released (tag codemod-cli@2.1.2,
/// crates/codemod-sandbox/src/ast_grep/sg_node.rs, lines 1376-1406): edits
/// sorted by start (a stable sort, so ties keep the order they were made in),
/// and an edit that starts before the end of the last one applied dropped.
fn splice_2_1_2(
    old: &str,
    offset: usize,
    mut edits: Vec<(usize, usize, String)>,
) -> Result<String, String> {
    edits.sort_by_key(|(start, _, _)| *start);
    let mut text = String::with_capacity(old.len());
    let mut done = 0;
    for (start, end, inserted) in edits {
        let inside = start >= offset && end >= start && end - offset <= old.len();
        let (from, to) = (start.wrapping_sub(offset), end.wrapping_sub(offset));
        if !inside || !old.is_char_boundary(from) || !old.is_char_boundary(to) {
            return Err(format!("the edit at {start}..{end} is outside this node"));
        }
        if done > from {
            continue;
        }
        text.push_str(&old[done..from]);
        text.push_str(&inserted);
        done = to;
    }
    text.push_str(&old[done..]);
    Ok(text)
}

fn label(cx: &mut PropCx, case: &Case) {
    cx.collect(if case.node == (0, case.doc.len()) {
        "root"
    } else {
        "inner node"
    });
    cx.collect(if any_overlap(&case.edits) {
        "edits overlap"
    } else {
        "no overlap"
    });
}

#[test]
fn strict_mode_throws_exactly_when_two_edits_overlap() {
    property(case(false), |cx, case| {
        label(cx, &case);
        let result = case.commit(&case.edits, "error");
        prop_assert_eq!(
            result.is_err(),
            any_overlap(&case.edits),
            "commitEdits gave {:?}",
            result
        );
    })
    .runs(RUNS)
    .check();
}

#[test]
fn edits_that_do_not_overlap_give_the_same_text_in_any_order() {
    let shuffled = gen::tuple((case(false), gen::vec(gen::u32_range(0..=1000), 6)));
    property(shuffled, |cx, (case, keys)| {
        // Keep the edits that overlap none kept before, and that can't
        // overlap whatever the order: two edits starting at one place,
        // one of them an insertion, land in the order they were made.
        let mut kept: Vec<Edit> = Vec::new();
        for edit in &case.edits {
            let tied = kept
                .iter()
                .any(|k| k != edit && k.0 == edit.0 && (k.0 == k.1 || edit.0 == edit.1));
            if !tied && !kept.iter().any(|k| overlap(k, edit) || overlap(edit, k)) {
                kept.push(edit.clone());
            }
        }
        cx.collect(&format!("{} edits", kept.len()));
        let mut order: Vec<usize> = (0..kept.len()).collect();
        order.sort_by_key(|&i| keys[i]);
        let shuffled: Vec<Edit> = order.iter().map(|&i| kept[i].clone()).collect();
        for overlaps in ["error", "first-wins"] {
            let made = case.commit(&kept, overlaps);
            prop_assert!(made.is_ok(), "{overlaps}: {:?}", made);
            prop_assert_eq!(
                case.commit(&shuffled, overlaps),
                made,
                "{overlaps}, in the order {:?}",
                shuffled
            );
        }
    })
    .runs(RUNS)
    .check();
}

#[test]
fn first_wins_gives_what_2_1_2_gave() {
    property(case(true), |cx, case| {
        label(cx, &case);
        let ours = case.commit(&case.edits, "first-wins");
        let theirs = splice_2_1_2(case.old(), case.node.0, case.edits.clone());
        match (&ours, &theirs) {
            (Ok(ours), Ok(theirs)) => prop_assert_eq!(ours, theirs),
            (Err(_), Err(_)) => {}
            _ => prop_assert!(false, "2.2 gave {:?}, 2.1.2 gave {:?}", ours, theirs),
        }
    })
    .runs(RUNS)
    .check();
}

#[test]
fn strict_mode_gives_what_first_wins_gives_when_it_succeeds() {
    property(case(false), |cx, case| {
        label(cx, &case);
        if let Ok(strict) = case.commit(&case.edits, "error") {
            prop_assert_eq!(Ok(strict), case.commit(&case.edits, "first-wins"));
        }
    })
    .runs(RUNS)
    .check();
}
