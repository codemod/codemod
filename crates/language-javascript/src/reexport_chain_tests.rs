//! Definition and references through re-export and alias chains: barrels
//! (`export *`, `export { a as b } from`, several hops), module namespaces
//! (`import * as ns`, `export * as ns`, `ns.sub.x`), default re-exports, and
//! local aliases (`import { x as y }`, `const y = x`, `export { a as b }`).
//! Cycles end, and a name two `export *` forward differently has no answer.

use crate::accurate::AccurateAnalyzer;
use language_core::{ByteRange, DefinitionKind, DefinitionOptions};
use std::collections::BTreeSet;
use std::fs;
use tempfile::TempDir;

const FILES: &[(&str, &str)] = &[
    // Barrels, several hops.
    ("sub/impl.ts", "export function impl() {}\nexport const other = 1;\n"),
    ("sub/index.ts", "export { impl as thing } from \"./impl\";\n"),
    ("index.ts", "export * from \"./sub\";\n"),
    ("a.ts", "export function x() {}\nexport function y() {}\n"),
    // Namespaces.
    ("ns_barrel.ts", "export * as ns from \"./a\";\n"),
    ("root.ts", "export * as sub from \"./ns_barrel\";\nexport * as direct from \"./a\";\n"),
    ("ns_import.ts", "import * as space from \"./a\";\nexport { space };\n"),
    // Defaults.
    ("d.ts", "export default function Widget() {}\n"),
    ("b1.ts", "export { default } from \"./d\";\n"),
    ("b2.ts", "export { default as Widget } from \"./d\";\n"),
    ("b3.ts", "import W from \"./d\";\nexport default W;\n"),
    // `export { local as exported }`.
    ("local.ts", "function local() {}\nfunction nested() { const local = 1; return local; }\nexport { local as exported };\n"),
    // Ambiguity and cycles.
    ("one.ts", "export function dup() {}\n"),
    ("two.ts", "export function dup() {}\n"),
    ("amb.ts", "export * from \"./one\";\nexport * from \"./two\";\n"),
    ("amb_explicit.ts", "export * from \"./one\";\nexport * from \"./two\";\nexport { dup } from \"./two\";\n"),
    ("d1.ts", "export * from \"./one\";\n"),
    ("d2.ts", "export * from \"./one\";\n"),
    ("diamond.ts", "export * from \"./d1\";\nexport * from \"./d2\";\n"),
    ("c1.ts", "export * from \"./c2\";\nexport * as self from \"./c2\";\n"),
    ("c2.ts", "export * from \"./c1\";\nexport * as self from \"./c1\";\n"),
    (
        "main.ts",
        r#"import { thing } from "./index";
import * as ns from "./a";
import { ns as reNs } from "./ns_barrel";
import * as lib from "./root";
import { space } from "./ns_import";
import A from "./b1";
import { Widget } from "./b2";
import C from "./b3";
import { exported } from "./local";
import { x as renamedX } from "./a";
import { x } from "./a";
import { dup } from "./amb";
import { dup as dupExplicit } from "./amb_explicit";
import { dup as dupDiamond } from "./diamond";
import * as cyc from "./c1";

const aliased = x;
const fromNs = ns.x;
const twice = aliased;
let notAlias = x;

thing();
ns.x();
ns["y"]();
reNs.x();
lib.sub.ns.x();
lib.direct.y();
space.x();
A();
Widget();
C();
exported();
renamedX();
aliased();
fromNs();
twice();
notAlias();
dup();
dupExplicit();
dupDiamond();
cyc.self.self.missing();
"#,
    ),
];

