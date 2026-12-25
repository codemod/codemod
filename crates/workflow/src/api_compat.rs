//! Which packages run in Codemod 2.1 compatibility mode: those written
//! before 2.2. A package says it is written for 2.2 with `engine: "2.2"`
//! in its codemod.yaml (`codemod init` writes it; `codemod workflow
//! upgrade` writes it once nothing is left to do by hand). Anything else
//! a run, `jssg run` or `jssg test` is given keeps 2.1's behavior: see
//! `codemod_sandbox::api_compat`.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::events::{Event, EventSink};

/// The engine API a package declares with `engine:` in its codemod.yaml
/// to run without compatibility mode.
pub const ENGINE: &str = "2.2";

/// What a package's codemod.yaml says, as far as compatibility goes.
struct Manifest {
    name: Option<String>,
    engine: Option<String>,
    /// `workflow:`, or the default (or first) of `workflows:`.
    workflow: Option<String>,
}

fn manifest(package_dir: &Path) -> Option<Manifest> {
    let text = std::fs::read_to_string(package_dir.join("codemod.yaml")).ok()?;
    let yaml: serde_yaml::Value = serde_yaml::from_str(&text).unwrap_or_default();
    let field = |key: &str| manifest_field(&yaml, key);
    let listed = yaml
        .get("workflows")
        .and_then(serde_yaml::Value::as_sequence)
        .and_then(|entries| {
            entries
                .iter()
                .find(|entry| {
                    entry.get("default").and_then(serde_yaml::Value::as_bool) == Some(true)
                })
                .or_else(|| entries.first())
        })
        .and_then(|entry| entry.get("path"))
        .and_then(serde_yaml::Value::as_str)
        .map(str::to_string);
    Some(Manifest {
        name: field("name"),
        engine: field("engine"),
        workflow: field("workflow").or(listed),
    })
}

fn manifest_field(yaml: &serde_yaml::Value, key: &str) -> Option<String> {
    match yaml.get(key) {
        Some(serde_yaml::Value::String(text)) => Some(text.clone()),
        Some(serde_yaml::Value::Number(number)) => Some(number.to_string()),
        _ => None,
    }
}

/// Whether manifest text declares the current engine. Upgrade reads this
/// from the target's pending files rather than from disk.
pub(crate) fn manifest_uses_current_engine(text: &str) -> bool {
    let yaml: serde_yaml::Value = serde_yaml::from_str(text).unwrap_or_default();
    manifest_field(&yaml, "engine").is_some_and(|engine| is_current(&engine))
}

/// Whether code run in 2.1 compatibility mode (`compat`) resolves modules
/// as 2.1 did, where `./a.js` does not name `a.ts`. Code that imports
/// `codemod/semantic`, which 2.2 added, was written against 2.2's
/// resolution and keeps it: a 2.2 package published without `engine:`
/// runs in compatibility mode, and its cross-file lookups must not lose
/// the `.js` imports TypeScript ESM writes.
pub fn resolves_modules_as_2_1(compat: bool, code: &str) -> bool {
    compat && !imports_semantic(code)
}

/// Whether `code` itself imports `codemod/semantic` (or `codemod:semantic`).
pub fn imports_semantic(code: &str) -> bool {
    imports_semantic_at(Path::new("module.ts"), code)
}

fn imports_semantic_at(path: &Path, code: &str) -> bool {
    crate::build::module_specifiers(path, code)
        .iter()
        .any(|specifier| crate::build::is_semantic_module(specifier))
}

/// Whether the module at `file` uses `codemod/semantic`: itself, or
/// through a file it imports, directly or not, a package's included (a
/// helper package, or a local helper that reads the module as a
/// namespace). A transform that does keeps 2.2's resolution in 2.1
/// compatibility mode, as [`resolves_modules_as_2_1`] says for its code.
pub fn reaches_semantic(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| reaches_semantic_from(file, &text))
}

/// [`reaches_semantic`] for `code`, read from `importer` (which need not
/// exist: its folder is where `code`'s imports resolve from).
pub(crate) fn reaches_semantic_from(importer: &Path, code: &str) -> bool {
    imports_semantic_at(importer, code) || !semantic_helpers(importer, code).is_empty()
}

