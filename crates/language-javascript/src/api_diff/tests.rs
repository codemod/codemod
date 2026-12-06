//! Fixture repositories with known API changes between two tags.

use std::path::Path;
use std::process::Command;

use super::{api_diff, ApiChange, ApiDiff, ApiDiffOptions, ChangeKind};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("git runs");
    assert!(
        status.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&status.stderr)
    );
}

fn write(dir: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

const PACKAGE: (&str, &str) = (
    "package.json",
    r#"{ "name": "lib", "exports": { ".": { "types": "./src/index.ts" } } }"#,
);

/// A repository with `v1` and `v2` tags: `before` committed and tagged,
/// then `remove` deleted and `after` written, committed and tagged.
fn repo(before: &[(&str, &str)], remove: &[&str], after: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    write(root, &[PACKAGE]);
    write(root, before);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "v1"]);
    git(root, &["tag", "v1"]);
    for path in remove {
        std::fs::remove_file(root.join(path)).unwrap();
    }
    write(root, after);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "--allow-empty", "-m", "v2"]);
    git(root, &["tag", "v2"]);
    dir
}

fn diff(dir: &tempfile::TempDir) -> ApiDiff {
    api_diff(
        dir.path(),
        "v1",
        Some("v2"),
        &ApiDiffOptions {
            package: Some("package.json".to_string()),
            ..ApiDiffOptions::default()
        },
    )
    .unwrap()
}

fn find<'d>(diff: &'d ApiDiff, kind: ChangeKind, symbol: &str) -> &'d ApiChange {
    diff.changes
        .iter()
        .find(|change| change.kind == kind && change.symbol == symbol)
        .unwrap_or_else(|| {
            panic!(
                "no {kind:?} change of {symbol} in:\n{}",
                serde_json::to_string_pretty(&diff.changes).unwrap()
            )
        })
}

#[test]
fn removed_export_is_breaking() {
    let dir = repo(
        &[(
            "src/index.ts",
            "export function keep(a: string): string { return a; }\nexport function drop(): void {}\n",
        )],
        &[],
        &[(
            "src/index.ts",
            "export function keep(a: string): string { return a; }\n",
        )],
    );
    let diff = diff(&dir);
    let change = find(&diff, ChangeKind::Removed, "drop");
    assert!(change.breaking);
    assert_eq!(change.modules, vec!["lib"]);
    let from = change.from.as_ref().unwrap();
    assert_eq!((from.file.as_str(), from.line), ("src/index.ts", 2));
    assert_eq!(from.reference, "v1");
    assert!(change.to.is_none());
    assert_eq!(diff.summary.breaking, 1, "{:#?}", diff.changes);
}

#[test]
fn renamed_function_is_matched_by_body() {
    let body =
        "{ const total = items.reduce((sum, item) => sum + item.price, 0); return total * 1.2; }";
    let dir = repo(
        &[(
            "src/index.ts",
            &format!("export function charge(items: Item[]): number {body}\nexport interface Item {{ price: number }}\n"),
        )],
        &[],
        &[(
            "src/index.ts",
            &format!("export interface Item {{ price: number }}\n\nexport function chargeAll(items: Item[]): number {body}\n"),
        )],
    );
    let diff = diff(&dir);
    let change = find(&diff, ChangeKind::Renamed, "charge");
    assert!(change.breaking);
    assert_eq!(change.to.as_ref().unwrap().symbol, "chargeAll");
    assert_eq!(change.to.as_ref().unwrap().line, 3);
    assert_eq!(change.similarity, Some(1.0));
    assert_eq!(diff.changes.len(), 1, "{:#?}", diff.changes);
}

#[test]
fn required_param_breaks_optional_param_does_not() {
    let dir = repo(
        &[(
            "src/index.ts",
            "export function a(x: string): void {}\nexport function b(x: string): void {}\n",
        )],
        &[],
        &[(
            "src/index.ts",
            "export function a(x: string, y: number): void {}\nexport function b(x: string, y?: number): void {}\n",
        )],
    );
    let diff = diff(&dir);
    let a = find(&diff, ChangeKind::Signature, "a");
    assert!(a.breaking);
    assert!(
        a.description
            .contains("required parameter `y: number` added"),
        "{}",
        a.description
    );
    let b = find(&diff, ChangeKind::Signature, "b");
    assert!(!b.breaking);
    assert!(
        b.description
            .contains("optional parameter `y?: number` added"),
        "{}",
        b.description
    );
}