fn workspace() -> TempDir {
    let dir = TempDir::new().unwrap();
    for (path, content) in FILES {
        let path = dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
    dir
}

/// The range of `name` at the end of the first `needle` in `content`.
fn name_in(content: &str, needle: &str, name: &str) -> ByteRange {
    let at = content
        .find(needle)
        .unwrap_or_else(|| panic!("{needle} not in file"))
        + needle.len()
        - name.len();
    assert_eq!(&content[at..at + name.len()], name, "{needle}");
    ByteRange::new(at as u32, (at + name.len()) as u32)
}

struct Probe {
    dir: TempDir,
    analyzer: AccurateAnalyzer,
}

impl Probe {
    fn new() -> Self {
        let dir = workspace();
        let analyzer = AccurateAnalyzer::new(dir.path().to_path_buf());
        Self { dir, analyzer }
    }

    fn content(&self, file: &str) -> String {
        fs::read_to_string(self.dir.path().join(file)).unwrap()
    }

    /// The definition at `range` of `file`: kind, file and the text it covers.
    fn definition_at(
        &self,
        file: &str,
        range: ByteRange,
        follow: bool,
    ) -> Option<(DefinitionKind, String, String)> {
        let path = self.dir.path().join(file);
        let content = self.content(file);
        let def = self
            .analyzer
            .get_definition(
                &path,
                &content,
                range,
                DefinitionOptions::default().with_follow(follow),
            )
            .unwrap()?;
        let root = self.analyzer.canonical_path(self.dir.path());
        let rel = def
            .location
            .file_path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let r = def.location.range;
        Some((
            def.kind,
            rel,
            def.content[r.start as usize..r.end as usize].to_string(),
        ))
    }

    /// The followed definition of `name` ending `needle` in main.ts: file and text.
    fn follow(&self, needle: &str, name: &str) -> Option<(String, String)> {
        let content = self.content("main.ts");
        self.definition_at("main.ts", name_in(&content, needle, name), true)
            .map(|(_, file, text)| (file, text))
    }

    /// Every reference to the declaration `name` ending `needle` in `file`,
    /// as `file:text`.
    fn references(&self, file: &str, needle: &str, name: &str) -> BTreeSet<String> {
        let path = self.dir.path().join(file);
        let content = self.content(file);
        let refs = self
            .analyzer
            .find_references(&path, &content, name_in(&content, needle, name))
            .unwrap();
        let root = self.analyzer.canonical_path(self.dir.path());
        let mut out = BTreeSet::new();
        for file_refs in refs.files {
            let rel = file_refs
                .file_path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            for loc in file_refs.locations {
                let r = loc.range;
                out.insert(format!(
                    "{rel}:{}",
                    &file_refs.content[r.start as usize..r.end as usize]
                ));
            }
        }
        out
    }

    /// Where the references to the declaration start in `in_file`.
    fn reference_starts(
        &self,
        file: &str,
        needle: &str,
        name: &str,
        in_file: &str,
    ) -> BTreeSet<u32> {
        let content = self.content(file);
        let refs = self
            .analyzer
            .find_references(
                &self.dir.path().join(file),
                &content,
                name_in(&content, needle, name),
            )
            .unwrap();
        let target = self.analyzer.canonical_path(&self.dir.path().join(in_file));
        refs.files
            .iter()
            .filter(|f| f.file_path == target)
            .flat_map(|f| f.locations.iter().map(|l| l.range.start))
            .collect()
    }
}

fn at(file: &str, text: &str) -> Option<(String, String)> {
    Some((file.to_string(), text.to_string()))
}

#[test]
fn barrels_several_hops_and_renamed() {
    let p = Probe::new();
    assert_eq!(p.follow("\nthing", "thing"), at("sub/impl.ts", "impl"));
    // From the import specifier too, without follow.
    let content = p.content("main.ts");
    let def = p
        .definition_at("main.ts", name_in(&content, "{ thing", "thing"), false)
        .unwrap();
    assert_eq!((def.1.as_str(), def.2.as_str()), ("sub/impl.ts", "impl"));
}

#[test]
fn a_use_without_follow_stays_on_its_import_binding() {
    let p = Probe::new();
    let content = p.content("main.ts");
    let def = p
        .definition_at("main.ts", name_in(&content, "\nthing", "thing"), false)
        .unwrap();
    assert_eq!(
        def,
        (DefinitionKind::Local, "main.ts".into(), "thing".into())
    );
}

#[test]
fn namespace_members() {
    let p = Probe::new();
    // `import * as ns`; `.x` and `["y"]`.
    assert_eq!(p.follow("\nns.x", "x"), at("a.ts", "x"));
    assert_eq!(p.follow("ns[\"y", "y"), at("a.ts", "y"));
    // The whole member expression answers like its property.
    let content = p.content("main.ts");
    let start = content.find("\nns.x").unwrap() as u32 + 1;
    let whole = p
        .definition_at("main.ts", ByteRange::new(start, start + 4), true)
        .map(|(_, f, t)| (f, t));
    assert_eq!(whole, at("a.ts", "x"));
    // `export * as ns` imported by name.
    assert_eq!(p.follow("reNs.x", "x"), at("a.ts", "x"));
    // Nested namespaces.
    assert_eq!(p.follow("lib.sub.ns.x", "x"), at("a.ts", "x"));
    assert_eq!(p.follow("lib.direct.y", "y"), at("a.ts", "y"));
    // An exported `import * as space`.
    assert_eq!(p.follow("space.x", "x"), at("a.ts", "x"));
    // The namespace itself lands on its `export * as` site.
    assert_eq!(
        p.follow("lib.sub", "sub"),
        at("root.ts", "export * as sub from \"./ns_barrel\";")
    );
}

#[test]
fn default_reexports() {
    let p = Probe::new();
    for needle in ["\nA", "\nWidget", "\nC"] {
        assert_eq!(
            p.follow(needle, &needle[1..]),
            at("d.ts", "Widget"),
            "{needle}"
        );
    }
}

#[test]
fn local_aliases() {
    let p = Probe::new();
    assert_eq!(p.follow("\nrenamedX", "renamedX"), at("a.ts", "x"));
    assert_eq!(p.follow("\nexported", "exported"), at("local.ts", "local"));
    assert_eq!(p.follow("\naliased", "aliased"), at("a.ts", "x"));
    assert_eq!(p.follow("\nfromNs", "fromNs"), at("a.ts", "x"));
    assert_eq!(p.follow("\ntwice", "twice"), at("a.ts", "x"));
    // `let` can be reassigned: not an alias.
    assert_eq!(
        p.follow("\nnotAlias", "notAlias"),
        at("main.ts", "notAlias")
    );
    // Without follow, a `const` alias is its own declaration.
    let content = p.content("main.ts");
    let def = p
        .definition_at("main.ts", name_in(&content, "\naliased", "aliased"), false)
        .unwrap();
    assert_eq!(
        def,
        (DefinitionKind::Local, "main.ts".into(), "aliased".into())
    );
}

#[test]
fn ambiguous_export_star_gives_no_declaration() {
    let p = Probe::new();
    let content = p.content("main.ts");
    // Two `export *` forward different `dup`s: no declaration, the import stays.
    let def = p
        .definition_at("main.ts", name_in(&content, "\ndup", "dup"), true)
        .unwrap();
    assert_eq!(def.0, DefinitionKind::Import, "{def:?}");
    assert_eq!(def.1, "main.ts");
    // An explicit re-export beats the ambiguous stars.
    assert_eq!(
        p.follow("\ndupExplicit", "dupExplicit"),
        at("two.ts", "dup")
    );
    // The same declaration reached through two stars is not ambiguous.
    assert_eq!(p.follow("\ndupDiamond", "dupDiamond"), at("one.ts", "dup"));
}

#[test]
fn cycles_end() {
    let p = Probe::new();
    let content = p.content("main.ts");
    let range = name_in(&content, "cyc.self.self.missing", "missing");
    assert_eq!(p.definition_at("main.ts", range, true), None);
    let range = name_in(&content, "import * as cyc", "cyc");
    assert!(p.definition_at("main.ts", range, true).is_some());
}

#[test]
fn references_reach_uses_through_every_hop() {
    let p = Probe::new();
    let refs = p.references("a.ts", "function x", "x");
    for expected in [
        "main.ts:x",        // ns.x(), reNs.x(), lib.sub.ns.x(), space.x(), import { x }
        "main.ts:renamedX", // import { x as renamedX } and its use
        "main.ts:x as renamedX",
    ] {
        assert!(refs.contains(expected), "{expected} missing from {refs:?}");
    }
    let content = p.content("main.ts");
    let in_main = p.reference_starts("a.ts", "function x", "x", "main.ts");
    for needle in ["\nns.x", "reNs.x", "lib.sub.ns.x", "space.x", "= ns.x"] {
        let r = name_in(&content, needle, "x");
        assert!(in_main.contains(&r.start), "{needle}: {in_main:?}");
    }
    // `ns["y"]` and `lib.direct.y` reach `y`.
    let y_refs = p.references("a.ts", "function y", "y");
    assert!(y_refs.contains("main.ts:y"), "{y_refs:?}");

    // Default re-exports: every importer of the default.
    let refs = p.references("d.ts", "function Widget", "Widget");
    for expected in ["main.ts:A", "main.ts:Widget", "main.ts:C", "b3.ts:W"] {
        assert!(refs.contains(expected), "{expected} missing from {refs:?}");
    }
    // `export { local as exported }`: the importer, not the nested `local`.
    let refs = p.references("local.ts", "function local", "local");
    assert!(refs.contains("main.ts:exported"), "{refs:?}");
    let local = p.content("local.ts");
    assert_eq!(
        p.reference_starts("local.ts", "function local", "local", "local.ts"),
        BTreeSet::from([name_in(&local, "{ local", "local").start]),
    );
}
