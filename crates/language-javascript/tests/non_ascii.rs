//! Ranges after non-ASCII text: emoji, CJK, combining marks and full-width
//! identifiers before the node, and names spelled with unicode escapes
//! (`\u{e1}rea` is `área`). Every range is in UTF-8 bytes, on char
//! boundaries, and covers the name as the file spells it.

use language_core::{
    ByteRange, CallGraphDirection, CallGraphOptions, DefinitionOptions, FlowDirection, FlowOptions,
    SemanticProvider,
};
use language_javascript::OxcSemanticProvider;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const LIB: &str = "// 🎉 漢字 cafe\u{301} ｆｕｌｌ\n\
export function área(r: number): number {\n  return r;\n}\n\
export function 面积(r: number): number {\n  return área(r);\n}\n\
export const ｗide: number = 1;\n";

const MAIN: &str = "// 🎉 漢字 cafe\u{301} ｆｕｌｌ\n\
import { área, 面积, ｗide } from \"./lib\";\n\
import * as lib from \"./lib\";\n\n\
export function run(cafe\u{301}: string): number {\n  \
const 数据: string = \"🎉\" + cafe\u{301};\n  \
const total = área(数据.length);\n  \
const size: number = lib.\\u{e1}rea(ｗide);\n  \
return 面积(total) + lib.área(size);\n}\n";

struct Ws {
    _dir: TempDir,
    root: PathBuf,
    provider: OxcSemanticProvider,
}

fn ws() -> Ws {
    ws_with_types(false)
}