/// The text of each file `code` imports, directly or not (a package's
/// included), that imports `codemod/semantic` itself.
pub(crate) fn semantic_helpers(importer: &Path, code: &str) -> Vec<String> {
    use codemod_sandbox::sandbox::resolvers::{ModuleResolver, OxcResolver};

    // A package with a large dependency graph is not read to its end.
    const MOST_FILES: usize = 2000;
    let mut found = Vec::new();
    let Ok(importer) = std::path::absolute(importer) else {
        return found;
    };
    let base_dir = importer
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let Ok(resolver) = OxcResolver::new(base_dir, None) else {
        return found;
    };
    let mut visited = HashSet::new();
    let mut pending = vec![(importer.clone(), code.to_string())];
    while let Some((path, text)) = pending.pop() {
        let specifiers = crate::build::module_specifiers(&path, &text);
        if path != importer
            && specifiers
                .iter()
                .any(|specifier| crate::build::is_semantic_module(specifier))
        {
            found.push(text);
        }
        for specifier in specifiers {
            let builtin = ["codemod/", "codemod:", "node:"]
                .iter()
                .any(|prefix| specifier.starts_with(prefix))
                || specifier == "codemod";
            if builtin {
                continue;
            }
            let Ok(resolved) = resolver.resolve(&path.to_string_lossy(), &specifier) else {
                continue;
            };
            let resolved = std::path::PathBuf::from(resolved);
            let script = resolved.extension().is_some_and(|e| {
                matches!(
                    e.to_str(),
                    Some("ts" | "mts" | "cts" | "tsx" | "js" | "mjs" | "cjs" | "jsx")
                )
            });
            if !script || visited.len() >= MOST_FILES || !visited.insert(resolved.clone()) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&resolved) {
                pending.push((resolved, text));
            }
        }
    }
    found
}

/// `engine` names 2.2 or later (`"2.2"`, `"2.2.0"`, `"3"`).
pub fn is_current(engine: &str) -> bool {
    let mut parts = engine
        .trim()
        .trim_start_matches(['^', '~', '>', '=', 'v'])
        .split('.')
        .map(|part| part.trim().parse::<u64>().ok());
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(major), _) if major > 2 => true,
        (Some(2), Some(minor)) => minor >= 2,
        _ => false,
    }
}

/// Whether the package at `package_dir` runs `workflow_path` in 2.1
/// compatibility mode: a workflow.yaml always does; a workflow.ts does
/// when its codemod.yaml has no `engine`, or one below 2.2, or when it has
/// no codemod.yaml to say so (2.1's tutorials wrote none).
pub fn package_wants_compat(workflow_path: &Path, package_dir: &Path) -> bool {
    if !crate::engine::is_typescript(workflow_path) {
        return true;
    }
    match manifest(package_dir) {
        None => true,
        Some(manifest) => !manifest.engine.as_deref().is_some_and(is_current),
    }
}

