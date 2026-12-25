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
/// `agents/openai.yaml` as codemod 2.1.0 to 2.2.1 wrote it for every agent.
const RELEASED_OPENAI_YAML: &str = r#"interface:
  display_name: "SDK Migration Codemods"
  short_description: "Plan, build, test, and publish SDK version-migration codemods"
  default_prompt: "Use $sdk-migration to plan, build, test, and publish public Codemod packages for an SDK upgrade. I already ran npx codemod login. Source version, target version, and changelog/migration guide: $ARGUMENTS"
"#;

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
        self.update_with(manifest_url, &[])
    }

    fn update_with(&self, manifest_url: &str, extra: &[&str]) -> Value {
        let mut args = vec![
            "update",
            "--harness",
            "cursor",
            "--allow-unsigned-manifest",
            "--update-source",
            manifest_url,
        ];
        args.extend(extra);
        self.ai(&args)
    }
}

/// Serves a manifest with one component at a newer version, and its payload.
fn serve_update(runtime: &tokio::runtime::Runtime, id: &str, kind: &str, file: &str) -> String {
    serve_version(runtime, id, kind, file, "99.0.0", UPDATED)
}

fn serve_version(
    runtime: &tokio::runtime::Runtime,
    id: &str,
    kind: &str,
    file: &str,
    version: &str,
    content: &str,
) -> String {
    let payload = if file.ends_with(".tar") {
        // `skill.tar` has only the skill's SKILL.md, `full.tar` more files.
        let files: &[&str] = if file == "full.tar" {
            &["SKILL.md", "commands/sdk-migration.md", "notes.md"]
        } else {
            &["SKILL.md"]
        };
        let mut archive = tar::Builder::new(Vec::new());
        for path in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            archive
                .append_data(&mut header, path, content.as_bytes())
                .unwrap();
        }
        archive.into_inner().unwrap()
    } else {
        content.as_bytes().to_vec()
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let manifest = serde_json::to_vec(&json!({
        "schemaVersion": "1",
        "components": [{
            "id": id,
            "kind": kind,
            "version": version,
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

/// The update was skipped, and the output names the component and the file.
fn assert_skipped(output: &Value, id: &str, file: &str, reason: &str) {
    let apply = &output["update_policy"]["auto_safe_apply"];
    assert_eq!(apply["applied"], 0, "{output:#}");
    assert_eq!(apply["skipped"], 1, "{output:#}");
    assert_eq!(apply["failed"], 0, "{output:#}");
    assert_eq!(apply["components"][0]["reason"], reason, "{output:#}");
    let warnings = output["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|warning| {
            let warning = warning.as_str().unwrap();
            warning.contains(id) && warning.contains(file)
        }),
        "{output:#}"
    );
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn an_offline_periodic_check_keeps_a_newer_installed_skill() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let skill = sandbox.repo(".cursor/skills/codemod/SKILL.md");
    // An update's manifest is authoritative even if SKILL.md has the old
    // marker, as a published update can retain the bundled frontmatter.
    let remote = format!("{}\n{UPDATED}", read(&skill));
    let newer = serve_version(&runtime, "codemod", "skill", "skill.md", "99.0", &remote);
    assert_eq!(applied(&sandbox.update(&newer)), 1);
    for version in ["98", "99.0-rc.1", "99.0.0"] {
        let not_newer = serve_version(&runtime, "codemod", "skill", "skill.md", version, EDIT);
        assert_eq!(applied(&sandbox.update(&not_newer)), 0);
    }

    for version in ["99.0", "unknown"] {
        let state_path = sandbox.repo(".cursor/codemod/managed-install-state.json");
        let mut state: Value = serde_json::from_str(&read(&state_path)).unwrap();
        let recorded = state["components"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|entry| entry["id"] == "codemod")
            .unwrap();
        assert_eq!(recorded["version"], "99.0");
        recorded["version"] = json!(version);
        fs::write(state_path, serde_json::to_vec(&state).unwrap()).unwrap();
        for flags in [&[][..], &["--update-check"][..]] {
            let mut args = vec![
                "--harness",
                "cursor",
                "--update-policy",
                "auto-safe",
                "--require-signed-manifest",
            ];
            args.extend(flags);
            let checked = sandbox.ai(&args);
            assert_eq!(read(&skill), remote);
            assert!(checked["update_policy"]["component_decisions"]
                .as_array()
                .is_some_and(|components| components.iter().any(|entry| {
                    entry["id"] == "codemod" && entry["local_version"] == version
                })));
        }
    }
}

#[test]
fn an_interrupted_update_tells_the_user_how_to_retry_without_claiming_the_file() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let skill = sandbox.repo(".cursor/skills/codemod/SKILL.md");
    let state = sandbox.repo(".cursor/codemod/managed-install-state.json");
    let before = read(&state);
    // The process could be interrupted after the write but before persisting
    // ownership. These bytes could also have been written by the user.
    fs::write(&skill, UPDATED).unwrap();
    let update = serve_update(&runtime, "codemod", "skill", "skill.md");
    let output = sandbox.update(&update);
    assert_skipped(&output, "codemod", "SKILL.md", "file_edited");
    assert!(output["warnings"]
        .to_string()
        .contains("move the file aside"));
    assert!(output["warnings"]
        .to_string()
        .contains("npx codemod ai update"));
    assert_eq!(read(&state), before);

    let saved = sandbox.repo("saved.md");
    fs::rename(&skill, &saved).unwrap();
    assert_eq!(applied(&sandbox.update(&update)), 1);
    assert_eq!(read(&skill), UPDATED);
    assert_eq!(read(&saved), UPDATED);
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
    let manifest = serve_update(&runtime, "sdk-migration", "skill", "skill.tar");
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

#[test]
fn setup_keeps_an_edited_openai_yaml_and_says_so() {
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let yaml = sandbox.repo(".cursor/skills/sdk-migration/agents/openai.yaml");
    fs::create_dir_all(yaml.parent().unwrap()).unwrap();
    let edited = format!("{RELEASED_OPENAI_YAML}policy:\n  allow_implicit_invocation: false\n");
    fs::write(&yaml, &edited).unwrap();

    let output = sandbox.install("cursor");
    assert!(yaml.is_file(), "the edited file was deleted");
    assert_eq!(read(&yaml), edited);
    let notes = output["notes"].to_string();
    assert!(notes.contains("openai.yaml"), "{output:#}");

    // An untouched copy from an earlier release goes, without a note.
    fs::write(&yaml, RELEASED_OPENAI_YAML).unwrap();
    let output = sandbox.install("cursor");
    assert!(!yaml.parent().unwrap().exists());
    assert!(!output["notes"].to_string().contains("openai.yaml"));
}

#[test]
fn antigravity_setup_keeps_the_openai_yaml_codex_uses() {
    let sandbox = Sandbox::new();
    sandbox.install("codex");
    let yaml = sandbox.repo(".agents/skills/sdk-migration/agents/openai.yaml");
    let shipped = read(&yaml);
    sandbox.install("antigravity");
    assert!(yaml.is_file(), "Codex's file was deleted");
    assert_eq!(read(&yaml), shipped);
}

#[test]
fn an_update_skips_a_component_that_was_edited() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let manifest = serve_update(&runtime, "command:codemod", "command", "codemod.md");
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let command = sandbox.repo(".cursor/commands/codemod.md");
    let state = sandbox.repo(".cursor/codemod/managed-install-state.json");
    let recorded = read(&state);
    fs::write(&command, EDIT).unwrap();

    // Again and again: a skipped edit is never recorded as Codemod's own.
    // `ai update --force` is only for its setup fallback.
    for extra in [&[][..], &[], &["--force"]] {
        let output = sandbox.update_with(&manifest, extra);
        assert_eq!(read(&command), EDIT);
        assert_skipped(&output, "command:codemod", "codemod.md", "file_edited");
        assert_eq!(read(&state), recorded);
    }

    // As the message says, `codemod ai --force` replaces the edit, and
    // updates apply again.
    sandbox.ai(&["--harness", "cursor", "--force", "--update-source", "local"]);
    assert_eq!(applied(&sandbox.update(&manifest)), 1);
    assert_eq!(read(&command), UPDATED);
    // Its own earlier update is not an edit.
    assert_eq!(applied(&sandbox.update(&manifest)), 1);
}

#[test]
fn an_update_never_writes_part_of_a_skill_with_an_edited_file() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let manifest = serve_update(&runtime, "sdk-migration", "skill", "full.tar");
    let names = ["SKILL.md", "commands/sdk-migration.md", "notes.md"];
    // `notes.md` is not one of the files setup wrote: the user made it.
    for (edited, reason) in [
        ("commands/sdk-migration.md", "file_edited"),
        ("notes.md", "file_not_recorded"),
    ] {
        let sandbox = Sandbox::new();
        sandbox.install("cursor");
        let root = sandbox.repo(".cursor/skills/sdk-migration");
        fs::write(root.join(edited), EDIT).unwrap();
        let before = names.map(|name| fs::read(root.join(name)).ok());

        let output = sandbox.update(&manifest);
        let after = names.map(|name| fs::read(root.join(name)).ok());
        assert_eq!(after, before, "{edited}: part of the skill was updated");
        assert_skipped(&output, "sdk-migration", edited, reason);
    }

    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let root = sandbox.repo(".cursor/skills/sdk-migration");
    for expected in [1, 0] {
        assert_eq!(applied(&sandbox.update(&manifest)), expected);
        for name in names {
            assert_eq!(read(&root.join(name)), UPDATED, "{name}");
        }
    }
}

#[test]
fn later_archives_can_update_unedited_files_added_by_an_earlier_archive() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let skill = sandbox.repo(".cursor/skills/codemod/SKILL.md");
    let notes = skill.with_file_name("notes.md");
    let original = read(&skill);
    let first = format!("{original}\nFirst update.\n");
    let second = format!("{original}\nSecond update.\n");
    let manifest = |version, content| {
        serve_version(&runtime, "codemod", "skill", "full.tar", version, content)
    };
    let update1 = manifest("99.0.0", &first);
    let update2 = manifest("100.0.0", &second);

    assert_eq!(applied(&sandbox.update(&update1)), 1);
    assert_eq!(read(&notes), first);
    // A local check also has to keep the fingerprints of the remote files
    // it did not write.
    sandbox.ai(&[
        "--harness",
        "cursor",
        "--update-check",
        "--update-source",
        "local",
    ]);
    assert_eq!(applied(&sandbox.update(&update2)), 1);
    assert_eq!(read(&notes), second);

    fs::write(&notes, EDIT).unwrap();
    let update3 = manifest("101.0.0", &first);
    assert_skipped(
        &sandbox.update(&update3),
        "codemod",
        "notes.md",
        "file_edited",
    );
    assert_eq!(read(&skill), second);
    assert_eq!(read(&notes), EDIT);
}

#[test]
fn a_failed_archive_does_not_record_partially_applied_files() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let skill = sandbox.repo(".cursor/skills/codemod/SKILL.md");
    let notes = skill.with_file_name("notes.md");
    let command = skill.with_file_name("commands").join("sdk-migration.md");
    let state = sandbox.repo(".cursor/codemod/managed-install-state.json");
    let before = read(&state);
    let original = read(&skill);
    fs::create_dir(&notes).unwrap();
    let update = serve_update(&runtime, "codemod", "skill", "full.tar");
    let failed = sandbox.update(&update);
    assert_eq!(
        failed["update_policy"]["auto_safe_apply"]["rolled_back"],
        true
    );
    assert_eq!(read(&skill), original);
    assert!(!command.exists());
    assert_eq!(read(&state), before);

    // An interrupted run can leave extra bytes without committed ownership.
    // Never claim an existing file just because it matches the next archive.
    fs::remove_dir(&notes).unwrap();
    fs::write(&notes, UPDATED).unwrap();
    assert_skipped(
        &sandbox.update(&update),
        "codemod",
        "notes.md",
        "file_not_recorded",
    );
    assert_eq!(read(&skill), original);
    assert_eq!(read(&state), before);
}

