use std::panic;

use ast_grep_config::CombinedScan;
use ast_grep_core::{replacer::Content, AstGrep, Doc, Language};

use crate::ast_grep::types::{AstGrepError, AstGrepMatch};

pub(crate) struct ScanResult {
    pub matches: Vec<AstGrepMatch>,
    pub file_modified: bool,
    pub new_content: String,
}

pub(crate) fn scan_content<D: Doc<Lang = L>, L: Language>(
    root: &AstGrep<D>,
    content: &str,
    file_path: String,
    combined_scan: &CombinedScan<L>,
    apply_fixes: bool,
) -> Result<ScanResult, AstGrepError>
where
    <D as Doc>::Source: Content<Underlying = u8>,
{
    let scan_result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        combined_scan.scan(root, apply_fixes)
    }));

    let scan_result = scan_result.map_err(|_| {
        AstGrepError::Config(format!(
            "AST-grep rule configuration error for file: {file_path}. This usually indicates improper ellipsis patterns or rule syntax."
        ))
    })?;
    let mut matches = Vec::new();
    let mut file_modified = false;
    let mut new_content = content.to_string();

    // Handle diffs (rules with fixers) when applying fixes
    if apply_fixes && !scan_result.diffs.is_empty() {
        // (position, deleted_length, inserted_text), in the scan's order:
        // depth first, so an outer node comes before the nodes inside it.
        let mut edits: Vec<(usize, usize, Vec<u8>)> = Vec::new();

        for (rule, node_match) in &scan_result.diffs {
            if let Ok(fixers) = rule.get_fixer() {
                if let Some(fixer) = fixers.first() {
                    let edit = node_match.make_edit(&rule.matcher, fixer);
                    edits.push((edit.position, edit.deleted_length, edit.inserted_text));
                }
            }

            // Also record this as a match for reporting
            let node = node_match.get_node();
            let start_pos = node.start_pos();
            let end_pos = node.end_pos();

            matches.push(AstGrepMatch {
                file_path: file_path.clone(),
                start_byte: node.range().start,
                end_byte: node.range().end,
                start_line: start_pos.line(),
                start_column: start_pos.column(node),
                end_line: end_pos.line(),
                end_column: end_pos.column(node),
                match_text: node.text().to_string(),
                rule_id: rule.id.clone(),
            });
        }

        if !edits.is_empty() {
            (new_content, _) = apply_edits(content, edits)?;
            file_modified = true;
        }
    }

    // Handle regular matches (rules without fixers or when not applying fixes)
    for (rule, rule_matches) in scan_result.matches.into_iter() {
        for match_item in rule_matches {
            let node = match_item.get_node();
            let start_pos = node.start_pos();
            let end_pos = node.end_pos();

            matches.push(AstGrepMatch {
                file_path: file_path.clone(),
                start_byte: node.range().start,
                end_byte: node.range().end,
                start_line: start_pos.line(),
                start_column: start_pos.column(node),
                end_line: end_pos.line(),
                end_column: end_pos.column(node),
                match_text: node.text().to_string(),
                rule_id: rule.id.clone(),
            });
        }
    }

    Ok(ScanResult {
        matches,
        file_modified,
        new_content,
    })
}

/// What became of one match of a scan with fixes applied.
#[cfg_attr(not(feature = "native"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MatchOutcome {
    /// Its rule's fix was applied.
    Fixed,
    /// Its rule has no fix.
    Detected,
    /// Its rule's fix was not applied: it starts inside (or at) an edit
    /// already applied, so of two nested matches only the outer is fixed.
    OverlappingEdit,
}

/// One match of a scan: its rule, its byte range in the scanned text, and
/// what became of it. No text and no metavariables, so it costs no
/// allocation beyond the list.
#[cfg_attr(not(feature = "native"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleMatch<'r> {
    pub rule: &'r str,
    pub start: usize,
    pub end: usize,
    pub outcome: MatchOutcome,
}

#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) struct RuleScanResult<'r> {
    /// Every match, of every rule, overlapping ones included, ordered by
    /// range then rule id.
    pub matches: Vec<RuleMatch<'r>>,
    /// The new text, when the applied fixes changed it.
    pub new_content: Option<String>,
}

