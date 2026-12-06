//! First-parent declaration history, read from Git objects without checking out a ref.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path};
use std::rc::Rc;

use serde::Serialize;

use super::diff::likeness;
use super::source::{cat_blobs, git};
use super::surface::{is_typescript, local_entries, ApiEntry, EntryKind, LocalEntry};

#[derive(Debug, Clone, Default)]
pub struct TimelineOptions {
    /// Exclusive lower bound. None starts at the root.
    pub from: Option<String>,
    /// Inclusive upper bound. None uses HEAD.
    pub to: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EventKind {
    Introduced,
    Renamed,
    Moved,
    SignatureChanged,
    ExportAdded,
    ExportRemoved,
    Deleted,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Location {
    pub file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<EntryKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub experimental: bool,
}

impl Location {
    fn file(file: &str) -> Self {
        Self {
            file: file.to_string(),
            symbol: None,
            scope: None,
            kind: None,
            line: None,
            signature: None,
            deprecated: None,
            experimental: false,
        }
    }
}

impl From<&LocalEntry> for Location {
    fn from(local: &LocalEntry) -> Self {
        let entry = &local.entry;
        Self {
            file: entry.file.clone(),
            symbol: Some(entry.path.clone()),
            scope: (!entry.module.is_empty()).then(|| entry.module.clone()),
            kind: Some(entry.kind),
            line: Some(entry.line),
            signature: Some(entry.signature.clone()),
            deprecated: entry.deprecated.clone(),
            experimental: entry.experimental,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub commit: String,
    pub kind: EventKind,
    pub before: Option<Location>,
    pub after: Option<Location>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    pub from: Option<String>,
    pub to: String,
    /// Number of distinct commits compared on the selected path(s).
    pub commits_examined: usize,
    pub events: Vec<Event>,
}

/// A Git raw diff row: declaration paths relative to the target, with blobs
/// on both sides. Shared by path history and a commit's move candidates.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Blob {
    path: String,
    oid: String,
}

struct Change {
    before: Option<Blob>,
    after: Option<Blob>,
}

struct Revision {
    commit: String,
    parent: Option<String>,
    change: Change,
}

fn tokens(bytes: &[u8]) -> impl Iterator<Item = &str> {
    bytes
        .split(|byte| *byte == 0)
        .map(|token| std::str::from_utf8(token).unwrap_or_default())
}

fn raw_change<'a>(
    header: &str,
    parts: &mut impl Iterator<Item = &'a str>,
    prefix: &str,
) -> Result<Change, String> {
    let fields: Vec<_> = header
        .trim()
        .trim_start_matches(':')
        .split_whitespace()
        .collect();
    let [old_mode, new_mode, old, new, status] = fields.as_slice() else {
        return Err(format!("unexpected git raw diff row: {header}"));
    };
    let path = parts.next().ok_or("missing git diff path")?;
    let new_path = if status.starts_with('R') {
        parts.next().ok_or("missing git rename destination")?
    } else {
        path
    };
    let blob = |mode: &str, oid: &str, path: &str| -> Option<Blob> {
        let path = path.strip_prefix(prefix)?;
        // Ignore symlinks and submodules: only regular TypeScript files.
        (mode.starts_with("100") && is_typescript(path)).then(|| Blob {
            path: path.to_string(),
            oid: oid.to_string(),
        })
    };
    Ok(Change {
        before: blob(old_mode, old, path),
        after: blob(new_mode, new, new_path),
    })
}

fn resolve(repo: &Path, reference: &str) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&git(
        repo,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{reference}^{{commit}}"),
        ],
    )?)
    .trim()
    .to_string())
}

struct History<'repo> {
    repo: &'repo Path,
    prefix: String,
    cache: HashMap<Blob, Rc<[LocalEntry]>>,
    examined: HashSet<String>,
}

