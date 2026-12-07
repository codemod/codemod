//! Member lookups through declared types the values say nothing about:
//! chained members (`this.repo.find` with `repo: Repo`), nullable and
//! optional types, aliases, interfaces, generic fields and arrays. Unions
//! of two classes, `any` and a type parameter with no argument stay
//! unanswered.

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
  find(id: string) { return "repo"; }
  count() { return this.items.length; }
}

export interface IRepo {
  find(id: string): string;
}

export class SqlRepo implements IRepo {
  find(id: string) { return "sql"; }
}

export interface ICache {
  get(key: string): string;
}

export class MemCache implements ICache {
  get(key: string) { return "mem"; }
}

export class RedisCache implements ICache {
  get(key: string) { return "redis"; }
}

export class Box<T> {
  v: T;
  constructor(v: T) { this.v = v; }
}

export class Other {
  find(id: string) { return "other"; }
}

export type RepoAlias = Repo;
"#;

const SVC: &str = r#"import { Repo, IRepo, ICache, Box, Other, RepoAlias } from "./repo";

type LocalRepo = Repo;

export class Client {
  send(msg: string) { return msg; }
}

export class Svc {
  client: Client;
  private backup?: Repo;
  fresh = new Repo();
  constructor(private repo: Repo, client: Client) { this.client = client; }
  get store(): Repo { return this.repo; }

  run() {
    this.repo.find("a");
    this.store.find("b");
    this.backup?.find("c");
    this.fresh.find("d");
  }

  reset() { this.repo.items = []; }
}

export function useSvc(svc: Svc) {
  svc.client.send("hi");
}

export function shapes(
  maybe: Repo | null,
  opt: Repo | undefined,
  local: LocalRepo,
  aliased: RepoAlias,
  iface: IRepo,
  cache: ICache,
  box: Box<Repo>,
  anyBox: Box<any>,
  bare: Box,
  either: Repo | Other,
  loose: any,
  xs: Repo[],
  ys: Array<Repo>,
) {
  maybe?.find("1");
  opt.find("2");
  opt!.find("2b");
  local.find("3");
  aliased.find("4");
  iface.find("5");
  cache.get("6");
  box.v.find("7");
  anyBox.v.find("8");
  bare.v.find("9");
  either.find("10");
  loose.find("11");
  xs[0].find("12");
  for (const r of ys) r.find("13");
  xs.forEach((x) => x.find("14"));
}
"#;

fn workspace() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("repo.ts"), REPO).unwrap();
    fs::write(dir.path().join("svc.ts"), SVC).unwrap();
    dir
}

