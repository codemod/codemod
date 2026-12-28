//! 2.1 compatibility mode keeps 2.2's module resolution for code that uses
//! `codemod/semantic`, also through a helper: a package, a namespace import,
//! or (in `jssg run`) a local file. Otherwise `./verify.js` does not name
//! `verify.ts` and callers across files go missing with no error: the RSA
//! and EdDSA cases of `@codemod/pqc-audit@2.0.1` (review P1 to P3).
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const REACH: &str = r#"import { callGraph } from "codemod/semantic";
export function callersOf(fn: any): string[] {
  const { callers } = callGraph("typescript");
  return (callers.get(fn) ?? [])
    .map(({ site }: any) => site.getRoot().filename().split(/[\\/]/).slice(-2).join("/") + ":" + (site.range().start.line + 1))
    .sort();
}
"#;

const WORKFLOW: &str = r#"import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { callersOf } from "HELPER";
export default async function main() {
  const found = await step(forEachFile({ include: ["src/rest.ts", "src/verify.ts"] }, (file) => {
    const root = parse(file).root();
    return root.findAll({ rule: { kind: "function_declaration" } }).map((fn) => [fn.field("name").text(), callersOf(fn)]);
  }));
  return Object.fromEntries(found.outputs.flat());
}
"#;

const RIGHT: &str =
    r#"{"assertEd25519PublicKey":["src/install.ts:3"],"signParams":["test/rest.test.ts:4"]}"#;

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A signing wrapper called through a `.js` import from a test, and an
/// Ed25519 check called through a `.js` import: the two pqc-audit losses.
fn target() -> tempfile::TempDir {
    let target = tempfile::tempdir().unwrap();
    let t = target.path();
    write(
        &t.join("src/rest.ts"),
        "import * as crypto from \"node:crypto\";\nexport function signParams(content: string, privateKeyPem: string): string {\n  const sign = crypto.createSign(\"RSA-SHA256\");\n  sign.update(content, \"utf8\");\n  return sign.sign(privateKeyPem, \"base64\");\n}\n",
    );
    write(
        &t.join("test/rest.test.ts"),
        "import * as crypto from \"node:crypto\";\nimport { signParams } from \"../src/rest.js\";\nconst { privateKey } = crypto.generateKeyPairSync(\"rsa\", { modulusLength: 2048 });\nexport const signature = signParams(\"a=1\", privateKey);\n",
    );
    write(
        &t.join("src/verify.ts"),
        "import { createPublicKey } from \"node:crypto\";\nexport function assertEd25519PublicKey(key: string): void {\n  const publicKey = createPublicKey({ key: Buffer.from(key, \"base64\"), format: \"der\", type: \"spki\" });\n  if (publicKey.asymmetricKeyType !== \"ed25519\") throw new Error(\"not Ed25519\");\n}\n",
    );
    write(
        &t.join("src/install.ts"),
        "import { assertEd25519PublicKey } from \"./verify.js\";\nexport function assertProviderKey(key: string): void {\n  assertEd25519PublicKey(key);\n}\n",
    );
    target
}

/// A package published without `engine:`, as pqc-audit 2.0.1 was.
fn package() -> tempfile::TempDir {
    let package = tempfile::tempdir().unwrap();
    write(
        &package.path().join("codemod.yaml"),
        "name: \"@example/audit\"\nversion: \"1.0.0\"\n",
    );
    package
}

fn codemod(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_codemod"))
        .current_dir(dir)
        .arg("--disable-analytics")
        .args(args)
        .output()
        .unwrap()
}

fn run_output(dir: &Path, workflow: &str, target: &Path) -> serde_json::Value {
    let run = codemod(
        dir,
        &[
            "workflow",
            "run",
            "-w",
            workflow,
            "-t",
            target.to_str().unwrap(),
            "--no-interactive",
            "--allow-dirty",
            "--format",
            "jsonl",
        ],
    );
    let stdout = String::from_utf8_lossy(&run.stdout);
    let finished = stdout
        .lines()
        .find(|line| line.contains("\"run_finished\""))
        .unwrap_or_else(|| panic!("{stdout}{}", String::from_utf8_lossy(&run.stderr)));
    let event: serde_json::Value = serde_json::from_str(finished).unwrap();
    event["output"].clone()
}

