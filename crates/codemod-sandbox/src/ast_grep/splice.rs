//! Applying a `commitEdits` list. Edits from `codemod/ast-edit` compose: an
//! edit inside the node a template copied lands in the copy. Any other two
//! edits that overlap are an error, unless the codemod asked for the first
//! of them to win.

/// Where an edit's text holds a copy of the document's `from` range. The copy
/// starts at byte `at` of the edit's text and is `len` bytes long. Each of its
/// lines after the first lost up to `dedent` leading spaces or tabs and gained
/// `indent`, so it sits at the template's indentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hole {
    pub from: (usize, usize),
    pub at: usize,
    pub len: usize,
    pub dedent: usize,
    pub indent: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpliceEdit {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub holes: Vec<Hole>,
    /// The script line that made the edit, for an edit from ast-edit.
    pub origin: Option<String>,
}

/// What two edits that overlap do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Overlaps {
    #[default]
    Error,
    /// The first of the two is applied and the other dropped, as before 2.1.
    FirstWins,
}

/// The output of [`splice`] and the part of it each ast-edit edit wrote.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Spliced {
    pub text: String,
    pub origins: Vec<(usize, usize, String)>,
}

/// Apply `edits`, positions in document bytes, to `old`, the text that starts
/// at document byte `offset`.
pub fn splice(
    old: &str,
    offset: usize,
    edits: Vec<SpliceEdit>,
    overlaps: Overlaps,
) -> Result<Spliced, String> {
    for edit in &edits {
        let inside =
            edit.start >= offset && edit.end >= edit.start && edit.end - offset <= old.len();
        if !inside
            || !old.is_char_boundary(edit.start - offset)
            || !old.is_char_boundary(edit.end - offset)
        {
            return Err(format!(
                "commitEdits: the edit at {}..{} is outside this node ({offset}..{}); commit edits on a node that contains them, such as the root",
                edit.start,
                edit.end,
                offset + old.len()
            ));
        }
        for hole in &edit.holes {
            let fits = hole.at + hole.len <= edit.text.len()
                && edit.text.is_char_boundary(hole.at)
                && edit.text.is_char_boundary(hole.at + hole.len);
            if !fits {
                return Err(format!(
                    "commitEdits: the edit at {}..{} copies a node to bytes {}..{} of a {}-byte text",
                    edit.start,
                    edit.end,
                    hole.at,
                    hole.at + hole.len,
                    edit.text.len()
                ));
            }
        }
    }
    let parents = innermost_holes(&edits);
    copy_cycle(&edits, &parents)?;
    let top: Vec<usize> = (0..edits.len()).filter(|&i| parents[i].is_none()).collect();
    let doc = Doc {
        old,
        offset,
        edits: &edits,
        parents: &parents,
        overlaps,
    };
    doc.apply((offset, offset + old.len()), &top)
}

/// One edit as it lands: an ast-edit edit with the edits inside its copies
/// applied, so it has no holes left. Positions are in the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub start: usize,
    pub end: usize,
    pub text: String,
    /// The part of `text` each ast-edit edit wrote, relative to `text`.
    pub origins: Vec<(usize, usize, String)>,
}

/// The edits [`splice`] would apply to the whole of `old`, each with what
/// lands inside it, in document order: what a workspace commit merges with
/// other callbacks' edits.
pub fn resolve(
    old: &str,
    edits: Vec<SpliceEdit>,
    overlaps: Overlaps,
) -> Result<Vec<Resolved>, String> {
    // The same checks, and nothing kept: only the edits are wanted.
    splice(old, 0, edits.clone(), overlaps)?;
    let parents = innermost_holes(&edits);
    let top: Vec<usize> = (0..edits.len()).filter(|&i| parents[i].is_none()).collect();
    let doc = Doc {
        old,
        offset: 0,
        edits: &edits,
        parents: &parents,
        overlaps,
    };
    doc.landed((0, old.len()), &top)?
        .into_iter()
        .map(|i| {
            let rendered = doc.render(i)?;
            let edit = &edits[i];
            let mut origins = Vec::new();
            if let Some(origin) = &edit.origin {
                origins.push((0, rendered.text.len(), origin.clone()));
            }
            origins.extend(rendered.origins);
            Ok(Resolved {
                start: edit.start,
                end: edit.end,
                text: rendered.text,
                origins,
            })
        })
        .collect()
}

