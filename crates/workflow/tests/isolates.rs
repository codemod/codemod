//! Steps and callbacks in their own isolates, and what the workflow body may use.

mod common;

use codemod_workflow::events::Event;
use codemod_workflow::{load_workflow, StepStatus};
use common::{output, Harness};
use serde_json::{json, Value};

/// Load a workflow that should fail to build; returns the message.
fn load_error(h: &Harness, source: &str) -> String {
    let path = h.bundle.path().join("workflow.ts");
    std::fs::write(&path, source).unwrap();
    match load_workflow(&path) {
        Ok(_) => panic!("expected the workflow not to load"),
        Err(error) => error.to_string(),
    }
}

// ------------------------------------------------------- forEachFile ----

#[test]
fn callbacks_can_be_async_and_run_concurrently() {
    let h = Harness::new();
    for name in ["c", "a", "b", "d"] {
        h.write(&format!("{name}.txt"), name);
    }
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
const sleep = async (ticks: number) => { for (let i = 0; i < ticks; i++) await null; };
export default async function main() {
  return step(forEachFile({ include: "*.txt", concurrency: 4 }, async (file) => {
    await sleep(5);
    file.write(file.text.toUpperCase());
    return file.path;
  }));
}
"#,
        Value::Null,
    );
    let result = output(&report).unwrap();
    assert_eq!(
        result["outputs"],
        json!(["a.txt", "b.txt", "c.txt", "d.txt"])
    );
    assert_eq!(h.read("b.txt"), "B");
}

/// A worker's isolate is replaced every 128 files, so what a callback's
/// module keeps between files (a package's caches of parsed roots) can't
/// grow with the repository. Every file still gets its callback once.
#[test]
fn module_state_lives_for_a_bounded_number_of_files() {
    let h = Harness::new();
    // More than 128 per worker on up to 15 workers (one per CPU).
    let count = 2000;
    for i in 0..count {
        h.write(&format!("f{i:04}.txt"), "x");
    }
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
const seen: string[] = [];
export default async function main() {
  return step(forEachFile({ include: "*.txt" }, (file) => {
    seen.push(file.path);
    return { path: file.path, seen: seen.length };
  }));
}
"#,
        Value::Null,
    );
    let result = output(&report).unwrap();
    let outputs = result["outputs"].as_array().unwrap();
    assert_eq!(outputs.len(), count);
    let most = outputs
        .iter()
        .map(|o| o["seen"].as_u64().unwrap())
        .max()
        .unwrap();
    assert!(
        most <= 128,
        "one isolate kept module state for {most} files"
    );
    let mut paths: Vec<_> = outputs
        .iter()
        .map(|o| o["path"].as_str().unwrap())
        .collect();
    paths.dedup();
    assert_eq!(paths.len(), count);
}

#[test]
fn parse_from_codemod_ast_grep_takes_a_file_or_text() {
    let h = Harness::new();
    h.write("src/a.ts", "const a = 1;\n");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  return step(forEachFile({ language: "typescript" }, (file) => {
    const fromFile = parse(file);
    const fromText = parse("let b = 2;");
    const legacy = parse("typescript", "var c = 3;");
    return {
      filename: fromFile.filename().endsWith("src/a.ts"),
      language: file.language,
      kinds: [fromFile, fromText, legacy].map((root) => root.root().child(0)?.kind()),
    };
  }));
}
"#,
        Value::Null,
    );
    let result = output(&report).unwrap();
    assert_eq!(
        result["outputs"][0],
        json!({
            "filename": true,
            "language": "typescript",
            "kinds": ["lexical_declaration", "lexical_declaration", "variable_declaration"],
        })
    );
}

#[test]
fn parse_text_without_a_language_fails_the_file_with_a_hint() {
    let h = Harness::new();
    h.write("a.txt", "x");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  return step(forEachFile("*.txt", (file) => { parse(file.text); }));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("parse(text) needs a language"), "{error}");
}

#[test]
fn importing_the_removed_metrics_module_says_what_replaced_it() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { useMetricAtom } from "codemod/metrics";
export default async function main() {}
"#,
    );
    assert!(error.contains("returning `{ edit, data }`"), "{error}");
}

