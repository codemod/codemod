//! The check before an edited file is written: an edit that adds a syntax
//! error fails that file, with where the error is and, for code from
//! `codemod/ast-edit`, the template that wrote it.

use std::cell::RefCell;
use std::collections::VecDeque;

/// Output of recent `commitEdits` calls on this thread, with the part each
/// ast-edit edit wrote, so a failed check can name the template.
type Commit = (String, Vec<(usize, usize, String)>);

thread_local! {
    static COMMITTED: RefCell<VecDeque<Commit>> = const { RefCell::new(VecDeque::new()) };
}

/// How many commits are kept: a callback writes what it committed last.
const KEPT: usize = 8;

/// A root as `commitEdits` found it, with the edits it committed: the check
/// of the text it returned reparses only what those edits changed.
#[cfg(feature = "native")]
struct Primed {
    after: String,
    root: super::sg_node::NativeRoot,
    edits: Vec<super::splice::SpliceEdit>,
    overlaps: super::splice::Overlaps,
}

#[cfg(feature = "native")]
thread_local! {
    static PRIMED: RefCell<VecDeque<Primed>> = const { RefCell::new(VecDeque::new()) };
    static PARSER: RefCell<tree_sitter::Parser> = RefCell::new(tree_sitter::Parser::new());
}

/// Keep what `commitEdits` on a root started from and did, so the check of
/// `after`, the text it returned, can reparse only what changed.
#[cfg(feature = "native")]
pub(crate) fn prime(
    after: &str,
    root: &super::sg_node::NativeRoot,
    edits: Vec<super::splice::SpliceEdit>,
    overlaps: super::splice::Overlaps,
) {
    PRIMED.with(|primed| {
        let mut primed = primed.borrow_mut();
        if primed.len() == KEPT {
            primed.pop_front();
        }
        primed.push_back(Primed {
            after: after.to_string(),
            root: root.clone(),
            edits,
            overlaps,
        });
    });
}

/// Whether `text`, which a recent commit returned, parses as `language`
/// without errors: its root's tree, edited and reparsed. `None` when no
/// commit returned it.
#[cfg(feature = "native")]
fn primed_is_clean(language: &str, text: &str) -> Option<bool> {
    use ast_grep_core::tree_sitter::LanguageExt;
    use tree_sitter::{InputEdit, Point};

    let language: crate::sandbox::engine::codemod_lang::CodemodLang = language.parse().ok()?;
    let Primed {
        root,
        edits,
        overlaps,
        ..
    } = PRIMED.with(|primed| {
        let mut primed = primed.borrow_mut();
        let at = primed
            .iter()
            .rposition(|primed| primed.after == text && *primed.root.lang() == language)?;
        primed.remove(at)
    })?;
    let old = root.source();
    let landed = super::splice::resolve(old, edits, overlaps).ok()?;
    // Where `bytes` of `old` end, from `at`: rows and byte columns.
    let advance = |at: Point, bytes: &[u8]| match bytes.iter().rposition(|&b| b == b'\n') {
        Some(last) => Point::new(
            at.row + bytes.iter().filter(|&&b| b == b'\n').count(),
            bytes.len() - last - 1,
        ),
        None => Point::new(at.row, at.column + bytes.len()),
    };
    let mut done = (0, Point::new(0, 0));
    let mut input = Vec::with_capacity(landed.len());
    for edit in &landed {
        let start = advance(done.1, &old.as_bytes()[done.0..edit.start]);
        let old_end = advance(start, &old.as_bytes()[edit.start..edit.end]);
        input.push(InputEdit {
            start_byte: edit.start,
            old_end_byte: edit.end,
            new_end_byte: edit.start + edit.text.len(),
            start_position: start,
            old_end_position: old_end,
            new_end_position: advance(start, edit.text.as_bytes()),
        });
        done = (edit.end, old_end);
    }
    let mut tree = root.root().get_doc().tree.clone();
    // Last first, so each edit's positions still hold.
    for edit in input.iter().rev() {
        tree.edit(edit);
    }
    PARSER.with(|parser| {
        let mut parser = parser.borrow_mut();
        parser.set_language(&root.lang().get_ts_language()).ok()?;
        Some(!parser.parse(text, Some(&tree))?.root_node().has_error())
    })
}

