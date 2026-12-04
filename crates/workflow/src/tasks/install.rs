//! `dependencies().install(options)` of `codemod/deps`: install with the
//! repository's package manager at the target's root.
//!
//! The manager is found the way `dependencies().packageManager` finds it
//! (`codemod_deps::project`). The install refreshes the lockfile the
//! repository keeps (or, `frozen`, checks it as CI does) and overrides none
//! of the repository's settings. A change it makes to the manager's own
//! config files fails the step unless `allowConfigChanges` is set: such a
//! change can relax a policy of the repository (pnpm adds a release newer
//! than `minimumReleaseAge` to `minimumReleaseAgeExclude`).
//!
//! It is meant for every ecosystem `codemod/deps` reads; the npm family is
//! the one it knows now. A manager is one arm of [`Tool`].

use std::path::Path;

use butterflow_runners::direct_runner::DirectRunner;
use butterflow_runners::Runner;
use codemod_deps::project::{self, PackageManager, PackageManagerName, Project};
use serde::Deserialize;
use serde_json::{json, Value};

use super::shell::{failure, step_log};
use super::{block_on, child_env, not_approved, TaskContext, TaskError, TaskOutcome, TaskResult};
use crate::interaction::{Approval, Decision};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    #[serde(default)]
    frozen: bool,
    #[serde(default)]
    allow_config_changes: bool,
}

/// The config files of the managers, at the target's root: what an install
/// may change besides the lockfile and `node_modules`.
const CONFIG_FILES: [&str; 6] = [
    "package.json",
    "pnpm-workspace.yaml",
    ".npmrc",
    ".yarnrc.yml",
    ".yarnrc",
    "bunfig.toml",
];

/// A package manager, as installs run it. Adding one is an arm in each
/// method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    Npm,
    Pnpm,
    /// Yarn 1.
    YarnClassic,
    /// Yarn 2 and later.
    Yarn,
    Bun,
}

impl Tool {
    /// The tool for `manager`; Yarn by major version.
    fn of(manager: PackageManagerName, yarn_berry: bool) -> Self {
        match manager {
            PackageManagerName::Npm => Self::Npm,
            PackageManagerName::Pnpm => Self::Pnpm,
            PackageManagerName::Yarn if yarn_berry => Self::Yarn,
            PackageManagerName::Yarn => Self::YarnClassic,
            PackageManagerName::Bun => Self::Bun,
        }
    }

    fn program(self) -> &'static str {
        match self {
            Self::Npm => "npm",
            Self::Pnpm => "pnpm",
            Self::YarnClassic | Self::Yarn => "yarn",
            Self::Bun => "bun",
        }
    }

    /// The install: one that refreshes the lockfile, or (`frozen`) the one
    /// CI runs, which fails when the lockfile is behind the manifests.
    fn install(self, frozen: bool) -> &'static str {
        match (self, frozen) {
            (Self::Pnpm, false) => "pnpm install --no-frozen-lockfile",
            (Self::Pnpm, true) => "pnpm install --frozen-lockfile",
            (Self::Npm, false) => "npm install",
            (Self::Npm, true) => "npm ci",
            (Self::Yarn, false) => "yarn install --no-immutable",
            (Self::Yarn, true) => "yarn install --immutable",
            (Self::YarnClassic, false) => "yarn install --no-frozen-lockfile",
            (Self::YarnClassic, true) => "yarn install --frozen-lockfile",
            (Self::Bun, false) => "bun install",
            (Self::Bun, true) => "bun install --frozen-lockfile",
        }
    }

    /// The lockfile it keeps, for messages.
    fn lockfile(self) -> &'static str {
        match self {
            Self::Npm => "package-lock.json",
            Self::Pnpm => "pnpm-lock.yaml",
            Self::YarnClassic | Self::Yarn => "yarn.lock",
            Self::Bun => "bun.lock",
        }
    }
}

