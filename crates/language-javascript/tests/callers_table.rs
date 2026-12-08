//! The callers table follows values only; a method call they leave
//! unresolved is followed through its receiver's declared type when a
//! callers query asks about the method's name. Following declared types
//! for every call while the table was built took minutes on a value
//! rebuilt from calls on itself on branches (`B = B.B || B; B = B.run()`):
//! working out a type asks for call targets, which ask for types again.

use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, SemanticProvider,
};
use language_javascript::OxcSemanticProvider;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// The callers of the function named at the first `needle` in `file`, as
/// (call text, how), and how long the query took.
fn callers(
    files: &[(&str, &str)],
    file: &str,
    needle: &str,
) -> (Vec<(String, CallEdgeKind)>, Duration) {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    for (name, text) in files {
        std::fs::write(root.join(name), text).unwrap();
    }
    let provider = OxcSemanticProvider::workspace_scope(root.clone());
    for (name, text) in files {
        provider
            .notify_file_processed(&root.join(name), text)
            .unwrap();
    }
    let text = files.iter().find(|(name, _)| *name == file).unwrap().1;
    let start = text.find(needle).unwrap() as u32;
    let began = Instant::now();
    let found = provider
        .get_call_graph(
            &root.join(file),
            ByteRange::new(start, start + needle.len() as u32),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap();
    let took = began.elapsed();
    let mut sites: Vec<(String, CallEdgeKind)> = found
        .files
        .iter()
        .flat_map(|file| &file.entries)
        .filter_map(|entry| {
            let (path, range) = entry.call_site.as_ref()?;
            let text = std::fs::read_to_string(path).unwrap();
            Some((
                text[range.start as usize..range.end as usize].to_string(),
                entry.via,
            ))
        })
        .collect();
    sites.sort_by(|a, b| a.0.cmp(&b.0));
    (sites, took)
}

const REPO: &str = "export class Repo {
  find(id: string) { return id; }
  each(f: () => void) { return 1; }
  run(f: () => void) { f(); }
}
";

const USE: &str = "import { Repo } from \"./repo\";

export function byParam(r: Repo) {
  return r.find(\"a\");
}

export class Svc {
  repo: Repo;
  constructor(repo: Repo) { this.repo = repo; }
  load() { return this.repo.find(\"b\"); }
}

function kept() {}
function calledBack() {}

export function withCallbacks(r: Repo) {
  r.each(kept);
  r.run(calledBack);
}
";

/// `r.find()` with `r: Repo` and `this.repo.find()` with `repo: Repo` are
/// callers of `Repo.find`: the values say nothing about either receiver.
#[test]
fn callers_through_a_declared_receiver_type() {
    let files = [("repo.ts", REPO), ("use.ts", USE)];
    let (sites, _) = callers(&files, "repo.ts", "find");
    assert_eq!(
        sites,
        vec![
            ("r.find(\"a\")".to_string(), CallEdgeKind::Method),
            ("this.repo.find(\"b\")".to_string(), CallEdgeKind::Method),
        ]
    );
}

/// A function passed to a method found by declared type is a caller's
/// callback only when that method calls its parameter.
#[test]
fn callbacks_of_a_method_found_by_declared_type() {
    let files = [("repo.ts", REPO), ("use.ts", USE)];
    let (kept, _) = callers(&files, "use.ts", "kept");
    assert_eq!(kept, vec![]);
    let (called, _) = callers(&files, "use.ts", "calledBack");
    assert_eq!(
        called,
        vec![("r.run(calledBack)".to_string(), CallEdgeKind::Callback)]
    );
}

/// `B = B.B || B; B = B.run()` on `blocks` branches, then a call on `B`.
fn rebuilt_on_branches(blocks: usize) -> String {
    let mut text = String::from(
        "function suite(name) {\n  return name;\n}\n\
         var B = load(\"benchmark\");\n\
         B = B.B || B;\n\
         B = B.run();\n",
    );
    for i in 0..blocks {
        text.push_str(&format!("if (flag{i}) {{ B = B.B || B; B = B.run(); }}\n"));
    }
    text.push_str("B.done();\nsuite(\"x\");\n");
    text
}

/// 4 branches took over 2 minutes (release) when the table followed
/// declared types; 2 took 30 s.
#[test]
fn a_var_rebuilt_from_calls_on_itself_on_branches_resolves_quickly() {
    let text = rebuilt_on_branches(4);
    let (sites, took) = callers(&[("bench.js", &text)], "bench.js", "suite");
    assert_eq!(
        sites,
        vec![("suite(\"x\")".to_string(), CallEdgeKind::Direct)]
    );
    assert!(took < Duration::from_secs(5), "{took:?}");
}
