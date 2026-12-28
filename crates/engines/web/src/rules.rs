//! ast-grep's rules and patterns on the texts of the page. What is made of
//! their matches is the program's.

use std::error::Error;

use ast_grep_config::{CombinedScan, Fixer, RuleConfig, SerializableRuleConfig};
use ast_grep_core::matcher::PatternNode;
use ast_grep_core::meta_var::MetaVariable;
use ast_grep_core::replacer::Replacer;
use ast_grep_core::{AstGrep, Node, NodeMatch, Position};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::answers::{failure, message, read};
use crate::language::{Doc, Lang};

/// The body of the message is the text.
#[derive(Deserialize)]
pub(crate) struct Scan {
    language: String,
    /// As ast-grep's YAML has them.
    rules: Vec<Value>,
    /// Whether to say what the fixes are, instead of the matches.
    fix: bool,
}

/// An error, and what is behind it.
fn whole(error: impl Error) -> String {
    let mut all = vec![error.to_string()];
    let mut behind = error.source();
    while let Some(error) = behind {
        all.push(error.to_string());
        behind = error.source();
    }
    all.join("\n")
}

fn rule(given: Value) -> Result<RuleConfig<Lang>, String> {
    // Pages know what is no rule at all by this start.
    let config: SerializableRuleConfig<Lang> =
        serde_json::from_value(given).map_err(|e| format!("Error: {e}"))?;
    RuleConfig::try_from(config, &Default::default()).map_err(whole)
}

pub(crate) fn scan(input: &[u8]) -> Vec<u8> {
    let found = read::<Scan>(input).and_then(|(asked, text)| {
        let rules = asked.rules.into_iter().map(rule);
        let rules = rules.collect::<Result<Vec<_>, _>>()?;
        let root = AstGrep::doc(Doc::parse(text, asked.language.parse()?)?);
        let scan = CombinedScan::new(rules.iter().collect());
        if asked.fix {
            Ok(fixes(&scan, &root))
        } else {
            matches(&scan, &root)
        }
    });
    match found {
        Ok(found) => message(&json!({ "found": found }), &[]),
        Err(why) => failure(why),
    }
}

/// `[position, deleted, inserted]` of the first fix of each match.
fn fixes(scan: &CombinedScan<Lang>, root: &AstGrep<Doc>) -> Vec<Value> {
    let mut out = Vec::new();
    for (rule, found) in scan.scan(root, true).diffs {
        if let Some(fixer) = rule.get_fixer().unwrap_or_default().first() {
            let edit = found.make_edit(&rule.matcher, fixer);
            let inserted = String::from_utf8_lossy(&edit.inserted_text);
            out.push(json!([edit.position, edit.deleted_length, inserted]));
        }
    }
    out
}

/// `[rule, matches]` for each rule that matches something.
fn matches(scan: &CombinedScan<Lang>, root: &AstGrep<Doc>) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for (rule, found) in scan.scan(root, false).matches {
        let told = Fixer::from_str(&rule.message, &rule.language).map_err(whole)?;
        let found: Vec<_> = found
            .iter()
            .map(|found| {
                let message = told.generate_replacement(found);
                json!({
                    "id": found.node_id(),
                    "node": node(found),
                    "variables": variables(found),
                    "message": String::from_utf8_lossy(&message),
                })
            })
            .collect();
        out.push(json!([rule.id, found]));
    }
    Ok(out)
}

fn place(node: &Node<Doc>, at: Position) -> Value {
    json!([at.line(), at.column(node)])
}

fn node(node: &Node<Doc>) -> Value {
    json!({
        "text": node.text(),
        "start": place(node, node.start_pos()),
        "end": place(node, node.end_pos()),
    })
}

/// What the variables of a match are: `{ name, nodes }`, or `{ name, text }`
/// for one that a transformation made.
fn variables(found: &NodeMatch<Doc>) -> Vec<Value> {
    let env = found.get_env();
    let variables = env.get_matched_variables();
    let said = variables.filter_map(|variable| match variable {
        MetaVariable::Capture(name, _) => {
            match (env.get_match(&name), env.get_transformed(&name)) {
                (Some(one), _) => Some(json!({ "name": name, "nodes": [node(one)] })),
                (None, Some(text)) => {
                    Some(json!({ "name": name, "text": String::from_utf8_lossy(text) }))
                }
                (None, None) => None,
            }
        }
        MetaVariable::MultiCapture(name) => {
            let nodes: Vec<_> = env.get_multiple_matches(&name).iter().map(node).collect();
            Some(json!({ "name": name, "nodes": nodes }))
        }
        _ => None,
    });
    said.collect()
}

/// The body of the message is the pattern.
#[derive(Deserialize)]
pub(crate) struct Pattern {
    language: String,
    selector: Option<String>,
}

/// Which node of the tree of the pattern's own text the pattern is (`at`, or
/// null), and what each of its nodes looks for (`looks`): `"variable"`,
/// `{ "leaf": is_named }` or `{ "children": [...] }`. `text` is what the
/// parser is given.
pub(crate) fn pattern(input: &[u8]) -> Vec<u8> {
    use ast_grep_core::{Language, Pattern as Matcher};
    let read = read::<Pattern>(input).and_then(|(asked, pattern)| {
        let language: Lang = asked.language.parse()?;
        let text = language.pre_process_pattern(pattern).into_owned();
        let root = AstGrep::doc(Doc::parse(&text, language)?);
        let matcher = match asked.selector {
            Some(selector) => Matcher::contextual(pattern, &selector, language),
            None => Matcher::try_new(pattern, language),
        };
        let matcher = matcher.map_err(|e| e.to_string())?;
        let found = root.root().find(&matcher);
        let at = found.map(|found| found.get_inner_node().number());
        Ok(json!({ "at": at, "looks": looks(&matcher.node), "text": text }))
    });
    match read {
        Ok(read) => message(&read, &[]),
        Err(why) => failure(why),
    }
}

fn looks(node: &PatternNode) -> Value {
    match node {
        PatternNode::MetaVar { .. } => json!("variable"),
        PatternNode::Terminal { is_named, .. } => json!({ "leaf": is_named }),
        PatternNode::Internal { children, .. } => {
            json!({ "children": children.iter().map(looks).collect::<Vec<_>>() })
        }
    }
}
