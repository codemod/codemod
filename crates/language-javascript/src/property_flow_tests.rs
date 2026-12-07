//! Property flow across functions (`via: "field"`): a read of `o.p` and the
//! stores into `.p` of the same object in other functions.

use crate::accurate::AccurateAnalyzer;
use crate::dataflow::{CallFact, FileFlow};
use crate::flow_query::{CallerIndexSlot, FlowHost};
use language_core::{
    ByteRange, CallEdgeKind, FlowDirection, FlowEdgeKind, FlowOptions, FlowResult, FunctionRef,
    UnparsedFile,
};
use language_flow::property::{links, Scope};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tempfile::TempDir;

const SVC: &str = r#"import { Repo } from "./repo";

export class Svc {
  label = "default";
  limit: number;
  private repo: Repo;

  constructor(repo: Repo) {
    this.repo = repo;
  }

  setLimit(n: number) {
    this.limit = n;
  }

  run() {
    return this.repo.find(this.limit, this.label);
  }

  static count = 0;
  static bump() { return Svc.count; }
}

export class Sub extends Svc {
  peek() { return this.limit; }
}

export class Sibling {
  limit = 99;
  show() { return this.limit; }
}
"#;

const CONFIG: &str = r#"export const config = { debug: false, level: 0 };

export function enableDebug(flag: boolean) {
  config.debug = flag;
}

export function isDebug() {
  return config.debug;
}

export function readDebug() {
  const { debug } = config;
  return debug;
}

const a = { p: 1 };
const b = { p: 2 };
function writeA(v) { a.p = v; }
function readB() { return b.p; }

function make() { return { q: 0 }; }
const m1 = make();
const m2 = make();
function writeM1(v) { m1.q = v; }
function readM2() { return m2.q; }
function readM1() { return m1.q; }
"#;

const OTHER: &str = r#"import { Svc } from "./svc";
import { config } from "./config";

export function inspect(svc: Svc) { return svc.limit; }
export function anything(x: any) { return x.limit; }
export function untyped(x) { return x.limit; }
export function computed(svc: Svc, k: string) { return svc[k]; }
export function level() { return config.level; }

export function setup() {
  const svc = new Svc(null);
  svc.setLimit(5);
  config.level = 3;
}
"#;

const REPO: &str = "export class Repo { find(a, b) { return [a, b]; } }\n";

fn workspace() -> TempDir {
    let dir = TempDir::new().unwrap();
    for (name, content) in [
        ("svc.ts", SVC),
        ("config.ts", CONFIG),
        ("other.ts", OTHER),
        ("repo.ts", REPO),
    ] {
        fs::write(dir.path().join(name), content).unwrap();
    }
    dir
}

fn content_of(file: &str) -> &'static str {
    match file {
        "svc.ts" => SVC,
        "config.ts" => CONFIG,
        "other.ts" => OTHER,
        "repo.ts" => REPO,
        _ => panic!("no file {file}"),
    }
}

