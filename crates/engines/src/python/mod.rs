//! Python as ruff's parser and ty say it is: the syntax tree of a text, and
//! answers to questions about a workspace that ty has open.
//!
//! What a tree or an answer means, which files there are and what is
//! remembered is up to `blood/python_facts` and `blood/semantic_python`.

mod db;
mod texts;
mod tree;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use ruff_db::files::{system_path_to_file, vendored_path_to_file, File};
use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_db::system::{SystemPath, SystemPathBuf};
use ruff_db::vendored::VendoredPath;
use ruff_python_ast::AnyNodeRef;
use ruff_text_size::{TextRange, TextSize};
use serde::Deserialize;
use serde_json::{json, Value};
use ty_project::{Db, ProjectDatabase, ProjectMetadata};
use ty_python_semantic::{HasType, SemanticModel};

use crate::{answer, bytes, failure, lock, message, read};
use db::Index;
use texts::{Disk, Texts};

/// Parse a text. The answer has what the parser says is wrong first, or
/// null, as `broken`; its body is the tree, as far as the parser got.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_python_tree(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| match std::str::from_utf8(input) {
        Ok(text) => {
            let (broken, module) = tree::parse(text);
            message(&json!({ "broken": broken }), &tree::encode(&module))
        }
        Err(why) => failure(why),
    })
}

#[derive(Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
enum Question {
    /// A text that ty brings along.
    Library { path: String },
    /// Where the name at `offset` is defined, in a file on its own whose text
    /// is the body.
    Definitions { path: PathBuf, offset: u32 },
    /// Where it is used.
    References { path: PathBuf, offset: u32 },
}

/// Ask ty without a workspace; see [`Question`].
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_ty(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| alone(input).unwrap_or_else(failure))
}

fn alone(input: &[u8]) -> Result<Vec<u8>, String> {
    let (question, body) = read::<Question>(input)?;
    let one = |path: &Path| {
        let text = std::str::from_utf8(body).map_err(|e| e.to_string())?;
        let db = Index::alone(path, text)?;
        let file = db.file(path).ok_or(NO_FILE)?;
        Ok::<_, String>((db, file))
    };
    Ok(match question {
        Question::Library { path } => {
            let text = ty_vendored::file_system()
                .read_to_string(VendoredPath::new(&path))
                .map_err(|e| e.to_string())?;
            message(&json!({}), text.as_bytes())
        }
        Question::Definitions { path, offset } => {
            let (db, file) = one(&path)?;
            message(&definitions(&db, file, offset), &[])
        }
        Question::References { path, offset } => {
            let (db, file) = one(&path)?;
            message(&references(&db, file, offset), &[])
        }
    })
}

/// What `Error` says when ty has no such file.
const NO_FILE: &str = "no file";

/// A workspace that ty has open.
struct Workspace {
    root: PathBuf,
    texts: Arc<Texts>,
    /// For definitions and references. None until it is made.
    index: Mutex<Option<Index>>,
    /// For types, made by the first question about one. None when ty cannot
    /// set the project up.
    types: OnceLock<Option<Mutex<ProjectDatabase>>>,
}

static OPEN: LazyLock<Mutex<HashMap<u64, Arc<Workspace>>>> = LazyLock::new(Default::default);

/// Open the workspace at a path, without reading anything yet.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_ty_open(data: *const u8, len: usize) -> u64 {
    let workspace = Workspace {
        root: PathBuf::from(String::from_utf8_lossy(bytes(data, len)).into_owned()),
        texts: Arc::default(),
        index: Mutex::default(),
        types: OnceLock::new(),
    };
    let number = crate::NEXT.fetch_add(1, Ordering::Relaxed);
    lock(&OPEN).insert(number, Arc::new(workspace));
    number
}

#[no_mangle]
pub extern "C" fn codemod_ty_close(workspace: u64) {
    let closed = lock(&OPEN).remove(&workspace);
    drop(closed);
}

#[derive(Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
enum Asked {
    /// Use the body as the text of a file from now on.
    Text { path: PathBuf },
    /// The same, unless the file has one already: then the answer's body is
    /// that one, and `had` is set.
    FirstText { path: PathBuf },
    /// Make the database for definitions and references, in place of the one
    /// there is.
    Index,
    Definitions {
        path: PathBuf,
        /// Whether it is a file that ty brings along.
        in_library: bool,
        offset: u32,
    },
    References {
        path: PathBuf,
        in_library: bool,
        offset: u32,
    },
    /// A file as the database has it: the code of a notebook.
    Source { path: PathBuf },
    /// The tree of a file, in the text that types are about: the one that ty
    /// read first.
    Tree { path: PathBuf },
    /// The type of the node in that tree with this kind and range, which is
    /// an expression, or a function, class, parameter or alias of an import.
    Type {
        path: PathBuf,
        kind: String,
        range: (u32, u32),
    },
    /// Like `Definitions`, but by what types know: where the attribute whose
    /// name starts at `offset` is declared.
    Member { path: PathBuf, offset: u32 },
}

/// Ask about a workspace; see [`Asked`].
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_ty_ask(workspace: u64, data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| {
        let open = lock(&OPEN).get(&workspace).cloned();
        match open {
            Some(open) => open.ask(input).unwrap_or_else(failure),
            None => failure("the workspace is closed"),
        }
    })
}

