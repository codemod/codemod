//! The stable command surface must work with CI=1 and stdin closed.

use std::convert::Infallible;
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Response, Server, StatusCode};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn run(root: &Path, registry: &str, args: &[&str], code: i32) -> Output {
    // Capture in files so even excessive output can't block the subprocess
    // on a full pipe before the deadline.
    let stdout = root.join("stdout");
    let stderr = root.join("stderr");
    let mut child = Command::new(env!("CARGO_BIN_EXE_codemod"))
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
        .env("XDG_DATA_HOME", root.join("home/data"))
        .env("APPDATA", root.join("home"))
        .env("NO_PROXY", "127.0.0.1")
        .env_remove("CODEMOD_AUTH_TOKEN")
        .env_remove("CODEMOD_V1")
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .stdout(fs::File::create(&stdout).unwrap())
        .stderr(fs::File::create(&stderr).unwrap())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "{args:?} hung:\n{}\n{}",
                fs::read_to_string(stdout).unwrap(),
                fs::read_to_string(stderr).unwrap()
            );
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let output = Output {
        status,
        stdout: fs::read(stdout).unwrap(),
        stderr: fs::read(stderr).unwrap(),
    };
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.status.code(), Some(code), "{args:?}:\n{text}");
    for marker in [
        "not a TTY",
        "Failed to get user input",
        "Please open the following URL",
        "Codemod collects CLI usage",
        "? ",
        "(y/N)",
    ] {
        assert!(
            !text
                .lines()
                .any(|line| line.starts_with(marker) || (marker != "? " && line.contains(marker))),
            "{args:?} prompted:\n{text}"
        );
    }
    output
}

fn document(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stdout)))
}

