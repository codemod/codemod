//! `ask` of `codemod/ai`: typed questions about files, answered by a fake
//! decision model.

mod common;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use codemod_workflow::assess::{
    DecisionAnswer, DecisionModel, DecisionQuestion, DecisionRequest, DecisionResponse, TokenUsage,
};
use codemod_workflow::interaction::NonInteractive;
use codemod_workflow::{MemoryStore, Services, StepStatus};
use common::{output, Harness};
use serde_json::{json, Value};

type Respond = dyn Fn(&DecisionRequest) -> BTreeMap<String, DecisionAnswer> + Send + Sync;

/// Answers with `respond`, and keeps every request.
struct Fake {
    requests: Mutex<Vec<DecisionRequest>>,
    respond: Box<Respond>,
}

impl Fake {
    fn new(
        respond: impl Fn(&DecisionRequest) -> BTreeMap<String, DecisionAnswer> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            respond: Box::new(respond),
        })
    }

    fn requests(&self) -> Vec<DecisionRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl DecisionModel for Fake {
    fn decide(
        &self,
        request: &DecisionRequest,
        _: &AtomicBool,
    ) -> Result<DecisionResponse, String> {
        self.requests.lock().unwrap().push(request.clone());
        Ok(DecisionResponse {
            provider: "fake".into(),
            model: "fake-1".into(),
            answers: (self.respond)(request),
            usage: TokenUsage {
                input_tokens: 100,
                output_tokens: 2,
            },
        })
    }
}

/// Answers every question the same way: yes, the first option, the middle level.
fn plain(request: &DecisionRequest) -> BTreeMap<String, DecisionAnswer> {
    request
        .questions
        .iter()
        .map(|(id, question)| {
            let answer = match question {
                DecisionQuestion::YesNo { instructions, .. } => DecisionAnswer::YesNo {
                    probability: if instructions.contains("fs") {
                        0.1
                    } else {
                        0.9
                    },
                },
                DecisionQuestion::Choice { options, .. } => DecisionAnswer::Choice {
                    choice: options[0].0.clone(),
                    probabilities: options
                        .iter()
                        .enumerate()
                        .map(|(i, (name, _))| {
                            (
                                name.clone(),
                                if i == 0 {
                                    0.8
                                } else {
                                    0.2 / (options.len() - 1) as f64
                                },
                            )
                        })
                        .collect(),
                    confidence: 0.7,
                },
                DecisionQuestion::Score { levels, .. } => DecisionAnswer::Score {
                    score: 1.0,
                    probabilities: (0..levels.len())
                        .map(|l| (l, if l == 1 { 1.0 } else { 0.0 }))
                        .collect(),
                    confidence: 0.9,
                },
            };
            (id.clone(), answer)
        })
        .collect()
}

fn harness(model: Arc<Fake>) -> Harness {
    Harness::with_services(
        Arc::new(MemoryStore::default()),
        Arc::new(NonInteractive { approve_all: false }),
        Services {
            decision: Some(model),
            ..Services::default()
        },
    )
}

fn copy_dir(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            std::fs::create_dir_all(&target).unwrap();
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

const REEXPORTS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../codemod-sandbox/tests/integration/semantic/fixtures/typescript/reexport_definition"
);

const CLASSIFY: &str = r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo, choice, number, list } from "codemod/ai";
export default async function main() {
  return step("Classify", forEachFile("packages/web/src/*.ts", async (file) => {
    const { answers, details, context, model } = await ask(file, {
      questions: {
        handlesErrors: yesNo("Does this file handle the errors its calls can throw?"),
        smell: choice("Which error-handling smell fits best?", { swallowed: "Errors are caught and dropped", none: null }),
        risk: number("How risky is rewriting it?", { min: 1, max: 3 }),
        uses: list("Which of these does it use?", ["dates", "fs"]),
      },
    });
    return { path: file.path, answers, likeliest: details.risk.likeliest, context, model };
  }));
}
"#;