impl History<'_> {
    fn path_log(
        &mut self,
        path: &str,
        from: Option<&str>,
        to: &str,
    ) -> Result<Vec<Revision>, String> {
        let range = from.map_or_else(|| to.to_string(), |from| format!("{from}..{to}"));
        let bytes = git(
            self.repo,
            &[
                "--literal-pathspecs",
                "log",
                "--first-parent",
                "--full-history",
                "--diff-merges=first-parent",
                "--raw",
                "--no-abbrev",
                "--no-renames",
                "--root",
                "--format=%H %P",
                "-z",
                &range,
                "--",
                path,
            ],
        )?;
        let mut parts = tokens(&bytes).filter(|part| !part.is_empty());
        let mut revisions = Vec::new();
        let mut current = ("", None);
        while let Some(part) = parts.next() {
            if part.trim_start().starts_with(':') {
                let change = raw_change(part, &mut parts, &self.prefix)?;
                if change.before != change.after {
                    revisions.push(Revision {
                        commit: current.0.to_string(),
                        parent: current.1.map(str::to_string),
                        change,
                    });
                }
            } else {
                let mut refs = part.split_whitespace();
                current = (refs.next().unwrap_or_default(), refs.next());
            }
        }
        self.load(revisions.iter().map(|revision| &revision.change))?;
        Ok(revisions)
    }

    fn changes(&self, revision: &Revision) -> Result<Vec<Change>, String> {
        let Some(parent) = revision.parent.as_deref() else {
            return Ok(Vec::new());
        };
        let bytes = git(
            self.repo,
            &[
                "diff-tree",
                "-r",
                "--no-commit-id",
                "--raw",
                "--no-abbrev",
                "--find-renames",
                "-z",
                parent,
                &revision.commit,
                "--",
            ],
        )?;
        let mut parts = tokens(&bytes).filter(|part| !part.is_empty());
        let mut changes = Vec::new();
        while let Some(part) = parts.next() {
            let change = raw_change(part, &mut parts, &self.prefix)?;
            if change.before != change.after {
                changes.push(change);
            }
        }
        Ok(changes)
    }

    fn tip_blob(&self, to: &str, path: &str) -> Result<Option<Blob>, String> {
        let bytes = git(
            self.repo,
            &["--literal-pathspecs", "ls-tree", "-z", to, "--", path],
        )?;
        let blob = tokens(&bytes).find_map(|row| {
            let (meta, _) = row.split_once('\t')?;
            let [mode, "blob", oid] = meta.split_whitespace().collect::<Vec<_>>()[..] else {
                return None;
            };
            mode.starts_with("100").then(|| Blob {
                path: path.to_string(),
                oid: oid.to_string(),
            })
        });
        Ok(blob)
    }

    fn load<'a>(&mut self, changes: impl Iterator<Item = &'a Change>) -> Result<(), String> {
        let mut unique = HashSet::new();
        let blobs: Vec<_> = changes
            .flat_map(|change| [&change.before, &change.after])
            .flatten()
            .filter(|blob| !self.cache.contains_key(*blob) && unique.insert(*blob))
            .cloned()
            .collect();
        let names: Vec<_> = blobs
            .iter()
            .map(|blob| (blob.path.clone(), blob.oid.clone()))
            .collect();
        for (blob, file) in blobs.into_iter().zip(cat_blobs(self.repo, &names)?) {
            self.cache.insert(blob, local_entries(&file).into());
        }
        Ok(())
    }

    fn entries(&self, blob: Option<&Blob>) -> Rc<[LocalEntry]> {
        blob.map_or_else(|| Rc::from([]), |blob| self.cache[blob].clone())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Identity {
    scope: String,
    symbol: String,
    kind: EntryKind,
}

impl From<&LocalEntry> for Identity {
    fn from(local: &LocalEntry) -> Self {
        Self {
            scope: local.entry.module.clone(),
            symbol: local.entry.path.clone(),
            kind: local.entry.kind,
        }
    }
}

fn entry_key(local: &LocalEntry) -> (&str, &str, EntryKind) {
    let entry = &local.entry;
    (&entry.module, &entry.path, entry.kind)
}

fn exact(a: &LocalEntry, b: &LocalEntry) -> bool {
    entry_key(a) == entry_key(b)
}

fn lookup<'a>(entries: &'a [LocalEntry], name: &str) -> Result<Option<&'a LocalEntry>, String> {
    // Prefer a declaration's own qualified name; otherwise allow a local export alias.
    for alias in [false, true] {
        let mut hits = entries.iter().filter(|local| {
            if alias {
                local.entry.container.is_none() && local.exports.contains(name)
            } else {
                local.entry.path == name
            }
        });
        if let Some(hit) = hits.next() {
            if hits.next().is_some() {
                return Err(format!(
                    "ambiguous timeline symbol '{name}' in '{}'",
                    hit.entry.file
                ));
            }
            return Ok(Some(hit));
        }
    }
    Ok(None)
}

