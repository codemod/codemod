//! `codemod jssg test` on a codemod 1.x package whose transform counts with
//! `useMetricAtom` from `codemod:metrics`, which 2.0 removed. In 2.1
//! compatibility mode (a workflow.yaml package) the module works again, the
//! counts are checked against each case's `metrics.json` as 1.x did, and the
//! run says once that the API is deprecated, naming the package. Outside it
//! (`--compat off`, or a 2.2 package) importing the module stays an error.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const TRANSFORM: &str = r#"
import { useMetricAtom } from "codemod:metrics";

const calls = useMetricAtom("calls");

export default function transform(root: any) {
  for (const call of root.root().findAll({ rule: { pattern: "foo($A)" } })) {
    calls.increment({ arg: call.getMatch("A")?.text(), missing: undefined });
  }
  return null;
}
"#;

const SNAPSHOT: &str = r#"{
  "calls": [
    {
      "cardinality": {
        "arg": "1"
      },
      "count": 2
    },
    {
      "cardinality": {
        "arg": "2"
      },
      "count": 1
    }
  ]
}"#;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A 1.x package: a workflow.yaml and no engine marker.
fn package(root: &Path, transform: &str) {
    write(
        &root.join("codemod.yaml"),
        "schema_version: \"1.0\"\nname: \"@acme/legacy-counts\"\nversion: 0.1.0\nworkflow: workflow.yaml\n",
    );
    write(&root.join("workflow.yaml"), "version: \"1\"\nnodes: []\n");
    write(&root.join("scripts/codemod.ts"), transform);
    for (case, input) in [
        ("counted", "foo(1); foo(1); foo(2);\n"),
        ("new", "foo(3);\n"),
    ] {
        write(&root.join(format!("tests/{case}/input.ts")), input);
        write(&root.join(format!("tests/{case}/expected.ts")), input);
    }
    write(&root.join("tests/counted/metrics.json"), SNAPSHOT);
}

fn jssg_test(root: &Path, extra: &[&str]) -> (Output, String) {
    let mut args = vec![
        "--disable-analytics",
        "jssg",
        "test",
        "-l",
        "typescript",
        "scripts/codemod.ts",
        "tests",
    ];
    args.extend_from_slice(extra);
    let run = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .current_dir(root)
        .args(args)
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
fn a_1x_package_counts_with_codemod_metrics_in_compatibility_mode() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    package(root, TRANSFORM);

    let (run, output) = jssg_test(root, &["--sequential"]);
    assert!(run.status.success(), "{output}");
    assert!(output.contains("2.1 compatibility mode"), "{output}");
    // Once per run, naming the package and what replaced the API.
    let notice = "@acme/legacy-counts: Deprecated: codemod/metrics — use return { edit, data }";
    assert_eq!(output.matches(notice).count(), 1, "{output}");
    // The case without a snapshot gets one, as in 1.x.
    let written = fs::read_to_string(root.join("tests/new/metrics.json")).unwrap();
    assert!(written.contains("\"arg\": \"3\""), "{written}");
    // No data.json: the counts are not the transform's data.
    assert!(!root.join("tests/counted/data.json").exists());

    // A count that changed fails the case.
    write(
        &root.join("tests/counted/metrics.json"),
        &SNAPSHOT.replace("\"count\": 2", "\"count\": 5"),
    );
    let (run, output) = jssg_test(root, &[]);
    assert!(!run.status.success(), "{output}");
    assert!(output.contains("Metrics mismatch"), "{output}");
    // --update-snapshots rewrites it.
    let (run, output) = jssg_test(root, &["--update-snapshots"]);
    assert!(run.status.success(), "{output}");
    assert_eq!(
        fs::read_to_string(root.join("tests/counted/metrics.json")).unwrap(),
        SNAPSHOT
    );
}

/// As 1.x: a directory case's output tree has the counts as `metrics.json`
/// next to the files that counted, so an expected/ tree that lists it passes.
#[test]
fn a_directory_case_writes_metrics_json_into_its_output_tree() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    package(root, TRANSFORM);
    fs::remove_dir_all(root.join("tests")).unwrap();
    for side in ["input", "expected"] {
        write(
            &root.join(format!("tests/tree/{side}/src/a.ts")),
            "foo(1); foo(1);\n",
        );
        write(
            &root.join(format!("tests/tree/{side}/src/b.ts")),
            "foo(2);\n",
        );
    }
    write(&root.join("tests/tree/expected/src/metrics.json"), SNAPSHOT);

    let (run, output) = jssg_test(root, &[]);
    assert!(run.status.success(), "{output}");

    // A count that differs from the expected tree fails the case.
    write(
        &root.join("tests/tree/expected/src/metrics.json"),
        &SNAPSHOT.replace("\"count\": 2", "\"count\": 5"),
    );
    let (run, output) = jssg_test(root, &[]);
    assert!(!run.status.success(), "{output}");
    assert!(output.contains("metrics.json"), "{output}");
}

#[test]
fn outside_compatibility_mode_codemod_metrics_stays_removed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    package(root, TRANSFORM);
    let (run, output) = jssg_test(root, &["--compat", "off"]);
    assert!(!run.status.success(), "{output}");
    assert!(output.contains("returning `{ edit, data }`"), "{output}");
    assert!(!root.join("tests/new/metrics.json").exists());
}

#[test]
fn a_metrics_json_is_only_checked_for_transforms_that_count() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    package(
        root,
        "export default function transform() { return null; }\n",
    );
    let (run, output) = jssg_test(root, &[]);
    assert!(run.status.success(), "{output}");
    assert!(!output.contains("Deprecated"), "{output}");
    assert!(!root.join("tests/new/metrics.json").exists());
}
