//! What `--share` uploads, and a dry run counts, for a `root.write()` (review of 666ca9d44, F1 and F2).

use std::convert::Infallible;
use std::fs;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Response, Server};
use serde_json::{json, Value};

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn run(root: &Path, registry: &str, args: &[&str]) -> Output {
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
        .env("NO_PROXY", "127.0.0.1")
        .env_remove("CODEMOD_AUTH_TOKEN")
        .env_remove("CODEMOD_V1")
        .env_remove("RUST_LOG")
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

/// Starts a registry that accepts the fixture key, logs in, runs `body`.
async fn with_registry(
    body: impl FnOnce(&Path, &dyn Fn(&[&str]) -> Output, &dyn Fn() -> Value) + Send + 'static,
) {
    let uploads: Arc<Mutex<Vec<Value>>> = Arc::default();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let registry = format!("http://{}", listener.local_addr().unwrap());
    let server_uploads = uploads.clone();
    let server = Server::from_tcp(listener).unwrap().serve(make_service_fn(move |_| {
        let uploads = server_uploads.clone();
        async move {
            Ok::<_, Infallible>(service_fn(move |request| {
                let uploads = uploads.clone();
                async move {
                    let path = request.uri().path().to_string();
                    let body = if path == "/api/auth/oauth2/userinfo" {
                        json!({ "id": "u", "username": "fixture", "email": "fixture@example.invalid" })
                    } else {
                        let bytes = hyper::body::to_bytes(request.into_body()).await.unwrap();
                        let mut uploads = uploads.lock().unwrap();
                        uploads.push(serde_json::from_slice(&bytes).unwrap_or(Value::Null));
                        json!({ "url": format!("http://share/reports/r{}", uploads.len()) })
                    };
                    Ok::<_, Infallible>(Response::new(Body::from(body.to_string())))
                }
            }))
        }
    }));
    let server = tokio::spawn(server);
    tokio::task::spawn_blocking(move || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        fs::create_dir(root.join("home")).unwrap();
        let cli = |args: &[&str]| {
            let output = run(&root, &registry, args);
            assert_eq!(
                output.status.code(),
                Some(0),
                "{args:?}:\n{}",
                text(&output)
            );
            output
        };
        cli(&["login", "--api-key", "fixture-secret", "--format", "json"]);
        let take = || uploads.lock().unwrap().pop().expect("a report upload");
        body(&root, &cli, &take);
    })
    .await
    .unwrap();
    server.abort();
}

const ROOT_WRITE: &str = r#"import { symbols } from "codemod:semantic";
export default function transform(root) {
  if (!root.root().text().includes("import")) return null;
  const spec = root.root().find({ rule: { kind: "import_specifier" } });
  const [def] = symbols("typescript").definition.get(spec.field("name")) ?? [];
  const lib = def.node.getRoot();
  lib.write(lib.root().text() + "// written by b_user\n");
  return null;
}"#;

/// A `root.write()` to a file outside `--target` (but inside the semantic
/// workspace) must not put the local folder into the shared report.
#[tokio::test]
async fn review_root_write_outside_the_target_does_not_upload_the_local_folder() {
    with_registry(|root, cli, take| {
        write(root, "rootwrite.js", ROOT_WRITE);
        write(root, "otarget/lib/a_lib.ts", "export const x = 1;\n");
        write(
            root,
            "otarget/src/b_user.ts",
            "import { x } from \"../lib/a_lib\";\nconsole.log(x);\n",
        );
        cli(&[
            "jssg",
            "run",
            "rootwrite.js",
            "--language",
            "typescript",
            "--target",
            "otarget/src",
            "--semantic-workspace",
            "otarget",
            "--allow-dirty",
            "--max-threads",
            "1",
            "--share",
            "--share-code",
        ]);
        assert!(fs::read_to_string(root.join("otarget/lib/a_lib.ts"))
            .unwrap()
            .contains("written by"));
        let upload = take().to_string();
        let root_text = root.display().to_string();
        let canonical_root = root.canonicalize().unwrap().display().to_string();
        assert!(
            !upload.contains(&root_text) && !upload.contains(&canonical_root),
            "the upload holds the local folder: {upload}"
        );
    })
    .await;
}

/// A file changed by its own transform and by another file's `root.write()`
/// is one modified file, in a dry run as in a real run.
#[tokio::test]
async fn review_dry_run_counts_a_file_changed_twice_once() {
    with_registry(|root, cli, take| {
        write(
            root,
            "both.js",
            r#"import { symbols } from "codemod:semantic";
export default function transform(root) {
  const text = root.root().text();
  if (!text.includes("import")) return text.replace("= 1", "= 2");
  const spec = root.root().find({ rule: { kind: "import_specifier" } });
  const [def] = symbols("typescript").definition.get(spec.field("name")) ?? [];
  const lib = def.node.getRoot();
  lib.write(lib.root().text() + "// written by b_user\n");
  return null;
}"#,
        );
        let both = |extra: &[&str]| {
            write(root, "btarget/a_lib.ts", "export const x = 1;\n");
            write(
                root,
                "btarget/b_user.ts",
                "import { x } from \"./a_lib\";\nconsole.log(x);\n",
            );
            let mut args = vec![
                "jssg",
                "run",
                "both.js",
                "--language",
                "typescript",
                "--target",
                "btarget",
                "--semantic-workspace",
                "btarget",
                "--allow-dirty",
                "--max-threads",
                "1",
                "--share",
                "--share-code",
            ];
            args.extend_from_slice(extra);
            cli(&args);
            take()
        };
        let real = both(&[]);
        let dry = both(&["--dry-run"]);
        let count = |r: &Value| {
            (
                r["stats"]["filesModified"].clone(),
                r["diffs"].as_array().map(Vec::len),
            )
        };
        assert_eq!(count(&dry), count(&real), "dry: {dry:#}\nreal: {real:#}");
        // The one diff shows what the file will become: both edits.
        let diff = dry["diffs"][0]["diffText"].as_str().unwrap_or_default();
        assert!(
            diff.contains("+export const x = 2;") && diff.contains("+// written by b_user"),
            "{diff}"
        );
    })
    .await;
}
