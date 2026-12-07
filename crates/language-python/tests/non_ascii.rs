//! Ranges after non-ASCII text: emoji, CJK, combining marks and full-width
//! identifiers before the node. Every range is in UTF-8 bytes, on char
//! boundaries, and covers the name as the file spells it, also where the
//! parser normalizes the identifier (NFKC: `ａrea` is `area`, `cafe\u{301}`
//! is `café`).

use language_core::{
    ByteRange, CallGraphDirection, CallGraphOptions, DefinitionOptions, FlowDirection, FlowOptions,
    SemanticProvider,
};
use language_python::RuffSemanticProvider;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const CORE: &str = "# 🎉 漢字 cafe\u{301} ｆｕｌｌ\n\
def area(r):\n    return r\n\n\
def 面积(r):\n    return area(r)\n";

const MAIN: &str = "# 🎉 漢字 cafe\u{301} ｆｕｌｌ\n\
import pkg\n\
from pkg import core\n\
from pkg.core import 面积\n\n\
def run(cafe\u{301}):\n    \
数据 = \"🎉\" + cafe\u{301}\n    \
total = pkg.\u{ff41}rea(数据)\n    \
core.\u{ff41}rea(1)\n    \
size = len(数据)\n    \
return 面积(total) + pkg.area(size)\n";

struct Ws {
    _dir: TempDir,
    root: PathBuf,
    provider: RuffSemanticProvider,
}

fn ws() -> Ws {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (path, text) in [
        ("pkg/__init__.py", "from .core import *\n"),
        ("pkg/core.py", CORE),
        ("app/main.py", MAIN),
    ] {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let provider = RuffSemanticProvider::workspace_scope(root.clone()).with_types(true);
    for file in ["pkg/core.py", "app/main.py"] {
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        provider.notify_file_processed(&path, &text).unwrap();
    }
    Ws {
        _dir: dir,
        root,
        provider,
    }
}

/// The `nth` `needle` in `text`, in UTF-8 bytes.
fn at(text: &str, needle: &str, nth: usize) -> ByteRange {
    let start = text
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("{needle} #{nth}"))
        .0 as u32;
    ByteRange::new(start, start + needle.len() as u32)
}

/// The text `range` covers, failing unless both ends are char boundaries.
fn slice<'t>(text: &'t str, range: ByteRange, what: &str) -> &'t str {
    text.get(range.start as usize..range.end as usize)
        .unwrap_or_else(|| panic!("{what}: {range:?} is not on char boundaries"))
}

impl Ws {
    fn path(&self, file: &str) -> PathBuf {
        self.root.join(file)
    }

    fn rel(&self, path: &Path) -> String {
        path.strip_prefix(&self.root).unwrap().display().to_string()
    }

    /// The references of the `nth` `needle` in `file`, as `file text`.
    fn references(&self, file: &str, text: &str, needle: &str, nth: usize) -> Vec<String> {
        let found = self
            .provider
            .find_references(&self.path(file), at(text, needle, nth))
            .unwrap();
        let mut refs: Vec<String> = found
            .files
            .iter()
            .flat_map(|f| {
                f.locations.iter().map(|loc| {
                    format!(
                        "{} {}",
                        self.rel(&loc.file_path),
                        slice(&f.content, loc.range, "reference")
                    )
                })
            })
            .collect();
        refs.sort();
        refs.dedup();
        refs
    }

    /// Where the `nth` `needle` in `file` is defined, as `file text`.
    fn definition(&self, file: &str, text: &str, needle: &str, nth: usize) -> String {
        let found = self
            .provider
            .get_definition(
                &self.path(file),
                at(text, needle, nth),
                DefinitionOptions::default(),
            )
            .unwrap()
            .unwrap_or_else(|| panic!("no definition for {needle}"));
        format!(
            "{} {}",
            self.rel(&found.location.file_path),
            slice(&found.content, found.location.range, "definition")
        )
    }
}

#[test]
fn references_cover_the_name_as_spelled() {
    let ws = ws();
    assert_eq!(
        ws.references("pkg/core.py", CORE, "area", 0),
        [
            "app/main.py area",
            "app/main.py \u{ff41}rea",
            "pkg/core.py area",
        ]
    );
    // Both spellings in main.py, and the definition and use in core.py.
    let found = ws
        .provider
        .find_references(&ws.path("pkg/core.py"), at(CORE, "area", 0))
        .unwrap();
    let count: usize = found.files.iter().map(|f| f.locations.len()).sum();
    assert_eq!(
        count,
        5,
        "{:?}",
        ws.references("pkg/core.py", CORE, "area", 0)
    );
    assert_eq!(
        ws.references("app/main.py", MAIN, "数据", 1),
        ["app/main.py 数据"]
    );
    assert_eq!(
        ws.references("app/main.py", MAIN, "cafe\u{301}", 2),
        ["app/main.py cafe\u{301}"]
    );
    assert_eq!(
        ws.references("app/main.py", MAIN, "面积", 1),
        ["app/main.py 面积", "pkg/core.py 面积"]
    );
}

