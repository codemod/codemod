//! Rust files as rust-analyzer reads them, for `blood/semantic_rust`, which
//! decides what to load, what to ask and what it means.
//!
//! A project is opened empty, told in one or more steps what it is, and
//! loaded. The steps may run Cargo, so they run on threads of this library.
//! Questions after that are answered at once.

mod implementations;
mod meaning;
mod names;
mod project;
mod tree;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock, Mutex};

use ra_ap_hir::Semantics;
use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxElement, SyntaxNode, TextRange};
use serde::Deserialize;
use serde_json::{json, Value};

use self::meaning::{Meanings, Of};
use self::names::Typed;
use self::project::{Loaded, Project};
use self::tree::{kind_name, Tree};
use crate::facts::Encoder;
use crate::{answer, bytes, caught, failure, lock, message, pending, read, settle, NEXT};

/// Loading a project goes deep in the sources of its libraries.
const STACK: usize = 64 * 1024 * 1024;

#[derive(Default)]
struct Open {
    /// Until it is loaded.
    project: Mutex<Option<Project>>,
    loaded: Mutex<Option<Arc<Loaded>>>,
}

static OPEN: LazyLock<Mutex<HashMap<u64, Arc<Open>>>> = LazyLock::new(Default::default);

fn find(number: u64) -> Result<Arc<Open>, String> {
    let open = lock(&OPEN).get(&number).cloned();
    open.ok_or_else(|| "the project is closed".to_string())
}

/// A step towards a loaded project. Those that say what the project is answer
/// whether there is one.
#[derive(Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
enum Step {
    /// The manifest of the project that `root` belongs to.
    Discover { root: PathBuf },
    /// Ask Cargo about a manifest. The answer is null, or the workspace's
    /// manifest when Cargo could not tell how its crates depend on each
    /// other.
    Cargo { manifest: PathBuf },
    /// Give the project other crates, as in a `rust-project.json`.
    Crates { base: PathBuf, project: Value },
    /// Where the installed standard library for a directory is.
    Library { root: PathBuf },
    /// A project from what a `rust-project.json` would say.
    Described { base: PathBuf, project: Value },
    /// Files without a project.
    Files { files: Vec<PathBuf> },
    /// The project that another number has loaded.
    Same { project: u64 },
    /// Read the project's files. The answer is which of them are not of a
    /// library.
    Load,
}

fn step(open: &Open, step: Step) -> Result<Value, String> {
    let take = || {
        lock(&open.project)
            .take()
            .ok_or_else(|| "there is no project".to_string())
    };
    let project = match step {
        Step::Discover { root } => return Ok(json!(project::discover(&root)?)),
        Step::Library { root } => return Ok(json!(project::installed_library(&root))),
        Step::Load => {
            let loaded = Loaded::open(take()?)?;
            let files = json!(loaded.files());
            *lock(&open.loaded) = Some(Arc::new(loaded));
            return Ok(files);
        }
        Step::Cargo { manifest } => {
            let project = Project::from_manifest(&manifest)?;
            let without_edges = json!(project.without_edges());
            *lock(&open.project) = Some(project);
            return Ok(without_edges);
        }
        Step::Crates { base, project } => take()?.with_crates(&base, project),
        Step::Described { base, project } => Project::from_crates(&base, project),
        Step::Files { files } => Project::from_files(&files),
        Step::Same { project } => find(project)
            .ok()
            .and_then(|other| lock(&other.loaded).clone())
            .map(|loaded| loaded.project().clone()),
    };
    let found = project.is_some();
    *lock(&open.project) = project;
    Ok(json!(found))
}

fn start(number: u64, input: &[u8]) -> Vec<u8> {
    // When it is closed nobody wants the answer.
    let open = match find(number) {
        Ok(open) => open,
        Err(why) => return failure(why),
    };
    match read::<Step>(input).and_then(|(parsed, _)| step(&open, parsed)) {
        Ok(value) => message(&json!({ "value": value }), &[]),
        Err(why) => message(&json!({ "refused": why }), &[]),
    }
}

