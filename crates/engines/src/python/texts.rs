//! The texts that ty reads: those it was given, and the disk for others.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use ruff_db::system::walk_directory::WalkDirectoryBuilder;
use ruff_db::system::{
    CaseSensitivity, DirectoryEntry, GlobError, Metadata, OsSystem, PatternError, System,
    SystemPath, SystemPathBuf, SystemVirtualPath, WritableSystem,
};
use ruff_notebook::{Notebook, NotebookError};

/// Texts of files. One that was read once stays as it was.
#[derive(Debug, Default)]
pub struct Texts {
    files: RwLock<HashMap<PathBuf, Arc<str>>>,
}

impl Texts {
    /// The text of a file, which is what `read` says when there is none yet.
    pub fn get_or_read<E>(
        &self,
        path: &Path,
        read: impl FnOnce() -> Result<String, E>,
    ) -> Result<Arc<str>, E> {
        let key = key(path);
        let known = self.files.read().unwrap_or_else(|e| e.into_inner());
        if let Some(text) = known.get(&key) {
            return Ok(Arc::clone(text));
        }
        drop(known);
        let text: Arc<str> = read()?.into();
        let mut files = self.files.write().unwrap_or_else(|e| e.into_inner());
        Ok(Arc::clone(files.entry(key).or_insert(text)))
    }

    pub fn put(&self, path: &Path, text: &str) {
        let mut files = self.files.write().unwrap_or_else(|e| e.into_inner());
        files.insert(key(path), text.into());
    }
}

fn key(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// The file system with the texts of [`Texts`].
#[derive(Debug, Clone)]
pub struct Disk {
    os: OsSystem,
    texts: Arc<Texts>,
}

impl Disk {
    /// With `root` as the current directory.
    pub fn new(root: &SystemPath, texts: Arc<Texts>) -> Self {
        Disk {
            os: OsSystem::new(root),
            texts,
        }
    }
}

impl System for Disk {
    fn path_metadata(&self, path: &SystemPath) -> std::io::Result<Metadata> {
        self.os.path_metadata(path)
    }

    fn canonicalize_path(&self, path: &SystemPath) -> std::io::Result<SystemPathBuf> {
        self.os.canonicalize_path(path)
    }

    fn read_to_string(&self, path: &SystemPath) -> std::io::Result<String> {
        self.texts
            .get_or_read(path.as_std_path(), || self.os.read_to_string(path))
            .map(|text| text.to_string())
    }

    fn read_to_notebook(&self, path: &SystemPath) -> Result<Notebook, NotebookError> {
        self.os.read_to_notebook(path)
    }

    fn read_virtual_path_to_string(&self, path: &SystemVirtualPath) -> std::io::Result<String> {
        self.os.read_virtual_path_to_string(path)
    }

    fn read_virtual_path_to_notebook(
        &self,
        path: &SystemVirtualPath,
    ) -> Result<Notebook, NotebookError> {
        self.os.read_virtual_path_to_notebook(path)
    }

    fn path_exists_case_sensitive(&self, path: &SystemPath, prefix: &SystemPath) -> bool {
        self.os.path_exists_case_sensitive(path, prefix)
    }

    fn case_sensitivity(&self) -> CaseSensitivity {
        self.os.case_sensitivity()
    }

    fn current_directory(&self) -> &SystemPath {
        self.os.current_directory()
    }

    /// None: a user's own ty settings must not change a codemod's answers.
    fn user_config_directory(&self) -> Option<SystemPathBuf> {
        None
    }

    fn cache_dir(&self) -> Option<SystemPathBuf> {
        self.os.cache_dir()
    }

    fn read_directory<'a>(
        &'a self,
        path: &SystemPath,
    ) -> std::io::Result<Box<dyn Iterator<Item = std::io::Result<DirectoryEntry>> + 'a>> {
        self.os.read_directory(path)
    }

    fn walk_directory(&self, path: &SystemPath) -> WalkDirectoryBuilder {
        self.os.walk_directory(path)
    }

    fn glob(
        &self,
        pattern: &str,
    ) -> Result<Box<dyn Iterator<Item = Result<SystemPathBuf, GlobError>> + '_>, PatternError> {
        self.os.glob(pattern)
    }

    fn env_var(&self, name: &str) -> Result<String, std::env::VarError> {
        self.os.env_var(name)
    }

    fn as_writable(&self) -> Option<&dyn WritableSystem> {
        None
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn dyn_clone(&self) -> Box<dyn System> {
        Box::new(self.clone())
    }
}