#[cfg(target_os = "linux")]
#[test]
fn cache_clear_respects_the_saved_custom_registry_and_prints_the_exact_name() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    write(
        root,
        "home/codemod/config.json",
        r#"{"default_registry":"http://127.0.0.1:9"}"#,
    );
    let official = "home/data/codemod/cache/packages/@codemod/x/v1/marker";
    let unscoped = "home/data/codemod/cache/packages/global/x/v1/marker";
    write(root, official, "");
    write(root, unscoped, "");
    // Only a classifier input: clearing cache never contacts either host.
    let cleared = run(root, "https://app.codemod.com", &["cache", "clear", "x"], 0);
    assert!(String::from_utf8(cleared.stdout)
        .unwrap()
        .contains("Cache cleared for package: @/x"));
    assert!(root.join(official).is_file());
    assert!(!root.join(unscoped).exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn custom_registry_search_table_json_and_run_names_round_trip() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    write(root, "input.txt", "untouched");
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let registry_url = format!("http://{}", listener.local_addr().unwrap());
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::default(),
    ));
    for (path, content) in [
        ("codemod.yaml", "schema_version: '1.0'\nname: x\nversion: '1.0.0'\ndescription: Fixture\nauthor: Fixture\nengine: '2.2'\nworkflow: workflow.ts\n"),
        ("workflow.ts", "import { step } from 'codemod/workflow';\nexport default async function main() { await step('fixture', () => null); }\n"),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o644);
        archive.append_data(&mut header, path, content.as_bytes()).unwrap();
    }
    let archive = archive.into_inner().unwrap().finish().unwrap();
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let seen = requests.clone();
    let server = Server::from_tcp(listener)
        .unwrap()
        .serve(make_service_fn(move |_| {
            let archive = archive.clone();
            let seen = seen.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |request| {
                    let path = request.uri().path();
                    let reply = match path {
                        "/api/v1/registry/search" => {
                            let packages: Vec<_> = [None, Some("codemod"), Some("@other")]
                            .iter()
                            .map(|scope| json!({
                                "id": format!("{scope:?}/x"), "name": "x", "scope": scope,
                                "author": "fixture", "created_at": "2026-01-01",
                                "owner": {"id": "fixture", "username": "fixture", "name": "Fixture"}
                            }))
                            .collect();
                            Response::new(Body::from(
                                json!({"total": 3, "packages": packages}).to_string(),
                            ))
                        }
                        path if path.ends_with("/download/1.0.0") => {
                            Response::new(Body::from(archive.clone()))
                        }
                        path => {
                            seen.lock().unwrap().push(path.to_string());
                            let scope = match path {
                                "/api/v1/registry/packages/@codemod/x" => Some("@codemod"),
                                "/api/v1/registry/packages/@other/x" => Some("@other"),
                                "/api/v1/registry/packages/x" => None,
                                _ => {
                                    return std::future::ready(Ok(Response::builder()
                                        .status(404)
                                        .body(Body::empty())
                                        .unwrap()))
                                }
                            };
                            Response::new(Body::from(json!({
                            "id": path, "name": "x", "scope": scope, "is_legacy": false,
                            "latest_version": "1.0.0",
                            "versions": {"1.0.0": {"version": "1.0.0", "size": archive.len(),
                                "checksum": format!("{:x}", Sha256::digest(&archive))}}
                        }).to_string()))
                        }
                    };
                    std::future::ready(Ok::<_, Infallible>(reply))
                }))
            }
        }));
    let task = tokio::spawn(server);
    tokio::task::block_in_place(|| {
        let table = run(root, &registry_url, &["search", "x"], 0);
        let table = String::from_utf8(table.stdout).unwrap();
        let selectors: Vec<_> = table
            .lines()
            .filter_map(|line| line.strip_prefix('│')?.split('│').next().map(str::trim))
            .filter(|name| *name != "📦 Name")
            .collect();
        assert_eq!(selectors, ["@/x", "@codemod/x", "@other/x"]);

        let output = document(&run(
            root,
            &registry_url,
            &["search", "x", "--format", "json"],
            0,
        ));
        let rows = output["packages"].as_array().unwrap();
        let run_selector = |selector: &str, expected_path: &str| {
            requests.lock().unwrap().clear();
            let result = run(
                root,
                &registry_url,
                &[
                    "run",
                    selector,
                    "--target",
                    ".",
                    "--allow-dirty",
                    "--no-interactive",
                ],
                0,
            );
            let output = String::from_utf8(result.stdout).unwrap();
            let shown = output
                .lines()
                .find_map(|line| line.split_once("Running codemod: "))
                .map(|(_, name)| name)
                .unwrap();
            assert_eq!(requests.lock().unwrap().as_slice(), [expected_path]);
            shown.to_string()
        };

        for ((row, shown), (scope, expected_path)) in rows.iter().zip(selectors).zip([
            (Value::Null, "/api/v1/registry/packages/x"),
            (json!("codemod"), "/api/v1/registry/packages/@codemod/x"),
            (json!("@other"), "/api/v1/registry/packages/@other/x"),
        ]) {
            assert_eq!(row["name"], "x");
            assert_eq!(row["scope"], scope);
            let from_json = row["package_spec"].as_str().unwrap();
            assert_eq!(run_selector(from_json, expected_path), shown);
            assert_eq!(run_selector(shown, expected_path), shown);
        }
        assert_eq!(run_selector("x", "/api/v1/registry/packages/x"), "@/x");
    });
    task.abort();
}

