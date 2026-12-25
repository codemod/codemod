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

#[cfg(unix)]
#[test]
fn replacements_never_write_through_links_even_with_dirty_checks_disabled() {
    use std::os::unix::fs::symlink;
    for link in ["symlink", "parent", "outside", "hardlink"] {
        for replacement in [
            r#"createFile("link.txt", "new")"#,
            r#"moveFile("source.txt", "link.txt")"#,
        ] {
            let h = Harness::new();
            let root = h.target.path();
            let outside = tempfile::tempdir().unwrap();
            h.write("source.txt", "new");
            h.write("dir/real.txt", "user work");
            let real = root.join("dir/real.txt");
            let entry = root.join("link.txt");
            let external = outside.path().join("real.txt");
            std::fs::write(&external, "outside work").unwrap();
            match link {
                "symlink" => symlink(&real, &entry).unwrap(),
                "parent" => symlink(root.join("dir"), &entry).unwrap(),
                "outside" => symlink(&external, &entry).unwrap(),
                _ => std::fs::hard_link(&real, &entry).unwrap(),
            }
            let mut source = format!(
                r#"{IMPORTS}
export default async function main() {{
  await step("Replace", () => {{ commitChanges([deleteFile("link.txt"), {replacement}]); }});
}}"#
            );
            if link == "parent" {
                source = source.replace("link.txt", "link.txt/real.txt");
            }
            let report = h.start(&source, Value::Null);
            assert_eq!(h.read("dir/real.txt"), "user work", "{link}: {replacement}");
            assert_eq!(std::fs::read_to_string(&external).unwrap(), "outside work");
            assert!(output(&report).is_err(), "{link}: {replacement}");
            assert_eq!(h.read("source.txt"), "new");
        }
    }
}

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

/// With `concurrency`, a callback's commits before its first `await` are its
/// own: another callback of its batch failing doesn't drop them.
#[test]
fn with_concurrency_a_failed_callback_keeps_only_its_own_commits_out() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("src/c.js", "c;\n"),
        ],
        ", concurrency: 2",
        r#"if (file.path.endsWith("b.js")) throw new Error("boom"); const own = root.find("$X;").getMatch("X"); commitChanges([own.replace(own.text() + own.text())]);"#,
    );
    assert_eq!(h.read("src/a.js"), "aa;\n");
    assert_eq!(h.read("src/c.js"), "cc;\n");
    assert!(
        failures.contains("src/b.js: ") && failures.contains("boom"),
        "{failures}"
    );
    assert!(!failures.contains("src/a.js"), "{failures}");
}

/// A commit made after an `await`, while the batch's other callbacks may
/// be running, can't be told to be one callback's: the batch's commits are
/// kept together or not at all.
#[test]
fn with_concurrency_commits_after_an_await_stay_with_the_batch() {
    let (h, failures) = each_file(
        &[
            ("src/a.js", "a;\n"),
            ("src/b.js", "b;\n"),
            ("src/c.js", "c;\n"),
        ],
        ", concurrency: 2",
        r#"return (async () => { await null; if (file.path.endsWith("b.js")) throw new Error("boom"); const own = root.find("$X;").getMatch("X"); commitChanges([own.replace(own.text() + own.text())]); })();"#,
    );
    assert_eq!(h.read("src/a.js"), "a;\n");
    assert_eq!(h.read("src/c.js"), "cc;\n");
    assert!(
        failures.contains("src/a.js: a callback in the batch failed"),
        "{failures}"
    );
}

