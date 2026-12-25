//! Secrets a run knows stay out of what it records and reports: parameters
//! marked secret, credential-like environment variables, `http()` header
//! values and response cookies, an `agent()` step's `apiKey`. The workflow
//! still gets the real values, also when a resumed run replays its steps.
//!
//! Every value here is a made-up sentinel.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::{Arc, Mutex};

use codemod_workflow::events::CollectEvents;
use codemod_workflow::interaction::{Approval, Decision, Interaction, NonInteractive};
use codemod_workflow::{Engine, EngineError, LocalStore, ResumeOptions, RunStore, Services};
use common::{output, FixtureInteraction, Harness};
use serde_json::{json, Value};

const TOKEN: &str = "SENTINEL-param-token-0001";

#[test]
fn structured_report_secrets_do_not_change_stored_params_or_resume() {
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let input = json!({ "config": { "tokens": [TOKEN, "q7z"], "enabled": true } });
    let source = r#"
import { step, approval, forEachFile } from "codemod/workflow";
interface Params {
  /** @secret */
  config: { tokens: string[]; enabled: boolean };
}
export default async function main({ params }: { params: Params }) {
  await step("First write", forEachFile("*.ts", (file) => {
    file.write(file.text + "// " + params.config.tokens[0] + "\n");
  }));
  await step(approval("continue"));
  return params.config.enabled && params.config.tokens[0].length;
}
"#;
    h.write("a.ts", "const a = 1;\n");
    let report = h.start(source, input.clone());
    assert!(matches!(
        report.ending,
        codemod_workflow::Ending::AwaitingApproval(_)
    ));
    assert_eq!(
        report.redactor.report_text(TOKEN),
        "[redacted:param.config]"
    );
    assert_eq!(h.read("a.ts"), format!("const a = 1;\n// {TOKEN}\n"));
    let stored = store.get_run(&report.run.id).unwrap().unwrap();
    assert_eq!(
        stored.params,
        json!({ "config": "[redacted:param.config]" })
    );

    // A fresh engine accepts the original structured value and replays the
    // completed step without writing the file again. Leaf markers never
    // become values a resume tries to substitute back into a step.
    let resumed = Engine::new(
        Arc::clone(&store),
        Arc::new(CollectEvents::default()),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    )
    .resume_with(
        &report.run.id,
        ResumeOptions {
            params: input.as_object().unwrap().clone(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(output(&resumed).unwrap(), json!(TOKEN.len()));
    assert_eq!(h.read("a.ts"), format!("const a = 1;\n// {TOKEN}\n"));
    assert_eq!(
        resumed.redactor.report_text(TOKEN),
        "[redacted:param.config]"
    );
}

/// Everything a run left in its store directory, and every event it
/// reported (also what JSONL output and the journal are made of).
fn recorded(store_dir: &Path) -> String {
    let mut text = String::new();
    for entry in walk(store_dir) {
        text.push_str(&std::fs::read_to_string(entry).unwrap_or_default());
        text.push('\n');
    }
    text
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

fn reported(events: &CollectEvents) -> String {
    events
        .take()
        .iter()
        .map(|event| serde_json::to_string(event).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

const SECRET_PARAM_WORKFLOW: &str = r#"
import { step, shell, approval } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";

interface Params {
  /**
   * The registry token.
   * @secret
   */
  token: string;
  /** Not secret. */
  name: string;
}

export default async function main({ params }: WorkflowContext<Params>) {
  const first = await step("Use it", shell(`printf x >> count.txt; printf %s ${params.token}`));
  await step(approval("go on"));
  const second = await step("Use it again", shell(`printf %s ${params.token}`));
  return {
    name: params.name,
    first: first.stdout === params.token,
    second: second.stdout === params.token,
    token: params.token,
  };
}
"#;

/// Records what was asked, approving everything but manual approvals.
struct Recording(Arc<Mutex<Vec<String>>>);

impl Interaction for Recording {
    fn is_interactive(&self) -> bool {
        false
    }
    fn approve(&self, approval: &Approval) -> Decision {
        self.0
            .lock()
            .unwrap()
            .push(serde_json::to_string(approval).unwrap() + approval.prompt().as_str());
        FixtureInteraction.approve(approval)
    }
}

#[test]
fn a_secret_param_reaches_the_workflow_and_stays_out_of_records_events_and_questions() {
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let h = Harness::with(Arc::clone(&store), Arc::new(Recording(Arc::clone(&asked))));
    let report = h.start(
        SECRET_PARAM_WORKFLOW,
        json!({ "token": TOKEN, "name": "api" }),
    );
    assert!(
        matches!(report.ending, codemod_workflow::Ending::AwaitingApproval(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("count.txt"), "x", "the command ran with the token");

    let records = recorded(store_dir.path());
    let events = reported(&h.events);
    let questions = asked.lock().unwrap().join("\n");
    for (what, text) in [
        ("records", &records),
        ("events", &events),
        ("questions", &questions),
    ] {
        assert!(!text.contains(TOKEN), "{what} hold the token:\n{text}");
        assert!(text.contains("[redacted:param.token]"), "{what}:\n{text}");
    }
    // Other parameters are recorded as they were. The store writes run.json
    // pretty-printed, so check the parsed record rather than its text.
    assert!(events.contains("\"name\":\"api\""), "{events}");
    let stored = store.get_run(&report.run.id).unwrap().unwrap();
    assert_eq!(stored.params["name"], json!("api"));
    assert_eq!(report.run.params["name"], json!("api"));
    assert_eq!(stored.params["token"], json!("[redacted:param.token]"));
    assert_eq!(report.run.params["token"], json!("[redacted:param.token]"));

    // A resume needs the token again, and says how to give it.
    let approver = Engine::new(
        Arc::clone(&store),
        Arc::new(CollectEvents::default()),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    );
    let error = approver.resume(&report.run.id).unwrap_err();
    assert!(
        matches!(error, EngineError::MissingSecrets { .. }),
        "{error}"
    );
    assert!(error.to_string().contains("--param token="), "{error}");
    // Nothing changed: the run still waits.
    assert_eq!(
        store.get_run(&report.run.id).unwrap().unwrap().status,
        codemod_workflow::RunStatus::AwaitingApproval
    );
    // Another value for a parameter that is not secret is refused.
    let error = approver
        .resume_with(
            &report.run.id,
            ResumeOptions {
                params: json!({ "token": TOKEN, "name": "web" })
                    .as_object()
                    .cloned()
                    .unwrap(),
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(
        matches!(error, EngineError::NotSecretParams { .. }),
        "{error}"
    );

    // Given again, the run goes on: the finished step is replayed with its
    // result (not run again), the next one gets the token.
    let events = Arc::new(CollectEvents::default());
    let approver = Engine::new(
        Arc::clone(&store),
        events.clone(),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    );
    let resumed = approver
        .resume_with(
            &report.run.id,
            ResumeOptions {
                params: json!({ "token": TOKEN }).as_object().cloned().unwrap(),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        h.read("count.txt"),
        "x",
        "the finished step did not run again"
    );
    let out = output(&resumed).unwrap();
    assert_eq!(out["first"], json!(true), "replayed with the token: {out}");
    assert_eq!(out["second"], json!(true), "{out}");
    assert_eq!(out["name"], json!("api"));
    // The output, as reported, has the marker.
    assert_eq!(out["token"], json!("[redacted:param.token]"));
    let events = reported(&events);
    assert!(!events.contains(TOKEN), "{events}");
    assert!(events.contains("step_replayed"), "{events}");
    assert!(!recorded(store_dir.path()).contains(TOKEN));
}

#[test]
fn a_credential_like_variable_in_command_output_is_redacted_and_needed_to_resume() {
    const VAR: &str = "CODEMOD_TEST_REDACT_SHELL_TOKEN";
    const VALUE: &str = "SENTINEL-env-token-0002";
    std::env::set_var(VAR, VALUE);
    let source = format!(
        r#"
import {{ step, shell, approval }} from "codemod/workflow";
export default async function main() {{
  const printed = await step("Print", shell(`printf x >> count.txt; printf %s "${VAR}"`));
  await step(approval("go on"));
  return {{ printed: printed.stdout.length, plain: "kept" }};
}}
"#
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(&source, Value::Null);
    let records = recorded(store_dir.path());
    let events = reported(&h.events);
    for text in [&records, &events] {
        assert!(!text.contains(VALUE), "{text}");
        assert!(text.contains(&format!("[redacted:env.{VAR}]")), "{text}");
    }

    let approver = |events: Arc<CollectEvents>| {
        Engine::new(
            Arc::clone(&store),
            events,
            Arc::new(NonInteractive { approve_all: true }),
            Services::default(),
        )
    };
    // Without the variable, the finished step could not be replayed as it
    // was: the resume refuses, naming it.
    std::env::remove_var(VAR);
    let error = approver(Arc::default()).resume(&report.run.id).unwrap_err();
    assert!(error.to_string().contains(VAR), "{error}");
    std::env::set_var(VAR, VALUE);
    let events = Arc::new(CollectEvents::default());
    let resumed = approver(events.clone()).resume(&report.run.id).unwrap();
    std::env::remove_var(VAR);
    assert_eq!(h.read("count.txt"), "x", "not run again");
    assert_eq!(
        output(&resumed).unwrap(),
        json!({ "printed": VALUE.len(), "plain": "kept" }),
        "the replayed result has the value back"
    );
    assert!(!reported(&events).contains(VALUE));
}

/// A run's own text that looks like a marker, even one naming a source the
/// resumed run knows, is text: it is replayed as it was, never filled in,
/// and the finished step still matches its record.
#[test]
fn marker_shaped_text_a_run_produced_is_replayed_as_text() {
    const VAR: &str = "CODEMOD_TEST_REDACT_LITERAL_TOKEN";
    const VALUE: &str = "SENTINEL-env-literal-0007";
    std::env::set_var(VAR, VALUE);
    let literal = format!("[redacted:env.{VAR}] [redacted!x [redacted");
    let source = format!(
        r#"
import {{ step, shell, approval }} from "codemod/workflow";
export default async function main() {{
  const printed = await step("Print", shell(`printf x >> count.txt; printf %s '{literal}'`));
  await step(approval("go on"));
  return {{ printed: printed.stdout }};
}}
"#
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(&source, Value::Null);
    assert!(!recorded(store_dir.path()).contains(VALUE));
    let steps = store.load_steps(&report.run.id).unwrap();
    let print = steps.iter().find(|s| s.label == "Print").unwrap();
    let redactions = print.redactions.as_ref().expect("stored form");
    assert!(redactions.sources.is_empty(), "{redactions:?}");

    let events = Arc::new(CollectEvents::default());
    let resumed = Engine::new(
        Arc::clone(&store),
        events.clone(),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    )
    .resume(&report.run.id)
    .unwrap();
    std::env::remove_var(VAR);
    assert_eq!(
        h.read("count.txt"),
        "x",
        "the finished step did not run again"
    );
    assert_eq!(output(&resumed).unwrap(), json!({ "printed": literal }));
    assert!(!reported(&events).contains(VALUE));
}

/// A nested codemod's finished step is replayed from its record on resume:
/// a value the engine replaced comes back from where it came from, literal
/// text stays text, and nothing runs again.
#[test]
fn a_nested_codemods_replaced_value_and_literal_text_replay_as_recorded() {
    const VAR: &str = "CODEMOD_TEST_REDACT_NESTED_TOKEN";
    const VALUE: &str = "SENTINEL-env-nested-0008";
    std::env::set_var(VAR, VALUE);
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    h.bundle_file(
        "child/workflow.ts",
        &format!(
            r#"
import {{ step, shell }} from "codemod/workflow";
export default async function main() {{
  const printed = await step("Print", shell(`printf x >> count.txt; printf %s "${VAR}"`));
  return {{ len: printed.stdout.length, literal: "LIT [redacted:env.{VAR}] LIT" }};
}}
"#
        ),
    );
    let report = h.start(
        r#"
import { step, codemod, approval } from "codemod/workflow";
export default async function main() {
  const nested = await step("Nested", codemod("./child"));
  await step(approval("go on"));
  return { nested: JSON.stringify(nested) };
}
"#,
        Value::Null,
    );
    assert!(
        matches!(report.ending, codemod_workflow::Ending::AwaitingApproval(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("count.txt"), "x");
    assert!(!recorded(store_dir.path()).contains(VALUE));

    let resume = || {
        Engine::new(
            Arc::clone(&store),
            Arc::new(CollectEvents::default()),
            Arc::new(NonInteractive { approve_all: true }),
            Services::default(),
        )
        .resume(&report.run.id)
    };
    // Without the variable, nested steps could not replay as they were.
    std::env::remove_var(VAR);
    let error = resume().unwrap_err();
    assert!(error.to_string().contains(VAR), "{error}");
    std::env::set_var(VAR, VALUE);
    let resumed = resume().unwrap();
    std::env::remove_var(VAR);
    assert_eq!(h.read("count.txt"), "x", "nothing ran again");
    let text = output(&resumed).unwrap()["nested"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(text.contains(&format!("\"len\":{}", VALUE.len())), "{text}");
    assert!(
        text.contains(&format!("\"literal\":\"LIT [redacted:env.{VAR}] LIT\"")),
        "{text}"
    );
}

/// A nested codemod's own `@secret` parameter, given a value the parent
/// does not know as secret (here derived from its own secret), is never
/// written down: not in the first record of the step that runs it (its key
/// holds a fingerprint of the parameters), nor in the nested steps. A
/// resume asks only for the parent's secret, and the nested codemod's
/// finished step replays with its value.
#[test]
fn a_nested_codemods_secret_param_is_never_recorded_and_resumes_with_the_parents() {
    const SEED: &str = "SENTINEL-param-seed-0009";
    let derived: String = SEED.chars().rev().collect();
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    h.bundle_file(
        "child/workflow.ts",
        r#"
import { step, shell, approval } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";
interface Params {
  /** @secret */
  token: string;
}
export default async function main({ params }: WorkflowContext<Params>) {
  const printed = await step("Print", shell(`printf x >> count.txt; printf %s ${params.token}`));
  await step(approval("go on"));
  return { same: printed.stdout === params.token };
}
"#,
    );
    let report = h.start(
        r#"
import { step, codemod } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";
interface Params {
  /** @secret */
  seed: string;
}
export default async function main({ params }: WorkflowContext<Params>) {
  const token = params.seed.split("").reverse().join("");
  const nested = await step("Nested", codemod("./child", { params: { token } }));
  return { same: nested.output.same };
}
"#,
        json!({ "seed": SEED }),
    );
    assert!(
        matches!(report.ending, codemod_workflow::Ending::AwaitingApproval(_)),
        "{:?}",
        report.ending
    );
    assert_eq!(h.read("count.txt"), "x");
    // The raw run history, every line of every file.
    let records = recorded(store_dir.path());
    assert!(!records.contains(SEED), "{records}");
    assert!(!records.contains(&derived), "{records}");
    let steps =
        std::fs::read_to_string(store_dir.path().join(&report.run.id).join("steps.jsonl")).unwrap();
    let first = steps.lines().next().unwrap();
    assert!(
        first.contains("\"started\"") && first.contains("hmac-sha256:"),
        "{first}"
    );
    assert!(!reported(&h.events).contains(&derived));

    let resume = |params: Value| {
        Engine::new(
            Arc::clone(&store),
            Arc::new(CollectEvents::default()),
            Arc::new(NonInteractive { approve_all: true }),
            Services::default(),
        )
        .resume_with(
            &report.run.id,
            ResumeOptions {
                params: params.as_object().cloned().unwrap_or_default(),
                ..Default::default()
            },
        )
    };
    // Only the parent's secret is asked for, not the nested codemod's.
    let error = resume(json!({})).unwrap_err();
    assert!(
        error.to_string().contains("--param seed=") && !error.to_string().contains("token"),
        "{error}"
    );
    let resumed = resume(json!({ "seed": SEED })).unwrap();
    assert_eq!(
        h.read("count.txt"),
        "x",
        "the nested step did not run again"
    );
    assert_eq!(output(&resumed).unwrap(), json!({ "same": true }));
    let records = recorded(store_dir.path());
    assert!(!records.contains(SEED) && !records.contains(&derived));
}

/// Answers every request with the headers it got, and sets a cookie.
fn echo_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                head.push_str(&line);
            }
            let answer = json!({ "headers": head }).to_string();
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nSet-Cookie: session=SENTINEL-cookie-0003; HttpOnly\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                answer.len()
            );
        }
    });
    url
}

#[test]
fn http_header_values_and_response_cookies_stay_out_of_records() {
    const VAR: &str = "CODEMOD_TEST_REDACT_HTTP_HEADER";
    const VALUE: &str = "SENTINEL-env-header-0004";
    const LITERAL: &str = "Bearer SENTINEL-literal-0005";
    std::env::set_var(VAR, VALUE);
    let url = echo_server();
    let source = format!(
        r#"
import {{ step, http }} from "codemod/workflow";
export default async function main() {{
  const response = await step("Send", http("{url}/x", {{
    headers: {{ "x-upstream": {{ env: "{VAR}" }}, Authorization: "{LITERAL}", Accept: "application/json" }},
  }}));
  return {{
    echoed: response.json.headers.includes("{VALUE}"),
    literal: response.json.headers.includes("{LITERAL}"),
    cookie: response.headers["set-cookie"].includes("SENTINEL-cookie-0003"),
  }};
}}
"#
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(&source, Value::Null);
    std::env::remove_var(VAR);
    let records = recorded(store_dir.path());
    let events = reported(&h.events);
    for text in [&records, &events] {
        for secret in [VALUE, "SENTINEL-literal-0005", "SENTINEL-cookie-0003"] {
            assert!(!text.contains(secret), "{secret} in:\n{text}");
        }
    }
    // The workflow got all of them.
    assert_eq!(
        output(&report).unwrap(),
        json!({ "echoed": true, "literal": true, "cookie": true })
    );
    // Headers that carry no credential are kept as they were.
    assert!(records.contains("application/json"), "{records}");
}

#[test]
fn an_agent_api_key_is_not_part_of_the_step_key_or_any_record() {
    const KEY: &str = "SENTINEL-agent-key-0006";
    let source = format!(
        r#"
import {{ step }} from "codemod/workflow";
import {{ agent }} from "codemod/ai";
export default async function main() {{
  try {{
    await step("Ask", agent("Say hello", {{ agent: "no-such-agent", apiKey: "{KEY}" }}));
  }} catch {{}}
  return "done";
}}
"#
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(&source, Value::Null);
    let steps = store.load_steps(&report.run.id).unwrap();
    assert!(!steps.is_empty());
    // The orchestrator's placeholder, stored as the literal text it is.
    assert!(
        steps[0].key.contains("[redacted!:agent.apiKey]"),
        "{}",
        steps[0].key
    );
    for text in [recorded(store_dir.path()), reported(&h.events)] {
        assert!(!text.contains(KEY), "{text}");
    }
}

#[test]
fn a_run_without_secrets_records_what_it_did() {
    let h = Harness::new();
    let report = h.start(
        r#"
import { step, shell } from "codemod/workflow";
export default async function main({ params }) {
  return step("Echo", shell(`printf %s ${params.word}`));
}
"#,
        json!({ "word": "plain-word" }),
    );
    let out = output(&report).unwrap();
    assert_eq!(out["stdout"], json!("plain-word"));
    let events = reported(&h.events);
    assert!(events.contains("plain-word"), "{events}");
    assert!(!events.contains("[redacted:"), "{events}");
}

#[test]
fn a_secret_in_a_failing_steps_error_stays_out_of_the_run_record() {
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(
        r#"
import { step, shell } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";
interface Params {
  /** @secret */
  token: string;
}
export default async function main({ params }: WorkflowContext<Params>) {
  await step("Fail", shell(`echo ${params.token} >&2; exit 3`));
}
"#,
        json!({ "token": TOKEN }),
    );
    let codemod_workflow::Ending::Failed(error) = &report.ending else {
        panic!("{:?}", report.ending);
    };
    assert!(!error.contains(TOKEN), "{error}");
    assert!(error.contains("[redacted:param.token]"), "{error}");
    assert!(!recorded(store_dir.path()).contains(TOKEN));
    assert!(!reported(&h.events).contains(TOKEN));
}

/// A secret on several lines printed a line at a time: no line of it long
/// enough to search for reaches the step's log events (and so the journal
/// and `--format jsonl`), nor the records.
#[test]
fn a_secret_on_several_lines_stays_out_of_step_logs() {
    const KEY: &str = "-----BEGIN SENTINEL KEY-----\nU0VOVElORUwtbXVsdGktb25lLTAwMTA=\nU0VOVElORUwtbXVsdGktdHdvLTAwMTA=\n-----END SENTINEL KEY-----";
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(
        r#"
import { step, shell } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";
interface Params {
  /** @secret */
  key: string;
}
export default async function main({ params }: WorkflowContext<Params>) {
  const printed = await step("print", shell("printf '%s\n' \"$K\"", { env: { K: params.key } }));
  return { same: printed.stdout === params.key + "\n" };
}
"#,
        json!({ "key": KEY }),
    );
    assert_eq!(output(&report).unwrap(), json!({ "same": true }));
    let events = reported(&h.events);
    assert!(events.contains("step_log"), "{events}");
    let records = recorded(store_dir.path());
    for line in KEY.lines() {
        assert!(!events.contains(line), "{line} in:\n{events}");
        assert!(!records.contains(line), "{line} in:\n{records}");
    }
    assert!(events.contains("[redacted:param.key#2]"), "{events}");
}

/// An `http()` header read from a variable whose name says nothing, or
/// from a credential-named one holding a short value: a resume reads the
/// recorded variables again, and the finished step replays.
#[test]
fn a_header_from_any_variable_comes_back_on_resume() {
    const PLAIN: &str = "CODEMOD_TEST_REDACT_PLAIN_HDR";
    const PLAIN_VALUE: &str = "SENTINEL-plain-header-0011";
    const SHORT: &str = "CODEMOD_TEST_REDACT_SHORT_TOKEN";
    const SHORT_VALUE: &str = "ab12x";
    std::env::set_var(PLAIN, PLAIN_VALUE);
    std::env::set_var(SHORT, SHORT_VALUE);
    let url = echo_server();
    let source = format!(
        r#"
import {{ step, http, approval }} from "codemod/workflow";
export default async function main() {{
  const response = await step("Send", http("{url}/x", {{
    headers: {{ "x-plain": {{ env: "{PLAIN}" }}, "x-short": {{ env: "{SHORT}" }} }},
  }}));
  await step(approval("go on"));
  return {{
    plain: response.json.headers.includes("{PLAIN_VALUE}"),
    short: response.json.headers.includes("{SHORT_VALUE}"),
  }};
}}
"#
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(&source, Value::Null);
    assert!(
        matches!(report.ending, codemod_workflow::Ending::AwaitingApproval(_)),
        "{:?}",
        report.ending
    );
    let records = recorded(store_dir.path());
    assert!(!records.contains(PLAIN_VALUE) && !records.contains(SHORT_VALUE));
    let resume = || {
        Engine::new(
            Arc::clone(&store),
            Arc::new(CollectEvents::default()),
            Arc::new(NonInteractive { approve_all: true }),
            Services::default(),
        )
        .resume(&report.run.id)
    };
    // Unset, the resume names them.
    std::env::remove_var(PLAIN);
    let error = resume().unwrap_err();
    assert!(error.to_string().contains(PLAIN), "{error}");
    std::env::set_var(PLAIN, PLAIN_VALUE);
    let resumed = resume().unwrap();
    std::env::remove_var(PLAIN);
    std::env::remove_var(SHORT);
    assert_eq!(
        output(&resumed).unwrap(),
        json!({ "plain": true, "short": true }),
        "replayed with the values back"
    );
}

/// Text a run produced that looks like a marker is reported as it was, not
/// in the stored form (`[redacted!`).
#[test]
fn marker_shaped_text_is_reported_as_the_run_produced_it() {
    let h = Harness::new();
    let report = h.start(
        r#"
import { step, shell } from "codemod/workflow";
export default async function main() {
  const r = await step("print [redacted:x]", shell("printf '%s' '[redacted:param.zz] [redacted'"));
  return { out: r.stdout };
}
"#,
        Value::Null,
    );
    assert_eq!(report.steps[0].label, "print [redacted:x]");
    assert_eq!(
        report.steps[0].result.as_ref().unwrap()["stdout"],
        json!("[redacted:param.zz] [redacted")
    );
    let json = report.to_json();
    assert_eq!(json["steps"][0]["label"], json!("print [redacted:x]"));
    let events = reported(&h.events);
    assert!(!events.contains("[redacted!"), "{events}");
    assert!(events.contains("print [redacted:x]"), "{events}");
}

/// A short header value that is not kept (`x-api-key: "test"`) is not
/// searched for elsewhere: a later `npm test` keeps its key, and the run
/// resumes.
#[test]
fn a_short_value_that_is_not_kept_does_not_block_a_resume() {
    let url = echo_server();
    let source = format!(
        r#"
import {{ step, http, shell, approval }} from "codemod/workflow";
export default async function main() {{
  await step("Send", http("{url}/x", {{ headers: {{ "x-api-key": "test" }} }}));
  const ran = await step("Test", shell("printf x >> count.txt; echo npm test"));
  await step(approval("go on"));
  return ran.stdout.trim();
}}
"#
    );
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(&source, Value::Null);
    let resumed = Engine::new(
        Arc::clone(&store),
        Arc::new(CollectEvents::default()),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    )
    .resume(&report.run.id)
    .unwrap();
    assert_eq!(output(&resumed).unwrap(), json!("npm test"));
    assert_eq!(h.read("count.txt"), "x", "not run again");
}

/// A workflow that tags a parameter `@secret` where codemod cannot tell
/// which one does not start, rather than storing the value.
#[test]
fn a_secret_tag_that_cannot_be_told_stops_the_run_before_it_starts() {
    let h = Harness::new();
    let workflow = h.workflow(
        r#"
import type { WorkflowContext } from "codemod/workflow";
import type { Base } from "@acme/params";
interface Params extends Base {}
/** @secret */
export default async function main({ params }: WorkflowContext<Params>) {}
"#,
    );
    let Err(error) = h.engine.start(codemod_workflow::StartRequest {
        run_id: None,
        workflow,
        target: h.target.path().to_path_buf(),
        params: json!({ "token": TOKEN }),
        name: None,
        dry_run: false,
        test: None,
        check_uncommitted: false,
    }) else {
        panic!("the run started");
    };
    assert!(matches!(error, EngineError::UndetectedSecret(_)), "{error}");
    assert!(error.to_string().contains("@secret"), "{error}");
    assert!(h.store.list_runs(10).unwrap().is_empty(), "nothing stored");
}

const TWO_SECRETS_WORKFLOW: &str = r#"
import { step, shell, approval } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";

interface Params {
  /** @secret */
  a: string;
  /** @secret */
  b: string;
}

export default async function main({ params }: WorkflowContext<Params>) {
  await step("Use b", shell(`printf x >> count.txt; printf %s ${params.b}`));
  await step(approval("go on"));
  return {};
}
"#;

/// `a` and `b` start with one value, so the step that used `b` is recorded
/// with `a`'s marker.
#[test]
fn a_finished_step_is_not_run_again_when_a_secret_that_shared_its_value_changes() {
    const SAME: &str = "SENTINEL-shared-0001";
    let store_dir = tempfile::tempdir().unwrap();
    let store: Arc<dyn RunStore> = Arc::new(LocalStore::new(store_dir.path()));
    let h = Harness::with(Arc::clone(&store), Arc::new(FixtureInteraction));
    let report = h.start(TWO_SECRETS_WORKFLOW, json!({ "a": SAME, "b": SAME }));
    assert_eq!(h.read("count.txt"), "x");

    Engine::new(
        Arc::clone(&store),
        Arc::new(CollectEvents::default()),
        Arc::new(NonInteractive { approve_all: true }),
        Services::default(),
    )
    .resume_with(
        &report.run.id,
        ResumeOptions {
            params: json!({ "a": "SENTINEL-changed-0002", "b": SAME })
                .as_object()
                .cloned()
                .unwrap(),
            ..Default::default()
        },
    )
    .unwrap();

    assert_eq!(h.read("count.txt"), "x", "the finished step ran again");
}
