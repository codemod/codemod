//! `commitChanges()` from `codemod/workflow`: edits in any file and whole-file
//! changes, all or nothing, merged with every other callback's at the end
//! of the step.

mod common;

use codemod_workflow::events::Event;
use common::{output, Harness};
use serde_json::Value;

const IMPORTS: &str = r#"
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files, createFile, moveFile, deleteFile } from "codemod/files";
"#;

/// Another file's root, as the step started.
const OTHER: &str = "const other = (path) => parse({ path, text: files.read(path) }).root();";

/// `forEachFile` over `src/*.js` with `body`, which sees `file`, `root` and
/// `other(path)` (another file's root). Gives the harness and the step's
/// failures (or its error, when every file failed).
fn each_file(files: &[(&str, &str)], options: &str, body: &str) -> (Harness, String) {
    let h = Harness::new();
    for (path, text) in files {
        h.write(path, text);
    }
    let report = h.start(
        &format!(
            r#"{IMPORTS}
export default async function main() {{
  const result = await step(forEachFile({{ include: "src/*.js"{options} }}, (file) => {{
    const root = parse(file).root();
    {OTHER}
    {body}
  }}));
  return result.failures.map((failure) => `${{failure.path}}: ${{failure.error ?? failure.message}}`);
}}
"#
        ),
        Value::Null,
    );
    let failures = output(&report).map_or_else(|error| error, |failures| failures.to_string());
    (h, failures)
}

const SHARED: &str = "const A = 1;\nconst B = 2;\n";

#[test]
fn a_callback_commits_edits_to_its_file_and_another_together() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "export const x = 1;\n"),
            ("src/b.js", "import { x } from './a.js';\n"),
        ],
        "",
        r#"if (file.path.endsWith("b.js")) commitChanges([root.find("x").replace("y"), other("src/a.js").find("x").replace("y")]);"#,
    );
    assert_eq!(failures, "[]");
    assert_eq!(h.read("src/a.js"), "export const y = 1;\n");
    assert_eq!(h.read("src/b.js"), "import { y } from './a.js';\n");
}

#[test]
fn two_callbacks_edits_to_one_file_both_land() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("lib/shared.js", SHARED),
        ],
        "",
        r#"const name = file.path.endsWith("a.js") ? "A" : "B"; commitChanges([other("lib/shared.js").find(name).replace(name + name)]);"#,
    );
    assert_eq!(failures, "[]");
    assert_eq!(h.read("lib/shared.js"), "const AA = 1;\nconst BB = 2;\n");
}

#[test]
fn the_same_edit_from_two_callbacks_lands_once() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("lib/shared.js", SHARED),
        ],
        "",
        r#"commitChanges([other("lib/shared.js").find("A").replace("AA")]);"#,
    );
    assert_eq!(failures, "[]");
    assert_eq!(h.read("lib/shared.js"), "const AA = 1;\nconst B = 2;\n");
}

#[test]
fn clashing_edits_fail_both_callbacks_and_keep_every_other_change() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("src/c.js", "c;\n"),
            ("lib/shared.js", SHARED),
        ],
        "",
        r#"if (file.path.endsWith("c.js")) { commitChanges([root.find("c").replace("cc")]); return; }
const own = root.find(file.path.endsWith("a.js") ? "a" : "b");
commitChanges([own.replace(own.text() + own.text()), other("lib/shared.js").find("A").replace(file.path.endsWith("a.js") ? "X" : "Y")]);"#,
    );
    assert_eq!(h.read("lib/shared.js"), SHARED);
    assert_eq!(h.read("src/a.js"), "a;\n");
    assert_eq!(h.read("src/b.js"), "b;\n");
    assert_eq!(h.read("src/c.js"), "cc;\n");
    assert!(
        failures.contains("src/a.js: lib/shared.js: edits overlap")
            && failures.contains("with the callback for src/b.js"),
        "{failures}"
    );
    assert!(
        failures.contains("src/b.js: lib/shared.js: edits overlap")
            && failures.contains("with the callback for src/a.js"),
        "{failures}"
    );
}

