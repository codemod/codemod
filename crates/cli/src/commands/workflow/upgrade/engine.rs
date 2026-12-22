//! `codemod workflow upgrade`: run the embedded upgrade workflow
//! (workflow.ts next to this file) on the package, so every change goes
//! through the engine: a dry-run diff, one commit, exit code 2 when a
//! package is blocked. The translator is the same as `--legacy`'s: the
//! workflow calls it through `planUpgrade()` of `codemod/compat`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use butterflow_core::structured_log::OutputFormat;
use codemod_workflow::Ending;
use console::style;
use serde_json::{json, Value};

use super::Command;
use crate::engine::create_registry_client;
use crate::workflow_exec::{self, ExecRequest, ExecSettings, RunFlags};

/// The upgrade workflow, pinned to this CLI: the translator it calls is in
/// the binary.
const WORKFLOW: &str = include_str!("workflow.ts");

pub(super) async fn handler(args: &Command, telemetry: crate::TelemetrySenderMutex) -> Result<()> {
    let path = match &args.path {
        Some(path) => path.clone(),
        None => std::env::current_dir()?,
    };
    // The directory's links resolved, not the file's: a linked workflow is
    // the planner's to refuse, not to swap for the file it points to.
    let missing = || anyhow!("{} does not exist", path.display());
    let path = match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) if path.symlink_metadata().is_ok() => {
            let parent = if parent.as_os_str().is_empty() {
                Path::new(".")
            } else {
                parent
            };
            parent.canonicalize().map_err(|_| missing())?.join(name)
        }
        _ => path.canonicalize().map_err(|_| missing())?,
    };
    let (target, file) = target_of(&path);
    let mut params = HashMap::new();
    params.insert("keepYaml".to_string(), json!(args.keep_yaml));
    if let Some(file) = file {
        params.insert("file".to_string(), json!(file));
    }

    // Running the command is the go-ahead; --dry-run is the preview.
    let flags = RunFlags {
        no_interactive: true,
        format: args.format,
        ..RunFlags::default()
    };
    let registry = create_registry_client(None)?;
    let outcome = workflow_exec::start(ExecRequest {
        workflow: workflow_file()?,
        target: target.clone(),
        params,
        name: Some("workflow upgrade".to_string()),
        dry_run: args.dry_run,
        settings: ExecSettings {
            approve_all: true,
            // The CLI's own workflow.
            trusted: true,
            // Written for this engine; it has no codemod.yaml to say so, and
            // the compatibility notice would tell the user to upgrade it.
            compat: Some(false),
            // print_outcome below says what the output means.
            show_output: false,
            // The Rust upgrade never checked for uncommitted changes.
            allow_dirty: true,
            ..flags.settings(Default::default(), registry, &telemetry)
        },
    })
    .await?;
    if args.format == OutputFormat::Text {
        print_outcome(&outcome.report.ending, &target, args.dry_run);
    }
    outcome.result()
}

/// The target to run on, and for a workflow file its path in it: the file's
/// package (the nearest directory up with a codemod.yaml), else its directory.
fn target_of(path: &Path) -> (PathBuf, Option<String>) {
    if !path.is_symlink() && path.is_dir() {
        return (path.to_path_buf(), None);
    }
    let parent = path.parent().unwrap_or(Path::new("/"));
    let package = parent
        .ancestors()
        .find(|dir| dir.join("codemod.yaml").is_file())
        .unwrap_or(parent);
    // Give every named file to the planner, which refuses symlinks before
    // deciding whether the file needs conversion.
    let relative = path
        .strip_prefix(package)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    (package.to_path_buf(), Some(relative))
}

/// The embedded workflow on disk, where a paused run can be resumed from.
fn workflow_file() -> Result<PathBuf> {
    let dir = dirs::data_dir()
        .ok_or_else(|| anyhow!("Could not find the data directory"))?
        .join("codemod")
        .join("cache")
        .join("upgrade")
        .join(crate::CLI_VERSION);
    let file = dir.join("workflow.ts");
    if std::fs::read_to_string(&file).ok().as_deref() != Some(WORKFLOW) {
        std::fs::create_dir_all(&dir).with_context(|| format!("cannot write {}", dir.display()))?;
        std::fs::write(&file, WORKFLOW)
            .with_context(|| format!("cannot write {}", file.display()))?;
    }
    Ok(file)
}

