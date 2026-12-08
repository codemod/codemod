//! A constructor call is both its class and the `__init__` it inherits.
//! ty orders the two by `File`, a salsa id handed out in the order files are
//! first touched, so on a step's shared database the answer at the call
//! depended on which questions ran first (flask's tests/test_subclassing.py
//! flipped between runs on four threads). It is the class whichever file
//! the step looked at first.

use language_core::{ByteRange, DefinitionOptions, SemanticProvider};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const BASE: &str = "class Base:\n    def __init__(self, name):\n        self.name = name\n";
const LOCAL: &str = "from base import Base\n\n\ndef make():\n    class Local(Base):\n        pass\n\n    return Local(\"x\")\n";

fn workspace() -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::write(root.join("base.py"), BASE).unwrap();
    fs::write(root.join("local.py"), LOCAL).unwrap();
    (dir, root)
}

/// `file:line:column` (1-based line) of a byte range in `path`.
fn at(root: &Path, path: &Path, range: ByteRange) -> String {
    let text = fs::read_to_string(path).unwrap();
    let before = &text[..range.start as usize];
    let line = before.matches('\n').count() + 1;
    let column = before.len() - before.rfind('\n').map_or(0, |i| i + 1);
    format!(
        "{}:{line}:{column}",
        path.strip_prefix(root).unwrap().display()
    )
}

/// The definition and the sorted references of `Local` in `Local("x")`,
/// after touching `first` (which gets the lower file id).
fn answers(first: &str) -> (Option<String>, Vec<String>) {
    let (_dir, root) = workspace();
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let warm = if first == "base.py" {
        let start = BASE.find("__init__").unwrap() as u32;
        (root.join("base.py"), ByteRange::new(start, start + 8))
    } else {
        let start = LOCAL.find("make").unwrap() as u32;
        (root.join("local.py"), ByteRange::new(start, start + 4))
    };
    provider
        .get_definition(&warm.0, warm.1, DefinitionOptions::default())
        .unwrap();

    let start = LOCAL.rfind("Local(").unwrap() as u32;
    let call = ByteRange::new(start, start + "Local(\"x\")".len() as u32);
    let file = root.join("local.py");
    let definition = provider
        .get_definition(&file, call, DefinitionOptions::default())
        .unwrap()
        .map(|def| at(&root, &def.location.file_path, def.location.range));
    let mut references: Vec<String> = provider
        .find_references(&file, call)
        .unwrap()
        .files
        .iter()
        .flat_map(|f| f.locations.iter().map(|l| at(&root, &l.file_path, l.range)))
        .collect();
    references.sort();
    (definition, references)
}

#[test]
fn a_constructor_call_is_its_class_whichever_file_was_touched_first() {
    let expected = (
        Some("local.py:5:10".to_string()),
        vec!["local.py:5:10".to_string(), "local.py:8:11".to_string()],
    );
    assert_eq!(answers("local.py"), expected);
    assert_eq!(answers("base.py"), expected);
}
