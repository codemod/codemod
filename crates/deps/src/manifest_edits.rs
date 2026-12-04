//! Manifest edits over a [`Project`]: set, add, remove and rename
//! declarations where they are declared, following `catalog:` refs into
//! their catalogs and leaving `workspace:` refs and ranges that do not come
//! from the registry (paths, links, git, URLs) alone. The root's overrides
//! (npm and bun `overrides`, Yarn `resolutions`, `pnpm.overrides`, and
//! pnpm-workspace.yaml's `overrides`) follow the edit. Pure over file texts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::edit;
use crate::model::Kind;
use crate::project::{section, Project, SECTIONS};

/// One requested change to one declaration.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Change {
    /// Set the range of a declaration that exists.
    Set {
        dir: String,
        kind: Kind,
        name: String,
        range: String,
        /// The package dirs the edit is limited to (`in`); none for every
        /// package. A shared catalog entry is set only when every member
        /// package that uses it is in scope.
        #[serde(default)]
        scope: Option<Vec<String>>,
    },
    /// Declare a dependency (or set its range when already declared there).
    Add {
        dir: String,
        kind: Kind,
        name: String,
        range: String,
    },
    Remove {
        dir: String,
        kind: Kind,
        name: String,
    },
    Rename {
        dir: String,
        kind: Kind,
        from: String,
        to: String,
        #[serde(default)]
        range: Option<String>,
    },
    /// Set a script's command in package.json `scripts` (added when missing).
    SetScript {
        dir: String,
        name: String,
        command: String,
    },
    /// Remove a script from package.json `scripts`.
    RemoveScript { dir: String, name: String },
    /// Bring the root's overrides of `name` along with an edit of it.
    Overrides {
        name: String,
        action: OverrideAction,
        /// For a rename: the new name.
        #[serde(default)]
        to: Option<String>,
        /// For a set, the range; none when the edit gave no single range
        /// (the overrides are only reported). For a rename, the new range.
        #[serde(default)]
        range: Option<String>,
        /// The edit was limited to some packages: the root's overrides are
        /// reported, not edited.
        #[serde(default)]
        scoped: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverrideAction {
    Set,
    Remove,
    Rename,
}

/// What an edit changed.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Edit {
    pub file: String,
    /// The package's dir; none for a catalog entry.
    pub package: Option<String>,
    pub name: String,
    /// The section's kind, "catalog", "override", or "script" for a script
    /// (`name` is the script, `from` and `to` its commands).
    pub kind: String,
    pub from: Option<String>,
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renamed_from: Option<String>,
}

/// A declaration a change left alone, and why.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    pub file: String,
    pub package: String,
    pub name: String,
    pub kind: String,
    pub range: String,
    /// "workspace": a `workspace:` ref points at one of the repository's own
    /// packages, so its range is not set and it is not renamed.
    /// "protocol": the range is not from the registry (`file:`, `link:`,
    /// git, a URL), so it is not set. "catalog": the edit is limited to some
    /// packages and the catalog entry is shared with others. "override": an
    /// override of the package that is not edited (a nested or selector key,
    /// a reference, or the edit is limited to some packages).
    pub reason: String,
}

/// Files the changes may touch: the manifests of their packages and the
/// files that define catalogs.
pub fn files(project: &Project, changes: &[Change]) -> Vec<String> {
    let mut files: Vec<String> = changes
        .iter()
        .map(|change| {
            let dir = match change {
                Change::Set { dir, .. }
                | Change::Add { dir, .. }
                | Change::Remove { dir, .. }
                | Change::Rename { dir, .. }
                | Change::SetScript { dir, .. }
                | Change::RemoveScript { dir, .. } => dir.as_str(),
                Change::Overrides { .. } => ".",
            };
            manifest_path(dir)
        })
        .chain(project.catalogs.iter().map(|catalog| catalog.file.clone()))
        .collect();
    if changes
        .iter()
        .any(|change| matches!(change, Change::Overrides { .. }))
    {
        files.push(PNPM_WORKSPACE.to_string());
    }
    files.sort();
    files.dedup();
    files
}

const PNPM_WORKSPACE: &str = "pnpm-workspace.yaml";

/// Whether a range points somewhere other than the registry: a path, a
/// link, git, a URL or another registry (`jsr:`). Such a range is not set.
pub fn non_registry(range: &str) -> bool {
    const PREFIXES: [&str; 17] = [
        "file:",
        "link:",
        "portal:",
        "patch:",
        "exec:",
        "git:",
        "git+",
        "github:",
        "gitlab:",
        "bitbucket:",
        "gist:",
        "http://",
        "https://",
        "jsr:",
        "./",
        "../",
        "~/",
    ];
    let range = range.trim();
    if PREFIXES.iter().any(|prefix| range.starts_with(prefix)) || range.starts_with('/') {
        return true;
    }
    // GitHub's `owner/repo` shorthand, with an optional `#ref`.
    let path = range.split('#').next().unwrap_or_default();
    let parts: Vec<&str> = path.split('/').collect();
    !range.starts_with('@')
        && !range.contains(char::is_whitespace)
        && parts.len() == 2
        && parts.iter().all(|part| !part.is_empty())
}

fn manifest_path(dir: &str) -> String {
    if dir == "." || dir.is_empty() {
        "package.json".into()
    } else {
        format!("{dir}/package.json")
    }
}

/// What [`apply`] gives: the files' new texts, what changed, and what it
/// left alone.
pub type Applied = (BTreeMap<String, String>, Vec<Edit>, Vec<Skipped>);