fn ws_with_types(types: bool) -> Ws {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (path, text) in [("lib.ts", LIB), ("main.ts", MAIN)] {
        std::fs::write(root.join(path), text).unwrap();
    }
    let provider = OxcSemanticProvider::workspace_scope(root.clone()).with_types(types);
    for (path, text) in [("lib.ts", LIB), ("main.ts", MAIN)] {
        provider
            .notify_file_processed(&root.join(path), text)
            .unwrap();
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
        refs
    }

    /// Where the `nth` `needle` in `file` is defined, as `file text`,
    /// past import bindings.
    fn definition(&self, file: &str, text: &str, needle: &str, nth: usize) -> String {
        let found = self
            .provider
            .get_definition(
                &self.path(file),
                at(text, needle, nth),
                DefinitionOptions {
                    follow: true,
                    ..Default::default()
                },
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
        ws.references("lib.ts", LIB, "área", 0),
        // The uses, not the declaration.
        [
            "lib.ts área",
            "main.ts \\u{e1}rea",
            "main.ts área",
            "main.ts área",
            "main.ts área",
        ]
    );
    // Asked at the declaration (`symbols().references` asks there).
    assert_eq!(ws.references("main.ts", MAIN, "数据", 0), ["main.ts 数据"]);
    assert_eq!(
        ws.references("main.ts", MAIN, "cafe\u{301}", 1),
        ["main.ts cafe\u{301}"]
    );
    assert_eq!(
        ws.references("lib.ts", LIB, "ｗide", 0),
        ["main.ts ｗide", "main.ts ｗide"]
    );
}

#[test]
fn definitions_cover_the_name_as_spelled() {
    let ws = ws();
    assert_eq!(
        ws.definition("main.ts", MAIN, "\\u{e1}rea", 0),
        "lib.ts área"
    );
    assert_eq!(ws.definition("main.ts", MAIN, "área", 2), "lib.ts área");
    assert_eq!(ws.definition("main.ts", MAIN, "面积", 1), "lib.ts 面积");
    // A typed binding's range takes in its annotation, as in ASCII text.
    assert_eq!(
        ws.definition("main.ts", MAIN, "ｗide", 1),
        "lib.ts ｗide: number"
    );
    assert_eq!(
        ws.definition("main.ts", MAIN, "数据", 1),
        "main.ts 数据: string"
    );
    assert_eq!(
        ws.definition("main.ts", MAIN, "cafe\u{301}", 2),
        "main.ts cafe\u{301}: string"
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
            &ws.path("lib.ts"),
            at(LIB, "área", 0),
            options(CallGraphDirection::Callers),
        )
        .unwrap();
    let mut found = Vec::new();
    for file in &callers.files {
        for entry in &file.entries {
            let caller = slice(&file.content, entry.range, "caller");
            let site = entry.call_site.as_ref().map(|(path, range)| {
                let text = std::fs::read_to_string(path).unwrap();
                slice(&text, *range, "call site").to_string()
            });
            found.push(format!(
                "{} {} | {}",
                ws.rel(&file.file_path),
                caller.lines().next().unwrap(),
                site.unwrap_or_default()
            ));
        }
    }
    found.sort();
    for expected in [
        "lib.ts function 面积(r: number): number { | área(r)",
        "main.ts function run(cafe\u{301}: string): number { | área(数据.length)",
        "main.ts function run(cafe\u{301}: string): number { | lib.\\u{e1}rea(ｗide)",
        "main.ts function run(cafe\u{301}: string): number { | lib.área(size)",
    ] {
        assert!(
            found.iter().any(|f| f == expected),
            "{expected}: {found:#?}"
        );
    }

    let callees = ws
        .provider
        .get_call_graph(
            &ws.path("main.ts"),
            at(MAIN, "run", 0),
            options(CallGraphDirection::Callees),
        )
        .unwrap();
    let mut found = Vec::new();
    for file in &callees.files {
        for entry in file.entries.iter().filter(|e| e.resolved) {
            let callee = slice(&file.content, entry.range, "callee");
            found.push(format!(
                "{} {}",
                ws.rel(&file.file_path),
                callee.lines().next().unwrap()
            ));
        }
    }
    found.sort();
    found.dedup();
    assert_eq!(
        found,
        [
            "lib.ts function área(r: number): number {",
            "lib.ts function 面积(r: number): number {",
        ]
    );
}

#[test]
fn dataflow_steps_cover_their_nodes() {
    let ws = ws();
    let file = ws.path("main.ts");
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
        flow(at(MAIN, "size", 1), FlowDirection::Backward),
    ] {
        for file in &result.files {
            for step in &file.steps {
                let text = slice(&file.content, step.range, "flow step");
                texts.push(text.to_string());
                if let Some(name) = step.name.as_deref() {
                    let unescaped = text.replace("\\u{e1}", "á");
                    assert!(
                        text.contains(name) || unescaped.contains(name),
                        "{text:?} named {name:?}"
                    );
                }
            }
        }
    }
    for expected in [
        "数据",
        "数据.length",
        "área(数据.length)",
        "\"🎉\" + cafe\u{301}",
        "cafe\u{301}",
        "lib.\\u{e1}rea(ｗide)",
    ] {
        assert!(
            texts.iter().any(|t| t == expected),
            "{expected}: {texts:#?}"
        );
    }
}

/// Positions go to the TypeScript checker in UTF-16 units. Needs the
/// pinned checker (CI sets CODEMOD_TS_API).
#[test]
fn type_of_a_node_after_non_ascii_text() {
    if std::env::var_os("CODEMOD_TS_API").is_none() {
        return;
    }
    let ws = ws_with_types(true);
    let file = ws.path("main.ts");
    let ty = |needle, nth| ws.provider.get_type(&file, at(MAIN, needle, nth)).unwrap();
    assert_eq!(ty("数据", 0).as_deref(), Some("string"));
    assert_eq!(ty("size", 0).as_deref(), Some("number"));
}

/// A static import is found by its binding (`symbols().imports` gives the
/// statement around it).
#[test]
fn imports_cover_their_bindings() {
    let ws = ws();
    let imports = ws.provider.imports(&ws.path("main.ts")).unwrap();
    let found: Vec<&str> = imports
        .iter()
        .map(|import| slice(MAIN, import.range, "import"))
        .collect();
    assert_eq!(found, ["área", "面积", "ｗide", "lib"]);
}
