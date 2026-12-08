//! A top-level `var` rebuilt from itself (`B = B.B || B; B = B.run()`,
//! lodash's perf/perf.js) and then called on: every read of a `var` reaches
//! all its bindings, so the type of `B` needs the type of `B` again. Each
//! call on it is resolved by its receiver's type when the callers table is
//! built; the walk went round the cycle until its depth limit, branching at
//! every binding each time round and keeping nothing. 40 such calls took
//! 10 s here (debug; 0.2 s for 80 now), and lodash's perf.js over 15
//! minutes, before any callers query or crawl through calls could answer.

use language_core::{ByteRange, CallGraphDirection, CallGraphOptions, SemanticProvider};
use language_javascript::OxcSemanticProvider;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::TempDir;

fn bench_file(calls: usize) -> String {
    let mut text = String::from(
        "function suite(name) {\n  return name;\n}\n\
         var B = load(\"benchmark\");\n\
         B = B.B || B;\n\
         B = B.run();\n",
    );
    for i in 0..calls {
        text.push_str(&format!(
            "B.Suite(\"s{i}\").add(\"a\", {{}}).add(\"b\", {{}});\n"
        ));
    }
    text.push_str("suite(\"x\");\n");
    text
}

/// The callers of `suite`, as the text of each call site, and how long the
/// query took.
fn callers_of_suite(text: &str) -> (Vec<String>, Duration) {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    let path = root.join("bench.js");
    std::fs::write(&path, text).unwrap();
    let provider = OxcSemanticProvider::workspace_scope(root.clone());
    provider.notify_file_processed(&path, text).unwrap();
    let start = text.find("suite").unwrap() as u32;
    let began = Instant::now();
    let found = provider
        .get_call_graph(
            &path,
            ByteRange::new(start, start + "suite".len() as u32),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    let took = began.elapsed();
    let sites = found
        .files
        .iter()
        .flat_map(|file| &file.entries)
        .filter_map(|entry| entry.call_site.as_ref())
        .map(|(_, range)| text[range.start as usize..range.end as usize].to_string())
        .collect();
    (sites, took)
}

#[test]
fn calls_on_a_var_rebuilt_from_itself_resolve_quickly() {
    let (sites, took) = callers_of_suite(&bench_file(80));
    assert_eq!(sites, vec!["suite(\"x\")".to_string()]);
    assert!(took < Duration::from_secs(10), "{took:?}");
}