#[test]
fn a_callback_gets_typed_answers_about_its_file_and_the_files_it_imports() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    copy_dir(Path::new(REEXPORTS), h.target.path());
    let report = h.start(CLASSIFY, Value::Null);
    let result = output(&report).unwrap();
    assert_eq!(
        result["outputs"][0],
        json!({
            "path": "packages/web/src/app.ts",
            "answers": { "handlesErrors": true, "smell": "swallowed", "risk": 2, "uses": ["dates"] },
            "likeliest": 2,
            // The definitions behind the barrel, not the barrel.
            "context": [
                "packages/web/src/app.ts",
                "packages/shared/src/dates.ts",
                "packages/shared/src/deep.ts",
                "packages/shared/src/inner.ts",
            ],
            "model": "fake-1",
        })
    );
    assert_eq!(
        result["assessed"],
        json!({ "assessments": 1, "calls": 1, "inputTokens": 100, "outputTokens": 2 })
    );

    let requests = fake.requests();
    assert_eq!(requests.len(), 1);
    let state = &requests[0].state;
    assert!(
        state.contains("The file being assessed is packages/web/src/app.ts"),
        "{state}"
    );
    assert!(
        state.contains("----- packages/shared/src/dates.ts (defines toMoment, viaImport) -----"),
        "{state}"
    );
    assert!(state.contains("export function deepFn()"), "{state}");
    assert!(
        !state.contains("----- packages/shared/src/index.ts"),
        "{state}"
    );
    let ids: Vec<&str> = requests[0]
        .questions
        .iter()
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "handlesErrors",
            "smell",
            "risk",
            "__codemod_list_3_0",
            "__codemod_list_3_1"
        ]
    );
    assert!(h.events.take().iter().any(|e| format!("{e:?}")
        .contains("assess: 1 answer, 1 model call, 100 input and 2 output tokens")));
}

#[test]
fn dependents_and_extra_files_are_shown_when_asked_for() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    copy_dir(Path::new(REEXPORTS), h.target.path());
    let report = h.start(
        r#"
import { step } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  return step("Ask", async () => {
    const { context } = await ask("packages/shared/src/deep.ts", {
      questions: { used: yesNo("Is deepFn used?") },
      context: { imports: false, dependents: true, extra: ["tsconfig.json"] },
    });
    return context;
  });
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!([
            "packages/shared/src/deep.ts",
            "packages/shared/src/mid.ts",
            "packages/web/src/app.ts",
            "tsconfig.json",
        ])
    );
    let state = &fake.requests()[0].state;
    assert!(
        state.contains("## Files that import packages/shared/src/deep.ts"),
        "{state}"
    );
    assert!(state.contains("## Other files"), "{state}");
}

#[test]
fn the_model_may_ask_for_more_files_a_bounded_number_of_times() {
    // Always asks for the first file it may see.
    let fake = Fake::new(|request| {
        let mut answers = plain(request);
        if let Some((_, DecisionQuestion::Choice { options, .. })) = request
            .questions
            .iter()
            .find(|(id, _)| id == "__codemod_more_context")
        {
            answers.insert(
                "__codemod_more_context".into(),
                DecisionAnswer::Choice {
                    choice: options[1].0.clone(),
                    probabilities: BTreeMap::new(),
                    confidence: 0.9,
                },
            );
        }
        answers
    });
    let h = harness(Arc::clone(&fake));
    copy_dir(Path::new(REEXPORTS), h.target.path());
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  return step(forEachFile("packages/shared/src/dates.ts", async (file) => {
    const { context, usage } = await ask(file, {
      questions: { pure: yesNo("Are these functions pure?") },
      context: { imports: false },
      allowMoreContext: 2,
    });
    return { context, usage };
  }));
}
"#,
        Value::Null,
    );
    let result = output(&report).unwrap();
    // Two rounds of asking, then the answer: three calls.
    assert_eq!(
        result["outputs"][0],
        json!({
            "context": [
                "packages/shared/src/dates.ts",
                "packages/shared/src/index.ts",
                "packages/shared/src/local.ts",
            ],
            "usage": { "calls": 3, "inputTokens": 300, "outputTokens": 6 },
        })
    );
    let requests = fake.requests();
    assert_eq!(requests.len(), 3);
    let has_more = |r: &DecisionRequest| {
        r.questions
            .iter()
            .any(|(id, _)| id == "__codemod_more_context")
    };
    assert!(has_more(&requests[0]) && has_more(&requests[1]));
    assert!(!has_more(&requests[2]), "the last call may not ask again");
    assert!(requests[2].state.contains("## Files asked for"));
    assert_eq!(result["assessed"]["calls"], json!(3));
}