fn content_of(file: &str) -> &'static str {
    match file {
        "repo.ts" => REPO,
        "svc.ts" => SVC,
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

fn definition(analyzer: &AccurateAnalyzer, dir: &TempDir, needle: &str) -> Option<String> {
    let path = dir.path().join("svc.ts");
    let name = needle.rsplit('.').next().unwrap();
    let name = &name[..name.find('(').unwrap_or(name.len())];
    let range = at(SVC, needle, name);
    let def = analyzer
        .get_definition(&path, SVC, range, DefinitionOptions::default())
        .unwrap()?;
    Some(describe(
        &def.location.file_path,
        &def.content,
        def.location.range,
    ))
}

fn references(
    analyzer: &AccurateAnalyzer,
    dir: &TempDir,
    file: &str,
    range: ByteRange,
) -> Vec<String> {
    let path = dir.path().join(file);
    let result = analyzer
        .find_references(&path, content_of(file), range)
        .unwrap();
    let mut found: Vec<String> = result
        .files
        .iter()
        .flat_map(|file| {
            file.locations
                .iter()
                .map(|l| describe(&file.file_path, &file.content, l.range))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// `callee text -> resolved function name` for each call the function at
/// `needle` makes.
fn callees(analyzer: &AccurateAnalyzer, dir: &TempDir, needle: &str) -> Vec<String> {
    let path = dir.path().join("svc.ts");
    let result = analyzer
        .call_graph(
            &path,
            SVC,
            at(SVC, needle, needle),
            CallGraphOptions::default(),
        )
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

#[test]
fn definition_follows_chained_members() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // A constructor parameter property, a getter's return type, an
    // optional field and a field with no type holding a `new Repo()`.
    for needle in [
        "this.repo.find",
        "this.store.find",
        "this.backup?.find",
        "this.fresh.find",
    ] {
        assert_eq!(
            definition(&analyzer, &dir, needle).as_deref(),
            Some(REPO_FIND),
            "{needle}"
        );
    }
    // A typed field of a typed parameter.
    assert_eq!(
        definition(&analyzer, &dir, "svc.client.send").as_deref(),
        Some("svc.ts: send(msg: string) { return msg; } [send]")
    );
}

#[test]
fn definition_follows_type_shapes() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // Nullable, optional, a local and an imported alias, a generic field,
    // array element access and a for-of element.
    for needle in [
        "maybe?.find",
        "opt.find",
        "opt!.find",
        "local.find",
        "aliased.find",
        "box.v.find",
        "xs[0].find",
        "ys) r.find",
        "x.find",
    ] {
        assert_eq!(
            definition(&analyzer, &dir, needle).as_deref(),
            Some(REPO_FIND),
            "{needle}"
        );
    }
    // An interface: its own declaration.
    assert_eq!(
        definition(&analyzer, &dir, "iface.find").as_deref(),
        Some("repo.ts: find(id: string): string; [find]")
    );
    // The generic field itself.
    assert_eq!(
        definition(&analyzer, &dir, "box.v").as_deref(),
        Some("repo.ts: v: T; [v]")
    );
}

#[test]
fn unknown_types_have_no_member_definition() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // A union of two classes, `any`, a type argument that is `any`, a
    // generic used with no argument.
    for needle in ["either.find", "loose.find", "anyBox.v.find", "bare.v.find"] {
        assert_eq!(definition(&analyzer, &dir, needle), None, "{needle}");
    }
}

#[test]
fn references_of_a_method_include_typed_receivers() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let found = references(
        &analyzer,
        &dir,
        "repo.ts",
        at(REPO, "return \"repo\"", "repo"),
    );
    // Not on the method's name: nothing about members.
    assert!(found.iter().all(|f| !f.contains("[find]")), "{found:?}");
    let found = references(
        &analyzer,
        &dir,
        "repo.ts",
        at(REPO, "find(id: string) { return \"repo\"; }", "find"),
    );
    let uses: Vec<&str> = found
        .iter()
        .filter(|f| f.starts_with("svc.ts"))
        .map(String::as_str)
        .collect();
    assert_eq!(
        uses,
        [
            "svc.ts: aliased.find(\"4\"); [find]",
            "svc.ts: box.v.find(\"7\"); [find]",
            "svc.ts: for (const r of ys) r.find(\"13\"); [find]",
            "svc.ts: local.find(\"3\"); [find]",
            "svc.ts: maybe?.find(\"1\"); [find]",
            "svc.ts: opt!.find(\"2b\"); [find]",
            "svc.ts: opt.find(\"2\"); [find]",
            "svc.ts: this.backup?.find(\"c\"); [find]",
            "svc.ts: this.fresh.find(\"d\"); [find]",
            "svc.ts: this.repo.find(\"a\"); [find]",
            "svc.ts: this.store.find(\"b\"); [find]",
            "svc.ts: xs.forEach((x) => x.find(\"14\")); [find]",
            "svc.ts: xs[0].find(\"12\"); [find]",
        ]
    );
}

#[test]
fn interface_members_and_their_one_implementation() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // IRepo has one implementation: each answers for the other.
    let interface = references(
        &analyzer,
        &dir,
        "repo.ts",
        at(REPO, "find(id: string): string;", "find"),
    );
    assert!(
        interface.contains(&"svc.ts: iface.find(\"5\"); [find]".to_string()),
        "{interface:?}"
    );
    assert!(
        interface.contains(&"repo.ts: find(id: string) { return \"sql\"; } [find]".to_string()),
        "{interface:?}"
    );
    assert!(
        !interface.iter().any(|f| f.contains("\"repo\"")),
        "{interface:?}"
    );
    let class = references(
        &analyzer,
        &dir,
        "repo.ts",
        at(REPO, "find(id: string) { return \"sql\"; }", "find"),
    );
    assert!(
        class.contains(&"svc.ts: iface.find(\"5\"); [find]".to_string()),
        "{class:?}"
    );
    assert!(
        class.contains(&"repo.ts: find(id: string): string; [find]".to_string()),
        "{class:?}"
    );

    // ICache has two: the interface keeps its own uses, the classes don't
    // get them.
    let interface = references(
        &analyzer,
        &dir,
        "repo.ts",
        at(REPO, "get(key: string): string;", "get"),
    );
    assert!(
        interface.contains(&"svc.ts: cache.get(\"6\"); [get]".to_string()),
        "{interface:?}"
    );
    assert!(
        !interface.iter().any(|f| f.contains("\"mem\"")),
        "{interface:?}"
    );
    let class = references(
        &analyzer,
        &dir,
        "repo.ts",
        at(REPO, "get(key: string) { return \"mem\"; }", "get"),
    );
    assert!(!class.iter().any(|f| f.contains("cache.get")), "{class:?}");
}

