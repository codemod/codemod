//! When Cargo cannot resolve the workspace offline, give rust-analyzer a
//! source-only project with the crate roots and explicitly declared local edges.
//! Rust name resolution still happens in rust-analyzer, not by matching names.

use cargo_toml::{Manifest, Product};
use ra_ap_project_model::{ProjectJson, ProjectJsonData, Sysroot};
use serde_json::{json, Value};
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::workspace::{abs, SKIPPED_DIRS};

pub(crate) fn project(
    manifest: &Path,
    sysroot: Option<&Sysroot>,
    extended: bool,
    nested_target: Option<&Path>,
) -> Option<ProjectJson> {
    let start = manifest.parent()?.canonicalize().ok()?;
    let (root, workspace) = workspace_for(&start)?;
    let base = abs(&root)?;
    let (members, excluded) = workspace
        .workspace
        .as_ref()
        .map(|ws| (expand(&root, &ws.members), expand(&root, &ws.exclude)))
        .unwrap_or_default();

    let mut todo = vec![root.clone(), start];
    todo.extend(members);
    let mut seen = BTreeSet::new();
    let mut packages = BTreeMap::new();
    while let Some(dir) = todo.pop() {
        if dir.to_str().is_none()
            || !(dir.starts_with(&root)
                || nested_target.is_some_and(|scope| dir.starts_with(scope)))
            || excluded.iter().any(|path| dir.starts_with(path))
            || !seen.insert(dir.clone())
        {
            continue;
        }
        let path = dir.join("Cargo.toml");
        let Some(mut package) = read(&path) else {
            continue;
        };
        // A nested workspace can refer to a sibling package by path. Read
        // its inherited fields from its own workspace, not the nested one.
        let other_workspace = (!dir.starts_with(&root))
            .then(|| workspace_for(&dir))
            .flatten();
        let owning_workspace = if dir.starts_with(&root) {
            (dir != root && workspace.workspace.is_some()).then_some((&workspace, root.as_path()))
        } else {
            other_workspace
                .as_ref()
                .filter(|(owner, manifest)| *owner != dir && manifest.workspace.is_some())
                .map(|(owner, manifest)| (manifest, owner.as_path()))
        };
        if package.package.is_none()
            || package
                .complete_from_path_and_workspace(&path, owning_workspace)
                .is_err()
        {
            continue;
        }
        // Follow explicit local edges, not every package in the parent workspace.
        todo.extend(
            package
                .dependencies
                .values()
                .chain(
                    extended
                        .then(|| package.dev_dependencies.values())
                        .into_iter()
                        .flatten(),
                )
                .filter_map(|dep| dep.detail())
                .filter_map(|dep| dir.join(dep.path.as_ref()?).canonicalize().ok()),
        );
        packages.insert(dir, package);
    }

    // Allocate crate IDs first, so dependency edges work in both sort orders.
    let mut crates = Vec::new();
    let mut libraries = BTreeMap::new();
    let mut targets = Vec::new();
    for (dir, manifest) in &packages {
        let pkg = manifest.package();
        let cfg: Vec<_> = if extended {
            default_features(manifest)
                .into_iter()
                .map(|name| format!("feature={name:?}"))
                .collect()
        } else {
            Vec::new()
        };
        for (target, kind) in products(manifest) {
            let Some(name) = target.name.as_ref() else {
                continue;
            };
            let Some(source) = target.path.as_ref().map(|path| dir.join(path)) else {
                continue;
            };
            if !source.is_file() || source.to_str().is_none() {
                continue;
            }
            let display_name = name.replace('-', "_");
            if kind == "lib" {
                libraries.insert(dir, (crates.len(), display_name.clone()));
            }
            crates.push(json!({
                "display_name": display_name,
                "root_module": source,
                "edition": target.edition.unwrap_or_else(|| pkg.edition()).to_string(),
                "is_workspace_member": true,
                "cfg": cfg,
                "is_proc_macro": target.proc_macro || target.crate_type.iter().any(|t| t == "proc-macro"),
                "build": {"label": name, "build_file": dir.join("Cargo.toml"), "target_kind": kind},
                "env": {"CARGO_MANIFEST_DIR": dir, "CARGO_PKG_NAME": pkg.name()},
                "deps": [],
            }));
            targets.push((dir, manifest, kind));
        }
    }

    for (krate, (dir, manifest, kind)) in crates.iter_mut().zip(targets) {
        let mut deps = BTreeMap::new();
        if kind != "lib" {
            if let Some((id, name)) = libraries.get(dir) {
                deps.insert(name.clone(), Some(*id));
            }
        }
        // In the manifest fallback, examples, benchmarks and integration
        // tests are separate targets. Never expose their dev-deps to the
        // production library or binaries.
        let dev_deps = (extended && kind == "test")
            .then_some(&manifest.dev_dependencies)
            .into_iter()
            .flatten();
        for (key, dep) in manifest.dependencies.iter().chain(dev_deps) {
            let Some(dep) = dep.detail().filter(|dep| !dep.optional) else {
                continue;
            };
            let Some(path) = dep
                .path
                .as_ref()
                .and_then(|path| dir.join(path).canonicalize().ok())
            else {
                continue;
            };
            let Some((id, lib_name)) = libraries.get(&path) else {
                continue;
            };
            let actual_package = packages[&path].package().name();
            if path != *dir && actual_package == dep.package.as_deref().unwrap_or(key) {
                // With no Cargo rename, an explicit [lib].name is the extern name.
                let name = match &dep.package {
                    Some(_) => key.replace('-', "_"),
                    None => lib_name.clone(),
                };
                match deps.entry(name) {
                    Entry::Vacant(entry) => {
                        entry.insert(Some(*id));
                    }
                    // Conflicting extern names are not a sound basis for an edge.
                    Entry::Occupied(mut entry) if *entry.get() != Some(*id) => {
                        entry.insert(None);
                    }
                    Entry::Occupied(_) => {}
                }
            }
        }
        krate["deps"] = Value::Array(
            deps.into_iter()
                .filter_map(|(name, id)| Some(json!({"name": name, "crate": id?})))
                .collect(),
        );
    }

    if crates.is_empty() {
        return None;
    }
    let data: ProjectJsonData = serde_json::from_value(json!({
        "crates": crates,
        "sysroot": sysroot.and_then(Sysroot::root).map(|path| path.as_str()),
        "sysroot_src": sysroot.and_then(Sysroot::rust_lib_src_root).map(|path| path.as_str()),
    }))
    .ok()?;
    Some(ProjectJson::new(None, &base, data))
}

