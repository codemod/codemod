//! Semantic answers describe the workspace as it was when the step started:
//! a step sees the edits of the steps before it, the same in a real run and
//! in a dry run, and never its own.

mod common;

use common::{output, Harness};
use serde_json::{json, Value};

fn harness() -> Harness {
    let h = Harness::new();
    h.write("src/lib.ts", "export function helper() {}\n");
    h.write("src/a.ts", "import { helper } from \"./lib\";\nhelper();\n");
    h
}

/// Step 1 adds a second call to `helper` in a.ts; step 2 asks for its callers.
const CALLERS_AFTER_AN_EDIT: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  await step("Add a call", forEachFile({ include: "src/a.ts" }, (file) => {
    file.write(file.text + "helper();\n");
  }));
  const found = await step("Callers", forEachFile({ include: "src/lib.ts" }, (file) => {
    const name = parse(file).root().find({ rule: { kind: "identifier", inside: { kind: "function_declaration" } } });
    return callGraph("typescript").callers.get(name)?.length ?? 0;
  }));
  return found.outputs;
}
"#;

/// Step 1 puts a line above the code in a.ts; step 2 asks a file-scope
/// question whose answer depends on byte offsets.
const DEFINITION_AFTER_AN_EDIT: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  await step("Add a header", forEachFile({ include: "src/b.ts" }, (file) => {
    file.write("// a header that moves every offset\n" + file.text);
  }));
  const found = await step("Definition", forEachFile({ include: "src/b.ts" }, (file) => {
    const use = parse(file).root().find({ rule: { pattern: "console.log($A)" } }).getMatch("A");
    return symbols("typescript").definition.get(use)?.[0]?.node.text() ?? null;
  }));
  return found.outputs;
}
"#;

#[test]
fn a_step_sees_the_previous_steps_edits() {
    let h = harness();
    assert_eq!(
        output(&h.start(CALLERS_AFTER_AN_EDIT, Value::Null)).unwrap(),
        json!([2])
    );
}

#[test]
fn a_dry_run_sees_the_previous_steps_edits() {
    let h = harness();
    assert_eq!(
        output(&h.dry_run(CALLERS_AFTER_AN_EDIT)).unwrap(),
        json!([2])
    );
}

#[test]
fn a_dry_run_file_scope_answer_uses_the_previous_steps_text() {
    let h = harness();
    h.write("src/b.ts", "const value = 1;\nconsole.log(value);\n");
    assert_eq!(
        output(&h.dry_run(DEFINITION_AFTER_AN_EDIT)).unwrap(),
        json!(["value"])
    );
}

/// Step 1 asks for a callee in lib.ts, step 2 rewrites lib.ts, step 3 asks
/// again: the answer comes from the new text, not step 1's parse of it.
#[test]
fn a_callee_in_a_file_an_earlier_step_rewrote_has_the_new_text() {
    let h = Harness::new();
    h.write("src/lib.ts", "export function helper() {}\n");
    h.write(
        "src/a.ts",
        "import { helper } from \"./lib\";\nexport function run() { helper(); }\n",
    );
    let workflow = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  const before = await step("Ask", forEachFile({ include: "src/a.ts" }, (file) => {
    const run = parse(file).root().find({ rule: { kind: "function_declaration" } });
    return callGraph("typescript").callees.get(run).map((edge) => edge.node.text());
  }));
  await step("Rewrite", forEachFile({ include: "src/lib.ts" }, (file) => {
    file.write("// moved down a line\nexport function helper() { return 2; }\n");
  }));
  const after = await step("Ask again", forEachFile({ include: "src/a.ts" }, (file) => {
    const run = parse(file).root().find({ rule: { kind: "function_declaration" } });
    return callGraph("typescript").callees.get(run).map((edge) => edge.node.text());
  }));
  return [...before.outputs, ...after.outputs];
}
"#;
    assert_eq!(
        output(&h.start(workflow, Value::Null)).unwrap(),
        json!([
            ["function helper() {}"],
            ["function helper() { return 2; }"]
        ])
    );
}

#[test]
fn a_node_from_text_this_step_produced_throws() {
    let h = harness();
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph } from "codemod/semantic";
export default async function main() {
  const found = await step(forEachFile({ include: "src/lib.ts" }, (file) => {
    const edited = parse({ path: file.path, text: "// moved\n" + file.text, language: "typescript" });
    try {
      callGraph("typescript").callers.get(edited.root().find({ rule: { kind: "identifier", inside: { kind: "function_declaration" } } }));
      return "answered";
    } catch (error) {
      return String(error.message ?? error);
    }
  }));
  return found.outputs;
}
"#,
        Value::Null,
    );
    let message = output(&report).unwrap()[0].as_str().unwrap().to_string();
    assert!(
        message.contains("changed in this step"),
        "unexpected answer: {message}"
    );
}