#[test]
fn narrowed_types_break_widened_do_not() {
    let dir = repo(
        &[(
            "src/index.ts",
            r#"export type Mode = "a" | "b" | "c";
export type Level = "low" | "high";
export function run(input: string | number): string | undefined { return undefined; }
export function name(): string | undefined { return undefined; }
"#,
        )],
        &[],
        &[(
            "src/index.ts",
            r#"export type Mode = "a" | "b";
export type Level = "low" | "high" | "max";
export function run(input: string): string | undefined { return undefined; }
export function name(): string { return ""; }
"#,
        )],
    );
    let diff = diff(&dir);
    let mode = find(&diff, ChangeKind::Type, "Mode");
    assert!(
        mode.breaking && mode.description.contains("narrowed"),
        "{}",
        mode.description
    );
    let level = find(&diff, ChangeKind::Type, "Level");
    assert!(
        !level.breaking && level.description.contains("widened"),
        "{}",
        level.description
    );
    let run = find(&diff, ChangeKind::Signature, "run");
    assert!(
        run.breaking && run.description.contains("parameter `input` type narrowed"),
        "{}",
        run.description
    );
    // A narrower return type is fine for callers.
    let name = find(&diff, ChangeKind::Signature, "name");
    assert!(!name.breaking, "{}", name.description);
}

#[test]
fn moved_file_with_a_re_export_is_not_breaking() {
    let dir = repo(
        &[
            ("src/index.ts", "export * from \"./util\";\n"),
            (
                "src/util.ts",
                "export function slug(text: string): string { return text; }\n",
            ),
        ],
        &["src/util.ts"],
        &[
            ("src/index.ts", "export * from \"./lib/strings\";\n"),
            (
                "src/lib/strings.ts",
                "// moved\n\nexport function slug(text: string): string { return text; }\n",
            ),
        ],
    );
    let diff = diff(&dir);
    let change = find(&diff, ChangeKind::Moved, "slug");
    assert!(!change.breaking);
    assert_eq!(change.from.as_ref().unwrap().file, "src/util.ts");
    assert_eq!(change.from.as_ref().unwrap().line, 1);
    assert_eq!(change.to.as_ref().unwrap().file, "src/lib/strings.ts");
    assert_eq!(change.to.as_ref().unwrap().line, 3);
    assert_eq!(diff.summary.breaking, 0, "{:#?}", diff.changes);
}

#[test]
fn moved_between_modules_and_members() {
    let package = (
        "package.json",
        r#"{ "name": "lib", "exports": { ".": "./src/index.ts", "./old": "./src/old.ts", "./new": "./src/new.ts" } }"#,
    );
    let dir = repo(
        &[
            package,
            ("src/index.ts", "export {};\n"),
            (
                "src/old.ts",
                "export function helper(n: number): number { return n; }\nexport function other(): void {}\n",
            ),
            ("src/new.ts", "export function fresh(): void {}\n"),
        ],
        &[],
        &[
            ("src/old.ts", "export function other(): void {}\n"),
            (
                "src/new.ts",
                "export function fresh(): void {}\nexport function helper(n: number): number { return n; }\n",
            ),
        ],
    );
    let diff = diff(&dir);
    let change = find(&diff, ChangeKind::Moved, "helper");
    assert!(change.breaking);
    assert_eq!(change.modules, vec!["lib/old", "lib/new"]);
}

