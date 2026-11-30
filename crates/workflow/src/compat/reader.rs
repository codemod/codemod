//! Where the translator reads a 1.x package from. `workflow run`,
//! `validate`, `inspect` and the Rust `codemod workflow upgrade` read the
//! disk ([`Disk`]); `planUpgrade()` of `codemod/compat` reads through the
//! run's view of the target ([`Target`]): what earlier steps of the run
//! changed, kept to the target, links not followed.

use std::path::{Component, Path, PathBuf};

use codemod_sandbox::sandbox::engine::target_files::TargetFiles;

/// The file reads the translator makes, and nothing else.
pub trait Reader {
    /// The file's text; `None` when it is not a readable file.
    fn read(&self, path: &Path) -> Option<String>;
    fn is_file(&self, path: &Path) -> bool;
    /// A file or a directory is there.
    fn exists(&self, path: &Path) -> bool;
    /// Whether `path` stays inside `root`: links resolved, on the disk. A
    /// path that is not there yet stays inside.
    fn contains(&self, root: &Path, path: &Path) -> Result<bool, String>;
    /// Whether the reader refuses `path` (a link, for the target view), so
    /// that a file there is not mistaken for no file.
    fn refuses(&self, _path: &Path) -> bool {
        false
    }
}

/// The disk, as the translator always read it.
pub struct Disk;

impl Reader for Disk {
    fn read(&self, path: &Path) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }

    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn contains(&self, root: &Path, path: &Path) -> Result<bool, String> {
        if !path.exists() {
            return Ok(true);
        }
        let root = root.canonicalize().map_err(|e| e.to_string())?;
        Ok(path
            .canonicalize()
            .map_err(|e| e.to_string())?
            .starts_with(root))
    }
}

/// The run's view of its target: [`TargetFiles`], which `codemod/files`
/// reads through. It refuses links and paths outside the target, so a path
/// stays inside a directory exactly when it does so written out.
pub struct Target(pub TargetFiles);

impl Target {
    fn name(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }
}

impl Reader for Target {
    fn read(&self, path: &Path) -> Option<String> {
        self.0.read(&Self::name(path)).ok()
    }

    fn is_file(&self, path: &Path) -> bool {
        self.0.is_file(&Self::name(path)).unwrap_or(false)
    }

    fn exists(&self, path: &Path) -> bool {
        self.0.exists(&Self::name(path)).unwrap_or(false)
    }

    fn contains(&self, root: &Path, path: &Path) -> Result<bool, String> {
        // A link anywhere on the way is outside.
        if self.0.exists(&Self::name(path)).is_err() {
            return Ok(false);
        }
        Ok(lexical(path).starts_with(lexical(root)))
    }

    fn refuses(&self, path: &Path) -> bool {
        self.0.exists(&Self::name(path)).is_err()
    }
}

/// `path` without `.` parts, `..` taken off the part before it.
pub(crate) fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}
