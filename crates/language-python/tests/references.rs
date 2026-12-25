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

const SERVICE: &str = "\
class Service:
    def run(self, v):
        return self.compute(v)

    def compute(self, v):
        return v + 1

    @classmethod
    def build(cls):
        return cls.compute(None, 1)


class Child(Service):
    def compute(self, v):
        return super().compute(v) * 2


def entry(s: Service):
    return s.compute(1)
";

/// `self.m()`, `cls.m()` and `super().m()` uses whose definition is a
/// method are among the method's references, asked from the declaration or
/// from any use; 2.1 compatibility mode keeps 2.1's answer.
#[test]
fn self_cls_and_super_uses_are_references_of_the_method_they_resolve_to() {
    let path = "pkg/svc.py";
    let user = "main.py";
    const MAIN: &str = "from pkg.svc import Service\n\nService().compute(2)\n";
    let (_dir, root) = workspace(&[("pkg/__init__.py", ""), (path, SERVICE), (user, MAIN)]);
    let svc = root.join(path);
    let at = |text: &str, context: &str, offset: usize| {
        let start = (text.find(context).unwrap() + offset) as u32;
        assert_eq!(&text[start as usize..start as usize + 7], "compute");
        ByteRange::new(start, start + 7)
    };
    let decl = at(SERVICE, "def compute", 4);
    let on_self = at(SERVICE, "self.compute", 5);
    let on_cls = at(SERVICE, "cls.compute", 4);
    let on_super = at(SERVICE, "super().compute", 8);
    let on_param = at(SERVICE, "s.compute(1)", 2);
    let child = ByteRange::new(
        SERVICE.rfind("def compute").unwrap() as u32 + 4,
        SERVICE.rfind("def compute").unwrap() as u32 + 11,
    );
    let provider = RuffSemanticProvider::workspace_scope(root.clone());
    let refs = |file: &Path, range| {
        let mut found: Vec<_> = provider
            .find_references(file, range)
            .unwrap()
            .files
            .into_iter()
            .flat_map(|file| file.locations)
            .map(|loc| (loc.file_path, loc.range.start))
            .collect();
        found.sort();
        found
    };
    // ty's own: the declaration, `s.compute` and `Service().compute` in
    // another file; added: the `self.`, `cls.` and `super()` uses.
    let mut expected = vec![
        (root.join(user), MAIN.find("compute").unwrap() as u32),
        (svc.clone(), decl.start),
        (svc.clone(), on_self.start),
        (svc.clone(), on_cls.start),
        (svc.clone(), on_super.start),
        (svc.clone(), on_param.start),
    ];
    expected.sort();
    assert_eq!(refs(&svc, decl), expected);
    for use_at in [on_self, on_cls, on_super, on_param] {
        assert_eq!(refs(&svc, use_at), expected, "from {use_at:?}");
        // The same uses definition resolves to the method.
        let def = provider
            .get_definition(&svc, use_at, DefinitionOptions::default())
            .unwrap()
            .unwrap();
        assert_eq!(
            (def.location.file_path, def.location.range),
            (svc.clone(), decl)
        );
    }
    // The override's references don't take the base method's uses.
    let of_child = refs(&svc, child);
    for use_at in [on_self, on_cls, on_super, on_param] {
        assert!(
            !of_child.contains(&(svc.clone(), use_at.start)),
            "{of_child:?}"
        );
    }

    // 2.1 compatibility mode: neither the query nor the provider adds them.
    let in_2_1 = with_2_1_symbols(|| refs(&svc, decl));
    assert!(
        !in_2_1.contains(&(svc.clone(), on_self.start)),
        "{in_2_1:?}"
    );
    assert!(
        !in_2_1.contains(&(svc.clone(), on_super.start)),
        "{in_2_1:?}"
    );
    let provider_2_1 =
        RuffSemanticProvider::workspace_scope(root.clone()).with_2_1_resolution(true);
    let found_2_1: Vec<_> = provider_2_1
        .find_references(&svc, decl)
        .unwrap()
        .files
        .into_iter()
        .flat_map(|file| file.locations)
        .map(|loc| loc.range.start)
        .collect();
    for use_at in [on_self, on_cls, on_super] {
        assert!(!found_2_1.contains(&use_at.start), "{found_2_1:?}");
    }
}
