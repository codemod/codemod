//! `from m import *` in workspace scope: definition, references, callers
//! and callees follow the public names a star import brings in (`__all__`
//! when it is a literal list or tuple, else the names without a leading
//! `_`), through package `__init__` star re-exports, with the later star
//! import winning a name two provide. Also where ty does not resolve the
//! module at all (two services with a top-level package of the same name).

use language_core::{
    ByteRange, CallGraphDirection, CallGraphOptions, DefinitionOptions, SemanticProvider,
};
use language_python::RuffSemanticProvider;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

struct Ws {
    _dir: TempDir,
    root: PathBuf,
    provider: RuffSemanticProvider,
}

impl Ws {
    /// A workspace provider told only about `told`.
    fn new(files: &[(&str, &str)], told: &str) -> Ws {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let provider = RuffSemanticProvider::workspace_scope(root.clone());
        let path = root.join(told);
        let text = std::fs::read_to_string(&path).unwrap();
        provider.notify_file_processed(&path, &text).unwrap();
        Ws {
            _dir: dir,
            root,
            provider,
        }
    }

    fn rel(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).unwrap().display().to_string()
    }

    /// The `nth` (0-based) `needle` in `file`.
    fn at(&self, file: &str, needle: &str, nth: usize) -> ByteRange {
        let text = std::fs::read_to_string(self.root.join(file)).unwrap();
        let start = text
            .match_indices(needle)
            .nth(nth)
            .unwrap_or_else(|| panic!("{needle} #{nth} in {file}"))
            .0 as u32;
        ByteRange::new(start, start + needle.len() as u32)
    }

    /// Where the `nth` `name` in `file` lands, as `file:line name`.
    fn definition(&self, file: &str, name: &str, nth: usize) -> Option<String> {
        let found = self
            .provider
            .get_definition(
                &self.root.join(file),
                self.at(file, name, nth),
                DefinitionOptions::default(),
            )
            .unwrap()?;
        let at = &found.location;
        let line = found.content[..at.range.start as usize]
            .matches('\n')
            .count()
            + 1;
        Some(format!(
            "{}:{line} {}",
            self.rel(&at.file_path),
            &found.content[at.range.start as usize..at.range.end as usize],
        ))
    }

    /// The references of the `nth` `name` in `file`, as `file:line`. Each
    /// range covers the name as the file spells it: `name`, or `ａrea` for
    /// `area` (the parser normalizes identifiers, NFKC).
    fn references(&self, file: &str, name: &str, nth: usize) -> Vec<String> {
        let found = self
            .provider
            .find_references(&self.root.join(file), self.at(file, name, nth))
            .unwrap();
        let mut refs: Vec<String> = found
            .files
            .iter()
            .flat_map(|file| {
                file.locations.iter().map(|at| {
                    let (start, end) = (at.range.start as usize, at.range.end as usize);
                    let spelled = file.content.get(start..end).unwrap_or_else(|| {
                        panic!("{start}..{end} in {}", file.file_path.display())
                    });
                    assert!(
                        spelled == name || (name, spelled) == ("area", "\u{ff41}rea"),
                        "{spelled:?} for {name} in {}",
                        file.file_path.display()
                    );
                    let line = file.content[..start].matches('\n').count() + 1;
                    format!("{}:{line}", self.rel(&at.file_path))
                })
            })
            .collect();
        refs.sort();
        refs.dedup();
        refs
    }

    /// The call graph of `def name(` in `file`, as `file name` per
    /// resolved entry, sorted.
    fn calls(&self, file: &str, name: &str, direction: CallGraphDirection) -> Vec<String> {
        let def = self.at(file, &format!("def {name}("), 0);
        let def = ByteRange::new(def.start + 4, def.start + 4 + name.len() as u32);
        let result = self
            .provider
            .get_call_graph(
                &self.root.join(file),
                def,
                CallGraphOptions {
                    direction,
                    ..Default::default()
                },
            )
            .unwrap();
        let mut found: Vec<String> = result
            .files
            .iter()
            .flat_map(|file| {
                file.entries
                    .iter()
                    .filter(|entry| entry.resolved)
                    .map(|entry| {
                        format!(
                            "{} {}",
                            self.rel(&file.file_path),
                            entry.name.clone().unwrap_or_default()
                        )
                    })
            })
            .collect();
        found.sort();
        found
    }
}