/// The range of `name` inside the one occurrence of `needle`.
fn at(content: &str, needle: &str, name: &str) -> ByteRange {
    assert_eq!(
        content.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let start = content.find(needle).unwrap() + needle.find(name).unwrap();
    ByteRange::new(start as u32, (start + name.len()) as u32)
}

/// `file: text` of each step reached by `via`.
fn steps_via(result: &FlowResult, via: FlowEdgeKind) -> Vec<String> {
    let mut found: Vec<String> = result
        .files
        .iter()
        .flat_map(|file| {
            file.steps.iter().filter(move |s| s.via == via).map(|s| {
                let start = s.range.start as usize;
                format!(
                    "{}:{}: {}",
                    Path::new(&file.file_path)
                        .file_name()
                        .unwrap()
                        .to_string_lossy(),
                    file.content[..start].matches('\n').count() + 1,
                    &file.content[start..s.range.end as usize]
                )
            })
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

fn flow(
    analyzer: &AccurateAnalyzer,
    dir: &TempDir,
    file: &str,
    range: ByteRange,
    options: FlowOptions,
) -> FlowResult {
    let path = dir.path().join(file);
    analyzer
        .data_flow(&path, content_of(file), range, options)
        .unwrap()
}

fn hop(direction: FlowDirection) -> FlowOptions {
    FlowOptions {
        direction,
        one_hop: true,
        across_calls: true,
        ..Default::default()
    }
}

fn sources(
    analyzer: &AccurateAnalyzer,
    dir: &TempDir,
    file: &str,
    range: ByteRange,
) -> Vec<String> {
    let result = flow(analyzer, dir, file, range, hop(FlowDirection::Backward));
    steps_via(&result, FlowEdgeKind::Field)
}

fn uses(analyzer: &AccurateAnalyzer, dir: &TempDir, file: &str, range: ByteRange) -> Vec<String> {
    let result = flow(analyzer, dir, file, range, hop(FlowDirection::Forward));
    steps_via(&result, FlowEdgeKind::Field)
}

#[test]
fn constructor_store_feeds_a_method_read() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let read = at(SVC, "this.repo.find", "this.repo");
    assert_eq!(
        sources(&analyzer, &dir, "svc.ts", read),
        ["svc.ts:9: this.repo"]
    );
    // The step is the store in the constructor, and it goes on to the value.
    let result = flow(
        &analyzer,
        &dir,
        "svc.ts",
        read,
        FlowOptions {
            direction: FlowDirection::Backward,
            ..Default::default()
        },
    );
    let stored = steps_via(&result, FlowEdgeKind::Store);
    assert!(stored.contains(&"svc.ts:9: repo".to_string()), "{stored:?}");
}

#[test]
fn field_initializer_is_a_store() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let read = at(SVC, "this.label);", "this.label");
    assert_eq!(
        sources(&analyzer, &dir, "svc.ts", read),
        ["svc.ts:4: label = \"default\""]
    );
}

#[test]
fn setter_method_feeds_other_methods_subclasses_and_typed_receivers() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // Backward from the read in run(): the store in setLimit().
    let read = at(SVC, "this.limit, this.label", "this.limit");
    assert_eq!(
        sources(&analyzer, &dir, "svc.ts", read),
        ["svc.ts:13: this.limit"]
    );
    // Forward from the stored value: the store goes on (not a stop) ...
    let n = at(SVC, "this.limit = n", "n");
    let result = flow(&analyzer, &dir, "svc.ts", n, hop(FlowDirection::Forward));
    let store = result.files[0]
        .steps
        .iter()
        .find(|s| s.via == FlowEdgeKind::Store)
        .expect("a store step");
    assert!(!store.stop, "a store read elsewhere is not a stop");
    // ... to the reads: this class's methods, a subclass, a receiver
    // declared as the class. Not a sibling class, `any`, an untyped
    // parameter or a computed key.
    let target = at(SVC, "this.limit = n", "this.limit");
    assert_eq!(
        uses(&analyzer, &dir, "svc.ts", target),
        [
            "other.ts:4: svc.limit",
            "svc.ts:17: this.limit",
            "svc.ts:25: this.limit",
        ]
    );
}

#[test]
fn typed_parameter_reads_the_class_stores() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let read = at(OTHER, "return svc.limit", "svc.limit");
    assert_eq!(
        sources(&analyzer, &dir, "other.ts", read),
        ["svc.ts:13: this.limit"]
    );
}

#[test]
fn unknown_receivers_do_not_link() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    for needle in ["x: any) { return x.limit", "x) { return x.limit"] {
        let read = at(OTHER, needle, "x.limit");
        assert!(
            sources(&analyzer, &dir, "other.ts", read).is_empty(),
            "{needle}"
        );
    }
    let read = at(OTHER, "svc[k]", "svc[k]");
    assert!(sources(&analyzer, &dir, "other.ts", read).is_empty());
    // A sibling class's own field.
    let read = at(SVC, "show() { return this.limit", "this.limit");
    assert_eq!(
        sources(&analyzer, &dir, "svc.ts", read),
        ["svc.ts:29: limit = 99"]
    );
    // A static access is the class, not an instance.
    let read = at(SVC, "Svc.count", "Svc.count");
    assert!(sources(&analyzer, &dir, "svc.ts", read).is_empty());
}

