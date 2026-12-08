//! Writes the files a tool is about to read below the mirror directory.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::backend::{Backend, Query, Repository};
use crate::tools::{Invocation, Need};

/// A directory laid out as `<host>/<owner>/<repository>/<path>`, filled on demand and
/// read-only.
pub struct Mirror {
    root: PathBuf,
    /// Kept outside the mirror, so that searches of the mirror never read it.
    state: PathBuf,
}

/// Bounds on one invocation. Reaching one leaves the mirror incomplete and adds a note.
pub struct Limits {
    pub matched_files: usize,
    pub fetched_files: usize,
    pub listed_entries: usize,
    pub search_time: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            matched_files: 2_000,
            fetched_files: 500,
            listed_entries: 50_000,
            search_time: Duration::from_secs(60),
        }
    }
}

/// Receives the files of a search as they are written, so that the tool can run on them while
/// the rest is fetched.
pub trait Sink {
    /// Files found below a directory the tool searches: absolute paths below the mirror.
    /// Returns false when the tool needs no more.
    fn found(&mut self, paths: &[PathBuf]) -> Result<bool>;
    /// A path for the tool to read as it would an operand: a file it was given, perhaps missing,
    /// or a directory that it searches itself.
    fn operand(&mut self, path: &Path) -> Result<bool>;
}

#[derive(Debug, Default)]
pub struct Outcome {
    /// Ways in which the mirror may not hold everything the tool expects, for the user.
    pub notes: Vec<String>,
}

enum Target {
    /// The mirror root.
    Hosts,
    /// A host's directory, or one owner's directory below it.
    Owners { host: String, owner: Option<String> },
    Path {
        host: String,
        slug: String,
        sub: String,
    },
}

impl Mirror {
    /// The mirror at `root`, with what it holds recorded below `state`.
    pub fn new(root: PathBuf, state: PathBuf) -> Self {
        Self { root, state }
    }

    /// Whether `operand`, as given to a tool that runs in `cwd`, is below the mirror.
    pub fn contains(&self, cwd: &Path, operand: &str) -> bool {
        self.target(cwd, operand).is_some()
    }

    /// Whether the tool is about to read anything below the mirror.
    pub fn covers(&self, cwd: &Path, invocation: &Invocation) -> bool {
        invocation.need != Need::Nothing
            && invocation
                .operands
                .iter()
                .any(|operand| self.target(cwd, operand).is_some())
    }

    fn target(&self, cwd: &Path, operand: &str) -> Option<Target> {
        // A variable the hook could not expand, or a command substitution, can name any path.
        if operand.starts_with('$') {
            return None;
        }
        let mut path = PathBuf::new();
        for component in cwd.join(operand).components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    path.pop();
                }
                other => path.push(other),
            }
        }
        let parts = path
            .strip_prefix(&self.root)
            .ok()?
            .components()
            .map(|component| component.as_os_str().to_str())
            .collect::<Option<Vec<_>>>()?;
        Some(match parts.as_slice() {
            [] => Target::Hosts,
            [host] => Target::Owners {
                host: (*host).to_owned(),
                owner: None,
            },
            [host, owner] => Target::Owners {
                host: (*host).to_owned(),
                owner: Some((*owner).to_owned()),
            },
            [host, owner, name, sub @ ..] => Target::Path {
                host: (*host).to_owned(),
                slug: format!("{owner}/{name}"),
                sub: sub.join("/"),
            },
        })
    }
}

/// Joins a path that came from the backend, refusing any that would leave `base`, by its text or
/// through a symbolic link below `base`.
fn safe_join(base: &Path, relative: &str) -> Result<PathBuf> {
    let mut path = base.to_path_buf();
    for part in relative.split('/').filter(|part| !part.is_empty()) {
        if matches!(part, "." | "..") || part.contains(['\\', '\0']) {
            bail!("refusing path {relative:?} from the index");
        }
        path.push(part);
        if path
            .symlink_metadata()
            .is_ok_and(|metadata| metadata.file_type().is_symlink())
        {
            bail!(
                "{} is a symbolic link; codemod proxy writes only to files and directories it made",
                path.display()
            );
        }
    }
    Ok(path)
}

/// Whether the proxy may replace or delete the file at `path`. Every file the proxy writes is a
/// read-only regular file, so a writable file or a link is someone else's.
fn ours(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|metadata| metadata.file_type().is_file() && metadata.permissions().readonly())
}

/// The first file below `directory` that the proxy did not write, if there is one.
fn foreign_file(directory: &Path) -> Result<Option<PathBuf>> {
    let mut pending = vec![directory.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)? {
            let path = entry?.path();
            let kind = path.symlink_metadata()?.file_type();
            if kind.is_dir() {
                pending.push(path);
            } else if !ours(&path) {
                return Ok(Some(path));
            }
        }
    }
    Ok(None)
}

fn foreign(directory: &Path, slug: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "{} holds files codemod proxy did not write; move it elsewhere to read {slug} here",
        directory.display()
    )
}

/// How long to wait for another proxy that is filling the same repository.
const LOCK_WAIT: Duration = Duration::from_secs(120);

/// Holds the repository's lock file until the last holder drops it, so that two proxies never
/// write one checkout at once. A process may open one checkout more than once, and shares the lock
/// it already holds. Waits with a timeout rather than blocking, so that two proxies that each hold
/// one repository and want the other's cannot wait forever.
fn lock(path: &Path) -> Result<Arc<fs::File>> {
    static HELD: Mutex<BTreeMap<PathBuf, Weak<fs::File>>> = Mutex::new(BTreeMap::new());
    let mut held = HELD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(file) = held.get(path).and_then(Weak::upgrade) {
        return Ok(file);
    }
    let file = Arc::new(acquire(path)?);
    held.retain(|_, file| file.strong_count() > 0);
    held.insert(path.to_path_buf(), Arc::downgrade(&file));
    Ok(file)
}