/// The files' texts after the changes, and what changed. `texts` holds the
/// current text of every file [`files`] names that exists.
pub fn apply(
    project: &Project,
    changes: &[Change],
    texts: &BTreeMap<String, String>,
) -> Result<Applied, String> {
    let mut out = texts.clone();
    let mut edits = Vec::new();
    let mut skipped = Vec::new();
    let skip = |skipped: &mut Vec<Skipped>,
                dir: &str,
                kind: Kind,
                name: &str,
                range: &str,
                reason: &str| {
        skipped.push(Skipped {
            file: manifest_path(dir),
            package: dir.to_string(),
            name: name.to_string(),
            kind: kind.as_str().to_string(),
            range: range.to_string(),
            reason: reason.to_string(),
        })
    };
    let text_of = |out: &BTreeMap<String, String>, file: &str| -> Result<String, String> {
        out.get(file)
            .cloned()
            .ok_or_else(|| format!("cannot read {file}"))
    };
    let declared = |dir: &str, kind: Kind, name: &str| -> Option<String> {
        project
            .packages
            .iter()
            .find(|p| p.dir == dir)?
            .declarations
            .iter()
            .find(|d| d.kind == kind && d.name == name)
            .map(|d| d.range.clone())
    };
    // Catalog entries already set, so a catalog shared by many packages is edited once.
    let mut catalog_done: Vec<(String, String, String)> = Vec::new();

    for change in changes {
        match change {
            Change::Set {
                dir,
                kind,
                name,
                range,
                scope,
            } => {
                let Some(current) = declared(dir, *kind, name) else {
                    continue;
                };
                if current.starts_with("workspace:") {
                    skip(&mut skipped, dir, *kind, name, &current, "workspace");
                    continue;
                }
                if current.starts_with("catalog:") {
                    let catalog = project.catalog(&current).ok_or_else(|| {
                        format!("{name} in {dir} uses {current}, which no catalog defines")
                    })?;
                    // Limited to some packages, a shared entry is left: setting it
                    // would change the packages outside the scope too.
                    if let Some(scope) = scope {
                        let shared = project.packages.iter().any(|p| {
                            p.member
                                && !scope.contains(&p.dir)
                                && p.declarations.iter().any(|d| {
                                    d.name == *name
                                        && project.catalog(&d.range).is_some_and(|c| {
                                            c.name == catalog.name && c.file == catalog.file
                                        })
                                })
                        });
                        if shared {
                            skip(&mut skipped, dir, *kind, name, &current, "catalog");
                            continue;
                        }
                    }
                    let key = (catalog.file.clone(), catalog.name.clone(), name.clone());
                    if catalog_done.contains(&key) {
                        continue;
                    }
                    catalog_done.push(key);
                    let text = text_of(&out, &catalog.file)?;
                    let (edited, old) = set_catalog(&text, catalog, name, range)?;
                    if old.as_deref() != Some(range.as_str()) {
                        // Entries that alias this one's anchor follow it.
                        let followers = if catalog.file.ends_with(".json") {
                            Vec::new()
                        } else {
                            changed_entries(&text, &edited, &catalog.name, name)
                        };
                        out.insert(catalog.file.clone(), edited);
                        edits.push(Edit {
                            file: catalog.file.clone(),
                            package: None,
                            name: name.clone(),
                            kind: "catalog".into(),
                            from: old,
                            to: Some(range.clone()),
                            renamed_from: None,
                        });
                        for (entry, from, to) in followers {
                            edits.push(Edit {
                                file: catalog.file.clone(),
                                package: None,
                                name: entry,
                                kind: "catalog".into(),
                                from,
                                to,
                                renamed_from: None,
                            });
                        }
                    }
                    continue;
                }
                if non_registry(&current) {
                    skip(&mut skipped, dir, *kind, name, &current, "protocol");
                    continue;
                }
                // An alias keeps its target: npm:other@^1 becomes npm:other@<range>.
                let range = match current.strip_prefix("npm:") {
                    Some(alias) if !range.starts_with("npm:") => {
                        match alias.get(1..).and_then(|r| r.find('@')) {
                            Some(at) => format!("npm:{}@{range}", &alias[..at + 1]),
                            None => range.clone(),
                        }
                    }
                    _ => range.clone(),
                };
                if range == current {
                    continue;
                }
                let file = manifest_path(dir);
                let text = text_of(&out, &file)?;
                let section = section(*kind).ok_or("no package.json section for that kind")?;
                let (edited, old) = edit::json_set(&text, &[section], name, &range, &[])
                    .map_err(|e| format!("{file}: {e}"))?;
                out.insert(file.clone(), edited);
                edits.push(Edit {
                    file,
                    package: Some(dir.clone()),
                    name: name.clone(),
                    kind: kind.as_str().into(),
                    from: old,
                    to: Some(range),
                    renamed_from: None,
                });
            }
            Change::Add {
                dir,
                kind,
                name,
                range,
            } => {
                if let Some(current) = declared(dir, *kind, name) {
                    if current.starts_with("workspace:") {
                        skip(&mut skipped, dir, *kind, name, &current, "workspace");
                        continue;
                    }
                    if non_registry(&current) && !non_registry(range) {
                        skip(&mut skipped, dir, *kind, name, &current, "protocol");
                        continue;
                    }
                }
                let file = manifest_path(dir);
                let text = text_of(&out, &file)?;
                let section = section(*kind).ok_or("no package.json section for that kind")?;
                let after: Vec<&str> = SECTIONS.iter().map(|(s, _)| *s).collect();
                let (edited, old) = edit::json_set(&text, &[section], name, range, &after)
                    .map_err(|e| format!("{file}: {e}"))?;
                if old.as_deref() == Some(range.as_str()) {
                    continue;
                }
                out.insert(file.clone(), edited);
                edits.push(Edit {
                    file,
                    package: Some(dir.clone()),
                    name: name.clone(),
                    kind: kind.as_str().into(),
                    from: old,
                    to: Some(range.clone()),
                    renamed_from: None,
                });
            }
            Change::Remove { dir, kind, name } => {
                let file = manifest_path(dir);
                let text = text_of(&out, &file)?;
                let section = section(*kind).ok_or("no package.json section for that kind")?;
                let (edited, old) = edit::json_remove(&text, &[section], name)
                    .map_err(|e| format!("{file}: {e}"))?;
                if old.is_none() {
                    continue;
                }
                out.insert(file.clone(), edited);
                edits.push(Edit {
                    file,
                    package: Some(dir.clone()),
                    name: name.clone(),
                    kind: kind.as_str().into(),
                    from: old,
                    to: None,
                    renamed_from: None,
                });
            }
            Change::Rename {
                dir,
                kind,
                from,
                to,
                range,
            } => {
                let Some(current) = declared(dir, *kind, from) else {
                    continue;
                };
                if current.starts_with("workspace:") {
                    skip(&mut skipped, dir, *kind, from, &current, "workspace");
                    continue;
                }
                // A catalog ref keeps pointing at the catalog: the new name gets an entry there.
                if range.is_none() && current.starts_with("catalog:") {
                    if let Some(catalog) = project.catalog(&current) {
                        if let Some((_, value)) = catalog.entries.iter().find(|(n, _)| n == from) {
                            let key = (catalog.file.clone(), catalog.name.clone(), to.clone());
                            if !catalog_done.contains(&key) {
                                catalog_done.push(key);
                                let text = text_of(&out, &catalog.file)?;
                                let (edited, old) = set_catalog(&text, catalog, to, value)?;
                                if old.is_none() {
                                    out.insert(catalog.file.clone(), edited);
                                    edits.push(Edit {
                                        file: catalog.file.clone(),
                                        package: None,
                                        name: to.clone(),
                                        kind: "catalog".into(),
                                        from: None,
                                        to: Some(value.clone()),
                                        renamed_from: None,
                                    });
                                }
                            }
                            // The old entry goes when no declaration left uses it.
                            let still_used = project.packages.iter().any(|p| {
                                p.declarations.iter().any(|d| {
                                    d.name == *from
                                        && project.catalog(&d.range).is_some_and(|c| {
                                            c.name == catalog.name && c.file == catalog.file
                                        })
                                        && !changes.iter().any(|c| matches!(c, Change::Rename { dir, kind, from: f, .. } if *dir == p.dir && *kind == d.kind && f == from))
                                })
                            });
                            let gone = (
                                catalog.file.clone(),
                                catalog.name.clone(),
                                format!("-{from}"),
                            );
                            if !still_used && !catalog_done.contains(&gone) {
                                catalog_done.push(gone);
                                let text = text_of(&out, &catalog.file)?;
                                let (edited, old) = remove_catalog(&text, catalog, from)?;
                                if old.is_some() {
                                    out.insert(catalog.file.clone(), edited);
                                    edits.push(Edit {
                                        file: catalog.file.clone(),
                                        package: None,
                                        name: from.clone(),
                                        kind: "catalog".into(),
                                        from: old,
                                        to: None,
                                        renamed_from: None,
                                    });
                                }
                            }
                        }
                    }
                }
                let file = manifest_path(dir);
                let text = text_of(&out, &file)?;
                let section = section(*kind).ok_or("no package.json section for that kind")?;
                // Already declared under the new name: that declaration stays,
                // with `range` when given, and the old one goes.
                let existing = edit::json_entries(&text, &[section])
                    .map_err(|e| format!("{file}: {e}"))?
                    .into_iter()
                    .find(|(key, _)| key == to && to != from)
                    .map(|(_, value)| value);
                let (edited, old) =
                    edit::json_rename(&text, &[section], from, to, range.as_deref())
                        .map_err(|e| format!("{file}: {e}"))?;
                if old.is_none() {
                    continue;
                }
                out.insert(file.clone(), edited);
                edits.push(Edit {
                    file,
                    package: Some(dir.clone()),
                    name: to.clone(),
                    kind: kind.as_str().into(),
                    from: old.clone(),
                    to: Some(
                        range
                            .clone()
                            .or(existing)
                            .unwrap_or_else(|| old.unwrap_or_default()),
                    ),
                    renamed_from: Some(from.clone()),
                });
            }
            Change::SetScript { dir, name, command } => {
                let file = manifest_path(dir);
                let text = text_of(&out, &file)?;
                let (edited, old) = edit::json_set(&text, &["scripts"], name, command, &[])
                    .map_err(|e| format!("{file}: {e}"))?;
                if old.as_deref() == Some(command.as_str()) {
                    continue;
                }
                out.insert(file.clone(), edited);
                edits.push(Edit {
                    file,
                    package: Some(dir.clone()),
                    name: name.clone(),
                    kind: "script".into(),
                    from: old,
                    to: Some(command.clone()),
                    renamed_from: None,
                });
            }
            Change::RemoveScript { dir, name } => {
                let file = manifest_path(dir);
                let text = text_of(&out, &file)?;
                let (edited, old) = edit::json_remove(&text, &["scripts"], name)
                    .map_err(|e| format!("{file}: {e}"))?;
                if old.is_none() {
                    continue;
                }
                out.insert(file.clone(), edited);
                edits.push(Edit {
                    file,
                    package: Some(dir.clone()),
                    name: name.clone(),
                    kind: "script".into(),
                    from: old,
                    to: None,
                    renamed_from: None,
                });
            }
            Change::Overrides {
                name,
                action,
                to,
                range,
                scoped,
            } => {
                let request = OverrideRequest {
                    name,
                    action: *action,
                    to: to.as_deref(),
                    range: range.as_deref(),
                    scoped: *scoped,
                };
                request.apply(&mut out, &mut edits, &mut skipped)?;
            }
        }
    }
    out.retain(|file, text| texts.get(file) != Some(text));
    Ok((out, edits, skipped))
}

