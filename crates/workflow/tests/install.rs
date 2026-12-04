//! `dependencies().install()`: the repository's package manager, run at
//! the target's root. The managers here are small scripts put first on PATH
//! (alone in this binary, as that changes the process environment); each
//! reads what to do from files in the target, so nothing reaches a registry.

#![cfg(unix)]

mod common;

use std::path::PathBuf;
use std::sync::OnceLock;

use codemod_workflow::TestPlan;
use common::{output, Harness};
use serde_json::{json, Value};

/// A fake manager: `--version` prints `.fake-version` (or fails without
/// it); an install logs its arguments to `.fake-log`, fails when
/// `.fake-fail` exists, and appends `.fake-config` to pnpm-workspace.yaml.
const FAKE: &str = r#"#!/bin/sh
if [ "$1" = "--version" ]; then
  if [ -f .fake-version ]; then cat .fake-version; exit 0; fi
  echo "$(basename "$0"): command not found" >&2; exit 127
fi
echo "$(basename "$0") $*" >> .fake-log
echo "installing with $(basename "$0")"
if [ -f .fake-fail ]; then echo "ERR_PNPM_OUTDATED_LOCKFILE Cannot install with frozen-lockfile" >&2; exit 1; fi
if [ -f .fake-config ]; then cat .fake-config >> pnpm-workspace.yaml; fi
"#;

/// Put the fake managers first on PATH, once for the binary.
fn fake_managers() {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap().keep();
        for name in ["pnpm", "npm", "yarn", "bun"] {
            let path = dir.join(name);
            std::fs::write(&path, FAKE).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let path = std::env::var("PATH").unwrap_or_default();
        std::env::set_var("PATH", format!("{}:{path}", dir.display()));
        dir
    });
}

/// A pnpm repository: package.json declaring pnpm@9.12.0, its lockfile, and
/// pnpm 9.12.0 installed.
fn pnpm_repo() -> Harness {
    fake_managers();
    let h = Harness::new();
    h.write(
        "package.json",
        r#"{ "name": "app", "packageManager": "pnpm@9.12.0+sha512.abc" }"#,
    );
    h.write("pnpm-lock.yaml", "lockfileVersion: '9.0'\n");
    h.write("pnpm-workspace.yaml", "minimumReleaseAge: 1440\n");
    h.write(".fake-version", "9.12.0\n");
    h
}

const REFRESH: &str = r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() { return step("Install", dependencies().install()); }
"#;

#[test]
fn install_runs_the_refresh_of_the_repositorys_manager() {
    let h = pnpm_repo();
    let result = output(&h.start(REFRESH, Value::Null)).unwrap();
    assert_eq!(
        result,
        json!({
            "manager": "pnpm",
            "version": "9.12.0",
            "lockfile": "pnpm-lock.yaml",
            "command": "pnpm install --no-frozen-lockfile",
            "frozen": false,
            "configChanges": [],
        })
    );
    assert_eq!(h.read(".fake-log"), "pnpm install --no-frozen-lockfile\n");
}

#[test]
fn install_is_skipped_in_a_dry_run() {
    let h = pnpm_repo();
    let report = h.dry_run(REFRESH);
    assert_eq!(output(&report).unwrap(), json!({ "skipped": true }));
    assert!(!h.exists(".fake-log"));
}

#[test]
fn a_frozen_install_that_fails_says_the_lockfile_is_behind() {
    let h = pnpm_repo();
    h.write(".fake-fail", "");
    let error = output(&h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() { await step(dependencies().install({ frozen: true })); }
"#,
        Value::Null,
    ))
    .unwrap_err();
    assert!(error.contains("step 'install (frozen)' failed"), "{error}");
    assert!(
        error.contains("the lockfile is behind the manifests"),
        "{error}"
    );
    assert!(
        error.contains(
            "`pnpm install --frozen-lockfile` exited with code 1:\nERR_PNPM_OUTDATED_LOCKFILE"
        ),
        "{error}"
    );
}

