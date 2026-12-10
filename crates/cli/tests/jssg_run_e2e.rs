//! `codemod jssg run` end to end, on the real binary.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// Appends `// touched by <file>` to every `// touch: <path>` the file names
/// (relative to the target), turns `OLD` into `NEW` in the file itself, and
/// throws after the touches when the file says `// throw`.
const CROSS_FILE: &str = r#"
import { jssgTransform } from "codemod:ast-grep";

export default async function transform(root: any, options: any) {
  const text: string = root.root().text();
  const name = root.filename().split(/[\\/]/).pop();
  for (const match of text.matchAll(/\/\/ touch: (\S+)/g)) {
    await jssgTransform(
      (r: any) => r.root().text() + `// touched by ${name}\n`,
      `${options.targetDir}/${match[1]}`,
      "typescript",
    );
  }
  if (text.includes("// throw")) throw new Error(`${name} fails on purpose`);
  const edit = text.replace("OLD", "NEW");
  return edit === text ? null : edit;
}
"#;

const FILES: usize = 24;

fn write(dir: &Path, path: &str, text: &str) {
    let full = dir.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

struct Fixture {
    package: TempDir,
    target: TempDir,
}

impl Fixture {
    /// `FILES` files that each change `shared/index.ts`, plus `extra`.
    fn new(extra: &[(&str, &str)]) -> Self {
        let fixture = Self {
            package: TempDir::new().unwrap(),
            target: TempDir::new().unwrap(),
        };
        write(fixture.package.path(), "codemod.ts", CROSS_FILE);
        write(fixture.target.path(), "shared/index.ts", "export {};\n");
        for i in 0..FILES {
            write(
                fixture.target.path(),
                &format!("src/f{i:02}.ts"),
                &format!("// touch: shared/index.ts\nconst v{i} = 'OLD';\n"),
            );
        }
        for (path, text) in extra {
            write(fixture.target.path(), path, text);
        }
        fixture
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.target.path().join(path)).unwrap()
    }

    fn run(&self, extra: &[&str]) -> Output {
        self.run_with_threads("8", extra)
    }

    fn run_with_threads(&self, threads: &str, extra: &[&str]) -> Output {
        let script = self.package.path().join("codemod.ts");
        let mut args = vec![
            "jssg",
            "run",
            script.to_str().unwrap(),
            "--language",
            "typescript",
            "--target",
            self.target.path().to_str().unwrap(),
            "--allow-dirty",
            "--no-interactive",
            "--max-threads",
            threads,
        ];
        args.extend_from_slice(extra);
        Command::new(env!("CARGO_BIN_EXE_codemod"))
            .args(&args)
            .env("DISABLE_ANALYTICS", "true")
            .output()
            .expect("failed to run codemod")
    }

    /// The sorted lines of `shared/index.ts`.
    fn shared_lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .read("shared/index.ts")
            .lines()
            .map(str::to_string)
            .collect();
        lines.sort();
        lines
    }
}

fn touched_by_all() -> Vec<String> {
    let mut lines: Vec<String> = (0..FILES)
        .map(|i| format!("// touched by f{i:02}.ts"))
        .collect();
    lines.push("export {};".to_string());
    lines.sort();
    lines
}

#[test]
fn jssg_run_drives_async_transforms_from_file_workers() {
    let fixture = Fixture::new(&[]);
    write(
        fixture.package.path(),
        "codemod.ts",
        r#"
export default async function transform(root: any) {
  await new Promise(resolve => setTimeout(resolve, 1));
  return root.root().text().replace("OLD", "NEW");
}
"#,
    );
    for threads in ["1", "8"] {
        let output = fixture.run_with_threads(threads, &["--dry-run", "--no-color"]);
        assert!(output.status.success(), "{}", text(&output));
        assert_eq!(text(&output).matches("+const v").count(), FILES);
    }
}

/// Many files changing one shared file with `jssgTransform` all keep their
/// change, every time.
#[test]
fn jssg_run_keeps_every_files_change_to_a_shared_file() {
    for attempt in 0..5 {
        let fixture = Fixture::new(&[]);
        let output = fixture.run(&[]);
        assert!(output.status.success(), "{}", text(&output));
        assert_eq!(
            fixture.shared_lines(),
            touched_by_all(),
            "attempt {attempt}: {}",
            text(&output)
        );
        for i in 0..FILES {
            assert_eq!(
                fixture.read(&format!("src/f{i:02}.ts")),
                format!("// touch: shared/index.ts\nconst v{i} = 'NEW';\n")
            );
        }
    }
}