#[test]
fn a_resumed_run_does_not_ask_again_for_a_finished_step() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    h.write("a.ts", "export const a = 1;\n");
    let workflow = |last: &str| {
        format!(
            r#"
import {{ step, forEachFile }} from "codemod/workflow";
import {{ ask, yesNo }} from "codemod/ai";
export default async function main() {{
  const found = await step("Ask", forEachFile("*.ts", async (file) => {{
    const {{ answers }} = await ask(file, {{ questions: {{ ok: yesNo("Is it fine?") }} }});
    return answers.ok;
  }}));
  await step("Then", () => {{ {last} }});
  return found.outputs;
}}
"#
        )
    };
    let report = h.start(&workflow("throw new Error('not yet');"), Value::Null);
    assert!(output(&report).unwrap_err().contains("not yet"));
    assert_eq!(fake.requests().len(), 1);
    let resumed = h.resume(&report, Some(&workflow("return 1;")));
    assert_eq!(output(&resumed).unwrap(), json!([true]));
    assert_eq!(fake.requests().len(), 1, "the finished step was replayed");
}

#[test]
fn a_dry_run_still_asks() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    h.write("a.ts", "export const a = 1;\n");
    let report = h.dry_run(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  return step(forEachFile("*.ts", async (file) => {
    const { answers } = await ask(file, { questions: { ok: yesNo("Is it fine?") } });
    if (answers.ok) file.write("changed");
  }));
}
"#,
    );
    output(&report).unwrap();
    assert_eq!(fake.requests().len(), 1);
    assert_eq!(h.read("a.ts"), "export const a = 1;\n");
}

#[test]
fn ask_rejects_in_the_body_and_without_a_decision_model() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    h.write("a.ts", "x");
    // The question builders are data: the body may use them.
    let report = h.start(
        r#"
import { ask, yesNo } from "codemod/ai";
const QUESTIONS = { ok: yesNo("Is it fine?") };
export default async function main() {
  try {
    await ask("a.ts", { questions: QUESTIONS });
    return "asked";
  } catch (error) {
    return String(error);
  }
}
"#,
        Value::Null,
    );
    let message = output(&report).unwrap();
    assert!(
        message
            .as_str()
            .unwrap()
            .contains("works inside a forEachFile callback or a function step"),
        "{message}"
    );
    assert!(fake.requests().is_empty());

    let h = Harness::new();
    h.write("a.ts", "x");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  return step(forEachFile("*.ts", (file) => ask(file, { questions: { ok: yesNo("Is it fine?") } })));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("ask() needs a decision model"), "{error}");
}

/// A nested codemod may ask though its parent does not: it shares the run's
/// decision model, and its calls name its own package's `decision_model`.
#[test]
fn a_nested_codemod_asks_with_its_own_packages_decision_model() {
    use codemod_workflow::assess::ModelPreference;

    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    h.write("a.ts", "export const a = 1;\n");
    h.bundle_file(
        "child/codemod.yaml",
        "name: child\ndecision_model:\n  provider: openai\n  model: gpt-child\n",
    );
    h.bundle_file(
        "child/workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  const asked = await step(forEachFile("*.ts", async (file) => {
    const { answers } = await ask(file, { questions: { ok: yesNo("Is it fine?") } });
    return answers.ok;
  }));
  return asked.outputs;
}
"#,
    );
    let report = h.start(
        r#"
import { step, codemod } from "codemod/workflow";
export default async function main() {
  return step(codemod("./child"));
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap(), json!({ "output": [true] }));
    let requests = fake.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].workflow,
        Some(ModelPreference {
            provider: Some("openai".into()),
            model: Some("gpt-child".into()),
        })
    );

    // The run's own calls are set up with the run: they name nothing.
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  return step(forEachFile("*.ts", (file) => ask(file, { questions: { ok: yesNo("Is it fine?") } })));
}
"#,
        Value::Null,
    );
    output(&report).unwrap();
    assert_eq!(fake.requests()[1].workflow, None);
}