#[test]
fn module_level_config_object() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let read = at(CONFIG, "return config.debug", "config.debug");
    assert_eq!(
        sources(&analyzer, &dir, "config.ts", read),
        ["config.ts:1: false", "config.ts:4: config.debug"]
    );
    let store = at(CONFIG, "config.debug = flag", "config.debug");
    assert_eq!(
        uses(&analyzer, &dir, "config.ts", store),
        ["config.ts:12: debug", "config.ts:8: config.debug"]
    );
    // Imported and written in another file.
    let read = at(OTHER, "return config.level", "config.level");
    assert_eq!(
        sources(&analyzer, &dir, "other.ts", read),
        ["config.ts:1: 0", "other.ts:13: config.level"]
    );
}

#[test]
fn two_objects_do_not_link() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let read = at(CONFIG, "return b.p", "b.p");
    assert_eq!(
        sources(&analyzer, &dir, "config.ts", read),
        ["config.ts:17: 2"]
    );
    // Two results of one factory are two objects; one binding is one.
    let read = at(CONFIG, "return m2.q", "m2.q");
    assert!(sources(&analyzer, &dir, "config.ts", read).is_empty());
    let read = at(CONFIG, "return m1.q", "m1.q");
    assert_eq!(
        sources(&analyzer, &dir, "config.ts", read),
        ["config.ts:24: m1.q"]
    );
}

#[test]
fn walks_follow_field_steps() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let read = at(SVC, "this.limit, this.label", "this.limit");
    // In the file: the store, then the parameter that was stored.
    let result = flow(
        &analyzer,
        &dir,
        "svc.ts",
        read,
        FlowOptions {
            direction: FlowDirection::Backward,
            ..Default::default()
        },
    );
    assert_eq!(
        steps_via(&result, FlowEdgeKind::Field),
        ["svc.ts:13: this.limit"]
    );
    assert!(steps_via(&result, FlowEdgeKind::Store).contains(&"svc.ts:13: n".to_string()));
    // Across calls: on to the argument at the caller.
    let result = flow(
        &analyzer,
        &dir,
        "svc.ts",
        read,
        FlowOptions {
            direction: FlowDirection::Backward,
            interprocedural: true,
            ..Default::default()
        },
    );
    let assigned = steps_via(&result, FlowEdgeKind::Assign);
    assert!(
        assigned.contains(&"other.ts:12: 5".to_string()),
        "{assigned:?}"
    );
    // Forward from the argument: into setLimit, stored, read in run().
    let five = at(OTHER, "setLimit(5)", "5");
    let result = flow(
        &analyzer,
        &dir,
        "other.ts",
        five,
        FlowOptions {
            direction: FlowDirection::Forward,
            interprocedural: true,
            ..Default::default()
        },
    );
    let fields = steps_via(&result, FlowEdgeKind::Field);
    assert!(
        fields.contains(&"other.ts:4: svc.limit".to_string()),
        "{fields:?}"
    );
    assert!(
        fields.contains(&"svc.ts:17: this.limit".to_string()),
        "{fields:?}"
    );
}

/// The analyzer without its tables: field links scan each file's text, as
/// they did before the property index.
struct NoIndex<'a>(&'a AccurateAnalyzer);