/// Callbacks a and c commit `target` -> `same` in a shared file, b
/// `target` -> `different`, and d edits only its own file. Whatever the
/// concurrency, a, b and c fail, each naming the others, `shared.js` is
/// left alone and d's edit is written.
#[test]
fn a_clash_fails_the_callbacks_in_it_whatever_the_concurrency() {
    for concurrency in [1, 2, 4] {
        let (h, failures) = each_file(
            &[
                ("shared.js", "const target = 1;\n"),
                ("src/a.js", "a;\n"),
                ("src/b.js", "b;\n"),
                ("src/c.js", "c;\n"),
                ("src/d.js", "d;\n"),
            ],
            &format!(", concurrency: {concurrency}"),
            r#"if (file.path === "src/d.js") { commitChanges([root.find("d").replace("d_changed")]); return; }
    commitChanges([other("shared.js").find("target").replace(file.path === "src/b.js" ? "different" : "same")]);"#,
        );
        let mut failures: Vec<String> = serde_json::from_str(&failures)
            .unwrap_or_else(|_| panic!("concurrency {concurrency}: {failures}"));
        failures.sort();
        let paths: Vec<&str> = failures
            .iter()
            .map(|failure| failure.split(": ").next().unwrap())
            .collect();
        assert_eq!(
            paths,
            ["src/a.js", "src/b.js", "src/c.js"],
            "concurrency {concurrency}: {failures:#?}"
        );
        for failure in &failures {
            assert!(
                !failure.contains("batch") && !failure.contains("this callback itself"),
                "concurrency {concurrency}: {failure}"
            );
        }
        // Each names a callback it clashes with: b, and a and c, b.
        assert!(
            failures[0].contains("src/b.js"),
            "concurrency {concurrency}: {failures:#?}"
        );
        assert!(
            failures[1].contains("src/a.js") || failures[1].contains("src/c.js"),
            "concurrency {concurrency}: {failures:#?}"
        );
        assert!(
            failures[2].contains("src/b.js"),
            "concurrency {concurrency}: {failures:#?}"
        );
        assert_eq!(
            h.read("shared.js"),
            "const target = 1;\n",
            "concurrency {concurrency}"
        );
        assert_eq!(
            h.read("src/d.js"),
            "d_changed;\n",
            "concurrency {concurrency}"
        );
        for path in ["src/a.js", "src/b.js", "src/c.js"] {
            assert_eq!(
                h.read(path),
                format!("{};\n", &path[4..5]),
                "concurrency {concurrency}"
            );
        }
    }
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

/// A file that is not text still exists, so nothing may be created or moved
/// onto it unless the same commit deletes it.
#[test]
fn a_file_that_is_not_text_is_not_overwritten() {
    let cases = [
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

/// `main()` with `body`, after the imports.
fn workflow(body: &str) -> String {
    format!("{IMPORTS}\nexport default async function main() {{\n{body}\n}}\n")
}

fn bytes(h: &Harness, path: &str) -> Vec<u8> {
    std::fs::read(h.target.path().join(path)).unwrap()
}

/// The dry run's changes, `(path, diff)`.
fn run_diffs(h: &Harness) -> Vec<(String, String)> {
    h.events
        .take()
        .into_iter()
        .filter_map(|event| match event {
            Event::RunDiff { path, diff, .. } => Some((path, diff)),
            _ => None,
        })
        .collect()
}

fn diff_of<'a>(diffs: &'a [(String, String)], path: &str) -> &'a str {
    diffs
        .iter()
        .find(|(p, _)| p == path)
        .map(|(_, diff)| diff.as_str())
        .unwrap_or_else(|| panic!("no diff for {path} in {diffs:?}"))
}

/// Moves `snap/a.bin` to `img/b.bin`, then in a later step on to
/// `img/c.bin`, and deletes `snap/d.bin`.
const MOVE_TWICE: &str = r#"
  await step("Move", () => { commitChanges([moveFile("snap/a.bin", "img/b.bin")]); });
  await step("Move again", () => {
    commitChanges([moveFile("img/b.bin", "img/c.bin"), deleteFile("snap/d.bin")]);
  });
"#;

#[test]
fn a_file_that_is_not_text_moves_with_its_bytes() {
    let h = with_binary_file();
    std::fs::write(h.target.path().join("snap/d.bin"), BINARY).unwrap();
    output(&h.start(&workflow(MOVE_TWICE), Value::Null)).unwrap();
    assert_eq!(bytes(&h, "img/c.bin"), BINARY);
    assert!(!h.exists("snap/a.bin"));
    assert!(!h.exists("img/b.bin"));
    assert!(!h.exists("snap/d.bin"));
}

#[test]
fn a_dry_run_moves_and_deletes_files_that_are_not_text_and_says_so_in_plain_words() {
    let h = with_binary_file();
    std::fs::write(h.target.path().join("snap/d.bin"), BINARY).unwrap();
    output(&h.dry_run(&workflow(MOVE_TWICE))).unwrap();
    // Nothing on disk changed.
    assert_eq!(bytes(&h, "snap/a.bin"), BINARY);
    assert_eq!(bytes(&h, "snap/d.bin"), BINARY);
    assert!(!h.exists("img"));
    let diffs = run_diffs(&h);
    let size = BINARY.len();
    assert!(diff_of(&diffs, "snap/a.bin").contains(&format!("Binary file deleted ({size} bytes)")));
    assert!(diff_of(&diffs, "snap/d.bin").contains(&format!("Binary file deleted ({size} bytes)")));
    assert!(diff_of(&diffs, "img/c.bin").contains(&format!("Binary file added ({size} bytes)")));
    // Created and moved away again within the run: no change.
    assert!(
        diffs.iter().all(|(path, _)| path != "img/b.bin"),
        "{diffs:?}"
    );
    // No bytes of the file, garbled or not.
    for (_, diff) in &diffs {
        assert!(
            !diff.contains('\u{fffd}') && !diff.contains("PNG"),
            "{diff}"
        );
    }
}

#[test]
fn a_moved_text_file_is_edited_at_its_new_path_in_a_later_step() {
    let source = workflow(
        r#"
  await step("Move", () => { commitChanges([moveFile("src/a.js", "lib/a.js")]); });
  await step("Rename", () => {
    const root = parse({ path: "lib/a.js", text: files.read("lib/a.js") }).root();
    commitChanges([root.find("a").replace("b")]);
  });
"#,
    );
    for dry_run in [false, true] {
        let h = Harness::new();
        h.write("src/a.js", "const a = 1;\n");
        let report = if dry_run {
            h.dry_run(&source)
        } else {
            h.start(&source, Value::Null)
        };
        output(&report).unwrap();
        if dry_run {
            assert_eq!(h.read("src/a.js"), "const a = 1;\n");
            assert!(!h.exists("lib/a.js"));
            let diffs = run_diffs(&h);
            assert!(
                diff_of(&diffs, "lib/a.js").contains("+const b = 1;"),
                "{diffs:?}"
            );
        } else {
            assert!(!h.exists("src/a.js"));
            assert_eq!(h.read("lib/a.js"), "const b = 1;\n");
        }
    }
}

/// A dry run's later steps see a file that is not text where earlier steps
/// left it, as a real run's do: `files.exists()` said it was missing at the
/// path it was moved to (while `files.list()` listed it), so a workflow
/// that branched on it previewed another branch than the real run took.
#[test]
fn a_dry_run_sees_files_that_are_not_text_as_a_real_run_does() {
    let source = workflow(
        r#"
  const look = (label) => step(label, () => {
    const paths = ["snap/a.bin", "img/b.bin", "img/c.bin", "snap/d.bin", "snap/e.bin"];
    const seen = { listed: files.list("**/*.bin") };
    for (const path of paths) {
      let read;
      try { read = files.read(path); } catch { read = "throws"; }
      seen[path] = { exists: files.exists(path), read };
    }
    return seen;
  });
  const views = [];
  await step("Move", () => { commitChanges([moveFile("snap/a.bin", "img/b.bin")]); });
  views.push(await look("After the move"));
  await step("Branch", () => {
    commitChanges([createFile(files.exists("img/b.bin") ? "present.txt" : "missing.txt", "x\n")]);
  });
  // On along a chain, a delete, and onto a file that is on disk.
  await step("Move again", () => {
    commitChanges([
      moveFile("img/b.bin", "img/c.bin"),
      deleteFile("snap/d.bin"),
      deleteFile("snap/e.bin"),
      moveFile("snap/f.bin", "snap/e.bin"),
    ]);
  });
  views.push(await look("After the chain"));
  await step("Replace with text", () => {
    commitChanges([deleteFile("img/c.bin"), createFile("img/c.bin", "text now\n")]);
  });
  views.push(await look("After the replacement"));
  views.push(await step("Markers", () => files.list("*.txt")));
  return views;
"#,
    );
    let other: &[u8] = &[0xff, 0x00, 0xfe];
    let run = |dry_run: bool| {
        let h = with_binary_file();
        for name in ["d", "e"] {
            std::fs::write(h.target.path().join(format!("snap/{name}.bin")), BINARY).unwrap();
        }
        std::fs::write(h.target.path().join("snap/f.bin"), other).unwrap();
        let report = if dry_run {
            h.dry_run(&source)
        } else {
            h.start(&source, Value::Null)
        };
        (output(&report).unwrap(), h)
    };
    let (real, h) = run(false);
    assert_eq!(bytes(&h, "snap/e.bin"), other);
    let (dry, h) = run(true);
    assert_eq!(bytes(&h, "snap/a.bin"), BINARY, "the dry run wrote");
    assert_eq!(dry, real, "the dry run and the real run differ");

    let there = serde_json::json!({ "exists": true, "read": "throws" });
    let gone = serde_json::json!({ "exists": false, "read": "throws" });
    assert_eq!(dry[0]["img/b.bin"], there, "{dry:#}");
    assert_eq!(dry[0]["snap/a.bin"], gone, "{dry:#}");
    assert_eq!(dry[1]["img/b.bin"], gone, "{dry:#}");
    assert_eq!(dry[1]["img/c.bin"], there, "{dry:#}");
    assert_eq!(dry[1]["snap/d.bin"], gone, "{dry:#}");
    assert_eq!(dry[1]["snap/e.bin"], there, "{dry:#}");
    assert_eq!(
        dry[1]["listed"],
        serde_json::json!(["img/c.bin", "snap/e.bin"])
    );
    assert_eq!(
        dry[2]["img/c.bin"],
        serde_json::json!({ "exists": true, "read": "text now\n" })
    );
    assert_eq!(dry[3], serde_json::json!(["present.txt"]));
}

#[test]
fn a_large_file_that_is_not_text_moves() {
    // 32 MiB that are not UTF-8 (0xff never is).
    let large: Vec<u8> = (0..32 * 1024 * 1024u32)
        .map(|i| if i % 4096 == 0 { 0xff } else { (i % 251) as u8 })
        .collect();
    let source = workflow(
        r#"await step("Move", () => { commitChanges([moveFile("big.bin", "moved/big.bin")]); });"#,
    );
    for dry_run in [true, false] {
        let h = Harness::new();
        std::fs::write(h.target.path().join("big.bin"), &large).unwrap();
        let report = if dry_run {
            h.dry_run(&source)
        } else {
            h.start(&source, Value::Null)
        };
        output(&report).unwrap();
        if dry_run {
            assert!(bytes(&h, "big.bin") == large);
            let diffs = run_diffs(&h);
            let added = diff_of(&diffs, "moved/big.bin");
            assert!(added.contains(&format!("Binary file added ({} bytes)", large.len())));
            assert!(added.len() < 1024, "{} bytes of diff", added.len());
        } else {
            assert!(!h.exists("big.bin"));
            assert!(bytes(&h, "moved/big.bin") == large);
        }
    }
}

/// Latin-1 text is not UTF-8: moved and deleted as it is, never edited.
#[test]
fn a_latin1_file_moves_and_deletes_as_it_is_and_is_not_edited() {
    const LATIN1: &[u8] = b"const caf\xe9 = 1;\n";
    let h = Harness::new();
    std::fs::write(h.target.path().join("latin.js"), LATIN1).unwrap();
    std::fs::write(h.target.path().join("other.js"), LATIN1).unwrap();
    output(&h.start(
        &workflow(
            r#"await step("Move", () => {
    commitChanges([moveFile("latin.js", "moved/latin.js"), deleteFile("other.js")]);
  });"#,
        ),
        Value::Null,
    ))
    .unwrap();
    assert_eq!(bytes(&h, "moved/latin.js"), LATIN1);
    assert!(!h.exists("other.js"));

    let error = output(&h.start(
        &workflow(
            r#"await step("Edit", () => {
    commitChanges([parse({ path: "moved/latin.js", text: "x;" }).root().find("x").replace("y")]);
  });"#,
        ),
        Value::Null,
    ))
    .unwrap_err();
    assert!(
        error.contains("not UTF-8 text, so it cannot be edited"),
        "{error}"
    );
    assert_eq!(bytes(&h, "moved/latin.js"), LATIN1);
}