#[test]
fn bad_questions_fail_the_file_with_the_reason() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    h.write("a.ts", "x");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { ask, number } from "codemod/ai";
export default async function main() {
  return step(forEachFile("*.ts", (file) => ask(file, { questions: { n: number("How many?", { min: 0, max: 20 }) } })));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(
        error.contains("question 'n': a number's range must have 2 to 10 whole numbers"),
        "{error}"
    );
    assert_eq!(report.steps[0].status, StepStatus::Failed);
    assert!(fake.requests().is_empty());
}

/// Whether the workflow `source`, with these local files beside it, may call
/// `ask` (the CLI then checks it may send files, and has a key).
fn asks(source: &str, files: &[(&str, &str)]) -> bool {
    let h = Harness::new();
    for (path, text) in files {
        h.bundle_file(path, text);
    }
    let workflow = h.bundle.path().join("workflow.ts");
    std::fs::write(&workflow, source).unwrap();
    codemod_workflow::uses_ask(&workflow)
}

#[test]
fn a_workflow_uses_ask_when_it_or_a_local_file_it_imports_may_call_it() {
    const MAIN: &str = "export default async function main() {}\n";
    let with = |imports: &str| format!("{imports}\n{MAIN}");
    // Directly, renamed, in the older spelling, and re-exported by a helper.
    assert!(asks(&with("import { ask } from \"codemod/ai\";"), &[]));
    assert!(asks(
        &with("import { ask as decide } from \"codemod:ai\";"),
        &[]
    ));
    assert!(asks(
        &with("import { decide } from \"./lib/ask.ts\";"),
        &[(
            "lib/ask.ts",
            "export { ask as decide } from \"codemod/ai\";\n"
        )]
    ));
    // A local helper that calls it, two imports away.
    assert!(asks(
        &with("import { classify } from \"./lib/classify.ts\";"),
        &[
            (
                "lib/classify.ts",
                "export { classify } from \"./inner.ts\";\n"
            ),
            (
                "lib/inner.ts",
                "import { ask, yesNo } from \"codemod/ai\";\nexport const classify = (f: string) => ask(f, { questions: { ok: yesNo(\"ok?\") } });\n"
            ),
        ]
    ));
    // A namespace used for ask, or passed on: it may ask.
    assert!(asks(
        &with("import * as ai from \"codemod/ai\";\nconst q = ai.ask;"),
        &[]
    ));
    assert!(asks(
        &with("import * as ai from \"codemod/ai\";\nconst q = ai[\"ask\"];"),
        &[]
    ));
    assert!(asks(
        &with("import * as ai from \"codemod/ai\";\nconsole.log(ai);"),
        &[]
    ));
    // What this does not follow counts.
    assert!(asks(&with("export * from \"codemod/ai\";"), &[]));
    assert!(asks(&with("const ai = await import(\"codemod/ai\");"), &[]));
    // The module ask replaced counts (and fails the build).
    assert!(asks(
        &with("import { yesNo } from \"codemod/assess\";"),
        &[]
    ));

    // agent, and the question builders alone, send no files.
    assert!(!asks(&with("import { agent } from \"codemod/ai\";"), &[]));
    assert!(!asks(
        &with("import { agent, yesNo, choice, number, list } from \"codemod/ai\";\nconst q = { ok: yesNo(\"ok?\") };"),
        &[]
    ));
    assert!(!asks(
        &with("import * as ai from \"codemod/ai\";\nconst a = ai.agent(\"x\");\nconst q = ai.yesNo(\"ok?\");"),
        &[]
    ));
    assert!(!asks(
        &with("import { questions } from \"./lib/questions.ts\";"),
        &[(
            "lib/questions.ts",
            "export { yesNo, choice } from \"codemod/ai\";\nexport const questions = 1;\n"
        )]
    ));
    // Types only.
    assert!(!asks(
        &with("import type { AskOptions } from \"codemod/ai\";\nimport { type ask as A } from \"codemod/ai\";"),
        &[]
    ));
    assert!(!asks(
        &with("import { x } from \"./lib/plain.ts\";"),
        &[("lib/plain.ts", "export const x = 1;\n")]
    ));
}