#[test]
fn npm_frozen_is_npm_ci() {
    fake_managers();
    let h = Harness::new();
    h.write("package.json", r#"{ "name": "app" }"#);
    h.write("package-lock.json", "{}");
    h.write(".fake-version", "10.9.0\n");
    let result = output(&h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() { return step(dependencies().install({ frozen: true })); }
"#,
        Value::Null,
    ))
    .unwrap();
    assert_eq!(result["command"], "npm ci");
    assert_eq!(result["manager"], "npm");
    assert_eq!(h.read(".fake-log"), "npm ci\n");
}

#[test]
fn a_config_change_fails_the_step_with_the_change_unless_allowed() {
    let h = pnpm_repo();
    h.write(
        ".fake-config",
        "minimumReleaseAgeExclude:\n  - next@16.0.1\n",
    );
    let error = output(&h.start(REFRESH, Value::Null)).unwrap_err();
    assert!(
        error.contains(
            "the install changed pnpm-workspace.yaml:\npnpm-workspace.yaml\n+ minimumReleaseAgeExclude:\n+   - next@16.0.1\nThat can relax a repo policy"
        ),
        "{error}"
    );
    assert!(
        error.contains("install({ allowConfigChanges: true })"),
        "{error}"
    );

    let h = pnpm_repo();
    h.write(
        ".fake-config",
        "minimumReleaseAgeExclude:\n  - next@16.0.1\n",
    );
    let result = output(&h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() {
  return step(dependencies().install({ allowConfigChanges: true }));
}
"#,
        Value::Null,
    ))
    .unwrap();
    assert_eq!(
        result["configChanges"],
        json!([{
            "file": "pnpm-workspace.yaml",
            "added": ["minimumReleaseAgeExclude:", "  - next@16.0.1"],
            "removed": [],
        }])
    );
}

#[test]
fn the_installed_manager_must_be_the_declared_version() {
    let h = pnpm_repo();
    h.write(".fake-version", "10.1.0\n");
    let error = output(&h.start(REFRESH, Value::Null)).unwrap_err();
    assert!(
        error.contains("package.json declares pnpm@9.12.0 but `pnpm --version` is 10.1.0"),
        "{error}"
    );
    assert!(!h.exists(".fake-log"), "nothing was installed");
}

#[test]
fn a_manager_that_is_not_installed_says_so() {
    let h = pnpm_repo();
    std::fs::remove_file(h.target.path().join(".fake-version")).unwrap();
    let error = output(&h.start(REFRESH, Value::Null)).unwrap_err();
    assert!(
        error.contains("pnpm isn't installed here (`pnpm --version` exited 127)"),
        "{error}"
    );
}

#[test]
fn without_a_lockfile_nothing_is_installed() {
    let h = pnpm_repo();
    std::fs::remove_file(h.target.path().join("pnpm-lock.yaml")).unwrap();
    let error = output(&h.start(REFRESH, Value::Null)).unwrap_err();
    assert!(
        error.contains("no lockfile at the target's root for pnpm (pnpm-lock.yaml)"),
        "{error}"
    );
    assert!(!h.exists(".fake-log"));
}

#[test]
fn install_only_starts_from_the_workflow_body() {
    let h = pnpm_repo();
    let error = output(&h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() { await step(() => { dependencies().install(); }); }
"#,
        Value::Null,
    ))
    .unwrap_err();
    assert!(
        error.contains(
            "install() is a step: await step(dependencies().install()) in the workflow body"
        ),
        "{error}"
    );
}

#[test]
fn install_options_are_checked_when_the_task_is_built() {
    let h = pnpm_repo();
    let error = output(&h.start(
        r#"
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() { await step(dependencies().install({ force: true } as any)); }
"#,
        Value::Null,
    ))
    .unwrap_err();
    assert!(error.contains("install: unknown option 'force'"), "{error}");
}

#[test]
fn a_test_can_give_the_install_its_result_by_label() {
    let h = pnpm_repo();
    let report = h.test(
        REFRESH,
        TestPlan {
            until: None,
            given: [("Install".to_string(), json!({ "skipped": true }))]
                .into_iter()
                .collect(),
        },
    );
    assert_eq!(output(&report).unwrap(), json!({ "skipped": true }));
    assert!(!h.exists(".fake-log"));
}