#[test]
fn dependency_graph_through_a_namespace_import_asks_for_a_named_import() {
    let h = Harness::new();
    for module in ["codemod/deps", "codemod:deps"] {
        let error = load_error(
            &h,
            &format!(
                r#"
import {{ step }} from "codemod/workflow";
import * as deps from "{module}";
export default async function main() {{ await step(deps.dependencyGraph((g) => g.workspaces())); }}
"#
            ),
        );
        assert!(
            error.contains(
                "import dependencyGraph by name (import { dependencyGraph } from \"codemod/deps\")"
            ),
            "{module}: {error}"
        );
    }
}

#[test]
fn a_namespace_import_of_the_deps_module_for_semver_builds() {
    let h = Harness::new();
    let path = h.bundle.path().join("workflow.ts");
    std::fs::write(
        &path,
        r#"
import * as deps from "codemod/deps";
export default async function main() { return deps.semver.compare("1.0.0", "2.0.0"); }
"#,
    )
    .unwrap();
    assert!(load_workflow(&path).is_ok());
}

#[test]
fn importing_a_removed_state_function_says_what_replaced_it() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { setState } from "codemod/workflow";
export default async function main() { setState("x", 1); }
"#,
    );
    assert!(error.contains("'setState' was removed"), "{error}");
}

#[test]
fn importing_git_steps_from_the_workflow_module_points_to_codemod_git() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { step, commit } from "codemod/workflow";
export default async function main() { await step(commit("x")); }
"#,
    );
    assert!(
        error.contains(r#"'commit' moved to "codemod/git": import { commit } from "codemod/git""#),
        "{error}"
    );
}

#[test]
fn importing_ast_grep_from_the_workflow_module_points_to_codemod_ast_grep() {
    let h = Harness::new();
    for (import, module) in [
        ("astGrep", "codemod/workflow"),
        ("astGrep as rulesOf", "codemod/workflow"),
        ("step, astGrep", "codemod:workflow"),
    ] {
        let error = load_error(
            &h,
            &format!(
                "import {{ forEachFile }} from \"codemod/workflow\";\nimport {{ {import} }} from \"{module}\";\nexport default async function main() {{}}\n"
            ),
        );
        assert!(
            error.contains(
                r#"workflow.ts:2:"#
            ) && error.contains(
                r#"'astGrep' moved to "codemod/ast-grep": import { astGrep } from "codemod/ast-grep""#
            ),
            "{import}: {error}"
        );
    }
}

#[test]
fn ast_grep_from_codemod_ast_grep_builds_under_any_local_name() {
    let h = Harness::new();
    h.write("a.js", "var a = 1;\n");
    h.bundle_file(
        "rules.yaml",
        "id: no-var\nlanguage: javascript\nrule:\n  pattern: var $A = $B\nfix: let $A = $B;\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod:workflow";
import { astGrep as rulesOf, parse } from "codemod:ast-grep";
import rules from "./rules.yaml";
export default async function main() {
  const applied = await step(forEachFile(rulesOf(rules)));
  const kinds = await step(forEachFile("*.js", (file) => parse(file).root().child(0)?.kind()));
  return { written: applied.changes.written, kinds: kinds.outputs };
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "written": ["a.js"], "kinds": ["lexical_declaration"] })
    );
    assert_eq!(h.read("a.js"), "let a = 1;\n");
}

#[test]
fn ast_grep_under_another_name_takes_no_path_and_folds_with_a_reducer() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { step, forEachFile } from "codemod/workflow";
import { astGrep as rulesOf } from "codemod/ast-grep";
export default async function main() { await step(forEachFile(rulesOf("rules/config.yml"))); }
"#,
    );
    assert!(
        error.contains(
            "astGrep takes rules, not a file path: add import config from \"./rules/config.yml\""
        ),
        "{error}"
    );
    // The reducer is extracted whatever astGrep is called: it folds each
    // file's counts.
    h.write("a.js", "x;\nx;\n");
    h.write("b.js", "y;\n");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { astGrep as rulesOf } from "codemod/ast-grep";
export default async function main() {
  const { reduced } = await step(forEachFile("*.js", rulesOf({ id: "r", language: "javascript", rule: { pattern: "x" } }), (n: number, file: any) => n + file.rules.r.matched, 0));
  return reduced;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(2));
}

#[test]
fn ast_grep_cannot_start_inside_a_callback() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { step, forEachFile } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
export default async function main() {
  await step(forEachFile("*.js", () => { astGrep({ id: "r", language: "javascript", rule: { pattern: "x" } }); }));
}
"#,
    );
    assert!(error.contains("uses 'astGrep' inside a"), "{error}");
}