impl Workspace {
    fn ask(&self, input: &[u8]) -> Result<Vec<u8>, String> {
        let (asked, body) = read::<Asked>(input)?;
        let text = || std::str::from_utf8(body).map_err(|e| e.to_string());
        let head = match asked {
            Asked::Text { path } => {
                self.texts.put(&path, text()?);
                json!({})
            }
            Asked::FirstText { path } => {
                let given = text()?;
                let first = self
                    .texts
                    .get_or_read(&path, || Ok::<_, String>(given.to_string()))?;
                if *first != *given {
                    return Ok(message(&json!({ "had": true }), first.as_bytes()));
                }
                json!({})
            }
            Asked::Index => {
                let root = self.system_root()?;
                let disk = Disk::new(&root, Arc::clone(&self.texts));
                let made = Index::over(&root, Arc::new(disk))?;
                *lock(&self.index) = Some(made);
                json!({})
            }
            Asked::Definitions {
                path,
                in_library,
                offset,
            } => {
                let (db, file) = self.indexed(&path, in_library)?;
                definitions(&db, file, offset)
            }
            Asked::References {
                path,
                in_library,
                offset,
            } => {
                let (db, file) = self.indexed(&path, in_library)?;
                references(&db, file, offset)
            }
            Asked::Source { path } => {
                let (db, file) = self.indexed(&path, false)?;
                return Ok(message(&json!({}), source_text(&db, file).as_bytes()));
            }
            Asked::Tree { path } => {
                let (db, file) = self.typed(&path)?;
                let module = parsed_module(&db, file).load(&db);
                return Ok(message(&json!({}), &tree::encode(module.syntax())));
            }
            Asked::Type { path, kind, range } => {
                let (db, file) = self.typed(&path)?;
                json!({ "type": type_of(&db, file, &kind, range) })
            }
            Asked::Member { path, offset } => {
                let (db, file) = self.typed(&path)?;
                definitions(&db, file, offset)
            }
        };
        Ok(message(&head, &[]))
    }

    fn system_root(&self) -> Result<SystemPathBuf, String> {
        SystemPathBuf::from_path_buf(self.root.clone())
            .map_err(|path| format!("not a UTF-8 path: {}", path.display()))
    }

    /// The database, which threads ask through a handle of their own.
    fn indexed(&self, path: &Path, in_library: bool) -> Result<(Index, File), String> {
        let db = lock(&self.index).clone();
        let db = db.ok_or("there is no index")?;
        let file = if in_library {
            vendored_path_to_file(&db, VendoredPath::new(&*path.to_string_lossy())).ok()
        } else {
            db.file(path)
        };
        let file = file.ok_or(NO_FILE)?;
        Ok((db, file))
    }

    /// The database for types, in the same way.
    fn typed(&self, path: &Path) -> Result<(ProjectDatabase, File), String> {
        let types = self.types.get_or_init(|| self.types().map(Mutex::new));
        let db = lock(types.as_ref().ok_or(NO_FILE)?).clone();
        let file = SystemPath::from_std_path(path)
            .and_then(|path| system_path_to_file(&db, path).ok())
            .ok_or(NO_FILE)?;
        Ok((db, file))
    }

    /// Set up as `ty check` does, so that what is installed in the virtual
    /// environment has types, with the settings of the workspace: not those
    /// of a directory above it.
    fn types(&self) -> Option<ProjectDatabase> {
        let root = self.system_root().ok()?;
        let disk = Disk::new(&root, Arc::clone(&self.texts));
        let metadata = ProjectMetadata::discover(&root, &disk)
            .ok()
            .filter(|found| found.root().starts_with(&root))
            .unwrap_or_else(|| ProjectMetadata::new("workspace".into(), root.clone()));
        ProjectDatabase::new(metadata, disk).ok()
    }
}

/// As ty prints it, `Unknown` and all.
fn type_of(
    db: &ProjectDatabase,
    file: File,
    kind: &str,
    (start, end): (u32, u32),
) -> Option<String> {
    let module = parsed_module(db, file).load(db);
    let range = TextRange::new(start.into(), end.into());
    let model = SemanticModel::new(db, file);
    let ty = match tree::find(module.syntax(), kind, range)? {
        AnyNodeRef::StmtFunctionDef(function) => function.inferred_type(&model),
        AnyNodeRef::StmtClassDef(class) => class.inferred_type(&model),
        AnyNodeRef::Parameter(parameter) => parameter.inferred_type(&model),
        AnyNodeRef::Alias(alias) => alias.inferred_type(&model),
        node => node.as_expr_ref()?.inferred_type(&model),
    };
    Some(ty.display(db).to_string())
}

/// `[path, start, end]`, and whether the file is one that ty brings along.
fn place(db: &dyn Db, file: File, range: TextRange) -> Value {
    let path = file.path(db);
    json!([
        path.as_str(),
        range.start().to_u32(),
        range.end().to_u32(),
        path.is_vendored_path()
    ])
}

fn definitions(db: &dyn Db, file: File, offset: u32) -> Value {
    let found = ty_ide::goto_definition(db, file, TextSize::from(offset));
    let places: Vec<Value> = found
        .into_iter()
        .flat_map(|found| found.value)
        .map(|target| place(db, target.file(), target.focus_range()))
        .collect();
    json!({ "places": places })
}

/// `places` is null when there is no name at the offset.
fn references(db: &dyn Db, file: File, offset: u32) -> Value {
    let found = ty_ide::goto_references(db, file, TextSize::from(offset), true);
    let places: Option<Vec<Value>> = found.map(|found| {
        found
            .iter()
            .map(|target| place(db, target.file(), target.range()))
            .collect()
    });
    json!({ "places": places })
}