/// Whether `codemod jssg run` or `jssg test` runs the transform at
/// `script` in 2.1 compatibility mode: when no codemod.yaml is found from
/// its directory up (within its repository), when that package's workflow
/// is a workflow.yaml, or when it doesn't declare `engine: "2.2"`.
pub fn script_wants_compat(script: &Path) -> bool {
    let start = std::fs::canonicalize(script).unwrap_or_else(|_| script.to_path_buf());
    for dir in start.ancestors().skip(1) {
        if let Some(manifest) = manifest(dir) {
            let yaml_workflow = match manifest.workflow.as_deref() {
                Some(workflow) => !crate::engine::is_typescript(Path::new(workflow)),
                None => {
                    !dir.join("workflow.ts").is_file() && !dir.join("src/workflow.ts").is_file()
                }
            };
            return yaml_workflow || !manifest.engine.as_deref().is_some_and(is_current);
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    true
}

/// Whether the package of the transform at `script` asks for 2.1
/// compatibility mode with an engine below 2.2 (`engine: "2.1"`), rather
/// than having no engine marker.
pub fn script_pins_compat(script: &Path) -> bool {
    let start = std::fs::canonicalize(script).unwrap_or_else(|_| script.to_path_buf());
    for dir in start.ancestors().skip(1) {
        if let Some(manifest) = manifest(dir) {
            return manifest.engine.is_some_and(|engine| !is_current(&engine));
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    false
}

/// How the compatibility notice names the transform at `script`: its
/// package's name, or the script.
pub fn script_package_name(script: &Path) -> String {
    let start = std::fs::canonicalize(script).unwrap_or_else(|_| script.to_path_buf());
    for dir in start.ancestors().skip(1) {
        if let Some(manifest) = manifest(dir) {
            return manifest.name.unwrap_or_else(|| dir.display().to_string());
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    script.display().to_string()
}

/// How the compatibility notice names the package: its name, or its
/// directory.
pub fn package_name(package_dir: &Path) -> String {
    manifest(package_dir)
        .and_then(|manifest| manifest.name)
        .unwrap_or_else(|| package_dir.display().to_string())
}

/// Whether a run's (or a nested codemod's) package runs in compatibility
/// mode: `forced` (`--compat`), or as the package says. Says so with a
/// `compat` event, once per package in the run (`seen` is the run's
/// notices). `registry_cache` is where registry packages are downloaded:
/// a package there is published (see [`is_published`]).
pub(crate) fn decide(
    forced: Option<bool>,
    workflow_path: &Path,
    package_dir: &Path,
    registry_cache: Option<&Path>,
    events: &Arc<dyn EventSink>,
    seen: &Arc<Mutex<HashSet<String>>>,
) -> bool {
    let compat = forced.unwrap_or_else(|| package_wants_compat(workflow_path, package_dir));
    if compat {
        let package = package_name(package_dir);
        let first = seen
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(format!("compat:{package}"));
        if first {
            let pinned = manifest(package_dir)
                .and_then(|manifest| manifest.engine)
                .is_some_and(|engine| !is_current(&engine));
            events.emit(Event::Compat {
                package,
                pinned,
                published: is_published(package_dir, registry_cache),
            });
        }
    }
    compat
}

/// Whether the package at `package_dir` came from the registry: it is
/// inside the registry's package cache. Anything else (a directory on this
/// machine, or no registry) counts as local, whose name may be private.
pub(crate) fn is_published(package_dir: &Path, registry_cache: Option<&Path>) -> bool {
    let Some(cache) = registry_cache else {
        return false;
    };
    let canonical =
        |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    canonical(package_dir).starts_with(canonical(cache))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_that_uses_codemod_semantic_keeps_2_2_resolution() {
        let semantic = [
            "import { callGraph } from \"codemod/semantic\";",
            "import * as semantic from /* semantic queries */ 'codemod:semantic';",
            "const { symbols } = await import(\"codemod/semantic\");",
            "export { symbols } from 'codemod/semantic';",
            "const { symbols } = require('codemod/semantic');",
        ];
        for code in semantic {
            assert!(!resolves_modules_as_2_1(true, code), "{code}");
        }
        let older = "export default function transform(root) { return root.root().text(); }";
        assert!(resolves_modules_as_2_1(true, older));
        assert!(!resolves_modules_as_2_1(false, older));
        for lookalike in [
            "// import { symbols } from 'codemod/semantic';",
            r#"const text = `import { symbols } from 'codemod/semantic';`;"#,
            "import type { SymbolsOptions } from 'codemod/semantic';",
            "import { type SymbolsOptions } from 'codemod/semantic';",
        ] {
            assert!(resolves_modules_as_2_1(true, lookalike), "{lookalike}");
        }
    }

    #[test]
    fn only_a_package_in_the_registry_cache_is_published() {
        let cache = tempfile::tempdir().unwrap();
        let downloaded = cache.path().join("@codemod").join("x").join("1.0.0");
        std::fs::create_dir_all(&downloaded).unwrap();
        let local = tempfile::tempdir().unwrap();

        assert!(is_published(&downloaded, Some(cache.path())));
        assert!(!is_published(local.path(), Some(cache.path())));
        assert!(!is_published(&downloaded, None));
    }

    #[test]
    fn engine_versions_from_2_2_are_current() {
        for current in ["2.2", "2.2.0", "2.10", "3", "^2.2"] {
            assert!(is_current(current), "{current}");
        }
        for older in ["2.1", "2.1.9", "2", "1.18", "next", ""] {
            assert!(!is_current(older), "{older}");
        }
    }

    #[test]
    fn packages_written_before_2_2_run_in_compatibility_mode() {
        let dir = tempfile::tempdir().unwrap();
        let ts = dir.path().join("workflow.ts");
        let yaml = dir.path().join("workflow.yaml");
        // A workflow.ts alone can't say it is 2.2's.
        assert!(package_wants_compat(&ts, dir.path()));
        assert!(package_wants_compat(&yaml, dir.path()));
        std::fs::write(dir.path().join("codemod.yaml"), "name: a\n").unwrap();
        assert!(package_wants_compat(&ts, dir.path()));
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "name: a\nengine: \"2.1\"\n",
        )
        .unwrap();
        assert!(package_wants_compat(&ts, dir.path()));
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "name: a\nengine: \"2.2\"\n",
        )
        .unwrap();
        assert!(!package_wants_compat(&ts, dir.path()));
        assert!(package_wants_compat(&yaml, dir.path()));
        assert_eq!(package_name(dir.path()), "a");
    }

    #[test]
    fn a_transform_without_a_2_2_package_runs_in_compatibility_mode() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".git")).unwrap();
        let script = dir.path().join("src/codemod.ts");
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(&script, "").unwrap();
        assert!(script_wants_compat(&script));
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "name: a\nworkflow: workflow.yaml\nengine: \"2.2\"\n",
        )
        .unwrap();
        assert!(script_wants_compat(&script));
        std::fs::write(
            dir.path().join("codemod.yaml"),
            "name: a\nworkflow: workflow.ts\nengine: \"2.2\"\n",
        )
        .unwrap();
        assert!(!script_wants_compat(&script));
    }
}
