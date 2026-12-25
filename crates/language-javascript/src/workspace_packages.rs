//! Workspace packages by name, read from the root `package.json`
//! (`workspaces`), `pnpm-workspace.yaml` (`packages`), or TypeScript project
//! references from the root `tsconfig.json`, so that
//! `import { Button } from "@acme/ui"` resolves to the package's source on a
//! fresh clone: no `node_modules`, and no `dist/` built yet.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Directories under a `**` pattern are searched this deep.
const MAX_GLOB_DEPTH: usize = 4;

/// Reads a file's text; None when it is missing.
pub(crate) type ReadFile<'r> = &'r dyn Fn(&Path) -> Option<String>;
/// Lists the directories directly inside one.
pub(crate) type ListDirs<'r> = &'r dyn Fn(&Path) -> Vec<PathBuf>;

#[derive(Debug, Default)]
pub(crate) struct WorkspacePackages {
    /// (package name, package directory), longest name first.
    packages: Vec<(String, PathBuf)>,
}

impl WorkspacePackages {
    pub(crate) fn discover(
        root: &Path,
        read: ReadFile<'_>,
        list_dirs: ListDirs<'_>,
        include_project_references: bool,
    ) -> Self {
        let dirs = patterns(root, read)
            .into_iter()
            .flat_map(|pattern| expand(root, &pattern, list_dirs));
        // Explicit package-manager workspaces win if both mechanisms name
        // different directories for a package.
        let referenced = if include_project_references {
            referenced_projects(root, read)
        } else {
            Vec::new()
        };
        let mut packages = Vec::new();
        for dir in dirs.chain(referenced) {
            let Some(manifest) = read(&dir.join("package.json")) else {
                continue;
            };
            let name = serde_json::from_str::<serde_json::Value>(&manifest)
                .ok()
                .and_then(|json| json.get("name")?.as_str().map(str::to_string));
            if let Some(name) = name {
                if !packages.iter().any(|(known, _)| known == &name) {
                    packages.push((name, dir));
                }
            }
        }
        packages.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then(a.0.cmp(&b.0)));
        Self { packages }
    }

    /// The package a bare specifier names, and the subpath after the name
    /// (`""` for the package itself).
    pub(crate) fn find<'s>(&self, specifier: &'s str) -> Option<(&Path, &'s str)> {
        self.packages.iter().find_map(|(name, dir)| {
            let rest = specifier.strip_prefix(name.as_str())?;
            if rest.is_empty() {
                Some((dir.as_path(), ""))
            } else {
                rest.strip_prefix('/').map(|sub| (dir.as_path(), sub))
            }
        })
    }
}

/// Project directories reachable from the workspace's solution tsconfig.
/// A reference can name a directory or a config file. Follow solution
/// configs that have no manifest too, but only enroll named packages.
fn referenced_projects(root: &Path, read: ReadFile<'_>) -> Vec<PathBuf> {
    let root = normalize_lexically(root);
    let mut seen = HashSet::new();
    let mut pending = vec![root.join("tsconfig.json")];
    let mut projects = Vec::new();
    while let Some(path) = pending.pop() {
        if !seen.insert(path.clone()) {
            continue;
        }
        let Some(text) = read(&path) else {
            continue;
        };
        let Ok(Some(config)) = jsonc_parser::parse_to_serde_value(
            text.trim_start_matches('\u{feff}'),
            &jsonc_parser::ParseOptions::default(),
        ) else {
            continue;
        };
        let Some(dir) = path.parent() else {
            continue;
        };
        if dir != root {
            projects.push(dir.to_path_buf());
        }
        if let Some(references) = config["references"].as_array() {
            for reference in references.iter().rev() {
                let Some(target) = reference["path"].as_str().filter(|path| !path.is_empty())
                else {
                    continue;
                };
                let target = normalize_lexically(&dir.join(target));
                if !target.strip_prefix(&root).is_ok_and(|relative| {
                    !relative
                        .components()
                        .any(|part| part.as_os_str() == "node_modules")
                }) {
                    continue;
                }
                pending.push(if target.extension().is_some_and(|ext| ext == "json") {
                    target
                } else {
                    target.join("tsconfig.json")
                });
            }
        }
    }
    projects
}