#[tokio::test]
async fn stable_commands_do_not_prompt_or_hang_in_ci() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let registry = format!("http://{}", listener.local_addr().unwrap());
    let registry_server = Server::from_tcp(listener)
        .unwrap()
        .serve(make_service_fn(|_| async {
            Ok::<_, Infallible>(service_fn(|request| async move {
                let method = request.method().as_str();
                let path = request.uri().path();
                let authorized = request
                    .headers()
                    .get("authorization")
                    .is_some_and(|header| header == "Bearer fixture-secret");
                let body = match (method, path, authorized) {
                    ("GET", "/api/v1/registry/search", _) => json!({"total": 0, "packages": []}),
                    ("GET", "/api/auth/oauth2/userinfo", true) => json!({
                        "id": "fixture-user",
                        "username": "fixture",
                        "email": "fixture@example.invalid",
                    }),
                    ("POST", "/api/v1/registry/packages/ci-fixture", true) => {
                        assert!(!hyper::body::to_bytes(request.into_body())
                            .await
                            .unwrap()
                            .is_empty());
                        json!({
                            "success": true,
                            "package": {
                                "id": "fixture-package",
                                "name": "ci-fixture",
                                "version": "1.0.0",
                                "scope": null,
                                "published_at": "2026-01-01T00:00:00Z",
                            }
                        })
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
            }))
        }));
    let server = tokio::spawn(registry_server);
    tokio::task::spawn_blocking(move || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("home")).unwrap();
        fs::create_dir(root.join("target")).unwrap();
        let cli = |args: &[&str], code| run(root, &registry, args, code);

        write(root, "package/codemod.yaml", "schema_version: \"1.0\"\nname: ci-fixture\nversion: 1.0.0\ndescription: Fixture\nauthor: Test\nworkflow: workflow.ts\n");
        write(root, "package/workflow.ts", r#"
import { fail } from "codemod/workflow";
export default async function main() { fail("intentional CI result"); }
"#);
        let local_package = root.join("package");
        let partial = cli(&["run", local_package.to_str().unwrap(), "--target", "target"], 2);
        assert!(String::from_utf8_lossy(&partial.stderr).contains("intentional CI result"));
        // With --format jsonl, every line on stdout is an event.
        let jsonl = cli(
            &["run", local_package.to_str().unwrap(), "--target", "target", "--format", "jsonl"],
            2,
        );
        let stdout = String::from_utf8_lossy(&jsonl.stdout);
        assert!(!stdout.trim().is_empty());
        for line in stdout.lines().filter(|line| !line.trim().is_empty()) {
            assert!(serde_json::from_str::<Value>(line).is_ok(), "not JSON: {line}");
        }

        write(root, "package/workflow.ts", r#"
import { step, approval, forEachFile } from "codemod/workflow";
export default async function main() {
  await step(approval("Continue the fixture?"));
  await step("Check", forEachFile("*.ts", (file) => file.text));
  return "finished";
}
"#);
        cli(&["workflow", "validate", "-w", "package"], 0);
        let start = || {
            let result = cli(&["workflow", "run", "-w", "package", "--target", "target"], 3);
            assert!(String::from_utf8_lossy(&result.stderr).contains("Waiting for approval:"));
            let runs = document(&cli(&["workflow", "list", "--format", "json"], 0));
            runs.as_array().unwrap().iter()
                .find(|run| run["status"] == "awaiting-approval")
                .unwrap()["id"].as_str().unwrap().to_owned()
        };
        let status = |id| document(&cli(&["workflow", "status", "--id", id, "--format", "json"], 0));
        let id = start();
        let waiting = status(&id);
        assert_eq!(waiting["status"], "awaiting-approval");
        let question = waiting["question"].as_str().unwrap();
        cli(&["workflow", "resume", "--id", &id, "--approve", question], 0);
        assert_eq!(status(&id)["output"], "finished");
        let cancel = start();
        cli(&["workflow", "cancel", "--id", &cancel], 0);
        assert_eq!(status(&cancel)["status"], "canceled");

        write(root, "legacy/workflow.yaml", "version: \"1\"\nnodes:\n  - id: run\n    name: Run\n    steps:\n      - name: Hello\n        run: echo hello\n");
        cli(&["workflow", "upgrade", "legacy"], 0);
        assert!(root.join("legacy/workflow.ts").is_file());

        let before = "const value = 'OLD';\n";
        let after = "const value = 'NEW';\n";
        write(root, "transform.ts", "export default function transform(root: any) { return root.root().text().replace('OLD', 'NEW'); }");
        write(root, "target/main.ts", before);
        cli(&["jssg", "run", "transform.ts", "--language", "typescript", "--target", "target", "--allow-dirty"], 0);
        assert_eq!(fs::read_to_string(root.join("target/main.ts")).unwrap(), after);
        write(root, "fixtures/rewrite/input/main.ts", before);
        write(root, "fixtures/rewrite/expected/main.ts", after);
        cli(&["jssg", "test", "transform.ts", "fixtures", "--language", "typescript"], 0);

        let login_needed = cli(&["login", "--format", "json"], 1);
        assert_eq!(document(&login_needed)["logged_in"], false);
        assert!(String::from_utf8_lossy(&login_needed.stderr).contains("--api-key"));
        let login = document(&cli(&["login", "--api-key", "fixture-secret", "--format", "json"], 0));
        assert_eq!(login["logged_in"], true);
        assert_eq!(login["user"]["username"], "fixture");
        assert_eq!(document(&cli(&["login", "--format", "json"], 0)), login);
        let who = document(&cli(&["whoami", "--detailed", "--format", "json"], 0));
        assert_eq!(who["user"], login["user"]);
        assert_eq!(who["token"]["type"], "Bearer");
        for result in [&login, &who] {
            assert_eq!(result["registry"], registry);
            assert!(!result.to_string().contains("fixture-secret"));
        }
        let publish = document(&cli(&["publish", "package", "--tag", "preview", "--format", "json"], 0));
        assert_eq!(publish["success"], true);
        assert_eq!(publish["package"]["name"], "ci-fixture");
        assert_eq!(publish["tag"], "preview");
        assert_eq!(document(&cli(&["search", "fixture", "--format", "json"], 0))["total"], 0);
        cli(&["logout"], 0);
        let logged_out = document(&cli(&["whoami", "--format", "json"], 1));
        assert_eq!(logged_out["logged_in"], false);
        assert!(logged_out["user"].is_null());

        // Legacy shell scaffolds a Hybrid package. Exercise it without calling out to npm.
        let init = cli(&["init", "new-package", "--no-interactive", "--skip-install", "--project-type", "shell",
              "--package-manager", "npm", "--language", "typescript", "--description", "Fixture",
              "--author", "Test", "--license", "MIT"], 0);
        assert!(String::from_utf8_lossy(&init.stdout).contains("Run npm install in"));
        assert!(root.join("new-package/codemod.yaml").is_file());
        let setup = fs::metadata(root.join("new-package/src/scripts/setup.sh")).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(setup.permissions().mode() & 0o111, 0);
        }
        assert!(setup.is_file());
        let package: Value = serde_json::from_str(&fs::read_to_string(root.join("new-package/package.json")).unwrap()).unwrap();
        assert!(package["dependencies"]["codemod"].is_string());
        assert!(package.get("packageManager").is_none());
        assert!(!root.join("new-package/node_modules").exists());

        let init = cli(&["init", "default-package", "--no-interactive", "--skip-install"], 0);
        assert!(String::from_utf8_lossy(&init.stdout).contains("Using default project type: ast-grep-js"));
        assert!(root.join("default-package/tests/fixtures/basic/input.ts").is_file());
        assert!(root.join("default-package/src/workflow.ts").is_file());
        assert!(!root.join("default-package/src/scripts").exists());

        let telemetry = |action| {
            String::from_utf8(cli(&["telemetry", action], 0).stdout).unwrap()
        };
        let invocation_override = "Telemetry is off for this invocation (environment or --disable-analytics).";
        assert_eq!(telemetry("status").trim(), invocation_override);
        assert_eq!(telemetry("off").trim(), "Telemetry is off.");
        assert_eq!(telemetry("status").trim(), "Telemetry is off.");
        assert_eq!(telemetry("on").trim(), invocation_override);
        assert_eq!(telemetry("status").trim(), invocation_override);
    }).await.unwrap();
    server.abort();
}

