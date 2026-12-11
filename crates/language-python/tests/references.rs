//! `symbols("python").references` in workspace scope: every Python file under
//! the workspace root is searched, whichever files the run told the provider
//! about, and a text the run tells it about later is what later answers see.

use language_core::{ByteRange, DefinitionOptions, SemanticProvider};
use language_python::{with_2_1_symbols, RuffSemanticProvider};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const UTILS: &str = "def calculate(x, y):\n    return x * y\n";
const MAIN: &str = "from utils import calculate\n\nprint(calculate(3, 4))\n";

fn workspace(files: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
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

#[test]
fn src_layout_references_connect_absolute_imports_to_the_declaration() {
    const DECL: &str = "def helper():\n    return 1\n";
    const INIT: &str = "from .util import helper\n";
    const USES: &str = "import pkg\nfrom pkg.util import helper\nhelper()\npkg.util.helper()\n\ndef shadow(pkg):\n    pkg.util.helper()\n";
    let (_dir, root) = workspace(&[
        ("src/pkg/__init__.py", INIT),
        ("src/pkg/util.py", DECL),
        ("tests/test_util.py", USES),
    ]);
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let decl = root.join("src/pkg/util.py");
    let user = root.join("tests/test_util.py");
    let name_at = |text: &str, start: usize| {
        assert_eq!(&text[start..start + 6], "helper");
        ByteRange::new(start as u32, start as u32 + 6)
    };
    let decl_range = name_at(DECL, DECL.find("helper").unwrap());
    let plain_range = name_at(USES, USES.find("helper()").unwrap());
    let member_range = name_at(USES, USES.find("util.helper").unwrap() + "util.".len());
    let shadow_range = name_at(USES, USES.rfind("helper").unwrap());
    let refs = |file: &Path, range| {
        let mut locations: Vec<_> = provider
            .find_references(file, range)
            .unwrap()
            .files
            .into_iter()
            .flat_map(|file| file.locations)
            .map(|loc| (loc.file_path, loc.range.start))
            .collect();
        locations.sort();
        locations
    };
    let expected = vec![
        (
            root.join("src/pkg/__init__.py"),
            INIT.find("helper").unwrap() as u32,
        ),
        (decl.clone(), decl_range.start),
        (user.clone(), USES.find("helper").unwrap() as u32),
        (user.clone(), plain_range.start),
        (user.clone(), member_range.start),
    ];
    assert_eq!(refs(&decl, decl_range), expected);
    assert_eq!(refs(&user, plain_range), expected);
    assert_eq!(refs(&user, member_range), expected);
    assert!(
        !with_2_1_symbols(|| refs(&decl, decl_range)).contains(&(user.clone(), member_range.start))
    );
    assert_eq!(refs(&decl, decl_range), expected);

    let definition = |range| {
        provider
            .get_definition(&user, range, DefinitionOptions::default())
            .unwrap()
    };
    let def = definition(member_range).unwrap();
    assert_eq!(def.location.file_path, decl);
    assert_eq!(def.location.range, decl_range);
    assert!(definition(shadow_range).is_none());
    assert!(with_2_1_symbols(|| definition(member_range)).is_none());
}

#[test]
fn redundant_reexports_are_references_to_the_resolved_original() {
    let path = "pkg/__init__.py";
    let (_dir, root) = workspace(&[
        ("main.py", "import pkg\npkg.helper()\n"),
        (path, "from .util import helper as helper\n"),
        ("pkg/util.py", "def helper(): pass\n"),
        ("other.py", "from other_util import helper as helper\n"),
        ("other_util.py", "def helper(): pass\n"),
    ]);
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let refs = || {
        provider
            .find_references(&root.join("pkg/util.py"), ByteRange::new(4, 10))
            .unwrap()
            .files
    };
    let found = refs();
    let reexport = found
        .iter()
        .find(|file| file.file_path == root.join(path))
        .unwrap();
    let mut starts: Vec<_> = reexport
        .locations
        .iter()
        .map(|loc| loc.range.start)
        .collect();
    starts.sort_unstable();
    assert_eq!(starts, [18, 28]);
    assert!(!found
        .iter()
        .any(|file| file.file_path == root.join("other.py")));
    assert!(!with_2_1_symbols(refs)
        .iter()
        .any(|file| file.file_path == root.join(path)));
}

#[test]
fn plain_imports_through_reexports_include_the_import_token() {
    let path = "main.py";
    let (_dir, root) = workspace(&[
        (path, "from pkg import helper\nhelper()\n"),
        ("pkg/__init__.py", "from .util import helper as helper\n"),
        ("pkg/util.py", "def helper(): pass\n"),
        ("other.py", "from other_util import helper\n"),
        ("other_util.py", "def helper(): pass\n"),
    ]);
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let refs = provider
        .find_references(&root.join("pkg/util.py"), ByteRange::new(4, 10))
        .unwrap()
        .files;
    let mut starts: Vec<_> = refs
        .iter()
        .find(|file| file.file_path == root.join(path))
        .unwrap()
        .locations
        .iter()
        .map(|loc| loc.range.start)
        .collect();
    starts.sort_unstable();
    assert_eq!(starts, [16, 23]);
    assert!(!refs
        .iter()
        .any(|file| file.file_path == root.join("other.py")));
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
