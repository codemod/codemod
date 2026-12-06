//! Property-level data flow (`crates/language-flow/PROPERTY_FLOW.md`): the
//! one-hop `calls` / `returns` answers link a read of `o.p` to the stores of
//! the same member, across functions and files, and never by name alone.

use crate::accurate::AccurateAnalyzer;
use language_core::{ByteRange, FlowDirection, FlowEdgeKind, FlowOptions};
use std::fs;
use tempfile::TempDir;

const STORE_TS: &str = r#"export class Db {}
export class Store {
  items: string[] = [];
  label;
  constructor(private db: Db, name: string) { this.label = name; }
  setLabel(next: string) { this.label = next; }
  read() { return this.label; }
  useDb() { return this.db; }
  first() { return this.items; }
}
export class Other {
  label = "other";
  read() { return this.label; }
}
"#;

const PLAIN_JS: &str = r#"export class Counter {
  constructor(start) { this.count = start; }
  get() { return this.count; }
}
export const config = { mode: "dev" };
export function setMode(m) { config.mode = m; }
"#;

const USE_TS: &str = r#"import { Store, Other } from './store';
import { config } from './plain';
export function show(s: Store, o: Other, u: any) {
  return [s.label, o.label, u.label, config.mode];
}
"#;

fn workspace() -> (TempDir, AccurateAnalyzer) {
    let dir = TempDir::new().unwrap();
    for (name, content) in [
        ("store.ts", STORE_TS),
        ("plain.js", PLAIN_JS),
        ("use.ts", USE_TS),
    ] {
        fs::write(dir.path().join(name), content).unwrap();
    }
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    (dir, analyzer)
}

/// `needle` inside the first `context` in `source`.
fn range_in(source: &str, context: &str, needle: &str) -> ByteRange {
    let at = source.find(context).expect(context) + context.find(needle).expect(needle);
    ByteRange::new(at as u32, (at + needle.len()) as u32)
}

fn ask(
    analyzer: &AccurateAnalyzer,
    dir: &TempDir,
    file: &str,
    context: &str,
    needle: &str,
    options: FlowOptions,
) -> Vec<(String, String, FlowEdgeKind)> {
    let path = dir.path().join(file);
    let content = fs::read_to_string(&path).unwrap();
    let result = analyzer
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
        .filter(|(_, s)| s.crossing.is_none())
        .map(|(f, s)| {
            (
                f.file_path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string(),
                f.content[s.range.start as usize..s.range.end as usize].to_string(),
                s.via,
            )
        })
        .collect();
    steps.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    steps
}

/// The property hops of a one-hop `calls` (forward) or `returns`
/// (backward) answer, as (file name, text), sorted.
fn hops(
    analyzer: &AccurateAnalyzer,
    dir: &TempDir,
    file: &str,
    context: &str,
    needle: &str,
    direction: FlowDirection,
) -> Vec<(String, String)> {
    let via = match direction {
        FlowDirection::Backward => FlowEdgeKind::Store,
        FlowDirection::Forward => FlowEdgeKind::Property,
    };
    let options = FlowOptions {
        direction,
        one_hop: true,
        call_steps: true,
        ..Default::default()
    };
    ask(analyzer, dir, file, context, needle, options)
        .into_iter()
        .filter(|(_, _, v)| *v == via)
        .map(|(file, text, _)| (file, text))
        .collect()
}

fn sites(items: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut items: Vec<_> = items
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    items.sort();
    items
}

#[test]
fn a_read_reaches_the_stores_of_the_same_member() {
    use FlowDirection::Backward;
    let (dir, analyzer) = workspace();
    let label_stores = sites(&[("store.ts", "this.label"), ("store.ts", "this.label")]);
    // `this.label` in a method: the constructor's and setLabel's stores.
    // `label;` stores nothing, and Other's `label = "other"` is another member.
    let read = "read() { return this.label";
    assert_eq!(
        hops(&analyzer, &dir, "store.ts", read, "this.label", Backward),
        label_stores
    );
    // Through a parameter typed with the class, from another file.
    assert_eq!(
        hops(&analyzer, &dir, "use.ts", "s.label", "s.label", Backward),
        label_stores
    );
    // A constructor parameter property; a field initializer.
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "store.ts",
            "return this.db",
            "this.db",
            Backward
        ),
        sites(&[("store.ts", "db")])
    );
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "store.ts",
            "return this.items",
            "this.items",
            Backward
        ),
        sites(&[("store.ts", "items: string[] = [];")])
    );
    // Plain JavaScript: a member declared nowhere, on one class.
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "plain.js",
            "return this.count",
            "this.count",
            Backward
        ),
        sites(&[("plain.js", "this.count")])
    );
    // An imported object literal: its initial value and a later store.
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "use.ts",
            "config.mode",
            "config.mode",
            Backward
        ),
        sites(&[("plain.js", "\"dev\""), ("plain.js", "config.mode")])
    );
}

#[test]
fn same_name_on_another_owner_or_an_unknown_receiver_is_not_linked() {
    use FlowDirection::Backward;
    let (dir, analyzer) = workspace();
    // Another class's `label`: its own initializer, none of Store's stores.
    assert_eq!(
        hops(&analyzer, &dir, "use.ts", "o.label", "o.label", Backward),
        sites(&[("store.ts", "label = \"other\";")])
    );
    let other_read = "label = \"other\";\n  read() { return this.label";
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "store.ts",
            other_read,
            "this.label",
            Backward
        ),
        sites(&[("store.ts", "label = \"other\";")])
    );
    // `u: any` may be anything: no edge.
    assert_eq!(
        hops(&analyzer, &dir, "use.ts", "u.label", "u.label", Backward),
        sites(&[])
    );
}

#[test]
fn a_stored_value_reaches_the_reads_of_the_same_member() {
    use FlowDirection::Forward;
    let (dir, analyzer) = workspace();
    let label_reads = sites(&[("store.ts", "this.label"), ("use.ts", "s.label")]);
    let store = "this.label = next";
    assert_eq!(
        hops(&analyzer, &dir, "store.ts", store, "next", Forward),
        label_reads
    );
    // Asked at the store target itself.
    assert_eq!(
        hops(&analyzer, &dir, "store.ts", store, "this.label", Forward),
        label_reads
    );
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "plain.js",
            "{ mode: \"dev\" }",
            "\"dev\"",
            Forward
        ),
        sites(&[("use.ts", "config.mode")])
    );
    assert_eq!(
        hops(&analyzer, &dir, "store.ts", "private db", "db", Forward),
        sites(&[("store.ts", "this.db")])
    );
    // Other's initializer reaches Other's reads only.
    assert_eq!(
        hops(
            &analyzer,
            &dir,
            "store.ts",
            "label = \"other\"",
            "\"other\"",
            Forward
        ),
        sites(&[("store.ts", "this.label"), ("use.ts", "o.label")])
    );
}

#[test]
fn uses_alone_still_stop_at_a_store() {
    let (dir, analyzer) = workspace();
    let options = FlowOptions {
        direction: FlowDirection::Forward,
        one_hop: true,
        across_calls: true,
        ..Default::default()
    };
    let steps = ask(
        &analyzer,
        &dir,
        "store.ts",
        "this.label = next",
        "next",
        options,
    );
    assert!(steps.iter().any(|(_, _, via)| *via == FlowEdgeKind::Store));
    assert!(steps
        .iter()
        .all(|(_, _, via)| *via != FlowEdgeKind::Property));
}