pub(crate) fn run(task: &TaskContext<'_>, request: Request) -> TaskResult {
    let run = task.run;
    if run.dry_run {
        task.log("skipped: nothing is installed in a dry run");
        return Ok(TaskOutcome::new(json!({ "skipped": true })));
    }
    let root = if run.target.is_file() {
        run.target.parent().unwrap_or(&run.target)
    } else {
        &run.target
    };
    let (manager, lockfile) = manager_at(root)?;
    let yarn_berry = manager.name == PackageManagerName::Yarn && yarn_berry(root, &manager);
    let tool = Tool::of(manager.name, yarn_berry);
    let command = tool.install(request.frozen);

    match task.approve(&Approval::ShellCommand {
        command: command.to_string(),
    }) {
        Decision::Approved => {}
        Decision::Denied => {
            return Err(TaskError::Failed(not_approved(
                task,
                "the shell command of the install",
            )))
        }
        Decision::Deferred => {
            return Err(TaskError::AwaitingApproval(format!(
                "approve running: {command}"
            )))
        }
    }

    let env = child_env(task);
    let runner = || {
        DirectRunner::with_quiet(true)
            .with_cancel(std::sync::Arc::clone(&task.cancel))
            .with_cwd(root.to_path_buf())
    };
    let canceled = |e: butterflow_models::Error| match e {
        butterflow_models::Error::Canceled => TaskError::Canceled,
        other => TaskError::Failed(other.to_string()),
    };

    let program = tool.program();
    let asked = format!("{program} --version");
    let output = block_on(runner().run_command(&asked, &env, None)).map_err(canceled)?;
    let installed = (output.exit_code == 0)
        .then(|| version_in(&output.stdout))
        .flatten()
        .ok_or_else(|| {
            let how = if output.exit_code == 0 {
                "printed no version".to_string()
            } else {
                format!("exited {}", output.exit_code)
            };
            format!(
                "{program} isn't installed here (`{asked}` {how}): install it, or enable corepack, and run again"
            )
        })?;
    check_version(&manager, tool, &installed)?;

    let before = snapshot(root);
    let output =
        block_on(runner().run_command(command, &env, Some(step_log(task)))).map_err(canceled)?;
    if output.exit_code != 0 {
        let why = failure(task, &output);
        return Err(TaskError::Failed(if request.frozen {
            format!("the frozen install failed: the lockfile is behind the manifests, or the install could not finish (its output says which). `{command}` {why}")
        } else {
            format!("`{command}` {why}")
        }));
    }

    let changes = config_changes(&before, &snapshot(root));
    if !changes.is_empty() {
        let message = describe_changes(&changes);
        if !request.allow_config_changes {
            return Err(TaskError::Failed(format!("{message}\n{CONFIG_ADVICE}")));
        }
        for line in message.lines() {
            task.log(line);
        }
    }
    Ok(TaskOutcome::new(json!({
        "manager": manager.name.as_str(),
        "version": installed,
        "lockfile": lockfile,
        "command": command,
        "frozen": request.frozen,
        "configChanges": changes.iter().map(ConfigChange::to_json).collect::<Vec<_>>(),
    })))
}

/// The package manager at `root`, and its lockfile; an error that says what
/// is missing when the install cannot run there.
fn manager_at(root: &Path) -> Result<(PackageManager, String), String> {
    let text = std::fs::read_to_string(root.join("package.json")).map_err(|_| {
        "the target has no package.json at its root: run the workflow at the workspace root"
            .to_string()
    })?;
    // A manager `codemod/deps` doesn't know is named, not guessed past.
    if let Some(field) = serde_json::from_str::<Value>(text.trim_start_matches('\u{feff}'))
        .ok()
        .and_then(|json| json.get("packageManager")?.as_str().map(str::to_string))
    {
        let name = field.split('@').next().unwrap_or_default();
        if !matches!(name, "npm" | "pnpm" | "yarn" | "bun") {
            return Err(format!(
                "package.json declares packageManager \"{field}\", which install() doesn't support yet: npm, pnpm, yarn and bun"
            ));
        }
    }
    let present = project::present_root_files(root);
    let project = Project::read(&["package.json".to_string()], &present, &|path| {
        std::fs::read_to_string(root.join(path)).ok()
    });
    let manager = project.package_manager.ok_or(
        "the target has no package.json at its root: run the workflow at the workspace root",
    )?;
    let Some(lockfile) = manager.lockfile.clone() else {
        let name = manager.name.as_str();
        return Err(format!(
            "no lockfile at the target's root for {name} ({}): install() refreshes the lockfile the repository keeps, and doesn't create a lockfile the repo doesn't keep",
            Tool::of(manager.name, true).lockfile()
        ));
    };
    Ok((manager, lockfile))
}

