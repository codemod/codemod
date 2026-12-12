//! `with_selection_walk`: whole-workspace lookups read only the files the
//! provider was told about (a `forEachFile` step's selection) and those
//! lookups resolve to, instead of walking the workspace.

use language_core::{ByteRange, SemanticProvider};
use language_javascript::OxcSemanticProvider;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const LIB: &str = "export function sign(data: string) {\n  return data;\n}\n";
const SELECTED: &str = "import { sign } from \"./lib\";\nsign(\"a\");\n";
const OTHER: &str = "import { sign } from \"./lib\";\nexport const b = sign(\"b\");\n";

fn workspace() -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (file, text) in [
        ("lib.ts", LIB),
        ("selected.ts", SELECTED),
        ("other.ts", OTHER),
    ] {
        std::fs::write(root.join(file), text).unwrap();
    }
    (dir, root)
}

/// The files `references()` of `sign` in lib.ts finds, with lib.ts and
/// selected.ts handed over up front, as a step that selected them does.
fn files_referencing_sign(root: &Path, provider: OxcSemanticProvider) -> BTreeSet<String> {
    for file in ["lib.ts", "selected.ts"] {
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        provider.notify_file_processed(&path, &text).unwrap();
    }
    let start = LIB.find("sign").unwrap() as u32;
    provider
        .find_references(&root.join("lib.ts"), ByteRange::new(start, start + 4))
        .unwrap()
        .files
        .into_iter()
        .map(|file| {
            file.file_path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

#[test]
fn the_workspace_walk_sees_a_use_outside_the_selection() {
    let (_dir, root) = workspace();
    let found = files_referencing_sign(&root, OxcSemanticProvider::workspace_scope(root.clone()));
    assert!(found.contains("selected.ts"), "{found:?}");
    assert!(found.contains("other.ts"), "{found:?}");
}

#[test]
fn the_default_is_the_workspace_walk() {
    let (_dir, root) = workspace();
    let default = files_referencing_sign(&root, OxcSemanticProvider::workspace_scope(root.clone()));
    let explicit = files_referencing_sign(
        &root,
        OxcSemanticProvider::workspace_scope(root.clone()).with_selection_walk(false),
    );
    assert_eq!(default, explicit);
}

#[test]
fn the_selection_walk_sees_only_the_selection() {
    let (_dir, root) = workspace();
    let found = files_referencing_sign(
        &root,
        OxcSemanticProvider::workspace_scope(root.clone()).with_selection_walk(true),
    );
    assert!(found.contains("selected.ts"), "{found:?}");
    assert!(!found.contains("other.ts"), "{found:?}");
}
