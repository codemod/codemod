//! ast-grep rules, read once and matched on many texts. Which fixes count,
//! and what a scan makes of them, is the caller's.

use std::collections::HashMap;
use std::panic::{catch_unwind, set_hook, take_hook, AssertUnwindSafe};
use std::sync::{Arc, LazyLock, Mutex, Once};

use crate::language::Lang;
use ast_grep_config::{from_yaml_string, CombinedScan, RuleConfig, Severity};
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_core::AstGrep;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::lock;
use crate::{failure, message, read};

#[derive(Deserialize)]
struct Request {
    /// As ast-grep's YAML has them.
    rules: Vec<Value>,
}

/// The rules of each language, since a scan matches nodes by kind, which only
/// means something in the grammar that its rules were written for.
struct Rules {
    // Before `_configs`, which they borrow.
    scans: Vec<(Lang, CombinedScan<'static, Lang>)>,
    _configs: Box<[RuleConfig<Lang>]>,
}

static RULES: LazyLock<Mutex<HashMap<u64, Arc<Rules>>>> = LazyLock::new(Default::default);

pub(crate) fn open(input: &[u8]) -> Vec<u8> {
    let configs = read::<Request>(input).and_then(|(asked, _)| {
        // JSON is YAML: one document per rule.
        let documents: Vec<String> = asked.rules.iter().map(Value::to_string).collect();
        from_yaml_string::<Lang>(&documents.join("\n---\n"), &Default::default())
            .map_err(|e| format!("Config error: Failed to parse YAML rules: {e:?}"))
    });
    let configs = match configs {
        Ok(configs) => configs,
        Err(why) => return failure(why),
    };
    // `severity: off` turns a rule off, as `ast-grep scan` has it.
    let configs: Box<[_]> = configs
        .into_iter()
        .filter(|rule| !matches!(rule.severity, Severity::Off))
        .collect();
    let mut groups: Vec<(Lang, Vec<&'static RuleConfig<Lang>>)> = Vec::new();
    for rule in configs.iter() {
        // SAFETY: the box keeps the rule where it is for as long as the scans
        // live, which are dropped first.
        let rule: &'static RuleConfig<Lang> = unsafe { &*std::ptr::from_ref(rule) };
        match groups
            .iter_mut()
            .find(|(language, _)| *language == rule.language)
        {
            Some((_, rules)) => rules.push(rule),
            None => groups.push((rule.language, vec![rule])),
        }
    }
    let languages: Vec<String> = configs
        .iter()
        .map(|rule| rule.language.to_string())
        .collect();
    let rules = Rules {
        scans: groups
            .into_iter()
            .map(|(language, rules)| (language, CombinedScan::new(rules)))
            .collect(),
        _configs: configs,
    };
    let number = crate::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    lock(&RULES).insert(number, Arc::new(rules));
    message(&json!({ "id": number, "languages": languages }), &[])
}

/// The body of the message is the text.
#[derive(Deserialize)]
struct Text {
    language: String,
    /// Named by errors.
    file: String,
}

/// `[rule, start, end]` of each match, and of one with a fix also
/// `position, deleted, inserted`.
pub(crate) fn scan(number: u64, input: &[u8]) -> Vec<u8> {
    let found = read::<Text>(input).and_then(|(asked, body)| {
        let text = std::str::from_utf8(body).map_err(|e| e.to_string())?;
        let rules = lock(&RULES).get(&number).cloned();
        let rules = rules.ok_or("there are no such rules")?;
        let scan = rules
            .scans
            .iter()
            .find(|(language, _)| language.to_string() == asked.language);
        let (language, scan) = scan.ok_or("there are no rules for this language")?;
        // Parsing and matching can panic on input that the grammar does not
        // expect: that is this file's failure.
        quietly(|| matches(*language, scan, text)).ok_or_else(|| {
            format!(
                "Config error: AST-grep rule configuration error for file: {}. This usually indicates improper ellipsis patterns or rule syntax.",
                asked.file
            )
        })
    });
    match found {
        Ok(matches) => message(&json!({ "matches": matches }), &[]),
        Err(why) => failure(why),
    }
}

fn matches(language: Lang, scan: &CombinedScan<Lang>, text: &str) -> Vec<Value> {
    let root = AstGrep::doc(StrDoc::new(text, language));
    let scanned = scan.scan(&root, true);
    let mut out = Vec::with_capacity(scanned.diffs.len());
    for (rule, found) in &scanned.diffs {
        let range = found.get_node().range();
        let fixers = rule.get_fixer().unwrap_or_default();
        out.push(match fixers.first() {
            Some(fixer) => {
                let edit = found.make_edit(&rule.matcher, fixer);
                let inserted = String::from_utf8_lossy(&edit.inserted_text);
                json!([
                    rule.id,
                    range.start,
                    range.end,
                    edit.position,
                    edit.deleted_length,
                    inserted
                ])
            }
            None => json!([rule.id, range.start, range.end]),
        });
    }
    for (rule, found) in &scanned.matches {
        for node in found {
            let range = node.get_node().range();
            out.push(json!([rule.id, range.start, range.end]));
        }
    }
    out
}

thread_local! {
    /// Whether a panic of this thread is only its call's failure.
    static QUIET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run something that may panic, without a word on the terminal.
fn quietly<T>(run: impl FnOnce() -> T) -> Option<T> {
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        let previous = take_hook();
        set_hook(Box::new(move |info| {
            if !QUIET.with(std::cell::Cell::get) {
                previous(info);
            }
        }));
    });
    QUIET.with(|quiet| quiet.set(true));
    let done = catch_unwind(AssertUnwindSafe(run));
    QUIET.with(|quiet| quiet.set(false));
    done.ok()
}

pub(crate) fn close(number: u64) {
    lock(&RULES).remove(&number);
}