fn best_match<'a>(known: &LocalEntry, candidates: &[&'a LocalEntry]) -> Option<&'a LocalEntry> {
    let mut best = None;
    let mut best_score = -1.0;
    for &candidate in candidates {
        let (a, b) = (&known.entry, &candidate.entry);
        if a.kind != b.kind || a.container.is_some() != b.container.is_some() {
            continue;
        }
        if a.kind == EntryKind::Variable
            && a.path != b.path
            && a.ty.is_none()
            && b.ty.is_none()
            && a.callables.is_empty()
            && b.callables.is_empty()
            && (a.body.is_none() || a.body != b.body)
        {
            // Unannotated, non-callable variables need more than two absent types.
            continue;
        }
        let score = likeness(a, b);
        if score < 0.8 {
            continue;
        }
        // Prefer the same qualified name, then a shared body, then the shape.
        let score = score
            + if a.path == b.path { 2.0 } else { 0.0 }
            + if a.body.is_some() && a.body == b.body {
                1.0
            } else {
                0.0
            };
        if score > best_score {
            best_score = score;
            best = Some(candidate);
        } else if score == best_score {
            // Do not invent identity when two candidates give equal evidence.
            best = None;
        }
    }
    best
}

/// Isolate unmatched declarations from files that actually changed. A
/// declaration already present on both sides is never a move candidate.
fn unmatched<'a>(old: &'a [LocalEntry], new: &[LocalEntry]) -> Vec<&'a LocalEntry> {
    let retained: HashSet<_> = new.iter().map(entry_key).collect();
    old.iter()
        .filter(|entry| !retained.contains(&entry_key(entry)))
        .collect()
}

fn signature_changed(a: &ApiEntry, b: &ApiEntry) -> bool {
    if a.name == b.name {
        return a.signature != b.signature;
    }
    // On a rename, compare the signature with the declaration's name factored out.
    a.callables != b.callables
        || a.ty != b.ty
        || a.optional != b.optional
        || a.readonly != b.readonly
        || a.type_params != b.type_params
        || a.heritage != b.heritage
}

fn emit(
    out: &mut Vec<Event>,
    commit: &str,
    kind: EventKind,
    before: Option<Location>,
    after: Option<Location>,
    export_name: Option<String>,
) {
    out.push(Event {
        commit: commit.to_string(),
        kind,
        before,
        after,
        export_name,
    });
}

