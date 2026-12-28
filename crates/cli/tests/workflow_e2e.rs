//! `codemod workflow ...` end to end, on the real binary.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

struct Fixture {
    package: TempDir,
    target: TempDir,
    store: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let fixture = Self {
            package: TempDir::new().unwrap(),
            target: TempDir::new().unwrap(),
            store: TempDir::new().unwrap(),
        };
        fixture.package_file(
            "scripts/codemod.ts",
            r#"
export default function transform(root: any) {
  const text = root.root().text();
  return text.includes("var ") ? text.replaceAll("var ", "let ") : null;
}
"#,
        );
        // The same change as a callback, for workflow.ts.
        fixture.package_file(
            "scripts/replace.ts",
            r#"
export default function replace(file: { text: string; write(text: string): void }) {
  if (file.text.includes("var ")) file.write(file.text.replaceAll("var ", "let "));
}
"#,
        );
        fixture.target_file("src/a.ts", "var a = 1;\n");
        fixture.target_file("src/b.ts", "const b = 2;\n");
        fixture
    }

    fn package_file(&self, path: &str, text: &str) {
        write(self.package.path(), path, text);
    }

    fn target_file(&self, path: &str, text: &str) {
        write(self.target.path(), path, text);
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.target.path().join(path)).unwrap()
    }

    fn codemod(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_codemod"))
            .args(args)
            .env("CODEMOD_RUN_STORE_DIR", self.store.path())
            // `workflow upgrade` writes its embedded workflow there.
            .env("XDG_DATA_HOME", self.store.path())
            .env("DISABLE_ANALYTICS", "true")
            .env_remove("CODEMOD_V1")
            .output()
            .expect("failed to run codemod")
    }

    fn run(&self, extra: &[&str]) -> Output {
        let package = self.package.path().to_str().unwrap().to_string();
        let target = self.target.path().to_str().unwrap().to_string();
        let mut args = vec![
            "workflow",
            "run",
            "-w",
            &package,
            "--target",
            &target,
            "--no-interactive",
            "--allow-dirty",
        ];
        args.extend_from_slice(extra);
        self.codemod(&args)
    }
}

fn write(dir: &Path, path: &str, text: &str) {
    let full = dir.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

/// With nowhere to keep login and settings (on a Windows runner,
/// `dirs::config_dir()` gave none), a local `workflow run` still runs, as
/// for someone not logged in.
#[test]
fn workflow_run_needs_no_config_folder() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Rename", forEachFile({ include: "src/*.ts" }, (file) => {
    if (file.text.includes("var ")) file.write(file.text.replaceAll("var ", "let "));
  }));
}
"#,
    );
    // A file where the home folder should be: no config folder can be made
    // under it (Windows takes its config folder from the system instead).
    let home = fixture.store.path().join("home-is-a-file");
    fs::write(&home, "").unwrap();
    let package = fixture.package.path().to_str().unwrap();
    let target = fixture.target.path().to_str().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args(["workflow", "run", "-w", package, "--target", target])
        .args(["--no-interactive", "--allow-dirty"])
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("CODEMOD_RUN_STORE_DIR", fixture.store.path())
        .env("XDG_DATA_HOME", fixture.store.path())
        .env("DISABLE_ANALYTICS", "true")
        .env_remove("CODEMOD_V1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

#[test]
fn experimental_apis_are_noticed_once_and_do_not_pollute_data() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
import { semver } from "codemod/deps";
import { step, sleep, http } from "codemod/workflow";
export default async function workflow() {
  if (false) await step(http("https://example.invalid"));
  await sleep(1);
  await sleep(1);
  if (!semver.lt("1.0.0", "2.0.0")) throw new Error("unexpected comparison");
  await step("Look up symbols", () => {
    if (!semver.lt("1.0.0", "2.0.0")) throw new Error("unexpected comparison");
    const root = parse("typescript", "const x = 1").root();
    const { definition, references } = symbols("typescript");
    definition.get(root);
    definition.get(root);
    references.get(root);
  });
  return { finished: true };
}
"#,
    );
    let text = fixture.run(&[]);
    assert!(
        text.status.success(),
        "{}",
        String::from_utf8_lossy(&text.stderr)
    );
    let stdout = String::from_utf8(text.stdout).unwrap();
    let stderr = String::from_utf8(text.stderr).unwrap();
    assert!(!stdout.contains("Experimental:"));
    assert!(!stderr.contains("Experimental: http"));

    let structured = fixture.run(&["--format", "jsonl"]);
    assert!(
        structured.status.success(),
        "{}",
        String::from_utf8_lossy(&structured.stderr)
    );
    assert!(!String::from_utf8_lossy(&structured.stderr).contains("Experimental:"));
    let events: Vec<serde_json::Value> = String::from_utf8(structured.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let notices: Vec<_> = events
        .iter()
        .filter(|event| event["event"] == "experimental")
        .map(|event| event["api"].as_str().unwrap())
        .collect();
    let expected = [
        "sleep()",
        "codemod/deps.semver",
        "symbols(lang).definition",
        "symbols(lang).references",
    ];
    assert_eq!(notices, expected);
    for api in expected {
        assert_eq!(stderr.matches(&format!("Experimental: {api} ")).count(), 1);
    }
}

/// The 2.0 APIs that 2.1 moved keep working, with one notice per run for
/// each: in the text output and as a `deprecated` event in JSONL.
#[test]
fn deprecated_apis_work_and_are_noticed_once() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import type { SgRoot } from "codemod/main";
import type TS from "codemod/langs/typescript";
import type TSX from "codemod/langs/tsx";
import { files } from "codemod/files";
import { step } from "codemod/workflow";
export default async function workflow() {
  const typed: SgRoot<TS> | SgRoot<TSX> | null = null;
  await step("Create", () => {
    files.create("made/a.txt", "a\n");
    files.create("made/b.txt", "b\n");
    return typed;
  });
}
"#,
    );
    // A dry run first: the real run below creates the files.
    let structured = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(
        structured.status.success(),
        "{}",
        String::from_utf8_lossy(&structured.stderr)
    );
    assert!(!String::from_utf8_lossy(&structured.stderr).contains("Deprecated:"));
    let deprecated: Vec<(String, String)> = String::from_utf8(structured.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|event| event["event"] == "deprecated")
        .map(|event| {
            (
                event["api"].as_str().unwrap().to_string(),
                event["instead"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let apis: Vec<&str> = deprecated.iter().map(|(api, _)| api.as_str()).collect();
    assert_eq!(apis, ["codemod/main", "codemod/langs/*", "files.create"]);
    assert_eq!(deprecated[0].1, "codemod/ast-grep");

    let text = fixture.run(&[]);
    assert!(
        text.status.success(),
        "{}",
        String::from_utf8_lossy(&text.stderr)
    );
    assert_eq!(fixture.read("made/a.txt"), "a\n");
    assert_eq!(fixture.read("made/b.txt"), "b\n");
    let stderr = String::from_utf8(text.stderr).unwrap();
    for notice in [
        "Deprecated: codemod/main — use codemod/ast-grep",
        "Deprecated: codemod/langs/* — use codemod/ast-grep/langs/*",
        "Deprecated: files.create — use commitChanges([createFile(path, text)]) from codemod/files + codemod/workflow",
    ] {
        assert_eq!(stderr.matches(notice).count(), 1, "{notice}\n{stderr}");
    }
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn inspect_marks_step_kinds_it_cannot_determine_statically() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, sleep, approval } from "codemod/workflow";
export default async function main({ params }) {
  throw new Error("inspect must not run the workflow");
  await step("Wait", sleep(1));
  await step("Choose", params.wait ? sleep(1) : approval("Continue?"));
}
"#,
    );
    let workflow = fixture.package.path().join("workflow.ts");
    let args = ["workflow", "inspect", "-w", workflow.to_str().unwrap()];
    let output = fixture.codemod(&[&args[..], &["--format", "json"]].concat());
    assert!(output.status.success(), "{}", text(&output));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        value["steps"],
        serde_json::json!([
            { "label": "Wait", "kind": "sleep" },
            { "label": "Choose", "kind": "dynamic" },
        ])
    );
    let output = fixture.codemod(&args);
    assert!(output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("Choose (dynamic)"));
}

/// The run id from `workflow list`, most recent first.
fn latest_run_id(fixture: &Fixture) -> String {
    let output = fixture.codemod(&["workflow", "list"]);
    let listing = text(&output);
    listing
        .lines()
        .find_map(|line| {
            line.split('|')
                .map(str::trim)
                .find(|cell| cell.len() == 36 && cell.matches('-').count() == 4)
                .map(str::to_string)
        })
        .unwrap_or_else(|| panic!("no run in listing:\n{listing}"))
}

const YAML: &str = r#"
version: "1"
nodes:
  - id: apply
    name: Apply
    steps:
      - name: Replace var
        js-ast-grep:
          js_file: scripts/codemod.ts
          include: ["src/**/*.ts"]
"#;

const YAML_PACKAGE_MANIFEST: &str =
    "schema_version: \"1.0\"\nname: test\nversion: 0.1.0\ndescription: test\nauthor: test\n";

fn assert_file_failure(fixture: &Fixture, file: &str) -> String {
    let output = fixture.run(&["--format", "jsonl"]);
    let shown = text(&output);
    assert_eq!(output.status.code(), Some(1), "{shown}");
    let finished = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|event| event["event"] == "run_finished")
        .unwrap_or_else(|| panic!("{shown}"));
    assert_eq!(finished["status"], "failed", "{shown}");
    assert_eq!(finished["steps"][0]["status"], "failed", "{shown}");
    assert_eq!(finished["failed_files"], 1, "{shown}");
    let error = finished["error"].as_str().unwrap();
    assert!(error.contains(file), "{shown}");
    error.to_owned()
}

fn assert_parse_failure(fixture: &Fixture, file: &str) {
    let error = assert_file_failure(fixture, file);
    assert!(error.to_ascii_lowercase().contains("parse"), "{error}");
}

#[test]
fn a_malformed_transform_module_fails_the_workflow_step_and_counts_the_file() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.target.path().join("src/b.ts")).unwrap();
    fixture.package_file("scripts/bad.js", "export default function transform( {;");
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import transform from "./scripts/bad.js";
export default async function main() {
  await step("Transform", forEachFile("src/a.ts", transform));
}
"#,
    );
    assert_parse_failure(&fixture, "bad.js");
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
}

#[test]
fn a_malformed_legacy_transform_module_fails_the_workflow_step_and_counts_the_file() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.target.path().join("src/b.ts")).unwrap();
    fixture.package_file("scripts/bad.js", "export default function transform( {;");
    fixture.package_file("workflow.yaml", &YAML.replace("codemod.ts", "bad.js"));
    assert_parse_failure(&fixture, "bad.js");
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
}

#[test]
fn a_missing_legacy_transform_dependency_fails_the_step_and_counts_the_file() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.target.path().join("src/b.ts")).unwrap();
    fixture.package_file("workflow.yaml", YAML);
    fixture.package_file(
        "scripts/codemod.ts",
        r#"export { default } from "./missing.js";"#,
    );
    let error = assert_file_failure(&fixture, "missing.js");
    assert!(error.contains("codemod.ts"), "{error}");
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
}

#[test]
fn a_legacy_transform_rewrites_a_target_with_syntax_errors() {
    let fixture = Fixture::new();
    fixture.target_file("src/bad.js", "var a = 1;\nfoo({;\n");
    fixture.target_file("src/also-bad.js", "var b = 2;\nfoo({;\n");
    fixture.package_file("workflow.yaml", &YAML.replace("**/*.ts", "**/*.js"));
    let output = fixture.run(&["--format", "jsonl"]);
    let shown = text(&output);
    assert!(output.status.success(), "{shown}");
    let summary: Vec<_> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|event| event["event"] == "step_log")
        .filter(|event| {
            event["line"]
                == "2 files have syntax errors; patterns and lookups may miss code in them: src/also-bad.js, src/bad.js"
        })
        .collect();
    assert_eq!(summary.len(), 1, "{shown}");
    assert_eq!(fixture.read("src/bad.js"), "let a = 1;\nfoo({;\n");
    assert_eq!(fixture.read("src/also-bad.js"), "let b = 2;\nfoo({;\n");
}

/// Two generic call signatures on consecutive lines: tree-sitter-typescript
/// (0.23.2) reads `A\n<B ...>` as a comparison and the whole file becomes
/// one ERROR node, though tsc accepts it. Patterns then miss its code; the
/// step's log names the file instead of dropping it silently.
const GENERIC_CALL_SIGNATURES: &str = "interface Get {\n  <A extends string>(key: A): A\n  <B extends number>(key: B): B\n}\nexport const helper = (x: number) => x + 1\n";

fn step_logs(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|event| event["event"] == "step_log")
        .filter_map(|event| event["line"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn files_parsed_with_syntax_errors_are_named_once_per_step() {
    let fixture = Fixture::new();
    fixture.target_file("src/get.ts", GENERIC_CALL_SIGNATURES);
    fixture.package_file(
        "workflow.ts",
        r#"
import { parse, parseFile } from "codemod/ast-grep";
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  const found = await step("Find helpers", forEachFile("src/**/*.ts", (file) => {
    // Twice: named once.
    parse(file);
    return parse(file).root().findAll("export const $NAME = $$$").length;
  }));
  await step("Read one", () => {
    parseFile("typescript", "src/get.ts");
    parseFile("typescript", "src/a.ts");
  });
  return found;
}
"#,
    );
    let output = fixture.run(&["--format", "jsonl"]);
    let shown = text(&output);
    assert!(output.status.success(), "{shown}");
    let named: Vec<_> = step_logs(&output)
        .into_iter()
        .filter(|line| line.contains("syntax errors"))
        .collect();
    let line = "1 file has syntax errors; patterns and lookups may miss code in it: src/get.ts";
    assert_eq!(named, [line, line], "{shown}");
}

#[test]
fn a_workflow_yaml_package_runs() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);

    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
    assert_eq!(fixture.read("src/b.ts"), "const b = 2;\n");
    assert!(text(&output).contains("Replace var"), "{}", text(&output));
}