#[test]
fn jssg_semantic_import_with_a_comment_keeps_modern_module_resolution() {
    let package = package();
    let p = package.path();
    let target = tempfile::tempdir().unwrap();
    write(
        &target.path().join("source/value.ts"),
        "export function old() {}\n",
    );
    write(
        &target.path().join("use.ts"),
        "import { old } from './source/value.js';\nold();\n",
    );
    write(
        &p.join("transform.ts"),
        r#"import { symbols } from /* keep this comment */ "codemod/semantic";
export default function transform(doc: any) {
  const root = doc.root();
  const call = root.find({ rule: { pattern: "old()" } });
  if (!call) return null;
  const callee = call.field("function");
  const edges = symbols("typescript").definition.get(callee);
  return edges?.some((edge) => edge.node.getRoot().filename().endsWith("value.ts"))
    ? root.commitEdits([call.replace("next()")])
    : null;
}
"#,
    );
    let t = target.path().to_str().unwrap();
    let run = codemod(
        p,
        &[
            "jssg",
            "run",
            "transform.ts",
            "--language",
            "typescript",
            "--target",
            t,
            "--semantic-workspace",
            t,
            "--allow-dirty",
            "--no-interactive",
        ],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let text = fs::read_to_string(target.path().join("use.ts")).unwrap();
    assert!(text.contains("next();"), "{text}");
}

#[test]
fn review_a_helper_package_that_imports_codemod_semantic_keeps_2_2_resolution() {
    let package = package();
    let p = package.path();
    write(&p.join("node_modules/reach-helper/index.ts"), REACH);
    write(
        &p.join("node_modules/reach-helper/package.json"),
        r#"{"name":"reach-helper","version":"1.0.0","type":"module","exports":"./index.ts"}"#,
    );
    write(
        &p.join("workflow.ts"),
        &WORKFLOW.replace("HELPER", "reach-helper"),
    );
    let target = target();
    assert_eq!(
        run_output(p, "workflow.ts", target.path()),
        serde_json::from_str::<serde_json::Value>(RIGHT).unwrap()
    );
}

#[test]
fn review_a_helper_that_uses_a_semantic_namespace_keeps_2_2_resolution() {
    let package = package();
    let p = package.path();
    write(
        &p.join("lib/reach.ts"),
        &REACH
            .replace("import { callGraph } from", "import * as semantic from")
            .replace(
                "callGraph(\"typescript\")",
                "semantic[\"callGraph\"](\"typescript\")",
            ),
    );
    write(
        &p.join("workflow.ts"),
        &WORKFLOW.replace("HELPER", "./lib/reach.ts"),
    );
    let target = target();
    assert_eq!(
        run_output(p, "workflow.ts", target.path()),
        serde_json::from_str::<serde_json::Value>(RIGHT).unwrap()
    );
}

/// `workflow run` sees the helper's import and resolves as 2.2; `jssg test`
/// and `jssg run` read only the transform's own file, so the same package's
/// tests see 2.1's resolution.
#[test]
fn review_jssg_run_resolves_as_workflow_run_does_for_a_helper_that_imports_codemod_semantic() {
    let package = package();
    let p = package.path();
    write(&p.join("scripts/lib/reach.ts"), REACH);
    write(
        &p.join("scripts/codemod.ts"),
        r#"import { callersOf } from "./lib/reach.ts";
export default function transform(root: any) {
  const notes = root.root().findAll({ rule: { kind: "function_declaration" } })
    .map((fn: any) => `// ${fn.field("name").text()} <- ${callersOf(fn).join(",") || "none"}`);
  return notes.length ? root.root().text() + notes.join("\n") + "\n" : null;
}
"#,
    );
    let target = target();
    let t = target.path().to_str().unwrap();
    let run = codemod(
        p,
        &[
            "jssg",
            "run",
            "scripts/codemod.ts",
            "--language",
            "typescript",
            "--target",
            t,
            "--semantic-workspace",
            t,
            "--allow-dirty",
            "--no-interactive",
        ],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let rest = fs::read_to_string(target.path().join("src/rest.ts")).unwrap();
    let verify = fs::read_to_string(target.path().join("src/verify.ts")).unwrap();
    assert!(
        rest.contains("// signParams <- test/rest.test.ts:4"),
        "{rest}"
    );
    assert!(
        verify.contains("// assertEd25519PublicKey <- src/install.ts:3"),
        "{verify}"
    );
}
