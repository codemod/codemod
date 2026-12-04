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

    #[test]
    fn an_error_in_an_ast_edit_edit_names_its_template() {
        remember("x = (1;\n", vec![(4, 6, "migrate.ts:17".into())]);
        let error = new_syntax_error(Some("javascript"), "a.js", "x = 1;\n", "x = (1;\n").unwrap();
        assert!(error.ends_with("from template at migrate.ts:17"), "{error}");
    }
}