#[test]
fn upgrade_converts_the_package_and_the_result_runs_the_same() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);

    let package = fixture.package.path().to_str().unwrap();
    let output = fixture.codemod(&["workflow", "upgrade", package]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(fixture.package.path().join("workflow.ts").is_file());
    assert!(!fixture.package.path().join("workflow.yaml").exists());

    let output = fixture.codemod(&["workflow", "validate", "-w", package]);
    assert!(output.status.success(), "{}", text(&output));

    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

/// A workflow written against 2.1's earlier module layout (and 2.0's
/// deprecated `codemod/main` and `codemod/langs/*`): `workflow upgrade`
/// moves its imports and rewrites the calls that changed with them, and the
/// result builds.
#[test]
fn upgrade_moves_imports_to_the_2_1_module_layout() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile, createFile } from "codemod/workflow";
import { parse, symbols, type FlowMeta } from "codemod/ast-grep";
import { files } from "codemod/files";
import { moveFile } from "codemod/ast-edit";
import type TSX from "codemod/langs/tsx";
import { kind } from "codemod/main";

export default async function workflow() {
  await step("Go", forEachFile("src/**/*.ts", (file) => {
    const root = parse<TSX>(file);
    const node = root.root();
    const meta: FlowMeta[] = [];
    void [meta, kind, moveFile, symbols];
    const store = makeStore();
    store.mutations();
    if (node.mutations({ after: node }).length > 0 && root.hasTopLevelEffects()) {
      files.create("made.txt", "x");
      createFile("other.txt", root.resolveExport("./a", "a")?.exportName ?? "");
    }
  }));
}

function makeStore() {
  return { mutations: () => [] };
}
"#,
    );
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let upgraded = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    assert_eq!(
        upgraded,
        r#"import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files, createFile, moveFile } from "codemod/files";
import type TSX from "codemod/ast-grep/langs/tsx";
import { kind } from "codemod/ast-grep";
import { symbols, type FlowMeta, mutations, hasTopLevelEffects, resolveExport } from "codemod/semantic";

export default async function workflow() {
  await step("Go", forEachFile("src/**/*.ts", (file) => {
    const root = parse<TSX>(file);
    const node = root.root();
    const meta: FlowMeta[] = [];
    void [meta, kind, moveFile, symbols];
    const store = makeStore();
    store.mutations();
    if (mutations(node, { after: node }).length > 0 && hasTopLevelEffects(root)) {
      commitChanges([createFile("made.txt", "x")]);
      commitChanges([createFile("other.txt", resolveExport(root, "./a", "a")?.exportName ?? "")]);
    }
  }));
}

function makeStore() {
  return { mutations: () => [] };
}
"#,
        "{}",
        text(&output)
    );
    assert!(text(&output).contains("TODO"), "{}", text(&output));
    // Another object's mutations() is not a node's: left, with a TODO.
    assert!(
        text(&output).contains("left store.mutations() as it is"),
        "{}",
        text(&output)
    );

    let package = fixture.package.path().to_str().unwrap();
    let output = fixture.codemod(&["workflow", "validate", "-w", package]);
    assert!(output.status.success(), "{}", text(&output));

    // Upgraded once, there is nothing left to move, but the uncertain
    // receiver still needs a decision before switching engines.
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("left store.mutations() as it is"),
        "{}",
        text(&output)
    );
    assert_eq!(
        fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap(),
        upgraded
    );
}

fn upgrade(fixture: &Fixture, extra: &[&str]) -> Output {
    let package = fixture.package.path().to_str().unwrap();
    fixture.codemod(&[&["workflow", "upgrade", package], extra].concat())
}

fn files_in(dir: &Path) -> Vec<(String, String)> {
    let mut files: Vec<_> = walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let path = entry
                .path()
                .strip_prefix(dir)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            (path, fs::read_to_string(entry.path()).unwrap_or_default())
        })
        .collect();
    files.sort();
    files
}

#[test]
fn upgrading_through_the_engine_writes_what_the_legacy_upgrade_writes() {
    let (legacy, engine) = (Fixture::new(), Fixture::new());
    for fixture in [&legacy, &engine] {
        fixture.package_file(
            "codemod.yaml",
            &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.yaml\n"),
        );
        fixture.package_file("workflow.yaml", YAML);
    }
    let output = upgrade(&legacy, &["--legacy"]);
    assert!(output.status.success(), "{}", text(&output));
    let output = upgrade(&engine, &[]);
    assert!(output.status.success(), "{}", text(&output));
    // Only the engine's upgrade moves the package to the 2.2 API.
    let mut upgraded = files_in(engine.package.path());
    for (path, text) in &mut upgraded {
        if path == "codemod.yaml" {
            assert!(text.ends_with("engine: \"2.2\"\n"), "{text}");
            *text = text.replace("engine: \"2.2\"\n", "");
        }
    }
    assert_eq!(upgraded, files_in(legacy.package.path()));
}

#[test]
fn an_upgrade_dry_run_shows_the_diff_and_writes_nothing() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);
    let before = files_in(fixture.package.path());
    let output = upgrade(&fixture, &["--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("+++ [after]  workflow.ts"),
        "{}",
        text(&output)
    );
    assert_eq!(files_in(fixture.package.path()), before);
}

#[test]
fn an_upgrade_names_what_blocks_it_and_writes_nothing() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", "version: \"1\"\nnodes: [");
    let before = files_in(fixture.package.path());
    let output = upgrade(&fixture, &[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(
        text(&output).contains("cannot be upgraded"),
        "{}",
        text(&output)
    );
    assert_eq!(files_in(fixture.package.path()), before);
}

/// The transform workflow.yaml runs, with `import` added at the top.
fn transform_importing(fixture: &Fixture, import: &str) {
    fixture.package_file(
        "scripts/codemod.ts",
        &format!(
            "{import}\nexport default function transform(root: any) {{\n  const text = root.root().text();\n  return text.includes(\"var \") ? text.replaceAll(\"var \", \"let \") : null;\n}}\n"
        ),
    );
    fixture.package_file("workflow.yaml", YAML);
}

#[test]
fn an_upgrade_leaves_a_package_whose_transform_does_not_load_on_yaml() {
    let fixture = Fixture::new();
    transform_importing(&fixture, "import net from \"node:net\";");
    let before = files_in(fixture.package.path());
    let output = upgrade(&fixture, &[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(
        text(&output).contains("scripts/codemod.ts does not load in 2.0: it imports 'node:net'"),
        "{}",
        text(&output)
    );
    assert_eq!(files_in(fixture.package.path()), before);
}

#[test]
fn an_upgrade_dry_run_names_a_transform_that_does_not_load() {
    let fixture = Fixture::new();
    transform_importing(&fixture, "import net from \"node:net\";");
    let output = upgrade(&fixture, &["--dry-run"]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(
        text(&output).contains("scripts/codemod.ts does not load in 2.0: it imports 'node:net'"),
        "{}",
        text(&output)
    );
}

/// Whether a package that is not installed loads is not the upgrade's to
/// judge: it upgrades, and says what it could not check.
#[test]
fn an_upgrade_notes_a_transform_it_could_not_check_and_upgrades() {
    let fixture = Fixture::new();
    transform_importing(&fixture, "import pad from \"not-installed\";");
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("scripts/codemod.ts was not checked: it imports 'not-installed'"),
        "{}",
        text(&output)
    );
    assert!(fixture.package.path().join("workflow.ts").is_file());
}

const METRICS_TRANSFORM: &str = r#"
import { useMetricAtom } from "codemod:metrics";
const hits = useMetricAtom("hits");
export default function transform(root: any) {
  hits.increment();
  const text = root.root().text();
  return text.includes("var ") ? text.replaceAll("var ", "let ") : null;
}
"#;

/// Planned paths with glob characters (`[`, `{`, ...) are changed as
/// planned, not passed over as globs that match nothing.
#[test]
fn an_upgrade_changes_files_whose_paths_have_glob_characters() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.yaml\n"),
    );
    fixture.package_file("scripts/codemod[v1].ts", METRICS_TRANSFORM);
    fixture.package_file(
        "workflow.yaml",
        &YAML.replace("scripts/codemod.ts", "scripts/codemod[v1].ts"),
    );
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let transform =
        fs::read_to_string(fixture.package.path().join("scripts/codemod[v1].ts")).unwrap();
    assert!(
        transform.contains("__codemod_v1/metrics.ts") && !transform.contains("codemod:metrics"),
        "{transform}"
    );
    assert!(!fixture.package.path().join("workflow.yaml").exists());
    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");

    // A package directory with glob characters, upgraded from its parent.
    let root = TempDir::new().unwrap();
    let package = root.path().join("pkg[ab]");
    write(
        &package,
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.yaml\n"),
    );
    write(&package, "workflow.yaml", YAML);
    write(
        &package,
        "scripts/codemod.ts",
        "export default () => null;\n",
    );
    let output = fixture.codemod(&["workflow", "upgrade", root.path().to_str().unwrap()]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(package.join("workflow.ts").is_file());
    assert!(!package.join("workflow.yaml").exists());
    assert!(fs::read_to_string(package.join("codemod.yaml"))
        .unwrap()
        .contains("workflow: workflow.ts"));
}

/// A planned file the upgrade's steps would pass over (a .gitignore'd
/// transform) stops the upgrade before anything changes.
#[test]
fn an_upgrade_that_cannot_reach_a_planned_file_changes_nothing() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.yaml\n"),
    );
    fixture.package_file(".gitignore", "generated/\n");
    fixture.package_file("generated/codemod.ts", METRICS_TRANSFORM);
    fixture.package_file(
        "workflow.yaml",
        &YAML.replace("scripts/codemod.ts", "generated/codemod.ts"),
    );
    let before = files_in(fixture.package.path());
    let output = upgrade(&fixture, &[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(
        text(&output).contains("generated/codemod.ts cannot be changed"),
        "{}",
        text(&output)
    );
    assert_eq!(files_in(fixture.package.path()), before);
}

/// `child_process` calls would only fail when they run, with workflow.yaml
/// (and `codemod run --v1`) gone: the package is left as it is.
#[test]
fn an_upgrade_leaves_a_package_whose_transform_starts_processes_on_yaml() {
    let fixture = Fixture::new();
    transform_importing(&fixture, "import { execSync } from \"node:child_process\";");
    let before = files_in(fixture.package.path());
    let output = upgrade(&fixture, &[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(
        text(&output).contains("scripts/codemod.ts imports child_process"),
        "{}",
        text(&output)
    );
    assert_eq!(files_in(fixture.package.path()), before);
}

/// 1.x transforms read files with `fs`. Upgraded, they load and still can.
#[test]
fn an_upgraded_transform_reads_target_files_with_fs() {
    let fixture = Fixture::new();
    fixture.package_file(
        "scripts/codemod.ts",
        r#"
import { readFileSync } from "node:fs";
export default function transform(root: any) {
  return root.root().text().includes("var ") ? readFileSync("src/b.ts", "utf8") : null;
}
"#,
    );
    fixture.package_file("workflow.yaml", YAML);
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "const b = 2;\n");
}

#[test]
fn a_dry_run_changes_nothing() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);
    let output = fixture.run(&["--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
    // It is not saved, so no run id to look up.
    assert!(
        text(&output).contains("Dry run (not saved)"),
        "{}",
        text(&output)
    );
    assert!(
        !text(&output).lines().any(|line| line.starts_with("Run ")),
        "{}",
        text(&output)
    );
}

#[test]
fn files_create_is_previewed_and_a_finished_create_is_not_repeated_on_resume() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { files } from "codemod/files";
import { approval, forEachFile, step } from "codemod/workflow";
export default async function main({ dryRun }) {
  await step("Edit", forEachFile("src/a.ts", (file) => file.write("edited\n")));
  await step("Create", () => files.create("generated/inventory.txt", files.read("src/a.ts")));
  if (!dryRun) await step(approval("Continue?"));
  return step("Check", () => ({
    contents: files.read("generated/inventory.txt"),
    paths: files.list("generated/**/*.txt"),
  }));
}
"#,
    );
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("generated/inventory.txt"));
    assert!(text(&output).contains("+edited"));
    assert!(!fixture.target.path().join("generated").exists());
    assert_eq!(run_finished(&output)["output"]["contents"], "edited\n");

    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(3), "{}", text(&output));
    assert_eq!(fixture.read("generated/inventory.txt"), "edited\n");
    let id = latest_run_id(&fixture);
    let output = fixture.codemod(&[
        "workflow",
        "resume",
        "--id",
        &id,
        "--approve",
        "--no-interactive",
    ]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("generated/inventory.txt"), "edited\n");
}

#[test]
fn files_refuses_an_escape_and_workflows_point_fs_imports_to_files() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { files } from "codemod/files";
import { step } from "codemod/workflow";
export default () => step(() => files.create("../escape.txt", "outside"));
"#,
    );
    let output = fixture.run(&[]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("must stay inside the target"),
        "{}",
        text(&output)
    );

    fixture.package_file(
        "workflow.ts",
        r#"
import { readFileSync } from "node:fs";
import { step } from "codemod/workflow";
export default () => step(() => readFileSync("src/a.ts", "utf8"));
"#,
    );
    let output = fixture.run(&[]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("codemod/files"), "{}", text(&output));
}

#[test]
fn a_container_runtime_is_refused_before_anything_runs() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.yaml",
        r#"
version: "1"
nodes:
  - id: where
    name: Where
    runtime:
      type: docker
      image: alpine
    steps:
      - name: Touch
        run: touch ran.txt