/// Step 1 changes a declared type; step 2 asks the checker for it. In a dry
/// run step 1's edit is only in memory, so the checker has to get it from
/// the run, not the disk. Needs a checker (`CODEMOD_TS_API`, set in CI).
#[test]
fn types_see_the_previous_steps_edits_in_a_dry_run() {
    if !std::env::var("CODEMOD_TS_API").is_ok_and(|v| !v.is_empty() && v != "off") {
        return;
    }
    let h = harness();
    h.write(
        "src/c.ts",
        "const value: number = 1;\nconsole.log(value);\n",
    );
    let workflow = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { types } from "codemod/semantic";
export default async function main() {
  await step("Retype", forEachFile({ include: "src/c.ts" }, (file) => {
    file.write(file.text.replace("const value: number = 1;", "const value: string = \"1\";"));
  }));
  const found = await step("Type", forEachFile({ include: "src/c.ts" }, (file) => {
    const value = parse(file).root().find({ rule: { pattern: "console.log($A)" } }).getMatch("A");
    return types("typescript").typeOf.get(value) ?? null;
  }));
  return found.outputs;
}
"#;
    assert_eq!(
        output(&h.start(workflow, Value::Null)).unwrap(),
        json!(["string"])
    );
    let h = harness();
    h.write(
        "src/c.ts",
        "const value: number = 1;\nconsole.log(value);\n",
    );
    assert_eq!(output(&h.dry_run(workflow)).unwrap(), json!(["string"]));
}

/// A chain of React-style callers: api.ts <- hooks.ts <- LogsPage.tsx /
/// ChatPanel.tsx <- ChatPage.tsx.
fn caller_chain() -> Harness {
    let h = Harness::new();
    h.write(
        "src/api.ts",
        "export async function fetchConversations() {\n  return [{ title: \"a\" }];\n}\n",
    );
    h.write(
        "src/hooks.ts",
        "import { fetchConversations } from \"./api\";\nexport function useConversations() {\n  const title = \"t\";\n  return fetchConversations();\n}\nexport function useConversationDetail(id: string) {\n  const title = id;\n  return fetchConversations();\n}\n",
    );
    h.write(
        "src/LogsPage.tsx",
        "import { useConversations } from \"./hooks\";\nexport function LogsPage() {\n  const title = \"logs\";\n  const items = useConversations();\n  return <div title={title}>{String(items)}</div>;\n}\n",
    );
    h.write(
        "src/ChatPanel.tsx",
        "import { useConversations } from \"./hooks\";\nexport function ChatPanel() {\n  const title = \"chat\";\n  const items = useConversations();\n  return <div title={title}>{String(items)}</div>;\n}\n",
    );
    h.write(
        "src/ChatPage.tsx",
        "import { ChatPanel } from \"./ChatPanel\";\nexport function ChatPage() {\n  return <ChatPanel />;\n}\n",
    );
    h
}

/// Step 1 renames `title` in every file of the chain (the offsets after it
/// move); step 2 crawls fetchConversations' callers four deep.
const CRAWL_CALLERS_AFTER_AN_EDIT: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callGraph, crawl } from "codemod/semantic";
export default async function main() {
  await step("Rename", forEachFile({ include: ["src/**/*.ts", "src/**/*.tsx"] }, (file) => {
    if (file.text.includes("title")) file.write(file.text.replaceAll("title", "conversationTitle"));
  }));
  const found = await step("Callers", forEachFile({ include: ["src/**/*.ts", "src/**/*.tsx"] }, async (file) => {
    if (!file.path.endsWith("api.ts")) return null;
    const fn = parse(file).root().find({ rule: { kind: "function_declaration" } });
    const reached = await crawl(callGraph("typescript").callers, [fn], { maxDepth: 4 });
    return [...reached.keys()].map((node) => node.field("name")?.text() ?? node.kind()).sort();
  }));
  if (found.failures.length) throw new Error(found.failures[0].error);
  return found.outputs.filter(Boolean);
}
"#;

const CHAIN: [&str; 6] = [
    "ChatPage",
    "ChatPanel",
    "LogsPage",
    "fetchConversations",
    "useConversationDetail",
    "useConversations",
];

#[test]
fn a_crawl_of_callers_after_an_edit_is_the_same_in_a_real_and_a_dry_run() {
    for workflow in crawl_workflows(CRAWL_CALLERS_AFTER_AN_EDIT.to_string()) {
        let real = output(&caller_chain().start(&workflow, Value::Null));
        let dry = output(&caller_chain().dry_run(&workflow));
        assert_eq!(real.unwrap(), json!([CHAIN]), "real run of {workflow}");
        assert_eq!(dry.unwrap(), json!([CHAIN]), "dry run of {workflow}");
    }
}

/// The crawl step over every file (each one handed to the index up front),
/// and over api.ts alone (the others read when the crawl reaches them).
fn crawl_workflows(workflow: String) -> [String; 2] {
    let alone = workflow.replacen(
        r#"forEachFile({ include: ["src/**/*.ts", "src/**/*.tsx"] }, async"#,
        r#"forEachFile({ include: "src/api.ts" }, async"#,
        1,
    );
    assert_ne!(alone, workflow);
    [workflow, alone]
}

/// The same with the checker on (importing `types` turns it on). Needs a
/// checker (`CODEMOD_TS_API`, set in CI).
#[test]
fn a_crawl_of_callers_with_types_after_an_edit_is_the_same_in_a_real_and_a_dry_run() {
    if !std::env::var("CODEMOD_TS_API").is_ok_and(|v| !v.is_empty() && v != "off") {
        return;
    }
    let workflow = CRAWL_CALLERS_AFTER_AN_EDIT
        .replace("{ callGraph, crawl }", "{ callGraph, crawl, types }")
        .replace("if (!file.path", "void types;\n    if (!file.path");
    for workflow in crawl_workflows(workflow) {
        let real = output(&caller_chain().start(&workflow, Value::Null));
        let dry = output(&caller_chain().dry_run(&workflow));
        assert_eq!(real.unwrap(), json!([CHAIN]), "real run of {workflow}");
        assert_eq!(dry.unwrap(), json!([CHAIN]), "dry run of {workflow}");
    }
}