/// The CLI gives a run that does not ask no decision model: an `ask()` that
/// the check missed fails instead of sending anything.
#[test]
fn ask_without_the_check_fails_closed() {
    let h = Harness::new();
    h.write("a.ts", "x");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import * as ai from "codemod/ai";
const pick = (m: typeof ai) => m.ask;
export default async function main() {
  return step(forEachFile("*.ts", (file) => pick(ai)(file, { questions: { ok: ai.yesNo("Is it fine?") } })));
}
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(error.contains("ask() needs a decision model"), "{error}");
}

#[test]
fn agent_and_the_question_builders_work_in_the_body_and_ask_in_callbacks() {
    let fake = Fake::new(plain);
    let h = harness(Arc::clone(&fake));
    h.write("a.ts", "x");
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
import { agent, ask, yesNo } from "codemod/ai";
const QUESTIONS = { ok: yesNo("Is it fine?") };
export default async function main() {
  const task = agent("Fix it", { agent: "codex" });
  const found = await step("Ask", forEachFile("*.ts", async (file) => {
    let inCallback = "";
    try { agent("nope"); } catch (error) { inCallback = String(error); }
    const { answers } = await ask(file, { questions: QUESTIONS });
    return { ok: answers.ok, inCallback };
  }));
  return { kind: typeof task, outputs: found.outputs };
}
"#,
        Value::Null,
    );
    let result = output(&report).unwrap();
    assert_eq!(result["kind"], json!("object"));
    assert_eq!(result["outputs"][0]["ok"], json!(true));
    assert!(
        result["outputs"][0]["inCallback"]
            .as_str()
            .unwrap()
            .contains("agent() can only be called in the workflow body"),
        "{result}"
    );
    assert_eq!(fake.requests().len(), 1);
}

#[test]
fn inspect_sees_agent_steps_of_codemod_ai() {
    let inspection = codemod_workflow::inspect(
        "workflow.ts",
        r#"
import { step } from "codemod/workflow";
import { agent as handOff, yesNo } from "codemod/ai";
export default async function main() {
  yesNo("ok?");
  await step("Fix", handOff("Fix the tests"));
}
"#,
    )
    .unwrap();
    assert!(inspection.calls("agent"), "{inspection:?}");
    assert!(!inspection.calls("yesNo"), "{inspection:?}");
    assert_eq!(inspection.steps[0].kind.as_deref(), Some("agent"));
}

#[test]
fn the_old_names_fail_the_build_with_where_they_went() {
    let h = Harness::new();
    let error = h.build_error(
        "import { assess } from \"codemod/assess\";\nexport default async function main() {}\n",
    );
    assert!(
        error.contains("'codemod/assess' moved to \"codemod/ai\", where assess is called ask"),
        "{error}"
    );
    let error = h.build_error(
        "import { assess } from \"codemod/ai\";\nexport default async function main() {}\n",
    );
    assert!(error.contains("'assess' is called ask"), "{error}");
    let error = h.build_error(
        "import { step, agent } from \"codemod/workflow\";\nexport default async function main() {}\n",
    );
    assert!(
        error.contains("'agent' moved to \"codemod/ai\": import { agent } from \"codemod/ai\""),
        "{error}"
    );
    let error = h.build_error(
        "import { installSkill } from \"codemod/workflow\";\nexport default async function main() {}\n",
    );
    assert!(
        error.contains("'installSkill' was removed from workflow.ts"),
        "{error}"
    );
    // In a file the body imports, too.
    h.bundle_file("lib/q.ts", "export { yesNo } from \"codemod/assess\";\n");
    let error = h.build_error(
        "import { yesNo } from \"./lib/q.ts\";\nconst q = yesNo(\"ok?\");\nexport default async function main() {}\n",
    );
    assert!(error.contains("moved to \"codemod/ai\""), "{error}");
}