"#,
    );
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("node 'where' runs its steps in a docker container")
            && text(&output).matches("codemod run --v1").count() == 1,
        "{}",
        text(&output)
    );
    assert!(!fixture.target.path().join("ran.txt").exists());

    let package = fixture.package.path().to_str().unwrap();
    fixture.package_file("codemod.yaml", YAML_PACKAGE_MANIFEST);
    let output = fixture.codemod(&["run", package, "--no-interactive"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert_eq!(text(&output).matches("codemod run --v1").count(), 1);

    let output = fixture.codemod(&["workflow", "upgrade", package]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(!fixture.package.path().join("workflow.ts").exists());
}

/// As on 1.x, a YAML package's transforms overwrite and delete target files
/// with `fs`; the changes are the step's.
#[test]
fn a_legacy_transform_s_fs_overwrites_and_deletes_target_files() {
    let fixture = Fixture::new();
    fixture.package_file("codemod.yaml", YAML_PACKAGE_MANIFEST);
    fixture.package_file("workflow.yaml", YAML);
    fixture.package_file(
        "scripts/codemod.ts",
        r#"
import fs from "node:fs";
export default function transform(root) {
  if (!root.root().text().startsWith("var")) return null;
  const config = JSON.parse(fs.readFileSync("config.json", "utf8"));
  config.migrated = true;
  fs.writeFileSync("config.json", JSON.stringify(config));
  fs.unlinkSync("extra");
  return null;
}
"#,
    );
    fixture.target_file("config.json", "{\"a\":1}");
    fixture.target_file("extra", "x");
    let package = fixture.package.path().to_str().unwrap();
    let target = fixture.target.path().to_str().unwrap();
    let output = fixture.codemod(&[
        "run",
        package,
        "--target",
        target,
        "--no-interactive",
        "--allow-dirty",
    ]);
    let message = text(&output);
    assert!(output.status.success(), "{message}");
    assert_eq!(fixture.read("config.json"), "{\"a\":1,\"migrated\":true}");
    assert!(!fixture.target.path().join("extra").exists(), "{message}");
}

#[test]
fn an_unsupported_legacy_fs_operation_points_to_v1_without_running_it() {
    let fixture = Fixture::new();
    fixture.package_file("codemod.yaml", YAML_PACKAGE_MANIFEST);
    fixture.package_file("workflow.yaml", YAML);
    fixture.package_file(
        "scripts/codemod.ts",
        r#"
import { writeFileSync } from "node:fs";
export default function transform(root) {
  if (root.root().text().startsWith("var")) writeFileSync("log.txt", "x", { flag: "a" });
  return null;
}
"#,
    );
    let package = fixture.package.path().to_str().unwrap();
    let target = fixture.target.path().to_str().unwrap();
    let output = fixture.codemod(&[
        "run",
        package,
        "--target",
        target,
        "--no-interactive",
        "--allow-dirty",
    ]);
    let message = text(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(
        message.contains("the 'a' flag is not supported"),
        "{message}"
    );
    assert_eq!(message.matches("codemod run --v1").count(), 1, "{message}");
    assert!(!fixture.target.path().join("log.txt").exists());
    // `workflow run` suggests upgrading only after a run that worked.
    let output = fixture.run(&[]);
    let message = text(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(
        !message.contains("to move this codemod to workflow.ts"),
        "{message}"
    );
    fixture.package_file("scripts/codemod.ts", "export default () => null;\n");
    let output = fixture.run(&[]);
    let message = text(&output);
    assert!(output.status.success(), "{message}");
    // Once: the compatibility notice says it, so the tip doesn't.
    assert_eq!(
        message.matches("Run 'codemod workflow upgrade'").count(),
        1,
        "{message}"
    );
    assert!(
        !message.contains("to move this codemod to workflow.ts"),
        "{message}"
    );
}

#[test]
fn a_param_declared_as_string_arrives_as_text() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import type { WorkflowContext } from "codemod/workflow";
interface Params {
  version: string;
  count?: number;
}
export default async function main({ params }: WorkflowContext<Params>) {
  return { version: params.version, count: params.count, extra: params.extra };
}
"#,
    );
    let output = fixture.run(&[
        "--format",
        "jsonl",
        "--param",
        "version=4",
        "--param",
        "count=4",
        "--param",
        "extra=true",
    ]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        run_finished(&output)["output"],
        serde_json::json!({ "version": "4", "count": 4, "extra": true })
    );
}

#[test]
fn jsonl_output_has_one_event_per_line() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);
    let output = fixture.run(&["--format", "jsonl"]);
    assert!(output.status.success(), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let events: Vec<serde_json::Value> = stdout
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let kinds: Vec<&str> = events.iter().filter_map(|e| e["event"].as_str()).collect();
    assert_eq!(kinds.first(), Some(&"run_started"), "{stdout}");
    assert!(kinds.contains(&"step_finished"), "{stdout}");
    assert_eq!(kinds.last(), Some(&"run_finished"), "{stdout}");
}

const TS_FAILING: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step("Replace var", forEachFile("src/**/*.ts", replace));
  await step("Check", () => { throw new Error("not ready"); });
}
"#;

/// Fails on files without `var `: src/b.ts in the fixture.
const PICKY: &str = r#"
export default function picky(file: { text: string; write(text: string): void }) {
  if (!file.text.includes("var ")) throw new Error("no var here");
  file.write(file.text.replaceAll("var ", "let "));
}
"#;

const TS_SOME_FILES_FAIL: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import picky from "./scripts/picky.ts";
export default async function main() {
  await step("Replace var", forEachFile("src/**/*.ts", picky));
}
"#;

/// The YAML transform that fails on src/b.ts.
const PICKY_TRANSFORM: &str = r#"
export default function transform(root: any) {
  const text = root.root().text();
  if (!text.includes("var ")) throw new Error("no var here");
  return text.replaceAll("var ", "let ");
}
"#;

/// The last line of stderr that is not blank.
fn last_line(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(|line| console::strip_ansi_codes(line).trim().to_string())
        .rfind(|line| !line.is_empty())
        .unwrap_or_default()
}

fn some_files_fail() -> Fixture {
    let fixture = Fixture::new();
    fixture.package_file("scripts/picky.ts", PICKY);
    fixture.package_file("workflow.ts", TS_SOME_FILES_FAIL);
    fixture
}

#[test]
fn a_run_where_some_files_failed_exits_2_and_says_so_last() {
    let fixture = some_files_fail();
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
    assert_eq!(
        last_line(&output),
        "1 file failed; changes to the other files were written.",
        "{}",
        text(&output)
    );
}

#[test]
fn a_dry_run_where_some_files_failed_exits_2_and_says_nothing_was_written() {
    let fixture = some_files_fail();
    let output = fixture.run(&["--dry-run"]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
    assert_eq!(
        last_line(&output),
        "1 file failed; dry run: nothing was written.",
        "{}",
        text(&output)
    );
}

#[test]
fn a_hard_failure_still_exits_1() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TS_FAILING);
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
}

#[test]
fn run_finished_counts_failed_files_in_jsonl() {
    let fixture = some_files_fail();
    let output = fixture.run(&["--format", "jsonl"]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let finished: serde_json::Value = stdout
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .rfind(|event| event["event"] == "run_finished")
        .unwrap_or_else(|| panic!("no run_finished in {stdout}"));
    assert_eq!(finished["status"], "succeeded", "{finished}");
    assert_eq!(finished["failed_files"], 1, "{finished}");
    assert_eq!(
        finished["partial_steps"],
        serde_json::json!([{ "position": 0, "label": "Replace var", "failed_files": 1, "files": 2 }]),
        "{finished}"
    );
    // JSONL has no text summary on stderr.
    assert!(
        !String::from_utf8_lossy(&output.stderr).contains("file failed"),
        "{}",
        text(&output)
    );
}

#[test]
fn a_workflow_yaml_run_where_some_files_failed_exits_2() {
    let fixture = Fixture::new();
    fixture.package_file("scripts/codemod.ts", PICKY_TRANSFORM);
    fixture.package_file("workflow.yaml", YAML);
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
    assert_eq!(
        last_line(&output),
        "1 file failed; changes to the other files were written.",
        "{}",
        text(&output)
    );
}

#[test]
fn a_resumed_run_with_failed_files_exits_2() {
    let fixture = Fixture::new();
    fixture.package_file("scripts/picky.ts", PICKY);
    let failing = TS_SOME_FILES_FAIL.replace(
        "forEachFile(\"src/**/*.ts\", picky));",
        "forEachFile(\"src/**/*.ts\", picky));\n  await step(\"Check\", () => { throw new Error(\"not ready\"); });",
    );
    fixture.package_file("workflow.ts", &failing);
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));

    let id = latest_run_id(&fixture);
    fixture.package_file(
        "workflow.ts",
        &failing.replace("throw new Error(\"not ready\");", "return 1;"),
    );
    let output = fixture.codemod(&["workflow", "resume", "--id", &id, "--no-interactive"]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert_eq!(
        last_line(&output),
        "1 file failed; changes to the other files were written.",
        "{}",
        text(&output)
    );
}

#[test]
fn codemod_run_where_some_files_failed_exits_2() {
    let fixture = some_files_fail();
    fixture.package_file(
        "codemod.yaml",
        "schema_version: \"1.0\"\nname: picky\nversion: 0.1.0\ndescription: picky\nauthor: test\nworkflow: workflow.ts\n",
    );
    let package = fixture.package.path().to_str().unwrap();
    let target = fixture.target.path().to_str().unwrap();
    let output = fixture.codemod(&[
        "run",
        package,
        "--target",
        target,
        "--no-interactive",
        "--allow-dirty",
    ]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
    assert_eq!(
        last_line(&output),
        "1 file failed; changes to the other files were written.",
        "{}",
        text(&output)
    );
    // A local directory is not looked up in the registry.
    assert!(
        text(&output).contains(&format!("Using local package: {package}"))
            && !text(&output).contains("from registry"),
        "{}",
        text(&output)
    );
}

#[test]
fn resume_refuses_removed_1x_flags_with_what_replaced_them() {
    let fixture = Fixture::new();
    let resume = |extra: &[&str]| {
        let mut args = vec!["workflow", "resume", "--id", "some-run"];
        args.extend_from_slice(extra);
        fixture.codemod(&args)
    };

    let output = resume(&["--tasks_ids", "abc"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("--tasks_ids was removed")
            && text(&output).contains("--approve <question-id>"),
        "{}",
        text(&output)
    );

    let output = resume(&["--dry-run"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("workflow run --dry-run"),
        "{}",
        text(&output)
    );

    // The run remembers its workflow and target: these still parse.
    let output = resume(&["-w", "workflow.yaml", "-t", "."]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(text(&output).contains("not found"), "{}", text(&output));
}

#[test]
fn a_failed_run_is_listed_and_resumes_after_the_fix() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TS_FAILING);

    let output = fixture.run(&[]);
    assert!(!output.status.success());
    assert!(text(&output).contains("not ready"), "{}", text(&output));

    let id = latest_run_id(&fixture);
    let status = fixture.codemod(&["workflow", "status", "--id", &id]);
    let status_text = text(&status);
    assert!(status_text.contains("failed"), "{status_text}");
    assert!(status_text.contains("Replace var"), "{status_text}");

    fixture.package_file(
        "workflow.ts",
        &TS_FAILING.replace("throw new Error(\"not ready\");", "return 1;"),
    );
    let output = fixture.codemod(&["workflow", "resume", "--id", &id, "--no-interactive"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("done earlier"), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

#[test]
fn an_event_sent_to_a_run_reaches_the_step_waiting_for_it() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, waitForEvent } from "codemod/workflow";
export default async function main() {
  const ci = await waitForEvent("ci-finished", { timeout: "300ms" });
  await step("Report", () => { console.log(`passed: ${ci.passed}`); });
}
"#,
    );

    let output = fixture.run(&[]);
    assert!(!output.status.success());
    assert!(
        text(&output).contains("no 'ci-finished' event came within 300ms"),
        "{}",
        text(&output)
    );

    let id = latest_run_id(&fixture);
    let refused = fixture.codemod(&["workflow", "send", "ci finished", "--id", &id]);
    assert!(!refused.status.success());
    assert!(text(&refused).contains("cannot name an event"));
    let sent = fixture.codemod(&[
        "workflow",
        "send",
        "ci-finished",
        "--id",
        &id,
        "--data",
        r#"{"passed":true}"#,
    ]);
    assert!(sent.status.success(), "{}", text(&sent));

    let output = fixture.codemod(&["workflow", "resume", "--id", &id, "--no-interactive"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("passed: true"), "{}", text(&output));
}

#[test]
fn a_manual_step_waits_until_resumed_with_approval() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, approval, forEachFile } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step(approval("Apply the change?"));
  await step(forEachFile("src/**/*.ts", replace));
}
"#,
    );

    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(3), "{}", text(&output));
    assert!(
        text(&output).contains("Waiting for approval"),
        "{}",
        text(&output)
    );
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");

    let id = latest_run_id(&fixture);
    let output = fixture.codemod(&[
        "workflow",
        "resume",
        "--id",
        &id,
        "--approve",
        "--no-interactive",
    ]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");

    let output = fixture.codemod(&["workflow", "cancel", "--id", &id]);
    assert!(
        text(&output).contains("already succeeded"),
        "{}",
        text(&output)
    );
}

