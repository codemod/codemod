//! `pnpm-lock.yaml`, v5 to v9. Importers are the workspaces; v9 keeps
//! resolved edges in `snapshots` (keys carry a `(peer)` suffix) and declared
//! ranges and peers in `packages`; v5 and v6 keep both in `packages`. Peer
//! and patch suffixes (`(react@18.2.0)`, `(patch_hash=...)`, nested
//! `(a@1(b@2))`, or v5's `_react@18.2.0`) are dropped, so every copy of a
//! package is one `name@version` node.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use serde_yaml::Value;

use super::{
    package_json, package_json_version, split_name_version, yaml_pairs, yaml_string, ReadFile,
};
use crate::model::{join, Ecosystem, Graph, Kind};

const SECTIONS: [(&str, Kind); 3] = [
    ("dependencies", Kind::Prod),
    ("devDependencies", Kind::Dev),
    ("optionalDependencies", Kind::Optional),
];

pub fn parse(text: &str, read: ReadFile) -> Result<Graph, String> {
    let doc = project_document(text)?;
    let mut graph = Graph::from_lockfile("pnpm-lock.yaml");
    let mapping = |field: &str| {
        doc.get(field)
            .and_then(Value::as_mapping)
            .cloned()
            .unwrap_or_default()
    };
    let mut importers = mapping("importers");
    // A project that is not a workspace (pnpm 8, lockfile 6.0) keeps its
    // dependencies at the top level instead of under `importers`.
    if importers.is_empty() {
        let mut root = serde_yaml::Mapping::new();
        for field in SECTIONS
            .iter()
            .map(|(field, _)| *field)
            .chain(["specifiers"])
        {
            if let Some(section) = doc.get(field) {
                root.insert(Value::String(field.into()), section.clone());
            }
        }
        if !root.is_empty() {
            importers.insert(Value::String(".".into()), Value::Mapping(root));
        }
    }
    let snapshots = mapping("snapshots");
    let packages = mapping("packages");

    // Workspaces first, so `link:` versions resolve to them.
    let mut workspaces: HashMap<String, usize> = HashMap::new();
    for path in importers.keys().filter_map(yaml_string) {
        let package = read(&manifest(&path));
        let name = package
            .as_deref()
            .and_then(|text| package_json(text).0)
            .unwrap_or_else(|| format!("<{path}>"));
        // pnpm-lock.yaml keeps no workspace versions; package.json does.
        let version = package
            .as_deref()
            .and_then(package_json_version)
            .unwrap_or_else(|| super::UNVERSIONED.to_string());
        let id = graph.workspace(Ecosystem::Npm, &name, &version, &path);
        workspaces.insert(path, id);
    }
    for key in snapshots
        .keys()
        .chain(packages.keys())
        .filter_map(yaml_string)
    {
        if let Some((name, version)) = package_key(&key) {
            graph.node(Ecosystem::Npm, name, version);
        }
    }

    let target = |graph: &Graph, from_dir: &str, name: &str, version: &str| -> Option<usize> {
        if let Some(link) = version.strip_prefix("link:") {
            return workspaces.get(&join(from_dir, link)).copied();
        }
        // A v5 alias is the package's key: "/realname/1.0.0_peer@1.0.0".
        if version.starts_with('/') {
            let (real, version) = package_key(version)?;
            return graph.find(Ecosystem::Npm, real, version);
        }
        let version = strip_peers(version);
        // An alias resolves to "realname@version".
        match split_name_version(version) {
            Some((real, version)) if version.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                graph.find(Ecosystem::Npm, real, version)
            }
            _ => graph.find(Ecosystem::Npm, name, version),
        }
    };

    for (path, sections) in &importers {
        let Some(path) = yaml_string(path) else {
            continue;
        };
        let Some(&from) = workspaces.get(&path) else {
            continue;
        };
        for (field, kind) in SECTIONS {
            for (name, spec) in sections
                .get(field)
                .and_then(Value::as_mapping)
                .into_iter()
                .flatten()
            {
                let name = yaml_string(name).unwrap_or_default();
                // `{ specifier, version }`, or (lockfile 5) the version alone,
                // with its range under `specifiers`.
                let range = spec.get("specifier").and_then(yaml_string).or_else(|| {
                    sections
                        .get("specifiers")
                        .and_then(|specifiers| specifiers.get(name.as_str()))
                        .and_then(yaml_string)
                });
                let version = spec
                    .get("version")
                    .and_then(yaml_string)
                    .or_else(|| yaml_string(spec))
                    .unwrap_or_default();
                let to = target(&graph, &path, &name, &version);
                graph.edge(from, to, &name, range, kind);
            }
        }
        // Importers do not record peer ranges; the workspace's package.json does.
        if let Some(text) = read(&manifest(&path)) {
            for (name, range, kind) in package_json(&text).1 {
                if kind == Kind::Peer {
                    graph.edge(from, None, &name, Some(range), Kind::Peer);
                }
            }
        }
    }

    // v9: resolved edges in snapshots, declared ranges in packages.
    // v6: `packages` holds resolved versions only, so the range stays unknown.
    // Both list the peers a copy was installed with among its dependencies:
    // those become resolved peer edges, with the peer's declared range. An
    // optional dependency stays optional, even when also declared as a peer.
    let mut resolved_peers: HashSet<(usize, String)> = HashSet::new();
    let resolved_edges = if snapshots.is_empty() {
        &packages
    } else {
        &snapshots
    };
    for (key, entry) in resolved_edges {
        let key = yaml_string(key).unwrap_or_default();
        let Some((name, version)) = package_key(&key) else {
            continue;
        };
        let Some(from) = graph.find(Ecosystem::Npm, name, version) else {
            continue;
        };
        let package = if snapshots.is_empty() {
            Some(entry)
        } else {
            packages
                .get(Value::String(format!("{name}@{version}")))
                .or_else(|| packages.get(Value::String(key.clone())))
        };
        let declared: HashMap<String, String> = if snapshots.is_empty() {
            HashMap::new()
        } else {
            package
                .map(|package| {
                    yaml_pairs(package.get("dependencies"))
                        .into_iter()
                        .chain(yaml_pairs(package.get("optionalDependencies")))
                        .collect()
                })
                .unwrap_or_default()
        };
        let peers: HashMap<String, String> = package
            .map(|package| {
                yaml_pairs(package.get("peerDependencies"))
                    .into_iter()
                    .collect()
            })
            .unwrap_or_default();
        for (field, kind) in [
            ("dependencies", Kind::Prod),
            ("optionalDependencies", Kind::Optional),
        ] {
            for (dependency, version) in yaml_pairs(entry.get(field)) {
                let to = target(&graph, ".", &dependency, &version);
                match peers.get(&dependency) {
                    Some(range) if kind == Kind::Prod && !declared.contains_key(&dependency) => {
                        graph.edge(from, to, &dependency, Some(range.clone()), Kind::Peer);
                        resolved_peers.insert((from, dependency));
                    }
                    _ => {
                        let range = declared.get(&dependency).cloned();
                        graph.edge(from, to, &dependency, range, kind);
                    }
                }
            }
        }
    }
    for (key, entry) in &packages {
        let key = yaml_string(key).unwrap_or_default();
        let Some(from) = package_key(&key).and_then(|(n, v)| graph.find(Ecosystem::Npm, n, v))
        else {
            continue;
        };
        for (name, range) in yaml_pairs(entry.get("peerDependencies")) {
            if !resolved_peers.contains(&(from, name.clone())) {
                graph.edge(from, None, &name, Some(range), Kind::Peer);
            }
        }
    }
    Ok(graph)
}

