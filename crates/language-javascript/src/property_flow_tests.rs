//! Property-level data flow (`crates/language-flow/PROPERTY_FLOW.md`): the
//! one-hop `calls` / `returns` answers link a read of `o.p` to the stores of
//! the same member, across functions and files, and never by name alone.

use crate::accurate::AccurateAnalyzer;
use language_core::{ByteRange, CallGraphOptions, FlowDirection, FlowEdgeKind, FlowOptions};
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

#[test]
fn receiver_reaches_callback_bound_by_a_concrete_registration_method() {
    let dir = TempDir::new().unwrap();
    let worker = r#"
export function selected() { const { Task } = this; new Task().run("selected"); }
export function ignored() { const { Task } = this; new Task().run("ignored"); }
"#;
    let registry = r#"
import { install } from './setup.js';
import { taskFactory } from './factory.js';
export class Registry {
    #handlers = new Map();
    #Task;
    constructor() { install.call(this); }
    get Task() { this.#Task ||= taskFactory(); return this.#Task; }
    add(name, callback) { this.#handlers.set(name, callback.bind(this)); }
}
new Registry();
"#;
    for (file, source) in [
        ("worker.js", worker),
        ("registry.js", registry),
        (
            "setup.js",
            r#"
import * as work from './worker.js';
export function install() { this.add("only", work.selected); }
const other = { add(name, callback) {} };
install.call(other);
other.add("ignored", work.ignored);
"#,
        ),
        (
            "factory.js",
            "export function taskFactory() { return class Task { run() {} }; }",
        ),
    ] {
        fs::write(dir.path().join(file), source).unwrap();
    }
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let targets = |call| {
        analyzer
            .call_graph(
                &dir.path().join("worker.js"),
                worker,
                range_in(worker, call, call),
                CallGraphOptions::default(),
            )
            .unwrap()
            .files
    };
    let files = targets(r#"new Task().run("selected")"#);
    assert_eq!(files.len(), 1);
    assert!(files[0].file_path.ends_with("factory.js"), "{files:?}");
    assert_eq!(files[0].entries.len(), 1);
    assert!(files[0].entries[0].resolved);
    let ignored = targets(r#"new Task().run("ignored")"#);
    assert!(
        ignored
            .iter()
            .flat_map(|file| &file.entries)
            .all(|entry| !entry.resolved),
        "{ignored:?}"
    );
}

#[test]
fn inherited_method_keeps_receiver_in_transitive_calls_and_returned_values() {
    let source = r#"
class Base {
  make() { throw Error(); }
  forward() { return this.make(); }
  run() { return this.forward().export(); }
}
class Real extends Base { make() { return createPublicKey(); } }
class Local extends Base { make() { return { export() { return 1; } }; } }
class KeyObject { export() { return 2; } }
function createPublicKey() { return new KeyObject(); }
new Real().run();
new Local().run();
new Real().forward().export();
"#;
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("keys.js");
    fs::write(&path, source).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let targets = |call: &str, transitive| {
        analyzer
            .call_graph(
                &path,
                source,
                range_in(source, call, call),
                CallGraphOptions {
                    transitive,
                    ..Default::default()
                },
            )
            .unwrap()
            .files
            .into_iter()
            .flat_map(|file| file.entries)
            .filter(|entry| entry.resolved)
            .map(|entry| &source[entry.range.start as usize..entry.range.end as usize])
            .collect::<Vec<_>>()
    };
    let real = targets("new Real().run()", true);
    assert!(
        real.iter().any(|t| t.contains("return createPublicKey()")),
        "{real:?}"
    );
    assert!(real.iter().any(|t| t.contains("return 2;")), "{real:?}");
    assert!(!real.iter().any(|t| t.contains("return 1;")), "{real:?}");
    let local = targets("new Local().run()", true);
    assert!(local.iter().any(|t| t.contains("return 1;")), "{local:?}");
    assert!(
        !local
            .iter()
            .any(|t| t.contains("return 2;") || t.contains("createPublicKey")),
        "{local:?}"
    );
    assert!(targets("new Real().forward().export()", false)
        .iter()
        .any(|t| t.contains("return 2;")));
    assert!(targets("this.forward().export()", false).is_empty());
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
fn cache_stores_and_loads_link_in_both_directions() {
    let dir = TempDir::new().unwrap();
    let source = r#"
const map = new Map<string, string>();
function put(id: string, mapValue: string) { map.set(id, mapValue); }
function get(id: string) { return map.get(id); }
function local(id: string, indexed: string, pushed: string) {
  const items: string[] = [];
  items[id] = indexed;
  items.push(pushed);
  for (const entry of items) consume(entry);
  return [items[id], items.find(x => x.length > 2)];
}
function object(id: string, objectValue: string) {
  const cache = {};
  cache[id] = objectValue;
  return cache[id];
}
function set(value: string) {
  const keys = new Set();
  keys.add(value);
  for (const each of keys.values()) consume(each);
  for (const key of keys) consume(key);
}
class Resolver {
  #keys = new Map();
  add(id, privateValue) { this.#keys.set(id, privateValue); }
  resolve(id) { return this.#keys.get(id); }
}
class Lazy {
  #cache;
  resolve(id, weakValue) {
    this.#cache ||= new WeakMap();
    if (!this.#cache.has(id)) this.#cache.set(id, weakValue);
    return this.#cache.get(id);
  }
}
class PublicField {
  constructor() { this.cache = new Map(); }
  add(id, publicValue) { this.cache.set(id, publicValue); }
  resolve(id) { return this.cache.get(id); }
}
"#;
    fs::write(dir.path().join("cache.ts"), source).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let expect = |context, needle, direction, expected: &[&str]| {
        assert_eq!(
            hops(&analyzer, &dir, "cache.ts", context, needle, direction),
            sites(
                &expected
                    .iter()
                    .map(|text| ("cache.ts", *text))
                    .collect::<Vec<_>>()
            ),
            "{context}: {needle}"
        );
    };
    use FlowDirection::{Backward, Forward};
    for (read, needle, expected) in [
        ("return map.get(id)", "map.get(id)", &["mapValue"][..]),
        ("return [items[id]", "items[id]", &["indexed", "pushed"][..]),
        (
            "items.find(x => x.length > 2)",
            "items.find(x => x.length > 2)",
            &["indexed", "pushed"][..],
        ),
        ("return cache[id]", "cache[id]", &["objectValue"][..]),
        ("of keys.values()", "keys.values()", &["value"][..]),
        ("of keys)", "keys", &["value"][..]),
        ("of items)", "items", &["indexed", "pushed"][..]),
        (
            "return this.#keys.get(id)",
            "this.#keys.get(id)",
            &["privateValue"][..],
        ),
        (
            "return this.#cache.get(id)",
            "this.#cache.get(id)",
            &["weakValue"][..],
        ),
        (
            "return this.cache.get(id)",
            "this.cache.get(id)",
            &["publicValue"][..],
        ),
    ] {
        expect(read, needle, Backward, expected);
    }
    expect(
        "map.set(id, mapValue)",
        "mapValue",
        Forward,
        &["map.get(id)"],
    );
    expect(
        "items.push(pushed)",
        "pushed",
        Forward,
        &["items", "items[id]", "items.find(x => x.length > 2)"],
    );
    expect(
        "keys.add(value)",
        "value",
        Forward,
        &["keys", "keys.values()"],
    );
    expect(
        "cache[id] = objectValue",
        "objectValue",
        Forward,
        &["cache[id]"],
    );
    expect(
        "this.#keys.set(id, privateValue)",
        "privateValue",
        Forward,
        &["this.#keys.get(id)"],
    );
}

#[test]
fn cache_flow_does_not_mix_slots_or_assume_opaque_containers() {
    let dir = TempDir::new().unwrap();
    let source = r#"
const a = new Map();
const b = new Map();
a.set(id, onlyA);
b.set(id, onlyB);
consume(a.get(id), b.get(id));
class First {
  #keys = new Map();
  add(id, firstValue) { this.#keys.set(id, firstValue); }
  get(id) { return this.#keys.get(id); }
}
class Second {
  #keys = new Map();
  add(id, secondValue) { this.#keys.set(id, secondValue); }
  load(id) { return this.#keys.get(id); }
}
const escaped = new Map();
escaped.set(id, secret);
opaque(escaped);
consume(escaped.get(id));
let rebound = new Map();
rebound.set(id, old);
rebound = new Map();
consume(rebound.get(id));
function shadow(Map) {
  const fake = new Map();
  fake.set(id, notAMap);
  return fake.get(id);
}
"#;
    fs::write(dir.path().join("cache.js"), source).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    for (context, needle, expected) in [
        ("a.get(id)", "a.get(id)", Some("onlyA")),
        ("b.get(id)", "b.get(id)", Some("onlyB")),
        (
            "get(id) { return this.#keys",
            "this.#keys.get(id)",
            Some("firstValue"),
        ),
        (
            "load(id) { return this.#keys",
            "this.#keys.get(id)",
            Some("secondValue"),
        ),
        ("escaped.get(id)", "escaped.get(id)", None),
        ("rebound.get(id)", "rebound.get(id)", None),
        ("fake.get(id)", "fake.get(id)", None),
    ] {
        assert_eq!(
            hops(
                &analyzer,
                &dir,
                "cache.js",
                context_for_cache_read(source, context, needle),
                needle,
                FlowDirection::Backward
            ),
            sites(
                &expected
                    .into_iter()
                    .map(|text| ("cache.js", text))
                    .collect::<Vec<_>>()
            ),
            "{context}"
        );
    }
}

fn context_for_cache_read<'a>(source: &'a str, prefix: &str, needle: &str) -> &'a str {
    let suffix = &source[source.find(prefix).unwrap()..];
    &suffix[..suffix.find(needle).unwrap() + needle.len()]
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

/// `opts.password = secret; log(opts)`: the object holds the secret, so
/// `uses` goes on at `opts` and reaches the log (and the bracket form too).
#[test]
fn a_store_into_an_object_carries_on_at_the_object() {
    let dir = TempDir::new().unwrap();
    let source = r#"declare function log(x: unknown): void;
export function dot(secret: string) {
  const opts: any = {};
  opts.password = secret;
  log(opts);
}
export function bracket(secret: string) {
  const bag: Record<string, string> = {};
  bag["password"] = secret;
  log(bag);
}
"#;
    fs::write(dir.path().join("app.ts"), source).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let uses = FlowOptions {
        direction: FlowDirection::Forward,
        one_hop: true,
        across_calls: true,
        ..Default::default()
    };
    for (store, object) in [
        ("opts.password = secret", "opts"),
        ("bag[\"password\"] = secret", "bag"),
    ] {
        let steps = ask(&analyzer, &dir, "app.ts", store, "secret", uses);
        assert!(
            steps
                .iter()
                .any(|(_, text, via)| text == object && *via == FlowEdgeKind::Store),
            "{store}: {steps:?}"
        );
    }
}

/// Two mutually recursive converters that call methods on what they
/// return (the shape of zod's `fromJSONSchema`, where one `sources` lookup
/// took minutes): summarizing them must resolve each call once per query,
/// not once for every edge and parameter that reaches it.
#[test]
fn summarizing_mutual_recursion_resolves_each_call_once() {
    const SITES: usize = 8;
    let mut source = String::from(
        "class Schema { check(x: any) { return this; } rest(x: any) { return this; } and(x: any) { return this; } optional() { return this; } }\n\
         const z = { tuple(items: any[]) { return new Schema(); }, any() { return new Schema(); } };\n\
         function base(s: any, ctx: any): Schema {\n  let out = z.any();\n",
    );
    for i in 0..SITES {
        source.push_str(&format!(
            "  if (s.k{i}) {{ let r{i} = convert(s.k{i}, ctx); r{i} = r{i}.check(s.c{i}); out = r{i}.rest(convert(s.r{i}, ctx)); }}\n"
        ));
    }
    source.push_str("  return out.optional();\n}\nfunction convert(s: any, ctx: any): Schema {\n");
    for i in 0..SITES {
        source.push_str(&format!(
            "  if (s.u{i}) {{ const items = s.u{i}.map((item: any) => convert(item, ctx)); return z.tuple(items).and(base(s, ctx)); }}\n"
        ));
    }
    source.push_str("  const b = base(s, ctx);\n  return b.check(ctx);\n}\n");
    source.push_str("export function entry(s: any) { return convert(s, {}); }\n");
    // Every call has an opening parenthesis (so do the declarations).
    let calls = source.matches('(').count();

    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("convert.ts"), &source).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let sources = FlowOptions {
        direction: FlowDirection::Backward,
        one_hop: true,
        across_calls: true,
        ..Default::default()
    };
    let before = language_flow::summary::calls_resolved();
    let steps = ask(
        &analyzer,
        &dir,
        "convert.ts",
        "s.u0.map((item: any) => convert(item, ctx))",
        "convert(item, ctx)",
        sources,
    );
    let resolved = language_flow::summary::calls_resolved() - before;
    assert!(!steps.is_empty());
    assert!(
        resolved <= calls,
        "{resolved} call resolutions for {calls} calls"
    );
}
