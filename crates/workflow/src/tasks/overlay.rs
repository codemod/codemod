//! A dry run's view of the target: what its steps would have changed so far.
//!
//! A dry run writes nothing, so without this each step would read the files
//! as they are on disk and miss what earlier steps changed. Instead, commits
//! in a dry run go here, and the steps that read files (`forEachFile`
//! callbacks, `astGrep`, `jssgTransform` in function and `dependencyGraph`
//! steps, `shard`'s file selection and filter, nested codemods) read
//! through it: they see the text earlier steps
//! left, files they renamed under their new paths, and not the files they
//! deleted. Shell steps do not run in a dry run, so they see none of it.
//! When the run ends, [`Overlay::changes`] is what it would have changed.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use butterflow_core::diff::{generate_unified_diff, DiffConfig, DiffMetadata, FileDiff};
use butterflow_core::execution::glob_overrides;
use codemod_sandbox::sandbox::engine::PendingFiles;
use ignore::Match;

use super::changes::{under, Change, PlannedChange};

pub(crate) struct Overlay {
    /// The run's target, as the run gives it.
    target: PathBuf,
    /// The target with links resolved, as files are kept under in
    /// [`PendingFiles`].
    root: PathBuf,
    /// By path relative to the target, with `/`: what is there now.
    files: Mutex<BTreeMap<String, Entry>>,
    /// By path, as in `files`: the step that last changed it here, as its
    /// position (unique: labels repeat) and label, to name it when a later
    /// commit conflicts with that change.
    writers: Mutex<BTreeMap<String, (u64, String)>>,
}

