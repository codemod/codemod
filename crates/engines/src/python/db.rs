//! The database that ty finds definitions and references with: a project of
//! every Python file below a directory, or of one text.

use std::path::Path;
use std::sync::Arc;

use ruff_db::files::{system_path_to_file, File, FileRootKind, Files};
use ruff_db::system::{System, SystemPath, SystemPathBuf, TestSystem};
use ruff_db::vendored::VendoredFileSystem;
use ruff_db::Db as SourceDb;
use ty_project::{Db, Project, ProjectMetadata};
use ty_python_semantic::lint::{LintRegistry, RuleSelection};
use ty_python_semantic::{
    Program, ProgramSettings, PythonPlatform, PythonVersionWithSource, SearchPathSettings,
};

#[salsa::db]
#[derive(Clone)]
pub struct Index {
    storage: salsa::Storage<Self>,
    files: Files,
    system: Arc<dyn System>,
    vendored: VendoredFileSystem,
    project: Option<Project>,
}

impl Index {
    /// Of the directory `root` as `system` shows it.
    pub fn over(root: &SystemPath, system: Arc<dyn System>) -> Result<Self, String> {
        let mut db = Index {
            storage: salsa::Storage::new(None),
            files: Files::default(),
            system,
            vendored: ty_vendored::file_system().clone(),
            project: None,
        };
        let metadata = ProjectMetadata::new("project".into(), root.to_path_buf());
        let project = Project::from_metadata(&db, metadata).map_err(|e| e.to_string())?;
        db.project = Some(project);
        let search_paths = SearchPathSettings::new(vec![root.to_path_buf()])
            .to_search_paths(db.system(), db.vendored())
            .map_err(|error| format!("search paths: {error}"))?;
        Program::from_settings(
            &db,
            ProgramSettings {
                python_version: PythonVersionWithSource::default(),
                python_platform: PythonPlatform::default(),
                search_paths,
            },
        );
        db.files().try_add_root(&db, root, FileRootKind::Project);
        Ok(db)
    }

    /// Of a file that is the only one there is.
    pub fn alone(path: &Path, text: &str) -> Result<Self, String> {
        let system = TestSystem::default();
        let root = path.parent().unwrap_or(path);
        let root = SystemPathBuf::from(root.to_string_lossy().into_owned());
        // What cannot be written is not found later.
        if let Some(files) = system.as_writable() {
            let _ = files.create_directory_all(&root);
            let _ = files.write_file(SystemPath::new(&*path.to_string_lossy()), text);
        }
        Self::over(&root, Arc::new(system))
    }

    pub fn file(&self, path: &Path) -> Option<File> {
        system_path_to_file(self, SystemPath::new(&*path.to_string_lossy())).ok()
    }
}

#[salsa::db]
impl SourceDb for Index {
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
impl ty_python_semantic::Db for Index {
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
impl Db for Index {
    fn project(&self) -> Project {
        self.project.unwrap()
    }

    fn dyn_clone(&self) -> Box<dyn Db> {
        Box::new(self.clone())
    }
}

#[salsa::db]
impl salsa::Database for Index {}
