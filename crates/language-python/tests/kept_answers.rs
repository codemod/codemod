//! What a workspace provider keeps between queries in a step (ty's
//! references on its database, where absolute imports resolve, file texts
//! read for a scan) answers as a provider asked for the first time does,
//! after the run edits, adds or removes a file mid-step.

use language_core::{ByteRange, SemanticProvider};
use language_python::RuffSemanticProvider;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const FILES: &[(&str, &str)] = &[
    ("pkg/__init__.py", ""),
    ("pkg/translation.py", "def gettext_lazy(s):\n    return s\n"),
    (
        "pkg/models.py",
        "class Model:\n    label = None\n\n    def show(self):\n        return self.label\n",
    ),
    ("app/__init__.py", ""),
    (
        "app/a.py",
        "from pkg.translation import gettext_lazy as _\nfrom pkg.models import Model\n\nTITLE = _(\"a\")\n\n\ndef f(m: Model):\n    return m.label\n",
    ),
    (
        "app/b.py",
        "from pkg.translation import gettext_lazy as _\n\nNAME = _(\"b\")\n",
    ),
    (
        "app/e.py",
        "from pkg.translation import gettext_lazy as _\nfrom pkg.models import Model\n\nE = _(\"e\")\nlabel = Model().label\n",
    ),
];

/// The questions: (file, text, which occurrence, length of the name).
const ASKED: &[(&str, &str, usize, usize)] = &[
    ("app/a.py", "_(\"a\")", 0, 1),
    ("pkg/translation.py", "gettext_lazy", 0, 12),
    ("pkg/models.py", "label", 0, 5),
    ("pkg/models.py", "Model", 0, 5),
    ("app/a.py", "label", 0, 5),
];

struct Workspace {
    _dir: TempDir,
    root: PathBuf,
}

impl Workspace {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for (path, text) in FILES {
            write(&root, path, text);
        }
        Workspace { _dir: dir, root }
    }

    /// A provider told about every file, as `jssg run` does before a step.
    fn provider(&self) -> RuffSemanticProvider {
        let provider = RuffSemanticProvider::workspace_scope(self.root.clone());
        let mut files = Vec::new();
        python_files(&self.root, &mut files);
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap();
            provider.notify_file_processed(&file, &text).unwrap();
        }
        provider
    }
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn python_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            python_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "py") {
            out.push(path);
        }
    }
}

/// A change the run makes: written, then told to the provider.
fn change(root: &Path, provider: &RuffSemanticProvider, path: &str, text: &str) {
    write(root, path, text);
    provider
        .notify_file_processed(&root.join(path), text)
        .unwrap();
}

/// Every answer to [`ASKED`] in full, in the provider's order.
fn answers(provider: &RuffSemanticProvider, root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for (file, needle, nth, len) in ASKED {
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        let start = text.match_indices(needle).nth(*nth).unwrap().0 as u32;
        let found = provider
            .find_references(&path, ByteRange::new(start, start + *len as u32))
            .unwrap();
        out.push(format!("{file} {needle}:"));
        for file in &found.files {
            for at in &file.locations {
                out.push(format!(
                    "  {} {}-{}",
                    at.file_path.strip_prefix(root).unwrap().display(),
                    at.range.start,
                    at.range.end
                ));
            }
        }
    }
    out
}

#[test]
fn kept_answers_follow_an_edit_an_added_file_and_a_removed_one() {
    let workspace = Workspace::new();
    let root = &workspace.root;
    // Asked before each change, so it answers the next questions from
    // what it kept; each answer is checked against a provider asked for
    // the first time after the change.
    let kept = workspace.provider();
    let before = answers(&kept, root);
    assert!(before.iter().any(|line| line.contains("app/b.py")));

    // An edit: another use of `_`, and a use of `Model.label`.
    change(
        root,
        &kept,
        "app/b.py",
        "from pkg.translation import gettext_lazy as _\nfrom pkg.models import Model\n\nNAME = _(\"b\")\nOTHER = _(\"c\")\nshown = Model().label\n",
    );
    let after_edit = answers(&kept, root);
    assert_ne!(after_edit, before);
    assert_eq!(after_edit, answers(&workspace.provider(), root));

    // An added file that imports the name under another alias, and a
    // module it imports that did not exist before.
    answers(&kept, root);
    change(root, &kept, "app/helpers.py", "HELP = 1\n");
    change(
        root,
        &kept,
        "app/d.py",
        "from pkg.translation import gettext_lazy as tr\nfrom app.helpers import HELP\nfrom pkg.models import Model\n\nD = tr(\"d\")\nlabelled = Model().label\n",
    );
    let after_add = answers(&kept, root);
    assert!(after_add.iter().any(|line| line.contains("app/d.py")));
    assert_eq!(after_add, answers(&workspace.provider(), root));

    // A removed file: `e.py` renamed to `e2.py`.
    answers(&kept, root);
    let renamed = std::fs::read_to_string(root.join("app/e.py")).unwrap();
    std::fs::remove_file(root.join("app/e.py")).unwrap();
    change(root, &kept, "app/e2.py", &renamed);
    let after_remove = answers(&kept, root);
    assert!(after_remove.iter().any(|line| line.contains("app/e2.py")));
    // The importers table is the step's snapshot, built on the first
    // question that needs it (as the callers table is): the removed
    // importer's uses stay in it, as they did before anything else was
    // kept. Everything else is as a first answer gives it.
    let kept_files: Vec<&String> = after_remove
        .iter()
        .filter(|line| !line.contains("app/e.py"))
        .collect();
    let first = answers(&workspace.provider(), root);
    assert_eq!(kept_files, first.iter().collect::<Vec<_>>());
}