fn declaration_events(
    out: &mut Vec<Event>,
    commit: &str,
    old: Option<&LocalEntry>,
    new: Option<&LocalEntry>,
) {
    let mut event = |kind, export_name| {
        emit(
            out,
            commit,
            kind,
            old.map(Location::from),
            new.map(Location::from),
            export_name,
        )
    };
    match (old, new) {
        (None, Some(_)) => event(EventKind::Introduced, None),
        (Some(_), None) => event(EventKind::Deleted, None),
        (Some(a), Some(b)) => {
            if a.entry.path != b.entry.path {
                event(EventKind::Renamed, None);
            }
            if a.entry.file != b.entry.file || a.entry.module != b.entry.module {
                event(EventKind::Moved, None);
            }
            if signature_changed(&a.entry, &b.entry) {
                event(EventKind::SignatureChanged, None);
            }
            let root = |entry: &ApiEntry| entry.path.find(['.', '(']).unwrap_or(entry.path.len());
            let a_root = &a.entry.path[..root(&a.entry)];
            let b_root = &b.entry.path[..root(&b.entry)];
            let follows_name =
                a_root != b_root && a.exports.contains(a_root) && b.exports.contains(b_root);
            for name in a.exports.difference(&b.exports) {
                if !follows_name || name != a_root {
                    event(EventKind::ExportRemoved, Some(name.clone()));
                }
            }
            for name in b.exports.difference(&a.exports) {
                if !follows_name || name != b_root {
                    event(EventKind::ExportAdded, Some(name.clone()));
                }
            }
        }
        (None, None) => {}
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Backward,
    Forward,
}

impl Direction {
    fn forward(self) -> bool {
        matches!(self, Self::Forward)
    }

    fn orient<T>(self, before: T, after: T) -> (T, T) {
        if self.forward() {
            (before, after)
        } else {
            (after, before)
        }
    }
}

struct Match {
    entries: Rc<[LocalEntry]>,
    index: usize,
}

impl Match {
    fn entry(&self) -> &LocalEntry {
        &self.entries[self.index]
    }
}

impl History<'_> {
    fn symbol_transition(
        &mut self,
        revision: &Revision,
        known: &LocalEntry,
        direction: Direction,
    ) -> Result<Option<Match>, String> {
        let changes = self.changes(revision)?;
        // A Git file rename supplies stronger evidence than a heuristic match.
        for change in &changes {
            let (old, new) = direction.orient(change.before.as_ref(), change.after.as_ref());
            if old.is_some_and(|old| old.path == known.entry.file) {
                if let Some(new) = new.filter(|new| new.path != known.entry.file) {
                    self.load(std::iter::once(change))?;
                    let entries = self.entries(Some(new));
                    if let Some(index) =
                        entries.iter().position(|candidate| exact(known, candidate))
                    {
                        return Ok(Some(Match { entries, index }));
                    }
                }
            }
        }
        // No successor on this side of the commit: do not parse a mass deletion.
        if !changes.iter().any(|change| {
            direction
                .orient(change.before.as_ref(), change.after.as_ref())
                .1
                .is_some()
        }) {
            return Ok(None);
        }
        self.load(changes.iter())?;
        // Compare only additions against removals, not with declarations already
        // present on both sides. Retain the owning slice for each candidate.
        let mut pools = Vec::new();
        let mut prior = Vec::new();
        for change in &changes {
            let (old, new) = direction.orient(change.before.as_ref(), change.after.as_ref());
            prior.push(self.entries(old));
            pools.push(self.entries(new));
        }
        let candidates: Vec<_> = prior
            .iter()
            .zip(&pools)
            .flat_map(|(old, new)| unmatched(new, old))
            .collect();
        let removed: Vec<_> = prior
            .iter()
            .zip(&pools)
            .flat_map(|(old, new)| unmatched(old, new))
            .collect();
        let candidate = best_match(known, &candidates).filter(|candidate| {
            best_match(candidate, &removed)
                .is_some_and(|back| back.entry.file == known.entry.file && exact(back, known))
        });
        if let Some(candidate) = candidate {
            for entries in &pools {
                if let Some(index) = entries
                    .iter()
                    .position(|entry| std::ptr::eq(entry, candidate))
                {
                    return Ok(Some(Match {
                        entries: entries.clone(),
                        index,
                    }));
                }
            }
        }
        Ok(None)
    }

    fn file_transition(
        &mut self,
        revision: &Revision,
        path: &str,
        direction: Direction,
    ) -> Result<Option<Blob>, String> {
        for change in self.changes(revision)? {
            let (old, new) = direction.orient(change.before.as_ref(), change.after.as_ref());
            if old.is_some_and(|old| old.path == path) {
                if let Some(new) = new.filter(|new| new.path != path) {
                    self.load(std::iter::once(&change))?;
                    return Ok(Some(new.clone()));
                }
            }
        }
        Ok(None)
    }
}