#[test]
fn definitions_cover_the_name_as_spelled() {
    let ws = ws();
    assert_eq!(
        ws.definition("app/main.py", MAIN, "\u{ff41}rea", 0),
        "pkg/core.py area"
    );
    assert_eq!(
        ws.definition("app/main.py", MAIN, "\u{ff41}rea", 1),
        "pkg/core.py area"
    );
    assert_eq!(
        ws.definition("app/main.py", MAIN, "数据", 2),
        "app/main.py 数据"
    );
    assert_eq!(
        ws.definition("app/main.py", MAIN, "cafe\u{301}", 2),
        "app/main.py cafe\u{301}"
    );
    assert_eq!(
        ws.definition("app/main.py", MAIN, "面积", 1),
        "pkg/core.py 面积"
    );
}

#[test]
fn call_graph_ranges_cover_the_functions_and_sites() {
    let ws = ws();
    let options = |direction| CallGraphOptions {
        direction,
        ..Default::default()
    };
    let callers = ws
        .provider
        .get_call_graph(
            &ws.path("pkg/core.py"),
            at(CORE, "area", 0),
            options(CallGraphDirection::Callers),
        )
        .unwrap();
    let mut found = Vec::new();
    for file in &callers.files {
        for entry in &file.entries {
            // The caller's range is its whole definition.
            let def = slice(&file.content, entry.range, "caller");
            let name = def.strip_prefix("def ").unwrap().split('(').next().unwrap();
            let site = entry.call_site.as_ref().map(|(path, range)| {
                let text = std::fs::read_to_string(path).unwrap();
                slice(&text, *range, "call site").to_string()
            });
            found.push(format!("{} {name:?} {site:?}", ws.rel(&file.file_path)));
        }
    }
    found.sort();
    for expected in [
        "app/main.py \"run\" Some(\"pkg.\u{ff41}rea(数据)\")",
        "app/main.py \"run\" Some(\"core.\u{ff41}rea(1)\")",
        "app/main.py \"run\" Some(\"pkg.area(size)\")",
        "pkg/core.py \"面积\" Some(\"area(r)\")",
    ] {
        assert!(
            found.iter().any(|f| f == expected),
            "{expected}: {found:#?}"
        );
    }

    let callees = ws
        .provider
        .get_call_graph(
            &ws.path("app/main.py"),
            at(MAIN, "run", 0),
            options(CallGraphDirection::Callees),
        )
        .unwrap();
    let mut found = Vec::new();
    for file in &callees.files {
        for entry in file.entries.iter().filter(|e| e.resolved) {
            found.push(format!(
                "{} {}",
                ws.rel(&file.file_path),
                slice(&file.content, entry.range, "callee")
            ));
        }
    }
    found.sort();
    found.dedup();
    assert_eq!(
        found,
        [
            "pkg/core.py def area(r):\n    return r",
            "pkg/core.py def 面积(r):\n    return area(r)",
        ]
    );
}

#[test]
fn dataflow_steps_cover_their_nodes() {
    let ws = ws();
    let file = ws.path("app/main.py");
    let flow = |range, direction| {
        ws.provider
            .get_data_flow(
                &file,
                range,
                FlowOptions {
                    direction,
                    ..Default::default()
                },
            )
            .unwrap()
    };
    let mut texts = Vec::new();
    for result in [
        flow(at(MAIN, "数据", 1), FlowDirection::Forward),
        flow(at(MAIN, "total", 1), FlowDirection::Backward),
        flow(at(MAIN, "cafe\u{301}", 1), FlowDirection::Forward),
    ] {
        for file in &result.files {
            for step in &file.steps {
                let text = slice(&file.content, step.range, "flow step");
                texts.push(text.to_string());
                if let Some(name) = step.name.as_deref() {
                    // A named node spells its name: a call's name is the
                    // callee as written, a binding's is normalized.
                    let normalized = text.replace("cafe\u{301}", "café").replace('\u{ff41}', "a");
                    assert!(
                        text.contains(name) || normalized.contains(name),
                        "{text:?} named {name:?}"
                    );
                }
            }
        }
    }
    for expected in [
        "数据",
        "len(数据)",
        "pkg.\u{ff41}rea(数据)",
        "\"🎉\" + cafe\u{301}",
        "cafe\u{301}",
    ] {
        assert!(
            texts.iter().any(|t| t == expected),
            "{expected}: {texts:#?}"
        );
    }
}

#[test]
fn type_of_a_node_after_non_ascii_text() {
    let ws = ws();
    let file = ws.path("app/main.py");
    let ty = |needle, nth| ws.provider.get_type(&file, at(MAIN, needle, nth)).unwrap();
    assert_eq!(ty("size", 0).as_deref(), Some("int"));
    assert_eq!(ty("数据", 0).as_deref(), Some("str"));
}

#[test]
fn imports_cover_their_statements() {
    let ws = ws();
    let imports = ws.provider.imports(&ws.path("app/main.py")).unwrap();
    let found: Vec<(&str, &str)> = imports
        .iter()
        .map(|import| {
            (
                import.specifier.as_str(),
                slice(MAIN, import.range, "import"),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("pkg", "import pkg"),
            ("pkg", "from pkg import core"),
            ("pkg.core", "from pkg import core"),
            ("pkg.core", "from pkg.core import 面积"),
        ]
    );
}