/// The entries of other catalogs, or of `catalog` other than `name`, whose
/// range an edit of a YAML file changed (they alias an anchor it set):
/// (name, from, to).
fn changed_entries(
    before: &str,
    after: &str,
    catalog: &str,
    name: &str,
) -> Vec<(String, Option<String>, Option<String>)> {
    let before = edit::yaml_catalogs(before);
    let mut changed = Vec::new();
    for (catalog_name, entries) in edit::yaml_catalogs(after) {
        let old = before.iter().find(|(c, _)| *c == catalog_name);
        for (entry, range) in entries {
            if catalog_name == catalog && entry == name {
                continue;
            }
            let from = old.and_then(|(_, entries)| {
                entries
                    .iter()
                    .find(|(e, _)| *e == entry)
                    .map(|(_, r)| r.clone())
            });
            if from.as_deref() != Some(range.as_str()) {
                changed.push((entry, from, Some(range)));
            }
        }
    }
    changed
}

/// Where the root keeps overrides: (file, path, YAML).
const OVERRIDES: [(&str, &[&str], bool); 4] = [
    ("package.json", &["overrides"], false),
    ("package.json", &["resolutions"], false),
    ("package.json", &["pnpm", "overrides"], false),
    (PNPM_WORKSPACE, &["overrides"], true),
];