#[test]
fn the_harness_runs_one_test_from_a_spec_on_stdin() {
    use std::io::Write as _;

    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  const found = await step("Find", forEachFile("**/*.ts", (file) => file.path));
  await step("Replace var", forEachFile("**/*.ts", replace));
  await step("Never", forEachFile("**/*.ts", () => { throw new Error("never"); }));
  return found;
}
"#,
    );
    let spec = serde_json::json!({
        "workflow": fixture.package.path(),
        "target": fixture.target.path(),
        "until": "Replace var",
        "given": { "Find": { "given": true } },
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args(["workflow", "harness"])
        .env("DISABLE_ANALYTICS", "true")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(spec.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", text(&output));

    let result: serde_json::Value =
        serde_json::from_slice(output.stdout.trim_ascii_end()).expect("one JSON line");
    assert_eq!(result["status"], "stopped");
    assert_eq!(result["stoppedAt"], "Replace var");
    assert_eq!(result["steps"][0]["given"], true);
    assert_eq!(
        result["steps"][0]["result"],
        serde_json::json!({ "given": true })
    );
    assert_eq!(result["steps"].as_array().unwrap().len(), 2);
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

/// Permission and a key are needed by the first `ask()` call that runs,
/// before it sends anything, not before the run: earlier steps run, and a
/// workflow whose `ask()` a parameter turns off needs neither.
#[test]
fn an_ask_call_fails_without_permission_or_a_key_and_a_gated_off_one_needs_neither() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  await step("Mark", forEachFile("src/a.ts", (file) => { file.write("marked\n"); }));
  await step("Ask", forEachFile("src/*.ts", (file) => ask(file, { questions: { ok: yesNo("Fine?") } })));
}
"#,
    );
    let home = TempDir::new().unwrap();
    let run = |extra: &[&str]| {
        let package = fixture.package.path().to_str().unwrap();
        let target = fixture.target.path().to_str().unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_codemod"));
        command
            .args(["workflow", "run", "-w", package, "--target", target])
            .args(["--no-interactive", "--allow-dirty"])
            .args(extra)
            .env("CODEMOD_RUN_STORE_DIR", fixture.store.path())
            .env("DISABLE_ANALYTICS", "true")
            // No user config, and no key.
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .env("APPDATA", home.path());
        for name in [
            "TYPESAFE_API_KEY",
            "OPENAI_API_KEY",
            "DECISION_API_KEY",
            "DECISION_PROVIDER",
            "DECISION_MODEL",
        ] {
            command.env_remove(name);
        }
        command.output().expect("failed to run codemod")
    };

    let output = run(&[]);
    assert!(!output.status.success());
    assert!(text(&output).contains("--allow-ai"), "{}", text(&output));
    assert!(
        text(&output).contains("ask() from codemod/ai sends the contents of files to System One (api.typesafe.ai, model jev-latest)"),
        "{}",
        text(&output)
    );
    // The step before the first ask() call ran.
    assert_eq!(fixture.read("src/a.ts"), "marked\n");
    fixture.target_file("src/a.ts", "var a = 1;\n");

    // Through a local helper that takes ask from a namespace import, too.
    fixture.package_file(
        "lib/classify.ts",
        "import * as ai from \"codemod/ai\";\nexport const classify = (file: any) => ai.ask(file, { questions: { ok: ai.yesNo(\"Fine?\") } });\n",
    );
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import { classify } from "./lib/classify.ts";
export default async function main() {
  await step("Mark", forEachFile("src/a.ts", (file) => { file.write("marked\n"); }));
  await step("Ask", forEachFile("src/*.ts", (file) => classify(file)));
}
"#,
    );
    let output = run(&[]);
    assert!(!output.status.success());
    assert!(text(&output).contains("--allow-ai"), "{}", text(&output));

    let output = run(&["--allow-ai"]);
    assert!(!output.status.success());
    assert!(
        text(&output).contains("set TYPESAFE_API_KEY (or DECISION_API_KEY)"),
        "{}",
        text(&output)
    );

    // An ask() a parameter turns off needs neither the flag nor a key.
    fixture.target_file("src/a.ts", "var a = 1;\n");
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main({ params }: { params: { ai?: boolean } }) {
  await step("Mark", forEachFile("src/a.ts", (file) => { file.write("marked\n"); }));
  if (params.ai) {
    await step("Ask", forEachFile("src/*.ts", (file) => ask(file, { questions: { ok: yesNo("Fine?") } })));
  }
}
"#,
    );
    let output = run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "marked\n");
    fixture.target_file("src/a.ts", "var a = 1;\n");

    // agent and the question builders send no files: no permission or key
    // needed for a workflow that imports only them.
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import { agent, yesNo, choice } from "codemod/ai";
const QUESTIONS = { ok: yesNo("Fine?"), kind: choice(["a", "b"]) };
export default async function main({ params }: { params: { fix?: boolean } }) {
  await step("Mark", forEachFile("src/a.ts", (file) => { file.write("marked\n"); }));
  if (params.fix) await step("Fix", agent("Fix the rest"));
  return QUESTIONS;
}
"#,
    );
    let output = run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "marked\n");
}

/// The events of a `--format jsonl` run.
fn events(output: &Output) -> Vec<serde_json::Value> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn run_finished(output: &Output) -> serde_json::Value {
    events(output)
        .into_iter()
        .rfind(|event| event["event"] == "run_finished")
        .unwrap_or_else(|| panic!("no run_finished in {}", text(output)))
}

/// Reads, never writes: one check that fails on src/a.ts's `var`.
const TS_CHECK: &str = r#"
import { fail, forEachFile, step } from "codemod/workflow";
export default async function main() {
  const found = await step("Find var", forEachFile("src/**/*.ts", (file) =>
    file.text.includes("var ") ? file.path : undefined));
  const report = { checks: [{ id: "no-var", status: found.outputs.length ? "fail" : "pass", files: found.outputs }] };
  if (found.outputs.length) fail("1 check failed: no-var", { output: report });
  return report;
}
"#;

#[test]
fn run_finished_carries_the_output_and_step_results() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step } from "codemod/workflow";
export default async function main() {
  const n = await step("Count", () => 2);
  return { checks: [{ id: "count", n }] };
}
"#,
    );
    for extra in [&[][..], &["--dry-run"][..]] {
        let mut args = vec!["--format", "jsonl"];
        args.extend_from_slice(extra);
        let output = fixture.run(&args);
        assert!(output.status.success(), "{}", text(&output));
        let finished = run_finished(&output);
        assert_eq!(
            finished["output"],
            serde_json::json!({ "checks": [{ "id": "count", "n": 2 }] }),
            "{extra:?}: {finished}"
        );
        assert_eq!(
            finished["steps"],
            serde_json::json!([{ "position": 0, "label": "Count", "status": "succeeded", "result": 2 }]),
            "{extra:?}: {finished}"
        );
    }
}

#[test]
fn a_huge_output_is_left_out_of_run_finished_and_says_so() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step } from "codemod/workflow";
export default async function main() {
  const big = await step("Big", () => "x".repeat(2 * 1024 * 1024));
  return { big };
}
"#,
    );
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let finished = run_finished(&output);
    assert_eq!(finished["output"], serde_json::Value::Null);
    assert!(
        finished["output_omitted"]["bytes"].as_u64().unwrap() > 2 * 1024 * 1024,
        "{finished}"
    );
    assert_eq!(finished["steps"][0]["result"], serde_json::Value::Null);
    assert!(
        finished["steps"][0]["result_omitted"]["bytes"]
            .as_u64()
            .unwrap()
            > 2 * 1024 * 1024
    );
}

#[test]
fn a_text_run_ends_with_its_output() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        "export default async function main() { return { ok: true, n: 1 }; }\n",
    );
    for extra in [&[][..], &["--dry-run"][..]] {
        let output = fixture.run(extra);
        assert!(output.status.success(), "{}", text(&output));
        assert!(
            text(&output).contains(r#"Output: {"ok":true,"n":1}"#),
            "{extra:?}: {}",
            text(&output)
        );
    }
}

#[test]
fn fail_ends_the_run_with_exit_2_and_keeps_the_output() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TS_CHECK);
    let report = serde_json::json!({
        "checks": [{ "id": "no-var", "status": "fail", "files": ["src/a.ts"] }]
    });

    for extra in [&[][..], &["--dry-run"][..]] {
        let mut args = vec!["--format", "jsonl"];
        args.extend_from_slice(extra);
        let output = fixture.run(&args);
        assert_eq!(output.status.code(), Some(2), "{}", text(&output));
        let finished = run_finished(&output);
        assert_eq!(finished["status"], "failed", "{finished}");
        assert_eq!(finished["error"], "1 check failed: no-var", "{finished}");
        assert_eq!(finished["output"], report, "{finished}");
    }

    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    let shown = text(&output);
    assert!(shown.contains("1 check failed: no-var"), "{shown}");
    assert!(shown.contains(r#"Output: {"checks":"#), "{shown}");

    let id = latest_run_id(&fixture);
    let status = fixture.codemod(&["workflow", "status", "--id", &id, "--format", "json"]);
    assert!(status.status.success(), "{}", text(&status));
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["id"], id.as_str());
    assert_eq!(status["status"], "failed");
    assert_eq!(status["error"], "1 check failed: no-var");
    assert_eq!(status["exitCode"], 2);
    assert_eq!(status["output"], report);
    assert_eq!(status["steps"][0]["label"], "Find var");
    assert_eq!(status["steps"][0]["status"], "succeeded");
    assert_eq!(
        status["steps"][0]["result"]["outputs"],
        serde_json::json!(["src/a.ts"])
    );
    assert!(status["durationMs"].as_u64().is_some(), "{status}");
}

#[test]
fn fail_takes_an_exit_code() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        &TS_CHECK.replace("{ output: report }", "{ output: report, exitCode: 3 }"),
    );
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(3), "{}", text(&output));
}

#[test]
fn workflow_list_and_status_print_json() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step } from "codemod/workflow";
export default async function main() { return await step("One", () => 1); }
"#,
    );
    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));

    let list = fixture.codemod(&["workflow", "list", "--format", "json"]);
    assert!(list.status.success(), "{}", text(&list));
    let list: serde_json::Value = serde_json::from_slice(&list.stdout).unwrap();
    let id = list[0]["id"].as_str().unwrap().to_string();
    assert_eq!(list[0]["status"], "succeeded");

    let status = fixture.codemod(&["workflow", "status", "--id", &id, "--format", "json"]);
    let status: serde_json::Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(status["status"], "succeeded");
    assert_eq!(status["output"], 1);
    assert_eq!(status["exitCode"], serde_json::Value::Null);
    assert_eq!(status["steps"][0]["result"], 1);
}

/// A git repository with one commit and an uncommitted change: an
/// untracked file the `var` -> `let` replace would change.
fn dirty_repo(fixture: &Fixture) {
    clean_repo(fixture);
    fixture.target_file("src/c.ts", "var c = 3;\n");
}

/// A git repository with one commit.
fn clean_repo(fixture: &Fixture) {
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .args(args)
            .current_dir(fixture.target.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {}", text(&output));
    };
    git(&["init", "-q"]);
    git(&["-c", "user.email=t@t", "-c", "user.name=t", "add", "."]);
    git(&[
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "init",
    ]);
}

/// `workflow run` without `--allow-dirty`.
fn run_strict(fixture: &Fixture, extra: &[&str]) -> Output {
    let package = fixture.package.path().to_str().unwrap().to_string();
    let target = fixture.target.path().to_str().unwrap().to_string();
    let mut args = vec![
        "workflow",
        "run",
        "-w",
        &package,
        "--target",
        &target,
        "--no-interactive",
    ];
    args.extend_from_slice(extra);
    fixture.codemod(&args)
}

#[cfg(unix)]
fn run_shell_at(fixture: &Fixture, target: &Path, path: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_codemod"));
    command
        .args(["workflow", "run", "-w"])
        .arg(fixture.package.path())
        .arg("--target")
        .arg(target)
        .arg("--no-interactive")
        .env("CODEMOD_RUN_STORE_DIR", fixture.store.path())
        .env("DISABLE_ANALYTICS", "true");
    if let Some(path) = path {
        command.env("PATH", path);
    }
    command.output().unwrap()
}

#[cfg(unix)]
#[test]
fn a_shell_at_a_file_target_checks_the_parent_worktree() {
    for state in ["dirty", "clean", "paused"] {
        let fixture = Fixture::new();
        clean_repo(&fixture);
        if state == "dirty" {
            fixture.target_file("src/a.ts", "user work");
        }
        fixture.package_file(
            "workflow.ts",
            &r#"
import { step, shell, approval } from "codemod/workflow";
export default async function main() {
  PAUSE
  await step("Shell", shell("printf changed > a.ts"));
}
"#
            .replace(
                "PAUSE",
                if state == "paused" {
                    r#"await step(approval("Continue?"));"#
                } else {
                    ""
                },
            ),
        );
        let output = run_shell_at(&fixture, &fixture.target.path().join("src/a.ts"), None);
        match state {
            "dirty" => {
                assert_eq!(output.status.code(), Some(1), "{}", text(&output));
                assert!(text(&output).contains("(a.ts)"), "{}", text(&output));
                assert_eq!(fixture.read("src/a.ts"), "user work");
                continue;
            }
            "paused" => {
                assert_eq!(output.status.code(), Some(3), "{}", text(&output));
                let id = latest_run_id(&fixture);
                let resumed = fixture.codemod(&[
                    "workflow",
                    "resume",
                    "--id",
                    &id,
                    "--approve",
                    "--no-interactive",
                ]);
                assert!(resumed.status.success(), "{}", text(&resumed));
            }
            _ => assert!(output.status.success(), "{}", text(&output)),
        }
        assert_eq!(fixture.read("src/a.ts"), "changed");
    }
}

#[cfg(unix)]
#[test]
fn a_subfolder_file_step_ignores_a_dirty_sibling_but_a_shell_does_not() {
    let fixture = Fixture::new();
    fixture.target_file("src/deep/a.ts", "initial");
    fixture.target_file("sibling.txt", "initial");
    clean_repo(&fixture);
    fixture.target_file("sibling.txt", "user work");
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile, shell } from "codemod/workflow";
export default async function main() {
  await step("Edit", forEachFile("a.ts", f => f.write("scoped")));
  await step("Shell", shell("printf lost > sibling.txt", { cwd: '../..' }));
}
"#,
    );
    let output = run_shell_at(&fixture, &fixture.target.path().join("src/deep"), None);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("(../../sibling.txt)"),
        "{}",
        text(&output)
    );
    assert_eq!(fixture.read("src/deep/a.ts"), "scoped");
    assert_eq!(fixture.read("sibling.txt"), "user work");
}

