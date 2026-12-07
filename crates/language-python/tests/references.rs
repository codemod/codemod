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
    references_of(files, file, name, nth, name.len())
}

/// As [`references`], for the first `len` bytes of the `nth` `needle`.
fn references_of(
    files: &[(&str, &str)],
    file: &str,
    needle: &str,
    nth: usize,
    len: usize,
) -> Vec<String> {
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
    let start = text.match_indices(needle).nth(nth).unwrap().0 as u32;
    let found = provider
        .find_references(&path, ByteRange::new(start, start + len as u32))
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

/// Two services with a top-level package `app` each: which `app` an import
/// means depends on the importing file, so ty resolves neither, and the
/// provider's own module resolution finds the importers.
fn two_services() -> Vec<(&'static str, &'static str)> {
    let mut files = Vec::new();
    for service in ["a", "b"] {
        let leak = |rel: &str| -> &'static str {
            Box::leak(format!("services/{service}/app/{rel}").into_boxed_str())
        };
        files.push((leak("__init__.py"), "from app.db import connect\n"));
        files.push((leak("db.py"), "def connect():\n    pass\n"));
        files.push((
            leak("views.py"),
            "import app.db as d\nfrom app import connect as c\nfrom app.db import connect\n\nd.connect()\nc()\n\ndef later():\n    connect()\n",
        ));
        files.push((leak("tools.py"), "import app.db\n\napp.db.connect()\n"));
    }
    files
}

#[test]
fn references_of_a_name_ty_does_not_resolve_reach_its_importers_in_the_same_service() {
    assert_eq!(
        references(&two_services(), "services/b/app/db.py", "connect", 0),
        [
            "services/b/app/__init__.py:1",
            "services/b/app/db.py:1",
            "services/b/app/tools.py:3",
            "services/b/app/views.py:2",
            "services/b/app/views.py:3",
            "services/b/app/views.py:5",
            "services/b/app/views.py:6",
            "services/b/app/views.py:9",
        ]
    );
}

#[test]
fn references_from_a_use_ty_does_not_resolve_reach_the_declaration_and_its_importers() {
    let files = two_services();
    // `c()` in views.py: the alias of `connect` re-exported by the package.
    let refs = references_of(&files, "services/a/app/views.py", "c()", 0, 1);
    assert!(
        refs.contains(&"services/a/app/db.py:1".to_string()),
        "{refs:?}"
    );
    assert!(
        refs.contains(&"services/a/app/tools.py:3".to_string()),
        "{refs:?}"
    );
    assert!(
        refs.iter().all(|r| r.starts_with("services/a/")),
        "{refs:?}"
    );
}

#[test]
fn a_local_name_has_no_references_outside_its_file() {
    let files = [
        ("pkg/__init__.py", ""),
        (
            "pkg/a.py",
            "def run():\n    connect = 1\n    return connect\n",
        ),
        ("pkg/b.py", "from pkg.a import connect\n\nconnect()\n"),
    ];
    assert_eq!(
        references(&files, "pkg/a.py", "connect", 0),
        ["pkg/a.py:2", "pkg/a.py:3"]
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