/// A package whose `__init__` star-imports its modules; `circle` lists
/// `__all__`, `square` does not.
fn shapes() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "shapes/__init__.py",
            "from .circle import *\nfrom .square import *\n",
        ),
        (
            "shapes/circle.py",
            "__all__ = [\"area\", \"Circle\"]\n\ndef area(r):\n    return 3 * r * r\n\ndef perimeter(r):\n    return 6 * r\n\nclass Circle:\n    pass\n",
        ),
        (
            "shapes/square.py",
            "def side(s):\n    return s\n\ndef _hidden():\n    pass\n",
        ),
        (
            "main.py",
            "from shapes import *\n\ndef run():\n    area(2)\n    side(3)\n    perimeter(1)\n    _hidden()\n",
        ),
    ]
}

#[test]
fn a_name_a_star_import_brings_in_lands_on_its_declaration() {
    let ws = Ws::new(&shapes(), "main.py");
    assert_eq!(
        ws.definition("main.py", "area", 0).as_deref(),
        Some("shapes/circle.py:3 area")
    );
    assert_eq!(
        ws.definition("main.py", "side", 0).as_deref(),
        Some("shapes/square.py:1 side")
    );
}

#[test]
fn a_star_import_does_not_bring_in_a_name_left_out_of_all_or_private() {
    let ws = Ws::new(&shapes(), "main.py");
    assert_eq!(ws.definition("main.py", "perimeter", 0), None);
    assert_eq!(ws.definition("main.py", "_hidden", 0), None);
}

#[test]
fn references_of_a_name_reach_the_files_that_star_import_it() {
    let ws = Ws::new(&shapes(), "shapes/circle.py");
    // The second `area`: the first is the string in `__all__`.
    assert_eq!(
        ws.references("shapes/circle.py", "area", 1),
        ["main.py:4", "shapes/circle.py:3"]
    );
    // A name left out of `__all__` is not used through the star import.
    assert_eq!(
        ws.references("shapes/circle.py", "perimeter", 0),
        ["shapes/circle.py:6"]
    );
}

#[test]
fn references_asked_again_give_the_same_answer_and_follow_an_edit() {
    let ws = Ws::new(&shapes(), "shapes/circle.py");
    let first = ws.references("shapes/circle.py", "area", 1);
    assert_eq!(first, ["main.py:4", "shapes/circle.py:3"]);
    // Asked again (the importer uses and import bindings kept): the same.
    assert_eq!(ws.references("shapes/circle.py", "area", 1), first);
    assert_eq!(
        ws.references("shapes/circle.py", "perimeter", 0),
        ["shapes/circle.py:6"]
    );
    // main.py uses area once more: the kept answers are dropped.
    let main = ws.root.join("main.py");
    let edited = "from shapes import *\n\ndef run():\n    area(2)\n    area(5)\n    side(3)\n";
    std::fs::write(&main, edited).unwrap();
    ws.provider.notify_file_processed(&main, edited).unwrap();
    assert_eq!(
        ws.references("shapes/circle.py", "area", 1),
        ["main.py:4", "main.py:5", "shapes/circle.py:3"]
    );
}

/// A package re-exports `area` by a star import without spelling it, its
/// importers use it every way, and other importers do not use it at all
/// (or spell it with an identifier the parser normalizes).
fn kept() -> Vec<(&'static str, &'static str)> {
    vec![
        ("pkg/core.py", "def area(r):\n    return r\n\nVALUE = 1\n"),
        ("pkg/__init__.py", "from .core import *\n"),
        (
            "app/use_star.py",
            "from pkg import *\n\ndef run():\n    return area(1)\n",
        ),
        (
            "app/use_attr.py",
            "import pkg\n\ndef run():\n    return pkg.area(2)\n",
        ),
        (
            "app/use_module.py",
            "from pkg import core\n\ncore.area(4)\ncore.VALUE\n",
        ),
        (
            "app/plain.py",
            "from pkg.core import VALUE\n\nprint(VALUE)\n",
        ),
        (
            "app/wide.py",
            "import pkg\n\ndef run():\n    return pkg.\u{ff41}rea(3)\n",
        ),
        ("app/other.py", "import os\n\nprint(os.sep)\n"),
    ]
}

/// The references asked for in [`kept`], as a fresh provider gives them.
fn fresh_references(files: &[(&str, &str)], name: &str) -> Vec<String> {
    Ws::new(files, "pkg/core.py").references("pkg/core.py", name, 0)
}