#[cfg(unix)]
#[test]
fn a_shell_can_skip_missing_git_but_does_not_skip_a_failed_git_check() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    for (name, git) in [
        ("missing", None),
        ("error", Some("#!/bin/sh\nexit 42\n")),
        ("killed", Some("#!/bin/sh\nkill -KILL $$\n")),
        ("broken loader", Some("#!/nonexistent/interpreter\n")),
    ] {
        let fixture = Fixture::new();
        clean_repo(&fixture);
        fixture.target_file("src/a.ts", "user work");
        fixture.package_file(
            "workflow.ts",
            r#"
import { step, shell } from "codemod/workflow";
export default async function main() { await step(shell("printf changed > src/a.ts")); }
"#,
        );
        let path = TempDir::new().unwrap();
        symlink("/bin/sh", path.path().join("sh")).unwrap();
        if let Some(source) = git {
            let executable = path.path().join("git");
            fs::write(&executable, source).unwrap();
            fs::set_permissions(&executable, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let output = run_shell_at(&fixture, fixture.target.path(), Some(path.path()));
        if git.is_none() {
            assert!(output.status.success(), "{}", text(&output));
            assert_eq!(fixture.read("src/a.ts"), "changed");
        } else {
            assert_eq!(output.status.code(), Some(1), "{name}: {}", text(&output));
            assert!(
                text(&output).contains("Could not determine Git status"),
                "{name}: {}",
                text(&output)
            );
            assert_eq!(fixture.read("src/a.ts"), "user work");
        }
    }
}

#[cfg(unix)]
#[test]
fn a_shell_refuses_missing_and_unenterable_targets() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    clean_repo(&fixture);
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, shell } from "codemod/workflow";
export default async function main() { await step(shell("printf lost > src/a.ts")); }
"#,
    );
    let root = fixture.target.path();
    let missing = run_shell_at(&fixture, &root.join("missing"), None);
    assert_eq!(missing.status.code(), Some(1), "{}", text(&missing));
    assert!(
        text(&missing).contains("Could not determine Git status"),
        "{}",
        text(&missing)
    );

    let mode = fs::metadata(root).unwrap().permissions();
    fs::set_permissions(root, fs::Permissions::from_mode(0o000)).unwrap();
    let denied = fs::read_dir(root).is_err();
    let output = denied.then(|| run_shell_at(&fixture, root, None));
    fs::set_permissions(root, mode).unwrap();
    if let Some(output) = output {
        assert_eq!(output.status.code(), Some(1), "{}", text(&output));
        assert!(
            text(&output).contains("Could not determine Git status"),
            "{}",
            text(&output)
        );
    }
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
}

#[test]
fn a_run_that_only_reads_is_not_stopped_by_uncommitted_changes() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TS_CHECK);
    dirty_repo(&fixture);
    let output = run_strict(&fixture, &[]);
    // The check's own failure, not the dirty tree's.
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(
        !text(&output).contains("uncommitted changes"),
        "{}",
        text(&output)
    );
}

#[test]
fn a_run_that_writes_stops_at_uncommitted_changes_before_writing() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step("Look", forEachFile("src/**/*.ts", (file) => file.path));
  await step("Replace var", forEachFile("src/**/*.ts", replace));
}
"#,
    );
    dirty_repo(&fixture);
    let output = run_strict(&fixture, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("uncommitted changes") && text(&output).contains("--allow-dirty"),
        "{}",
        text(&output)
    );
    // Said once, on the step's line; the run's ending only names the step.
    assert_eq!(
        text(&output).matches("uncommitted changes").count(),
        1,
        "{}",
        text(&output)
    );
    assert!(
        text(&output).contains("The run failed: step 'Replace var' failed (see above)"),
        "{}",
        text(&output)
    );
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");
    // It names the file.
    assert!(text(&output).contains("(src/c.ts)"), "{}", text(&output));

    let output = run_strict(&fixture, &["--allow-dirty"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

/// `npm install` leaves an untracked package-lock.json; a step that only
/// edits src/ is not stopped by it.
#[test]
fn uncommitted_changes_to_files_a_step_does_not_write_do_not_stop_it() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step("Replace var", forEachFile("src/**/*.ts", replace));
}
"#,
    );
    clean_repo(&fixture);
    fixture.target_file("package-lock.json", "{}\n");
    fixture.target_file("src/c.ts", "const c = 3;\n");

    let output = run_strict(&fixture, &[]);

    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

#[test]
fn a_run_that_writes_stops_when_git_status_fails() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step("Replace var", forEachFile("src/a.ts", replace));
}
"#,
    );
    clean_repo(&fixture);
    fixture.target_file("src/a.ts", "var a = 42;\n");
    // It is still a worktree, but status cannot read the damaged index.
    fixture.target_file(".git/index", "invalid index");
    let status = Command::new("git")
        .args(["status", "--porcelain", "-z", "--untracked-files=all"])
        .current_dir(fixture.target.path())
        .output()
        .unwrap();
    assert!(!status.status.success(), "{}", text(&status));

    let output = run_strict(&fixture, &["--approve"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("Could not determine Git status")
            && text(&output).contains("--allow-dirty"),
        "{}",
        text(&output)
    );
    assert_eq!(fixture.read("src/a.ts"), "var a = 42;\n");

    let output = run_strict(&fixture, &["--allow-dirty"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 42;\n");
}

#[test]
fn a_run_preserves_leading_spaces_in_the_git_prefix() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step("Replace var", forEachFile("a.ts", replace));
}
"#,
    );
    fixture.target_file(" app/a.ts", "var a = 1;\n");
    clean_repo(&fixture);
    fixture.target_file(" app/a.ts", "var a = 42;\n");

    let output = fixture.codemod(&[
        "workflow",
        "run",
        "-w",
        fixture.package.path().to_str().unwrap(),
        "--target",
        fixture.target.path().join(" app").to_str().unwrap(),
        "--no-interactive",
    ]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("uncommitted changes") && text(&output).contains("(a.ts)"),
        "{}",
        text(&output)
    );
    assert_eq!(fixture.read(" app/a.ts"), "var a = 42;\n");
}

#[test]
fn a_shell_step_counts_as_a_write() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { shell, step } from "codemod/workflow";
export default async function main() {
  await step("Touch", shell("echo hi > touched.txt"));
}
"#,
    );
    dirty_repo(&fixture);
    let output = run_strict(&fixture, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("uncommitted changes"),
        "{}",
        text(&output)
    );
    assert!(!fixture.target.path().join("touched.txt").exists());
}

#[test]
fn resuming_a_run_stopped_at_uncommitted_changes_checks_again() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export default async function main() {
  await step("Replace var", forEachFile("src/**/*.ts", replace));
}
"#,
    );
    dirty_repo(&fixture);
    let output = run_strict(&fixture, &[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));

    let id = latest_run_id(&fixture);
    let output = fixture.codemod(&["workflow", "resume", "--id", &id, "--no-interactive"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("uncommitted changes"),
        "{}",
        text(&output)
    );
    assert_eq!(fixture.read("src/a.ts"), "var a = 1;\n");

    let output = fixture.codemod(&[
        "workflow",
        "resume",
        "--id",
        &id,
        "--no-interactive",
        "--allow-dirty",
    ]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 1;\n");
}

#[test]
fn a_git_step_without_managed_git_does_not_stop_at_uncommitted_changes() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step } from "codemod/workflow";
import { branch } from "codemod/git";
export default async function main() {
  await step(branch("codemod/x"));
  return "ok";
}
"#,
    );
    dirty_repo(&fixture);
    let output = run_strict(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
}

#[cfg(unix)]
#[test]
fn missing_current_directory_is_reported_without_panicking() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", "export default function main() {}");
    let cwd = TempDir::new().unwrap();
    let output = Command::new("sh")
        .args([
            "-c",
            "cd \"$1\" && rmdir \"$1\" && shift && exec \"$@\"",
            "sh",
        ])
        .arg(cwd.path())
        .arg(env!("CARGO_BIN_EXE_codemod"))
        .args(["workflow", "run", "--no-interactive", "-w"])
        .arg(fixture.package.path().join("workflow.ts"))
        .env("DISABLE_ANALYTICS", "true")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(text(&output).contains("the current directory is unavailable"));
    assert!(!text(&output).contains("panicked"));
}

const TOUCH: &str = r#"
import { shell, step } from "codemod/workflow";
export default async function main() {
  await step("Touch", shell("echo hi > touched.txt"));
}
"#;

/// A workflow file the person names is theirs: unattended, its shell steps
/// run without `--approve`. So does a local directory given to `codemod run`.
/// (A package from the registry needs `--approve`: see
/// `crates/workflow/tests/trust.rs`.)
#[test]
fn ones_own_workflow_runs_its_shell_steps_unattended() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TOUCH);
    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(fixture.target.path().join("touched.txt").exists());

    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TOUCH);
    fixture.package_file(
        "codemod.yaml",
        "schema_version: \"1.0\"\nname: touch\nversion: 0.1.0\ndescription: touch\nauthor: test\nworkflow: workflow.ts\n",
    );
    let package = fixture.package.path().to_str().unwrap();
    let target = fixture.target.path().to_str().unwrap();
    let output = fixture.codemod(&[
        "run",
        package,
        "--target",
        target,
        "--no-interactive",
        "--allow-dirty",
    ]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(fixture.target.path().join("touched.txt").exists());
}

/// `--approve=<kinds>` names kinds of approval; an unknown one is an error
/// before anything runs.
#[test]
fn approve_takes_kinds_of_approval() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.ts", TOUCH);
    let output = fixture.run(&["--approve=shell,http"]);
    assert!(output.status.success(), "{}", text(&output));

    let output = fixture.run(&["--approve=everything"]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("--approve=everything: unknown kind of approval"),
        "{}",
        text(&output)
    );
}

/// A package written before 2.2 (a codemod.yaml without `engine: "2.2"`)
/// runs in 2.1 compatibility mode: of two edits that overlap the first wins,
/// and nodes have 2.1's `definition()` and `references()`. One notice per
/// run, a `compat` event in JSONL. With `engine: "2.2"` (or `--compat off`)
/// it is 2.2: the overlap throws and `definition()` says what to use.
#[test]
fn packages_written_before_2_2_run_in_compatibility_mode() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function workflow() {
  const { outputs } = await step("Rename", forEachFile("src/a.ts", (file) => {
    const node = parse(file).root();
    const use = node.find("console.log($X)")!.getMatch("X")! as any;
    const def = use.definition();
    const refs = def.node.references();
    const imports = node.find({ rule: { kind: "named_imports" } })!;
    const name = imports.find({ rule: { kind: "identifier", regex: "^tmpDir$" } })!;
    file.write(node.commitEdits([imports.replace("{ tmpdir }"), name.replace("tmpdir")]));
    return {
      def: def.node.text(),
      kind: def.kind,
      sameRoot: def.root.filename() === node.getRoot().filename(),
      refs: refs.map((ref: any) => ref.nodes.length),
    };
  }));
  return outputs[0];
}
"#,
    );
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.target_file(
        "src/a.ts",
        "import { tmpDir } from \"os\";\nconst x = 1;\nconsole.log(x);\n",
    );
    let events = |output: &Output| -> Vec<serde_json::Value> {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    };

    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let events_seen = events(&output);
    let compat: Vec<_> = events_seen
        .iter()
        .filter(|event| event["event"] == "compat")
        .collect();
    assert_eq!(compat.len(), 1, "{}", text(&output));
    assert_eq!(compat[0]["package"], "test");
    let finished = events_seen
        .iter()
        .find(|event| event["event"] == "run_finished")
        .unwrap();
    assert_eq!(
        finished["output"],
        serde_json::json!({ "def": "x", "kind": "local", "sameRoot": true, "refs": [1] }),
        "{finished}"
    );
    let diff: String = events_seen
        .iter()
        .filter(|event| event["event"] == "run_diff")
        .map(|event| event["diff"].as_str().unwrap().to_string())
        .collect();
    assert!(diff.contains("+import { tmpdir } from \"os\";"), "{diff}");

    let output = fixture.run(&["--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        text(&output)
            .matches("Running test in 2.1 compatibility mode. Run 'codemod workflow upgrade' to move it to the 2.2 API.")
            .count(),
        1,
        "{}",
        text(&output)
    );
    // With no engine marker, it says what a later release changes.
    const LATER: &str = "In a later release, packages without an engine marker will run on the latest engine. Add engine: \"2.1\" to codemod.yaml to keep this behavior, or run codemod workflow upgrade.";
    assert_eq!(text(&output).matches(LATER).count(), 1, "{}", text(&output));

    // `engine: "2.1"` pins compatibility mode: the same run, the notice
    // without the later-release line, and the event says it was asked for.
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n"),
    );
    let output = fixture.run(&["--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("Running test in 2.1 compatibility mode."),
        "{}",
        text(&output)
    );
    assert!(!text(&output).contains(LATER), "{}", text(&output));
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    let compat: Vec<_> = events(&output)
        .into_iter()
        .filter(|event| event["event"] == "compat")
        .collect();
    assert_eq!(compat.len(), 1, "{}", text(&output));
    assert_eq!(compat[0]["pinned"], true, "{}", text(&output));
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );

    // 2.2's API: the same code fails the file, saying what to use.
    for (manifest, extra) in [
        (
            format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.2\"\n"),
            &[][..],
        ),
        (
            format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
            &["--compat", "off"][..],
        ),
    ] {
        fixture.package_file("codemod.yaml", &manifest);
        let output = fixture.run(&[&["--format", "jsonl", "--dry-run"], extra].concat());
        assert!(!events(&output)
            .iter()
            .any(|event| event["event"] == "compat"));
        assert!(
            text(&output).contains(
                "node.definition() was removed in 2.2: use symbols(lang).definition.get(node)"
            ),
            "{}",
            text(&output)
        );
    }

    // --compat 2.1 runs a 2.2 package as 2.1.
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.2\"\n"),
    );
    let output = fixture.run(&["--format", "jsonl", "--dry-run", "--compat", "2.1"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(events(&output)
        .iter()
        .any(|event| event["event"] == "compat"));
}

/// A 1.x package whose transform imports only `@codemod.com/jssg-types` and
/// relies on what 2.2 removed: `definition()`, `references()` and
/// overlapping edits. The call on a user function's return stays a TODO;
/// the partly upgraded package keeps compatibility and the same output.
#[test]
fn upgrading_a_1x_package_with_an_uncertain_receiver_keeps_its_output() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.yaml\n"),
    );
    fixture.package_file("workflow.yaml", YAML);
    fixture.package_file(
        "scripts/codemod.ts",
        r#"import type { SgNode, SgRoot } from "@codemod.com/jssg-types/main";
import type TS from "@codemod.com/jssg-types/langs/typescript";

function declared(node: SgNode<TS>) {
  const definition = node.definition({ resolveExternal: false });
  if (!definition) return null;
  return definition.root.filename() === node.getRoot().filename() ? definition.node : null;
}

export default function transform(root: SgRoot<TS>) {
  const node = root.root();
  const edits = [];
  for (const use of node.findAll({ rule: { kind: "identifier", regex: "^tmpDir$" } })) {
    if (use.parent()?.kind() === "import_specifier") continue;
    const decl = declared(use);
    if (!decl) continue;
    for (const ref of decl.references()) {
      for (const each of ref.nodes) edits.push(each.replace("tmpdir"));
    }
  }
  const imports = node.find({ rule: { kind: "named_imports" } });
  if (imports) {
    edits.push(imports.replace("{ tmpdir }"));
    const name = imports.find({ rule: { kind: "identifier", regex: "^tmpDir$" } });
    if (name) edits.push(name.replace("tmpdir"));
  }
  return edits.length > 0 ? node.commitEdits(edits) : null;
}
"#,
    );
    let source = "import { tmpDir } from \"os\";\nconst dir = tmpDir;\nconsole.log(dir, tmpDir);\n";
    fixture.target_file("src/a.ts", source);
    let before = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(before.status.success(), "{}", text(&before));
    let diff_of = |output: &Output| -> String {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|event| event["event"] == "run_diff")
            .map(|event| event["diff"].as_str().unwrap_or_default().to_string())
            .collect()
    };
    let compat_diff = diff_of(&before);
    assert!(
        compat_diff.contains("+console.log(dir, tmpdir);"),
        "{}",
        text(&before)
    );

    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let manifest = fs::read_to_string(fixture.package.path().join("codemod.yaml")).unwrap();
    assert!(
        !manifest.contains("engine: \"2.2\""),
        "{manifest}\n{}",
        text(&output)
    );
    let transform = fs::read_to_string(fixture.package.path().join("scripts/codemod.ts")).unwrap();
    for expected in [
        "import { symbols } from \"codemod/semantic\";",
        "definitionByNode(node, \"typescript\")",
        "function definitionByNode<M extends TypesMap>(node: SgNode<M>, lang: AnalysisLanguage): DefinitionResult<M> | null {",
        "for (const ref of decl.references())",
        "node.commitEdits(edits, { overlaps: \"first-wins\" })",
    ] {
        assert!(transform.contains(expected), "{expected}\n{transform}");
    }
    assert!(!transform.contains(".definition({"), "{transform}");

    assert!(
        text(&output).contains("cannot tell if decl.references()"),
        "{}",
        text(&output)
    );
    let after = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(after.status.success(), "{}", text(&after));
    assert_eq!(diff_of(&after), compat_diff, "{}", text(&after));
    assert!(
        text(&after).contains("\"event\":\"compat\""),
        "{}",
        text(&after)
    );
}