// std's file locks are newer than the workspace's declared `rust-version`; the workspace builds
// with the toolchain `rust-toolchain.toml` pins.
#[allow(clippy::incompatible_msrv)]
fn acquire(path: &Path) -> Result<fs::File> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .with_context(|| format!("cannot open {}", path.display()))?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) if started.elapsed() < LOCK_WAIT => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(fs::TryLockError::WouldBlock) => {
                bail!("another codemod proxy is still filling this repository")
            }
            Err(fs::TryLockError::Error(error)) => {
                return Err(error).with_context(|| format!("cannot lock {}", path.display()))
            }
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Manifest {
    commit: String,
    /// Directories whose entries are on disk, and whether everything below them is too.
    listed: BTreeMap<String, bool>,
    /// Files that hold their content. Every other file is an empty placeholder.
    real: BTreeSet<String>,
}

enum Kind {
    File,
    Directory,
    Missing,
}

/// One repository's directory in the mirror, at the commit of its current snapshot.
struct Checkout<'a> {
    backend: &'a dyn Backend,
    repository: Repository,
    directory: PathBuf,
    manifest_path: PathBuf,
    manifest: Manifest,
    _lock: Arc<fs::File>,
}

impl<'a> Checkout<'a> {
    fn open(mirror: &Mirror, backend: &'a dyn Backend, repository: Repository) -> Result<Self> {
        let relative = format!("{}/{}", backend.host(), repository.slug);
        let directory = safe_join(&mirror.root, &relative)?;
        let manifest_path = safe_join(&mirror.state, &format!("{relative}.json"))?;
        let lock = lock(&manifest_path.with_extension("lock"))?;
        let recorded: Option<Manifest> = fs::read(&manifest_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        // A directory the proxy has no record of, or a clone, may hold someone's work.
        let occupied = directory.is_dir() && fs::read_dir(&directory)?.next().is_some();
        if occupied && (recorded.is_none() || directory.join(".git").exists()) {
            return Err(foreign(&directory, &repository.slug));
        }
        let mut manifest = recorded.unwrap_or_default();
        let fresh = manifest.commit != repository.commit || !directory.is_dir();
        if fresh {
            // Files of another commit would be searched as if they were current. A record does
            // not prove that what is there now is the proxy's, so look before deleting.
            if directory.exists() {
                if foreign_file(&directory)?.is_some() {
                    return Err(foreign(&directory, &repository.slug));
                }
                fs::remove_dir_all(&directory)
                    .with_context(|| format!("cannot clear {}", directory.display()))?;
            }
            manifest = Manifest {
                commit: repository.commit.clone(),
                ..Manifest::default()
            };
        }
        fs::create_dir_all(&directory)?;
        // The record outlives the mirror, which anyone may delete from: trust only what is
        // still on disk.
        manifest.real.retain(|path| directory.join(path).is_file());
        manifest
            .listed
            .retain(|listed, _| directory.join(listed).is_dir());
        let checkout = Self {
            backend,
            repository,
            directory,
            manifest_path,
            manifest,
            _lock: lock,
        };
        // Recorded before anything is written, so that a fill that fails halfway leaves a
        // directory the proxy still knows as its own.
        if fresh {
            checkout.save()?;
        }
        Ok(checkout)
    }

    /// Forgets the listings that cover `directory`. Returns whether there were any.
    fn forget_listings(&mut self, directory: &str) -> bool {
        let before = self.manifest.listed.len();
        self.manifest.listed.retain(|listed, deep| {
            let below = listed.is_empty() || directory.starts_with(&format!("{listed}/"));
            !(listed == directory || (*deep && below))
        });
        self.manifest.listed.len() != before
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.manifest_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = self.manifest_path.with_extension("json.tmp");
        fs::write(&temporary, serde_json::to_vec(&self.manifest)?)?;
        fs::rename(&temporary, &self.manifest_path)?;
        Ok(())
    }

    fn is_listed(&self, directory: &str, recursive: bool) -> bool {
        self.manifest.listed.iter().any(|(listed, deep)| {
            let below = listed.is_empty() || directory.starts_with(&format!("{listed}/"));
            (listed == directory && (*deep || !recursive)) || (*deep && below)
        })
    }

    /// Creates the entries of `directory`, files as empty placeholders. Returns false when
    /// `budget` ran out first.
    fn list(&mut self, directory: &str, recursive: bool, budget: &mut usize) -> Result<bool> {
        if self.is_listed(directory, recursive) {
            return Ok(true);
        }
        let mut after = None;
        loop {
            let page =
                self.backend
                    .list(&self.repository, directory, recursive, after.as_deref())?;
            for entry in &page.entries {
                let path = safe_join(&self.directory, &entry.path)?;
                if entry.directory {
                    fs::create_dir_all(&path)?;
                } else if !path.exists() {
                    write_read_only(&path, b"")?;
                }
            }
            *budget = budget.saturating_sub(page.entries.len());
            after = page.after;
            if after.is_none() {
                break;
            }
            if *budget == 0 {
                return Ok(false);
            }
        }
        self.manifest.listed.insert(directory.to_owned(), recursive);
        Ok(true)
    }

    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<()> {
        if !self.manifest.real.contains(path) {
            let target = safe_join(&self.directory, path)?;
            if target.symlink_metadata().is_ok() && !ours(&target) {
                return Err(foreign(&self.directory, &self.repository.slug));
            }
            write_read_only(&target, bytes)?;
            self.manifest.real.insert(path.to_owned());
        }
        Ok(())
    }

    fn fetch(&mut self, paths: &[String]) -> Result<()> {
        let wanted: Vec<String> = paths
            .iter()
            .filter(|path| !self.manifest.real.contains(*path))
            .cloned()
            .collect();
        if wanted.is_empty() {
            return Ok(());
        }
        for (path, bytes) in self.backend.read(&self.repository, &wanted)? {
            self.write(&path, &bytes)?;
        }
        Ok(())
    }

    fn kind(&mut self, sub: &str, budget: &mut usize) -> Result<Kind> {
        if sub.is_empty() {
            return Ok(Kind::Directory);
        }
        let parent = sub.rsplit_once('/').map_or("", |(parent, _)| parent);
        self.list(parent, false, budget)?;
        let path = safe_join(&self.directory, sub)?;
        // Missing from a directory listed earlier: perhaps deleted since, so list it again.
        if !path.exists() && self.forget_listings(parent) {
            self.list(parent, false, budget)?;
        }
        Ok(if path.is_dir() {
            Kind::Directory
        } else if path.is_file() {
            Kind::File
        } else {
            Kind::Missing
        })
    }

    /// The placeholders below `sub`, relative to the repository root.
    fn placeholders(&self, sub: &str) -> Result<Vec<String>> {
        let mut pending = vec![sub.to_owned()];
        let mut files = Vec::new();
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(safe_join(&self.directory, &directory)?)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = if directory.is_empty() {
                    name
                } else {
                    format!("{directory}/{name}")
                };
                if entry.file_type()?.is_dir() {
                    pending.push(path);
                } else if !self.manifest.real.contains(&path) {
                    files.push(path);
                }
            }
        }
        files.sort();
        Ok(files)
    }
}

