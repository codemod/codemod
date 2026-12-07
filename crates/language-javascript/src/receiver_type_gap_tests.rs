//! Member lookups through declared types, past what
//! `receiver_type_tests` covers: generic arguments given through `extends`,
//! wrappers that keep the members (`Readonly`, `Partial`, `Pick`, ...),
//! what methods and functions return (declared, or the one class every
//! return gives), `await` of a promise, and static factories. A generic
//! with no argument, `any`, returns of two classes, a `Pick` that leaves
//! the member out and an interface implemented twice give no answer.

use crate::accurate::AccurateAnalyzer;
use crate::lightweight::LightweightAnalyzer;
use language_core::{
    ByteRange, CallGraphOptions, DefinitionOptions, FlowDirection, FlowEdgeKind, FlowOptions,
};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

const REPO: &str = r#"export class Repo {
  items: string[] = [];
  static shared: Repo;
  find(id: string) { return "repo"; }
  count() { return this.items.length; }
  static create(): Repo { return Repo.shared; }
  static get instance(): Repo { return Repo.shared; }
}

export class Other {
  static shared: Other;
  find(id: string) { return "other"; }
}

export class Box<T> {
  v: T;
  constructor(v: T) { this.v = v; }
}
export class RepoBox extends Box<Repo> {}
export class Pair<A, B> extends Box<B> {}
export class Mid<T> extends Box<T> {}
export class Deep extends Mid<Repo> {}
export class Raw extends Box {}
export class AnyBox extends Box<any> {}

export interface ICache {
  get(key: string): string;
}
export class MemCache implements ICache {
  get(key: string) { return "mem"; }
}
export class RedisCache implements ICache {
  get(key: string) { return "redis"; }
}

export function makeRepo(): Repo { return Repo.shared; }
export function passRepo(r: Repo) { return r; }
export function eitherRepo(flag: boolean) {
  if (flag) return Repo.shared;
  return Other.shared;
}
export function makeAny(): any { return null; }
export function makeT<T>(): T { return null as any; }
export async function loadRepo(): Promise<Repo> { return Repo.shared; }
export async function loadPassed(r: Repo) { return r; }
"#;

const SVC: &str = r#"import {
  Repo, Other, RepoBox, Pair, Deep, Raw, AnyBox, ICache,
  makeRepo, passRepo, eitherRepo, makeAny, makeT, loadRepo, loadPassed,
} from "./repo";

export class Svc {
  private repo: Repo;
  private other: Other;
  constructor(repo: Repo, other: Other) { this.repo = repo; this.other = other; }
  getRepo(): Repo { return this.repo; }
  inferred() { return this.repo; }
  async fetchRepo(): Promise<Repo> { return this.repo; }
  mixed(flag: boolean) { return flag ? this.repo : this.other; }

  async useMethods() {
    this.getRepo().find("m1");
    this.inferred().find("m2");
    (await this.fetchRepo()).find("m3");
  }

  reset() { this.getRepo().items = []; }
}

export async function shapes(
  rb: RepoBox,
  pair: Pair<Other, Repo>,
  deep: Deep,
  raw: Raw,
  anyBox: AnyBox,
  ro: Readonly<Repo>,
  part: Partial<Repo>,
  req: Required<Repo>,
  nn: NonNullable<Repo | null>,
  picked: Pick<Repo, "find" | "count">,
  omitted: Omit<Repo, "items">,
  pickedOut: Pick<Repo, "items">,
  omittedOut: Omit<Repo, "find">,
  cache: Partial<ICache>,
  svc: Svc,
) {
  rb.v.find("g1");
  pair.v.find("g2");
  deep.v.find("g3");
  new RepoBox(Repo.shared).v.find("g4");
  raw.v.find("gx1");
  anyBox.v.find("gx2");
  ro.find("w1");
  part.find("w2");
  req.find("w3");
  nn.find("w4");
  picked.find("w5");
  omitted.find("w6");
  pickedOut.find("wx1");
  omittedOut.find("wx2");
  cache.get("wx3");
  makeRepo().find("r1");
  passRepo(Repo.shared).find("r2");
  svc.getRepo().find("r3");
  (await loadRepo()).find("r4");
  const loaded = await loadRepo();
  loaded.find("r5");
  (await loadPassed(Repo.shared)).find("r6");
  eitherRepo(true).find("rx1");
  makeAny().find("rx2");
  makeT().find("rx3");
  svc.mixed(true).find("rx4");
  loadRepo().find("rx5");
  Repo.create().find("s1");
  Repo.instance.find("s2");
}
"#;

