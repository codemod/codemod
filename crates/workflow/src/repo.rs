//! The built-in callbacks of `repo` (`codemod/workflow`).
//!
//! `repo.grep(...)`, `repo.refs(...)` and the rest run in the workflow body
//! and give `forEachFile` a callback of their own (`js/repo.ts`). The build
//! only extracts callbacks written in the workflow file, so these are added
//! to every workflow that may use `repo`, under fixed ids: each module
//! imports its per-file function from `codemod-internal:repo`. The lookups
//! import `symbols` from `codemod/semantic` here, in the callback's own
//! module, so the step's analysis gets its files up front as for any
//! callback that imports it (`tasks::isolate::imported_analyses`).

use std::collections::BTreeMap;

/// `js/repo.ts`, in the body and in isolates.
pub(crate) const REPO_MODULE: &str = "codemod-internal:repo";

/// Each built-in callback: its id (`CALLBACKS` in `js/repo.ts`) and module,
/// before the callback prelude.
const CALLBACKS: &[(&str, &str)] = &[
    (
        "codemod-repo:grep",
        "import { grepFile } from \"codemod-internal:repo\";\n\
         const __make = (captures) => (file) => grepFile(file, captures);\n",
    ),
    (
        "codemod-repo:words",
        "import { wordsFile } from \"codemod-internal:repo\";\n\
         const __make = (captures) => (file) => wordsFile(file, captures);\n",
    ),
    (
        "codemod-repo:outline",
        "import { outlineFile } from \"codemod-internal:repo\";\n\
         const __make = (captures) => (file) => outlineFile(file, captures);\n",
    ),
    (
        "codemod-repo:declarations",
        "import { lookupFile } from \"codemod-internal:repo\";\n\
         const __make = (captures) => (file) => lookupFile(file, null, captures);\n",
    ),
    (
        "codemod-repo:lookup-typescript",
        "import { symbols } from \"codemod/semantic\";\n\
         import { lookupFile } from \"codemod-internal:repo\";\n\
         const __make = (captures) => (file) => lookupFile(file, symbols(\"typescript\"), captures);\n",
    ),
    (
        "codemod-repo:lookup-python",
        "import { symbols } from \"codemod/semantic\";\n\
         import { lookupFile } from \"codemod-internal:repo\";\n\
         const __make = (captures) => (file) => lookupFile(file, symbols(\"python\"), captures);\n",
    ),
];

/// Whether a workflow file imports `repo` from `codemod/workflow`, by name
/// or through a namespace (`workflow.repo`). A false positive only adds
/// callbacks nothing calls.
pub(crate) fn may_use_repo(source: &str) -> bool {
    static NAMED: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r#"import\s*\{[^}]*\brepo\b[^}]*\}\s*from\s*["']codemod[/:]workflow["']"#)
            .expect("a valid pattern")
    });
    static NAMESPACE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r#"import\s*\*\s*as\s+([A-Za-z_$][\w$]*)\s+from\s*["']codemod[/:]workflow["']"#,
        )
        .expect("a valid pattern")
    });
    NAMED.is_match(source)
        || NAMESPACE
            .captures_iter(source)
            .filter_map(|c| c.get(1))
            .any(|name| source.contains(&format!("{}.repo", name.as_str())))
}

/// Add the built-in callbacks' modules, by id.
pub(crate) fn add_callbacks(callbacks: &mut BTreeMap<String, String>) -> Result<(), String> {
    for (id, module) in CALLBACKS {
        let module = crate::build::strip_types(
            "repo-callback.ts",
            &format!("{module}{}", crate::js::CALLBACK_PRELUDE_TS),
            true,
        )?;
        callbacks.insert((*id).to_string(), module);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_callback_module_strips() {
        let mut callbacks = BTreeMap::new();
        add_callbacks(&mut callbacks).unwrap();
        assert_eq!(callbacks.len(), CALLBACKS.len());
        for (id, module) in &callbacks {
            assert!(module.contains("__make"), "{id}");
            assert!(module.contains("__runBatch"), "{id}");
        }
    }

    #[test]
    fn only_an_import_of_repo_adds_the_callbacks() {
        assert!(may_use_repo(
            "import { step, repo } from \"codemod/workflow\";"
        ));
        assert!(may_use_repo(
            "import { repo as r } from 'codemod:workflow';"
        ));
        assert!(may_use_repo(
            "import * as wf from \"codemod/workflow\";\nawait wf.repo.grep(\"x\");"
        ));
        assert!(!may_use_repo(
            "import { step } from \"codemod/workflow\";\nrepo.save(user);"
        ));
        assert!(!may_use_repo(
            "import * as wf from \"codemod/workflow\";\nawait wf.step(\"x\", () => 1);"
        ));
    }

    #[test]
    fn the_ids_match_repo_ts() {
        let source = include_str!("js/repo.ts");
        for (id, _) in CALLBACKS {
            assert!(
                source.contains(&format!("\"{id}\"")),
                "{id} is not in js/repo.ts"
            );
        }
    }

    #[test]
    fn lookups_import_their_analysis() {
        let mut callbacks = BTreeMap::new();
        add_callbacks(&mut callbacks).unwrap();
        for id in [
            "codemod-repo:lookup-typescript",
            "codemod-repo:lookup-python",
        ] {
            let module = &callbacks[id];
            assert_eq!(
                crate::tasks::isolate::imported_analyses(module),
                vec!["symbols"],
                "{id}"
            );
        }
    }
}