/// Scan `root` (parsed from `content`) and apply the fixes, keeping each
/// match's rule and what became of it: which edits were applied is the
/// edit selection's own answer, not a count worked out afterwards.
#[cfg_attr(not(feature = "native"), allow(dead_code))]
pub(crate) fn scan_content_by_rule<'r, D: Doc<Lang = L>, L: Language>(
    root: &AstGrep<D>,
    content: &str,
    file_path: &str,
    combined_scan: &'r CombinedScan<'_, L>,
) -> Result<RuleScanResult<'r>, AstGrepError>
where
    <D as Doc>::Source: Content<Underlying = u8>,
{
    let scanned = panic::catch_unwind(panic::AssertUnwindSafe(move || combined_scan.scan(root, true)))
        .map_err(|_| {
            AstGrepError::Config(format!(
                "AST-grep rule configuration error for file: {file_path}. This usually indicates improper ellipsis patterns or rule syntax."
            ))
        })?;
    let mut matches: Vec<RuleMatch<'r>> = Vec::with_capacity(scanned.diffs.len());
    // (position, deleted_length, inserted_text, index in `matches`).
    let mut edits: Vec<(usize, usize, Vec<u8>, usize)> = Vec::with_capacity(scanned.diffs.len());
    for &(rule, ref node_match) in &scanned.diffs {
        let range = node_match.get_node().range();
        let mut outcome = MatchOutcome::Detected;
        if let Ok(fixers) = rule.get_fixer() {
            if let Some(fixer) = fixers.first() {
                let edit = node_match.make_edit(&rule.matcher, fixer);
                edits.push((
                    edit.position,
                    edit.deleted_length,
                    edit.inserted_text,
                    matches.len(),
                ));
                // Until the edit selection takes it.
                outcome = MatchOutcome::OverlappingEdit;
            }
        }
        matches.push(RuleMatch {
            rule: rule.id.as_str(),
            start: range.start,
            end: range.end,
            outcome,
        });
    }
    for &(rule, ref found) in &scanned.matches {
        for node_match in found {
            let range = node_match.get_node().range();
            matches.push(RuleMatch {
                rule: rule.id.as_str(),
                start: range.start,
                end: range.end,
                outcome: MatchOutcome::Detected,
            });
        }
    }
    let mut new_content = None;
    if !edits.is_empty() {
        let (text, applied) = apply_tracked_edits(content, edits)?;
        for index in applied {
            matches[index].outcome = MatchOutcome::Fixed;
        }
        if text != content {
            new_content = Some(text);
        }
    }
    // Rules without a fix come from a map: order them so a scan reads the
    // same on every run.
    matches.sort_by(|a, b| (a.start, a.end, a.rule).cmp(&(b.start, b.end, b.rule)));
    Ok(RuleScanResult {
        matches,
        new_content,
    })
}

/// Apply `(position, deleted_length, inserted_text)` edits to `content`, as
/// `ast-grep --update-all` does: in order of position, and an edit that
/// starts inside one already applied is dropped. Edits come in the scan's
/// order, outer nodes first, and the sort keeps that order for edits that
/// start at the same byte, so of two nested matches the outer one wins.
/// Gives the new text and how many edits were applied.
fn apply_edits(
    content: &str,
    edits: Vec<(usize, usize, Vec<u8>)>,
) -> Result<(String, usize), AstGrepError> {
    let edits = edits
        .into_iter()
        .enumerate()
        .map(|(index, (position, deleted, inserted))| (position, deleted, inserted, index))
        .collect();
    apply_tracked_edits(content, edits).map(|(text, applied)| (text, applied.len()))
}

/// [`apply_edits`] of edits that each carry a tag: the new text and the tags
/// of the edits applied, in the order they were applied.
fn apply_tracked_edits(
    content: &str,
    mut edits: Vec<(usize, usize, Vec<u8>, usize)>,
) -> Result<(String, Vec<usize>), AstGrepError> {
    edits.sort_by_key(|(position, _, _, _)| *position);
    let bytes = content.as_bytes();
    let mut result = Vec::with_capacity(bytes.len());
    let mut done = 0;
    let mut applied = Vec::with_capacity(edits.len());
    for (start, deleted, inserted, tag) in edits {
        let end = start + deleted;
        if start < done || end > bytes.len() {
            continue;
        }
        result.extend_from_slice(&bytes[done..start]);
        result.extend_from_slice(&inserted);
        done = end;
        applied.push(tag);
    }
    result.extend_from_slice(&bytes[done..]);
    let text = String::from_utf8(result)
        .map_err(|e| AstGrepError::Config(format!("Invalid UTF-8 after applying fixes: {e}")))?;
    Ok((text, applied))
}

#[cfg(test)]
mod tests {
    use super::{apply_edits, apply_tracked_edits};

    #[test]
    fn tracked_edits_say_which_were_applied() {
        // `f(g(x))`: the outer call (tag 7) wins over the inner one (tag 3);
        // a separate edit (tag 1) applies too.
        let edits = vec![
            (0, 7, b"F(g(x))".to_vec(), 7),
            (2, 4, b"G(x)".to_vec(), 3),
            (9, 1, b"Y".to_vec(), 1),
        ];
        assert_eq!(
            apply_tracked_edits("f(g(x)); y", edits).unwrap(),
            ("F(g(x)); Y".to_string(), vec![7, 1])
        );
    }

    fn edit(position: usize, deleted: usize, text: &str) -> (usize, usize, Vec<u8>) {
        (position, deleted, text.as_bytes().to_vec())
    }

    #[test]
    fn an_edit_inside_an_earlier_one_is_dropped() {
        // `f(g(x))`: the outer call (0..7) and the inner one (2..6).
        let edits = vec![edit(0, 7, "F(g(x))"), edit(2, 4, "G(x)")];
        assert_eq!(
            apply_edits("f(g(x));", edits).unwrap(),
            ("F(g(x));".to_string(), 1)
        );
    }

    #[test]
    fn of_two_edits_at_one_position_the_first_wins() {
        let edits = vec![edit(0, 5, "outer"), edit(0, 1, "i")];
        assert_eq!(
            apply_edits("a.b.c", edits).unwrap(),
            ("outer".to_string(), 1)
        );
    }

    #[test]
    fn separate_edits_all_apply_whatever_their_order() {
        let edits = vec![
            edit(8, 1, "Z"),
            edit(0, 1, "X"),
            edit(4, 1, "Y"),
            edit(9, 0, "!"),
        ];
        assert_eq!(
            apply_edits("a = b + c;", edits).unwrap(),
            ("X = Y + Z!;".to_string(), 4)
        );
    }
}