/// A file whose transform fails keeps none of its changes to other files;
/// the others' changes stay.
#[test]
fn jssg_run_drops_a_failed_files_changes_to_other_files() {
    let fixture = Fixture::new(&[(
        "src/bad.ts",
        "// touch: shared/index.ts\n// throw\nconst bad = 'OLD';\n",
    )]);
    let output = fixture.run(&[]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(text(&output).contains("bad.ts fails on purpose"));
    // Piped, so no color codes in the error.
    assert!(!text(&output).contains('\u{1b}'), "{}", text(&output));
    assert_eq!(fixture.shared_lines(), touched_by_all());
    assert_eq!(
        fixture.read("src/bad.ts"),
        "// touch: shared/index.ts\n// throw\nconst bad = 'OLD';\n"
    );
}

#[test]
fn standalone_transforms_can_create_target_files_without_allow_fs() {
    let fixture = Fixture::new(&[]);
    write(
        fixture.package.path(),
        "codemod.ts",
        r#"
import { files } from "codemod/files";
export default function transform(root) {
  if (root.filename().endsWith("index.ts")) {
    files.create("generated/index.txt", files.read("shared/index.ts"));
  }
  return null;
}
"#,
    );
    let dry = fixture.run(&["--dry-run"]);
    assert!(dry.status.success(), "{}", text(&dry));
    assert!(text(&dry).contains("generated/index.txt"));
    assert!(!fixture.target.path().join("generated").exists());
    let run = fixture.run(&[]);
    assert!(run.status.success(), "{}", text(&run));
    assert_eq!(fixture.read("generated/index.txt"), "export {};\n");
}

/// `CROSS_FILE`, but a file that says `// unwritable` is swapped for a
/// directory while it is transformed, so writing its change back fails.
/// Read-only permission bits would not do: root (as on the CI runners)
/// writes through them.
fn unwritable_codemod() -> String {
    let swap = r#"if (text.includes("// unwritable")) {
    fs.rmSync(root.filename());
    fs.mkdirSync(root.filename());
  }
  if (text.includes("// throw"))"#;
    format!(
        "import fs from \"fs\";\n{}",
        CROSS_FILE.replacen(r#"if (text.includes("// throw"))"#, swap, 1)
    )
}

/// A file that can't be written fails the run, and says so once.
#[test]
fn jssg_run_reports_a_write_error_once() {
    let fixture = Fixture::new(&[("src/ro.ts", "// unwritable\nconst ro = 'OLD';\n")]);
    write(fixture.package.path(), "codemod.ts", &unwritable_codemod());
    let output = fixture.run(&["--allow-fs"]);
    assert!(!output.status.success(), "{}", text(&output));
    assert_eq!(
        text(&output)
            .matches("Failed to write modified file")
            .count(),
        1,
        "{}",
        text(&output)
    );
    assert!(fixture.target.path().join("src/ro.ts").is_dir());
}

/// Without a terminal nothing is asked: a capability given with its flag is
/// used, and one that wasn't fails the run naming the flag.
#[test]
fn jssg_run_without_a_terminal_uses_the_capability_flags_given() {
    let fixture = Fixture::new(&[]);
    write(
        fixture.package.path(),
        "codemod.ts",
        r#"
import * as childProcess from "child_process";
export default function transform(root: any) {
  const text: string = root.root().text();
  const granted = typeof childProcess.spawn === "function";
  return granted && text.includes("OLD") ? text.replace("OLD", "NEW") : null;
}
"#,
    );
    let output = fixture.run(&[]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    assert!(
        text(&output).contains("pass --allow-child-process"),
        "{}",
        text(&output)
    );
    assert!(fixture.read("src/f00.ts").contains("'OLD'"));

    let output = fixture.run(&["--allow-child-process"]);
    assert!(output.status.success(), "{}", text(&output));
    assert!(
        fixture.read("src/f00.ts").contains("'NEW'"),
        "{}",
        text(&output)
    );
}

/// A JavaScript error does not hide another file's error.
#[test]
fn jssg_run_reports_every_files_error() {
    let fixture = Fixture::new(&[
        ("src/bad.ts", "// throw\nconst bad = 'OLD';\n"),
        ("src/ro.ts", "// unwritable\nconst ro = 'OLD';\n"),
    ]);
    write(fixture.package.path(), "codemod.ts", &unwritable_codemod());
    let output = fixture.run(&["--allow-fs"]);
    assert_eq!(output.status.code(), Some(1), "{}", text(&output));
    let text = text(&output);
    assert!(text.contains("bad.ts fails on purpose"), "{text}");
    assert!(text.contains("Failed to write modified file"), "{text}");
    assert!(text.contains("jssg run failed with 2 errors"), "{text}");
}

/// A dry run writes nothing, and shows the shared file's diff with every
/// file's change.
#[test]
fn jssg_run_dry_run_shows_every_change_and_writes_nothing() {
    let fixture = Fixture::new(&[]);
    let output = fixture.run(&["--dry-run", "--no-color"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(fixture.read("shared/index.ts"), "export {};\n");
    let out = text(&output);
    for i in 0..FILES {
        assert!(
            out.contains(&format!("+// touched by f{i:02}.ts")),
            "missing f{i:02}.ts in:\n{out}"
        );
    }
}

/// Files that change each other wait for each other's transaction instead
/// of losing a change or failing, however the threads interleave.
#[test]
fn jssg_run_files_changing_each_other_keep_both_changes() {
    for attempt in 0..5 {
        let pairs: Vec<(String, String)> = (0..8)
            .flat_map(|i| {
                [
                    (
                        format!("src/p{i}a.ts"),
                        format!("// touch: src/p{i}b.ts\nconst a = 'OLD';\n"),
                    ),
                    (
                        format!("src/p{i}b.ts"),
                        format!("// touch: src/p{i}a.ts\nconst b = 'OLD';\n"),
                    ),
                ]
            })
            .collect();
        let extra: Vec<(&str, &str)> = pairs
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str()))
            .collect();
        let fixture = Fixture::new(&extra);
        let output = fixture.run(&[]);
        assert!(
            output.status.success(),
            "attempt {attempt}: {}",
            text(&output)
        );
        for i in 0..8 {
            assert_eq!(
                fixture.read(&format!("src/p{i}a.ts")),
                format!("// touch: src/p{i}b.ts\nconst a = 'NEW';\n// touched by p{i}b.ts\n"),
                "attempt {attempt}"
            );
            assert_eq!(
                fixture.read(&format!("src/p{i}b.ts")),
                format!("// touch: src/p{i}a.ts\nconst b = 'NEW';\n// touched by p{i}a.ts\n"),
                "attempt {attempt}"
            );
        }
        assert_eq!(fixture.shared_lines(), touched_by_all());
    }
}

/// A transform that writes another file with `root.write()` starts from that
/// file's text after its own transform, and the run keeps both changes.
#[test]
fn jssg_run_keeps_a_files_change_and_a_later_root_write_to_it() {
    let package = TempDir::new().unwrap();
    let target = TempDir::new().unwrap();
    write(
        package.path(),
        "codemod.js",
        r#"
import { symbols } from "codemod:semantic";

export default function transform(root) {
  const text = root.root().text();
  if (text.includes("import")) {
    const spec = root.root().find({ rule: { kind: "import_specifier" } });
    const [def] = symbols("typescript").definition.get(spec.field("name")) ?? [];
    const lib = def?.node.getRoot();
    if (!lib || !lib.filename().endsWith("a_lib.ts")) throw new Error("no definition");
    lib.write(lib.root().text() + "// written by b_user\n");
    return null;
  }
  const edit = text.replace("OLD", "NEW");
  return edit === text ? null : edit;
}
"#,
    );
    write(target.path(), "a_lib.ts", "export const x = 'OLD';\n");
    write(
        target.path(),
        "b_user.ts",
        "import { x } from \"./a_lib\";\nconsole.log(x);\n",
    );
    let script = package.path().join("codemod.js");
    let output = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args([
            "jssg",
            "run",
            script.to_str().unwrap(),
            "--language",
            "typescript",
            "--target",
            target.path().to_str().unwrap(),
            "--semantic-workspace",
            target.path().to_str().unwrap(),
            "--allow-dirty",
            "--no-interactive",
            "--max-threads",
            "1",
        ])
        .env("DISABLE_ANALYTICS", "true")
        .output()
        .expect("failed to run codemod");
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(target.path().join("a_lib.ts")).unwrap(),
        "export const x = 'NEW';\n// written by b_user\n",
        "{}",
        text(&output)
    );
}

/// Renaming a symlink with `jssgTransform` moves the link: the file it
/// points to stays.
#[cfg(unix)]
#[test]
fn jssg_run_renaming_a_symlink_keeps_its_target() {
    let package = TempDir::new().unwrap();
    let target = TempDir::new().unwrap();
    write(
        package.path(),
        "codemod.ts",
        r#"
import { jssgTransform } from "codemod:ast-grep";

export default async function transform(root: any, options: any) {
  if (!root.filename().endsWith("main.ts")) return null;
  await jssgTransform(
    (r: any) => {
      r.rename("renamed.ts");
      return r.root().text().replace("OLD", "NEW");
    },
    `${options.targetDir}/link.ts`,
    "typescript",
  );
  return null;
}
"#,
    );
    write(target.path(), "main.ts", "export {};\n");
    write(target.path(), "real.ts", "const x = 'OLD';\n");
    std::os::unix::fs::symlink(target.path().join("real.ts"), target.path().join("link.ts"))
        .unwrap();
    let script = package.path().join("codemod.ts");
    let output = Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args([
            "jssg",
            "run",
            script.to_str().unwrap(),
            "--language",
            "typescript",
            "--target",
            target.path().to_str().unwrap(),
            "--allow-dirty",
            "--no-interactive",
        ])
        .env("DISABLE_ANALYTICS", "true")
        .output()
        .expect("failed to run codemod");
    assert!(output.status.success(), "{}", text(&output));
    assert!(target.path().join("real.ts").exists(), "{}", text(&output));
    assert!(!target.path().join("link.ts").exists(), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(target.path().join("renamed.ts")).unwrap(),
        "const x = 'NEW';\n"
    );
}

/// A transform reads the target with `fs`, but writes through it only with
/// `--allow-fs`; without it the file fails with an error naming the flag.
#[test]
fn jssg_run_fs_writes_need_allow_fs() {
    let package = TempDir::new().unwrap();
    let target = TempDir::new().unwrap();
    write(
        package.path(),
        "codemod.ts",
        r#"
import fs from "fs";

export default function transform(root: any) {
  const text = fs.readFileSync(root.filename(), "utf-8");
  fs.writeFileSync(`${root.filename()}.bak`, text);
  return null;
}
"#,
    );
    write(target.path(), "a.ts", "const a = 1;\n");
    let run = |extra: &[&str]| {
        let script = package.path().join("codemod.ts");
        let mut args = vec![
            "jssg",
            "run",
            script.to_str().unwrap(),
            "--language",
            "typescript",
            "--target",
            target.path().to_str().unwrap(),
            "--allow-dirty",
            "--no-interactive",
        ];
        args.extend_from_slice(extra);
        Command::new(env!("CARGO_BIN_EXE_codemod"))
            .args(&args)
            .env("DISABLE_ANALYTICS", "true")
            .output()
            .expect("failed to run codemod")
    };

    let output = run(&[]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(
        text(&output).contains("fs.writeFileSync needs the fs capability"),
        "{}",
        text(&output)
    );
    assert!(text(&output).contains("--allow-fs"), "{}", text(&output));
    assert!(!target.path().join("a.ts.bak").exists());

    let output = run(&["--allow-fs"]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(target.path().join("a.ts.bak")).unwrap(),
        "const a = 1;\n"
    );
}

/// tmpdir-to-tmpdir, from nodejs/userland-migrations, replaces `{ tmpDir }`
/// and also `tmpDir` inside it. A transform with no codemod.yaml runs in 2.1
/// compatibility mode, where the first edit wins as in 2.1, with a notice;
/// `--compat off` gives 2.2's error.
#[test]
fn jssg_run_keeps_2_1_overlaps_in_compatibility_mode() {
    let package = TempDir::new().unwrap();
    let target = TempDir::new().unwrap();
    write(
        package.path(),
        "codemod.ts",
        r#"
export default function transform(root: any) {
  const node = root.root();
  const imports = node.find({ rule: { kind: "named_imports" } });
  if (!imports) return null;
  const name = imports.find({ rule: { kind: "identifier", regex: "^tmpDir$" } });
  return node.commitEdits([imports.replace("{ tmpdir }"), name.replace("tmpdir")]);
}
"#,
    );
    let run = |extra: &[&str]| {
        write(target.path(), "a.ts", "import { tmpDir } from \"os\";\n");
        let script = package.path().join("codemod.ts");
        let mut args = vec![
            "jssg",
            "run",
            script.to_str().unwrap(),
            "--language",
            "typescript",
            "--target",
            target.path().to_str().unwrap(),
            "--allow-dirty",
            "--no-interactive",
        ];
        args.extend_from_slice(extra);
        Command::new(env!("CARGO_BIN_EXE_codemod"))
            .args(&args)
            .env("DISABLE_ANALYTICS", "true")
            .output()
            .expect("failed to run codemod")
    };

    let output = run(&[]);
    assert!(output.status.success(), "{}", text(&output));
    assert_eq!(
        fs::read_to_string(target.path().join("a.ts")).unwrap(),
        "import { tmpdir } from \"os\";\n"
    );
    assert!(
        text(&output).contains("in 2.1 compatibility mode. Run 'codemod workflow upgrade'"),
        "{}",
        text(&output)
    );

    let output = run(&["--compat", "off"]);
    assert!(
        text(&output).contains("edits overlap at 7..17"),
        "{}",
        text(&output)
    );
    assert_eq!(
        fs::read_to_string(target.path().join("a.ts")).unwrap(),
        "import { tmpDir } from \"os\";\n"
    );
}