#[test]
fn kept_resolutions_and_skipped_importers_give_the_fresh_answer() {
    let mut files = kept();
    let ws = Ws::new(&files, "pkg/core.py");
    let area = [
        "app/use_attr.py:4",
        "app/use_module.py:3",
        "app/use_star.py:4",
        "app/wide.py:4",
        "pkg/core.py:1",
    ];
    // Twice each, and in turn: the second answers come from kept
    // resolutions and import bindings.
    for _ in 0..2 {
        let found = ws.references("pkg/core.py", "area", 0);
        for expected in area {
            assert!(
                found.contains(&expected.to_string()),
                "{expected}: {found:?}"
            );
        }
        assert!(
            !found.iter().any(|f| f.starts_with("app/plain.py")),
            "{found:?}"
        );
        assert_eq!(found, fresh_references(&files, "area"));
        let value = ws.references("pkg/core.py", "VALUE", 0);
        assert!(value.contains(&"app/plain.py:3".to_string()), "{value:?}");
        assert!(
            value.contains(&"app/use_module.py:4".to_string()),
            "{value:?}"
        );
        assert_eq!(value, fresh_references(&files, "VALUE"));
    }
    // plain.py starts using area in the middle of the step.
    let plain = ws.root.join("app/plain.py");
    let edited = "from pkg.core import VALUE, area\n\nprint(VALUE, area(5))\n";
    std::fs::write(&plain, edited).unwrap();
    ws.provider.notify_file_processed(&plain, edited).unwrap();
    files.retain(|(path, _)| *path != "app/plain.py");
    files.push(("app/plain.py", edited));
    let found = ws.references("pkg/core.py", "area", 0);
    assert!(found.contains(&"app/plain.py:3".to_string()), "{found:?}");
    assert_eq!(found, fresh_references(&files, "area"));
    assert_eq!(
        ws.references("pkg/core.py", "VALUE", 0),
        fresh_references(&files, "VALUE")
    );
}

#[test]
fn callees_and_callers_follow_a_star_import() {
    let ws = Ws::new(&shapes(), "main.py");
    assert_eq!(
        ws.calls("main.py", "run", CallGraphDirection::Callees),
        ["shapes/circle.py area", "shapes/square.py side"]
    );
    assert_eq!(
        ws.calls("shapes/circle.py", "area", CallGraphDirection::Callers),
        ["main.py run"]
    );
    assert_eq!(
        ws.calls("shapes/circle.py", "perimeter", CallGraphDirection::Callers),
        Vec::<String>::new()
    );
}

/// Two modules give `pick`; the later star import wins.
fn two_stars() -> Vec<(&'static str, &'static str)> {
    vec![
        ("first.py", "def pick():\n    return 1\n"),
        ("second.py", "def pick():\n    return 2\n"),
        (
            "main.py",
            "from first import *\nfrom second import *\n\ndef run():\n    pick()\n",
        ),
    ]
}

#[test]
fn the_later_of_two_star_imports_wins_a_name() {
    let ws = Ws::new(&two_stars(), "main.py");
    assert_eq!(
        ws.definition("main.py", "pick", 0).as_deref(),
        Some("second.py:1 pick")
    );
    assert_eq!(
        ws.calls("main.py", "run", CallGraphDirection::Callees),
        ["second.py pick"]
    );
}

/// Django settings: the package star-imports its base module, a module
/// imports a setting from the package.
fn settings() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "proj/settings/__init__.py",
            "from .base import *\n\nDEBUG = True\n",
        ),
        (
            "proj/settings/base.py",
            "DEBUG = False\nSECRET_KEY = \"x\"\n",
        ),
        ("proj/__init__.py", ""),
        (
            "proj/views.py",
            "from proj.settings import SECRET_KEY, DEBUG\n\nprint(SECRET_KEY, DEBUG)\n",
        ),
    ]
}

#[test]
fn a_setting_a_package_star_re_exports_lands_in_its_base_module() {
    let ws = Ws::new(&settings(), "proj/views.py");
    assert_eq!(
        ws.definition("proj/views.py", "SECRET_KEY", 1).as_deref(),
        Some("proj/settings/base.py:2 SECRET_KEY")
    );
    // The package's own assignment comes after the star import: it wins.
    assert_eq!(
        ws.definition("proj/views.py", "DEBUG", 1).as_deref(),
        Some("proj/settings/__init__.py:3 DEBUG")
    );
    assert_eq!(
        ws.references("proj/settings/base.py", "SECRET_KEY", 0),
        [
            "proj/settings/base.py:2",
            "proj/views.py:1",
            "proj/views.py:3"
        ]
    );
}

