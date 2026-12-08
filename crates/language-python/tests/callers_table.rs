//! The callers table follows values only; a method call they leave
//! unresolved is followed through its receiver's declared type when a
//! callers query asks about the method's name. Following declared types
//! for every call while the table was built took minutes on a value
//! rebuilt from calls on itself on branches (`field = field.copy()`,
//! django's sql/compiler.py): working out a type asks for call targets,
//! which ask for types again.

use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, SemanticProvider,
};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// The callers of the function named at the first `needle` in `file`, as
/// (call text, how), and how long the query took.
fn callers(
    files: &[(&str, &str)],
    file: &str,
    needle: &str,
    types: bool,
) -> (Vec<(String, CallEdgeKind)>, Duration) {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    for (name, text) in files {
        fs::write(root.join(name), text).unwrap();
    }
    let provider = RuffSemanticProvider::workspace_scope(root.clone()).with_types(types);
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
            let text = fs::read_to_string(path).unwrap();
            Some((
                text[range.start as usize..range.end as usize].to_string(),
                entry.via,
            ))
        })
        .collect();
    sites.sort_by(|a, b| a.0.cmp(&b.0));
    (sites, took)
}

const REPO: &str = "class Repo:
    def find(self, key):
        return key
";

const USE: &str = "from repo import Repo


def by_param(r: Repo):
    return r.find(1)


class Svc:
    def __init__(self, repo: Repo):
        self.repo = repo

    def load(self):
        return self.repo.find(2)
";

/// `r.find()` with `r: Repo` and `self.repo.find()` with the field set
/// from a `repo: Repo` parameter are callers of `Repo.find`, with types
/// on and off.
#[test]
fn callers_through_a_declared_receiver_type() {
    let files = [("repo.py", REPO), ("use.py", USE)];
    for types in [true, false] {
        let (sites, _) = callers(&files, "repo.py", "find", types);
        let texts: Vec<&str> = sites.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(
            texts,
            vec!["r.find(1)", "self.repo.find(2)"],
            "types {types}"
        );
    }
}

/// django's `get_order_by` shape: `field = field.copy()` on `blocks`
/// branches.
fn rebuilt_on_branches(blocks: usize) -> String {
    let mut text = String::from(
        "def probe(x):\n    return x\n\n\ndef order(field, flag):\n    field = field.asc()\n",
    );
    for _ in 0..blocks {
        text.push_str("    if flag:\n        field = field.copy()\n");
    }
    text.push_str("    return field\n\n\nprobe(1)\n");
    text
}

/// 5 branches took over 2 minutes (release) when the table followed
/// declared types; 4 took 45 s.
#[test]
fn a_value_rebuilt_from_calls_on_itself_on_branches_resolves_quickly() {
    let text = rebuilt_on_branches(5);
    for types in [true, false] {
        let (sites, took) = callers(&[("order.py", &text)], "order.py", "probe", types);
        let texts: Vec<&str> = sites.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(texts, vec!["probe(1)"], "types {types}");
        assert!(took < Duration::from_secs(5), "types {types}: {took:?}");
    }
}
