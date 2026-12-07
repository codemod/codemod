//! `symbols("python").references` in workspace scope: every Python file under
//! the workspace root is searched, whichever files the run told the provider
//! about, and a text the run tells it about later is what later answers see.

use language_core::{ByteRange, SemanticProvider};
use language_python::RuffSemanticProvider;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const UTILS: &str = "def calculate(x, y):\n    return x * y\n";
const MAIN: &str = "from utils import calculate\n\nprint(calculate(3, 4))\n";

fn workspace(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (path, text) in files {
        std::fs::write(root.join(path), text).unwrap();
    }
    (dir, root)
}

/// The references of `calculate` at its declaration in utils.py, as
/// `file:line`, sorted.
fn references_of_calculate(provider: &RuffSemanticProvider, root: &Path) -> Vec<String> {
    let start = UTILS.find("calculate").unwrap() as u32;
    let found = provider
        .find_references(
            &root.join("utils.py"),
            ByteRange::new(start, start + "calculate".len() as u32),
        )
        .unwrap();
    let mut refs: Vec<String> = found
        .files
        .iter()
        .flat_map(|file| {
            file.locations.iter().map(|at| {
                let line = file.content[..at.range.start as usize]
                    .matches('\n')
                    .count()
                    + 1;
                format!(
                    "{}:{line}",
                    at.file_path.strip_prefix(root).unwrap().display()
                )
            })
        })
        .collect();
    refs.sort();
    refs
}

#[test]
fn references_reach_a_module_the_run_did_not_tell_the_provider_about() {
    let (_dir, root) = workspace(&[("utils.py", UTILS), ("main.py", MAIN)]);
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    provider
        .notify_file_processed(&root.join("utils.py"), UTILS)
        .unwrap();
    assert_eq!(
        references_of_calculate(&provider, &root),
        ["main.py:1", "main.py:3", "utils.py:1"]
    );
}

/// The references of the `nth` (0-based) `name` in `file`, as
/// `file:line`, sorted, on a workspace provider told only about `file`.
fn references(files: &[(&str, &str)], file: &str, name: &str, nth: usize) -> Vec<String> {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let path = root.join(file);
    let text = std::fs::read_to_string(&path).unwrap();
    provider.notify_file_processed(&path, &text).unwrap();
    let start = text.match_indices(name).nth(nth).unwrap().0 as u32;
    let found = provider
        .find_references(&path, ByteRange::new(start, start + name.len() as u32))
        .unwrap();
    let mut refs: Vec<String> = found
        .files
        .iter()
        .flat_map(|file| {
            file.locations.iter().map(|at| {
                let line = file.content[..at.range.start as usize]
                    .matches('\n')
                    .count()
                    + 1;
                format!(
                    "{}:{line}",
                    at.file_path.strip_prefix(&root).unwrap().display()
                )
            })
        })
        .collect();
    refs.sort();
    refs.dedup();
    refs
}

/// A module-level dict in one package, imported by a module in another,
/// both under `api/` (not the workspace root).
const FIELDS_APP: &[(&str, &str)] = &[
    ("api/fields/__init__.py", ""),
    (
        "api/fields/conversation_fields.py",
        "conversation_fields = {\n    \"id\": str,\n}\n\nlisted = [conversation_fields]\n",
    ),
    ("api/controllers/__init__.py", ""),
    ("api/controllers/console/__init__.py", ""),
    ("api/controllers/console/app/__init__.py", ""),
    (
        "api/controllers/console/app/conversation.py",
        "from fields.conversation_fields import conversation_fields\n\ndef get(conversation):\n    return marshal(conversation, conversation_fields)\n",
    ),
];

#[test]
fn references_of_a_module_level_name_reach_the_modules_that_import_it() {
    assert_eq!(
        references(
            FIELDS_APP,
            "api/fields/conversation_fields.py",
            "conversation_fields",
            0
        ),
        [
            "api/controllers/console/app/conversation.py:1",
            "api/controllers/console/app/conversation.py:4",
            "api/fields/conversation_fields.py:1",
            "api/fields/conversation_fields.py:5",
        ]
    );
}

#[test]
fn references_of_an_imported_use_reach_the_declaring_module() {
    assert_eq!(
        references(
            FIELDS_APP,
            "api/controllers/console/app/conversation.py",
            "conversation_fields",
            2
        ),
        [
            "api/controllers/console/app/conversation.py:1",
            "api/controllers/console/app/conversation.py:4",
            "api/fields/conversation_fields.py:1",
            "api/fields/conversation_fields.py:5",
        ]
    );
}

#[test]
fn references_follow_an_alias_across_packages_under_a_subdirectory() {
    let files = [
        ("api/fields/__init__.py", ""),
        (
            "api/fields/conversation_fields.py",
            "conversation_fields = {}\n",
        ),
        ("api/controllers/__init__.py", ""),
        (
            "api/controllers/views.py",
            "from fields.conversation_fields import conversation_fields as cf\n\nprint(cf)\n",
        ),
    ];
    assert_eq!(
        references(
            &files,
            "api/fields/conversation_fields.py",
            "conversation_fields",
            0
        ),
        [
            "api/controllers/views.py:1",
            "api/controllers/views.py:3",
            "api/fields/conversation_fields.py:1",
        ]
    );
}

#[test]
fn references_follow_a_two_hop_re_export_chain() {
    let files = [
        ("lib/__init__.py", "from .api import client\n"),
        ("lib/api/__init__.py", "from .http import client\n"),
        ("lib/api/http.py", "client = object()\n"),
        ("main.py", "from lib import client\n\nclient.get()\n"),
    ];
    assert_eq!(
        references(&files, "lib/api/http.py", "client", 0),
        [
            "lib/__init__.py:1",
            "lib/api/__init__.py:1",
            "lib/api/http.py:1",
            "main.py:1",
            "main.py:3",
        ]
    );
}

#[test]
fn a_text_the_run_tells_the_provider_about_after_a_query_is_what_the_next_query_sees() {
    let (_dir, root) = workspace(&[("utils.py", UTILS), ("main.py", MAIN)]);
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    assert_eq!(
        references_of_calculate(&provider, &root),
        ["main.py:1", "main.py:3", "utils.py:1"]
    );
    let edited = format!("{MAIN}calculate(5, 6)\n");
    provider
        .notify_file_processed(&root.join("main.py"), &edited)
        .unwrap();
    assert_eq!(
        references_of_calculate(&provider, &root),
        ["main.py:1", "main.py:3", "main.py:4", "utils.py:1"]
    );
}