/// What was upgraded, or why nothing was, from the workflow's output.
fn print_outcome(ending: &Ending, target: &Path, dry_run: bool) {
    match ending {
        Ending::Succeeded(output) => {
            let upgraded = output["upgraded"].as_array().cloned().unwrap_or_default();
            let modules = output["modules"].as_array().cloned().unwrap_or_default();
            let engine_set = output["engine"].as_array().is_some_and(|set| {
                set.iter()
                    .any(|p| p["engine"].is_string() || p["incomplete"].as_bool() == Some(true))
            });
            let changed = modules.iter().any(|file| {
                !strings(&file["changes"]).is_empty() || !strings(&file["todos"]).is_empty()
            });
            if upgraded.is_empty() && !changed && !engine_set {
                println!(
                    "Nothing to upgrade: no workflow.yaml, and no imports of codemod modules that moved, in {}",
                    target.display()
                );
                return;
            }
            for package in &upgraded {
                print_package(package, upgraded.len() > 1);
            }
            print_modules(&modules);
            print_engine(&output["engine"]);
            if dry_run || upgraded.is_empty() {
                return;
            }
            let validate = if upgraded.len() == 1 {
                match upgraded[0]["package"].as_str() {
                    Some(name) if name != "." => target.join(name).display().to_string(),
                    _ => target.display().to_string(),
                }
            } else {
                "<package>".to_string()
            };
            println!("\nCheck the result with: codemod workflow validate -w {validate}");
            super::types_hint(target);
        }
        Ending::FailedWithOutput { output, .. } => {
            if let Some(unreadable) = output["unreadable"]
                .as_array()
                .filter(|files| !files.is_empty())
            {
                for file in unreadable {
                    eprintln!(
                        "{} {} cannot be upgraded: {}",
                        style("✗").red(),
                        file["path"].as_str().unwrap_or_default(),
                        file["error"].as_str().unwrap_or("could not read the file"),
                    );
                }
                let upgraded = output["upgraded"].as_array().map_or(&[][..], Vec::as_slice);
                for package in upgraded {
                    print_package(package, upgraded.len() > 1);
                }
                print_modules(output["modules"].as_array().map_or(&[][..], Vec::as_slice));
                print_engine(&output["engine"]);
            }
            for blocked in output["blocked"].as_array().into_iter().flatten() {
                eprintln!(
                    "{} {} cannot be upgraded:",
                    style("✗").red(),
                    blocked["package"].as_str().unwrap_or(".")
                );
                for problem in strings(&blocked["problems"]) {
                    eprintln!("  - {problem}");
                }
            }
            for collision in output["collisions"].as_array().into_iter().flatten() {
                eprintln!(
                    "{} {} would be written by {}",
                    style("✗").red(),
                    collision["path"].as_str().unwrap_or_default(),
                    strings(&collision["packages"]).join(" and ")
                );
            }
            for path in strings(&output["unselected"]) {
                eprintln!(
                    "{} {path} cannot be changed: the upgrade does not select it (it is ignored by a .gitignore, or is a link)",
                    style("✗").red()
                );
            }
        }
        _ => {}
    }
}

fn print_package(package: &Value, named: bool) {
    if named {
        println!(
            "{}",
            style(package["package"].as_str().unwrap_or(".")).bold()
        );
    }
    for converted in package["converted"].as_array().into_iter().flatten() {
        println!(
            "{} {} -> {}",
            style("✓").green(),
            converted["from"].as_str().unwrap_or_default(),
            converted["to"].as_str().unwrap_or_default()
        );
    }
    for note in strings(&package["notes"]) {
        println!("  {} {note}", style("↻").cyan());
    }
    for warning in strings(&package["warnings"]) {
        println!("  {} {warning}", style("!").yellow());
    }
    if package["manifest"].as_bool() == Some(true) {
        println!("{} updated codemod.yaml", style("✓").green());
    }
}

/// The files whose imports moved to 2.1's module layout, and what a person
/// still has to look at.
fn print_modules(modules: &[Value]) {
    for file in modules {
        let changes = strings(&file["changes"]);
        if !changes.is_empty() {
            println!(
                "{} {}: {}",
                style("✓").green(),
                file["path"].as_str().unwrap_or_default(),
                changes.join("; ")
            );
        }
        for todo in strings(&file["todos"]) {
            println!("  {} TODO: {todo}", style("!").yellow());
        }
    }
}

/// Which packages are now on the 2.2 API (`engine: "2.2"` in codemod.yaml),
/// and which stay in 2.1 compatibility mode.
fn print_engine(engine: &Value) {
    for package in engine.as_array().into_iter().flatten() {
        let name = package["package"].as_str().unwrap_or(".");
        if package["engine"].as_str().is_some() {
            println!(
                "{} {name}: engine \"2.2\" in {}codemod.yaml, so it runs on the 2.2 API",
                style("✓").green(),
                if package["created"].as_bool() == Some(true) {
                    "a new "
                } else {
                    ""
                }
            );
        } else if package["incomplete"].as_bool() == Some(true) {
            println!(
                "  {} {name}: some files could not be upgraded; engine unchanged. Fix the errors and rerun upgrade",
                style("!").yellow(),
            );
        } else if let Some(todos) = package["compat"].as_u64().filter(|n| *n > 0) {
            println!(
                "  {} {name} stays in 2.1 compatibility mode until its {todos} TODO{} are done; then add engine: \"2.2\" to its codemod.yaml",
                style("!").yellow(),
                if todos == 1 { "" } else { "s" }
            );
        }
    }
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}