/// `publish --dry-run` validates and bundles like a publish, lists the files,
/// and makes no request: not logged in, against a registry that counts every
/// request it gets.
#[tokio::test]
async fn publish_dry_run_lists_files_without_login_or_upload() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let requests = Arc::new(AtomicUsize::new(0));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let registry = format!("http://{}", listener.local_addr().unwrap());
    let counter = requests.clone();
    let registry_server = Server::from_tcp(listener)
        .unwrap()
        .serve(make_service_fn(move |_| {
            let counter = counter.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |_request| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    async {
                        Ok::<_, Infallible>(
                            Response::builder()
                                .status(StatusCode::INTERNAL_SERVER_ERROR)
                                .body(Body::empty())
                                .unwrap(),
                        )
                    }
                }))
            }
        }));
    let server = tokio::spawn(registry_server);
    tokio::task::spawn_blocking(move || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("home")).unwrap();
        let cli = |args: &[&str], code| run(root, &registry, args, code);

        write(root, "package/codemod.yaml", "schema_version: \"1.0\"\nname: dry-fixture\nversion: 1.2.3\ndescription: Fixture\nauthor: Test\nworkflow: workflow.ts\n");
        write(root, "package/workflow.ts", r#"
import { step, forEachFile } from "codemod/workflow";
import rewrite from "./src/rewrite.ts";
export default async function main() {
  await step("Rewrite", forEachFile("*.ts", rewrite));
}
"#);
        write(root, "package/src/rewrite.ts", "import { marker } from \"./helper.ts\";\nexport default function rewrite(file: { write(text: string): void }) { file.write(marker); }\n");
        write(root, "package/src/helper.ts", "export const marker = \"bundled\";\n");
        write(root, "package/node_modules/dep/index.js", "module.exports = 1;\n");

        let result = document(&cli(
            &["publish", "package", "--dry-run", "--tag", "next", "--format", "json"],
            0,
        ));
        assert_eq!(result["success"], true);
        assert_eq!(result["dry_run"], true);
        assert_eq!(result["tag"], "next");
        assert_eq!(result["registry"], registry);
        assert_eq!(result["package"]["name"], "dry-fixture");
        assert_eq!(result["package"]["version"], "1.2.3");
        let files = result["files"].as_array().unwrap();
        let paths: Vec<&str> = files.iter().map(|file| file["path"].as_str().unwrap()).collect();
        assert_eq!(
            paths,
            ["codemod.yaml", "src/helper.ts", "src/rewrite.ts", "workflow.ts"]
        );
        let bundled: Vec<&str> = files
            .iter()
            .filter(|file| file["bundled"] == true)
            .map(|file| file["path"].as_str().unwrap())
            .collect();
        assert_eq!(bundled, ["src/rewrite.ts", "workflow.ts"]);
        assert_eq!(result["file_count"], 4);
        let unpacked: u64 = files.iter().map(|file| file["size"].as_u64().unwrap()).sum();
        assert_eq!(result["unpacked_size"], unpacked);
        assert!(result["bundle_size"].as_u64().unwrap() > 0);

        let text = String::from_utf8(cli(&["publish", "package", "--dry-run"], 0).stdout).unwrap();
        assert!(text.contains("nothing was uploaded"), "{text}");
        assert!(text.contains("dry-fixture"), "{text}");
        assert!(text.contains("src/rewrite.ts (bundled)"), "{text}");

        // It fails as a publish would, still without a request.
        write(root, "package/src/helper.ts", "export { marker } from \"@fixture/not-installed\";\n");
        let failed = cli(&["publish", "package", "--dry-run", "--format", "json"], 1);
        assert!(
            String::from_utf8_lossy(&failed.stderr).contains("could not be resolved"),
            "{}",
            String::from_utf8_lossy(&failed.stderr)
        );
    })
    .await
    .unwrap();
    assert_eq!(
        requests.load(Ordering::SeqCst),
        0,
        "dry run contacted the registry"
    );
    server.abort();
}