/// A question to a loaded project. The answer is null about a file that it
/// does not have.
#[derive(Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
enum Question {
    /// The syntax tree of a file, and what its nodes mean.
    Meanings {
        file: PathBuf,
    },
    /// The same with only what its calls call.
    Calls {
        file: PathBuf,
    },
    /// The syntax tree of a file whatever its crate says about it, or null
    /// if `having` is not in its text.
    Syntax {
        file: PathBuf,
        having: String,
    },
    /// For each range the innermost node, or token, that holds it, or with
    /// `kinds` the innermost node of one of these. The answer has the kinds
    /// and ranges of the nodes around each, or null where there is none; the
    /// body is one tree after the other.
    Nodes {
        file: PathBuf,
        ranges: Vec<(u32, u32)>,
        kinds: Vec<String>,
    },
    Definition {
        file: PathBuf,
        offset: u32,
    },
    References {
        file: PathBuf,
        offset: u32,
    },
    Type {
        file: PathBuf,
        nodes: Vec<(Typed, (String, u32, u32))>,
    },
    /// The module that a file is.
    Module {
        file: PathBuf,
    },
    /// The modules of a crate.
    Crate {
        number: usize,
    },
    Text {
        file: PathBuf,
    },
    /// Whether the body is the text of a file.
    Same {
        file: PathBuf,
    },
    /// Use other texts for files, whose sizes these are, from now on.
    Change {
        files: Vec<(PathBuf, usize)>,
    },
}

fn ask(number: u64, input: &[u8]) -> Result<Vec<u8>, String> {
    let (question, body) = read::<Question>(input)?;
    let loaded = lock(&find(number)?.loaded).clone();
    let loaded = loaded.ok_or("the project is not loaded")?;
    let value = match question {
        Question::Meanings { file } => return Ok(with_tree(meanings(&loaded, &file, Of::All))),
        Question::Calls { file } => return Ok(with_tree(meanings(&loaded, &file, Of::Calls))),
        Question::Syntax { file, having } => {
            let text = loaded.text(&file).filter(|text| text.contains(&having));
            return Ok(with_tree(text.map(|text| syntax(&text))));
        }
        Question::Nodes {
            file,
            ranges,
            kinds,
        } => match loaded.id(&file) {
            Some(id) => {
                let source = loaded.ask(|analysis| analysis.parse(id));
                return Ok(nodes(source.syntax(), &ranges, &kinds));
            }
            None => Value::Null,
        },
        Question::Definition { file, offset } => {
            json!(names::definition(&loaded, &file, offset))
        }
        Question::References { file, offset } => {
            json!(names::references(&loaded, &file, offset))
        }
        Question::Type { file, nodes } => json!(names::type_of(&loaded, &file, &nodes)),
        Question::Module { file } => json!(names::module(&loaded, &file)),
        Question::Crate { number } => json!(names::modules(&loaded, number)),
        Question::Text { file } => {
            let text = loaded.text(&file);
            let body = text.as_deref().unwrap_or_default().as_bytes();
            return Ok(message(&json!(text.is_some()), body));
        }
        Question::Same { file } => {
            json!(loaded.text(&file).map(|text| text.as_bytes() == body))
        }
        Question::Change { files } => {
            loaded.change(texts(&files, body)?);
            json!(true)
        }
    };
    Ok(message(&value, &[]))
}

fn with_tree(body: Option<Vec<u8>>) -> Vec<u8> {
    message(&json!(body.is_some()), &body.unwrap_or_default())
}

fn meanings(loaded: &Loaded, file: &Path, of: Of) -> Option<Vec<u8>> {
    let file = loaded.id(file)?;
    let body = loaded.with_db(|db| {
        let sema = Semantics::new(db);
        let source = sema.parse_guess_edition(file);
        let mut meanings = Meanings::new(&sema, loaded, of);
        let root = SyntaxElement::from(source.syntax().clone());
        let tree = Tree::new(&root, |element| meanings.of(element));
        let mut out = Encoder::default();
        tree.encode(&mut out);
        meanings.encode(&mut out);
        out.finish()
    });
    Some(body)
}