pub(crate) fn remember(text: &str, origins: Vec<(usize, usize, String)>) {
    if origins.is_empty() {
        return;
    }
    COMMITTED.with(|committed| {
        let mut committed = committed.borrow_mut();
        if committed.len() == KEPT {
            committed.pop_front();
        }
        committed.push_back((text.to_string(), origins));
    });
}

/// The template that wrote byte `at` of `text`, if it came from a recent commit.
fn origin_at(text: &str, at: usize) -> Option<String> {
    COMMITTED.with(|committed| {
        let committed = committed.borrow();
        let (_, origins) = committed
            .iter()
            .rev()
            .find(|(committed, _)| committed == text)?;
        origins
            .iter()
            .filter(|(start, end, _)| *start <= at && at <= *end)
            .min_by_key(|(start, end, _)| end - start)
            .map(|(_, _, origin)| origin.clone())
    })
}

/// A syntax error in parsed text: where it starts and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SyntaxError {
    at: usize,
    line: usize,
    column: usize,
    what: String,
}

/// Why `after` must not replace `before`: it has more syntax errors. `None`
/// when it doesn't, or when the language can't be parsed here.
#[cfg(feature = "native")]
pub fn new_syntax_error(
    language: Option<&str>,
    path: &str,
    before: &str,
    after: &str,
) -> Option<String> {
    // A file of no known language (a .txt, a README) isn't checked, even
    // when a step's language says how to parse it.
    let extension = std::path::Path::new(path).extension()?.to_str()?;
    let detected = super::utils::detect_language_from_extension(extension).ok()?;
    let language = language.unwrap_or(detected).to_string();
    // A commit's output: reparse only what its edits changed. Clean is the
    // answer; otherwise the full check below finds and names the error.
    if primed_is_clean(&language, after) == Some(true) {
        return None;
    }
    let errors = |text: &str| syntax_errors(&language, text);
    let added = errors(after)?;
    // Most writes parse cleanly: then the file as it was needn't be parsed.
    if added.is_empty() || added.len() <= errors(before)?.len() {
        return None;
    }
    // The first error in what changed, or the first one.
    let prefix = before
        .bytes()
        .zip(after.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let suffix = before
        .bytes()
        .rev()
        .zip(after.bytes().rev())
        .take_while(|(a, b)| a == b)
        .count()
        .min(after.len() - prefix);
    let changed = prefix..=after.len() - suffix;
    let error = added
        .iter()
        .find(|error| changed.contains(&error.at))
        .unwrap_or(&added[0]);
    let mut message = format!(
        "edit produced a syntax error at {}:{} ({})",
        error.line, error.column, error.what
    );
    if let Some(origin) = origin_at(after, error.at) {
        message.push_str(&format!(" from template at {origin}"));
    }
    Some(message)
}

#[cfg(feature = "native")]
fn syntax_errors(language: &str, text: &str) -> Option<Vec<SyntaxError>> {
    let root =
        super::sg_node::SgRootRjs::try_new(language.to_string(), text.to_string(), None, None)
            .ok()?;
    let tree = root.inner.grep.root();
    if !tree.get_inner_node().has_error() {
        return Some(Vec::new());
    }
    let mut cursor = tree.get_inner_node().walk();
    let mut errors = Vec::new();
    loop {
        let node = cursor.node();
        let found = if node.is_missing() {
            Some(format!("missing {:?}", node.kind()))
        } else if node.is_error() {
            let snippet: String = text[node.start_byte()..node.end_byte()]
                .lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(20)
                .collect();
            Some(format!("unexpected {snippet:?}"))
        } else {
            None
        };
        if let Some(what) = found {
            let start = node.start_byte();
            let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
            errors.push(SyntaxError {
                at: start,
                line: node.start_position().row + 1,
                column: text[line_start..start].chars().count() + 1,
                what,
            });
        }
        // Into the node unless it's an error, whose insides are noise.
        if node.is_error() || node.is_missing() || !cursor.goto_first_child() {
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return Some(errors);
                }
            }
        }
    }
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use super::*;

    #[test]
    fn an_edit_that_breaks_the_syntax_names_the_error_and_its_place() {
        let error = new_syntax_error(None, "a.ts", "f(a);\ng(b);\n", "f(a);\ng(b;\n").unwrap();
        assert_eq!(error, "edit produced a syntax error at 2:4 (missing \")\")");
    }

    #[test]
    fn errors_the_file_already_had_are_not_the_edit_s() {
        assert_eq!(new_syntax_error(None, "a.ts", "f(;\n", "g(;\n"), None);
    }

    #[test]
    fn a_file_of_no_known_language_is_not_checked() {
        assert_eq!(new_syntax_error(None, "notes.txt", "a", "a+ (("), None);
        assert_eq!(
            new_syntax_error(Some("typescript"), "notes.txt", "a", "a+ (("),
            None
        );
    }

    fn edit(start: usize, end: usize, text: &str) -> crate::ast_grep::splice::SpliceEdit {
        crate::ast_grep::splice::SpliceEdit {
            start,
            end,
            text: text.into(),
            holes: Vec::new(),
            origin: None,
        }
    }

    fn native_root(text: &str, language: &str) -> super::super::sg_node::NativeRoot {
        use ast_grep_core::tree_sitter::LanguageExt;
        let language: crate::sandbox::engine::codemod_lang::CodemodLang = language.parse().unwrap();
        language.ast_grep(text)
    }

    #[test]
    fn a_commit_that_breaks_the_syntax_fails_the_check_its_tree_primed() {
        use crate::ast_grep::splice::Overlaps;
        let before = "f(a);\ng(b);\n";
        let after = "f(a,\n  c);\ng(b;\n";
        let edits = vec![edit(2, 3, "a,\n  c"), edit(9, 10, "")];
        prime(
            after,
            &native_root(before, "javascript"),
            edits,
            Overlaps::Error,
        );
        let error = new_syntax_error(None, "a.js", before, after).unwrap();
        assert_eq!(error, "edit produced a syntax error at 3:4 (missing \")\")");
    }

    /// A clean commit is answered by the incremental reparse alone, and the
    /// answer is the one a full parse of the text gives.
    #[test]
    fn a_clean_primed_commit_takes_the_incremental_reparse_and_agrees_with_a_full_parse() {
        use crate::ast_grep::splice::{splice, Overlaps};
        let cases: Vec<(&str, &str, Vec<crate::ast_grep::splice::SpliceEdit>)> = vec![
            // Several edits, one adding lines, one removing a line.
            (
                "typescript",
                "const a = f(1);\nconst b = g(2);\nconst c = h(3);\n",
                vec![
                    edit(10, 14, "f(1,\n  2,\n  3)"),
                    edit(16, 32, ""),
                    edit(42, 46, "k(\"é\", 4)"),
                ],
            ),
            // Multi-byte text before and inside the edits.
            (
                "javascript",
                "// café ☕\nlet s = \"naïve\";\nlet t = 1;\n",
                vec![edit(21, 29, "\"crème\\nbrûlée\""), edit(39, 40, "2 + 3")],
            ),
            // An insertion at the very start and end.
            (
                "python",
                "def f():\n    return 1\n",
                vec![edit(0, 0, "import os\n\n"), edit(22, 22, "\nx = f()\n")],
            ),
        ];
        for (language, before, edits) in cases {
            let after = splice(before, 0, edits.clone(), Overlaps::Error)
                .unwrap()
                .text;
            prime(
                &after,
                &native_root(before, language),
                edits.clone(),
                Overlaps::Error,
            );
            assert_eq!(
                primed_is_clean(language, &after),
                Some(true),
                "{language}: {after:?}"
            );
            // The fast path used what it was primed with.
            assert_eq!(primed_is_clean(language, &after), None);
            assert_eq!(
                syntax_errors(language, &after),
                Some(Vec::new()),
                "{after:?}"
            );
            // And the check through it passes the commit.
            prime(
                &after,
                &native_root(before, language),
                edits,
                Overlaps::Error,
            );
            let ext = match language {
                "python" => "py",
                "typescript" => "ts",
                _ => "js",
            };
            assert_eq!(
                new_syntax_error(Some(language), &format!("a.{ext}"), before, &after),
                None
            );
        }
    }

    #[test]
    fn an_error_in_an_ast_edit_edit_names_its_template() {
        remember("x = (1;\n", vec![(4, 6, "migrate.ts:17".into())]);
        let error = new_syntax_error(Some("javascript"), "a.js", "x = 1;\n", "x = (1;\n").unwrap();
        assert!(error.ends_with("from template at migrate.ts:17"), "{error}");
    }
}
