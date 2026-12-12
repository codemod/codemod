//! `with_selection`: whole-workspace lookups of the flow host
//! (callers, importers, entry points) read only the files read so far (a
//! `forEachFile` step's selection, handed over up front, and what lookups
//! resolved to) instead of every `.py` under the root.

use language_core::{ByteRange, CallGraphDirection, CallGraphOptions, SemanticProvider};
use language_python::RuffSemanticProvider;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const LIB: &str = "def sign(data):\n    return data\n";
const SELECTED: &str = "from pkg.lib import sign\n\ndef a():\n    return sign('a')\n";
const OTHER: &str = "from pkg.lib import sign\n\ndef b():\n    return sign('b')\n";

fn workspace() -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (file, text) in [
        ("pkg/__init__.py", ""),
        ("pkg/lib.py", LIB),
        ("pkg/selected.py", SELECTED),
        ("pkg/other.py", OTHER),
    ] {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    (dir, root)
}

/// The files with a call of `sign` in pkg/lib.py, with lib.py and
/// selected.py handed over up front, as a step that selected them does.
fn files_calling_sign(root: &Path, provider: RuffSemanticProvider) -> BTreeSet<String> {
    for file in ["pkg/lib.py", "pkg/selected.py"] {
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        provider.notify_file_processed(&path, &text).unwrap();
    }
    let start = LIB.find("sign").unwrap() as u32;
    provider
        .get_call_graph(
            &root.join("pkg/lib.py"),
            ByteRange::new(start, start + 4),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                ..Default::default()
            },
        )
        .unwrap()
        .files
        .into_iter()
        .flat_map(|file| file.entries)
        .filter_map(|entry| entry.call_site)
        .map(|(path, _)| {
            path.strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

#[test]
fn the_workspace_walk_sees_a_caller_outside_the_selection() {
    let (_dir, root) = workspace();
    let found = files_calling_sign(&root, RuffSemanticProvider::workspace_scope(root.clone()));
    assert!(found.contains("pkg/selected.py"), "{found:?}");
    assert!(found.contains("pkg/other.py"), "{found:?}");
}

#[test]
fn the_default_is_the_workspace_walk() {
    let (_dir, root) = workspace();
    let default = files_calling_sign(&root, RuffSemanticProvider::workspace_scope(root.clone()));
    let explicit = files_calling_sign(
        &root,
        RuffSemanticProvider::workspace_scope(root.clone()).with_selection(None),
    );
    assert_eq!(default, explicit);
}

#[test]
fn the_selection_walk_sees_only_the_selection() {
    let (_dir, root) = workspace();
    let found = files_calling_sign(
        &root,
        RuffSemanticProvider::workspace_scope(root.clone()).with_selection(Some(&[
            root.join("pkg/lib.py"),
            root.join("pkg/selected.py"),
        ])),
    );
    assert!(found.contains("pkg/selected.py"), "{found:?}");
    assert!(!found.contains("pkg/other.py"), "{found:?}");
}