#[test]
fn a_helper_the_body_and_callbacks_share_may_import_ast_grep() {
    let h = Harness::new();
    h.write("a.js", "var a = 1;\n");
    h.bundle_file(
        "lib/rules.ts",
        "import { astGrep, parse } from \"codemod/ast-grep\";\nexport const noVar = { id: \"no-var\", language: \"javascript\", rule: { pattern: \"var $A = $B\" }, fix: \"let $A = $B;\" };\nexport const fixVar = () => astGrep(noVar);\nexport const firstKind = (file: { text: string; path: string }) => parse(file).root().child(0)?.kind();\n",
    );
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { fixVar, firstKind } from "./lib/rules.ts";
export default async function main() {
  const before = await step(forEachFile("*.js", (file) => firstKind(file)));
  await step(forEachFile("*.js", fixVar()));
  return before.outputs;
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["variable_declaration"]));
    assert_eq!(h.read("a.js"), "let a = 1;\n");
}

#[test]
fn a_helper_importing_ast_grep_from_the_workflow_module_points_to_codemod_ast_grep() {
    let h = Harness::new();
    h.bundle_file(
        "lib/rules.ts",
        "import { astGrep } from \"codemod/workflow\";\nexport const fix = () => astGrep({ id: \"r\", language: \"javascript\", rule: { pattern: \"x\" } });\n",
    );
    let error = load_error(
        &h,
        r#"
import { step, forEachFile } from "codemod/workflow";
import { fix } from "./lib/rules.ts";
export default async function main() { await step(forEachFile(fix())); }
"#,
    );
    assert!(
        error.contains(r#"'astGrep' moved to "codemod/ast-grep""#),
        "{error}"
    );
}

#[test]
fn re_exporting_moved_functions_from_the_workflow_module_points_to_their_module() {
    let h = Harness::new();
    for (export, hint) in [
        ("branch as makeBranch", r#"'branch' moved to "codemod/git""#),
        ("semver", r#"'semver' moved to "codemod/deps""#),
        ("astGrep", r#"'astGrep' moved to "codemod/ast-grep""#),
    ] {
        let error = load_error(
            &h,
            &format!(
                r#"
export {{ {export} }} from "codemod/workflow";
export default async function main() {{}}
"#
            ),
        );
        assert!(error.contains(hint), "{error}");
    }
}

#[test]
fn a_helper_importing_git_steps_from_the_workflow_module_points_to_codemod_git() {
    let h = Harness::new();
    h.bundle_file(
        "lib/open.ts",
        "import { pullRequest } from \"codemod/workflow\";\nexport const open = () => pullRequest({ title: \"x\" });\n",
    );
    let error = load_error(
        &h,
        r#"
import { step } from "codemod/workflow";
import { open } from "./lib/open.ts";
export default async function main() { await step(open()); }
"#,
    );
    assert!(
        error.contains(r#"'pullRequest' moved to "codemod/git""#),
        "{error}"
    );
}

#[test]
fn a_type_only_re_export_from_the_workflow_module_builds() {
    let h = Harness::new();
    let path = h.bundle.path().join("workflow.ts");
    std::fs::write(
        &path,
        r#"
export type { branch } from "codemod/workflow";
export default async function main() {}
"#,
    )
    .unwrap();
    assert!(load_workflow(&path).is_ok());
}

#[test]
fn git_steps_cannot_start_inside_a_callback() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { step } from "codemod/workflow";
import { branch } from "codemod/git";
export default async function main() { await step(() => { branch("x"); }); }
"#,
    );
    assert!(error.contains("uses 'branch' inside a"), "{error}");
}

#[test]
fn callbacks_take_values_by_capture_and_hand_back_what_they_found() {
    let h = Harness::new();
    h.write("a.ts", "react-19");
    h.write("b.ts", "react-18");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  const target = "react-19";
  const found = await step(forEachFile({ language: "typescript" }, (file) => file.text === target ? file.path : null));
  return found.outputs.filter(Boolean);
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(["a.ts"]));
}

#[test]
fn callbacks_can_import_files_next_to_the_workflow() {
    let h = Harness::new();
    h.write("a.txt", "hello");
    h.bundle_file(
        "lib/shout.ts",
        "export function shout(text: string): string { return text.toUpperCase() + \"!\"; }\n",
    );
    h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { shout } from "./lib/shout.ts";
export default async function main() {
  await step(forEachFile("*.txt", (file) => { file.write(shout(file.text)); }));
}
"#,
        Value::Null,
    );
    assert_eq!(h.read("a.txt"), "HELLO!");
}

#[test]
fn without_a_selector_files_come_from_the_package_languages() {
    let h = Harness::new();
    h.write("a.ts", "");
    h.write("b.py", "");
    h.bundle_file("codemod.yaml", "targets:\n  languages: [\"python\"]\n");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  return step(forEachFile((file) => file.path));
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap()["outputs"], json!(["b.py"]));
}

