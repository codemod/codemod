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

use super::timeline::{timeline, EventKind, TimelineOptions};

fn commit(dir: &Path, tag: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", tag]);
    git(dir, &["tag", tag]);
}

#[test]
fn timeline_follows_a_private_symbol_through_an_existing_destination_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    write(
        root,
        &[
            ("src/a.ts", "// empty"),
            ("src/b.ts", "export const unrelated = 1;"),
        ],
    );
    commit(root, "baseline");

    let old = "function charge(n: number): number { return n * 19; }";
    let new = "function chargeAll(n: number): number { return n * 19; }";
    write(root, &[("src/a.ts", old)]);
    commit(root, "birth");
    write(root, &[("README", "not a relevant commit")]);
    commit(root, "noise");
    write(
        root,
        &[("src/a.ts", &format!("{old}\nexport {{ charge as bill }};"))],
    );
    commit(root, "exported");
    write(
        root,
        &[
            ("src/a.ts", "// retained"),
            (
                "src/b.ts",
                &format!("export const unrelated = 1;\n{new}\nexport {{ chargeAll as bill }};"),
            ),
        ],
    );
    commit(root, "moved");
    write(root, &[("src/b.ts", "export const unrelated = 1;\nfunction chargeAll(n: number, fee = 0): number { return n * 19 + fee; }\nexport { chargeAll as bill };")]);
    commit(root, "signature");
    write(root, &[("src/b.ts", "export const unrelated = 1;\nfunction chargeAll(n: number, fee = 0): number { return n * 19 + fee; }")]);
    commit(root, "private");
    write(root, &[("src/b.ts", "export const unrelated = 1;")]);
    commit(root, "deleted");
    // Timeline must not see changes on disk.
    write(
        root,
        &[("src/b.ts", "export function chargeAll(): void {}")],
    );

    let options = TimelineOptions {
        from: Some("baseline".into()),
        to: None,
    };
    let older = timeline(root, "src/a.ts:charge", &options).unwrap();
    let newer = timeline(root, "src/b.ts:chargeAll", &options).unwrap();
    assert_eq!(older.commits_examined, 6);
    assert_eq!(newer.commits_examined, 6);
    assert_eq!(
        serde_json::to_value(&older.events).unwrap(),
        serde_json::to_value(&newer.events).unwrap()
    );
    assert_eq!(
        older
            .events
            .iter()
            .map(|event| event.kind)
            .collect::<Vec<_>>(),
        [
            EventKind::Introduced,
            EventKind::ExportAdded,
            EventKind::Renamed,
            EventKind::Moved,
            EventKind::SignatureChanged,
            EventKind::ExportRemoved,
            EventKind::Deleted,
        ]
    );
    let moved = &older.events[3];
    assert_eq!(moved.before.as_ref().unwrap().file, "src/a.ts");
    assert_eq!(moved.after.as_ref().unwrap().file, "src/b.ts");
    assert_eq!(older.events[1].export_name.as_deref(), Some("bill"));
    assert_eq!(older.events[5].export_name.as_deref(), Some("bill"));

    let scoped = timeline(
        &root.join("src"),
        "b.ts:bill",
        &TimelineOptions {
            from: Some("moved".into()),
            to: Some("signature".into()),
        },
    )
    .unwrap();
    assert_eq!(scoped.events.len(), 1);
    assert_eq!(scoped.events[0].kind, EventKind::SignatureChanged);
    assert_eq!(scoped.events[0].after.as_ref().unwrap().file, "b.ts");

    let quiet = timeline(
        root,
        "src/a.ts:charge",
        &TimelineOptions {
            from: Some("birth".into()),
            to: Some("noise".into()),
        },
    )
    .unwrap();
    assert!(quiet.events.is_empty());
    assert_eq!(quiet.commits_examined, 0);
}

#[test]
fn timeline_file_tracks_git_renames_and_first_parent_merges() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q", "-b", "main"]);
    write(
        root,
        &[("original.ts", "export interface Item { x: number }")],
    );
    commit(root, "birth");
    git(root, &["checkout", "-q", "-b", "topic"]);
    git(root, &["mv", "original.ts", "next.ts"]);
    commit(root, "rename");
    git(root, &["checkout", "-q", "main"]);
    git(root, &["merge", "-q", "--no-ff", "topic", "-m", "merge"]);
    let result = timeline(root, "next.ts", &TimelineOptions::default()).unwrap();
    assert_eq!(result.commits_examined, 2);
    let file_events = result
        .events
        .iter()
        .filter(|event| {
            event
                .before
                .as_ref()
                .or(event.after.as_ref())
                .unwrap()
                .symbol
                .is_none()
        })
        .collect::<Vec<_>>();
    assert_eq!(file_events.len(), 2);
    assert_eq!(file_events[0].kind, EventKind::Introduced);
    assert_eq!(file_events[1].kind, EventKind::Moved);
    assert_eq!(file_events[1].commit, result.to);
    assert_eq!(file_events[1].before.as_ref().unwrap().file, "original.ts");
    assert_eq!(file_events[1].after.as_ref().unwrap().file, "next.ts");
}

#[test]
fn timeline_records_arrow_signatures_and_does_not_guess_ambiguous_renames() {
    let dir = repo(
        &[(
            "api.ts",
            "export const old = (x: number): number => x * 42;",
        )],
        &[],
        &[(
            "api.ts",
            "export const next = (x: number, y?: number): number => x * 42;",
        )],
    );
    let options = TimelineOptions {
        from: Some("v1".into()),
        to: Some("v2".into()),
    };
    let trace = timeline(dir.path(), "api.ts:old", &options).unwrap();
    assert_eq!(
        trace.events.iter().map(|e| e.kind).collect::<Vec<_>>(),
        [EventKind::Renamed, EventKind::SignatureChanged,]
    );
    assert!(trace.events[1]
        .after
        .as_ref()
        .unwrap()
        .signature
        .as_ref()
        .unwrap()
        .contains("y?: number"));
    write(dir.path(), &[("api.ts", "export const a = (x: number, y?: number): number => x * 42;\nexport const b = (x: number, y?: number): number => x * 42;")]);
    commit(dir.path(), "ambiguous");
    let trace = timeline(
        dir.path(),
        "api.ts:next",
        &TimelineOptions {
            from: Some("v2".into()),
            to: None,
        },
    )
    .unwrap();
    assert_eq!(trace.events.len(), 1);
    assert_eq!(trace.events[0].kind, EventKind::Deleted);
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