/// A `packages` or `snapshots` key as name and version, without peer or
/// patch suffixes: `name@1.0.0(peer@1.0.0)` (v9), `/name@1.0.0(peer@1.0.0)`
/// (v6) or `/name/1.0.0_peer@1.0.0` (v5); scoped names keep their scope.
fn package_key(key: &str) -> Option<(&str, &str)> {
    let path = key.strip_prefix('/').unwrap_or(key);
    // In a v6+ key the name holds at most the scope's `/`; v5 puts one
    // between the name and the version.
    let name_end = if path.starts_with('@') {
        path.find('/')
            .and_then(|scope| path[scope + 1..].find(['/', '@']).map(|at| scope + 1 + at))
    } else {
        path.find(['/', '@'])
    }?;
    let (name, rest) = path.split_at(name_end);
    if rest.starts_with('@') {
        return split_name_version(key).map(|(name, version)| (name, strip_peers(version)));
    }
    // A v5 registry version starts with a digit; a key such as
    // `github.com/user/repo/sha` names no registry package.
    let version = strip_peers(&rest[1..]);
    (!name.is_empty() && version.starts_with(|c: char| c.is_ascii_digit()))
        .then_some((name, version))
}

/// A resolved version without its peer or patch suffix: `(...)` from v6
/// on, and v5's `_...` after a semver version (which never holds `_`).
fn strip_peers(version: &str) -> &str {
    let version = version.split('(').next().unwrap_or(version);
    if version.starts_with(|c: char| c.is_ascii_digit()) {
        version.split('_').next().unwrap_or(version)
    } else {
        version
    }
}

fn manifest(dir: &str) -> String {
    join(dir, "package.json")
}

/// pnpm 10 can prepend a document for its own package-manager dependencies;
/// the project lock is the last document whose importers declare
/// dependencies (Grepkon's rule), or the last document.
fn project_document(text: &str) -> Result<Value, String> {
    let mut documents = Vec::new();
    for document in serde_yaml::Deserializer::from_str(text) {
        documents.push(Value::deserialize(document).map_err(|e| e.to_string())?);
    }
    let declares = |doc: &Value| {
        doc.get("importers")
            .and_then(Value::as_mapping)
            .is_some_and(|importers| {
                importers.values().any(|importer| {
                    SECTIONS
                        .iter()
                        .any(|(section, _)| importer.get(*section).is_some())
                })
            })
    };
    let index = documents
        .iter()
        .rposition(declares)
        .or_else(|| documents.len().checked_sub(1))
        .ok_or("the file is empty")?;
    Ok(documents.swap_remove(index))
}