/// What `upgrade` can't rewrite gets a TODO, and the package stays in 2.1
/// compatibility mode. It moves re-exports, removed types and
/// `semanticAnalysis` too.
#[test]
fn upgrade_leaves_a_package_with_todos_in_compatibility_mode() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.package_file(
        "lib/helpers.ts",
        r#"export * from "codemod/llm";
export { kind } from "codemod/main";
import type { FileReferences, SgNode } from "codemod/ast-grep";

export function files(refs: FileReferences[]): number {
  return refs.length;
}

export class Walker {
  definition() {
    return null;
  }
  find(node: SgNode) {
    return this.definition() ?? node;
  }
}
"#,
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import * as cf from "codemod/files";

export default async function workflow() {
  await step("Look", forEachFile({ include: "src/*.ts", semanticAnalysis: "workspace" }, (file) => {
    const root = parse(file).root();
    void root;
    if (file.path === "none") cf.files.create("made.txt", "x");
  }));
  await step("Scope", forEachFile({ include: "src/*.ts", semanticAnalysis: "file" }, () => {}));
}
"#,
    );
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let shown = text(&output);
    let helpers = fs::read_to_string(fixture.package.path().join("lib/helpers.ts")).unwrap();
    for expected in [
        "export * from \"codemod/ai\";",
        "export { kind } from \"codemod/ast-grep\";",
        "type FileReferences<M extends TypesMap = TypesMap> = { root: SgRoot<M>; nodes: Array<SgNode<M>> };",
    ] {
        assert!(helpers.contains(expected), "{expected}\n{helpers}\n{shown}");
    }
    assert!(!helpers.contains("FileReferences, "), "{helpers}");
    // this.definition() is the class's own.
    assert!(
        helpers.contains("return this.definition() ?? node;"),
        "{helpers}"
    );
    let workflow = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    assert!(
        workflow.contains(
            "forEachFile({ include: \"src/*.ts\", semanticAnalysis: \"workspace\" }, (file) =>"
        ),
        "{workflow}"
    );
    assert!(
        workflow.contains("commitChanges([createFile(\"made.txt\", \"x\")])"),
        "{workflow}"
    );
    assert!(
        workflow.contains("semanticAnalysis: \"file\""),
        "{workflow}"
    );
    assert!(
        shown.contains("semanticAnalysis: \"file\" was removed"),
        "{shown}"
    );
    assert!(shown.contains("stays in 2.1 compatibility mode"), "{shown}");
    let manifest = fs::read_to_string(fixture.package.path().join("codemod.yaml")).unwrap();
    assert!(!manifest.contains("engine:"), "{manifest}");
}

/// A workflow.ts with no codemod.yaml runs in compatibility mode; once
/// `upgrade` leaves nothing to do it gets a codemod.yaml on the 2.2 API.
/// Edits land right after non-ASCII text, and a helper that only calls
/// `commitEdits` keeps 2.1's first-wins.
#[test]
fn upgrade_gives_a_bare_workflow_a_2_2_manifest() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"// Café ✓ — renames vars
import { step, forEachFile } from "codemod/workflow";
import { rename } from "./lib/rename.ts";

export default async function workflow() {
  await step("Rename ✓", forEachFile({ include: "src/*.ts", semanticAnalysis: "workspace" }, (file) => {
    file.write(rename(file));
  }));
}
"#,
    );
    fixture.package_file(
        "lib/rename.ts",
        r#"import { parse } from "codemod/ast-grep";
export function rename(file: { path: string; text: string }) {
  const node = parse(file).root();
  const edits = node.findAll({ rule: { pattern: "var $X = $Y" } }).flatMap((decl: any) => [
    decl.replace(`let ${decl.getMatch("X").text()} = ${decl.getMatch("Y").text()}`),
    decl.getMatch("Y").replace("2"),
  ]);
  return node.commitEdits(edits);
}
"#,
    );
    let before = fixture.run(&["--dry-run"]);
    assert!(before.status.success(), "{}", text(&before));
    assert!(
        text(&before).contains("in 2.1 compatibility mode"),
        "{}",
        text(&before)
    );

    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let workflow = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    assert!(
        workflow.contains(
            "forEachFile({ include: \"src/*.ts\", semanticAnalysis: \"workspace\" }, (file) => {"
        ),
        "{workflow}"
    );
    let helper = fs::read_to_string(fixture.package.path().join("lib/rename.ts")).unwrap();
    assert!(
        helper.contains("node.commitEdits(edits, { overlaps: \"first-wins\" })"),
        "{helper}"
    );
    let manifest = fs::read_to_string(fixture.package.path().join("codemod.yaml")).unwrap();
    assert!(manifest.contains("engine: \"2.2\""), "{manifest}");
    assert!(manifest.contains("workflow: workflow.ts"), "{manifest}");

    let package = fixture.package.path().to_str().unwrap();
    let output = fixture.codemod(&["workflow", "validate", "-w", package]);
    assert!(output.status.success(), "{}", text(&output));
    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        !text(&output).contains("compatibility mode"),
        "{}",
        text(&output)
    );
    // The pattern takes the declaration's `;` with it.
    assert_eq!(fixture.read("src/a.ts"), "let a = 1\n");
}

/// Rewrite node iteration calls without guessing the origin of fields on a
/// mutable definition result. The partly upgraded workflow still works.
#[test]
fn upgrade_rewrites_calls_on_loop_variables_but_not_mutable_definitions() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";

export default async function main() {
  await step("Mark", forEachFile({ include: "src/a.ts", semanticAnalysis: "workspace" }, (file) => {
    const root = parse(file, { language: "typescript" }).root();
    const edits = [];
    for (const id of root.findAll({ rule: { kind: "identifier", regex: "^helper$", inside: { kind: "call_expression" } } })) {
      let def = id.definition();
      if (def?.kind === "local" && def.node.kind() === "import_specifier") def = def.node.definition();
      edits.push(id.replace(def ? `helper /* ${def.root.filename().split("/").pop()} */` : "helper /* none */"));
    }
    const counts = root
      .findAll({ rule: { kind: "identifier", regex: "^local$", inside: { kind: "variable_declarator" } } })
      .map((use) => use.references().length);
    if (edits.length) file.write(root.commitEdits(edits) + `// ${counts.join(",")}\n`);
  }));
}
"#,
    );
    fixture.target_file(
        "src/a.ts",
        "import { helper } from \"./helper\";\nconst local = 1;\nexport const a = helper(local);\n",
    );
    fixture.target_file(
        "src/helper.ts",
        "export function helper(n: number) {\n  return n + 1;\n}\n",
    );
    let diff_of = |output: &Output| -> String {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
            .filter(|event| event["event"] == "run_diff")
            .map(|event| event["diff"].as_str().unwrap_or_default().to_string())
            .collect()
    };
    let before = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(before.status.success(), "{}", text(&before));
    let compat_diff = diff_of(&before);
    assert!(
        compat_diff.contains("helper /* helper.ts */"),
        "{}",
        text(&before)
    );

    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("cannot tell if def.node.definition()"),
        "{}",
        text(&output)
    );
    let workflow = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    for expected in [
        "definitionByNode(id, \"typescript\")",
        "def = def.node.definition();",
        "referencesByFile(use, \"typescript\"",
    ] {
        assert!(workflow.contains(expected), "{expected}\n{workflow}");
    }

    let after = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(after.status.success(), "{}", text(&after));
    assert!(
        text(&after).contains("\"event\":\"compat\""),
        "{}",
        text(&after)
    );
    assert_eq!(diff_of(&after), compat_diff, "{}", text(&after));
}

/// Text output: the run's output (the codemod's `console.log` and a dry
/// run's diff) on stdout, its progress and warnings on stderr, so
/// `codemod workflow run ... > out.txt` keeps what the codemod said.
#[test]
fn text_output_writes_console_log_and_the_diff_to_stdout() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.2\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { forEachFile, step } from "codemod/workflow";
export default async function main() {
  console.log("body says hi");
  console.warn("body warns");
  await step("Rename", forEachFile({ include: "a.ts", language: "typescript" }, (file) => {
    console.log("callback saw", file.path);
    console.warn("callback warns");
    file.write(file.text.replace("var ", "let "));
  }));
}
"#,
    );
    fixture.target_file("a.ts", "var a = 1;\n");
    let output = fixture.run(&["--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    for said in ["body says hi", "callback saw a.ts", "+let a = 1;"] {
        assert!(stdout.contains(said), "{said}\n{}", text(&output));
    }
    for warned in ["body warns", "callback warns"] {
        assert!(!stdout.contains(warned), "{warned}\n{}", text(&output));
        assert!(stderr.contains(warned), "{warned}\n{}", text(&output));
    }
}

/// With `types` imported but no TypeScript 7 checker, the call graph still
/// answers, without the edges found through types, and the step's log says
/// so once per run (not once per file).
#[test]
fn call_graph_without_a_checker_says_type_edges_are_left_out() {
    if std::env::var_os("CODEMOD_TS_API").is_some() {
        return;
    }
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.2\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, types } from "codemod/semantic";
export default async function main() {
  const { outputs } = await step("Callers", forEachFile({ include: "src/*.ts", language: "typescript" }, (file) => {
    types("typescript");
    const fn = parse(file).root().find({ rule: { kind: "function_declaration" } });
    return fn ? (callGraph("typescript").callers.get(fn) ?? []).length : null;
  }));
  return outputs;
}
"#,
    );
    fixture.target_file("src/a.ts", "export function a() {}\na();\n");
    fixture.target_file("src/b.ts", "export function b() {}\nb();\n");
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let warnings = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.contains("call edges through types"))
        .count();
    assert_eq!(warnings, 1, "{}", text(&output));
    assert!(
        text(&output).contains("[warn] callGraph: call edges through types")
            && text(&output).contains("no TypeScript 7 checker was found")
            && !text(&output).contains(" notice\""),
        "{}",
        text(&output)
    );
}

/// `workflow upgrade` keeps 2.1's first-wins in a bare workflow package only
/// where edits may overlap: not for one edit or a map of leaf replacements.
#[test]
fn upgrade_adds_first_wins_only_where_edits_may_overlap() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { rewrite } from "./lib/rewrite.ts";

export default async function workflow() {
  await step("Rewrite", forEachFile("src/*.ts", (file) => {
    const root = parse(file).root();
    const one = root.find({ rule: { pattern: "var $X = $Y" } });
    if (one) file.write(root.commitEdits([one.replace("let x = 1")]));
    const names = root.findAll({ rule: { kind: "identifier", regex: "^old$" } }).map((node) => node.replace("next"));
    file.write(root.commitEdits(names));
    file.write(rewrite(file));
  }));
}
"#,
    );
    fixture.package_file(
        "lib/rewrite.ts",
        r#"import { parse } from "codemod/ast-grep";
export function rewrite(file: { path: string; text: string }) {
  const root = parse(file).root();
  const calls = root.findAll({ rule: { pattern: "f($A)" } }).map((call: any) => call.replace("g()"));
  return root.commitEdits(calls);
}
"#,
    );

    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let workflow = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    assert!(!workflow.contains("first-wins"), "{workflow}");
    let rewrite = fs::read_to_string(fixture.package.path().join("lib/rewrite.ts")).unwrap();
    assert!(
        rewrite.contains("root.commitEdits(calls, { overlaps: \"first-wins\" })"),
        "{rewrite}"
    );
}

