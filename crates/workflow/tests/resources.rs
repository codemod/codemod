//! Steps under resource limits: running out of memory or time fails a step
//! before it writes anything, even where its code caught the error, and
//! the files steps select stay current when the target changes.

mod common;

use codemod_workflow::StepStatus;
use common::{output, Harness};
use serde_json::{json, Value};

const MIB: u64 = 1024 * 1024;

/// As if a hard limit (a cgroup, `ulimit -v`) left 256 MiB: the steps'
/// JavaScript heaps get that much between them. Every test in this file
/// runs under it.
fn limited() -> Harness {
    codemod_workflow::__testing::pretend_hard_headroom(256 * MIB);
    Harness::new()
}

/// Allocates until the heap budget refuses, and catches the error.
const EXHAUST: &str =
    "try { const parts = []; for (;;) parts.push(\"x\".repeat(1 << 20) + parts.length); } catch {}";

#[test]
fn a_callback_that_runs_out_of_memory_fails_the_step_before_it_writes() {
    let h = limited();
    for name in ["a", "b", "c"] {
        h.write(&format!("{name}.txt"), name);
    }
    let report = h.start(
        &r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  try {
    await step("Upper", forEachFile("*.txt", (file) => {
      if (file.path === "b.txt") { EXHAUST }
      file.write(file.text.toUpperCase());
    }));
    return "kept";
  } catch (error) {
    return (error as Error).message;
  }
}
"#
        .replace("EXHAUST", EXHAUST),
        Value::Null,
    );
    let message = output(&report).unwrap();
    let message = message.as_str().unwrap();
    assert!(message.contains("ran out of memory"), "{message}");
    assert!(message.contains("nothing was written"), "{message}");
    for name in ["a", "b", "c"] {
        assert_eq!(h.read(&format!("{name}.txt")), name);
    }
    assert_eq!(report.steps[0].status, StepStatus::Failed);
}

#[test]
fn a_function_step_that_runs_out_of_memory_writes_nothing() {
    let h = limited();
    h.write("a.txt", "a");
    let report = h.start(
        &r#"
import { step, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
export default async function main() {
  try {
    await step("Make", async () => {
      EXHAUST
      commitChanges([createFile("made.txt", "made")]);
    });
    return "kept";
  } catch (error) {
    return (error as Error).message;
  }
}
"#
        .replace("EXHAUST", EXHAUST),
        Value::Null,
    );
    let message = output(&report).unwrap();
    assert!(
        message.as_str().unwrap().contains("ran out of memory"),
        "{message}"
    );
    assert!(!h.exists("made.txt"));
}

/// Callbacks that stay inside the budget run as before.
#[test]
fn callbacks_inside_the_budget_write_as_before() {
    let h = limited();
    for name in ["a", "b", "c"] {
        h.write(&format!("{name}.txt"), name);
    }
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  return step(forEachFile("*.txt", (file) => {
    const parts = [];
    for (let i = 0; i < 16; i++) parts.push("x".repeat(1 << 20));
    file.write(file.text.toUpperCase());
    return parts.length;
  }));
}
"#,
        Value::Null,
    );
    assert_eq!(output(&report).unwrap()["outputs"], json!([16, 16, 16]));
    assert_eq!(h.read("b.txt"), "B");
}

/// A step that runs out of time keeps none of what the files that finished
/// did.
#[test]
fn a_step_that_times_out_part_way_writes_nothing() {
    let h = limited();
    for name in ["a", "b", "c", "d"] {
        h.write(&format!("{name}.txt"), name);
    }
    let report = h.start(
        r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  try {
    await step("Upper", forEachFile("*.txt", async (file) => {
      if (file.path === "d.txt") await new Promise(() => {});
      file.write(file.text.toUpperCase());
    }), { timeout: 1000 });
    return "kept";
  } catch (error) {
    return (error as Error).message;
  }
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!("step 'Upper' failed: timed out after 1s")
    );
    for name in ["a", "b", "c", "d"] {
        assert_eq!(h.read(&format!("{name}.txt")), name);
    }
}

/// Steps reuse the walk of the target, and see what a commit or a command
/// changed in it.
#[test]
fn steps_see_files_a_commit_or_a_command_added() {
    let h = limited();
    h.write("a.txt", "a");
    let report = h.start(
        r#"
import { step, forEachFile, shell, commitChanges } from "codemod/workflow";
import { createFile } from "codemod/files";
const list = async (label: string) =>
  (await step(label, forEachFile("**/*.txt", (file) => file.path))).outputs;
export default async function main() {
  const first = await list("First");
  const again = await list("Again");
  await step("Create", async () => { commitChanges([createFile("b.txt", "b")]); });
  const committed = await list("Committed");
  await step(shell("echo c > c.txt"));
  const commanded = await list("Commanded");
  return { first, again, committed, commanded };
}
"#,
        Value::Null,
    );
    assert_eq!(
        output(&report).unwrap(),
        json!({
            "first": ["a.txt"],
            "again": ["a.txt"],
            "committed": ["a.txt", "b.txt"],
            "commanded": ["a.txt", "b.txt", "c.txt"],
        })
    );
}