/// Two services with a top-level package `app` each, so ty resolves
/// neither; each package star-imports its `db` module.
fn two_services() -> Vec<(&'static str, &'static str)> {
    let mut files = Vec::new();
    for service in ["a", "b"] {
        let leak = |rel: &str| -> &'static str {
            Box::leak(format!("services/{service}/app/{rel}").into_boxed_str())
        };
        files.push((leak("__init__.py"), "from app.db import *\n"));
        files.push((leak("db.py"), "def connect():\n    pass\n"));
        files.push((
            leak("views.py"),
            "from app import *\n\ndef handle():\n    connect()\n",
        ));
    }
    files
}

#[test]
fn a_star_import_ty_does_not_resolve_lands_in_the_importing_services_module() {
    let ws = Ws::new(&two_services(), "services/b/app/views.py");
    assert_eq!(
        ws.definition("services/b/app/views.py", "connect", 0)
            .as_deref(),
        Some("services/b/app/db.py:1 connect")
    );
    assert_eq!(
        ws.calls(
            "services/b/app/views.py",
            "handle",
            CallGraphDirection::Callees
        ),
        ["services/b/app/db.py connect"]
    );
}

#[test]
fn references_through_a_star_import_ty_does_not_resolve_stay_in_the_service() {
    let ws = Ws::new(&two_services(), "services/b/app/db.py");
    assert_eq!(
        ws.references("services/b/app/db.py", "connect", 0),
        ["services/b/app/db.py:1", "services/b/app/views.py:4"]
    );
}

#[test]
fn references_of_the_name_the_later_star_import_shadows_leave_out_its_uses() {
    let ws = Ws::new(&two_stars(), "first.py");
    assert_eq!(ws.references("first.py", "pick", 0), ["first.py:1"]);
    assert_eq!(
        ws.references("second.py", "pick", 0),
        ["main.py:5", "second.py:1"]
    );
    assert_eq!(
        ws.calls("first.py", "pick", CallGraphDirection::Callers),
        Vec::<String>::new()
    );
}

#[test]
fn star_imports_that_import_each_other_end() {
    let files = [
        ("a.py", "from b import *\n\ndef fa():\n    pass\n"),
        ("b.py", "from a import *\n\ndef fb():\n    pass\n"),
        (
            "main.py",
            "from a import *\n\ndef run():\n    fb()\n    nope()\n",
        ),
    ];
    let ws = Ws::new(&files, "main.py");
    assert_eq!(
        ws.definition("main.py", "fb", 0).as_deref(),
        Some("b.py:3 fb")
    );
    assert_eq!(ws.definition("main.py", "nope", 0), None);
    assert_eq!(
        ws.calls("main.py", "run", CallGraphDirection::Callees),
        ["b.py fb"]
    );
}

#[test]
fn all_extended_with_a_literal_is_followed_and_a_computed_one_is_not() {
    let files = [
        (
            "listed.py",
            "__all__ = [\"one\"]\n__all__ += [\"_two\"]\n\ndef one():\n    pass\n\ndef _two():\n    pass\n\ndef three():\n    pass\n",
        ),
        (
            "computed.py",
            "__all__ = [n for n in dir() if n]\n\ndef four():\n    pass\n\ndef _five():\n    pass\n",
        ),
        (
            "main.py",
            "from listed import *\nfrom computed import *\n\none()\n_two()\nthree()\nfour()\n_five()\n",
        ),
    ];
    let ws = Ws::new(&files, "main.py");
    assert_eq!(
        ws.definition("main.py", "one", 0).as_deref(),
        Some("listed.py:4 one")
    );
    assert_eq!(
        ws.definition("main.py", "_two", 0).as_deref(),
        Some("listed.py:7 _two")
    );
    assert_eq!(ws.definition("main.py", "three", 0), None);
    assert_eq!(
        ws.definition("main.py", "four", 0).as_deref(),
        Some("computed.py:3 four")
    );
    assert_eq!(ws.definition("main.py", "_five", 0), None);
}