#[test]
fn upgrade_preserves_overlap_policy_of_the_package_and_each_call() {
    for (engine, compat, semantic) in [
        ("engine: \"2.1\"\n", true, true),
        ("", true, true),
        ("", true, false),
        ("engine: \"2.2\"\n", false, false),
        ("'engine': '3'\n", false, false),
    ] {
        let fixture = Fixture::new();
        fixture.package_file(
            "codemod.yaml",
            &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n{engine}"),
        );
        // In compatibility mode, exercise the semantic import and literal
        // overlap options in the same module as calls that use the default.
        // In strict mode, no semantic import should be needed to keep it strict.
        let import = if semantic {
            "import { symbols } from \"codemod/semantic\";\n"
        } else {
            ""
        };
        let query = if semantic {
            "symbols(\"typescript\").definition.get(inner);"
        } else {
            ""
        };
        let workflow = r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
SEMANTIC
export default async function workflow() {
  const { outputs } = await step("Rewrite", forEachFile("src/a.ts", (file) => {
    const root = parse("typescript", "f(x);").root();
    const outer = root.find({ rule: { pattern: "f(x)" } })!;
    const inner = root.find({ rule: { pattern: "x" } })!;
    QUERY
    const edits = [outer.replace("g()"), inner.replace("y")];
    const attempt = (apply: () => string) => {
      try {
        return apply();
      } catch (error) {
        if (String(error).includes("edits overlap")) return "overlap";
        throw error;
      }
    };
    return [
      attempt(() => root.commitEdits(edits)),
      attempt(() => root.edited(edits).text()),
      attempt(() => root.edited(edits, { overlaps: "error" }).text()),
      attempt(() => root.edited(edits, { overlaps: "first-wins" }).text()),
    ];
  }));
  return outputs;
}
"#
        .replace("SEMANTIC", import)
        .replace("QUERY", query);
        fixture.package_file("workflow.ts", &workflow);
        let expected = if compat { "g();" } else { "overlap" };
        let expected = serde_json::json!([[expected, expected, "overlap", "g();"]]);
        let check = |when| {
            let output = fixture.run(&["--format", "jsonl"]);
            assert!(
                output.status.success(),
                "{engine:?} {when}: {}",
                text(&output)
            );
            let result = String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .find(|event| event["event"] == "run_finished")
                .expect("missing run_finished event");
            assert_eq!(
                result["output"],
                expected,
                "{engine:?} {when}: {}",
                text(&output)
            );
        };
        check("before upgrade");
        let output = upgrade(&fixture, &[]);
        assert!(output.status.success(), "{engine:?}: {}", text(&output));
        let manifest = fs::read_to_string(fixture.package.path().join("codemod.yaml")).unwrap();
        let expected_engine = if compat {
            "engine: \"2.2\""
        } else {
            engine.trim()
        };
        assert!(manifest.contains(expected_engine), "{manifest}");
        check("after upgrade");
    }
}

/// `workflow upgrade ./workflow.ts` upgrades the workflow's package, as
/// the directory form does; it read the TypeScript as YAML.
#[test]
fn upgrade_takes_a_workflow_ts_file() {
    let fixture = Fixture::new();
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
export default async function workflow() {
  await step("Noop", forEachFile("src/*.ts", (file) => file.text));
}
"#,
    );
    let file = fixture.package.path().join("workflow.ts");

    let output = fixture.codemod(&["workflow", "upgrade", file.to_str().unwrap()]);

    assert!(output.status.success(), "{}", text(&output));
    assert!(!text(&output).contains("YAML error"), "{}", text(&output));
    // Its own summary, not the raw result or a hint to upgrade itself.
    assert!(!text(&output).contains("Output:"), "{}", text(&output));
    assert!(
        !text(&output).contains("compatibility mode"),
        "{}",
        text(&output)
    );
    let manifest = fs::read_to_string(fixture.package.path().join("codemod.yaml")).unwrap();
    assert!(manifest.contains("engine: \"2.2\""), "{manifest}");
}

#[cfg(unix)]
#[test]
fn upgrade_refuses_a_typescript_symlink_without_converting_other_workflows() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);
    fixture.package_file("real.ts", "export default function workflow() {}\n");
    let link = fixture.package.path().join("linked.ts");
    std::os::unix::fs::symlink("real.ts", &link).unwrap();
    let output = fixture.codemod(&["workflow", "upgrade", link.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(2), "{}", text(&output));
    assert!(text(&output).contains("symbolic link"), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(fixture.package.path().join("workflow.yaml")).unwrap(),
        YAML
    );
    assert!(link.is_symlink());
    assert!(!fixture.package.path().join("workflow.ts").exists());
}

#[test]
fn upgrading_a_named_typescript_file_leaves_yaml_and_nested_packages_alone() {
    let fixture = Fixture::new();
    fixture.package_file("workflow.yaml", YAML);
    fixture.package_file("selected.ts", "export default function workflow() {}\n");
    let nested = format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n");
    fixture.package_file("nested/codemod.yaml", &nested);
    fixture.package_file(
        "nested/workflow.ts",
        "export default function workflow() {}\n",
    );
    let file = fixture.package.path().join("selected.ts");
    let output = fixture.codemod(&["workflow", "upgrade", file.to_str().unwrap()]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(fixture.package.path().join("workflow.yaml")).unwrap(),
        YAML
    );
    assert!(!fixture.package.path().join("workflow.ts").exists());
    assert_eq!(
        fs::read_to_string(fixture.package.path().join("nested/codemod.yaml")).unwrap(),
        nested
    );
}

#[test]
fn upgrading_a_named_workflow_updates_only_its_own_package() {
    let source = r#"import { kind } from "codemod/main";
export default function workflow() { return typeof kind; }
"#;
    let manifest = format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n");
    for (selected, changed) in [
        ("workflow.ts", "."),
        ("workflow.yaml", "."),
        ("x/workflow.ts", "x"),
        ("x/y/workflow.ts", "x/y"),
        ("pkg/workflow.ts", "pkg"),
    ] {
        let fixture = Fixture::new();
        let dirs = [".", "x", "x/y", "pkg", "pkg-extra"];
        for dir in dirs {
            fixture.package_file(&format!("{dir}/codemod.yaml"), &manifest);
            fixture.package_file(&format!("{dir}/helper.ts"), source);
            fixture.package_file(
                &format!("{dir}/workflow.ts"),
                "export default function workflow() {}\n",
            );
        }
        if selected.ends_with(".yaml") {
            let root_manifest = format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.yaml\n");
            fixture.package_file("codemod.yaml", &root_manifest);
            fixture.package_file("workflow.yaml", YAML);
            fs::remove_file(fixture.package.path().join("workflow.ts")).unwrap();
        }
        let path = fixture.package.path().join(selected);
        let output = fixture.codemod(&["workflow", "upgrade", path.to_str().unwrap()]);
        assert!(output.status.success(), "{selected}: {}", text(&output));
        for dir in dirs {
            let helper = fixture.package.path().join(dir).join("helper.ts");
            let actual = fs::read_to_string(helper).unwrap();
            if dir == changed {
                assert!(actual.contains("codemod/ast-grep"), "{selected}: {actual}");
            } else {
                assert_eq!(actual, source, "{selected}: reached unrelated {dir}");
                assert_eq!(
                    fs::read_to_string(fixture.package.path().join(dir).join("codemod.yaml"))
                        .unwrap(),
                    manifest,
                    "{selected}: changed unrelated {dir}'s manifest"
                );
            }
        }
    }
}

#[test]
fn upgrade_does_not_rewrite_a_shadowing_definition_method() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
interface Mapping { definition(): string }
function read(node: Mapping) { return node.definition(); }
export default async function workflow() {
  const { outputs } = await step("Check", forEachFile("src/a.ts", (file) => {
    const root = parse("typescript", file.text).root();
    for (const node of root.findAll({ rule: { kind: "identifier" } })) {
      node.definition();
    }
    return read({ definition: () => "original" });
  }));
  return outputs;
}
"#,
    );
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let source = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    assert!(source.contains("return node.definition();"), "{source}");
    assert!(source.contains("definitionByNode(node,"), "{source}");
    assert!(
        text(&output).contains("cannot tell if node.definition() is an ast-grep call"),
        "{}",
        text(&output)
    );
    let result = fixture.run(&["--format", "jsonl"]);
    assert!(result.status.success(), "{}", text(&result));
    assert_eq!(
        run_finished(&result)["output"],
        serde_json::json!(["original"])
    );
}

#[test]
fn upgrade_leaves_definition_receivers_with_mixed_origins_unchanged() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
const mine = { definition: () => "mine" };
export default async function workflow() {
  const { outputs } = await step("Check", forEachFile("src/a.ts", (file) => {
    const root = parse("typescript", "x;").root();
    function read(node = mine) {
      if (file.path === "src/b.ts") node = root.find("x");
      return node.definition();
    }
    let other = root.find("x");
    ({ other } = { other: mine });
    const match = [mine].find(() => true);
    return [read(), other.definition(), match.definition()];
  }));
  return outputs;
}
"#,
    );
    let before = fixture.run(&["--format", "jsonl"]);
    assert!(before.status.success(), "{}", text(&before));
    let upgrade = upgrade(&fixture, &[]);
    assert!(upgrade.status.success(), "{}", text(&upgrade));
    let source = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    for receiver in ["node", "other", "match"] {
        let call = format!("{receiver}.definition()");
        assert!(source.contains(&call), "{source}");
        assert!(
            text(&upgrade).contains(&format!("cannot tell if {call}")),
            "{}",
            text(&upgrade)
        );
    }
    let after = fixture.run(&["--format", "jsonl"]);
    assert!(after.status.success(), "{}", text(&after));
    assert_eq!(
        run_finished(&before)["output"],
        serde_json::json!([["mine", "mine", "mine"]])
    );
    assert_eq!(
        run_finished(&after)["output"],
        run_finished(&before)["output"]
    );
}

#[test]
fn upgrade_leaves_optional_calls_and_unproven_definition_receivers_unchanged() {
    let fixture = Fixture::new();
    fixture.target_file("src/a.ts", "function local() {} local();\n");
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
const mine = { definition: () => "mine" };
export default async function workflow() {
  const { outputs } = await step("Check", forEachFile("src/a.ts", file => {
    const root = parse(file, { language: "typescript" }).root();
    function maybe() { return file.path === "src/a.ts" ? null : root.find("local"); }
    function outer() {
      function nested() { return root.find("local"); }
      return null;
    }
    const def = root.find("local()").field("function").definition();
    def.node = mine;
    return [maybe()?.definition() ?? "none", outer()?.definition() ?? "none", def.node.definition()];
  }));
  return outputs;
}
"#,
    );
    let before = fixture.run(&["--format", "jsonl"]);
    assert!(before.status.success(), "{}", text(&before));
    let upgrade = upgrade(&fixture, &[]);
    assert!(upgrade.status.success(), "{}", text(&upgrade));
    let source = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    for call in [
        "maybe()?.definition()",
        "outer()?.definition()",
        "def.node.definition()",
    ] {
        assert!(source.contains(call), "{source}");
    }
    let after = fixture.run(&["--format", "jsonl"]);
    assert!(after.status.success(), "{}", text(&after));
    assert_eq!(
        run_finished(&before)["output"],
        serde_json::json!([["none", "none", "mine"]])
    );
    assert_eq!(
        run_finished(&after)["output"],
        run_finished(&before)["output"]
    );
}

#[test]
fn upgrade_uses_the_right_grammar_for_every_source_extension() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.package_file("workflow.ts", "export default function workflow() {}\n");
    for ext in ["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"] {
        let source = r#"
export function helper(edits) {
  const root = parse("typescript", "f(x);").root();
  return root.commitEdits(edits);
}
export function uncertain(root) { return root.definition(); }
"#;
        let text = if ext == "cjs" {
            format!(
                "const parse = require('codemod/ast-grep').parse;\n{}\nmodule.exports = helper;",
                source.replace("export ", "")
            )
        } else {
            format!("import {{ parse }} from 'codemod/ast-grep';\n{source}")
        };
        fixture.package_file(&format!("lib/helper.{ext}"), &text);
    }
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    for ext in ["js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"] {
        let source =
            fs::read_to_string(fixture.package.path().join(format!("lib/helper.{ext}"))).unwrap();
        assert!(source.contains("first-wins"), "{ext}: {source}");
        assert!(source.contains("uncertain(root) { return root.definition(); }"));
    }
}

#[test]
fn a_partial_upgrade_keeps_the_failed_packages_engine_unchanged() {
    // Inject a failure into the actual upgrade callback without turning a
    // parser bug into part of the test contract.
    let original = include_str!("../src/commands/workflow/upgrade/workflow.ts");
    let selected = "return moduleLayout(file.path, file.text, (text) => file.write(text), info);";
    let workflow = original.replacen(
        selected,
        &format!(
            "if (file.path === \"broken.ts\") throw new Error(\"simulated file upgrade failure\");\n{selected}"
        ),
        1,
    );
    assert_ne!(workflow, original);
    for pinned in [false, true] {
        let fixture = Fixture::new();
        let manifest = format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n");
        if pinned {
            fixture.package_file("codemod.yaml", &manifest);
        }
        fixture.package_file("workflow.ts", "export default function workflow() {}\n");
        fixture.package_file(
            "broken.ts",
            "import { kind } from 'codemod/main';\nexport const old = kind;\n",
        );
        fixture.package_file("other/codemod.yaml", &manifest);
        fixture.package_file(
            "other/workflow.ts",
            "export default function workflow() {}\n",
        );
        let file = fixture.store.path().join("upgrade.ts");
        fs::write(&file, &workflow).unwrap();
        let output = fixture.codemod(&[
            "workflow",
            "run",
            "-w",
            file.to_str().unwrap(),
            "--target",
            fixture.package.path().to_str().unwrap(),
            "--format",
            "jsonl",
            "--no-interactive",
            "--allow-dirty",
            "--compat",
            "off",
        ]);
        assert_eq!(output.status.code(), Some(2), "{}", text(&output));
        assert!(
            text(&output).contains("simulated file upgrade failure"),
            "{}",
            text(&output)
        );
        let path = fixture.package.path().join("codemod.yaml");
        if pinned {
            assert_eq!(fs::read_to_string(&path).unwrap(), manifest);
        } else {
            assert!(!path.exists());
        }
        let other = fs::read_to_string(fixture.package.path().join("other/codemod.yaml")).unwrap();
        assert!(other.contains("engine: \"2.2\""), "{other}");

        let retry = upgrade(&fixture, &[]);
        assert!(retry.status.success(), "{}", text(&retry));
        assert!(fs::read_to_string(&path)
            .unwrap()
            .contains("engine: \"2.2\""));
        let fixed = fs::read_to_string(fixture.package.path().join("broken.ts")).unwrap();
        assert!(fixed.contains("codemod/ast-grep"), "{fixed}");
    }
}