/// A file that is there but can't be read fails the step, saying so; it is
/// never skipped as if it were not there.
#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_fails_the_step_loudly() {
    use std::os::unix::fs::PermissionsExt;
    let cases = [
        (
            r#"deleteFile("locked.bin")"#,
            "locked.bin: cannot read the file",
        ),
        (
            r#"moveFile("locked.bin", "moved.bin")"#,
            "locked.bin: cannot read the file",
        ),
        (
            r#"parse({ path: "locked.js", text: "x;" }).root().find("x").replace("y")"#,
            "'locked.js' cannot be read",
        ),
    ];
    for (change, expected) in cases {
        let h = Harness::new();
        for path in ["locked.bin", "locked.js"] {
            let file = h.target.path().join(path);
            std::fs::write(&file, BINARY).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
        }
        if std::fs::read(h.target.path().join("locked.bin")).is_ok() {
            // Root reads anything: nothing to test.
            return;
        }
        let report = h.start(
            &workflow(&format!(
                r#"await step("Change", () => {{ commitChanges([{change}]); }});"#
            )),
            Value::Null,
        );
        let error = output(&report).unwrap_err();
        assert!(error.contains(expected), "{change}: {error}");
        assert!(h.exists("locked.bin") && !h.exists("moved.bin"));
        for path in ["locked.bin", "locked.js"] {
            let file = h.target.path().join(path);
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
    }
}

