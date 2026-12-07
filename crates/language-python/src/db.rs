//! Database wrapper for ty_ide integration.
//!
//! This module provides ty_project's database for the definition and
//! references questions: over the workspace on disk, read through the step's
//! snapshot, or over an in-memory file system holding the files the run told
//! the provider about.

use crate::flow_host::SKIPPED_DIRS;
use ruff_db::files::{system_path_to_file, File, FileRootKind, Files};
use ruff_db::system::{System, SystemPath, SystemPathBuf, TestSystem};
use ruff_db::vendored::VendoredFileSystem;
use ruff_db::Db as SourceDb;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use ty_project::{Db, Project, ProjectMetadata};
use ty_python_semantic::lint::{LintRegistry, RuleSelection};
use ty_python_semantic::{
    Program, ProgramSettings, PythonPlatform, PythonVersionWithSource, SearchPathSettings,
};

/// Database for Python semantic analysis.
///
/// This database wraps ty_project's infrastructure and provides
/// access to ty_ide's goto-definition and find-references functionality.
#[salsa::db]
#[derive(Clone)]
pub struct PythonSemanticDb {
    storage: salsa::Storage<Self>,
    files: Files,
    system: Arc<dyn System>,
    vendored: VendoredFileSystem,
    project: Option<Project>,
}

impl PythonSemanticDb {
    /// A database for a workspace whose files are only `file_contents`.
    pub fn new_with_files(
        workspace_root: &Path,
        file_contents: &HashMap<PathBuf, String>,
    ) -> anyhow::Result<Self> {
        let root = SystemPathBuf::from(workspace_root.to_string_lossy().to_string());
        let system = TestSystem::default();

        system
            .as_writable()
            .unwrap()
            .create_directory_all(&root)
            .ok(); // Ignore error if directory exists

        // write all files to the in-memory filesystem
        for (path, content) in file_contents {
            let path_str = path.to_string_lossy().to_string();
            let system_path = SystemPath::new(&path_str);

            // create parent directory if needed
            if let Some(parent) = system_path.parent() {
                system
                    .as_writable()
                    .unwrap()
                    .create_directory_all(parent)
                    .ok();
            }

            system
                .as_writable()
                .unwrap()
                .write_file(system_path, content)
                .ok();
        }

        let files: HashSet<&Path> = file_contents.keys().map(PathBuf::as_path).collect();
        let roots = package_roots(workspace_root, files.iter().copied(), |path: &Path| {
            files.contains(path)
        });
        Self::over(&root, Arc::new(system), &roots)
    }

    /// A database for the workspace at `root` as `system` shows it: every
    /// Python file under `root` is part of the project. Absolute imports
    /// resolve from `root`, then from `extra_roots` (see [`package_roots`]).
    pub fn over(
        root: &SystemPath,
        system: Arc<dyn System>,
        extra_roots: &[PathBuf],
    ) -> anyhow::Result<Self> {
        let root = root.to_path_buf();
        let mut src_roots = vec![root.clone()];
        src_roots.extend(
            extra_roots
                .iter()
                .filter_map(|dir| SystemPathBuf::from_path_buf(dir.clone()).ok()),
        );
        let metadata = ProjectMetadata::new("project".into(), root.clone());
        let mut db = Self {
            storage: salsa::Storage::new(None),
            system,
            vendored: ty_vendored::file_system().clone(),
            files: Files::default(),
            project: None,
        };

        let project = Project::from_metadata(&db, metadata)?;
        db.project = Some(project);

        // Initialize the program
        let search_paths = SearchPathSettings::new(src_roots)
            .to_search_paths(db.system(), db.vendored())
            .map_err(|error| anyhow::anyhow!("search paths: {error}"))?;

        Program::from_settings(
            &db,
            ProgramSettings {
                python_version: PythonVersionWithSource::default(),
                python_platform: PythonPlatform::default(),
                search_paths,
            },
        );

        db.files().try_add_root(&db, &root, FileRootKind::Project);

        Ok(db)
    }

    /// Get a file handle if it exists.
    pub fn get_file(&self, path: &Path) -> Option<File> {
        let path_str = path.to_string_lossy().to_string();
        let system_path = SystemPath::new(&path_str);
        system_path_to_file(self, system_path).ok()
    }
}

#[salsa::db]
impl SourceDb for PythonSemanticDb {
    fn vendored(&self) -> &VendoredFileSystem {
        &self.vendored
    }

    fn system(&self) -> &dyn System {
        &*self.system
    }

    fn files(&self) -> &Files {
        &self.files
    }

    fn python_version(&self) -> ruff_python_ast::PythonVersion {
        Program::get(self).python_version(self)
    }
}

#[salsa::db]
impl ty_python_semantic::Db for PythonSemanticDb {
    fn should_check_file(&self, file: File) -> bool {
        !file.path(self).is_vendored_path()
    }

    fn rule_selection(&self, _file: File) -> &RuleSelection {
        self.project().rules(self)
    }