#[test]
fn callees_follow_declared_types() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    assert_eq!(
        callees(&analyzer, &dir, "run"),
        [
            "this.backup?.find(\"c\") -> find(id: string) { return \"repo\"; }",
            "this.fresh.find(\"d\") -> find(id: string) { return \"repo\"; }",
            "this.repo.find(\"a\") -> find(id: string) { return \"repo\"; }",
            "this.store.find(\"b\") -> find(id: string) { return \"repo\"; }",
        ]
    );
    assert_eq!(
        callees(&analyzer, &dir, "useSvc"),
        ["svc.client.send(\"hi\") -> send(msg: string) { return msg; }"]
    );
    let shapes = callees(&analyzer, &dir, "shapes");
    for resolved in [
        "maybe?.find(\"1\")",
        "opt.find(\"2\")",
        "opt!.find(\"2b\")",
        "local.find(\"3\")",
        "aliased.find(\"4\")",
        "box.v.find(\"7\")",
        "xs[0].find(\"12\")",
        "r.find(\"13\")",
    ] {
        let line = format!("{resolved} -> find(id: string) {{ return \"repo\"; }}");
        assert!(shapes.contains(&line), "{resolved}: {shapes:?}");
    }
    // An interface has no body to call; unknown types don't resolve.
    for unresolved in [
        "iface.find(\"5\")",
        "cache.get(\"6\")",
        "anyBox.v.find(\"8\")",
        "bare.v.find(\"9\")",
        "either.find(\"10\")",
        "loose.find(\"11\")",
    ] {
        let line = format!("{unresolved} -> unresolved");
        assert!(shapes.contains(&line), "{unresolved}: {shapes:?}");
    }
}

#[test]
fn field_edges_follow_chained_receivers() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    // `this.items` in Repo reads what `this.repo.items = []` stores in Svc.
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
    let mut fields: Vec<String> = result
        .files
        .iter()
        .flat_map(|file| {
            file.steps
                .iter()
                .filter(|s| s.via == FlowEdgeKind::Field)
                .map(|s| describe(Path::new(&file.file_path), &file.content, s.range))
        })
        .collect();
    fields.sort();
    fields.dedup();
    assert!(
        fields.contains(&"svc.ts: reset() { this.repo.items = []; } [this.repo.items]".to_string()),
        "{fields:?}"
    );
}

#[test]
fn lightweight_follows_chained_members_in_one_file() {
    let dir = workspace();
    let analyzer = LightweightAnalyzer::new();
    let path = dir.path().join("svc.ts");
    let range = at(SVC, "svc.client.send", "send");
    let def = analyzer
        .get_definition(&path, SVC, range, DefinitionOptions::default())
        .unwrap()
        .expect("a definition");
    assert_eq!(
        describe(&def.location.file_path, &def.content, def.location.range),
        "svc.ts: send(msg: string) { return msg; } [send]"
    );
}