fn file_events(
    events: &mut Vec<Event>,
    commit: &str,
    old_file: Option<&str>,
    new_file: Option<&str>,
    old: &[LocalEntry],
    new: &[LocalEntry],
) {
    let kind = match (old_file, new_file) {
        (None, Some(_)) => Some(EventKind::Introduced),
        (Some(_), None) => Some(EventKind::Deleted),
        (Some(a), Some(b)) if a != b => Some(EventKind::Moved),
        _ => None,
    };
    if let Some(kind) = kind {
        emit(
            events,
            commit,
            kind,
            old_file.map(Location::file),
            new_file.map(Location::file),
            None,
        );
    }
    let mut used = HashSet::new();
    let added = unmatched(new, old);
    let removed = unmatched(old, new);
    for entry in old {
        let matched = new.iter().find(|other| exact(entry, other)).or_else(|| {
            best_match(entry, &added).filter(|candidate| {
                best_match(candidate, &removed).is_some_and(|back| std::ptr::eq(back, entry))
            })
        });
        if let Some(matched) = matched {
            used.insert(std::ptr::from_ref(matched));
        }
        declaration_events(events, commit, Some(entry), matched);
    }
    for entry in new {
        if !used.contains(&std::ptr::from_ref(entry)) {
            declaration_events(events, commit, None, Some(entry));
        }
    }
}

impl History<'_> {
    fn walk(
        &mut self,
        mut path: String,
        mut symbol: Option<Identity>,
        direction: Direction,
        from: Option<&str>,
        to: &str,
    ) -> Result<Vec<Vec<Event>>, String> {
        let mut lower = from.map(str::to_string);
        let mut upper = to.to_string();
        let mut batches = Vec::new();
        'paths: loop {
            let mut revisions = self.path_log(&path, lower.as_deref(), &upper)?;
            if direction.forward() {
                revisions.reverse();
            }
            for revision in &revisions {
                self.examined.insert(revision.commit.clone());
                let (known, other) = direction.orient(
                    revision.change.before.as_ref(),
                    revision.change.after.as_ref(),
                );
                let old_entries = self.entries(known);
                let new_entries = self.entries(other);
                let mut batch = Vec::new();
                let next = if let Some(identity) = &symbol {
                    let Some(entry) = old_entries
                        .iter()
                        .find(|entry| Identity::from(*entry) == *identity)
                    else {
                        return Err(format!(
                            "timeline identity lost in {path} at {}",
                            revision.commit
                        ));
                    };
                    let exact_match = new_entries.iter().find(|candidate| exact(entry, candidate));
                    let moved = if exact_match.is_none() {
                        self.symbol_transition(revision, entry, direction)?
                    } else {
                        None
                    };
                    let matched = exact_match.or_else(|| moved.as_ref().map(Match::entry));
                    let (before, after) = direction.orient(Some(entry), matched);
                    declaration_events(&mut batch, &revision.commit, before, after);
                    if matched.is_none() {
                        batches.push(batch);
                        return Ok(batches);
                    }
                    moved.as_ref().map(|matched| {
                        let entry = matched.entry();
                        (entry.entry.file.clone(), Some(Identity::from(entry)))
                    })
                } else {
                    let renamed = if other.is_none() {
                        self.file_transition(revision, &path, direction)?
                    } else {
                        None
                    };
                    let next_file = other.or(renamed.as_ref());
                    let next_entries = renamed
                        .as_ref()
                        .map_or(new_entries, |blob| self.entries(Some(blob)));
                    let (before, after) = direction.orient(
                        Some(path.as_str()),
                        next_file.map(|blob| blob.path.as_str()),
                    );
                    let (old, new) = direction.orient(old_entries.as_ref(), next_entries.as_ref());
                    file_events(&mut batch, &revision.commit, before, after, old, new);
                    if next_file.is_none() {
                        batches.push(batch);
                        return Ok(batches);
                    }
                    renamed.map(|blob| (blob.path, None))
                };
                batches.push(batch);
                if let Some((file, next_symbol)) = next {
                    symbol = next_symbol;
                    if file == path {
                        continue;
                    }
                    path = file;
                    if direction.forward() {
                        lower = Some(revision.commit.clone());
                    } else if let Some(parent) = &revision.parent {
                        upper.clone_from(parent);
                    } else {
                        return Ok(batches);
                    }
                    continue 'paths;
                }
            }
            return Ok(batches);
        }
    }
}

