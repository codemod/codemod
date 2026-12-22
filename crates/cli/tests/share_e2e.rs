//! `--share` uploads what a real (not dry) run changed.

use std::convert::Infallible;
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Response, Server, StatusCode};
use serde_json::{json, Value};

/// A credential-like environment variable's value, in every run.
const ENV_SECRET: &str = "fixture_env_value_13579";

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn run(root: &Path, registry: &str, args: &[&str]) -> Output {
    run_with_env(root, registry, args, [])
}

fn run_with_env<const N: usize>(
    root: &Path,
    registry: &str,
    args: &[&str],
    env: [(&str, &str); N],
) -> Output {
    Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args(args)
        .current_dir(root)
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .env("DO_NOT_TRACK", "1")
        .env("CODEMOD_REGISTRY_URL", registry)
        .env("CODEMOD_RUN_STORE_DIR", root.join("runs"))
        .env("HOME", root.join("home"))
        .env("USERPROFILE", root.join("home"))
        .env("XDG_CONFIG_HOME", root.join("home"))
        .env("APPDATA", root.join("home"))
        .env("FIXTURE_API_TOKEN", ENV_SECRET)
        .env("NO_PROXY", "127.0.0.1")
        .env_remove("CODEMOD_AUTH_TOKEN")
        .env_remove("CODEMOD_V1")
        .env_remove("RUST_LOG")
        .envs(env)
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[tokio::test]
async fn share_uploads_the_changes_of_a_real_run() {
    let uploads: Arc<Mutex<Vec<Value>>> = Arc::default();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let registry = format!("http://{}", listener.local_addr().unwrap());
    let server_uploads = uploads.clone();
    let registry_server = Server::from_tcp(listener)
        .unwrap()
        .serve(make_service_fn(move |_| {
            let uploads = server_uploads.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |request| {
                    let uploads = uploads.clone();
                    async move {
                        let authorized = request
                            .headers()
                            .get("authorization")
                            .is_some_and(|header| header == "Bearer fixture-secret");
                        let method = request.method().as_str().to_string();
                        let path = request.uri().path().to_string();
                        let body = match (method.as_str(), path.as_str(), authorized) {
                            ("GET", "/api/auth/oauth2/userinfo", true) => json!({
                                "id": "fixture-user",
                                "username": "fixture",
                                "email": "fixture@example.invalid",
                            }),
                            ("POST", "/api/v1/reports", true) => {
                                let bytes = hyper::body::to_bytes(request.into_body())
                                    .await
                                    .unwrap();
                                let mut uploads = uploads.lock().unwrap();
                                uploads.push(serde_json::from_slice(&bytes).unwrap());
                                json!({ "url": format!("{}/reports/r{}", "http://share", uploads.len()) })
                            }
                            ("GET", "/credential", _) => {
                                return Ok(Response::builder()
                                    .header("set-cookie", "sid=fixture_late_cookie_24680")
                                    .body(Body::from("ok"))
                                    .unwrap());
                            }
                            _ => {
                                return Ok::<_, Infallible>(
                                    Response::builder()
                                        .status(StatusCode::NOT_FOUND)
                                        .body(Body::empty())
                                        .unwrap(),
                                )
                            }
                        };
                        Ok(Response::new(Body::from(body.to_string())))
                    }
                }))
            }
        }));
    let server = tokio::spawn(registry_server);

    let reg = registry.clone();
    let uploads_seen = uploads.clone();
    tokio::task::spawn_blocking(move || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("home")).unwrap();
        let cli = |args: &[&str], code: i32| {
            let output = run(root, &reg, args);
            assert_eq!(output.status.code(), Some(code), "{args:?}:\n{}", text(&output));
            output
        };
        let take_upload = || uploads_seen.lock().unwrap().pop().expect("a report upload");
        cli(&["login", "--api-key", "fixture-secret", "--format", "json"], 0);

        write(
            root,
            "transform.ts",
            "export default function transform(root: any) { return root.root().text().replace('OLD', 'NEW'); }",
        );
        let jssg = |extra: &[&str]| {
            write(root, "target/a.ts", "const a = 'OLD';\n");
            write(root, "target/b.ts", "const b = 'OLD';\n");
            write(root, "target/same.ts", "const same = 1;\n");
            let mut args = vec![
                "jssg", "run", "transform.ts", "--language", "typescript", "--target", "target",
                "--allow-dirty", "--share",
            ];
            args.extend_from_slice(extra);
            let output = cli(&args, 0);
            assert!(text(&output).contains("Shared report"), "{}", text(&output));
            assert_eq!(
                fs::read_to_string(root.join("target/a.ts")).unwrap(),
                "const a = 'NEW';\n",
                "a real run"
            );
            take_upload()
        };

        let with_code = jssg(&["--share-code"]);
        assert_eq!(with_code["codeIncluded"], true);
        assert_eq!(with_code["stats"]["filesModified"], 2);
        let diffs = with_code["diffs"].as_array().unwrap();
        let paths: Vec<_> = diffs.iter().map(|d| d["path"].as_str().unwrap()).collect();
        assert_eq!(paths, ["a.ts", "b.ts"]);
        for diff in diffs {
            let text = diff["diffText"].as_str().unwrap();
            assert!(text.contains("-const") && text.contains("'OLD'"), "{text}");
            assert!(text.contains("+const") && text.contains("'NEW'"), "{text}");
            assert_eq!(diff["additions"], 1);
        }

        let without_code = jssg(&["--no-share-code"]);
        assert_eq!(without_code["codeIncluded"], false);
        let diffs = without_code["diffs"].as_array().unwrap();
        assert_eq!(diffs.len(), 2);
        assert!(diffs.iter().all(|d| d.get("diffText").is_none()));

        // workflow run reports a real run's changes as well.
        write(root, "wf-target/c.ts", "const c = 'OLD';\n");
        write(
            root,
            "wf/workflow.ts",
            r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Rewrite", forEachFile("*.ts", (file) => file.write(file.text.replace("OLD", "NEW"))));
}
"#,
        );
        let output = cli(
            &["workflow", "run", "-w", "wf", "--target", "wf-target", "--allow-dirty", "--share"],
            0,
        );
        assert!(text(&output).contains("Shared report"), "{}", text(&output));
        let workflow = take_upload();
        assert_eq!(workflow["codeIncluded"], true);
        let diff = workflow["diffs"][0]["diffText"].as_str().unwrap_or_else(|| panic!("{workflow:#}"));
        assert!(diff.contains("+const c = 'NEW';"), "{diff}");

        // A `@secret` param a step writes into a file is shared by its marker.
        let secret = format!("secret_param_{}", "value_987654");
        write(root, "secret-target/d.ts", "var token = \"TOKEN_HERE\";\n");
        write(
            root,
            "secret-wf/workflow.ts",
            r#"
import { step, forEachFile } from "codemod/workflow";
interface Params {
  /** @secret */
  token: string;
  note: string;
}
export default async function main({ params }: { params: Params }) {
  // The secret is in the step's label and in the new file name too.
  await step(`Write ${params.token}`, forEachFile("*.ts", (file) => {
    file.write(file.text.replaceAll("TOKEN_HERE", params.token));
    file.rename(`d-${params.token}.ts`);
  }));
  await step(`Use ${params.note}`, forEachFile("*.ts", (file) => file.write(file.text + "// done\n")));
}
"#,
        );
        let param = format!("token={secret}");
        // Not marked secret, but the value of a credential-like variable.
        let note = format!("note={ENV_SECRET}");
        cli(
            &[
                "workflow", "run", "-w", "secret-wf", "--target", "secret-target", "--allow-dirty",
                "--share", "--param", &param, "--param", &note,
            ],
            0,
        );
        let renamed = root.join(format!("secret-target/d-{secret}.ts"));
        assert!(fs::read_to_string(renamed).unwrap().contains(&secret));
        let report = take_upload();
        let upload = report.to_string();
        assert!(!upload.contains(&secret), "{report:#}");
        assert!(!upload.contains(ENV_SECRET), "{report:#}");
        let labels: Vec<_> = report["diffGroups"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|group| [&group["stepName"], &group["diffs"][0]["stepName"]])
            .collect();
        assert_eq!(
            labels,
            [
                "Write [redacted:param.token]",
                "Write [redacted:param.token]",
                "Use [redacted:env.FIXTURE_API_TOKEN]",
                "Use [redacted:env.FIXTURE_API_TOKEN]",
            ]
        );
        for diff in report["diffs"].as_array().unwrap() {
            assert_eq!(diff["path"], "d-[redacted:param.token].ts", "{report:#}");
        }
        // Step ids are positions, never the label: a group and its diffs
        // stay linked by them.
        for (position, group) in report["diffGroups"].as_array().unwrap().iter().enumerate() {
            assert_eq!(group["stepId"], position.to_string(), "{report:#}");
            assert_eq!(group["diffs"][0]["stepId"], group["stepId"], "{report:#}");
        }

        // Late secrets also cover the paths, labels and diff lines of earlier steps.
        write(root, "late-child/codemod.yaml", "schema_version: \"1.0\"\nname: child\nversion: 1.0.0\ndescription: fixture\nauthor: fixture\nworkflow: workflow.ts\nengine: \"2.2\"\n");
        write(root, "late-child/workflow.ts", r#"
interface Params {
  /** @secret */
  token: string;
}
export default function main({ params }: { params: Params }) { return params.token.length; }
"#);
        for (secret, learn) in [
            ("fixture_late_nested_24680", r#"codemod("../late-child", { params: { token: params.note } })"#.to_string()),
            ("fixture_late_header_24680", format!(r#"http("{reg}/credential", {{ headers: {{ Authorization: "Bearer " + params.note }} }})"#)),
            ("fixture_late_env_24680", format!(r#"http("{reg}/credential", {{ headers: {{ "X-Key": {{ env: "GH_PAT" }} }} }})"#)),
            ("sid=fixture_late_cookie_24680", format!(r#"http("{reg}/credential")"#)),
        ] {
            for share_code in ["--share-code", "--no-share-code"] {
                // GH_PAT isn't caught by the CLI's general env-name heuristic.
                let target = format!("late-target-{secret}-{share_code}");
                write(root, &format!("{target}/a.ts"), "const a = 1;\n");
                write(root, "late-wf/workflow.ts", &format!(r#"
import {{ step, forEachFile, http, codemod }} from "codemod/workflow";
interface Params {{ note: string; }}
export default async function main({{ params }}: {{ params: Params }}) {{
  await step(`Write ${{params.note}}`, forEachFile("*.ts", (file) => {{
    file.write(file.text + "// " + params.note + "\n");
    file.rename(`a-${{params.note}}.ts`);
  }}));
  await step("Learn the secret", {learn});
}}
"#));
                let args = [
                    "workflow", "run", "-w", "late-wf", "--target", &target,
                    "--allow-dirty", "--share", share_code, "--param", &format!("note={secret}"),
                ];
                let result = run_with_env(root, &reg, &args, [("GH_PAT", "fixture_late_env_24680")]);
                assert!(result.status.success(), "{}", text(&result));
                let report = take_upload();
                assert!(!report.to_string().contains(secret), "{report:#}");
                assert_eq!(
                    fs::read_to_string(root.join(format!("{target}/a-{secret}.ts"))).unwrap(),
                    format!("const a = 1;\n// {secret}\n"),
                );
                assert!(report["diffs"][0]["path"].as_str().unwrap().contains("[redacted:"));
                if share_code == "--share-code" {
                    let diff = report["diffs"][0]["diffText"].as_str().unwrap();
                    assert!(diff.contains("\n+// [redacted:") && diff.contains("\n@@ "), "{diff}");
                    assert!(report["diffGroups"][0]["stepName"].as_str().unwrap().starts_with("Write [redacted:"));
                }
            }
        }
        for (secret, headers, env) in [
            ("fixture_dry_header_24680", "{ Authorization: params.note }", ""),
            ("fixture_dry_env_24680", r#"{ "X-Key": { env: "GH_PAT" } }"#, "fixture_dry_env_24680"),
        ] {
            write(root, "preview-target/a.ts", "const a = 1;\n");
            write(root, "preview-wf/workflow.ts", &format!(r#"
import {{ step, forEachFile, http }} from "codemod/workflow";
interface Params {{ note: string; }}
export default async function main({{ params }}: {{ params: Params }}) {{
  await step(`Write ${{params.note}}`, forEachFile("*.ts", (file) => file.write(file.text + "// " + params.note + "\n")));
  await step("Learn", http("{reg}/credential", {{ headers: {headers} }}));
}}
"#));
            let result = run_with_env(root, &reg, &[
                "workflow", "run", "-w", "preview-wf", "--target", "preview-target",
                "--allow-dirty", "--dry-run", "--share", "--param", &format!("note={secret}"),
            ], [("GH_PAT", env)]);
            assert!(result.status.success(), "{}", text(&result));
            let report = take_upload();
            assert!(!report.to_string().contains(secret), "{report:#}");
            assert_eq!(fs::read_to_string(root.join("preview-target/a.ts")).unwrap(), "const a = 1;\n");
        }
        let resume = cli(&["workflow", "resume", "--id", "fixture", "--share"], 1);
        assert!(text(&resume).contains("some secrets are only known to the original process"));

        // Strings inside structured @secret params are secret too. Short and
        // common scalar values must not wipe out unrelated report text.
        write(root, "structured-target/a.ts", "const a = 1;\n");
        write(root, "structured-wf/workflow.ts", r#"
import { step, forEachFile } from "codemod/workflow";
interface Params {
  /** @secret */
  token: { publicKeyName: [ { value: string }, string ], count: number, enabled: boolean };
}
export default async function main({ params }: { params: Params }) {
  const [first, second] = params.token.publicKeyName;
  await step(`Use ${first.value}`, forEachFile("*.ts", (file) => {
    file.write(file.text + `// ${first.value} ${second} publicKeyName 12345 true\n`);
  }));
}
"#);
        let structured = r#"token={"publicKeyName":[{"value":"fixture_structured_24680"},"q7z"],"count":12345,"enabled":true}"#;
        cli(&[
            "workflow", "run", "-w", "structured-wf", "--target", "structured-target",
            "--allow-dirty", "--share", "--param", structured,
        ], 0);
        let report = take_upload();
        assert!(!report.to_string().contains("fixture_structured_24680"), "{report:#}");
        let diff = report["diffs"][0]["diffText"].as_str().unwrap();
        assert!(diff.contains("+// [redacted:param.token] q7z publicKeyName 12345 true"), "{diff}");
        assert!(fs::read_to_string(root.join("structured-target/a.ts"))
            .unwrap()
            .contains("fixture_structured_24680"));

        write(root, "encoded-target/a.ts", "const a = 1;\n");
        write(root, "encoded-wf/workflow.ts", r#"
import { step, forEachFile } from "codemod/workflow";
interface Params {
  /** @secret */
  token: string;
}
export default async function main({ params }: { params: Params }) {
  const encoded = encodeURIComponent(params.token);
  const escaped = JSON.stringify(params.token);
  await step(`Use ${encoded}`, forEachFile("*.ts", (file) => {
    file.write(file.text + `// encoded ${encoded}\n// escaped ${escaped}\n`);
  }));
}
"#);
        let encoded_param = r#"token=fixture /"'\value+24680"#;
        cli(&[
            "workflow", "run", "-w", "encoded-wf", "--target", "encoded-target",
            "--allow-dirty", "--share", "--param", encoded_param,
        ], 0);
        let report = take_upload();
        let diff = report["diffs"][0]["diffText"].as_str().unwrap();
        assert!(diff.contains(r#"+// encoded [redacted:param.token]"#), "{diff}");
        assert!(diff.contains(r#"+// escaped "[redacted:param.token]""#), "{diff}");
        assert_eq!(report["diffGroups"][0]["stepName"], "Use [redacted:param.token]");
        let real_file = fs::read_to_string(root.join("encoded-target/a.ts")).unwrap();
        assert!(real_file.contains("fixture%20%2F%22'%5Cvalue%2B24680"), "{real_file}");
        assert!(real_file.contains(r#"fixture /\"'\\value+24680"#), "{real_file}");

        // Keys written in the code are replaced by markers, with a note.
        let stripe = format!("sk_{}_{}", "live", "51HxAbCdEfGhIjKlMnOpQrSt");
        let aws = format!("{}{}", "AKIA", "IOSFODNN7EXAMPLE");
        let github = format!("{}{}", "ghp_", "a1B2c3D4e5".repeat(4));
        write(
            root,
            "target/keys.ts",
            &format!(
                "export const STRIPE = \"{stripe}\";\nexport const AWS = \"{aws}\";\nconst k = 'OLD';\nexport const GH = \"{github}\";\n"
            ),
        );
        let with_keys = jssg(&["--share-code"]);
        let keys = with_keys["diffs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["path"] == "keys.ts")
            .unwrap()["diffText"]
            .as_str()
            .unwrap()
            .to_string();
        for key in [&stripe, &aws, &github] {
            assert!(!with_keys.to_string().contains(key.as_str()), "{key} uploaded");
        }
        for marker in ["[redacted:stripe-key]", "[redacted:aws-access-key-id]", "[redacted:github-token]"] {
            assert!(keys.contains(marker), "{marker} missing:\n{keys}");
        }
        assert!(keys.ends_with("\\ 3 secrets redacted for sharing"), "{keys}");
        fs::remove_file(root.join("target/keys.ts")).unwrap();

        // A file edited and renamed to an env file is withheld under its old
        // name too; a rename alone is a change.
        write(
            root,
            "rename.ts",
            r#"export default function transform(root: any) {
  const name = root.filename();
  if (name.endsWith("creds.ts")) {
    root.rename("prod.env");
    return root.root().text().replace("hunter2", "hunter3");
  }
  if (name.endsWith("plain.ts")) {
    root.rename("moved.ts");
  }
  return null;
}"#,
        );
        write(root, "rtarget/creds.ts", "const password = 'hunter2';\n");
        write(root, "rtarget/plain.ts", "export {};\n");
        cli(
            &[
                "jssg", "run", "rename.ts", "--language", "typescript", "--target", "rtarget",
                "--allow-dirty", "--share", "--share-code",
            ],
            0,
        );
        assert!(root.join("rtarget/prod.env").exists() && root.join("rtarget/moved.ts").exists());
        let renamed = take_upload();
        let uploaded = renamed.to_string();
        assert!(!uploaded.contains("hunter"), "{uploaded}");
        assert_eq!(renamed["stats"]["filesModified"], 2, "{renamed:#}");
        let paths: Vec<_> = renamed["diffs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["path"].as_str().unwrap())
            .collect();
        assert_eq!(paths, ["creds.ts", "plain.ts"], "{renamed:#}");

        // A run whose only change is a `root.write()` to another file:
        // reported, and shown by a dry run.
        write(
            root,
            "rootwrite.js",
            r#"import { symbols } from "codemod:semantic";
export default function transform(root) {
  if (!root.root().text().includes("import")) return null;
  const spec = root.root().find({ rule: { kind: "import_specifier" } });
  const [def] = symbols("typescript").definition.get(spec.field("name")) ?? [];
  const lib = def.node.getRoot();
  lib.write(lib.root().text() + "// written by b_user\n");
  return null;
}"#,
        );
        let root_write = |extra: &[&str]| {
            write(root, "wtarget/a_lib.ts", "export const x = 1;\n");
            write(root, "wtarget/b_user.ts", "import { x } from \"./a_lib\";\nconsole.log(x);\n");
            let mut args = vec![
                "jssg", "run", "rootwrite.js", "--language", "typescript", "--target", "wtarget",
                "--semantic-workspace", "wtarget", "--allow-dirty", "--max-threads", "1",
            ];
            args.extend_from_slice(extra);
            cli(&args, 0)
        };
        let dry = root_write(&["--dry-run"]);
        assert!(text(&dry).contains("+// written by b_user"), "{}", text(&dry));
        assert_eq!(
            fs::read_to_string(root.join("wtarget/a_lib.ts")).unwrap(),
            "export const x = 1;\n"
        );
        root_write(&["--share", "--share-code"]);
        let written = take_upload();
        assert_eq!(written["stats"]["filesModified"], 1, "{written:#}");
        assert_eq!(written["diffs"][0]["path"], "a_lib.ts", "{written:#}");
        let diff = written["diffs"][0]["diffText"].as_str().unwrap();
        assert!(diff.contains("+// written by b_user"), "{diff}");

        // No local folder anywhere in what jssg uploads.
        let root_text = root.display().to_string();
        let canonical_root = root.canonicalize().unwrap().display().to_string();
        let uploaded = with_keys.to_string();
        assert!(!uploaded.contains(&root_text) && !uploaded.contains(&canonical_root), "{uploaded}");
        assert_eq!(with_keys["codemodName"], "transform.ts");

        // codemod 1.x can't share: refused before anything runs.
        write(
            root,
            "v1pkg/codemod.yaml",
            "schema_version: \"1.0\"\nname: v1-fixture\nversion: 1.0.0\ndescription: Fixture\nauthor: Test\nworkflow: workflow.yaml\n",
        );
        write(root, "v1pkg/workflow.yaml", "version: \"1\"\nnodes: []\n");
        write(
            root,
            "v1pkg/scripts/codemod.ts",
            "import type { Transform } from \"codemod:ast-grep\";\n",
        );
        for flags in [&["--share"][..], &["--share", "--no-share-code"]] {
            let mut args = vec!["run", "./v1pkg", "--v1", "--target", "wf-target"];
            args.extend_from_slice(flags);
            let output = cli(&args, 1);
            assert!(
                text(&output).contains("--share doesn't work with codemod 1."),
                "{}",
                text(&output)
            );
        }
        // --share-code means nothing without --share.
        let output = cli(&["run", "./v1pkg", "--target", "wf-target", "--no-share-code"], 2);
        assert!(text(&output).contains("--share"), "{}", text(&output));
        assert!(uploads_seen.lock().unwrap().is_empty());
    })
    .await
    .unwrap();
    server.abort();
}
