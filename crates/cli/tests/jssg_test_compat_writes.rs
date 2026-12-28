//! `codemod jssg test --semantic-workspace` on a transform with no
//! codemod.yaml runs it in 2.1 compatibility mode, where `root.write()` and
//! `references()` behave as in 2.1: a write is seen by the next
//! `references()`, so two writes to one file both land, and `./flags.js`
//! does not name `flags.ts`. (`remove-statsig-feature-flag@1.1.0` relies on
//! both.)

use std::fs;
use std::path::Path;
use std::process::Command;

const TRANSFORM: &str = r#"
export default function transform(root: any) {
  const own = root.filename();
  if (!own.endsWith("flags.ts")) return null;
  for (const fn of root.root().findAll({ rule: { kind: "function_declaration" } })) {
    for (const file of fn.field("name").references()) {
      if (file.root.filename() === own) continue;
      const calls = file.nodes
        .map((node: any) => node.parent())
        .filter((call: any) => call?.kind() === "call_expression");
      file.root.write(file.root.root().commitEdits(calls.map((call: any) => call.replace("true"))));
    }
  }
  return null;
}
"#;

const FLAGS: &str = "export function wrapA() { return true; }\nexport function wrapB() { return true; }\nexport function viaJs() { return true; }\n";
const ESM: &str = "import { viaJs } from \"./flags.js\";\nexport const c = viaJs();\n";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn jssg_test_keeps_2_1_writes_and_resolution_in_compatibility_mode() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(&root.join("scripts/codemod.ts"), TRANSFORM);
    let case = root.join("tests/case");
    write(&case.join("input/flags.ts"), FLAGS);
    write(
        &case.join("input/caller.ts"),
        "import { wrapA, wrapB } from \"./flags\";\nexport const a = wrapA() && wrapB() && wrapA();\n",
    );
    write(&case.join("input/esm.ts"), ESM);
    write(&case.join("expected/flags.ts"), FLAGS);
    write(
        &case.join("expected/caller.ts"),
        "import { wrapA, wrapB } from \"./flags\";\nexport const a = true && true && true;\n",
    );
    write(&case.join("expected/esm.ts"), ESM);

    let run = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .current_dir(root)
        .args([
            "--disable-analytics",
            "jssg",
            "test",
            "-l",
            "typescript",
            "scripts/codemod.ts",
            "tests",
            "--semantic-workspace",
        ])
        .output()
        .unwrap();
    let output = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(output.contains("2.1 compatibility mode"), "{output}");
    assert!(run.status.success(), "{output}");
    assert!(output.contains("3 passed"), "{output}");
}
