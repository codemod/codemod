//! `codemod jssg run` on a 1.x package that only counts with
//! `codemod:metrics`: as 1.x did, the run prints a "Metrics:" table when it
//! shows no browser report (no terminal, or nothing changed and not asked
//! for). From the duet review of dev/2.2.2-metrics-compat, where the counts
//! were shown nowhere unless `--report` was passed.
use std::fs;
use std::path::Path;
use std::process::Command;

const TRANSFORM: &str = r#"
import { useMetricAtom } from "codemod:metrics";

const calls = useMetricAtom("calls");

export default function transform(root: any) {
  for (const call of root.root().findAll({ rule: { pattern: "foo($A)" } })) {
    calls.increment({ arg: call.getMatch("A")?.text() });
  }
  return null;
}
"#;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn jssg_run_shows_what_a_1x_package_counted() {
    let package = tempfile::tempdir().unwrap();
    let root = package.path();
    write(
        &root.join("codemod.yaml"),
        "schema_version: \"1.0\"\nname: \"@acme/legacy-counts\"\nversion: 0.1.0\nworkflow: workflow.yaml\n",
    );
    write(&root.join("workflow.yaml"), "version: \"1\"\nnodes: []\n");
    write(&root.join("scripts/codemod.ts"), TRANSFORM);
    let target = tempfile::tempdir().unwrap();
    write(&target.path().join("a.ts"), "foo(1); foo(1); foo(2);\n");

    let run = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .current_dir(root)
        .args(["--disable-analytics", "jssg", "run", "scripts/codemod.ts"])
        .args(["--language", "typescript", "--target"])
        .arg(target.path())
        .args(["--allow-dirty", "--no-interactive"])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout);
    let output = format!("{stdout}{}", String::from_utf8_lossy(&run.stderr));
    assert!(run.status.success(), "{output}");
    assert!(output.contains("2.1 compatibility mode"), "{output}");
    // 1.x: "Metrics:\n  calls:\n    arg=1: 2\n    arg=2: 1".
    assert!(stdout.contains("calls"), "the counts are shown: {output}");
    assert!(
        stdout.contains("arg=1: 2"),
        "the counts are shown: {output}"
    );
}