fn write_read_only(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if path.symlink_metadata().is_ok() {
        fs::remove_file(path)?;
    }
    fs::write(path, bytes).with_context(|| format!("cannot write {}", path.display()))?;
    let mut permissions = fs::metadata(path)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(path, permissions)?;
    Ok(())
}

struct Run<'a, 's> {
    mirror: &'a Mirror,
    backend: &'a dyn Backend,
    limits: &'a Limits,
    started: Instant,
    listing_budget: usize,
    fetch_budget: usize,
    notes: Vec<String>,
    sink: Option<&'s mut dyn Sink>,
    /// The sink needs nothing more.
    stopped: bool,
}

/// Puts on disk what `invocation` is about to read from the mirror. Operands outside the mirror
/// are ignored, and the backend is not contacted when there are no others.
pub fn prepare(
    mirror: &Mirror,
    backend: &dyn Backend,
    invocation: &Invocation,
    cwd: &Path,
    limits: &Limits,
) -> Result<Outcome> {
    fill(mirror, backend, invocation, cwd, limits, None)
}

/// Like [`prepare`] for a search, but hands `sink` each page of matching files as soon as it is
/// written, and every other operand below the mirror once it is ready. Stops when the sink says
/// it needs no more.
pub fn prepare_streaming(
    mirror: &Mirror,
    backend: &dyn Backend,
    invocation: &Invocation,
    cwd: &Path,
    limits: &Limits,
    sink: &mut dyn Sink,
) -> Result<Outcome> {
    fill(mirror, backend, invocation, cwd, limits, Some(sink))
}

fn fill(
    mirror: &Mirror,
    backend: &dyn Backend,
    invocation: &Invocation,
    cwd: &Path,
    limits: &Limits,
    sink: Option<&mut dyn Sink>,
) -> Result<Outcome> {
    let targets: Vec<Target> = invocation
        .operands
        .iter()
        .filter_map(|operand| mirror.target(cwd, operand))
        .collect();
    if targets.is_empty() || invocation.need == Need::Nothing {
        return Ok(Outcome::default());
    }
    fs::create_dir_all(&mirror.root)?;
    let mut run = Run {
        mirror,
        backend,
        limits,
        started: Instant::now(),
        listing_budget: limits.listed_entries,
        fetch_budget: limits.fetched_files,
        notes: Vec::new(),
        sink,
        stopped: false,
    };
    for target in targets {
        if run.stopped {
            break;
        }
        run.target(target, &invocation.need)?;
    }
    Ok(Outcome { notes: run.notes })
}