#[cfg(unix)]
#[test]
fn links_and_read_only_files_skip_the_whole_skill_update() {
    use std::os::unix::fs::{symlink, PermissionsExt};

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let update = serve_update(&runtime, "codemod", "skill", "full.tar");
    for (mode, file, reason) in [
        ("linked", "SKILL.md", "file_symlink"),
        ("dangling", "SKILL.md", "file_symlink"),
        ("read_only", "SKILL.md", "file_read_only"),
        ("linked_skill", "SKILL.md", "file_in_symlinked_directory"),
        (
            "linked_companion",
            "sdk-migration.md",
            "file_in_symlinked_directory",
        ),
        ("read_only_dir", "SKILL.md", "file_in_read_only_directory"),
    ] {
        let sandbox = Sandbox::new();
        sandbox.install("cursor");
        let root = sandbox.repo(".cursor/skills/codemod");
        let skill = root.join("SKILL.md");
        let notes = root.join("notes.md");
        let original = read(&skill);
        let saved = sandbox.repo("saved");
        let link = match mode {
            "linked" | "dangling" => {
                fs::rename(&skill, &saved).unwrap();
                let destination = if mode == "linked" {
                    saved.clone()
                } else {
                    sandbox.repo("missing")
                };
                symlink(destination, &skill).unwrap();
                Some(skill.clone())
            }
            "read_only" => {
                fs::set_permissions(&skill, fs::Permissions::from_mode(0o444)).unwrap();
                None
            }
            "linked_skill" => {
                fs::rename(&root, &saved).unwrap();
                symlink(&saved, &root).unwrap();
                Some(root.clone())
            }
            "linked_companion" => {
                fs::create_dir(&saved).unwrap();
                let dir = root.join("commands");
                symlink(&saved, &dir).unwrap();
                Some(dir)
            }
            "read_only_dir" => {
                fs::set_permissions(&root, fs::Permissions::from_mode(0o555)).unwrap();
                None
            }
            _ => unreachable!(),
        };
        let output = sandbox.update(&update);
        if mode == "read_only_dir" {
            // Restore permissions before TempDir drops, even if the test fails.
            fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        }
        assert_skipped(&output, "codemod", file, reason);
        if let Some(link) = link {
            assert!(link.is_symlink(), "{mode}: replaced {}", link.display());
        }
        if mode == "dangling" {
            assert!(!skill.exists());
            assert_eq!(read(&saved), original);
        } else {
            assert_eq!(read(&skill), original);
        }
        assert!(!notes.exists(), "{mode}: applied part of the update");
        if mode == "linked_companion" {
            assert!(!saved.join("sdk-migration.md").exists());
        }
    }
}