/// The package an override key ends at: "react" for `react`, `**/react`,
/// `foo/react`, `foo@1>react` and `react@<18`; "@a/b" for `x/@a/b@1`.
fn overridden_package(key: &str) -> &str {
    let last = key.rsplit('>').next().unwrap_or(key);
    let segments: Vec<&str> = last.split('/').collect();
    let n = segments.len();
    let tail = if n >= 2 && segments[n - 2].starts_with('@') {
        &last[last.len() - segments[n - 2].len() - 1 - segments[n - 1].len()..]
    } else {
        segments[n - 1]
    };
    let from = usize::from(tail.starts_with('@'));
    match tail[from..].find('@') {
        Some(at) => &tail[..from + at],
        None => tail,
    }
}

/// An overrides change, applied to the root's override sections.
struct OverrideRequest<'a> {
    name: &'a str,
    action: OverrideAction,
    to: Option<&'a str>,
    range: Option<&'a str>,
    scoped: bool,
}

impl OverrideRequest<'_> {
    fn apply(
        &self,
        out: &mut BTreeMap<String, String>,
        edits: &mut Vec<Edit>,
        skipped: &mut Vec<Skipped>,
    ) -> Result<(), String> {
        for (file, path, yaml) in OVERRIDES {
            let Some(text) = out.get(file).cloned() else {
                continue;
            };
            let entries: Vec<(String, serde_json::Value)> = if yaml {
                edit::yaml_entries(&text, path)
                    .into_iter()
                    .map(|(key, value)| (key, serde_json::Value::String(value)))
                    .collect()
            } else {
                edit::json_members(&text, path).map_err(|e| format!("{file}: {e}"))?
            };
            let mut text = text;
            for (key, value) in entries {
                text = self.entry(file, path, yaml, &text, &key, &value, edits, skipped)?;
            }
            if out.get(file) != Some(&text) {
                out.insert(file.to_string(), text);
            }
        }
        Ok(())
    }

    /// One override entry: edited, reported, or (when it does not concern
    /// the package, or follows it by itself) left. Returns the new text.
    #[allow(clippy::too_many_arguments)]
    fn entry(
        &self,
        file: &str,
        path: &[&str],
        yaml: bool,
        text: &str,
        key: &str,
        value: &serde_json::Value,
        edits: &mut Vec<Edit>,
        skipped: &mut Vec<Skipped>,
    ) -> Result<String, String> {
        let name = self.name;
        let reference = format!("${name}");
        let mut report = |key: &str, value: &serde_json::Value| {
            skipped.push(Skipped {
                file: file.to_string(),
                package: ".".to_string(),
                name: key.to_string(),
                kind: "override".to_string(),
                range: value
                    .as_str()
                    .map(String::from)
                    .unwrap_or_else(|| value.to_string()),
                reason: "override".to_string(),
            })
        };
        let exact = key == name || key.strip_prefix("**/") == Some(name);
        if !exact {
            if overridden_package(key) == name {
                report(key, value);
            } else if let Some(nested) = value.as_object() {
                // npm's nested overrides: `"foo": { "react": "^18.2.0" }`.
                // A nested `$react` follows a bump, and dangles after a remove or rename.
                for (child, child_value) in nested {
                    let dangling = child_value.as_str() == Some(reference.as_str())
                        && self.action != OverrideAction::Set;
                    if overridden_package(child) == name || dangling {
                        report(&format!("{key}>{child}"), child_value);
                    }
                }
            } else if value.as_str() == Some(reference.as_str())
                && self.action != OverrideAction::Set
            {
                report(key, value);
            }
            return Ok(text.to_string());
        }
        let current = value.as_str();
        // `$react` follows the declaration, and `catalog:` its catalog entry.
        let follows = current.is_some_and(|v| v.starts_with('$') || v.starts_with("catalog:"));
        if self.scoped || (self.action == OverrideAction::Set && self.range.is_none()) {
            if !(follows && self.action == OverrideAction::Set) {
                report(key, value);
            }
            return Ok(text.to_string());
        }
        let new_key = |to: &str| match key.strip_prefix("**/") {
            Some(_) => format!("**/{to}"),
            None => to.to_string(),
        };
        let edit = |to_key: &str, from: Option<String>, to: Option<String>, renamed: bool| Edit {
            file: file.to_string(),
            package: None,
            name: to_key.to_string(),
            kind: "override".into(),
            from,
            to,
            renamed_from: renamed.then(|| key.to_string()),
        };
        let fail = |e: String| format!("{file}: {e}");
        match (self.action, current) {
            (OverrideAction::Set, Some(_)) if follows => Ok(text.to_string()),
            (OverrideAction::Set, Some(current)) if current == "-" || non_registry(current) => {
                report(key, value);
                Ok(text.to_string())
            }
            (OverrideAction::Set, Some(current)) => {
                let range = self.range.unwrap_or_default();
                if current == range {
                    return Ok(text.to_string());
                }
                let edited = if yaml {
                    edit::yaml_set(text, path, key, range).map_err(fail)?.0
                } else {
                    edit::json_set(text, path, key, range, &[]).map_err(fail)?.0
                };
                edits.push(edit(
                    key,
                    Some(current.to_string()),
                    Some(range.to_string()),
                    false,
                ));
                Ok(edited)
            }
            // npm's `"react": { ".": "^18.2.0", ... }`: its own range is `.`.
            (OverrideAction::Set, None) if !yaml => {
                let own = value.get(".").and_then(|v| v.as_str());
                let range = self.range.unwrap_or_default();
                match own {
                    Some(own) if own.starts_with('$') => Ok(text.to_string()),
                    Some(own) if own != range && !non_registry(own) => {
                        let mut nested: Vec<&str> = path.to_vec();
                        nested.push(key);
                        let edited = edit::json_set(text, &nested, ".", range, &[])
                            .map_err(fail)?
                            .0;
                        edits.push(edit(
                            &format!("{key}>."),
                            Some(own.to_string()),
                            Some(range.to_string()),
                            false,
                        ));
                        Ok(edited)
                    }
                    Some(own) if own == range => Ok(text.to_string()),
                    _ => {
                        report(key, value);
                        Ok(text.to_string())
                    }
                }
            }
            (OverrideAction::Remove, Some(current)) if !follows => {
                let edited = if yaml {
                    edit::yaml_remove(text, path, key).0
                } else {
                    edit::json_remove(text, path, key).map_err(fail)?.0
                };
                edits.push(edit(key, Some(current.to_string()), None, false));
                Ok(edited)
            }
            (OverrideAction::Rename, Some(current))
                if !current.starts_with("catalog:")
                    && (!current.starts_with('$') || current == reference) =>
            {
                let Some(to) = self.to else {
                    return Ok(text.to_string());
                };
                let to_key = new_key(to);
                let to_reference = format!("${to}");
                let value = if current == reference {
                    Some(to_reference.as_str())
                } else {
                    self.range
                };
                let edited = if yaml {
                    edit::yaml_rename(text, path, key, &to_key, value).0
                } else {
                    edit::json_rename(text, path, key, &to_key, value)
                        .map_err(fail)?
                        .0
                };
                let to_value = value.unwrap_or(current).to_string();
                edits.push(edit(
                    &to_key,
                    Some(current.to_string()),
                    Some(to_value),
                    true,
                ));
                Ok(edited)
            }
            _ => {
                report(key, value);
                Ok(text.to_string())
            }
        }
    }
}