/// Whether Yarn is 2 or later: by the version `packageManager` declares,
/// else by the lockfile's format (Yarn 2 writes `__metadata`).
fn yarn_berry(root: &Path, manager: &PackageManager) -> bool {
    match manager.version.as_deref().and_then(major) {
        Some(major) => major >= 2,
        None => std::fs::read_to_string(root.join("yarn.lock"))
            .is_ok_and(|text| text.lines().any(|line| line.starts_with("__metadata:"))),
    }
}

fn major(version: &str) -> Option<u64> {
    version.trim().split('.').next()?.parse().ok()
}

/// The version a `--version` printed: its last line, when it is one.
fn version_in(printed: &str) -> Option<String> {
    let line = printed
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())?;
    let line = line.strip_prefix('v').unwrap_or(line);
    line.starts_with(|c: char| c.is_ascii_digit())
        .then(|| line.to_string())
}

/// The installed manager must be the one the repository declares, so the
/// lockfile is written the way its CI reads it.
fn check_version(manager: &PackageManager, tool: Tool, installed: &str) -> Result<(), String> {
    let name = manager.name.as_str();
    let installed_bare = installed.split('+').next().unwrap_or(installed);
    if let Some(declared) = &manager.version {
        let declared_bare = declared.split('+').next().unwrap_or(declared);
        if declared_bare != installed_bare {
            return Err(format!(
                "package.json declares {name}@{declared} but `{name} --version` is {installed}: run with the declared version (corepack enable, or install {name}@{declared}) so the lockfile is written the way the repo's CI reads it"
            ));
        }
        return Ok(());
    }
    // Without a declared version, the Yarn command was picked by the
    // lockfile's format: the installed Yarn must write that format.
    if let (Tool::Yarn | Tool::YarnClassic, Some(major)) = (tool, major(installed_bare)) {
        let written = if tool == Tool::Yarn {
            "Yarn 2 or later"
        } else {
            "Yarn 1"
        };
        if (major >= 2) != (tool == Tool::Yarn) {
            return Err(format!(
                "yarn.lock is written by {written} but `yarn --version` is {installed}: declare the version in package.json's packageManager, or install the Yarn that wrote the lockfile, and run again"
            ));
        }
    }
    Ok(())
}

/// The config files' text, by name; `None` for one that is absent.
fn snapshot(root: &Path) -> Vec<(&'static str, Option<String>)> {
    CONFIG_FILES
        .iter()
        .map(|file| (*file, std::fs::read_to_string(root.join(file)).ok()))
        .collect()
}

#[derive(Debug, PartialEq)]
struct ConfigChange {
    file: String,
    added: Vec<String>,
    removed: Vec<String>,
}

impl ConfigChange {
    fn to_json(&self) -> Value {
        json!({ "file": self.file, "added": self.added, "removed": self.removed })
    }
}