#[test]
fn without_a_selector_or_package_languages_the_step_fails() {
    let h = Harness::new();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  return step(forEachFile((file) => file.path));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("targets.languages"), "{error}");
}

// ---------------------------------------------------- function steps ----

#[test]
fn a_function_step_runs_in_an_isolate_with_captures_and_real_modules() {
    let h = Harness::new();
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import path from "path";
const sleep = async (ticks: number) => { for (let i = 0; i < ticks; i++) await null; };
export default async function main({ params }: { params: { name: string } }) {
  const name = params.name;
  return step("Compute", async () => {
    await sleep(1);
    return { joined: path.join("a", name), realClock: Date.now() > 1_600_000_000_000 };
  });
}
"#,
        json!({ "name": "b" }),
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "joined": "a/b", "realClock": true })
    );
}

#[test]
fn assigning_to_an_outside_variable_in_a_function_step_is_a_build_error() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { step } from "codemod/workflow";
export default async function main() {
  let total = 0;
  await step(() => { total = 1; });
}
"#,
    );
    assert!(error.contains("assigns to 'total'"), "{error}");
    assert!(error.contains("function step"), "{error}");
}

#[test]
fn a_function_step_passed_by_name_fails_with_a_hint() {
    let h = Harness::new();
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
const compute = () => 1;
export default async function main() {
  return step(compute);
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("write the function inline"), "{error}");
}

#[test]
fn a_finished_function_step_that_changed_runs_again() {
    let h = Harness::new();
    let first = h.start(
        r#"
import { step } from "codemod/workflow";
export default async function main() {
  await step("One", () => 1);
  await step("Two", () => { throw new Error("stop"); });
}
"#,
        Value::Null,
    );
    assert!(output(&first).is_err());
    let resumed = h.resume(
        &first,
        Some(
            r#"
import { step } from "codemod/workflow";
export default async function main() {
  return [await step("One", () => 2), await step("Two", () => "fixed")];
}
"#,
        ),
    );
    assert_eq!(output(&resumed).unwrap(), json!([2, "fixed"]));
}

// ------------------------------------------------------------- body ----

#[test]
fn the_body_clock_and_random_numbers_replay_identically() {
    let h = Harness::new();
    let source = |fixed: bool| {
        format!(
            r#"
import {{ step }} from "codemod/workflow";
export default async function main() {{
  const seed = Math.random();
  const id = crypto.randomUUID();
  const at = Date.now();
  await step("Remember", () => ({{ seed, id, at }}));
  await step("Then", () => {{ if (!{fixed}) throw new Error("stop"); return Date.now(); }});
  return {{ seed, id, at }};
}}
"#
        )
    };
    let first = h.start(&source(false), Value::Null);
    assert!(output(&first).is_err());
    let recorded = first.steps[0].result.clone().unwrap();

    let resumed = h.resume(&first, Some(&source(true)));
    assert_eq!(output(&resumed).unwrap(), recorded);
    assert_eq!(resumed.steps[1].status, StepStatus::Succeeded);
}

#[test]
fn the_body_can_use_pure_builtins_and_logs_to_the_run() {
    let h = Harness::new();
    let report = h.start(
        r#"
import path from "path";
import { format } from "util";
export default async function main() {
  console.log("hello", { from: "the body" });
  return format("%s", path.basename("/a/b.ts", ".ts"));
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!("b"));
    let logged = h.events.take().into_iter().any(
        |event| matches!(event, Event::RunLog { line, .. } if line == "hello {\"from\":\"the body\"}"),
    );
    assert!(logged);
}

#[test]
fn timers_in_the_body_fail_with_a_hint() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
export default async function main() {
  await new Promise((resolve) => setTimeout(resolve, 1));
}
"#,
    );
    assert!(
        error.contains("setTimeout is not available in the workflow body"),
        "{error}"
    );
    // Reached some other way, it fails when called.
    let report = h.start(
        r#"
export default async function main() {
  await new Promise((resolve) => globalThis.setTimeout(resolve, 1));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(
        error.contains("setTimeout is not available in the workflow body"),
        "{error}"
    );
    assert!(error.contains("sleep("), "{error}");
}

#[test]
fn using_fs_in_the_body_points_to_files() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { readFileSync } from "fs";
export default async function main() {
  return readFileSync("x", "utf8");
}
"#,
    );
    assert!(
        error.contains("fs is not available in 2.0 workflows") && error.contains("codemod/files"),
        "{error}"
    );
}