impl<'a> Run<'a, '_> {
    fn found(&mut self, paths: &[PathBuf]) -> Result<()> {
        if let Some(sink) = self.sink.as_deref_mut() {
            if !paths.is_empty() && !sink.found(paths)? {
                self.stopped = true;
            }
        }
        Ok(())
    }

    fn operand(&mut self, path: &Path) -> Result<()> {
        if let Some(sink) = self.sink.as_deref_mut() {
            if !sink.operand(path)? {
                self.stopped = true;
            }
        }
        Ok(())
    }

    fn open(&self, repository: &Repository) -> Result<Checkout<'a>> {
        Checkout::open(self.mirror, self.backend, repository.clone())
    }

    /// Whether the index holds `host`'s repositories, noting it when it does not.
    fn serves(&mut self, host: &str) -> bool {
        let served = host == self.backend.host();
        if !served {
            self.notes.push(format!(
                "{host} is not indexed; only {} is",
                self.backend.host()
            ));
        }
        served
    }

    fn target(&mut self, target: Target, need: &Need) -> Result<()> {
        match target {
            Target::Hosts => {
                let host = self.backend.host().to_owned();
                fs::create_dir_all(safe_join(&self.mirror.root, &host)?)?;
                // Listing the mirror's root shows only the host.
                if !matches!(need, Need::Tree { recursive: false } | Need::Operands) {
                    self.target(Target::Owners { host, owner: None }, need)?;
                }
            }
            Target::Owners { host, owner } => {
                if !self.serves(&host) {
                    return Ok(());
                }
                let named = self.backend.repositories(owner.as_deref())?;
                // Every named repository gets its directory, so listing the mirror shows them.
                for slug in &named.slugs {
                    fs::create_dir_all(safe_join(&self.mirror.root, &format!("{host}/{slug}"))?)?;
                }
                let partial = named.more.then(|| match &owner {
                    Some(owner) => format!(
                        "only the {} highest-ranked repositories of {owner} are here; name a repository to reach another",
                        named.slugs.len()
                    ),
                    None => format!(
                        "{host} holds too many repositories to list; only the owners of the {} highest-ranked are here. Name an owner or a repository to reach any other, such as {host}/<owner>/<repository>",
                        named.slugs.len()
                    ),
                });
                match need {
                    Need::Search(query) if named.more && owner.is_none() => {
                        self.search(None, query, "")?
                    }
                    Need::Search(query) => {
                        self.notes.extend(partial);
                        self.search(Some(&named.slugs), query, "")?
                    }
                    Need::Everything | Need::Tree { recursive: true }
                        if named.more && owner.is_none() =>
                    {
                        self.notes.push(
                            "the index holds too many repositories to read them all; name a repository".into(),
                        );
                    }
                    Need::Everything | Need::Tree { recursive: true } => {
                        self.notes.extend(partial);
                        for slug in &named.slugs {
                            let Some(repository) = self.backend.repository(slug)? else {
                                continue;
                            };
                            if matches!(need, Need::Everything) {
                                self.everything(&repository, "")?;
                            } else {
                                self.list(&repository, "", true)?;
                            }
                        }
                    }
                    Need::Tree { recursive: false } | Need::Operands => self.notes.extend(partial),
                    Need::Nothing => {}
                }
            }
            Target::Path { host, slug, sub } => {
                if !self.serves(&host) {
                    return Ok(());
                }
                let Some(repository) = self.backend.repository(&slug)? else {
                    self.notes
                        .push(format!("{slug} is not an indexed repository"));
                    return Ok(());
                };
                let mut checkout = self.open(&repository)?;
                let kind = checkout.kind(&sub, &mut self.listing_budget)?;
                match kind {
                    Kind::Missing => {}
                    Kind::File if matches!(need, Need::Tree { .. }) => {}
                    Kind::File => checkout.fetch(std::slice::from_ref(&sub))?,
                    Kind::Directory => {}
                }
                checkout.save()?;
                if !matches!(kind, Kind::Directory) {
                    self.operand(&safe_join(&checkout.directory, &sub)?)?;
                }
                if matches!(kind, Kind::Directory) {
                    match need {
                        Need::Search(query) => self.search(Some(&[slug]), query, &sub)?,
                        Need::Everything => self.everything(&repository, &sub)?,
                        Need::Tree { recursive } => self.list(&repository, &sub, *recursive)?,
                        Need::Operands => self.list(&repository, &sub, false)?,
                        Need::Nothing => {}
                    }
                }
            }
        }
        Ok(())
    }

    fn list(&mut self, repository: &Repository, sub: &str, recursive: bool) -> Result<()> {
        let mut checkout = self.open(repository)?;
        if !checkout.list(sub, recursive, &mut self.listing_budget)? {
            self.notes.push(format!(
                "{} has more than {} entries; the listing is incomplete",
                repository.slug, self.limits.listed_entries
            ));
        }
        checkout.save()
    }

    fn everything(&mut self, repository: &Repository, sub: &str) -> Result<()> {
        self.list(repository, sub, true)?;
        let mut checkout = self.open(repository)?;
        let placeholders = checkout.placeholders(sub)?;
        let fetched = placeholders.len().min(self.fetch_budget);
        checkout.fetch(&placeholders[..fetched])?;
        self.fetch_budget -= fetched;
        if fetched < placeholders.len() {
            self.notes.push(format!(
                "fetched {fetched} of {} files in {}; the rest are empty, so results are incomplete",
                placeholders.len(),
                repository.slug
            ));
        }
        checkout.save()
    }

    /// Writes the files below `sub` that the index says can match `query`, in the repositories
    /// `scope` names or in every indexed one.
    fn search(&mut self, scope: Option<&[String]>, query: &Query, sub: &str) -> Result<()> {
        let chunks: Vec<Option<&[String]>> = match scope {
            Some(slugs) => slugs
                .chunks(self.backend.scope_limit().max(1))
                .map(Some)
                .collect(),
            None => vec![None],
        };
        let mut written = 0;
        for chunk in chunks {
            let mut checkouts: BTreeMap<String, Checkout<'a>> = BTreeMap::new();
            let mut after = None;
            loop {
                let Some(page) = self.backend.search(chunk, query, sub, after.as_ref())? else {
                    let Some(slugs) = scope else {
                        self.notes.push(
                            "the index cannot run this query, and holds too many repositories to fetch every file instead; name a repository".into(),
                        );
                        return Ok(());
                    };
                    self.notes.push(
                        "the index cannot run this query; fetching every file instead".into(),
                    );
                    for slug in slugs {
                        if self.stopped {
                            break;
                        }
                        if let Some(repository) = self.backend.repository(slug)? {
                            self.everything(&repository, sub)?;
                            let directory = self.open(&repository)?.directory;
                            self.operand(&safe_join(&directory, sub)?)?;
                        }
                    }
                    return Ok(());
                };
                let mut ready = Vec::new();
                for file in page.files {
                    let checkout = match checkouts.entry(file.repository.slug.clone()) {
                        Entry::Occupied(entry) => entry.into_mut(),
                        Entry::Vacant(entry) => entry.insert(self.open(&file.repository)?),
                    };
                    match file.source {
                        Some(source) => checkout.write(&file.path, source.as_bytes())?,
                        None => checkout.fetch(std::slice::from_ref(&file.path))?,
                    }
                    // A file the snapshot no longer has is not written.
                    if checkout.manifest.real.contains(&file.path) {
                        ready.push(safe_join(&checkout.directory, &file.path)?);
                    }
                    written += 1;
                }
                self.found(&ready)?;
                after = page.after;
                if after.is_none() || self.stopped {
                    break;
                }
                if written >= self.limits.matched_files
                    || self.started.elapsed() > self.limits.search_time
                {
                    self.notes.push(format!(
                        "stopped after {written} matching files; results are incomplete"
                    ));
                    break;
                }
            }
            for checkout in checkouts.values() {
                checkout.save()?;
            }
            if self.stopped {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use regex::Regex;
    use serde_json::{json, Value};

    use super::*;
    use crate::backend::{Entry, ListPage, MatchedFile, Named, SearchPage};
    use crate::tools::parse;

    /// Paths with their content.
    type Files = &'static [(&'static str, &'static str)];

    /// An index held in memory that serves two entries or matches per page.
    struct Index {
        repositories: Vec<(Repository, BTreeMap<String, String>)>,
        calls: Cell<usize>,
        /// Like a very large index, names only its first `n` repositories and says there are more.
        ranked: Option<usize>,
        /// Leaves the text out of search pages.
        textless: bool,
    }

    impl Index {
        fn new(repositories: &[(&str, &str, Files)]) -> Self {
            Self {
                repositories: repositories
                    .iter()
                    .map(|(slug, commit, files)| {
                        let repository = Repository {
                            slug: (*slug).into(),
                            commit: (*commit).into(),
                            handle: json!(slug),
                        };
                        let files = files
                            .iter()
                            .map(|(path, source)| ((*path).to_owned(), (*source).to_owned()))
                            .collect();
                        (repository, files)
                    })
                    .collect(),
                calls: Cell::new(0),
                ranked: None,
                textless: false,
            }
        }

        fn files(&self, repository: &Repository) -> &BTreeMap<String, String> {
            &self
                .repositories
                .iter()
                .find(|(candidate, _)| candidate.slug == repository.slug)
                .unwrap()
                .1
        }
    }

    impl Backend for Index {
        fn repository(&self, slug: &str) -> Result<Option<Repository>> {
            self.calls.set(self.calls.get() + 1);
            Ok(self
                .repositories
                .iter()
                .map(|(repository, _)| repository)
                .find(|repository| repository.slug == slug)
                .cloned())
        }

        fn repositories(&self, owner: Option<&str>) -> Result<Named> {
            self.calls.set(self.calls.get() + 1);
            let slugs: Vec<String> = self
                .repositories
                .iter()
                .map(|(repository, _)| repository.slug.clone())
                .filter(|slug| owner.map_or(true, |owner| slug.split('/').next() == Some(owner)))
                .collect();
            let shown = self.ranked.unwrap_or(slugs.len());
            Ok(Named {
                more: shown < slugs.len(),
                slugs: slugs.into_iter().take(shown).collect(),
            })
        }

        fn host(&self) -> &str {
            "github.com"
        }

        fn scope_limit(&self) -> usize {
            2
        }

        fn search(
            &self,
            scope: Option<&[String]>,
            query: &Query,
            directory: &str,
            after: Option<&Value>,
        ) -> Result<Option<SearchPage>> {
            let Query::Regex(regex) = query else {
                return Ok(None);
            };
            let regex = Regex::new(regex)?;
            let prefix = format!("{directory}/");
            let mut matches = Vec::new();
            for (repository, files) in &self.repositories {
                if scope.is_some_and(|scope| !scope.contains(&repository.slug)) {
                    continue;
                }
                for (file, source) in files {
                    if regex.is_match(source) && (directory.is_empty() || file.starts_with(&prefix))
                    {
                        matches.push(MatchedFile {
                            repository: repository.clone(),
                            path: file.clone(),
                            source: (!self.textless).then(|| source.clone()),
                        });
                    }
                }
            }
            let start = after.and_then(Value::as_u64).unwrap_or(0) as usize;
            let end = (start + 2).min(matches.len());
            let more = end < matches.len();
            Ok(Some(SearchPage {
                files: matches.drain(start..end).collect(),
                after: more.then(|| json!(end)),
            }))
        }

        fn list(
            &self,
            repository: &Repository,
            directory: &str,
            recursive: bool,
            after: Option<&str>,
        ) -> Result<ListPage> {
            let prefix = if directory.is_empty() {
                String::new()
            } else {
                format!("{directory}/")
            };
            let mut entries = BTreeMap::new();
            for file in self.files(repository).keys() {
                let Some(rest) = file.strip_prefix(&prefix) else {
                    continue;
                };
                match rest.split_once('/') {
                    Some((child, _)) if !recursive => {
                        entries.insert(format!("{prefix}{child}"), true)
                    }
                    _ => entries.insert(file.clone(), false),
                };
            }
            let mut entries: Vec<Entry> = entries
                .into_iter()
                .filter(|(path, _)| after.map_or(true, |after| path.as_str() > after))
                .map(|(path, directory)| Entry { path, directory })
                .collect();
            let more = entries.len() > 2;
            entries.truncate(2);
            let after = entries.last().filter(|_| more).map(|e| e.path.clone());
            Ok(ListPage { entries, after })
        }

        fn read(
            &self,
            repository: &Repository,
            paths: &[String],
        ) -> Result<Vec<(String, Vec<u8>)>> {
            let files = self.files(repository);
            Ok(paths
                .iter()
                .filter_map(|path| Some((path.clone(), files.get(path)?.as_bytes().to_vec())))
                .collect())
        }
    }

    const WEB: Files = &[
        ("README.md", "# web\n"),
        ("src/a.ts", "export const alpha = 1;\n"),
        ("src/b.ts", "export const beta = 2;\n"),
        ("src/deep/c.ts", "const alpha = beta;\n"),
        ("test/a.test.ts", "alpha();\n"),
    ];

    struct Fixture {
        directory: tempfile::TempDir,
        mirror: Mirror,
    }

    impl Fixture {
        fn new() -> Self {
            let directory = tempfile::tempdir().unwrap();
            let mirror = Mirror::new(
                directory.path().join("code"),
                directory.path().join("state"),
            );
            Self { directory, mirror }
        }

        fn run(&self, index: &Index, tool: &str, line: &str) -> Outcome {
            self.run_with(index, tool, line, &Limits::default())
        }

        fn run_with(&self, index: &Index, tool: &str, line: &str, limits: &Limits) -> Outcome {
            self.try_run(index, tool, line, limits).unwrap()
        }

        fn try_run(
            &self,
            index: &Index,
            tool: &str,
            line: &str,
            limits: &Limits,
        ) -> Result<Outcome> {
            let args: Vec<String> = line.split_whitespace().map(String::from).collect();
            let invocation = parse(tool, &args);
            prepare(
                &self.mirror,
                index,
                &invocation,
                self.directory.path(),
                limits,
            )
        }

        /// Every file below the mirror with its content, by path relative to the mirror.
        fn files(&self) -> BTreeMap<String, String> {
            let mut pending = vec![self.mirror.root.clone()];
            let mut files = BTreeMap::new();
            while let Some(directory) = pending.pop() {
                for entry in fs::read_dir(directory).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        pending.push(path);
                    } else {
                        let relative = path.strip_prefix(&self.mirror.root).unwrap();
                        files.insert(
                            relative.to_string_lossy().into_owned(),
                            fs::read_to_string(&path).unwrap(),
                        );
                    }
                }
            }
            files
        }
    }

    fn real(files: &BTreeMap<String, String>) -> Vec<&str> {
        files
            .iter()
            .filter(|(_, content)| !content.is_empty())
            .map(|(path, _)| path.as_str())
            .collect()
    }

    /// Records what a streamed fill hands over, with the content on disk at that moment.
    struct Recorder {
        root: PathBuf,
        /// Stop after this many pages.
        pages: usize,
        found: Vec<Vec<(String, String)>>,
        operands: Vec<String>,
    }

    impl Recorder {
        fn new(fixture: &Fixture, pages: usize) -> Self {
            Self {
                root: fixture.mirror.root.clone(),
                pages,
                found: Vec::new(),
                operands: Vec::new(),
            }
        }

        fn relative(&self, path: &Path) -> String {
            path.strip_prefix(&self.root).unwrap().display().to_string()
        }
    }

    impl Sink for Recorder {
        fn found(&mut self, paths: &[PathBuf]) -> Result<bool> {
            let page = paths
                .iter()
                .map(|path| (self.relative(path), fs::read_to_string(path).unwrap()))
                .collect();
            self.found.push(page);
            Ok(self.found.len() < self.pages)
        }

        fn operand(&mut self, path: &Path) -> Result<bool> {
            self.operands.push(self.relative(path));
            Ok(true)
        }
    }

    fn stream(fixture: &Fixture, index: &Index, line: &str, sink: &mut Recorder) -> Outcome {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        let invocation = parse("rg", &args);
        let cwd = fixture.directory.path();
        prepare_streaming(
            &fixture.mirror,
            index,
            &invocation,
            cwd,
            &Limits::default(),
            sink,
        )
        .unwrap()
    }

    #[test]
    fn a_streamed_search_hands_over_each_page_once_its_files_are_on_disk() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        let mut sink = Recorder::new(&fixture, usize::MAX);

        stream(
            &fixture,
            &index,
            "alpha code/github.com/acme/web",
            &mut sink,
        );

        let alpha = |path: &str, text: &str| (format!("github.com/acme/web/{path}"), text.into());
        assert_eq!(
            sink.found,
            [
                vec![
                    alpha("src/a.ts", "export const alpha = 1;\n"),
                    alpha("src/deep/c.ts", "const alpha = beta;\n"),
                ],
                vec![alpha("test/a.test.ts", "alpha();\n")],
            ]
        );
    }

    #[test]
    fn a_streamed_search_stops_fetching_once_the_tool_needs_no_more() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        let mut sink = Recorder::new(&fixture, 1);

        let outcome = stream(
            &fixture,
            &index,
            "alpha code/github.com/acme/web",
            &mut sink,
        );

        assert_eq!(sink.found.len(), 1);
        assert_eq!(
            real(&fixture.files()),
            [
                "github.com/acme/web/src/a.ts",
                "github.com/acme/web/src/deep/c.ts"
            ]
        );
        assert!(outcome.notes.is_empty());
    }

    #[test]
    fn a_streamed_search_hands_over_a_file_operand_as_given_even_when_it_is_missing() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        let mut sink = Recorder::new(&fixture, usize::MAX);

        stream(
            &fixture,
            &index,
            "alpha code/github.com/acme/web/src/a.ts code/github.com/acme/web/src/gone.ts",
            &mut sink,
        );

        assert_eq!(
            sink.operands,
            [
                "github.com/acme/web/src/a.ts",
                "github.com/acme/web/src/gone.ts"
            ]
        );
        assert!(sink.found.is_empty());
        assert_eq!(real(&fixture.files()), ["github.com/acme/web/src/a.ts"]);
    }

    #[test]
    fn a_recursive_search_writes_the_matching_files_with_their_content() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        let outcome = fixture.run(&index, "rg", "alpha code/github.com/acme/web");

        let files = fixture.files();
        assert_eq!(
            real(&files),
            [
                "github.com/acme/web/src/a.ts",
                "github.com/acme/web/src/deep/c.ts",
                "github.com/acme/web/test/a.test.ts"
            ]
        );
        assert_eq!(
            files["github.com/acme/web/src/a.ts"],
            "export const alpha = 1;\n"
        );
        assert!(outcome.notes.is_empty());
    }

    #[test]
    fn a_search_of_a_subdirectory_stays_inside_it() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        fixture.run(&index, "grep", "-rn alpha code/github.com/acme/web/src");

        assert_eq!(
            real(&fixture.files()),
            [
                "github.com/acme/web/src/a.ts",
                "github.com/acme/web/src/deep/c.ts"
            ]
        );
    }

    #[test]
    fn a_search_of_the_mirror_root_reaches_every_repository() {
        let fixture = Fixture::new();
        let index = Index::new(&[
            ("acme/web", "c1", WEB),
            ("acme/api", "c1", &[("main.go", "var alpha int\n")]),
            ("other/lib", "c1", &[("lib.rs", "fn alpha() {}\n")]),
        ]);

        fixture.run(&index, "rg", "-l alpha code");

        let files = fixture.files();
        assert!(files.contains_key("github.com/acme/api/main.go"));
        assert!(files.contains_key("github.com/other/lib/lib.rs"));
        assert!(files.contains_key("github.com/acme/web/src/a.ts"));
    }

    #[test]
    fn the_root_of_an_index_too_large_to_name_its_repositories_is_still_searched() {
        let fixture = Fixture::new();
        let mut index = Index::new(&[
            ("acme/web", "c1", WEB),
            ("other/lib", "c1", &[("lib.rs", "fn alpha() {}\n")]),
        ]);
        index.ranked = Some(1);

        let outcome = fixture.run(&index, "rg", "-l alpha code");

        let files = fixture.files();
        assert!(files.contains_key("github.com/acme/web/src/a.ts"));
        assert!(files.contains_key("github.com/other/lib/lib.rs"));
        assert!(outcome.notes.is_empty());
    }

    #[test]
    fn every_file_of_an_index_too_large_to_name_its_repositories_is_not_fetched() {
        let fixture = Fixture::new();
        let mut index = Index::new(&[
            ("acme/web", "c1", WEB),
            ("other/lib", "c1", &[("lib.rs", "fn alpha() {}\n")]),
        ]);
        index.ranked = Some(1);

        let outcome = fixture.run(&index, "grep", "-rL alpha code");

        assert!(fixture.files().is_empty());
        assert_eq!(
            outcome.notes,
            ["the index holds too many repositories to read them all; name a repository"]
        );
    }

    #[test]
    fn listing_the_host_of_a_large_index_shows_its_top_owners_and_says_there_are_more() {
        let fixture = Fixture::new();
        let mut index = Index::new(&[
            ("acme/web", "c1", WEB),
            ("other/lib", "c1", &[("lib.rs", "fn alpha() {}\n")]),
        ]);
        index.ranked = Some(1);

        let outcome = fixture.run(&index, "ls", "code/github.com");

        let host = fixture.mirror.root.join("github.com");
        assert!(host.join("acme").is_dir());
        assert!(!host.join("other").exists());
        assert_eq!(outcome.notes.len(), 1);
        assert!(outcome.notes[0].starts_with("github.com holds too many repositories to list"));
    }

    #[test]
    fn a_match_the_search_page_left_without_text_is_read_separately() {
        let fixture = Fixture::new();
        let mut index = Index::new(&[("acme/web", "c1", WEB)]);
        index.textless = true;

        fixture.run(&index, "rg", "alpha code/github.com/acme/web/src");

        let files = fixture.files();
        assert_eq!(
            files["github.com/acme/web/src/a.ts"],
            "export const alpha = 1;\n"
        );
        assert_eq!(
            files["github.com/acme/web/src/deep/c.ts"],
            "const alpha = beta;\n"
        );
    }

    #[test]
    fn a_file_operand_gets_its_content_and_its_siblings_stay_empty() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        fixture.run(&index, "cat", "code/github.com/acme/web/src/b.ts");

        let files = fixture.files();
        assert_eq!(
            files["github.com/acme/web/src/b.ts"],
            "export const beta = 2;\n"
        );
        assert_eq!(files["github.com/acme/web/src/a.ts"], "");
    }

    #[test]
    fn listing_a_directory_creates_its_children_without_content() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        fixture.run(&index, "ls", "-la code/github.com/acme/web");

        let files = fixture.files();
        assert_eq!(
            files.keys().collect::<Vec<_>>(),
            ["github.com/acme/web/README.md"]
        );
        assert!(fixture.mirror.root.join("github.com/acme/web/src").is_dir());
        assert!(real(&files).is_empty());
    }

    #[test]
    fn a_new_snapshot_commit_discards_the_files_of_the_old_one() {
        let fixture = Fixture::new();
        fixture.run(
            &Index::new(&[("acme/web", "c1", WEB)]),
            "rg",
            "alpha code/github.com/acme/web",
        );

        let moved = Index::new(&[(
            "acme/web",
            "c2",
            &[("src/b.ts", "export const alpha = 3;\n")],
        )]);
        fixture.run(&moved, "rg", "alpha code/github.com/acme/web");

        assert_eq!(real(&fixture.files()), ["github.com/acme/web/src/b.ts"]);
    }

    #[test]
    fn options_that_need_every_file_fetch_every_file() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        fixture.run(&index, "grep", "-rL alpha code/github.com/acme/web");

        assert_eq!(real(&fixture.files()).len(), WEB.len());
    }

    #[test]
    fn stopping_at_a_limit_is_reported() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        let limits = Limits {
            matched_files: 2,
            ..Limits::default()
        };

        let outcome = fixture.run_with(&index, "rg", "alpha code/github.com/acme/web", &limits);

        assert_eq!(real(&fixture.files()).len(), 2);
        assert_eq!(
            outcome.notes,
            ["stopped after 2 matching files; results are incomplete"]
        );
    }

    #[test]
    fn paths_outside_the_mirror_never_reach_the_backend() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        fixture.run(&index, "rg", "alpha elsewhere");

        assert_eq!(index.calls.get(), 0);
        assert!(!fixture.mirror.root.exists());
    }

    #[test]
    fn an_unknown_repository_is_reported() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        let outcome = fixture.run(&index, "rg", "alpha code/github.com/acme/nope");

        assert_eq!(outcome.notes, ["acme/nope is not an indexed repository"]);
    }

    #[test]
    fn a_host_the_index_does_not_hold_is_reported() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        let outcome = fixture.run(&index, "rg", "alpha code/gitlab.com/acme/web");

        assert_eq!(
            outcome.notes,
            ["gitlab.com is not indexed; only github.com is"]
        );
        assert!(fixture.files().is_empty());
    }

    #[test]
    fn files_deleted_from_the_mirror_are_fetched_again() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        fixture.run(&index, "rg", "alpha code/github.com/acme/web");
        let repository = fixture.mirror.root.join("github.com/acme/web");
        make_writable(&repository);
        fs::remove_dir_all(&repository).unwrap();

        fixture.run(&index, "rg", "alpha code/github.com/acme/web");

        assert_eq!(
            fixture.files()["github.com/acme/web/src/a.ts"],
            "export const alpha = 1;\n"
        );
    }

    #[test]
    fn a_directory_deleted_from_a_listed_tree_is_listed_again() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        fixture.run(&index, "find", "code/github.com/acme/web");
        let src = fixture.mirror.root.join("github.com/acme/web/src");
        make_writable(&src);
        fs::remove_dir_all(&src).unwrap();

        fixture.run(&index, "cat", "code/github.com/acme/web/src/b.ts");

        assert_eq!(
            fixture.files()["github.com/acme/web/src/b.ts"],
            "export const beta = 2;\n"
        );
    }

    /// Mirrored files are read-only; a test deleting them first makes them writable.
    fn make_writable(path: &Path) {
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap().path();
            if entry.is_dir() {
                make_writable(&entry);
            } else {
                let mut permissions = fs::metadata(&entry).unwrap().permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                permissions.set_readonly(false);
                fs::set_permissions(&entry, permissions).unwrap();
            }
        }
    }

    #[test]
    fn a_directory_the_proxy_did_not_write_is_left_alone() {
        for existing in ["notes.txt", ".git/HEAD"] {
            let fixture = Fixture::new();
            let index = Index::new(&[("acme/web", "c1", WEB)]);
            let own = fixture
                .mirror
                .root
                .join("github.com/acme/web")
                .join(existing);
            fs::create_dir_all(own.parent().unwrap()).unwrap();
            fs::write(&own, "mine\n").unwrap();

            let result = fixture.try_run(
                &index,
                "rg",
                "alpha code/github.com/acme/web",
                &Limits::default(),
            );

            assert!(result.is_err(), "{existing}");
            assert_eq!(fs::read_to_string(&own).unwrap(), "mine\n");
        }
    }

    #[test]
    fn files_put_where_a_mirrored_repository_was_are_left_alone() {
        let fixture = Fixture::new();
        fixture.run(
            &Index::new(&[("acme/web", "c1", WEB)]),
            "cat",
            "code/github.com/acme/web/README.md",
        );
        let web = fixture.mirror.root.join("github.com/acme/web");
        make_writable(&web);
        fs::remove_dir_all(&web).unwrap();
        fs::create_dir_all(&web).unwrap();
        fs::write(web.join("notes.txt"), "mine\n").unwrap();

        let result = fixture.try_run(
            &Index::new(&[("acme/web", "c2", WEB)]),
            "rg",
            "alpha code/github.com/acme/web",
            &Limits::default(),
        );

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(web.join("notes.txt")).unwrap(), "mine\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_inside_a_repository_is_never_written_through() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);
        fixture.run(&index, "ls", "code/github.com/acme/web");
        let elsewhere = fixture.directory.path().join("work");
        fs::create_dir_all(&elsewhere).unwrap();
        fs::write(elsewhere.join("a.ts"), "mine\n").unwrap();
        let src = fixture.mirror.root.join("github.com/acme/web/src");
        fs::remove_dir_all(&src).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &src).unwrap();

        let result = fixture.try_run(
            &index,
            "cat",
            "code/github.com/acme/web/src/a.ts",
            &Limits::default(),
        );

        assert!(result.is_err());
        assert_eq!(
            fs::read_to_string(elsewhere.join("a.ts")).unwrap(),
            "mine\n"
        );
    }

    #[test]
    fn mirrored_files_are_read_only() {
        let fixture = Fixture::new();
        let index = Index::new(&[("acme/web", "c1", WEB)]);

        fixture.run(&index, "cat", "code/github.com/acme/web/README.md");

        let metadata =
            fs::metadata(fixture.mirror.root.join("github.com/acme/web/README.md")).unwrap();
        assert!(metadata.permissions().readonly());
    }
}
