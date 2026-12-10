//! `codemod jssg test` checks every fixture's output beyond its expected
//! file: the transform run again on it changes nothing, and it has no syntax
//! errors the input didn't. Warnings by default, failures with
//! `--strict-properties`, off per fixture in its test config.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// Adds `t` to the `i18n` import every time it runs (the double edit), turns
/// `var` into `let` (done once), or drops a `)` (a syntax error).
const TRANSFORM: &str = r#"
export default function transform(root: any) {
  const text = root.root().text();
  if (text.includes("i18n")) return text.replace(` } from "i18n"`, `, t } from "i18n"`);
  if (text.includes("f(a);")) return text.replace("f(a);", "f(a;");
  return text.replaceAll("var ", "let ");
}
"#;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A package with the transform and the fixtures `fixtures` names: each one
/// `(name, input, expected)`.
fn package(fixtures: &[(&str, &str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("scripts/codemod.ts"), TRANSFORM);
    for (name, input, expected) in fixtures {
        let case = dir.path().join("tests/fixtures").join(name);
        write(&case.join("input.ts"), input);
        write(&case.join("expected.ts"), expected);
    }
    dir
}

const DOUBLE_EDIT: (&str, &str, &str) = (
    "named-import",
    "import { a } from \"i18n\";\n",
    "import { a, t } from \"i18n\";\n",
);
const CLEAN: (&str, &str, &str) = ("var-to-let", "var x = 1;\n", "let x = 1;\n");
const BREAKS_SYNTAX: (&str, &str, &str) = ("drops-paren", "f(a);\n", "f(a;\n");

fn jssg_test(root: &Path, extra: &[&str]) -> (Output, String) {
    let run = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .current_dir(root)
        .args(["--disable-analytics", "jssg", "test", "-l", "typescript"])
        .arg("scripts/codemod.ts")
        .args(extra)
        .output()
        .unwrap();
    let output = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    (run, output)
}

#[test]
fn a_double_edit_warns_and_the_run_still_passes() {
    let dir = package(&[DOUBLE_EDIT, CLEAN]);
    let (run, output) = jssg_test(dir.path(), &[]);
    assert!(run.status.success(), "{output}");
    assert!(
        output.contains(
            "⚠ fixtures/named-import: not idempotent, second run changed 1 line\n    -import { a, t } from \"i18n\";\n    +import { a, t, t } from \"i18n\";"
        ),
        "{output}"
    );
    assert!(!output.contains("var-to-let:"), "{output}");
    assert!(output.contains("1 built-in check warning"), "{output}");
}

#[test]
fn output_with_a_new_syntax_error_warns() {
    let dir = package(&[BREAKS_SYNTAX]);
    let (run, output) = jssg_test(dir.path(), &[]);
    assert!(run.status.success(), "{output}");
    assert!(
        output.contains("⚠ fixtures/drops-paren: output has a new syntax error at 1:4"),
        "{output}"
    );
}

#[test]
fn strict_properties_make_a_finding_a_failed_test() {
    let dir = package(&[DOUBLE_EDIT, CLEAN]);
    let (run, output) = jssg_test(dir.path(), &["--strict-properties"]);
    assert_eq!(run.status.code(), Some(1), "{output}");
    assert!(
        output.contains("named-import: idempotent ... FAILED"),
        "{output}"
    );
    assert!(output.contains("2 passed; 1 failed"), "{output}");
}

#[test]
fn a_fixture_config_turns_a_check_off() {
    let dir = package(&[DOUBLE_EDIT]);
    write(
        &dir.path()
            .join("tests/fixtures/named-import/test.config.json"),
        r#"{ "properties": { "idempotent": false } }"#,
    );
    let (run, output) = jssg_test(dir.path(), &["--strict-properties"]);
    assert!(run.status.success(), "{output}");
    assert!(!output.contains("⚠"), "{output}");
}

#[test]
fn the_json_reporter_prints_a_property_event() {
    let dir = package(&[DOUBLE_EDIT]);
    let (run, _) = jssg_test(dir.path(), &["--reporter", "json"]);
    let stdout = String::from_utf8_lossy(&run.stdout);
    let event: serde_json::Value = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|event| event["type"] == "property")
        .unwrap_or_else(|| panic!("no property event in:\n{stdout}"));
    assert_eq!(event["property"], "idempotent");
    assert_eq!(event["level"], "warning");
    assert_eq!(event["fixture"], "fixtures/named-import");
    assert_eq!(event["changed_lines"], 1);
}
