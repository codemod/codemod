//! `codemod ai`, `ai update` and `ai --remove` never lose a hand edit to a
//! file next to the one they update or clean up. Runs the real binary with a
//! temporary home and project, and a local update manifest.

use std::convert::Infallible;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Request, Response, Server};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const EDIT: &str = "my team's edits\n";
const UPDATED: &str = "from the update manifest\n";

struct Sandbox {
    temp: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir_all(temp.path().join("home")).unwrap();
        fs::create_dir_all(temp.path().join("repo")).unwrap();
        Self { temp }
    }

    fn repo(&self, path: &str) -> PathBuf {
        self.temp.path().join("repo").join(path)
    }

    /// Runs `codemod ai <args> --project --format json`; returns its output.
    fn ai(&self, args: &[&str]) -> Value {
        let home = self.temp.path().join("home");
        let output = Command::new(env!("CARGO_BIN_EXE_codemod"))
            .arg("ai")
            .args(args)
            .args(["--project", "--no-interactive", "--format", "json"])
            .current_dir(self.temp.path().join("repo"))
            .env("CI", "1")
            .env("NO_COLOR", "1")
            .env("DO_NOT_TRACK", "1")
            .env("CODEMOD_REGISTRY_URL", "http://127.0.0.1:9")
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("APPDATA", &home)
            .env("LOCALAPPDATA", &home)
            .env(
                "CODEMOD_AGENT_UPDATE_LOCK_PATH",
                self.temp.path().join("update.lock"),
            )
            .env("NO_PROXY", "127.0.0.1")
            .env_remove("CODEMOD_AUTH_TOKEN")
            .env_remove("CODEMOD_AI_UPDATE_MANIFEST_PUBLIC_KEYS")
            .env_remove("RUST_LOG")
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        assert!(output.status.success(), "{args:?}\n{stdout}\n{stderr}");
        serde_json::from_str(&stdout).unwrap_or_else(|error| panic!("{error}\n{stdout}\n{stderr}"))
    }

    fn install(&self, harness: &str) -> Value {
        self.ai(&[
            "--harness",
            harness,
            "--sdk-migration",
            "--update-source",
            "local",
        ])
    }

    fn update(&self, manifest_url: &str) -> Value {
        self.ai(&[
            "update",
            "--harness",
            "cursor",
            "--allow-unsigned-manifest",
            "--update-source",
            manifest_url,
        ])
    }
}

/// Serves a manifest with one component at a newer version, and its payload.
fn serve_update(runtime: &tokio::runtime::Runtime, id: &str, kind: &str, file: &str) -> String {
    let payload = if file.ends_with(".tar") {
        // An archive with only the skill's SKILL.md.
        let mut archive = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_size(UPDATED.len() as u64);
        header.set_mode(0o644);
        archive
            .append_data(&mut header, "SKILL.md", UPDATED.as_bytes())
            .unwrap();
        archive.into_inner().unwrap()
    } else {
        UPDATED.as_bytes().to_vec()
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let manifest = serde_json::to_vec(&json!({
        "schemaVersion": "1",
        "components": [{
            "id": id,
            "kind": kind,
            "version": "99.0.0",
            "checksumSha256": format!("{:x}", Sha256::digest(&payload)),
            "sourceUrl": format!("{base}/{file}"),
        }],
    }))
    .unwrap();
    let _guard = runtime.enter();
    let server = Server::from_tcp(listener)
        .unwrap()
        .serve(make_service_fn(move |_| {
            let (manifest, payload) = (manifest.clone(), payload.clone());
            async move {
                Ok::<_, Infallible>(service_fn(move |request: Request<Body>| {
                    let body = if request.uri().path() == "/manifest" {
                        manifest.clone()
                    } else {
                        payload.clone()
                    };
                    async move { Ok::<_, Infallible>(Response::new(Body::from(body))) }
                }))
            }
        }));
    runtime.spawn(server);
    format!("{base}/manifest")
}

fn applied(output: &Value) -> u64 {
    output["update_policy"]["auto_safe_apply"]["applied"]
        .as_u64()
        .unwrap_or_else(|| panic!("no auto-safe result: {output:#}"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn an_update_to_one_component_keeps_an_edit_to_another() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let manifest = serve_update(&runtime, "command:codemod", "command", "codemod.md");
    // What runs after the update: setup again, or removing the skill.
    for remove in [false, true] {
        let sandbox = Sandbox::new();
        sandbox.install("cursor");
        let command = sandbox.repo(".cursor/commands/codemod.md");
        let edited = sandbox.repo(".cursor/skills/sdk-migration/SKILL.md");
        assert!(command.is_file() && edited.is_file());
        fs::write(&edited, EDIT).unwrap();

        assert_eq!(applied(&sandbox.update(&manifest)), 1);
        assert_eq!(read(&command), UPDATED);
        assert_eq!(read(&edited), EDIT);

        if remove {
            sandbox.ai(&["--harness", "cursor", "--remove", "sdk-migration"]);
        } else {
            // The updated file is Codemod's own: setup refreshes it.
            sandbox.install("cursor");
            assert_ne!(read(&command), UPDATED);
        }
        assert!(edited.is_file(), "remove={remove}: the edit was deleted");
        assert_eq!(read(&edited), EDIT, "remove={remove}");
    }
}

#[test]
fn a_skill_archive_keeps_an_edit_to_a_file_it_did_not_write() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let manifest = serve_update(&runtime, "sdk-migration", "skill", "sdk-migration.tar");
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let skill = sandbox.repo(".cursor/skills/sdk-migration/SKILL.md");
    let edited = sandbox.repo(".cursor/skills/sdk-migration/commands/sdk-migration.md");
    fs::write(&edited, EDIT).unwrap();

    assert_eq!(applied(&sandbox.update(&manifest)), 1);
    assert_eq!(read(&skill), UPDATED);

    sandbox.ai(&["--harness", "cursor", "--remove", "sdk-migration"]);
    assert!(!skill.exists(), "the updated file is Codemod's own");
    assert!(edited.is_file(), "the edit was deleted");
    assert_eq!(read(&edited), EDIT);
}