#[test]
fn a_file_deleted_and_created_again_in_one_commit_is_replaced() {
    let source = workflow(
        r#"await step("Replace", () => {
    commitChanges([
      deleteFile("a.txt"), createFile("a.txt", "new\n"),
      deleteFile("snap/a.bin"), createFile("snap/a.bin", "text now\n"),
      deleteFile("b.txt"), moveFile("c.txt", "b.txt"),
    ]);
  });"#,
    );
    for dry_run in [false, true] {
        let h = with_binary_file();
        h.write("a.txt", "old\n");
        h.write("b.txt", "b\n");
        h.write("c.txt", "c\n");
        let report = if dry_run {
            h.dry_run(&source)
        } else {
            h.start(&source, Value::Null)
        };
        output(&report).unwrap();
        if dry_run {
            assert_eq!(h.read("a.txt"), "old\n");
            assert_eq!(bytes(&h, "snap/a.bin"), BINARY);
            let diffs = run_diffs(&h);
            assert!(diff_of(&diffs, "a.txt").contains("+new"), "{diffs:?}");
            assert!(diff_of(&diffs, "snap/a.bin").contains("Binary file changed"));
            assert!(diff_of(&diffs, "b.txt").contains("+c"));
        } else {
            assert_eq!(h.read("a.txt"), "new\n");
            assert_eq!(h.read("snap/a.bin"), "text now\n");
            assert_eq!(h.read("b.txt"), "c\n");
            assert!(!h.exists("c.txt"));
        }
    }
}
#[cfg(unix)]
#[test]
fn moving_an_executable_binary_keeps_its_mode() {
    use std::os::unix::fs::PermissionsExt;
    let h = Harness::new();
    let tool = h.target.path().join("tool");
    std::fs::write(&tool, [0xff, 0, 1]).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o751)).unwrap();
    let report = h.start(
        &format!(
            r#"{IMPORTS}
export default async function main() {{
  await step("Move", () => {{ commitChanges([moveFile("tool", "renamed")]); }});
}}"#
        ),
        Value::Null,
    );
    output(&report).unwrap();
    let renamed = h.target.path().join("renamed");
    assert_eq!(std::fs::read(&renamed).unwrap(), [0xff, 0, 1]);
    assert_eq!(
        renamed.metadata().unwrap().permissions().mode() & 0o777,
        0o751
    );
}