#[test]
fn an_effectful_builtin_used_only_in_a_step_is_left_out_of_the_body() {
    let h = Harness::new();
    let built = codemod_workflow::build(
        "workflow.ts",
        r#"
import { step } from "codemod/workflow";
import os from "os";
export default async function main() {
  return step(() => os.platform().length > 0);
}
"#,
    )
    .unwrap();
    assert!(!built.main.contains("\"os\""), "{}", built.main);
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import os from "os";
export default async function main() {
  return step(() => os.platform().length > 0);
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!(true));
}

#[test]
fn a_pure_package_works_in_the_body() {
    let h = Harness::new();
    h.bundle_file(
        "node_modules/slug/package.json",
        r#"{ "name": "slug", "type": "module", "main": "index.js" }"#,
    );
    h.bundle_file(
        "node_modules/slug/index.js",
        "import path from \"path\";\nexport default (text) => path.basename(text).toLowerCase().replace(/[^a-z]+/g, \"-\");\n",
    );
    let report = h.start(
        r#"
import slug from "slug";
export default async function main() {
  return slug("/x/Hello World");
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!("hello-world"));
}

#[test]
fn a_package_that_reaches_fs_cannot_be_used_in_the_body() {
    let h = Harness::new();
    h.bundle_file(
        "node_modules/reader/package.json",
        r#"{ "name": "reader", "type": "module", "main": "index.js" }"#,
    );
    h.bundle_file(
        "node_modules/reader/index.js",
        "export { read } from \"./read.js\";\n",
    );
    h.bundle_file(
        "node_modules/reader/read.js",
        "import { readFileSync } from \"node:fs\";\nexport const read = (p) => readFileSync(p, \"utf8\");\n",
    );
    let error = load_error(
        &h,
        r#"
import { read } from "reader";
export default async function main() {
  return read("x");
}
"#,
    );
    assert!(error.contains("read.js imports 'node:fs'"), "{error}");
    assert!(error.contains("codemod/files"), "{error}");

    // A callback's imports get the same refusal from the isolate.
    let h = Harness::new();
    h.bundle_file(
        "node_modules/reader/package.json",
        r#"{ "name": "reader", "type": "module", "main": "index.js" }"#,
    );
    h.bundle_file(
        "node_modules/reader/index.js",
        "export const read = () => \"ok\";\nimport \"node:fs\";\n",
    );
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { read } from "reader";
export default async function main() {
  return step(() => read());
}
"#,
        Value::Null,
    );
    assert!(output(&report).unwrap_err().contains("codemod/files"));
}

#[test]
fn importing_parse_from_codemod_workflow_points_to_codemod_ast_grep() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { parse } from "codemod/workflow";
export default async function main() {}
"#,
    );
    assert!(
        error.contains("import { parse } from \"codemod/ast-grep\""),
        "{error}"
    );
}

#[test]
fn jssg_was_removed_and_says_what_replaced_it() {
    let h = Harness::new();
    let error = load_error(
        &h,
        r#"
import { step, jssg } from "codemod/workflow";
export default async function main() {}
"#,
    );
    assert!(
        error.contains("jssg was removed: per-file logic is a forEachFile callback"),
        "{error}"
    );
    assert!(
        error.contains("import migrate from \"./scripts/migrate.ts\""),
        "{error}"
    );
}