/// Semantic events for a repository-relative TypeScript file or
/// `file.ts:qualifiedName`. Anchors at the latest occurrence in the range
/// (including the baseline), then follows identity in both directions.
pub fn timeline(repo: &Path, target: &str, options: &TimelineOptions) -> Result<Timeline, String> {
    let (path, symbol) = target
        .split_once(':')
        .map_or((target, None), |(path, symbol)| (path, Some(symbol)));
    if !is_typescript(path)
        || !Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        || path.contains(['\\', '\0'])
        || path.split('/').any(|part| part.is_empty() || part == ".")
        || symbol == Some("")
    {
        return Err(
            "expected a target-relative TypeScript path or file.ts:qualifiedName".to_string(),
        );
    }
    let to = resolve(repo, options.to.as_deref().unwrap_or("HEAD"))?;
    let from = options
        .from
        .as_deref()
        .map(|from| resolve(repo, from))
        .transpose()?;
    if let Some(from) = &from {
        let merge_base = git(repo, &["merge-base", "--all", from, &to])?;
        if String::from_utf8_lossy(&merge_base).trim() != from {
            return Err("timeline from must be an ancestor of to".to_string());
        }
    }
    let prefix = git(repo, &["rev-parse", "--show-prefix"])?;
    let mut history = History {
        repo,
        prefix: String::from_utf8_lossy(&prefix)
            .trim_end_matches('\n')
            .to_string(),
        cache: HashMap::new(),
        examined: HashSet::new(),
    };

    let tip = Change {
        before: None,
        after: history.tip_blob(&to, path)?,
    };
    history.load(std::iter::once(&tip))?;
    let find = |history: &History,
                blob: Option<&Blob>|
     -> Result<Option<Option<Identity>>, String> {
        let Some(blob) = blob else { return Ok(None) };
        Ok(if let Some(symbol) = symbol {
            lookup(&history.entries(Some(blob)), symbol)?.map(|entry| Some(Identity::from(entry)))
        } else {
            Some(None)
        })
    };
    let mut anchor = find(&history, tip.after.as_ref())?.map(|identity| (to.clone(), identity));
    if anchor.is_none() {
        let revisions = history.path_log(path, from.as_deref(), &to)?;
        for revision in &revisions {
            history.examined.insert(revision.commit.clone());
            if let Some(parent) = &revision.parent {
                if let Some(identity) = find(&history, revision.change.before.as_ref())? {
                    anchor = Some((parent.clone(), identity));
                    break;
                }
            }
        }
    }
    let (anchor, identity) =
        anchor.ok_or_else(|| format!("timeline target '{target}' not found in range"))?;
    let backwards = history.walk(
        path.to_string(),
        identity.clone(),
        Direction::Backward,
        from.as_deref(),
        &anchor,
    )?;
    let forwards = if anchor == to {
        Vec::new()
    } else {
        history.walk(
            path.to_string(),
            identity,
            Direction::Forward,
            Some(&anchor),
            &to,
        )?
    };
    Ok(Timeline {
        from,
        to,
        commits_examined: history.examined.len(),
        events: backwards
            .into_iter()
            .rev()
            .chain(forwards)
            .flatten()
            .collect(),
    })
}