#[test]
fn options_members_and_deprecation() {
    let dir = repo(
        &[(
            "src/index.ts",
            r#"export interface Options { root: string; depth?: number }
export interface Result { files: string[] }
export function scan(options: Options): Result { return { files: [] }; }
export function legacy(): void {}
"#,
        )],
        &[],
        &[(
            "src/index.ts",
            r#"export interface Options { root: string; depth?: number; follow?: boolean; mode: "fast" | "full" }
export interface Result { files: string[]; skipped: string[] }
export function scan(options: Options): Result { return { files: [], skipped: [] }; }
/** @deprecated Use `scan`. */
export function legacy(): void {}
"#,
        )],
    );
    let diff = diff(&dir);
    assert!(!find(&diff, ChangeKind::Added, "Options.follow").breaking);
    // Every caller has to pass it now.
    assert!(find(&diff, ChangeKind::Added, "Options.mode").breaking);
    // The API returns it: more on it breaks nobody.
    assert!(!find(&diff, ChangeKind::Added, "Result.skipped").breaking);
    let legacy = find(&diff, ChangeKind::Deprecated, "legacy");
    assert!(!legacy.breaking);
    assert!(
        legacy.description.ends_with("deprecated: Use `scan`."),
        "{}",
        legacy.description
    );
}

#[test]
fn ambient_modules_and_aliases_count_once() {
    let package = (
        "package.json",
        r#"{ "name": "kit", "exports": { "./ai": { "types": "./types/ai.d.ts" } } }"#,
    );
    let dir = repo(
        &[
            package,
            ("types/ai.d.ts", "export * from \"kit:ai\";\n"),
            (
                "types/modules/ai.d.ts",
                "declare module \"kit:ai\" {\n  export function ask(prompt: string): Promise<string>;\n}\n",
            ),
        ],
        &[],
        &[(
            "types/modules/ai.d.ts",
            "declare module \"kit:ai\" {\n  export function ask(prompt: string, options: { model: string }): Promise<string>;\n}\n",
        )],
    );
    let diff = api_diff(
        dir.path(),
        "v1",
        Some("v2"),
        &ApiDiffOptions {
            package: Some("package.json".to_string()),
            ..ApiDiffOptions::default()
        },
    )
    .unwrap();
    assert_eq!(diff.changes.len(), 1, "{:#?}", diff.changes);
    let change = &diff.changes[0];
    assert_eq!(change.kind, ChangeKind::Signature);
    assert!(change.breaking);
    assert_eq!(change.modules, vec!["kit/ai", "kit:ai"]);
}

#[test]
fn experimental_declarations_are_flagged() {
    let dir = repo(
        &[(
            "src/index.ts",
            "/** @experimental */\nexport declare class Node {\n  /** Where it is defined. */\n  definition(): Node | null;\n}\nexport function stable(): void {}\n",
        )],
        &[],
        &[("src/index.ts", "/** @experimental */\nexport declare class Node {}\n")],
    );
    let diff = diff(&dir);
    let member = find(&diff, ChangeKind::Removed, "Node.definition");
    assert!(member.breaking && member.experimental);
    let stable = find(&diff, ChangeKind::Removed, "stable");
    assert!(stable.breaking && !stable.experimental);
    assert_eq!(
        (diff.summary.breaking, diff.summary.breaking_stable),
        (2, 1)
    );
}

#[test]
fn reads_refs_without_touching_the_working_tree() {
    let dir = repo(
        &[("src/index.ts", "export const a = 1;\n")],
        &[],
        &[("src/index.ts", "export const a = 1;\nexport const b = 2;\n")],
    );
    // Uncommitted work stays as it is, and is what `to: None` reads.
    write(
        dir.path(),
        &[(
            "src/index.ts",
            "export const a = 1;\nexport const c: number = 3;\n",
        )],
    );
    let status = |dir: &Path| {
        Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(dir)
            .output()
            .unwrap()
            .stdout
    };
    let before = status(dir.path());
    let diff = api_diff(
        dir.path(),
        "v1",
        None,
        &ApiDiffOptions {
            package: Some("package.json".to_string()),
            ..ApiDiffOptions::default()
        },
    )
    .unwrap();
    assert_eq!(status(dir.path()), before);
    assert_eq!(diff.to.reference, "working tree");
    let added = find(&diff, ChangeKind::Added, "c");
    assert!(!added.breaking);
    assert!(diff.changes.iter().all(|change| change.symbol != "b"));
}

#[test]
fn unknown_ref_is_an_error() {
    let dir = repo(&[("src/index.ts", "export const a = 1;\n")], &[], &[]);
    let error = api_diff(dir.path(), "nope", None, &ApiDiffOptions::default()).unwrap_err();
    assert!(error.contains("nope"), "{error}");
}