#[test]
fn a_whole_file_write_clashes_with_another_callbacks_edit_to_that_file() {
    let (h, failures) = each_file(
        &[("src/a.js", "a;\n"), ("src/b.js", "b;\n")],
        "",
        r#"if (file.path.endsWith("a.js")) file.write("aa;\n"); else commitChanges([other("src/a.js").find("a").replace("z")]);"#,
    );
    assert_eq!(h.read("src/a.js"), "a;\n");
    assert!(failures.contains("file.write"), "{failures}");
}

#[test]
fn a_callback_whose_commit_clashes_loses_its_file_write_too() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("lib/shared.js", SHARED),
        ],
        "",
        r#"const mine = file.path.endsWith("a.js") ? "X" : "Y";
file.write(file.text + "// done\n");
commitChanges([other("lib/shared.js").find("A").replace(mine)]);"#,
    );
    assert_eq!(h.read("src/a.js"), "a;\n");
    assert_eq!(h.read("src/b.js"), "b;\n");
    assert!(failures.contains("edits overlap"), "{failures}");
}

#[test]
fn edits_to_a_moved_file_land_at_its_new_path() {
    let (h, failures) = each_file(
        &[("src/a.js", "export const x = 1;\n")],
        "",
        r#"commitChanges([moveFile(file.path, "src/c.js"), root.find("x").replace("y")]);"#,
    );
    assert_eq!(failures, "[]");
    assert!(!h.exists("src/a.js"));
    assert_eq!(h.read("src/c.js"), "export const y = 1;\n");
}

#[test]
fn files_are_created_and_deleted() {
    let (h, failures) = each_file(
        &[("src/a.js", "a;\n"), ("src/b.js", "b;\n")],
        "",
        r#"if (file.path.endsWith("a.js")) commitChanges([createFile("gen/a.txt", "made\n")]); else commitChanges([deleteFile(file.path)]);"#,
    );
    assert_eq!(failures, "[]");
    assert_eq!(h.read("gen/a.txt"), "made\n");
    assert!(!h.exists("src/b.js"));
}