#[cfg(unix)]
#[test]
fn a_symlinked_skills_root_still_supports_updates() {
    use std::os::unix::fs::symlink;

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let sandbox = Sandbox::new();
    sandbox.install("cursor");
    let root = sandbox.repo(".cursor/skills");
    let dotfiles = sandbox.repo("dotfiles");
    fs::rename(&root, &dotfiles).unwrap();
    symlink(&dotfiles, &root).unwrap();

    let update = serve_update(&runtime, "codemod", "skill", "full.tar");
    assert_eq!(applied(&sandbox.update(&update)), 1);
    assert!(root.is_symlink());
    assert_eq!(read(&dotfiles.join("codemod/SKILL.md")), UPDATED);
    assert_eq!(read(&dotfiles.join("codemod/notes.md")), UPDATED);
}

#[test]
fn setup_still_applies_an_update_to_the_files_it_just_wrote() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let manifest = serve_update(&runtime, "command:codemod", "command", "codemod.md");
    let sandbox = Sandbox::new();
    // The second run rewrites the file first, so it no longer matches what
    // the state recorded after the first.
    for _ in 0..2 {
        let output = sandbox.ai(&[
            "--harness",
            "cursor",
            "--allow-unsigned-manifest",
            "--update-source",
            &manifest,
        ]);
        assert_eq!(applied(&output), 1, "{output:#}");
        assert_eq!(read(&sandbox.repo(".cursor/commands/codemod.md")), UPDATED);
    }
}