fn workspace() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("repo.ts"), REPO).unwrap();
    fs::write(dir.path().join("svc.ts"), SVC).unwrap();
    dir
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

/// `file: the line, trimmed [the text at it]`.
fn describe(file: &Path, content: &str, range: ByteRange) -> String {
    let start = range.start as usize;
    let line_start = content[..start].rfind('\n').map_or(0, |i| i + 1);
    let line_end = content[start..]
        .find('\n')
        .map_or(content.len(), |i| start + i);
    format!(
        "{}: {} [{}]",
        file.file_name().unwrap().to_string_lossy(),
        content[line_start..line_end].trim(),
        &content[start..range.end as usize],
    )
}

/// The definition of the last member in `needle` (`rb.v.find("g1")`).
fn definition(analyzer: &AccurateAnalyzer, dir: &TempDir, needle: &str) -> Option<String> {
    let path = dir.path().join("svc.ts");
    let callee = &needle[..needle.rfind('(').unwrap_or(needle.len())];
    let name = callee.rsplit('.').next().unwrap();
    let start = SVC.find(needle).expect("needle") + callee.len() - name.len();
    assert_eq!(
        SVC.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let range = ByteRange::new(start as u32, (start + name.len()) as u32);
    let def = analyzer
        .get_definition(&path, SVC, range, DefinitionOptions::default())
        .unwrap()?;
    Some(describe(
        &def.location.file_path,
        &def.content,
        def.location.range,
    ))
}

/// `call site -> the resolved function's line` for each call the function
/// named `name` in svc.ts makes.
fn callees(analyzer: &AccurateAnalyzer, dir: &TempDir, name: &str) -> Vec<String> {
    let path = dir.path().join("svc.ts");
    let result = analyzer
        .call_graph(&path, SVC, at(SVC, name, name), CallGraphOptions::default())
        .unwrap();
    let mut found: Vec<String> = result
        .files
        .iter()
        .flat_map(|file| {
            file.entries.iter().map(|entry| {
                let site = entry
                    .call_site
                    .as_ref()
                    .map(|(_, range)| SVC[range.start as usize..range.end as usize].to_string())
                    .unwrap_or_default();
                let target = if entry.resolved {
                    let line_start = file.content[..entry.range.start as usize]
                        .rfind('\n')
                        .map_or(0, |i| i + 1);
                    let line_end = file.content[line_start..]
                        .find('\n')
                        .map_or(file.content.len(), |i| line_start + i);
                    file.content[line_start..line_end].trim().to_string()
                } else {
                    "unresolved".to_string()
                };
                format!("{site} -> {target}")
            })
        })
        .collect();
    found.sort();
    found
}

const REPO_FIND: &str = "repo.ts: find(id: string) { return \"repo\"; } [find]";
const FIND_BODY: &str = "find(id: string) { return \"repo\"; }";

/// Uses of Repo.find that resolve.
const POSITIVE: &[&str] = &[
    "this.getRepo().find(\"m1\")",
    "this.inferred().find(\"m2\")",
    "(await this.fetchRepo()).find(\"m3\")",
    "rb.v.find(\"g1\")",
    "pair.v.find(\"g2\")",
    "deep.v.find(\"g3\")",
    "new RepoBox(Repo.shared).v.find(\"g4\")",
    "ro.find(\"w1\")",
    "part.find(\"w2\")",
    "req.find(\"w3\")",
    "nn.find(\"w4\")",
    "picked.find(\"w5\")",
    "omitted.find(\"w6\")",
    "makeRepo().find(\"r1\")",
    "passRepo(Repo.shared).find(\"r2\")",
    "svc.getRepo().find(\"r3\")",
    "(await loadRepo()).find(\"r4\")",
    "loaded.find(\"r5\")",
    "(await loadPassed(Repo.shared)).find(\"r6\")",
    "Repo.create().find(\"s1\")",
    "Repo.instance.find(\"s2\")",
];

/// Uses that stay unanswered.
const NEGATIVE: &[&str] = &[
    "raw.v.find(\"gx1\")",
    "anyBox.v.find(\"gx2\")",
    "pickedOut.find(\"wx1\")",
    "omittedOut.find(\"wx2\")",
    "eitherRepo(true).find(\"rx1\")",
    "makeAny().find(\"rx2\")",
    "makeT().find(\"rx3\")",
    "svc.mixed(true).find(\"rx4\")",
    "loadRepo().find(\"rx5\")",
];

#[test]
fn definition_follows_extends_wrappers_returns_and_statics() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    for needle in POSITIVE {
        assert_eq!(
            definition(&analyzer, &dir, needle).as_deref(),
            Some(REPO_FIND),
            "{needle}"
        );
    }
}