/// Workspace globs from the root `package.json` and `pnpm-workspace.yaml`.
fn patterns(root: &Path, read: ReadFile<'_>) -> Vec<String> {
    let mut found = Vec::new();
    if let Some(json) = read(&root.join("package.json"))
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
    {
        let list = match json.get("workspaces") {
            Some(serde_json::Value::Array(list)) => Some(list),
            // Yarn's { packages: [...], nohoist: [...] }.
            Some(object) => object.get("packages").and_then(|p| p.as_array()),
            None => None,
        };
        found.extend(
            list.into_iter()
                .flatten()
                .filter_map(|p| p.as_str().map(str::to_string)),
        );
    }
    if let Some(yaml) = read(&root.join("pnpm-workspace.yaml")) {
        let mut in_packages = false;
        for line in yaml.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if !line.starts_with([' ', '\t', '-']) {
                in_packages = trimmed.starts_with("packages:");
                continue;
            }
            if let (true, Some(item)) = (in_packages, trimmed.strip_prefix('-')) {
                let item = item.split(" #").next().unwrap_or("").trim();
                found.push(item.trim_matches(|c| c == '"' || c == '\'').to_string());
            }
        }
    }
    found.retain(|p| !p.is_empty() && !p.starts_with('!'));
    found
}

/// The directories a workspace glob (`packages/*`, `apps/**`, `tools/cli`)
/// matches.
fn expand(root: &Path, pattern: &str, list_dirs: ListDirs<'_>) -> Vec<PathBuf> {
    let mut current = vec![root.to_path_buf()];
    for segment in pattern.trim_start_matches("./").split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        let mut next = Vec::new();
        for dir in &current {
            match segment {
                "**" => {
                    let mut frontier = vec![dir.clone()];
                    next.push(dir.clone());
                    for _ in 0..MAX_GLOB_DEPTH {
                        let mut deeper = Vec::new();
                        for d in &frontier {
                            for child in list_dirs(d) {
                                if child.file_name().is_some_and(|n| n != "node_modules") {
                                    deeper.push(child);
                                }
                            }
                        }
                        next.extend(deeper.iter().cloned());
                        frontier = deeper;
                    }
                }
                _ if segment.contains('*') => {
                    for child in list_dirs(dir) {
                        let name = child.file_name().map(|n| n.to_string_lossy().to_string());
                        if name.is_some_and(|n| n != "node_modules" && glob_match(segment, &n)) {
                            next.push(child);
                        }
                    }
                }
                _ => next.push(dir.join(segment)),
            }
        }
        current = next;
    }
    current
}

/// `*` matches any run of characters, within one path segment.
fn glob_match(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !name.starts_with(first) || name.len() < first.len() + last.len() || !name.ends_with(last) {
        return false;
    }
    let mut rest = &name[first.len()..name.len() - last.len()];
    for part in &parts[1..parts.len() - 1] {
        match rest.find(part) {
            Some(at) => rest = &rest[at + part.len()..],
            None => return false,
        }
    }
    true
}

/// Paths (relative to the package directory, without an extension) to try
/// for `subpath` of a package, most likely first: what its `package.json`
/// points at, then the same path under `src/` when it points at build
/// output (`dist/`, `lib/`, …) that may not exist yet, then `src/index` and
/// `index`.
pub(crate) fn entry_candidates(
    dir: &Path,
    subpath: &str,
    read: ReadFile<'_>,
    layout: Option<&BuildLayout>,
) -> Vec<String> {
    let manifest = read(&dir.join("package.json"))
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    let mut targets: Vec<String> = Vec::new();
    if let Some(json) = &manifest {
        let key = if subpath.is_empty() {
            ".".to_string()
        } else {
            format!("./{subpath}")
        };
        let exported = match json.get("exports") {
            Some(serde_json::Value::String(target)) if subpath.is_empty() => {
                Some(serde_json::Value::String(target.clone()))
            }
            Some(serde_json::Value::Object(map)) if map.keys().all(|k| k.starts_with('.')) => {
                map.get(&key).cloned()
            }
            // { "import": …, "require": … } is the "." entry.
            Some(serde_json::Value::Object(map)) if subpath.is_empty() => {
                Some(serde_json::Value::Object(map.clone()))
            }
            _ => None,
        };
        if let Some(exported) = exported {
            collect_targets(&exported, &mut targets);
        }
        if subpath.is_empty() {
            for field in ["source", "module", "main", "types", "typings"] {
                if let Some(target) = json.get(field).and_then(|v| v.as_str()) {
                    targets.push(target.to_string());
                }
            }
        }
    }
    if !subpath.is_empty() {
        targets.push(subpath.to_string());
    }

    let mut candidates: Vec<String> = Vec::new();
    let mut push = |candidate: String| {
        if !candidate.is_empty() && !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    };
    for target in &targets {
        let plain = strip_extension(target.trim_start_matches("./"));
        push(plain.clone());
        if let Some(source) = source_of_build_target(dir, target, layout) {
            push(source);
        }
        if !subpath.is_empty() {
            push(format!("src/{plain}"));
        }
    }
    if subpath.is_empty() {
        push("src/index".to_string());
        push("index".to_string());
    }
    candidates
}