/// A publish dry run must not overwrite or delete a same-named archive it did
/// not create: its bundle stays in a private temporary directory. Loopback and
/// a temporary HOME only; no login or registry request is involved.
#[tokio::test]
async fn publish_dry_run_preserves_an_archive_it_did_not_create() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(
        root,
        "package/codemod.yaml",
        "schema_version: \"1.0\"\nname: clobber-fixture\nversion: 1.0.0\ndescription: Fixture\nauthor: Test\nworkflow: workflow.ts\n",
    );
    write(
        root,
        "package/workflow.ts",
        r#"
import { step, forEachFile } from "codemod/workflow";
import rewrite from "./src/rewrite.ts";
export default async function main() {
  await step("Rewrite", forEachFile("*.ts", rewrite));
}
"#,
    );
    write(
        root,
        "package/src/rewrite.ts",
        "import { marker } from \"./helper.ts\";\nexport default function rewrite(file: { write(text: string): void }) { file.write(marker); }\n",
    );
    write(
        root,
        "package/src/helper.ts",
        "export const marker = \"bundled\";\n",
    );
    let home = root.join("home");
    let tmp = root.join("tmp");
    fs::create_dir(&home).unwrap();
    fs::create_dir(&tmp).unwrap();
    let sentinel = tmp.join("clobber-fixture-1.0.0.tar.gz");
    let contents = b"preexisting archive\n";
    fs::write(&sentinel, contents).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args(["publish", "package", "--dry-run", "--format", "json"])
        .current_dir(root)
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .env("DO_NOT_TRACK", "1")
        .env("CODEMOD_REGISTRY_URL", "http://127.0.0.1:9")
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", &home)
        .env("TMPDIR", &tmp)
        .env("TMP", &tmp)
        .env("TEMP", &tmp)
        .env("NO_PROXY", "127.0.0.1")
        .env_remove("CODEMOD_AUTH_TOKEN")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&sentinel).unwrap(), contents.to_vec());
}

