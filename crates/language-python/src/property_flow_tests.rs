//! Property-level data flow for Python (`crates/language-flow/PROPERTY_FLOW.md`):
//! the one-hop `calls` / `returns` answers link a read of `obj.p` to the
//! places `.p` is set on the same class, across methods and files, and
//! never by name alone.

use crate::flow_host::PyFlow;
use language_core::{ByteRange, FlowDirection, FlowEdgeKind, FlowOptions};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

const STORE_PY: &str = r#"class Store:
    kind = "store"

    def __init__(self, name):
        self.label = name

    def rename(self, value):
        self.label = value

    def read(self):
        return self.label

    def save(self):
        return self.kind


class Child(Store):
    def shout(self):
        return self.label


class Other:
    def __init__(self):
        self.label = "other"

    def read(self):
        return self.label
"#;

const USE_PY: &str = r#"from store import Store, Other


def make():
    return Store("made")


def show(s: Store, o: Other, u):
    return [s.label, o.label, u.label]


def build():
    fresh = Store("fresh")
    fresh.label = "patched"
    return make().label
"#;

struct Workspace {
    _dir: TempDir,
    root: PathBuf,
    flow: PyFlow,
}

fn workspace() -> Workspace {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (name, content) in [("store.py", STORE_PY), ("use.py", USE_PY)] {
        fs::write(root.join(name), content).unwrap();
    }
    let flow = PyFlow::new(Some(root.clone()));
    Workspace {
        _dir: dir,
        root,
        flow,
    }
}

/// `needle` inside the first `context` in `source`.
fn range_in(source: &str, context: &str, needle: &str) -> ByteRange {
    let at = source.find(context).expect(context) + context.find(needle).expect(needle);
    ByteRange::new(at as u32, (at + needle.len()) as u32)
}

/// The property hops of a one-hop `calls` (forward) or `returns`
/// (backward) answer, as (file name, line, text), sorted.
fn hops(
    ws: &Workspace,
    file: &str,
    context: &str,
    needle: &str,
    direction: FlowDirection,
) -> Vec<(String, usize, String)> {
    let via = match direction {
        FlowDirection::Backward => FlowEdgeKind::Store,
        FlowDirection::Forward => FlowEdgeKind::Property,
    };
    let path = ws.root.join(file);
    let content = fs::read_to_string(&path).unwrap();
    let options = FlowOptions {
        direction,
        one_hop: true,
        call_steps: true,
        ..Default::default()
    };
    let result = ws
        .flow
        .data_flow(
            &path,
            &content,
            range_in(&content, context, needle),
            options,
        )
        .unwrap();
    let mut steps: Vec<_> = result
        .files
        .iter()
        .flat_map(|f| f.steps.iter().map(move |s| (f, s)))
        .filter(|(_, s)| s.crossing.is_none() && s.via == via)
        .map(|(f, s)| {
            let start = s.range.start as usize;
            (
                f.file_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string(),
                f.content[..start].matches('\n').count() + 1,
                f.content[start..s.range.end as usize].to_string(),
            )
        })
        .collect();
    steps.sort();
    steps.dedup();
    steps
}

fn texts(hops: &[(String, usize, String)]) -> Vec<String> {
    hops.iter()
        .map(|(file, line, text)| format!("{file}:{line} {text}"))
        .collect()
}

#[test]
fn a_self_read_leads_back_to_every_store_of_the_attribute_on_the_class() {
    let ws = workspace();
    let found = hops(
        &ws,
        "store.py",
        "return self.label",
        "self.label",
        FlowDirection::Backward,
    );
    // The stores in Store's own methods and through Store instances in
    // another file; not Other's `self.label`.
    assert_eq!(
        texts(&found),
        [
            "store.py:5 self.label",
            "store.py:8 self.label",
            "use.py:14 fresh.label",
        ],
        "{found:?}"
    );
}

#[test]
fn a_stored_value_reaches_reads_through_self_annotations_and_constructor_calls() {
    let ws = workspace();
    let found = hops(
        &ws,
        "store.py",
        "self.label = value",
        "value",
        FlowDirection::Forward,
    );
    let found = texts(&found);
    // self in Store's method, self in a subclass, an annotated parameter,
    // a constructor call's result returned from a factory.
    for expected in [
        "store.py:11 self.label",
        "store.py:19 self.label",
        "use.py:9 s.label",
        "use.py:15 make().label",
    ] {
        assert!(found.iter().any(|f| f == expected), "{expected}: {found:?}");
    }
    // Other's attribute of the same name and an unannotated parameter are
    // never linked.
    assert!(!found.iter().any(|f| f.contains("o.label")), "{found:?}");
    assert!(!found.iter().any(|f| f.contains("u.label")), "{found:?}");
    assert!(
        !found.iter().any(|f| f == "store.py:27 self.label"),
        "{found:?}"
    );
}

#[test]
fn a_class_attribute_is_where_an_instance_read_of_it_comes_from() {
    let ws = workspace();
    let found = hops(
        &ws,
        "store.py",
        "return self.kind",
        "self.kind",
        FlowDirection::Backward,
    );
    assert_eq!(texts(&found), ["store.py:2 kind"], "{found:?}");
}

#[test]
fn an_unknown_receiver_and_a_method_get_no_property_hop() {
    let ws = workspace();
    let unknown = hops(
        &ws,
        "use.py",
        "u.label]",
        "u.label",
        FlowDirection::Backward,
    );
    assert!(unknown.is_empty(), "{unknown:?}");
    let other = hops(
        &ws,
        "use.py",
        "o.label,",
        "o.label",
        FlowDirection::Backward,
    );
    assert_eq!(texts(&other), ["store.py:24 self.label"], "{other:?}");
}

/// `opts["password"] = secret; send(smtp=opts)` (fastapi's template): the
/// dict holds the secret, so `uses` goes on at `opts`.
#[test]
fn a_store_into_a_dict_or_object_carries_on_at_it() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let source = "import os\n\n\ndef subscript():\n    opts = {}\n    opts[\"password\"] = os.environ[\"S\"]\n    print(opts)\n\n\ndef attribute(o):\n    o.password = os.environ[\"S\"]\n    print(o)\n";
    fs::write(root.join("app.py"), source).unwrap();
    let flow = PyFlow::new(Some(root.clone()));
    let path = root.join("app.py");
    for (context, object) in [
        ("opts[\"password\"] = os.environ[\"S\"]", "opts"),
        ("o.password = os.environ[\"S\"]", "o"),
    ] {
        let options = FlowOptions {
            direction: FlowDirection::Forward,
            one_hop: true,
            across_calls: true,
            ..Default::default()
        };
        let result = flow
            .data_flow(
                &path,
                source,
                range_in(source, context, "os.environ[\"S\"]"),
                options,
            )
            .unwrap();
        let steps: Vec<(String, FlowEdgeKind)> = result
            .files
            .iter()
            .flat_map(|f| {
                f.steps.iter().map(move |s| {
                    (
                        f.content[s.range.start as usize..s.range.end as usize].to_string(),
                        s.via,
                    )
                })
            })
            .collect();
        assert!(
            steps
                .iter()
                .any(|(text, via)| text == object && *via == FlowEdgeKind::Store),
            "{context}: {steps:?}"
        );
    }
}