#[test]
fn unknown_shapes_have_no_member_definition() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    for needle in NEGATIVE {
        assert_eq!(definition(&analyzer, &dir, needle), None, "{needle}");
    }
    // Partial of an interface implemented twice: the interface's own
    // member, as for the interface itself, never one implementation.
    assert_eq!(
        definition(&analyzer, &dir, "cache.get(\"wx3\")").as_deref(),
        Some("repo.ts: get(key: string): string; [get]")
    );
}

#[test]
fn references_of_a_method_include_the_new_shapes_only() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let path = dir.path().join("repo.ts");
    let result = analyzer
        .find_references(&path, REPO, at(REPO, FIND_BODY, "find"))
        .unwrap();
    let mut uses: Vec<String> = result
        .files
        .iter()
        .filter(|file| file.file_path.ends_with("svc.ts"))
        .flat_map(|file| {
            file.locations
                .iter()
                .map(|l| describe(&file.file_path, &file.content, l.range))
        })
        .collect();
    uses.sort();
    uses.dedup();
    let mut expected: Vec<String> = POSITIVE
        .iter()
        .map(|site| format!("svc.ts: {site}; [find]"))
        .collect();
    expected.sort();
    assert_eq!(uses, expected);
}

#[test]
fn callees_follow_the_new_shapes() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let methods = callees(&analyzer, &dir, "useMethods");
    let shapes = callees(&analyzer, &dir, "shapes");
    let all: Vec<&String> = methods.iter().chain(&shapes).collect();
    for site in POSITIVE {
        let line = format!("{site} -> {FIND_BODY}");
        assert!(all.contains(&&line), "{site}: {all:?}");
    }
    for site in NEGATIVE.iter().chain(&["cache.get(\"wx3\")"]) {
        let line = format!("{site} -> unresolved");
        assert!(all.contains(&&line), "{site}: {all:?}");
    }
}

#[test]
fn field_edges_follow_a_method_result() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // `this.items` in Repo reads what `this.getRepo().items = []` stores.
    let read = at(REPO, "this.items.length", "this.items");
    let result = analyzer
        .data_flow(
            &dir.path().join("repo.ts"),
            REPO,
            read,
            FlowOptions {
                direction: FlowDirection::Backward,
                one_hop: true,
                across_calls: true,
                ..Default::default()
            },
        )
        .unwrap();
    let fields: Vec<String> = result
        .files
        .iter()
        .flat_map(|file| {
            file.steps
                .iter()
                .filter(|s| s.via == FlowEdgeKind::Field)
                .map(|s| describe(Path::new(&file.file_path), &file.content, s.range))
        })
        .collect();
    assert!(
        fields.contains(
            &"svc.ts: reset() { this.getRepo().items = []; } [this.getRepo().items]".to_string()
        ),
        "{fields:?}"
    );
}

#[test]
fn a_call_result_the_values_answer_keeps_its_answer() {
    // `makeApi(): Api` returns an object literal: the definition stays on
    // the literal's method, not the interface's.
    const ONE: &str = r#"interface Api {
  call(): string;
}
function makeApi(): Api {
  return { call() { return "literal"; } };
}
makeApi().call();
"#;
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("one.ts");
    fs::write(&path, ONE).unwrap();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let range = at(ONE, "makeApi().call", "call");
    let def = analyzer
        .get_definition(&path, ONE, range, DefinitionOptions::default())
        .unwrap()
        .expect("a definition");
    assert_eq!(
        describe(&def.location.file_path, &def.content, def.location.range),
        "one.ts: return { call() { return \"literal\"; } }; [call]"
    );
}

#[test]
fn lightweight_follows_method_results_in_one_file() {
    const ONE: &str = r#"class Repo {
  find(id: string) { return id; }
}
class Svc {
  constructor(private repo: Repo) {}
  getRepo(): Repo { return this.repo; }
  async load(): Promise<Readonly<Repo>> { return this.repo; }
  async run() {
    this.getRepo().find("a");
    (await this.load()).find("b");
  }
}
"#;
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("one.ts");
    fs::write(&path, ONE).unwrap();
    let analyzer = LightweightAnalyzer::new();
    for needle in ["getRepo().find", "load()).find"] {
        let range = at(ONE, needle, "find");
        let def = analyzer
            .get_definition(&path, ONE, range, DefinitionOptions::default())
            .unwrap()
            .unwrap_or_else(|| panic!("a definition for {needle}"));
        assert_eq!(
            describe(&def.location.file_path, &def.content, def.location.range),
            "one.ts: find(id: string) { return id; } [find]",
            "{needle}"
        );
    }
}