/// `old` with `edits` applied, which must not overlap: [`resolve`]'s output,
/// or several of them merged. Origins are in the result.
pub fn apply_resolved(old: &str, edits: &[Resolved]) -> Spliced {
    let mut out = Spliced::default();
    let mut done = 0;
    for edit in edits {
        out.text.push_str(&old[done..edit.start]);
        let at = out.text.len();
        out.origins.extend(
            edit.origins
                .iter()
                .map(|(s, e, o)| (s + at, e + at, o.clone())),
        );
        out.text.push_str(&edit.text);
        done = edit.end;
    }
    out.text.push_str(&old[done..]);
    out
}

/// Edits that copy each other's nodes (`a` replaced with a copy of `b` and
/// `b` with a copy of `a`): each would land inside the other, so neither
/// would land. An error, rather than keeping neither.
fn copy_cycle(edits: &[SpliceEdit], parents: &[Option<(usize, usize)>]) -> Result<(), String> {
    for start in 0..edits.len() {
        let mut at = start;
        for _ in 0..edits.len() {
            let Some((parent, _)) = parents[at] else {
                break;
            };
            if parent == start {
                let (a, b) = (&edits[start], &edits[at]);
                return Err(format!(
                    "commitEdits: the edits at {}..{} and {}..{} each copy a node the other replaces, so neither can land. Replace the node around both once, with a template that holds both copies",
                    a.start, a.end, b.start, b.end
                ));
            }
            at = parent;
        }
    }
    Ok(())
}

/// For each edit, the edit and hole whose copy it falls in, the smallest
/// such copy when copies nest.
fn innermost_holes(edits: &[SpliceEdit]) -> Vec<Option<(usize, usize)>> {
    edits
        .iter()
        .enumerate()
        .map(|(child, edit)| {
            let mut best: Option<((usize, usize), usize)> = None;
            for (parent, other) in edits.iter().enumerate() {
                if parent == child {
                    continue;
                }
                for (index, hole) in other.holes.iter().enumerate() {
                    let (from, to) = hole.from;
                    let inside = from <= edit.start && edit.end <= to;
                    // An edit can't fall in a copy of its own range.
                    let itself = (edit.start, edit.end) == (other.start, other.end);
                    if inside && !itself && best.is_none_or(|(_, size)| to - from < size) {
                        best = Some(((parent, index), to - from));
                    }
                }
            }
            best.map(|(at, _)| at)
        })
        .collect()
}

struct Doc<'a> {
    old: &'a str,
    offset: usize,
    edits: &'a [SpliceEdit],
    parents: &'a [Option<(usize, usize)>],
    overlaps: Overlaps,
}

impl Doc<'_> {
    /// Which of the edits `inside` the document's `range` land, in order:
    /// an edit that overlaps one before it is an error, or dropped.
    ///
    /// Edits go by start, then in the order they were made, as in 2.1: an
    /// insert made after a replace at the same place starts inside it, so it
    /// overlaps; one made before it lands in front.
    fn landed(&self, range: (usize, usize), inside: &[usize]) -> Result<Vec<usize>, String> {
        let mut order = inside.to_vec();
        order.sort_by_key(|&i| (self.edits[i].start, i));
        let mut landed = Vec::new();
        let mut done = range.0;
        let mut last: Option<usize> = None;
        for i in order {
            let edit = &self.edits[i];
            if edit.start < done {
                let before = &self.edits[last.expect("an edit was applied before")];
                let same =
                    (before.start, before.end, &before.text) == (edit.start, edit.end, &edit.text);
                if same || self.overlaps == Overlaps::FirstWins {
                    continue;
                }
                return Err(overlap_error(before, edit));
            }
            landed.push(i);
            done = edit.end;
            last = Some(i);
        }
        Ok(landed)
    }

    /// The document's `range` with the edits `inside` it applied.
    fn apply(&self, range: (usize, usize), inside: &[usize]) -> Result<Spliced, String> {
        let mut out = Spliced::default();
        let mut done = range.0;
        for i in self.landed(range, inside)? {
            let edit = &self.edits[i];
            out.text.push_str(self.slice(done, edit.start));
            let rendered = self.render(i)?;
            let at = out.text.len();
            if let Some(origin) = &edit.origin {
                out.origins
                    .push((at, at + rendered.text.len(), origin.clone()));
            }
            out.origins.extend(
                rendered
                    .origins
                    .into_iter()
                    .map(|(s, e, o)| (s + at, e + at, o)),
            );
            out.text.push_str(&rendered.text);
            done = edit.end;
        }
        out.text.push_str(self.slice(done, range.1));
        Ok(out)
    }

    /// An edit's text with each copy rebuilt from the document with the
    /// edits inside it.
    fn render(&self, i: usize) -> Result<Spliced, String> {
        let edit = &self.edits[i];
        let mut holes: Vec<(usize, &Hole)> = edit.holes.iter().enumerate().collect();
        holes.sort_by_key(|(_, hole)| hole.at);
        let mut out = Spliced::default();
        let mut done = 0;
        for (index, hole) in holes {
            // A node the template copies twice gets the edits inside it in
            // every copy: holes of the same range share their children.
            let children: Vec<usize> = (0..self.edits.len())
                .filter(|&c| {
                    self.parents[c].is_some_and(|(parent, j)| {
                        parent == i && (j == index || edit.holes[j].from == hole.from)
                    })
                })
                .collect();
            if children.is_empty() || hole.at < done {
                continue;
            }
            out.text.push_str(&edit.text[done..hole.at]);
            let copy = self.apply(hole.from, &children)?;
            let at = out.text.len();
            let (text, origins) = reindent(&copy, hole.dedent, &hole.indent);
            out.origins
                .extend(origins.into_iter().map(|(s, e, o)| (s + at, e + at, o)));
            out.text.push_str(&text);
            done = hole.at + hole.len;
        }
        out.text.push_str(&edit.text[done..]);
        Ok(out)
    }

    fn slice(&self, from: usize, to: usize) -> &str {
        &self.old[from - self.offset..to - self.offset]
    }
}