fn syntax(text: &str) -> Vec<u8> {
    let source = SourceFile::parse(text, Edition::CURRENT).tree();
    let tree = Tree::new(&source.syntax().clone().into(), |_| 0);
    let mut out = Encoder::default();
    tree.encode(&mut out);
    out.finish()
}

fn nodes(root: &SyntaxNode, ranges: &[(u32, u32)], kinds: &[String]) -> Vec<u8> {
    let mut trees = Vec::new();
    let mut around = Vec::new();
    for (start, end) in ranges {
        let innermost = root.covering_element(TextRange::new((*start).into(), (*end).into()));
        let found = if kinds.is_empty() {
            Some(innermost)
        } else {
            innermost
                .ancestors()
                .find(|node| kinds.contains(&kind_name(node.kind())))
                .map(SyntaxElement::from)
        };
        around.push(found.as_ref().map(nodes_around));
        trees.extend(found.map(|found| Tree::new(&found, |_| 0)));
    }
    let mut out = Encoder::default();
    for tree in &trees {
        tree.encode(&mut out);
    }
    message(&around, &out.finish())
}

fn nodes_around(element: &SyntaxElement) -> Vec<(String, u32, u32)> {
    let mut found = Vec::new();
    let mut around = element.parent();
    while let Some(node) = around {
        let range = node.text_range();
        found.push((
            kind_name(node.kind()),
            range.start().into(),
            range.end().into(),
        ));
        around = node.parent();
    }
    found
}

fn texts<'a>(
    files: &'a [(PathBuf, usize)],
    body: &[u8],
) -> Result<Vec<(&'a Path, String)>, String> {
    let mut rest = std::str::from_utf8(body).map_err(|error| error.to_string())?;
    let mut texts = Vec::new();
    for (file, size) in files {
        let (text, after) = rest.split_at_checked(*size).ok_or("a text is cut off")?;
        texts.push((file.as_path(), text.to_string()));
        rest = after;
    }
    Ok(texts)
}

/// Run on a thread of this library, and give the answer later.
fn later(run: impl FnOnce() -> Vec<u8> + Send + 'static) -> u64 {
    let handle = pending();
    let thread = std::thread::Builder::new()
        .name("codemod-rust".to_string())
        .stack_size(STACK)
        .spawn(move || settle(handle, caught(run)));
    if let Err(why) = thread {
        settle(handle, failure(why));
    }
    handle
}

/// A number for a project, which is not there yet.
#[no_mangle]
pub extern "C" fn codemod_rust_project_open() -> u64 {
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    lock(&OPEN).insert(number, Arc::default());
    number
}

/// Take a step; see [`Step`]. The answer comes later.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_rust_project_step(
    project: u64,
    data: *const u8,
    len: usize,
) -> u64 {
    let input = bytes(data, len).to_vec();
    later(move || start(project, &input))
}

/// Ask about a loaded project; see [`Question`].
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_rust_project_ask(
    project: u64,
    data: *const u8,
    len: usize,
) -> u64 {
    let input = bytes(data, len);
    answer(|| ask(project, input).unwrap_or_else(failure))
}

/// The same on a thread of this library: to ask several questions at a time.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_rust_project_ask_later(
    project: u64,
    data: *const u8,
    len: usize,
) -> u64 {
    let input = bytes(data, len).to_vec();
    later(move || ask(project, &input).unwrap_or_else(failure))
}

/// Forget a project. One that is being loaded goes when that ends.
#[no_mangle]
pub extern "C" fn codemod_rust_project_close(project: u64) {
    let closed = lock(&OPEN).remove(&project);
    drop(closed);
}
