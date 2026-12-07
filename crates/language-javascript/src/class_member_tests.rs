//! References and definition of class members: fields, methods, accessors,
//! private members and constructor parameter properties, used through
//! `this`, through receivers known to be instances, and from subclasses.

use crate::accurate::AccurateAnalyzer;
use crate::lightweight::LightweightAnalyzer;
use language_core::{ByteRange, DefinitionOptions};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

const SVC: &str = r#"export class Repo {
  find(id: string) { return id; }
}

export class Svc {
  count = 0;
  private label: string;
  #secret = 1;
  static instances = 0;

  constructor(private repo: Repo, label: string) {
    this.label = label;
    repo.find("init");
    Svc.instances++;
  }

  get total() { return this.count + this.#secret; }
  set total(value: number) { this.count = value; }

  save() {
    this.count++;
    this.repo.find(this.label);
    return this.total;
  }

  onClick = () => {
    this.save();
    [1, 2].forEach((n) => { this.count += n; });
  };

  legacy() {
    const self = { count: 5, read() { return this.count; } };
    function detached(this: any) { return this.count; }
    return [self, detached];
  }
}
"#;

const OTHER: &str = r#"import { Svc, Repo } from "./svc";

export class Sub extends Svc {
  bump() { this.count = this.total; this.save(); }
}

export class Shadow extends Svc {
  count = 10;
  read() { return this.count; }
}

const s = new Svc(new Repo(), "a");
s.save();
s.count;

export function use(other: Svc, anything: any) {
  other.count;
  anything.count;
  return other.total;
}

new Sub(new Repo(), "b").count;
"#;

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

/// `file: the line, trimmed` for a location, and the text at it.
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

fn workspace() -> TempDir {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("svc.ts"), SVC).unwrap();
    fs::write(dir.path().join("other.ts"), OTHER).unwrap();
    dir
}

fn references(analyzer: &AccurateAnalyzer, dir: &TempDir, range: ByteRange) -> Vec<String> {
    let path = dir.path().join("svc.ts");
    let result = analyzer.find_references(&path, SVC, range).unwrap();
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
    found
}

fn definition(
    analyzer: &AccurateAnalyzer,
    dir: &TempDir,
    file: &str,
    range: ByteRange,
) -> Option<String> {
    let path = dir.path().join(file);
    let content = fs::read_to_string(&path).unwrap();
    let def = analyzer
        .get_definition(&path, &content, range, DefinitionOptions::default())
        .unwrap()?;
    Some(describe(
        &def.location.file_path,
        &def.content,
        def.location.range,
    ))
}

#[test]
fn references_of_a_field_follow_this_receivers_and_subclasses() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "count = 0", "count")),
        vec![
            // In a subclass, through a known instance, a `new` of a
            // subclass and a parameter declared as the class. Not the
            // `Shadow` override, nor `anything.count`.
            "other.ts: bump() { this.count = this.total; this.save(); } [count]",
            "other.ts: new Sub(new Repo(), \"b\").count; [count]",
            "other.ts: other.count; [count]",
            "other.ts: s.count; [count]",
            // A nested arrow callback in an arrow-function field, a
            // getter, a setter and a method. Not the object literal's
            // method, nor the nested `function`.
            "svc.ts: [1, 2].forEach((n) => { this.count += n; }); [count]",
            "svc.ts: get total() { return this.count + this.#secret; } [count]",
            "svc.ts: set total(value: number) { this.count = value; } [count]",
            "svc.ts: this.count++; [count]",
        ]
    );
}

#[test]
fn references_of_a_method_and_an_accessor() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "save() {", "save")),
        vec![
            "other.ts: bump() { this.count = this.total; this.save(); } [save]",
            "other.ts: s.save(); [save]",
            "svc.ts: this.save(); [save]",
        ]
    );
    let uses_of_total = vec![
        "other.ts: bump() { this.count = this.total; this.save(); } [total]",
        "other.ts: return other.total; [total]",
        "svc.ts: return this.total; [total]",
    ];
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "get total", "total")),
        uses_of_total
    );
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "set total", "total")),
        uses_of_total
    );
}

#[test]
fn references_of_a_parameter_property_include_this_uses() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "private repo", "repo")),
        vec![
            "svc.ts: repo.find(\"init\"); [repo]",
            "svc.ts: this.repo.find(this.label); [repo]",
        ]
    );
}

#[test]
fn references_of_declared_private_and_static_members() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "private label", "label")),
        vec![
            "svc.ts: this.label = label; [label]",
            "svc.ts: this.repo.find(this.label); [label]",
        ]
    );
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "#secret = 1", "#secret")),
        vec!["svc.ts: get total() { return this.count + this.#secret; } [#secret]"]
    );
    assert_eq!(
        references(&analyzer, &dir, at(SVC, "static instances", "instances")),
        vec!["svc.ts: Svc.instances++; [instances]"]
    );
}

#[test]
fn definition_of_a_member_use_lands_on_the_member() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    let count = Some("svc.ts: count = 0; [count]".to_string());
    assert_eq!(
        definition(&analyzer, &dir, "svc.ts", at(SVC, "this.count++", "count")),
        count
    );
    // Inherited, through a subclass's `this`, and through a parameter
    // declared as the class.
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "other.ts",
            at(OTHER, "this.count = this.total", "count")
        ),
        count
    );
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "other.ts",
            at(OTHER, "other.count", "count")
        ),
        count
    );
    // An override answers for itself.
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "other.ts",
            at(OTHER, "return this.count", "count")
        ),
        Some("other.ts: count = 10; [count]".to_string())
    );
    assert_eq!(
        definition(&analyzer, &dir, "svc.ts", at(SVC, "this.repo.find", "repo")),
        Some("svc.ts: constructor(private repo: Repo, label: string) { [repo]".to_string())
    );
    // A getter and setter pair: the first one.
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "svc.ts",
            at(SVC, "return this.total", "total")
        ),
        Some("svc.ts: get total() { return this.count + this.#secret; } [total]".to_string())
    );
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "svc.ts",
            at(SVC, "this.#secret", "#secret")
        ),
        Some("svc.ts: #secret = 1; [#secret]".to_string())
    );
}

#[test]
fn definition_of_a_member_of_an_unknown_this_or_receiver_is_none() {
    let dir = workspace();
    let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "svc.ts",
            at(SVC, "read() { return this.count", "count")
        ),
        None
    );
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "svc.ts",
            at(SVC, "detached(this: any) { return this.count", "count")
        ),
        None
    );
    assert_eq!(
        definition(
            &analyzer,
            &dir,
            "other.ts",
            at(OTHER, "anything.count", "count")
        ),
        None
    );
}

#[test]
fn lightweight_member_references_and_definition_in_one_file() {
    let analyzer = LightweightAnalyzer::new();
    let path = Path::new("svc.ts");
    analyzer.process_file(path, SVC).unwrap();
    let result = analyzer
        .find_references(path, SVC, at(SVC, "save() {", "save"))
        .unwrap();
    let found: Vec<String> = result
        .files
        .iter()
        .flat_map(|f| {
            f.locations
                .iter()
                .map(|l| describe(&f.file_path, SVC, l.range))
        })
        .collect();
    assert_eq!(found, vec!["svc.ts: this.save(); [save]"]);
    let def = analyzer
        .get_definition(
            path,
            SVC,
            at(SVC, "this.count += n", "count"),
            DefinitionOptions::default(),
        )
        .unwrap()
        .unwrap();
    assert_eq!(
        describe(path, SVC, def.location.range),
        "svc.ts: count = 0; [count]"
    );
}