#[test]
fn file_paths_where_callbacks_go_are_build_errors() {
    let h = Harness::new();
    for (source, message) in [
        (
            r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() { await step(forEachFile("src/**", "./scripts/rename-imports.ts")); }
"#,
            "forEachFile takes a callback, not a file path: export the function as the default of \"./scripts/rename-imports.ts\", add import renameImports from \"./scripts/rename-imports.ts\" at the top of the workflow, and write forEachFile(selector, renameImports)",
        ),
        (
            r#"
import { step, shard } from "codemod/workflow";
export default async function main() { await step(shard({ method: { function: "./scripts/shard.ts" } })); }
"#,
            "shard's method.function takes a function, not a file path",
        ),
        (
            r#"
import { step, shard } from "codemod/workflow";
export default async function main() { await step(shard({ method: { type: "directory", maxFilesPerShard: 1 }, jssg: { path: "./t.ts" } })); }
"#,
            "shard's jssg was removed",
        ),
        (
            r#"
import { step, forEachFile } from "codemod/workflow";
import { migrate } from "./scripts/migrate.ts";
export default async function main() { await step(forEachFile("src/**", migrate)); }
"#,
            "forEachFile takes a file's default export, and 'migrate' is the export 'migrate'",
        ),
        (
            r#"
import { step, forEachFile } from "codemod/workflow";
import migrate from "some-package/migrate";
export default async function main() { await step(forEachFile("src/**", migrate)); }
"#,
            "\"some-package/migrate\" is a package",
        ),
        (
            r#"
import { step, forEachFile } from "codemod/workflow";
import migrate from "./scripts/migrate.ts";
export default async function main() {
  await step(forEachFile("src/**", migrate));
  migrate({ path: "x", text: "" });
}
"#,
            "'migrate' is the callback imported from \"./scripts/migrate.ts\": only give it to forEachFile(...)",
        ),
    ] {
        let error = load_error(&h, source);
        assert!(error.contains(message), "{source}\n{error}");
    }
}

// ------------------------------------------- promises nothing settles ----

/// The interrupt handler stops only JavaScript that runs: code awaiting a
/// promise nothing settles is stopped by the step's timeout, wherever it
/// waits, and the run goes on.
#[test]
fn code_awaiting_a_promise_nothing_settles_times_out() {
    let h = Harness::new();
    h.write("a.txt", "a");
    let started = std::time::Instant::now();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
const never = () => new Promise(() => {});
async function attempt(label: string, run: () => Promise<unknown>) {
  try {
    await run();
    return `${label}: settled`;
  } catch (error) {
    return (error as Error).message;
  }
}
export default async function main() {
  return [
    await attempt("function", () => step("Function", async () => { await never(); }, { timeout: 300 })),
    await attempt("callback", () => step("Callback", forEachFile("*.txt", async () => { await never(); }), { timeout: 300 })),
    await attempt("reducer", () => step("Reducer", forEachFile("*.txt", (file) => file.path, async () => { await never(); }, null), { timeout: 300 })),
  ];
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "step 'Function' failed: timed out after 300ms",
            "step 'Callback' failed: timed out after 300ms",
            "step 'Reducer' failed: timed out after 300ms",
        ])
    );
    assert!(started.elapsed() < std::time::Duration::from_secs(30));
    for step in &report.steps {
        assert_eq!(step.status, StepStatus::Failed, "{}", step.label);
    }
}

/// Stopping the run (Ctrl-C) stops a step awaiting a promise nothing
/// settles, which has no timeout; the run is paused.
#[test]
fn stopping_the_run_stops_code_awaiting_a_promise_nothing_settles() {
    let h = Harness::new();
    let stop = h.engine.stop_handle();
    let workflow = h.workflow(
        r#"
import { step } from "codemod/workflow";
export default async function main() {
  await step("Wait", async () => { await new Promise(() => {}); });
}
"#,
    );
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(500));
        stop.stop();
    });
    let started = std::time::Instant::now();
    let report = h.start_loaded(workflow, Value::Null, false);
    assert_eq!(report.ending, codemod_workflow::Ending::Paused);
    assert!(started.elapsed() < std::time::Duration::from_secs(30));
    assert_eq!(report.steps[0].status, StepStatus::Canceled);
}

/// `workflow cancel` from another process stops a `forEachFile` callback
/// awaiting a promise nothing settles; the run is canceled.
#[test]
fn canceling_the_run_stops_a_callback_awaiting_a_promise_nothing_settles() {
    let h = Harness::new();
    h.write("a.txt", "a");
    let store = std::sync::Arc::clone(&h.store);
    std::thread::spawn(move || {
        for _ in 0..500 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            if let Some(run) = store.list_runs(1).unwrap().into_iter().next() {
                std::thread::sleep(std::time::Duration::from_millis(500));
                codemod_workflow::cancel_run(store.as_ref(), &run.id).unwrap();
                return;
            }
        }
    });
    let started = std::time::Instant::now();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Wait", forEachFile("*.txt", async () => { await new Promise(() => {}); }));
}
"#,
        Value::Null,
    );
    assert_eq!(report.ending, codemod_workflow::Ending::Canceled);
    assert!(started.elapsed() < std::time::Duration::from_secs(30));
    assert_eq!(report.steps[0].status, StepStatus::Canceled);
}