/// Every path string in an `exports` entry, conditions in order.
fn collect_targets(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::String(target) => out.push(target.clone()),
        serde_json::Value::Object(map) => {
            for condition in map.values() {
                collect_targets(condition, out);
            }
        }
        serde_json::Value::Array(list) => {
            for item in list {
                collect_targets(item, out);
            }
        }
        _ => {}
    }
}

/// The selected root export of a package named exactly by its own specifier.
/// Keep condition order as written, not the order of a serde_json map.
pub(crate) fn self_export_target(
    manifest: &str,
    specifier: &str,
    conditions: &[String],
) -> Option<String> {
    use jsonc_parser::ast::Value;

    fn select<'a, 'src>(value: &'a Value<'src>, conditions: &[String]) -> Option<&'a Value<'src>> {
        match value {
            Value::Object(map) => map.properties.iter().find_map(|entry| {
                let name = entry.name.as_str();
                (name == "default" || conditions.iter().any(|condition| condition == name))
                    .then(|| select(&entry.value, conditions))
                    .flatten()
            }),
            Value::Array(array) => array
                .elements
                .iter()
                .find_map(|item| select(item, conditions))
                .or(Some(value)),
            // An explicit null blocks the export. It isn't the same as a
            // condition object that didn't match.
            _ => Some(value),
        }
    }

    let value = jsonc_parser::parse_to_ast(
        manifest.trim_start_matches('\u{feff}'),
        &Default::default(),
        &jsonc_parser::ParseOptions {
            allow_comments: false,
            allow_loose_object_property_names: false,
            allow_trailing_commas: false,
        },
    )
    .ok()?
    .value?;
    let package = value.as_object()?;
    if package.get_string("name")?.value != specifier {
        return None;
    }
    let exports = &package.get("exports")?.value;
    let entry = match exports.as_object() {
        Some(map)
            if map
                .properties
                .iter()
                .any(|entry| entry.name.as_str().starts_with('.')) =>
        {
            &map.get(".")?.value
        }
        _ => exports,
    };
    let Value::StringLit(target) = select(entry, conditions)? else {
        return None;
    };
    let target = target.value.as_ref();
    let relative = target.strip_prefix("./")?;
    (!relative.contains(['\\', '%', '*', '?', '#'])
        && relative.split('/').all(|part| {
            !matches!(part, "" | "." | "..") && !part.eq_ignore_ascii_case("node_modules")
        }))
    .then(|| target.to_string())
}

fn strip_extension(path: &str) -> String {
    for extension in [
        ".d.ts", ".d.mts", ".d.cts", ".js", ".mjs", ".cjs", ".jsx", ".ts", ".mts", ".cts", ".tsx",
    ] {
        if let Some(stripped) = path.strip_suffix(extension) {
            return stripped.to_string();
        }
    }
    path.to_string()
}

/// Explicit output-to-source directory pairs, relative to the package.
#[derive(Clone, Default)]
pub(crate) struct BuildLayout(Vec<(PathBuf, PathBuf)>);

impl BuildLayout {
    pub(crate) fn read(dir: &Path, read: ReadFile<'_>) -> Self {
        let mut pairs = Vec::new();
        // A package may keep its emit options in a separate build config
        // (e.g. ky's tsconfig.dist.json) rather than its editor config.
        for file in ["tsconfig.json", "tsconfig.dist.json"] {
            let Some(text) = read(&dir.join(file)) else {
                continue;
            };
            let Ok(Some(config)) = jsonc_parser::parse_to_serde_value(
                text.trim_start_matches('\u{feff}'),
                &jsonc_parser::ParseOptions::default(),
            ) else {
                continue;
            };
            let options = &config["compilerOptions"];
            let (Some(root), Some(out)) = (options["rootDir"].as_str(), options["outDir"].as_str())
            else {
                continue;
            };
            let root = normalize_lexically(&dir.join(root));
            let out = normalize_lexically(&dir.join(out));
            if root != out && root.starts_with(dir) && out.starts_with(dir) {
                pairs.push((out, root));
            }
        }
        Self(pairs)
    }

    fn source_target(&self, dir: &Path, target: &str) -> Option<String> {
        let target = normalize_lexically(&dir.join(target));
        self.0.iter().find_map(|(out, root)| {
            let rest = target.strip_prefix(out).ok()?;
            let source = root.join(rest);
            Some(source.strip_prefix(dir).ok()?.to_str()?.replace('\\', "/"))
        })
    }
}