impl FlowHost for NoIndex<'_> {
    fn canonical(&self, path: &Path) -> PathBuf {
        self.0.canonical(path)
    }
    fn flow(&self, path: &Path) -> Option<Arc<FileFlow>> {
        self.0.flow(path)
    }
    fn content(&self, path: &Path) -> Option<Arc<str>> {
        FlowHost::content(self.0, path)
    }
    fn resolve_import(
        &self,
        from: &Path,
        specifier: &str,
        name: &str,
    ) -> Option<(PathBuf, ByteRange)> {
        self.0.resolve_import(from, specifier, name)
    }
    fn module_path(&self, from: &Path, specifier: &str) -> Option<PathBuf> {
        self.0.module_path(from, specifier)
    }
    fn submodule(&self, from: &Path, specifier: &str, name: &str) -> Option<String> {
        self.0.submodule(from, specifier, name)
    }
    fn resolve_unbound(&self, from: &Path, name: &str) -> Option<(PathBuf, ByteRange)> {
        self.0.resolve_unbound(from, name)
    }
    fn workspace_files(&self) -> Vec<PathBuf> {
        self.0.workspace_files()
    }
    fn import_parse_error(&self, from: &Path, specifier: &str) -> Option<UnparsedFile> {
        self.0.import_parse_error(from, specifier)
    }
    fn parse_failures(&self) -> Vec<UnparsedFile> {
        self.0.parse_failures()
    }
    fn caller_index(&self) -> Option<&CallerIndexSlot> {
        None
    }
    fn typed_method_targets(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Vec<(PathBuf, u32)> {
        self.0.typed_method_targets(path, flow, call)
    }
    fn typed_declaration(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Option<FunctionRef> {
        self.0.typed_declaration(path, flow, call)
    }
    fn resolve_call(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Option<Vec<(PathBuf, u32, CallEdgeKind)>> {
        self.0.resolve_call(path, flow, call)
    }
    fn single_file(&self) -> bool {
        self.0.single_file()
    }
    fn relative_path(&self, path: &Path) -> String {
        self.0.relative_path(path)
    }
}

#[test]
fn indexed_links_match_the_text_scan() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let scan = NoIndex(&analyzer);
    let found = |host: &dyn FlowHost, path: &Path, flow: &Arc<FileFlow>, node, backward| {
        links(host, path, flow, node, backward, Scope::Workspace)
            .into_iter()
            .map(|(p, _, n)| (p, n))
            .collect::<Vec<_>>()
    };
    // `same_order`: before any file is added, the index lists files in the
    // scan's order; a file added later goes last in the index, while the
    // scan follows the analyzer's file table, whose order is a hash map's.
    let compare = |files: &[&str], same_order: bool| {
        let mut linked = 0;
        for file in files {
            let path = analyzer.canonical(&dir.path().join(file));
            let flow = analyzer.flow(&path).unwrap();
            for node in 0..flow.nodes.len() as u32 {
                for backward in [true, false] {
                    // Twice: the second answer comes from the memo.
                    for _ in 0..2 {
                        let mut indexed = found(&analyzer, &path, &flow, node, backward);
                        let mut scanned = found(&scan, &path, &flow, node, backward);
                        if !same_order {
                            indexed.sort();
                            scanned.sort();
                        }
                        assert_eq!(indexed, scanned, "{file} node {node} backward {backward}");
                        linked += usize::from(!indexed.is_empty());
                    }
                }
            }
        }
        linked
    };
    let linked = compare(&["svc.ts", "config.ts", "other.ts", "repo.ts"], true);
    assert!(linked > 10, "only {linked} accesses linked");

    // An edit and a new file in the middle of the step: the index follows.
    let edited = format!("{OTHER}export function more(svc: Svc) {{ return svc.label; }}\n");
    let extra = "import { Svc } from \"./svc\";\nexport const peek = (s: Svc) => s.limit;\n";
    fs::write(dir.path().join("other.ts"), &edited).unwrap();
    fs::write(dir.path().join("extra.ts"), extra).unwrap();
    analyzer
        .process_file(&dir.path().join("other.ts"), &edited)
        .unwrap();
    analyzer
        .process_file(&dir.path().join("extra.ts"), extra)
        .unwrap();
    compare(&["svc.ts", "other.ts", "extra.ts"], false);
    let svc = analyzer.canonical(&dir.path().join("svc.ts"));
    let flow = analyzer.flow(&svc).unwrap();
    let store = flow
        .nodes
        .iter()
        .position(|n| n.name.as_deref() == Some("limit") && n.function.is_some())
        .unwrap() as u32;
    let reads: Vec<String> = found(&analyzer, &svc, &flow, store, false)
        .into_iter()
        .map(|(p, _)| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert!(reads.contains(&"extra.ts".to_string()), "{reads:?}");
}

/// A subclass in another file, literals and a class that extends nothing
/// with the same property names.
const FAR: &str = r#"import { Svc } from "./svc";

export class Far extends Svc {
  look() { return this.limit; }
}

export class Plain {
  limit = 7;
  label: string;
  show() { return this.limit + this.label; }
  set(v: string) { this.label = v; }
}

export const local = { limit: 1, label: "x" };
export function peek() { return local.limit; }
export function make() { return { limit: 2 }.limit; }
"#;

/// A module with no imports.
const LONE: &str =
    "export const lone = { limit: 3 };\nexport function peekLone() { return lone.limit; }\n";

#[test]
fn primed_index_and_skipped_files_link_like_the_text_scan() {
    let dir = workspace();
    fs::write(dir.path().join("far.ts"), FAR).unwrap();
    fs::write(dir.path().join("lone.ts"), LONE).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let scan = NoIndex(&analyzer);
    let found = |host: &dyn FlowHost, path: &Path, flow: &Arc<FileFlow>, node, backward| {
        let mut found: Vec<(PathBuf, u32)> =
            links(host, path, flow, node, backward, Scope::Workspace)
                .into_iter()
                .map(|(p, _, n)| (p, n))
                .collect();
        found.sort();
        found
    };
    // The first query, from a file that imports nothing, builds the index
    // while the rest of the workspace is parsed (its lists are primed).
    let lone = analyzer.canonical(&dir.path().join("lone.ts"));
    let lone_flow = analyzer.flow(&lone).unwrap();
    let read = lone_flow
        .nodes
        .iter()
        .rposition(|n| n.name.as_deref() == Some("limit"))
        .unwrap() as u32;
    let first = found(&analyzer, &lone, &lone_flow, read, true);
    assert_eq!(first.len(), 1, "{first:?}");
    let compare = |files: &[&str]| {
        let mut linked: Vec<String> = Vec::new();
        for file in files {
            let path = analyzer.canonical(&dir.path().join(file));
            let flow = analyzer.flow(&path).unwrap();
            for node in 0..flow.nodes.len() as u32 {
                for backward in [true, false] {
                    // Twice: the second answer comes from the memo.
                    for _ in 0..2 {
                        let indexed = found(&analyzer, &path, &flow, node, backward);
                        let scanned = found(&scan, &path, &flow, node, backward);
                        assert_eq!(indexed, scanned, "{file} node {node} backward {backward}");
                        for (p, _) in indexed {
                            let to = p.file_name().unwrap().to_string_lossy().into_owned();
                            linked.push(format!("{file}->{to}"));
                        }
                    }
                }
            }
        }
        linked
    };
    let files = [
        "svc.ts",
        "config.ts",
        "other.ts",
        "repo.ts",
        "far.ts",
        "lone.ts",
    ];
    let linked = compare(&files);
    // A store in Svc reaches the subclass in far.ts; Plain and the
    // literals there link among themselves.
    assert!(linked.contains(&"svc.ts->far.ts".to_string()), "{linked:?}");
    assert!(linked.contains(&"far.ts->far.ts".to_string()), "{linked:?}");

    // An edit in the middle of the step: far.ts gets a subclass of Plain
    // and a literal inside a function.
    let edited = format!(
        "{FAR}export class Near extends Plain {{ peek() {{ return this.limit; }} }}\n\
         export function inner() {{ const o = {{ label: \"y\" }}; return o.label; }}\n"
    );
    fs::write(dir.path().join("far.ts"), &edited).unwrap();
    analyzer
        .process_file(&dir.path().join("far.ts"), &edited)
        .unwrap();
    compare(&files);
}