fn overlap_error(before: &SpliceEdit, edit: &SpliceEdit) -> String {
    let origins: String = [&before.origin, &edit.origin]
        .iter()
        .filter_map(|origin| origin.as_deref())
        .map(|origin| format!(" (from {origin})"))
        .collect();
    let preview = |text: &str| {
        let line = text.lines().next().unwrap_or_default();
        let short: String = line.chars().take(30).collect();
        format!(
            "{short:?}{}",
            if short.len() < text.len() { "..." } else { "" }
        )
    };
    format!(
        "commitEdits: edits overlap at {}..{} ({}) and {}..{} ({}){origins}. Each place takes one edit: skip matches inside another match (find them with .inside()), or copy the inner node with a codemod/ast-edit template hole so the inner edit lands in the copy. If the first edit is always the one you want, pass {{ overlaps: \"first-wins\" }}",
        before.start,
        before.end,
        preview(&before.text),
        edit.start,
        edit.end,
        preview(&edit.text),
    )
}

/// Move the lines of `copy` after its first: strip up to `dedent` leading
/// spaces or tabs and add `indent` to each line that isn't blank. Origins move
/// with their text.
fn reindent(copy: &Spliced, dedent: usize, indent: &str) -> (String, Vec<(usize, usize, String)>) {
    let mut text = String::with_capacity(copy.text.len());
    // Per line: where it starts in the copy, how many bytes it lost, and
    // where what's left of it starts in the result.
    let mut lines: Vec<(usize, usize, usize)> = Vec::new();
    let mut at = 0;
    for (n, line) in copy.text.split_inclusive('\n').enumerate() {
        let stripped = if n == 0 {
            0
        } else {
            line.bytes()
                .take(dedent)
                .take_while(|b| *b == b' ' || *b == b'\t')
                .count()
        };
        let rest = &line[stripped..];
        if n > 0 && !rest.trim().is_empty() {
            text.push_str(indent);
        }
        lines.push((at, stripped, text.len()));
        text.push_str(rest);
        at += line.len();
    }
    let map = |offset: usize| match lines.iter().rev().find(|line| line.0 <= offset) {
        Some(&(start, stripped, to)) => to + (offset - start).saturating_sub(stripped),
        None => offset,
    };
    let origins = copy
        .origins
        .iter()
        .map(|(s, e, o)| (map(*s), map(*e), o.clone()))
        .collect();
    (text, origins)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(start: usize, end: usize, text: &str) -> SpliceEdit {
        SpliceEdit {
            start,
            end,
            text: text.into(),
            holes: vec![],
            origin: None,
        }
    }

    fn templated(
        start: usize,
        end: usize,
        text: &str,
        holes: Vec<Hole>,
        origin: &str,
    ) -> SpliceEdit {
        SpliceEdit {
            start,
            end,
            text: text.into(),
            holes,
            origin: Some(origin.into()),
        }
    }

    fn hole(from: (usize, usize), at: usize, len: usize) -> Hole {
        Hole {
            from,
            at,
            len,
            dedent: 0,
            indent: String::new(),
        }
    }

    #[test]
    fn an_edit_inside_a_copied_node_lands_in_the_copy() {
        let old = "render(app(x), el)";
        // render($A, $B) -> createRoot($B).render($A)
        let outer = templated(
            0,
            18,
            "createRoot(el).render(app(x))",
            vec![hole((7, 13), 22, 6), hole((15, 17), 11, 2)],
            "t.ts:1",
        );
        let inner = templated(11, 12, "y", vec![], "t.ts:2");
        let out = splice(old, 0, vec![outer, inner], Overlaps::Error).unwrap();
        assert_eq!(out.text, "createRoot(el).render(app(y))");
    }

    #[test]
    fn an_edit_inside_a_node_copied_twice_lands_in_both_copies() {
        let old = "f(x)";
        // f($X) -> g($X, $X), and x -> y
        let outer = templated(
            0,
            4,
            "g(x, x)",
            vec![hole((2, 3), 2, 1), hole((2, 3), 5, 1)],
            "t.ts:1",
        );
        let inner = plain(2, 3, "y");
        let out = splice(old, 0, vec![outer.clone(), inner.clone()], Overlaps::Error).unwrap();
        assert_eq!(out.text, "g(y, y)");
        let resolved = resolve(old, vec![outer, inner], Overlaps::Error).unwrap();
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].text, "g(y, y)");
    }

    #[test]
    fn edits_that_copy_each_other_s_nodes_throw_instead_of_vanishing() {
        let old = "a; b;";
        // a -> copy of b, b -> copy of a
        let first = templated(0, 1, "b", vec![hole((3, 4), 0, 1)], "t.ts:1");
        let second = templated(3, 4, "a", vec![hole((0, 1), 0, 1)], "t.ts:2");
        let error =
            splice(old, 0, vec![first.clone(), second.clone()], Overlaps::Error).unwrap_err();
        assert!(
            error.contains("each copy a node the other replaces"),
            "{error}"
        );
        assert!(resolve(old, vec![first, second], Overlaps::FirstWins).is_err());
    }

    #[test]
    fn edits_that_cross_an_edge_throw_and_name_their_templates() {
        let error = splice(
            "a + b",
            0,
            vec![
                templated(0, 3, "x", vec![], "t.ts:1"),
                templated(2, 5, "y", vec![], "t.ts:2"),
            ],
            Overlaps::Error,
        )
        .unwrap_err();
        assert!(
            error.contains("overlap") && error.contains("t.ts:1") && error.contains("t.ts:2"),
            "{error}"
        );
    }

    #[test]
    fn edits_that_overlap_throw() {
        let error = splice(
            "moment(moment(x))",
            0,
            vec![plain(0, 17, "a"), plain(7, 16, "b")],
            Overlaps::Error,
        );
        assert!(error
            .unwrap_err()
            .contains("edits overlap at 0..17 (\"a\") and 7..16 (\"b\")"));
    }

    #[test]
    fn the_same_edit_twice_is_not_an_overlap() {
        let out = splice(
            "a = 1;",
            0,
            vec![plain(4, 5, "2"), plain(4, 5, "2")],
            Overlaps::Error,
        );
        assert_eq!(out.unwrap().text, "a = 2;");
    }

    #[test]
    fn first_wins_keeps_the_first_of_two_edits_that_overlap() {
        let edits = vec![plain(14, 15, "2"), plain(10, 11, "b"), plain(10, 12, "x")];
        assert_eq!(
            splice("a = 1;", 10, edits, Overlaps::FirstWins)
                .unwrap()
                .text,
            "b = 2;"
        );
    }

    /// mocha-to-node-test-runner replaces `done` with `t, done`, then inserts
    /// `t, ` at the start of the parameters. 2.1 dropped the insert; 2.2.0
    /// before the fix sorted inserts first and wrote `(t, t, done)`.
    #[test]
    fn an_insert_made_after_a_replace_at_the_same_place_overlaps_it() {
        let old = "it('a', (done) => {})";
        let at = old.find("done").unwrap();
        let edits = vec![plain(at, at + 4, "t, done"), plain(at, at, "t, ")];
        assert_eq!(
            splice(old, 0, edits.clone(), Overlaps::FirstWins)
                .unwrap()
                .text,
            "it('a', (t, done) => {})"
        );
        let error = splice(old, 0, edits, Overlaps::Error).unwrap_err();
        assert!(error.contains("edits overlap at 9..13"), "{error}");
    }

    #[test]
    fn an_insert_made_before_a_replace_at_the_same_place_lands_in_front() {
        let old = "f(a)";
        let edits = vec![plain(2, 2, "x, "), plain(2, 3, "b")];
        for overlaps in [Overlaps::Error, Overlaps::FirstWins] {
            assert_eq!(
                splice(old, 0, edits.clone(), overlaps).unwrap().text,
                "f(x, b)"
            );
        }
    }

    /// 2.1.2's `splice_edits`, as it was: what `{ overlaps: "first-wins" }`
    /// must reproduce for plain edits.
    fn splice_2_1_2(old: &str, offset: usize, mut edits: Vec<(usize, usize, String)>) -> String {
        edits.sort_by_key(|(start, _, _)| *start);
        let mut text = String::with_capacity(old.len());
        let mut done = 0;
        for (start, end, inserted) in edits {
            let (from, to) = (start - offset, end - offset);
            if done > from {
                continue;
            }
            text.push_str(&old[done..from]);
            text.push_str(&inserted);
            done = to;
        }
        text.push_str(&old[done..]);
        text
    }

    #[test]
    fn first_wins_gives_what_2_1_2_gave() {
        let old = "abcdefg";
        let offset = 3;
        // A fixed pseudo-random sequence: every run checks the same lists.
        let mut seed: u64 = 0x2_1_2;
        let mut next = |below: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % below
        };
        for _ in 0..20_000 {
            let count = next(6);
            let edits: Vec<(usize, usize, String)> = (0..count)
                .map(|n| {
                    let start = next(old.len() + 1);
                    let end = start + next(old.len() + 1 - start);
                    let end = if next(3) == 0 { start } else { end };
                    (offset + start, offset + end, format!("<{n}>"))
                })
                .collect();
            let ours = splice(
                old,
                offset,
                edits.iter().map(|(s, e, t)| plain(*s, *e, t)).collect(),
                Overlaps::FirstWins,
            )
            .unwrap()
            .text;
            assert_eq!(ours, splice_2_1_2(old, offset, edits.clone()), "{edits:?}");
            // commitChanges goes through resolve.
            let at_zero: Vec<SpliceEdit> = edits
                .iter()
                .map(|(s, e, t)| plain(s - offset, e - offset, t))
                .collect();
            let resolved = resolve(old, at_zero, Overlaps::FirstWins).unwrap();
            assert_eq!(apply_resolved(old, &resolved).text, ours, "{edits:?}");
        }
    }

    #[test]
    fn a_copy_takes_the_indentation_of_its_new_place() {
        let old = "if (a) {\n  run();\n}";
        let mut copy = hole((0, 19), 13, 19);
        copy.dedent = 0;
        copy.indent = "  ".into();
        let outer = templated(
            0,
            19,
            "function f() if (a) {\n  run();\n}",
            vec![copy],
            "t.ts:1",
        );
        let inner = templated(11, 14, "go", vec![], "t.ts:2");
        let out = splice(old, 0, vec![outer, inner], Overlaps::Error).unwrap();
        assert_eq!(out.text, "function f() if (a) {\n    go();\n  }");
        let (s, e, _) = out.origins.iter().find(|o| o.2 == "t.ts:2").unwrap();
        assert_eq!(&out.text[*s..*e], "go");
    }

    #[test]
    fn resolving_gives_each_edit_with_what_lands_in_its_copies() {
        let old = "render(app(x), el); y;";
        let outer = templated(
            0,
            18,
            "createRoot(el).render(app(x))",
            vec![hole((7, 13), 22, 6), hole((15, 17), 11, 2)],
            "t.ts:1",
        );
        let inner = templated(11, 12, "z", vec![], "t.ts:2");
        let after = plain(20, 21, "w");
        let resolved = resolve(old, vec![after, outer, inner], Overlaps::Error).unwrap();
        let landed: Vec<_> = resolved
            .iter()
            .map(|r| (r.start, r.end, r.text.as_str()))
            .collect();
        assert_eq!(
            landed,
            [(0, 18, "createRoot(el).render(app(z))"), (20, 21, "w")]
        );
        assert_eq!(
            apply_resolved(old, &resolved).text,
            "createRoot(el).render(app(z)); w;"
        );
    }
}