/// Where a build target comes from (relative to the package), first using
/// an explicit TypeScript layout and otherwise the conventional folders.
pub(crate) fn source_of_build_target(
    dir: &Path,
    target: &str,
    layout: Option<&BuildLayout>,
) -> Option<String> {
    source_target(dir, target, layout).map(|source| strip_extension(&source))
}

/// Like `source_of_build_target`, but leaves the extension in place for
/// matching wildcard patterns against the emitted forms of a source file.
pub(crate) fn source_target(
    dir: &Path,
    target: &str,
    layout: Option<&BuildLayout>,
) -> Option<String> {
    let target = target.trim_start_matches("./");
    if let Some(source) = layout.and_then(|layout| layout.source_target(dir, target)) {
        return Some(source);
    }
    let twin = source_twin(target);
    (!twin.is_empty()).then_some(twin)
}

/// Normalize a path or export pattern without consulting the filesystem.
pub(crate) fn normalize_lexically(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// `dist/index` -> `src/index`: where build output usually comes from.
fn source_twin(path: &str) -> String {
    let mut segments = path.splitn(2, '/');
    let first = segments.next().unwrap_or("");
    let rest = segments.next().unwrap_or("");
    let build_dir = matches!(
        first,
        "dist" | "lib" | "build" | "out" | "esm" | "cjs" | "es" | "module" | "types"
    );
    match (build_dir, rest.is_empty()) {
        (true, false) => {
            // dist/esm/index -> src/index
            let rest = rest
                .strip_prefix("esm/")
                .or_else(|| rest.strip_prefix("cjs/"))
                .unwrap_or(rest);
            format!("src/{rest}")
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn tree(files: &[(&str, &str)]) -> HashMap<PathBuf, String> {
        files
            .iter()
            .map(|(path, text)| (PathBuf::from(path), text.to_string()))
            .collect()
    }

    fn dirs_of(files: &HashMap<PathBuf, String>, dir: &Path) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = files
            .keys()
            .filter_map(|path| {
                let rest = path.strip_prefix(dir).ok()?;
                let first = rest.components().next()?;
                (rest.components().count() > 1).then(|| dir.join(first))
            })
            .collect();
        found.sort();
        found.dedup();
        found
    }

    #[test]
    fn npm_and_pnpm_workspaces() {
        let files = tree(&[
            (
                "/r/package.json",
                r#"{ "workspaces": ["packages/*", "apps/web"] }"#,
            ),
            (
                "/r/pnpm-workspace.yaml",
                "packages:\n  - 'tools/**'\n  - \"!**/test\"\n",
            ),
            ("/r/packages/ui/package.json", r#"{ "name": "@acme/ui" }"#),
            (
                "/r/packages/ui-kit/package.json",
                r#"{ "name": "@acme/ui-kit" }"#,
            ),
            ("/r/apps/web/package.json", r#"{ "name": "web" }"#),
            ("/r/tools/x/cli/package.json", r#"{ "name": "cli" }"#),
        ]);
        let read = |p: &Path| files.get(p).cloned();
        let list = |p: &Path| dirs_of(&files, p);
        let packages = WorkspacePackages::discover(Path::new("/r"), &read, &list, true);
        assert_eq!(
            packages.find("@acme/ui"),
            Some((Path::new("/r/packages/ui"), ""))
        );
        assert_eq!(
            packages.find("@acme/ui-kit/button"),
            Some((Path::new("/r/packages/ui-kit"), "button"))
        );
        assert_eq!(packages.find("web"), Some((Path::new("/r/apps/web"), "")));
        assert_eq!(
            packages.find("cli"),
            Some((Path::new("/r/tools/x/cli"), ""))
        );
        assert_eq!(packages.find("@acme/uix"), None);
        assert_eq!(packages.find("react"), None);
    }

    #[test]
    fn entry_falls_back_from_build_output_to_source() {
        let files = tree(&[(
            "/p/package.json",
            r#"{ "main": "dist/index.js", "exports": { ".": { "import": "./dist/esm/index.mjs" }, "./button": "./dist/button.js" } }"#,
        )]);
        let read = |p: &Path| files.get(p).cloned();
        assert_eq!(
            entry_candidates(Path::new("/p"), "", &read, None),
            ["dist/esm/index", "src/index", "dist/index", "index"]
        );
        assert_eq!(
            entry_candidates(Path::new("/p"), "button", &read, None),
            ["dist/button", "src/button", "src/dist/button", "button"]
        );
        assert!(glob_match("ui-*", "ui-kit"));
        assert!(!glob_match("ui-*", "core"));
    }
}