    fn lint_registry(&self) -> &LintRegistry {
        ty_python_semantic::default_lint_registry()
    }
}

#[salsa::db]
impl Db for PythonSemanticDb {
    fn project(&self) -> Project {
        self.project.unwrap()
    }

    fn dyn_clone(&self) -> Box<dyn Db> {
        Box::new(self.clone())
    }
}

#[salsa::db]
impl salsa::Database for PythonSemanticDb {}

/// Directories under `root` that hold top-level packages, the way an app
/// run from them has them on `sys.path`: `api/` for
/// `api/controllers/__init__.py` when `api/` itself is not a package. So
/// `from controllers.console import bp` in a workspace rooted above `api/`
/// resolves as it does when the app runs.
///
/// `files` are the workspace's Python files; `is_file` says whether a path
/// exists. A directory inside a package (`pkg/sub/` in
/// `pkg/__init__.py`, `pkg/sub/x/__init__.py`) is not a root: its packages
/// are not top-level. A directory is left out when a package it holds has
/// the same name as one the workspace root or another such directory
/// holds (`services/a/app/` and `services/b/app/`): which one an import
/// means depends on the importing file, which a search path can't say.
pub(crate) fn package_roots<'a>(
    root: &Path,
    files: impl Iterator<Item = &'a Path>,
    is_file: impl Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    let is_package = |dir: &Path| is_file(&dir.join("__init__.py"));
    // Each directory holding a top-level package, with those packages.
    let mut held: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        if !file.starts_with(root) || file.extension().is_none_or(|ext| ext != "py") {
            continue;
        }
        let mut top = None;
        let mut dir = file.parent();
        while let Some(at) = dir {
            if at == root || !at.starts_with(root) || !is_package(at) {
                break;
            }
            top = Some(at);
            dir = at.parent();
        }
        let (Some(top), Some(holder)) = (top, dir) else {
            continue;
        };
        let Some(name) = top.file_name() else {
            continue;
        };
        held.entry(holder.to_path_buf())
            .or_default()
            .insert(name.to_string_lossy().into_owned());
    }
    let mut holders_of: HashMap<&str, usize> = HashMap::new();
    for names in held.values() {
        for name in names {
            *holders_of.entry(name.as_str()).or_default() += 1;
        }
    }
    held.iter()
        .filter(|(holder, names)| {
            holder.as_path() != root
                && !holder
                    .ancestors()
                    .skip(1)
                    .take_while(|dir| dir.starts_with(root) && *dir != root)
                    .any(is_package)
                && names.iter().all(|name| holders_of[name.as_str()] == 1)
        })
        .map(|(holder, _)| holder.clone())
        .collect()
}

/// [`package_roots`] for the workspace at `root` on disk.
pub(crate) fn package_roots_on_disk(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_dir() {
                if !SKIPPED_DIRS.contains(&name.as_ref()) && !name.starts_with('.') {
                    stack.push(entry.path());
                }
            } else if kind.is_file() && name == "__init__.py" {
                files.push(entry.path());
            }
        }
    }
    package_roots(root, files.iter().map(PathBuf::as_path), Path::is_file)
}

/// Create a database with multiple files for cross-file analysis.
///
/// This function creates a database with all provided files, suitable
/// for workspace-scope analysis where cross-file references are needed.
pub fn create_db_with_files(
    workspace_root: &Path,
    file_contents: &HashMap<PathBuf, String>,
) -> anyhow::Result<PythonSemanticDb> {
    PythonSemanticDb::new_with_files(workspace_root, file_contents)
}

#[cfg(test)]
mod tests {
    use super::package_roots;
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};

    fn roots(files: &[&str]) -> Vec<String> {
        let root = Path::new("/w");
        let files: Vec<PathBuf> = files.iter().map(|f| root.join(f)).collect();
        let known: HashSet<&Path> = files.iter().map(PathBuf::as_path).collect();
        package_roots(root, files.iter().map(PathBuf::as_path), |path: &Path| {
            known.contains(path)
        })
        .into_iter()
        .map(|dir| dir.strip_prefix(root).unwrap().display().to_string())
        .collect()
    }

    #[test]
    fn a_directory_holding_a_top_level_package_is_a_root() {
        assert_eq!(
            roots(&[
                "api/controllers/__init__.py",
                "api/controllers/console/__init__.py",
                "api/app.py",
                "pkg/__init__.py",
            ]),
            ["api"]
        );
    }

    #[test]
    fn a_directory_inside_a_package_is_not_a_root() {
        assert!(roots(&["pkg/__init__.py", "pkg/sub/x/__init__.py"]).is_empty());
    }

    #[test]
    fn directories_holding_packages_of_the_same_name_are_not_roots() {
        assert_eq!(
            roots(&[
                "services/a/app/__init__.py",
                "services/b/app/__init__.py",
                "tools/scripts/__init__.py",
            ]),
            ["tools"]
        );
        assert!(roots(&["app/__init__.py", "api/app/__init__.py"]).is_empty());
    }
}