impl Overlay {
    pub fn new(target: &Path) -> Self {
        Self {
            target: target.to_path_buf(),
            root: std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf()),
            files: Mutex::default(),
            writers: Mutex::default(),
        }
    }

    fn files(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Entry>> {
        self.files.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Every text file earlier steps changed, as absolute paths under the
    /// resolved target: its text now, or `None` when it is gone. A file that
    /// is not text is left out: lookups only read text.
    pub fn snapshot(&self) -> Vec<(PathBuf, Option<String>)> {
        self.files()
            .iter()
            .filter_map(|(path, entry)| {
                let text = match entry {
                    Entry::Text(text) => Some(text.clone()),
                    Entry::Gone => None,
                    Entry::Bytes(_) => return None,
                };
                Some((under(&self.root, path), text))
            })
            .collect()
    }

    /// What earlier steps made of `path`, as text: `Some(None)` when they
    /// removed it or left a file that is not text there, `None` when it is
    /// as on disk.
    pub fn get(&self, path: &str) -> Option<Option<String>> {
        self.files().get(path).map(|entry| match entry {
            Entry::Text(text) => Some(text.clone()),
            Entry::Bytes(_) | Entry::Gone => None,
        })
    }

    /// Whether an earlier step removed `path` (deleted it or renamed it away).
    pub fn is_gone(&self, path: &str) -> bool {
        matches!(self.files().get(path), Some(Entry::Gone))
    }

    /// The text of `path` as earlier steps left it: from here, else from
    /// `file` on disk. A file that is not text is an `InvalidData` error, as
    /// reading it from disk would be.
    pub fn read(&self, path: &str, file: &Path) -> io::Result<String> {
        let entry = self.files().get(path).cloned();
        match entry {
            Some(Entry::Text(text)) => Ok(text),
            Some(Entry::Bytes(_)) => Err(not_text(path)),
            Some(Entry::Gone) => Err(gone(path)),
            None => std::fs::read_to_string(file),
        }
    }

    /// [`Self::read`] for a file that may not be text.
    pub fn read_bytes(&self, path: &str, file: &Path) -> io::Result<Vec<u8>> {
        let entry = self.files().get(path).cloned();
        match entry {
            Some(Entry::Text(text)) => Ok(text.into_bytes()),
            Some(Entry::Bytes(bytes)) => Ok(bytes.to_vec()),
            Some(Entry::Gone) => Err(gone(path)),
            None => std::fs::read(file),
        }
    }

    /// The text of a file (absolute) as earlier steps left it.
    pub fn read_file(&self, file: &Path) -> io::Result<String> {
        match self.relative(file) {
            Some(path) => self.read(&path, file),
            None => std::fs::read_to_string(file),
        }
    }

    /// Whether `path` exists as earlier steps left it.
    pub fn exists(&self, path: &str) -> bool {
        match self.files().get(path) {
            Some(entry) => entry.exists(),
            None => under(&self.target, path).exists(),
        }
    }

    /// Whether files may be moved to `destinations` as earlier steps left
    /// the target, as a real run would find it: no parent of one is a file
    /// (here, on disk, or another destination), and none is a directory.
    pub fn check_destinations(&self, destinations: &[&str]) -> Result<(), String> {
        let files = self.files();
        let is_file = |path: &str| match files.get(path) {
            Some(entry) => entry.exists(),
            None => under(&self.target, path).is_file(),
        };
        for to in destinations {
            let parts: Vec<&str> = to.split('/').collect();
            for end in 1..parts.len() {
                let ancestor = parts[..end].join("/");
                if is_file(&ancestor) || destinations.contains(&ancestor.as_str()) {
                    return Err(format!(
                        "cannot move a file to '{to}': '{ancestor}' is a file"
                    ));
                }
            }
            let inside = format!("{to}/");
            let has_files = files
                .range(inside.clone()..)
                .take_while(|(path, _)| path.starts_with(&inside))
                .any(|(_, entry)| entry.exists());
            if has_files || under(&self.target, to).is_dir() {
                return Err(format!("cannot move a file to '{to}': it is a directory"));
            }
        }
        Ok(())
    }

    /// The step (position, label) that last changed `path` here, if one did.
    pub fn writer(&self, path: &str) -> Option<(u64, String)> {
        self.writers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(path)
            .cloned()
    }

    /// Record a step's checked plan as done, by the step at `position`,
    /// labeled `label`.
    pub fn apply(&self, planned: &[PlannedChange], position: u64, label: &str) {
        {
            let mut writers = self.writers.lock().unwrap_or_else(|e| e.into_inner());
            let step = (position, label.to_string());
            for plan in planned {
                writers.insert(plan.path.clone(), step.clone());
                if let Change::Move { to, .. } = &plan.change {
                    writers.insert(to.clone(), step.clone());
                }
            }
        }
        let mut files = self.files();
        // Files that move away first, so a file moved onto the path another
        // one left keeps its new text.
        for plan in planned {
            if matches!(plan.change, Change::Delete | Change::Move { .. }) {
                files.insert(plan.path.clone(), Entry::Gone);
            }
        }
        for plan in planned {
            match &plan.change {
                Change::Edit(text) | Change::Create(text) => {
                    files.insert(plan.path.clone(), Entry::Text(text.clone()));
                }
                Change::Move { to, bytes } => {
                    files.insert(to.clone(), Entry::of(bytes.clone()));
                }
                Change::Delete => {}
            }
        }
    }

    /// Files earlier steps left directly in `dir` (relative, `""` for the
    /// target), as recorded here: relative paths, with `/`.
    pub fn files_in(&self, dir: &str) -> Vec<String> {
        self.files()
            .iter()
            .filter(|(_, entry)| entry.exists())
            .filter(|(path, _)| path.rsplit_once('/').map_or("", |(parent, _)| parent) == dir)
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// Files earlier steps created (renamed files' new paths) that `include`
    /// and `exclude` select, as the walk would have: relative paths, with
    /// `/`. Without `include`, every file not excluded.
    pub fn created(&self, include: &[String], exclude: &[String]) -> Result<Vec<String>, String> {
        self.created_in(None, include, exclude)
    }

    /// [`Overlay::created`] for a walk of `dir` (relative to the target, with
    /// `/`) instead of the whole target: the globs are relative to `dir`, and
    /// so are the paths returned.
    pub fn created_in(
        &self,
        dir: Option<&str>,
        include: &[String],
        exclude: &[String],
    ) -> Result<Vec<String>, String> {
        let root = match dir {
            Some(dir) => under(&self.target, dir),
            None => self.target.clone(),
        };
        let prefix = dir.map(|dir| format!("{dir}/"));
        let overrides = glob_overrides(&root, include, exclude)?;
        let created: Vec<String> = self
            .files()
            .iter()
            .filter(|(path, entry)| entry.exists() && !under(&self.target, path).exists())
            .filter_map(|(path, _)| match &prefix {
                Some(prefix) => path.strip_prefix(prefix.as_str()).map(String::from),
                None => Some(path.clone()),
            })
            .collect();
        let Some(overrides) = overrides else {
            return Ok(created);
        };
        Ok(created
            .into_iter()
            .filter(|path| {
                let full = under(&root, path);
                // An excluded directory leaves out what is in it.
                let excluded_dir = full
                    .ancestors()
                    .skip(1)
                    .take_while(|dir| dir.starts_with(&root) && *dir != root)
                    .any(|dir| matches!(overrides.matched(dir, true), Match::Ignore(_)));
                if excluded_dir {
                    return false;
                }
                match overrides.matched(&full, false) {
                    Match::Whitelist(_) => true,
                    Match::Ignore(_) => false,
                    Match::None => include.is_empty(),
                }
            })
            .collect())
    }

    /// `path` (absolute, as [`PendingFiles`] keeps it) relative to the
    /// target, with `/`.
    fn relative(&self, path: &Path) -> Option<String> {
        let inside = match path
            .strip_prefix(&self.root)
            .or_else(|_| path.strip_prefix(&self.target))
        {
            Ok(inside) => inside.to_path_buf(),
            // A file on no disk (an earlier step renamed it here) is kept
            // under the path given: resolve its directory.
            Err(_) => {
                let parent = std::fs::canonicalize(path.parent()?).ok()?;
                parent
                    .strip_prefix(&self.root)
                    .ok()?
                    .join(path.file_name()?)
            }
        };
        let relative = inside.to_string_lossy().replace('\\', "/");
        (!relative.is_empty()).then_some(relative)
    }

    /// The step's unwritten files, for `jssgTransform`: a file earlier steps
    /// changed starts from their text.
    pub fn pending_files(self: &std::sync::Arc<Self>) -> PendingFiles {
        let overlay = std::sync::Arc::clone(self);
        let paths = std::sync::Arc::clone(self);
        PendingFiles::with_base(move |path| {
            let relative = overlay.relative(path)?;
            let entry = overlay.files().get(&relative).cloned()?;
            Some(match entry {
                Entry::Text(text) => Ok(text),
                Entry::Bytes(_) => Err(not_text(&relative)),
                Entry::Gone => Err(gone(&relative)),
            })
        })
        .with_base_paths(move || {
            paths
                .files()
                .iter()
                .filter_map(|(path, entry)| {
                    let full = under(&paths.root, path);
                    (entry.exists() && !full.exists()).then_some(full)
                })
                .collect()
        })
    }

    /// What the run would change: `(path, before, after)` for each file whose
    /// bytes differ from the disk's, by path. A file that is not there is
    /// `None`, so a rename is the old path removed and the new one added.
    pub fn changes(&self) -> Vec<FileChange> {
        self.files()
            .iter()
            .filter_map(|(path, entry)| {
                let before = std::fs::read(under(&self.target, path)).ok();
                let after = match entry {
                    Entry::Text(text) => Some(text.as_bytes().to_vec()),
                    Entry::Bytes(bytes) => Some(bytes.to_vec()),
                    Entry::Gone => None,
                };
                (before != after).then(|| (path.clone(), before, after))
            })
            .collect()
    }
}

impl Overlay {
    /// [`Overlay::changes`] as unified diffs, without color. A file that is
    /// not text on either side gets one line saying what happened to it, not
    /// its bytes.
    pub fn diffs(&self) -> Vec<FileDiff> {
        self.changes()
            .into_iter()
            .map(|(path, before, after)| {
                fn as_text(bytes: &Option<Vec<u8>>) -> Option<&str> {
                    match bytes {
                        Some(bytes) => std::str::from_utf8(bytes).ok(),
                        None => Some(""),
                    }
                }
                let texts = as_text(&before).zip(as_text(&after));
                let (old, new) = texts.unwrap_or_default();
                let mut diff = generate_unified_diff(
                    Path::new(&path),
                    old,
                    new,
                    &DiffConfig {
                        color: false,
                        ..DiffConfig::default()
                    },
                    DiffMetadata::default(),
                );
                if texts.is_none() {
                    diff.diff_text.push_str(&binary_change(
                        before.as_deref().map(<[u8]>::len),
                        after.as_deref().map(<[u8]>::len),
                    ));
                }
                diff
            })
            .collect()
    }
}

/// `(path, before, after)`: a file's bytes on disk and as the dry run left
/// it, `None` when it is not there.
pub(crate) type FileChange = (String, Option<Vec<u8>>, Option<Vec<u8>>);

/// What earlier steps of the dry run left at a path.
#[derive(Clone)]
enum Entry {
    /// The file's text now.
    Text(String),
    /// A file that is not UTF-8 text, moved here as it was.
    Bytes(Arc<Vec<u8>>),
    /// Nothing: deleted, or renamed away.
    Gone,
}

impl Entry {
    fn of(bytes: Vec<u8>) -> Self {
        match String::from_utf8(bytes) {
            Ok(text) => Entry::Text(text),
            Err(e) => Entry::Bytes(Arc::new(e.into_bytes())),
        }
    }

    fn exists(&self) -> bool {
        !matches!(self, Entry::Gone)
    }
}

/// The line a diff shows for a file that is not text, by its sizes before
/// and after (`None` when it is not there).
fn binary_change(before: Option<usize>, after: Option<usize>) -> String {
    match (before, after) {
        (Some(before), None) => format!("Binary file deleted ({before} bytes)\n"),
        (None, Some(after)) => format!("Binary file added ({after} bytes)\n"),
        (Some(before), Some(after)) => {
            format!("Binary file changed ({before} bytes before, {after} after)\n")
        }
        (None, None) => String::new(),
    }
}

fn gone(path: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!("'{path}' was removed by an earlier step of this dry run"),
    )
}

fn not_text(path: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("'{path}' is not UTF-8 text"),
    )
}