// --------------------------------------------------- built-in modules ----

/// The build refuses what no isolate has (the network, workers, `process`,
/// ...), so a workflow fails before it runs, not when a callback imports
/// it; steps keep the modules their isolates have.
#[test]
fn the_build_refuses_builtin_modules_no_isolate_has() {
    let h = Harness::new();
    for (module, hint) in [
        ("node:https", "http(url, options)"),
        ("net", "http(url, options)"),
        ("node:timers/promises", "sleep(\"10s\")"),
        ("node:worker_threads", "shell(command)"),
        ("node:process", "node:crypto"),
        ("node:stream", "node:path"),
        ("node:sqlite", "node:os"),
    ] {
        let error = load_error(
            &h,
            &format!(
                "import {{ step }} from \"codemod/workflow\";\nimport * as m from \"{module}\";\nexport default async function main() {{\n  return step(\"Use\", () => typeof m);\n}}\n"
            ),
        );
        assert!(
            error.contains(&format!("'{module}' is not available to workflow code")),
            "{module}: {error}"
        );
        assert!(error.contains(hint), "{module}: {error}");
    }
    h.write("a.txt", "a");
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { createHash } from "node:crypto";
import { EOL } from "node:os";
export default async function main() {
  return step("Use", () => [createHash("sha256").update("a").digest("hex").length, typeof EOL]);
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!([64, "string"]));
}

// ── module-level helpers only steps call ─────────────────────────────────

/// The workflow file is the migration: steps first, then the module-level
/// functions they call, which may use modules only steps can.
#[test]
fn module_level_helpers_only_steps_call_may_use_step_only_modules() {
    let h = Harness::new();
    h.write("src/a.ts", "const foo = 1;\n");
    let report = h.start(
        r#"
import { parse } from "codemod/ast-grep";
import { replace } from "codemod/ast-edit";
import { createFile, files } from "codemod/files";
import { commitChanges, step } from "codemod/workflow";

export default async function main() {
  await step("rename", () => commitChanges(renameFoo("src/a.ts")));
}

const NEW_NAME = "bar";
function renameFoo(path: string) {
  const root = parse({ text: files.read(path), path }).root();
  return [replace(root.find("foo")!, NEW_NAME), noteFile()];
}
const noteFile = () => createFile("NOTE.md", "renamed\n");
"#,
        Value::Null,
    );
    output(&report).unwrap();
    assert_eq!(h.read("src/a.ts"), "const bar = 1;\n");
    assert_eq!(h.read("NOTE.md"), "renamed\n");
}

/// Helpers three levels deep, a class, a package import, and a
/// helper both a forEachFile callback and a function step use: all copied
/// into each isolate, none of them the body's.
#[test]
fn helpers_reached_through_other_helpers_and_classes_are_copied_into_each_isolate() {
    let h = Harness::new();
    h.write("a.ts", "a\n");
    h.write("b.ts", "b\n");
    h.bundle_file(
        "node_modules/@scope/model/package.json",
        r#"{ "name": "@scope/model", "type": "module", "main": "index.js" }"#,
    );
    h.bundle_file(
        "node_modules/@scope/model/index.js",
        "export const kind = (text) => \"model:\" + text.trim();\n",
    );
    let report = h.start(
        r#"
import { forEachFile, step } from "codemod/workflow";
import { files } from "codemod/files";
import { kind } from "@scope/model";

export default async function main() {
  const each = await step(forEachFile("*.ts", (file) => describe(file.path)));
  const one = await step(() => describe("b.ts"));
  return { each: each.outputs, one };
}

type Label = string;
const PREFIX = "file";
function describe(path: string): Label {
  return new Describer(PREFIX).run(path);
}
class Describer {
  prefix: string;
  constructor(prefix: string) { this.prefix = prefix; }
  run(path: string) { return this.prefix + " " + level2(path); }
}
function level2(path: string) { return level3(files.read(path)); }
const level3 = (text: string) => kind(text);
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({ "each": ["file model:a", "file model:b"], "one": "file model:b" })
    );
}