/// The lines each config file gained and lost: trimmed at the end, blank
/// lines left out, compared as sets.
fn config_changes(
    before: &[(&'static str, Option<String>)],
    after: &[(&'static str, Option<String>)],
) -> Vec<ConfigChange> {
    let lines = |text: &Option<String>| -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        text.as_deref()
            .unwrap_or_default()
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.trim().is_empty())
            .filter(|line| seen.insert(line.to_string()))
            .map(str::to_string)
            .collect()
    };
    before
        .iter()
        .zip(after)
        .filter(|((_, old), (_, new))| old != new)
        .filter_map(|((file, old), (_, new))| {
            let (old, new) = (lines(old), lines(new));
            let added: Vec<String> = new.iter().filter(|l| !old.contains(l)).cloned().collect();
            let removed: Vec<String> = old.iter().filter(|l| !new.contains(l)).cloned().collect();
            (!added.is_empty() || !removed.is_empty()).then(|| ConfigChange {
                file: file.to_string(),
                added,
                removed,
            })
        })
        .collect()
}

/// What to do about changed config files, when they fail the step.
const CONFIG_ADVICE: &str = "That can relax a repo policy (pnpm adds a release newer than minimumReleaseAge to minimumReleaseAgeExclude): review the change, then keep it or pin an older version. Pass install({ allowConfigChanges: true }) to accept such changes";

/// The change to config files: each file, and its lines added and removed.
fn describe_changes(changes: &[ConfigChange]) -> String {
    let files: Vec<&str> = changes.iter().map(|c| c.file.as_str()).collect();
    let mut message = format!("the install changed {}:", files.join(", "));
    for change in changes {
        message.push_str(&format!("\n{}", change.file));
        for line in &change.added {
            message.push_str(&format!("\n+ {line}"));
        }
        for line in &change.removed {
            message.push_str(&format!("\n- {line}"));
        }
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manager(name: PackageManagerName, version: Option<&str>) -> PackageManager {
        PackageManager {
            name,
            version: version.map(str::to_string),
            lockfile: None,
            detected_from: "packageManager",
        }
    }

    #[test]
    fn each_manager_has_a_refresh_and_a_frozen_install() {
        use PackageManagerName::*;
        let cases = [
            (
                Tool::of(Pnpm, false),
                "pnpm install --no-frozen-lockfile",
                "pnpm install --frozen-lockfile",
            ),
            (Tool::of(Npm, false), "npm install", "npm ci"),
            (
                Tool::of(Yarn, true),
                "yarn install --no-immutable",
                "yarn install --immutable",
            ),
            (
                Tool::of(Yarn, false),
                "yarn install --no-frozen-lockfile",
                "yarn install --frozen-lockfile",
            ),
            (
                Tool::of(Bun, false),
                "bun install",
                "bun install --frozen-lockfile",
            ),
        ];
        for (tool, refresh, frozen) in cases {
            assert_eq!(tool.install(false), refresh);
            assert_eq!(tool.install(true), frozen);
            assert!(refresh.starts_with(tool.program()));
        }
    }

    #[test]
    fn yarn_is_picked_by_its_declared_major_then_by_the_lockfile() {
        let dir = tempfile::tempdir().unwrap();
        let yarn = |version| manager(PackageManagerName::Yarn, version);
        assert!(yarn_berry(dir.path(), &yarn(Some("4.5.0"))));
        assert!(!yarn_berry(dir.path(), &yarn(Some("1.22.22"))));
        std::fs::write(dir.path().join("yarn.lock"), "# yarn lockfile v1\n").unwrap();
        assert!(!yarn_berry(dir.path(), &yarn(None)));
        std::fs::write(dir.path().join("yarn.lock"), "__metadata:\n  version: 8\n").unwrap();
        assert!(yarn_berry(dir.path(), &yarn(None)));
    }

    #[test]
    fn the_installed_version_must_be_the_declared_one() {
        let pnpm = manager(PackageManagerName::Pnpm, Some("9.12.0"));
        assert!(check_version(&pnpm, Tool::Pnpm, "9.12.0").is_ok());
        assert!(check_version(&pnpm, Tool::Pnpm, "9.12.0+sha512.abc").is_ok());
        let error = check_version(&pnpm, Tool::Pnpm, "10.1.0").unwrap_err();
        assert_eq!(
            error,
            "package.json declares pnpm@9.12.0 but `pnpm --version` is 10.1.0: run with the declared version (corepack enable, or install pnpm@9.12.0) so the lockfile is written the way the repo's CI reads it"
        );
        let undeclared = manager(PackageManagerName::Pnpm, None);
        assert!(check_version(&undeclared, Tool::Pnpm, "10.1.0").is_ok());
        let yarn = manager(PackageManagerName::Yarn, None);
        assert!(check_version(&yarn, Tool::YarnClassic, "4.1.0")
            .unwrap_err()
            .contains("yarn.lock is written by Yarn 1"));
    }

    #[test]
    fn a_version_is_the_last_line_printed() {
        assert_eq!(version_in("9.12.0\n").as_deref(), Some("9.12.0"));
        assert_eq!(
            version_in("! Corepack is about to download\n4.5.0\n").as_deref(),
            Some("4.5.0")
        );
        assert_eq!(version_in("v1.1.30").as_deref(), Some("1.1.30"));
        assert_eq!(version_in("command not found"), None);
        assert_eq!(version_in(""), None);
    }

    #[test]
    fn config_changes_are_lines_added_and_removed() {
        let before = vec![
            ("package.json", Some("{\n  \"a\": 1\n}\n".to_string())),
            (
                "pnpm-workspace.yaml",
                Some("minimumReleaseAge: 1440\n".to_string()),
            ),
            (".npmrc", None),
        ];
        let after = vec![
            ("package.json", Some("{\n  \"a\": 1   \n}\n\n".to_string())),
            (
                "pnpm-workspace.yaml",
                Some(
                    "minimumReleaseAge: 1440\nminimumReleaseAgeExclude:\n  - next@16.0.1\n"
                        .to_string(),
                ),
            ),
            (".npmrc", Some("x=1\n".to_string())),
        ];
        let changes = config_changes(&before, &after);
        assert_eq!(
            changes,
            vec![
                ConfigChange {
                    file: "pnpm-workspace.yaml".into(),
                    added: vec!["minimumReleaseAgeExclude:".into(), "  - next@16.0.1".into()],
                    removed: vec![],
                },
                ConfigChange {
                    file: ".npmrc".into(),
                    added: vec!["x=1".into()],
                    removed: vec![],
                },
            ]
        );
        let message = describe_changes(&changes);
        assert_eq!(
            message,
            "the install changed pnpm-workspace.yaml, .npmrc:\npnpm-workspace.yaml\n+ minimumReleaseAgeExclude:\n+   - next@16.0.1\n.npmrc\n+ x=1"
        );
    }

    #[test]
    fn the_target_needs_a_root_package_json_and_lockfile() {
        let dir = tempfile::tempdir().unwrap();
        let error = manager_at(dir.path()).unwrap_err();
        assert!(error.contains("no package.json at its root"), "{error}");
        std::fs::write(
            dir.path().join("package.json"),
            r#"{ "packageManager": "pnpm@9.12.0" }"#,
        )
        .unwrap();
        let error = manager_at(dir.path()).unwrap_err();
        assert!(
            error.starts_with("no lockfile at the target's root for pnpm (pnpm-lock.yaml)"),
            "{error}"
        );
        std::fs::write(
            dir.path().join("pnpm-lock.yaml"),
            "lockfileVersion: '9.0'\n",
        )
        .unwrap();
        let (manager, lockfile) = manager_at(dir.path()).unwrap();
        assert_eq!(manager.name, PackageManagerName::Pnpm);
        assert_eq!(lockfile, "pnpm-lock.yaml");
        std::fs::write(
            dir.path().join("package.json"),
            r#"{ "packageManager": "deno@2.0.0" }"#,
        )
        .unwrap();
        assert!(manager_at(dir.path())
            .unwrap_err()
            .contains("doesn't support yet"));
    }
}