/// An unattended run whose output cannot be written fails, instead of losing
/// it and going on: a full disk or a closed pipe. Ignoring that is for a
/// terminal that has gone away.
#[cfg(target_os = "linux")]
#[test]
fn unattended_output_that_cannot_be_written_fails_the_run() {
    use std::os::fd::OwnedFd;

    fn broken(full: bool) -> OwnedFd {
        if full {
            return fs::OpenOptions::new()
                .write(true)
                .open("/dev/full")
                .unwrap()
                .into();
        }
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        writer.into()
    }

    const LOG_THEN_WRITE: &str = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  console.log("about to write");
  await step("Write", forEachFile("*.ts", file => file.write("edited")));
}
"#;
    const WRITE: &str = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Write", forEachFile("*.ts", file => file.write("edited")));
}
"#;
    // 1: the run failed; 101: the CLI could not even say so.
    for (source, args, stdout_code) in [
        // The log line comes before the edit, which then doesn't happen.
        (LOG_THEN_WRITE, &[][..], 1),
        // The diff is all a dry run is for.
        (WRITE, &["--dry-run"][..], 1),
    ] {
        for full in [true, false] {
            for (stdout, code) in [(true, stdout_code), (false, 101)] {
                let fixture = tempfile::tempdir().unwrap();
                let root = fixture.path();
                write(root, "workflow.ts", source);
                write(root, "target/a.ts", "original");
                let mut command = Command::new(env!("CARGO_BIN_EXE_codemod"));
                command
                    .args(["workflow", "run", "-w", "workflow.ts", "--target", "target"])
                    .args(["--allow-dirty", "--no-interactive"])
                    .args(args)
                    .current_dir(root)
                    .env("DO_NOT_TRACK", "1")
                    .env("DISABLE_ANALYTICS", "true")
                    .env("CODEMOD_NO_AUTO_UPDATE", "1")
                    .env("CODEMOD_RUN_STORE_DIR", root.join("runs"))
                    .env("HOME", root.join("home"))
                    .env("XDG_CONFIG_HOME", root.join("home"))
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                if stdout {
                    command.stdout(broken(full));
                } else {
                    command.stderr(broken(full));
                }
                let status = command.status().unwrap();
                let scenario = format!("{args:?} full={full} stdout={stdout}");
                assert_eq!(status.code(), Some(code), "{scenario}");
                assert_eq!(
                    fs::read_to_string(root.join("target/a.ts")).unwrap(),
                    "original",
                    "{scenario}"
                );
            }
        }
    }
}