#[test]
fn upgrade_reports_unreadable_sources_and_retries_after_they_are_restored() {
    let content = "import { parse } from 'codemod/ast-grep';\nexport function fix(edits) { return parse('typescript', 'x;').root().commitEdits(edits); }\n";
    let manifest = format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n");
    let fixture = Fixture::new();
    for dir in ["bad", "good"] {
        fixture.package_file(&format!("{dir}/codemod.yaml"), &manifest);
        fixture.package_file(
            &format!("{dir}/workflow.ts"),
            "export default function workflow() {}\n",
        );
        fixture.package_file(&format!("{dir}/fix.ts"), content);
    }
    let path = fixture.package.path();
    fs::write(path.join("bad/fix.ts"), [0xff]).unwrap();
    fs::write(path.join("good/asset.bin"), [0xff]).unwrap();
    fixture.package_file("good/.gitignore", "ignored/\n");
    fs::create_dir(path.join("good/ignored")).unwrap();
    fs::write(path.join("good/ignored/file.ts"), [0xff]).unwrap();
    let first = upgrade(&fixture, &[]);
    assert_eq!(first.status.code(), Some(2), "{}", text(&first));
    assert!(text(&first).contains("bad/fix.ts"), "{}", text(&first));
    assert!(
        !text(&first).contains("good/ignored/file.ts"),
        "{}",
        text(&first)
    );
    assert_eq!(
        fs::read_to_string(path.join("bad/codemod.yaml")).unwrap(),
        manifest
    );
    assert!(fs::read_to_string(path.join("good/codemod.yaml"))
        .unwrap()
        .contains("engine: \"2.2\""));

    fs::write(path.join("bad/fix.ts"), content).unwrap();
    let retry = upgrade(&fixture, &[]);
    assert!(retry.status.success(), "{}", text(&retry));
    assert!(fs::read_to_string(path.join("bad/fix.ts"))
        .unwrap()
        .contains("first-wins"));
    assert!(fs::read_to_string(path.join("bad/codemod.yaml"))
        .unwrap()
        .contains("engine: \"2.2\""));
}

#[cfg(unix)]
#[test]
fn upgrading_a_named_workflow_only_checks_readability_in_its_package() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let manifest = format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n");
    fixture.package_file("codemod.yaml", &manifest);
    fixture.package_file("workflow.ts", "export default function workflow() {}\n");
    fixture.package_file("nested/codemod.yaml", &manifest);
    fixture.package_file(
        "nested/workflow.ts",
        "export default function workflow() {}\n",
    );
    let path = fixture.package.path();
    fs::write(path.join("nested/binary.ts"), [0xff]).unwrap();
    let unreadable = path.join("fix.ts");
    fixture.package_file("fix.ts", "import { kind } from 'codemod/main';\n");
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();
    let main = path.join("workflow.ts");
    if fs::read(&unreadable).is_err() {
        let first = fixture.codemod(&["workflow", "upgrade", main.to_str().unwrap()]);
        assert_eq!(first.status.code(), Some(2), "{}", text(&first));
        assert!(text(&first).contains("fix.ts"), "{}", text(&first));
        assert!(
            !text(&first).contains("nested/binary.ts cannot be upgraded"),
            "{}",
            text(&first)
        );
        assert_eq!(
            fs::read_to_string(path.join("codemod.yaml")).unwrap(),
            manifest
        );
    }
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).unwrap();
    let retry = fixture.codemod(&["workflow", "upgrade", main.to_str().unwrap()]);
    assert!(retry.status.success(), "{}", text(&retry));
    assert!(fs::read_to_string(unreadable)
        .unwrap()
        .contains("codemod/ast-grep"));
}

#[test]
fn upgrade_keeps_first_wins_when_an_edit_array_escapes_to_a_helper() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
function extend(list: any[], edit: any) { list.push(edit); }
export default async function workflow() {
  await step("Rewrite", forEachFile("src/a.ts", (file) => {
    const root = parse(file).root();
    const outer = root.find({ rule: { pattern: "var a = 1" } })!;
    const inner = root.find({ rule: { pattern: "a" } })!;
    const edits = [outer.replace("let a = 2;")];
    extend(edits, inner.replace("b"));
    file.write(root.commitEdits(edits));
  }));
}
"#,
    );
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let output = fixture.run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("src/a.ts"), "let a = 2;\n");
}

#[test]
fn upgrade_preserves_comments_and_checks_the_overlapping_edit_receiver() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\nengine: \"2.1\"\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { parse as parseSource } from "codemod/ast-grep";
class Audit { edited(path, user = "default") { return {path, user}; } }
export default async function workflow() {
  const { outputs } = await step("Rewrite", forEachFile("src/a.ts", file => {
    const audit = { edited(path, user = "default") { return {path, user}; } };
    const other = audit;
    const classAudit = new Audit();
    const root = parseSource("typescript", "f(x);").root();
    const edits = [root.find("f(x)").replace("g()"), root.find("x").replace("y")];
    return [audit.edited(file.path), classAudit.edited(file.path), other.edited(/* path */ file.path), root.commitEdits(/* nested calls */ edits)];
  }));
  return outputs;
}
"#,
    );
    let before = fixture.run(&["--format", "jsonl"]);
    assert!(before.status.success(), "{}", text(&before));
    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let source = fs::read_to_string(fixture.package.path().join("workflow.ts")).unwrap();
    assert!(source.contains("audit.edited(file.path)"), "{source}");
    assert!(source.contains("classAudit.edited(file.path)"), "{source}");
    assert!(
        source.contains("other.edited(/* path */ file.path)"),
        "{source}"
    );
    assert!(
        text(&output).contains("cannot tell if other.edited()"),
        "{}",
        text(&output)
    );
    assert!(
        source
            .contains(r#"root.commitEdits(/* nested calls */ edits, { overlaps: "first-wins" })"#),
        "{source}"
    );
    let after = fixture.run(&["--format", "jsonl", "--compat", "off"]);
    assert!(after.status.success(), "{}", text(&after));
    assert_eq!(
        run_finished(&before)["output"],
        serde_json::json!([[{"path": "src/a.ts", "user": "default"}, {"path": "src/a.ts", "user": "default"}, {"path": "src/a.ts", "user": "default"}, "g();"]])
    );
    assert_eq!(
        run_finished(&after)["output"],
        run_finished(&before)["output"]
    );
}

/// pqc-audit asks `definition()` about `security.ALGORITHM` after
/// `from . import security`. 2.1 answered from the files the step had read:
/// the module name stopped at its import here, and the attribute had none.
/// Compatibility mode answers the same, though 2.2's analysis can follow both.
#[test]
fn compat_python_definition_stops_at_the_import_as_in_2_1() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  const { outputs } = await step("probe", forEachFile({ include: "app/service.py", language: "python", semanticAnalysis: "workspace" }, (file) => {
    const root = parse(file, { language: "python" }).root() as any;
    const attr = root.find({ rule: { kind: "attribute", regex: "^security\\." } });
    const show = (d: any) => d ? `${d.kind} ${d.root.filename().split("/").pop()}:${d.node.range().start.line + 1} ${d.node.text()}` : "null";
    const bits = root.find({ rule: { kind: "identifier", regex: "^KEY_BITS$", inside: { kind: "return_statement", stopBy: "end" } } });
    const where = (d: any) => d ? d.root.filename().split("/").pop() : "null";
    const barrel = root.find({ rule: { kind: "attribute", regex: "^hashing\\." } });
    return {
      attr: show(attr.field("attribute").definition()),
      object: show(attr.field("object").definition()),
      name: where(bits.definition()),
      barrelAttr: show(barrel.field("attribute").definition()),
      barrelObject: show(barrel.field("object").definition()),
      outside: show(root.find({ rule: { kind: "attribute", regex: "^boto3\\." } }).field("object").definition()),
    };
  }));
  return outputs[0];
}
"#,
    );
    fixture.target_file("app/__init__.py", "");
    fixture.target_file("app/security.py", "ALGORITHM = \"HS256\"\n");
    fixture.target_file("app/settings.py", "KEY_BITS = 2048\n");
    fixture.target_file("app/hashing.py", "DIGEST = \"sha256\"\n");
    fixture.target_file("app/barrel.py", "from . import hashing\n");
    fixture.target_file(
        "app/service.py",
        "from . import security\nfrom .settings import KEY_BITS\nfrom .barrel import hashing\nimport boto3\n\n\ndef sign():\n    return security.ALGORITHM\n\n\ndef bits():\n    return KEY_BITS\n\n\ndef digest():\n    return hashing.DIGEST\n\n\ndef client():\n    return boto3.client\n",
    );
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let finished = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|event| event["event"] == "run_finished")
        .unwrap();
    assert_eq!(
        finished["output"],
        // A name imported from a module still lands in it, as in 2.1.
        serde_json::json!({
            "attr": "null",
            "object": "local service.py:1 security",
            "name": "settings.py",
            // A module re-exported by another module stops at the import too.
            "barrelAttr": "null",
            "barrelObject": "local service.py:3 hashing",
            // A module outside the workspace: its import here, `local` as in 2.1.
            "outside": "local service.py:4 boto3",
        }),
        "{}",
        text(&output)
    );
}

/// `semanticAnalysis: { mode: "workspace", root: "packages/app" }`: 2.1
/// analyzed only the files under `root`, so a definition outside it was not
/// followed, and the use stopped at its import (corpus f08).
#[test]
fn compat_semantic_root_stops_definitions_outside_it() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  const { outputs } = await step("probe", forEachFile({ include: "packages/app/src/a.ts", semanticAnalysis: { mode: "workspace", root: "packages/app" } }, (file) => {
    const root = parse(file, { language: "typescript" }).root() as any;
    const show = (d: any) => d ? `${d.kind} ${d.root.filename().split("/").slice(-3).join("/")}` : "null";
    const helper = root.find({ rule: { kind: "identifier", regex: "^helper$", inside: { kind: "call_expression" } } });
    const local = root.find({ rule: { kind: "identifier", regex: "^near$", inside: { kind: "call_expression" } } });
    const follow = (id: any) => {
      let def = id.definition();
      if (def?.kind === "local" && def.node.kind() === "import_specifier") def = def.node.definition();
      return def;
    };
    return { outside: show(follow(helper)), inside: show(follow(local)) };
  }));
  return outputs[0];
}
"#,
    );
    fixture.target_file(
        "packages/app/src/a.ts",
        "import { helper } from \"../../lib/src/helper\";\nimport { near } from \"./near\";\nexport const a = helper(1) + near();\n",
    );
    fixture.target_file("packages/app/src/near.ts", "export const near = () => 1;\n");
    fixture.target_file(
        "packages/lib/src/helper.ts",
        "export function helper(n: number) {\n  return n + 1;\n}\n",
    );
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let finished = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|event| event["event"] == "run_finished")
        .unwrap();
    assert_eq!(
        finished["output"],
        serde_json::json!({
            // 2.1.2: `helper /* import packages/app/src/a.ts */`.
            "outside": "import app/src/a.ts",
            "inside": "external app/src/near.ts",
        }),
        "{}",
        text(&output)
    );
}

/// `semanticAnalysis: { mode: "workspace", root: "packages/app" }`: 2.1
/// analyzed only the files under `root`, so `references()` never listed a
/// file outside it, and compat mode doesn't either: a codemod that edits
/// every reference leaves `packages/lib` alone.
#[test]
fn compat_semantic_root_limits_references() {
    let fixture = Fixture::new();
    fixture.package_file(
        "codemod.yaml",
        &format!("{YAML_PACKAGE_MANIFEST}workflow: workflow.ts\n"),
    );
    fixture.package_file(
        "workflow.ts",
        r#"
import { forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  const { outputs } = await step("probe", forEachFile({ include: "packages/**/*.ts", semanticAnalysis: { mode: "workspace", root: "packages/app" } }, (file) => {
    if (!file.path.endsWith("near.ts")) return null;
    const root = parse(file, { language: "typescript" }).root() as any;
    const name = root.find({ rule: { kind: "identifier", regex: "^near$", inside: { kind: "lexical_declaration", stopBy: "end" } } });
    return name.references().map((f: any) => f.root.filename().split("/").slice(-3).join("/")).sort();
  }));
  return outputs.filter((o: any) => o !== null);
}
"#,
    );
    fixture.target_file(
        "packages/app/src/a.ts",
        "import { near } from \"./near\";\nexport const a = near();\n",
    );
    fixture.target_file("packages/app/src/near.ts", "export const near = () => 1;\n");
    fixture.target_file(
        "packages/lib/src/uses.ts",
        "import { near } from \"../../app/src/near\";\nexport const b = near();\n",
    );
    let output = fixture.run(&["--format", "jsonl", "--dry-run"]);
    assert!(output.status.success(), "{}", text(&output));
    let finished = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|event| event["event"] == "run_finished")
        .unwrap();
    let files = finished["output"][0].clone();
    assert!(
        !files.to_string().contains("lib/src/uses.ts"),
        "references() outside semanticAnalysis.root: {files}\n{}",
        text(&output)
    );
}

/// `commitEdits([...edits])` is one array element, but a spread of any
/// number of edits: `workflow upgrade` keeps 2.1's first-wins for it, so
/// overlapping edits that 2.1 (and compat mode) resolved don't fail the
/// file in 2.2 mode.
#[test]
fn upgrade_keeps_first_wins_for_a_spread_array() {
    let fixture = Fixture::new();
    fixture.package_file(
        "lib/rewrite.ts",
        r#"import { parse } from "codemod/ast-grep";
export function rewrite(file: { path: string; text: string }) {
  const root = parse(file).root();
  const edits = [];
  for (const call of root.findAll({ rule: { pattern: "f($A)" } })) edits.push(call.replace("g()"));
  return root.commitEdits([...edits]);
}
"#,
    );
    fixture.package_file(
        "workflow.ts",
        r#"import { step, forEachFile } from "codemod/workflow";
import { rewrite } from "./lib/rewrite.ts";

export default async function workflow() {
  await step("Rewrite", forEachFile("src/*.ts", (file) => {
    file.write(rewrite(file));
  }));
}
"#,
    );

    let output = upgrade(&fixture, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let rewrite = fs::read_to_string(fixture.package.path().join("lib/rewrite.ts")).unwrap();
    assert!(rewrite.contains("first-wins"), "{rewrite}");
}