fn set_catalog(
    text: &str,
    catalog: &crate::project::Catalog,
    name: &str,
    range: &str,
) -> Result<(String, Option<String>), String> {
    if catalog.file.ends_with(".json") {
        let path: Vec<&str> = catalog.path.iter().map(String::as_str).collect();
        edit::json_set(text, &path, name, range, &[])
    } else {
        edit::yaml_catalog_set(text, &catalog.name, name, range)
    }
    .map_err(|e| format!("{}: {e}", catalog.file))
}

fn remove_catalog(
    text: &str,
    catalog: &crate::project::Catalog,
    name: &str,
) -> Result<(String, Option<String>), String> {
    if catalog.file.ends_with(".json") {
        let path: Vec<&str> = catalog.path.iter().map(String::as_str).collect();
        edit::json_remove(text, &path, name)
    } else {
        edit::yaml_catalog_remove(text, &catalog.name, name)
    }
    .map_err(|e| format!("{}: {e}", catalog.file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Project, BTreeMap<String, String>) {
        let files: BTreeMap<String, String> = [
            ("package.json", "{\n  \"name\": \"root\",\n  \"private\": true\n}\n"),
            ("pnpm-workspace.yaml", "packages:\n  - packages/*\ncatalog:\n  react: ^18.2.0\n"),
            ("packages/web/package.json", "{\n  \"name\": \"web\",\n  \"dependencies\": {\n    \"react\": \"catalog:\",\n    \"shared\": \"workspace:*\",\n    \"sw\": \"npm:string-width@^4.2.0\"\n  }\n}\n"),
            ("packages/api/package.json", "{\n  \"name\": \"api\",\n  \"dependencies\": {\n    \"react\": \"catalog:\"\n  }\n}\n"),
            ("packages/shared/package.json", "{\n  \"name\": \"shared\",\n  \"version\": \"1.0.0\"\n}\n"),
        ]
        .iter()
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
        let paths: Vec<String> = files
            .keys()
            .filter(|p| p.ends_with("package.json"))
            .cloned()
            .collect();
        let project = Project::read(&paths, &["pnpm-lock.yaml"], &|p| files.get(p).cloned());
        (project, files)
    }

    fn set(dir: &str, name: &str, range: &str) -> Change {
        Change::Set {
            dir: dir.into(),
            kind: Kind::Prod,
            name: name.into(),
            range: range.into(),
            scope: None,
        }
    }

    #[test]
    fn a_catalog_ref_is_bumped_once_in_its_catalog() {
        let (project, files) = fixture();
        let changes = [
            set("packages/web", "react", "^19.0.0"),
            set("packages/api", "react", "^19.0.0"),
        ];
        let (out, edits, _) = apply(&project, &changes, &files).unwrap();
        assert_eq!(out.keys().collect::<Vec<_>>(), ["pnpm-workspace.yaml"]);
        assert!(out["pnpm-workspace.yaml"].contains("  react: ^19.0.0\n"));
        assert_eq!(edits.len(), 1);
        assert_eq!(
            (edits[0].kind.as_str(), edits[0].from.as_deref()),
            ("catalog", Some("^18.2.0"))
        );
    }

    #[test]
    fn workspace_refs_are_left_alone_and_aliases_keep_their_target() {
        let (project, files) = fixture();
        let (out, edits, skipped) = apply(
            &project,
            &[
                set("packages/web", "shared", "^2.0.0"),
                set("packages/web", "sw", "^5.0.0"),
            ],
            &files,
        )
        .unwrap();
        assert_eq!(edits.len(), 1);
        assert_eq!(
            skipped,
            [Skipped {
                file: "packages/web/package.json".into(),
                package: "packages/web".into(),
                name: "shared".into(),
                kind: "prod".into(),
                range: "workspace:*".into(),
                reason: "workspace".into(),
            }]
        );
        assert!(out["packages/web/package.json"].contains("\"sw\": \"npm:string-width@^5.0.0\""));
        assert!(out["packages/web/package.json"].contains("\"shared\": \"workspace:*\""));
    }

    #[test]
    fn renaming_a_catalog_ref_moves_the_catalog_entry() {
        let (project, files) = fixture();
        let rename = |dir: &str| Change::Rename {
            dir: dir.into(),
            kind: Kind::Prod,
            from: "react".into(),
            to: "preact".into(),
            range: None,
        };
        let (out, _, _) = apply(&project, &[rename("packages/web")], &files).unwrap();
        // api still uses react from the catalog.
        assert!(
            out["pnpm-workspace.yaml"].contains("  react: ^18.2.0\n  preact: ^18.2.0\n"),
            "{}",
            out["pnpm-workspace.yaml"]
        );
        let (out, edits, _) = apply(
            &project,
            &[rename("packages/web"), rename("packages/api")],
            &files,
        )
        .unwrap();
        assert_eq!(
            out["pnpm-workspace.yaml"],
            "packages:\n  - packages/*\ncatalog:\n  preact: ^18.2.0\n"
        );
        assert!(out["packages/api/package.json"].contains("\"preact\": \"catalog:\""));
        assert_eq!(edits.iter().filter(|e| e.kind == "catalog").count(), 2);
    }

    #[test]
    fn adding_creates_the_section() {
        let (project, files) = fixture();
        let (out, edits, _) = apply(
            &project,
            &[Change::Add {
                dir: ".".into(),
                kind: Kind::Dev,
                name: "vitest".into(),
                range: "^3.0.0".into(),
            }],
            &files,
        )
        .unwrap();
        assert_eq!(out["package.json"], "{\n  \"name\": \"root\",\n  \"private\": true,\n  \"devDependencies\": {\n    \"vitest\": \"^3.0.0\"\n  }\n}\n");
        assert_eq!(edits[0].from, None);
    }

    #[test]
    fn scripts_are_set_added_and_removed_keeping_the_formatting() {
        let text = "{\n\t\"name\": \"app\",\n\t\"scripts\": {\n\t\t\"dev\": \"next dev\",\n\t\t\"build\": \"next build\"\n\t}\n}";
        let (project, files) = project_of(&[("package.json", text)]);
        assert_eq!(
            project.packages[0].scripts,
            [
                ("dev".to_string(), "next dev".to_string()),
                ("build".to_string(), "next build".to_string())
            ]
        );
        let script = |name: &str, command: &str| Change::SetScript {
            dir: ".".into(),
            name: name.into(),
            command: command.into(),
        };
        let (out, edits, _) = apply(
            &project,
            &[
                script("dev", "vite dev"),
                script("start", "vite preview"),
                script("build", "next build"),
                Change::RemoveScript {
                    dir: ".".into(),
                    name: "missing".into(),
                },
            ],
            &files,
        )
        .unwrap();
        assert_eq!(
            out["package.json"],
            "{\n\t\"name\": \"app\",\n\t\"scripts\": {\n\t\t\"dev\": \"vite dev\",\n\t\t\"build\": \"next build\",\n\t\t\"start\": \"vite preview\"\n\t}\n}"
        );
        assert_eq!(
            edits
                .iter()
                .map(|e| (
                    e.kind.as_str(),
                    e.name.as_str(),
                    e.from.as_deref(),
                    e.to.as_deref()
                ))
                .collect::<Vec<_>>(),
            [
                ("script", "dev", Some("next dev"), Some("vite dev")),
                ("script", "start", None, Some("vite preview")),
            ]
        );
        let (out, edits, _) = apply(
            &project,
            &[Change::RemoveScript {
                dir: ".".into(),
                name: "dev".into(),
            }],
            &files,
        )
        .unwrap();
        assert_eq!(
            out["package.json"],
            "{\n\t\"name\": \"app\",\n\t\"scripts\": {\n\t\t\"build\": \"next build\"\n\t}\n}"
        );
        assert_eq!(edits[0].to, None);
        // A package without scripts gets the object.
        let (project, files) = project_of(&[("package.json", "{\n  \"name\": \"app\"\n}\n")]);
        let (out, _, _) = apply(&project, &[script("dev", "vite")], &files).unwrap();
        assert_eq!(
            out["package.json"],
            "{\n  \"name\": \"app\",\n  \"scripts\": {\n    \"dev\": \"vite\"\n  }\n}\n"
        );
    }

    fn project_of(files: &[(&str, &str)]) -> (Project, BTreeMap<String, String>) {
        let files: BTreeMap<String, String> = files
            .iter()
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect();
        let paths: Vec<String> = files
            .keys()
            .filter(|p| p.ends_with("package.json"))
            .cloned()
            .collect();
        let project = Project::read(&paths, &[], &|p| files.get(p).cloned());
        (project, files)
    }

    #[test]
    fn renaming_onto_a_declared_name_keeps_one_declaration() {
        let (project, files) = project_of(&[(
            "package.json",
            "{\n  \"dependencies\": {\n    \"react-router\": \"^6.20.0\",\n    \"react-router-dom\": \"^6.20.0\"\n  }\n}\n",
        )]);
        let (out, edits, _) = apply(
            &project,
            &[Change::Rename {
                dir: ".".into(),
                kind: Kind::Prod,
                from: "react-router-dom".into(),
                to: "react-router".into(),
                range: Some("^7.0.0".into()),
            }],
            &files,
        )
        .unwrap();
        assert_eq!(
            out["package.json"],
            "{\n  \"dependencies\": {\n    \"react-router\": \"^7.0.0\"\n  }\n}\n"
        );
        assert_eq!(
            (edits[0].from.as_deref(), edits[0].to.as_deref()),
            (Some("^6.20.0"), Some("^7.0.0"))
        );
    }

    #[test]
    fn ranges_from_elsewhere_than_the_registry_are_not_bumped() {
        let (project, files) = project_of(&[(
            "package.json",
            "{\n  \"dependencies\": {\n    \"a\": \"file:../a\",\n    \"b\": \"link:../b\",\n    \"c\": \"github:o/c\",\n    \"d\": \"git+https://x.test/d.git\",\n    \"e\": \"https://x.test/e.tgz\",\n    \"f\": \"o/f#main\",\n    \"g\": \"npm:real-g@^1.0.0\",\n    \"h\": \"latest\"\n  }\n}\n",
        )]);
        let changes: Vec<Change> = ["a", "b", "c", "d", "e", "f", "g", "h"]
            .iter()
            .map(|name| set(".", name, "^2.0.0"))
            .collect();
        let (out, edits, skipped) = apply(&project, &changes, &files).unwrap();
        assert_eq!(
            skipped
                .iter()
                .map(|s| (s.name.as_str(), s.reason.as_str()))
                .collect::<Vec<_>>(),
            [
                ("a", "protocol"),
                ("b", "protocol"),
                ("c", "protocol"),
                ("d", "protocol"),
                ("e", "protocol"),
                ("f", "protocol"),
            ]
        );
        assert_eq!(edits.len(), 2);
        assert!(out["package.json"].contains("\"g\": \"npm:real-g@^2.0.0\""));
        assert!(out["package.json"].contains("\"h\": \"^2.0.0\""));
    }

    #[test]
    fn a_scoped_bump_leaves_a_catalog_entry_other_packages_share() {
        let (project, files) = fixture();
        let scoped = |dirs: &[&str]| Change::Set {
            dir: "packages/web".into(),
            kind: Kind::Prod,
            name: "react".into(),
            range: "^19.0.0".into(),
            scope: Some(dirs.iter().map(|d| d.to_string()).collect()),
        };
        let (out, edits, skipped) = apply(&project, &[scoped(&["packages/web"])], &files).unwrap();
        assert!(out.is_empty() && edits.is_empty());
        assert_eq!(
            (skipped[0].package.as_str(), skipped[0].reason.as_str()),
            ("packages/web", "catalog")
        );
        // Every package that uses the entry is in scope: it is set.
        let (out, _, skipped) = apply(
            &project,
            &[scoped(&["packages/web", "packages/api"])],
            &files,
        )
        .unwrap();
        assert!(skipped.is_empty());
        assert!(out["pnpm-workspace.yaml"].contains("  react: ^19.0.0\n"));
    }

    #[test]
    fn a_catalog_entry_that_aliases_an_anchor_follows_it() {
        let (project, files) = project_of(&[
            ("package.json", "{\n  \"dependencies\": {\n    \"react\": \"catalog:\",\n    \"react-dom\": \"catalog:\"\n  }\n}\n"),
            ("pnpm-workspace.yaml", "catalog:\n  react: &react ^18.2.0\n  react-dom: *react\n"),
        ]);
        let (out, edits, _) = apply(
            &project,
            &[
                set(".", "react", "^19.0.0"),
                set(".", "react-dom", "^19.0.0"),
            ],
            &files,
        )
        .unwrap();
        assert_eq!(
            out["pnpm-workspace.yaml"],
            "catalog:\n  react: &react ^19.0.0\n  react-dom: *react\n"
        );
        assert_eq!(
            edits
                .iter()
                .map(|e| (e.name.as_str(), e.to.as_deref()))
                .collect::<Vec<_>>(),
            [("react", Some("^19.0.0")), ("react-dom", Some("^19.0.0"))]
        );
    }

    fn overrides(action: OverrideAction, to: Option<&str>, range: Option<&str>) -> Change {
        Change::Overrides {
            name: "react".into(),
            action,
            to: to.map(String::from),
            range: range.map(String::from),
            scoped: false,
        }
    }

    const OVERRIDING: &str = "{\n  \"dependencies\": {\n    \"react\": \"^18.2.0\"\n  },\n  \"overrides\": {\n    \"react\": \"^18.2.0\",\n    \"react-dom\": \"$react\",\n    \"foo\": {\n      \"react\": \"18.2.0\"\n    }\n  },\n  \"resolutions\": {\n    \"**/react\": \"^18.2.0\",\n    \"bar/react\": \"18.0.0\"\n  },\n  \"pnpm\": {\n    \"overrides\": {\n      \"react@<18\": \"18.2.0\",\n      \"react\": \"link:../react\"\n    }\n  }\n}\n";

    #[test]
    fn a_bump_sets_the_overrides_that_pin_the_package_and_reports_the_rest() {
        let (project, files) = project_of(&[
            ("package.json", OVERRIDING),
            (
                "pnpm-workspace.yaml",
                "packages:\n  - packages/*\noverrides:\n  react: ^18.2.0\n",
            ),
        ]);
        let (out, edits, skipped) = apply(
            &project,
            &[
                set(".", "react", "^19.0.0"),
                overrides(OverrideAction::Set, None, Some("^19.0.0")),
            ],
            &files,
        )
        .unwrap();
        let json = &out["package.json"];
        assert!(
            json.contains(
                "\"overrides\": {\n    \"react\": \"^19.0.0\",\n    \"react-dom\": \"$react\""
            ),
            "{json}"
        );
        assert!(json.contains("\"**/react\": \"^19.0.0\""), "{json}");
        assert!(out["pnpm-workspace.yaml"].contains("overrides:\n  react: ^19.0.0\n"));
        assert_eq!(
            edits
                .iter()
                .map(|e| (e.file.as_str(), e.name.as_str(), e.kind.as_str()))
                .collect::<Vec<_>>(),
            [
                ("package.json", "react", "prod"),
                ("package.json", "react", "override"),
                ("package.json", "**/react", "override"),
                ("pnpm-workspace.yaml", "react", "override"),
            ]
        );
        assert_eq!(
            skipped
                .iter()
                .map(|s| (s.name.as_str(), s.range.as_str(), s.reason.as_str()))
                .collect::<Vec<_>>(),
            [
                ("foo>react", "18.2.0", "override"),
                ("bar/react", "18.0.0", "override"),
                ("react@<18", "18.2.0", "override"),
                ("react", "link:../react", "override"),
            ]
        );
    }

    #[test]
    fn a_remove_or_rename_brings_the_overrides_along() {
        let (project, files) = project_of(&[("package.json", OVERRIDING)]);
        let (out, _, skipped) = apply(
            &project,
            &[overrides(OverrideAction::Remove, None, None)],
            &files,
        )
        .unwrap();
        let json = &out["package.json"];
        assert!(
            json.contains("\"overrides\": {\n    \"react-dom\": \"$react\""),
            "{json}"
        );
        assert!(!json.contains("\"**/react\""), "{json}");
        // `$react` no longer has a declaration to follow.
        assert!(skipped
            .iter()
            .any(|s| s.name == "react-dom" && s.range == "$react"));

        let (out, edits, _) = apply(
            &project,
            &[overrides(
                OverrideAction::Rename,
                Some("preact"),
                Some("^10.0.0"),
            )],
            &files,
        )
        .unwrap();
        let json = &out["package.json"];
        assert!(json.contains("\"preact\": \"^10.0.0\""), "{json}");
        assert!(json.contains("\"**/preact\": \"^10.0.0\""), "{json}");
        assert!(edits.iter().all(|e| e.renamed_from.is_some()));

        // Limited to some packages: reported, not edited.
        let (out, edits, skipped) = apply(
            &project,
            &[Change::Overrides {
                name: "react".into(),
                action: OverrideAction::Set,
                to: None,
                range: Some("^19.0.0".into()),
                scoped: true,
            }],
            &files,
        )
        .unwrap();
        assert!(out.is_empty() && edits.is_empty());
        assert!(skipped.iter().any(|s| s.name == "**/react"));
    }
}
