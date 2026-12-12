//! A workflow makes a provider per step; the JavaScript analysis a dropped
//! workspace provider built is kept for the next one (`kept.rs`).
//!
//! One test in its own binary: the kept state and the counters are
//! process-wide.

use language_core::{
    ByteRange, CallGraphDirection, CallGraphOptions, FlowDirection, FlowOptions, SemanticProvider,
};
use language_javascript::OxcSemanticProvider;
use std::path::{Path, PathBuf};

/// Every answer the test compares, in a stable form.
fn answers(provider: &dyn SemanticProvider, root: &Path) -> String {
    let lib = root.join("lib.ts");
    let text = std::fs::read_to_string(&lib).unwrap();
    let at = |needle: &str| {
        let start = text.find(needle).unwrap() as u32;
        ByteRange::new(start, start + needle.len() as u32)
    };
    let mut references = provider.find_references(&lib, at("helper")).unwrap();
    references
        .files
        .sort_by(|a, b| a.file_path.cmp(&b.file_path));
    let callers = provider
        .get_call_graph(
            &lib,
            at("helper"),
            CallGraphOptions {
                direction: CallGraphDirection::Callers,
                transitive: true,
                ..Default::default()
            },
        )
        .unwrap();
    let flow = provider
        .get_data_flow(
            &lib,
            at("value"),
            FlowOptions {
                direction: FlowDirection::Backward,
                interprocedural: true,
                ..Default::default()
            },
        )
        .unwrap();
    let importers = provider.importers(&lib).unwrap();
    format!("{references:#?}\n{callers:#?}\n{flow:#?}\n{importers:#?}")
}

fn kept(root: &Path) -> OxcSemanticProvider {
    OxcSemanticProvider::workspace_scope(root.to_path_buf()).keep_between_providers()
}

fn fresh(root: &Path) -> OxcSemanticProvider {
    OxcSemanticProvider::workspace_scope(root.to_path_buf())
}

fn write(root: &Path, path: &str, text: &str) {
    std::fs::write(root.join(path), text).unwrap();
}

#[test]
fn a_later_provider_reuses_the_analysis_and_answers_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    write(
        &root,
        "lib.ts",
        "export function helper(value: number) {\n  return value + 1;\n}\n",
    );
    write(
        &root,
        "a.ts",
        "import { helper } from './lib';\nexport function a(x: number) {\n  return helper(x);\n}\n",
    );
    write(
        &root,
        "b.ts",
        "import { a } from './a';\nimport * as lib from './lib';\nexport function b() {\n  return a(1) + lib.helper(2);\n}\n",
    );
    write(
        &root,
        "c.ts",
        "export function apply(f: (n: number) => number) {\n  return f(3);\n}\n",
    );
    write(
        &root,
        "d.ts",
        "import { apply } from './c';\nimport { helper } from './lib';\nexport const d = apply(helper);\n",
    );

    let (taken, _) = language_javascript::kept_workspace_counters();
    let first = {
        let provider = kept(&root);
        answers(&provider, &root)
    };
    assert_eq!(first, answers(&fresh(&root), &root));

    // Nothing changed: the next provider takes the kept state, parses
    // nothing and builds no table again.
    let (_, parses) = language_javascript::kept_workspace_counters();
    let adopted = language_flow::once::adopted();
    let second = {
        let provider = kept(&root);
        answers(&provider, &root)
    };
    let (taken_now, parses_now) = language_javascript::kept_workspace_counters();
    assert_eq!(taken_now, taken + 1, "the second provider took the state");
    assert_eq!(parses_now, parses, "no file was parsed again");
    assert!(
        language_flow::once::adopted() > adopted,
        "a kept table was used"
    );
    assert_eq!(second, first);

    // One file changes: only it is parsed again, and answers are a fresh
    // provider's.
    write(
        &root,
        "a.ts",
        "import { helper } from './lib';\nexport function a(x: number) {\n  return x;\n}\nexport const unused = helper;\n",
    );
    let (_, parses) = language_javascript::kept_workspace_counters();
    let third = {
        let provider = kept(&root);
        answers(&provider, &root)
    };
    let (_, parses_now) = language_javascript::kept_workspace_counters();
    assert_eq!(parses_now - parses, 1, "only a.ts was parsed again");
    assert_ne!(third, first);
    assert_eq!(third, answers(&fresh(&root), &root));

    // A new file: the tables are built again, with it.
    write(
        &root,
        "e.ts",
        "import { helper } from './lib';\nexport const e = () => helper(4);\n",
    );
    let fourth = {
        let provider = kept(&root);
        answers(&provider, &root)
    };
    assert!(fourth.contains("e.ts"), "{fourth}");
    assert_eq!(fourth, answers(&fresh(&root), &root));

    // A file removed.
    std::fs::remove_file(root.join("e.ts")).unwrap();
    let fifth = {
        let provider = kept(&root);
        answers(&provider, &root)
    };
    assert_eq!(fifth, third);

    // A provider with types on takes the files of one with types off (and
    // builds its own tables): no file is parsed again, answers are a fresh
    // provider's with types on.
    let (taken, parses) = language_javascript::kept_workspace_counters();
    let typed = {
        let provider = OxcSemanticProvider::workspace_scope(root.clone())
            .with_types(true)
            .keep_between_providers();
        answers(&provider, &root)
    };
    let (taken_now, parses_now) = language_javascript::kept_workspace_counters();
    assert_eq!(taken_now, taken + 1);
    assert_eq!(parses_now, parses);
    assert_eq!(
        typed,
        answers(
            &OxcSemanticProvider::workspace_scope(root.clone()).with_types(true),
            &root
        )
    );

    // After a release nothing is taken.
    language_javascript::clear_workspace_cache();
    let (taken, _) = language_javascript::kept_workspace_counters();
    drop(kept(&root));
    language_javascript::clear_workspace_cache();
    drop(kept(&root));
    assert_eq!(language_javascript::kept_workspace_counters().0, taken);
}