/// Each commit throws, and nothing of it is kept: the file's own edit,
/// committed alongside, is not written either.
#[test]
fn a_commit_that_cannot_be_kept_throws_and_keeps_nothing() {
    let cases = [
        (r#"deleteFile("src/missing.js")"#, "there is no such file"),
        (r#"createFile("src/a.js", "x")"#, "the file exists"),
        (r#"createFile("../outside.js", "x")"#, "outside the target"),
        (r#"deleteFile(file.path)"#, "edited and deleted"),
        (r#"root.find("b").replace("b(")"#, "syntax error"),
        (r#"root.find("a").replace("b")"#, "overlap"),
        (
            r#"parse("javascript", "a;\n").root().find("a").replace("b")"#,
            "has no file",
        ),
    ];
    for (change, expected) in cases {
        let (h, failures) = each_file(
            &[("src/a.js", "a;\nb;\n")],
            "",
            &format!(r#"commitChanges([root.find("a").replace("aa"), {change}]);"#),
        );
        assert_eq!(h.read("src/a.js"), "a;\nb;\n", "{change}");
        assert!(
            failures.contains("commitChanges(): ") && failures.contains(expected),
            "{change}: {failures}"
        );
    }
}

#[test]
fn with_concurrency_a_failed_callback_keeps_its_batchs_commits_out() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("src/c.js", "c;\n"),
        ],
        ", concurrency: 2",
        r#"if (file.path.endsWith("b.js")) throw new Error("boom"); const own = root.find("$X;").getMatch("X"); commitChanges([own.replace(own.text() + own.text())]);"#,
    );
    assert_eq!(h.read("src/a.js"), "a;\n");
    assert_eq!(h.read("src/c.js"), "cc;\n");
    assert!(
        failures.contains("src/b.js: ") && failures.contains("boom"),
        "{failures}"
    );
    assert!(
        failures.contains("src/a.js: a callback in the batch failed"),
        "{failures}"
    );
}

#[test]
fn a_function_step_commits_edits() {
    let h = Harness::new();
    h.write("a.js", "a;\n");
    h.write("b.js", "b;\n");
    let report = h.start(
        &format!(
            r#"{IMPORTS}
export default async function main() {{
  await step("Rename", () => {{
    {OTHER}
    commitChanges([other("a.js").find("a").replace("x"), other("b.js").find("b").replace("y")]);
  }});
}}
"#
        ),
        Value::Null,
    );
    output(&report).unwrap();
    assert_eq!(h.read("a.js"), "x;\n");
    assert_eq!(h.read("b.js"), "y;\n");
}

#[test]
fn commit_in_the_workflow_body_says_where_it_works() {
    let h = Harness::new();
    let report = h.start(
        r#"
import { commitChanges } from "codemod/workflow";
export default async function main() { commitChanges([]); }
"#,
        Value::Null,
    );
    let error = output(&report).unwrap_err();
    assert!(
        error.contains("commitChanges() works inside a function step"),
        "{error}"
    );
}

#[test]
fn a_reducer_commits_alongside_the_callbacks() {
    let h = Harness::new();
    h.write("src/a.js", "a;\n");
    h.write("lib/index.js", "export {};\n");
    let report = h.start(
        &format!(
            r#"{IMPORTS}
export default async function main() {{
  await step(forEachFile({{ include: "src/*.js" }}, (file) => {{
    const root = parse(file).root();
    commitChanges([root.find("a").replace("b")]);
    return file.path;
  }}, (paths, path) => {{
    {OTHER}
    commitChanges([other("lib/index.js").find("export {{}};").replace(`export * from "../${{path}}";`)]);
    return [...paths, path];
  }}, []));
}}
"#
        ),
        Value::Null,
    );
    output(&report).unwrap();
    assert_eq!(h.read("src/a.js"), "b;\n");
    assert_eq!(h.read("lib/index.js"), "export * from \"../src/a.js\";\n");
}

/// Bytes that are not UTF-8 text, as in an image or a binary snapshot.
const BINARY: &[u8] = &[0x89, b'P', b'N', b'G', 0xff, 0xfe, 0x00, 0x01];

fn with_binary_file() -> Harness {
    let h = Harness::new();
    std::fs::create_dir_all(h.target.path().join("snap")).unwrap();
    std::fs::write(h.target.path().join("snap/a.bin"), BINARY).unwrap();
    h
}

#[test]
fn a_file_that_is_not_text_is_deleted() {
    for dry_run in [false, true] {
        let h = with_binary_file();
        let source = format!(
            r#"{IMPORTS}
export default async function main() {{
  await step("Delete", () => {{ commitChanges([deleteFile("snap/a.bin")]); }});
}}
"#
        );
        let report = if dry_run {
            h.dry_run(&source)
        } else {
            h.start(&source, Value::Null)
        };
        output(&report).unwrap();
        assert_eq!(h.exists("snap/a.bin"), dry_run, "dry run: {dry_run}");
        if dry_run {
            let reported =
                h.events.take().into_iter().any(
                    |event| matches!(event, Event::RunDiff { path, .. } if path == "snap/a.bin"),
                );
            assert!(reported, "the dry run reports the deletion");
        }
    }
}

/// Moving a file that is not text is not supported yet; a file that is not
/// text still exists, so nothing may be created or moved onto it.
#[test]
fn a_file_that_is_not_text_is_not_moved_or_overwritten() {
    let cases = [
        (r#"moveFile("snap/a.bin", "snap/b.bin")"#, "not UTF-8 text"),
        (r#"createFile("snap/a.bin", "x")"#, "the file exists"),
        (r#"moveFile("a.js", "snap/a.bin")"#, "'snap/a.bin' exists"),
    ];
    for (change, expected) in cases {
        let h = with_binary_file();
        h.write("a.js", "a;\n");
        let report = h.start(
            &format!(
                r#"{IMPORTS}
export default async function main() {{
  await step("Change", () => {{ commitChanges([{change}]); }});
}}
"#
            ),
            Value::Null,
        );
        let error = output(&report).unwrap_err();
        assert!(error.contains(expected), "{change}: {error}");
        assert_eq!(
            std::fs::read(h.target.path().join("snap/a.bin")).unwrap(),
            BINARY
        );
        assert!(h.exists("a.js"));
    }
}