/// Cargo enables the `default` feature and the local features it names,
/// transitively. `dep:` entries and `dep/feature` enable pieces of another
/// crate, not same-named cfgs here. Never turn on an unrelated cfg merely
/// because its source file is available.
fn default_features(manifest: &Manifest) -> BTreeSet<&str> {
    let mut todo = vec!["default"];
    let mut enabled = BTreeSet::new();
    while let Some(name) = todo.pop() {
        if let Some(members) = manifest.features.get(name) {
            if enabled.insert(name) {
                todo.extend(members.iter().map(String::as_str));
            }
        }
    }
    enabled
}

fn products(manifest: &Manifest) -> impl Iterator<Item = (&Product, &'static str)> {
    manifest
        .lib
        .iter()
        .map(|lib| (lib, "lib"))
        .chain(manifest.bin.iter().map(|bin| (bin, "bin")))
        .chain(
            [&manifest.test, &manifest.example, &manifest.bench]
                .into_iter()
                .flatten()
                .map(|product| (product, "test")),
        )
}

fn read(path: &Path) -> Option<Manifest> {
    Manifest::from_slice(&std::fs::read(path).ok()?).ok()
}

fn workspace_for(start: &Path) -> Option<(PathBuf, Manifest)> {
    let seed = read(&start.join("Cargo.toml"))?;
    if seed.workspace.is_some() {
        return Some((start.to_path_buf(), seed));
    }
    if let Some(explicit) = seed.package.as_ref().and_then(|pkg| pkg.workspace.as_ref()) {
        let root = start.join(explicit).canonicalize().ok()?;
        let manifest = read(&root.join("Cargo.toml"))?;
        return Some((root, manifest));
    }
    for root in start.ancestors().skip(1) {
        if let Some(manifest) = read(&root.join("Cargo.toml")) {
            if let Some(workspace) = &manifest.workspace {
                if expand(root, &workspace.members).contains(start) {
                    return Some((root.to_path_buf(), manifest));
                }
                break;
            }
        }
    }
    Some((start.to_path_buf(), seed))
}

fn expand(root: &Path, patterns: &[String]) -> BTreeSet<PathBuf> {
    let Some(prefix) = root.to_str().map(glob::Pattern::escape) else {
        return BTreeSet::new();
    };
    patterns
        .iter()
        .filter_map(|pat| glob::glob(&format!("{prefix}/{pat}")).ok())
        .flatten()
        .filter_map(|path| path.ok()?.canonicalize().ok())
        .filter(|path| {
            path.strip_prefix(root).is_ok_and(|relative| {
                !relative
                    .iter()
                    .any(|part| part.to_str().is_some_and(|s| SKIPPED_DIRS.contains(&s)))
            })
        })
        .collect()
}
