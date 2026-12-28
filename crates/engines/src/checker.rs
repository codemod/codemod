//! The TypeScript checker as it is: `tsrs`, the Rust port of TypeScript 7,
//! asked through its own programmatic API (`typescript/unstable/sync`): a
//! method name and JSON parameters. That API changes between minors, so the
//! `tsrs` crates are pinned to one version in the workspace's `Cargo.toml`.
//!
//! What is asked and what the answers mean is decided in `blood/semantic_js`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use serde_json::Value;
use tsrs_api::{Handler, Response, SessionOptions};
use tsrs_api_codec::format::{
    HEADER_OFFSET_NODES, HEADER_OFFSET_SOURCE_FILE_ID, NODE_OFFSET_END, NODE_OFFSET_KIND,
    NODE_OFFSET_PARENT, NODE_OFFSET_POS, NODE_SIZE, SYNTAX_KIND_NODE_LIST,
};
use tsrs_vfs::{bundled, osvfs, Entries, FileInfo, FS};

use crate::lock;

/// The checker recurses deeply on nested types; TypeScript's own threads get
/// as much. Only the pages used cost memory.
const CHECKER_STACK_SIZE: usize = 512 << 20;

/// File texts the checker reads instead of the disk.
#[derive(Debug, Default)]
pub struct FileTexts(Mutex<Texts>);

#[derive(Debug, Default)]
struct Texts {
    exact: HashMap<PathBuf, Arc<str>>,
    /// By lowercase path, for a case-insensitive file system.
    folded: HashMap<String, Arc<str>>,
}

impl FileTexts {
    /// Let the checker read `text` for the file at `path`.
    pub fn set(&self, path: &Path, text: &str) {
        let text: Arc<str> = text.into();
        let mut texts = lock(&self.0);
        texts
            .folded
            .insert(slashes(path).to_lowercase(), Arc::clone(&text));
        texts.exact.insert(path.to_path_buf(), text);
    }

    /// The text for a path the checker asked about, matching case only on a
    /// case-sensitive file system.
    fn get(&self, path: &str, case_sensitive: bool) -> Option<Arc<str>> {
        let texts = lock(&self.0);
        let found = texts.exact.get(Path::new(path));
        if found.is_some() || case_sensitive {
            return found.cloned();
        }
        texts.folded.get(&path.to_lowercase()).cloned()
    }
}

/// The disk and the checker's own library files, with [`FileTexts`] on top.
/// Read-only.
struct StepFs {
    disk: Box<dyn FS>,
    texts: Arc<FileTexts>,
}

impl StepFs {
    fn text(&self, path: &str) -> Option<Arc<str>> {
        self.texts
            .get(path, self.disk.use_case_sensitive_file_names())
    }
}

fn read_only<T>() -> Result<T, String> {
    Err("the type checker does not write files".to_string())
}

impl FS for StepFs {
    fn use_case_sensitive_file_names(&self) -> bool {
        self.disk.use_case_sensitive_file_names()
    }
    fn file_exists(&self, path: &str) -> bool {
        self.text(path).is_some() || self.disk.file_exists(path)
    }
    fn read_file(&self, path: &str) -> Option<String> {
        match self.text(path) {
            Some(text) => Some(text.to_string()),
            None => self.disk.read_file(path),
        }
    }
    fn write_file(&self, _: &str, _: &str) -> Result<(), String> {
        read_only()
    }
    fn append_file(&self, _: &str, _: &str) -> Result<(), String> {
        read_only()
    }
    fn remove(&self, _: &str) -> Result<(), String> {
        read_only()
    }
    fn chtimes(&self, _: &str, _: SystemTime, _: SystemTime) -> Result<(), String> {
        read_only()
    }
    fn directory_exists(&self, path: &str) -> bool {
        self.disk.directory_exists(path)
    }
    fn get_accessible_entries(&self, path: &str) -> Entries {
        self.disk.get_accessible_entries(path)
    }
    fn stat(&self, path: &str) -> Option<FileInfo> {
        self.disk.stat(path)
    }
    fn realpath(&self, path: &str) -> String {
        self.disk.realpath(path)
    }
}

/// The text of a TypeScript library file (`lib.es5.d.ts`, ...). They are part
/// of the checker, at `bundled:///libs/...` paths that are not on the disk.
pub fn library_text(path: &Path) -> Option<&'static str> {
    bundled::embedded_file(path.to_str()?)
}

/// The checker and the thread it runs on.
pub struct Checker {
    api: Arc<tsrs_api::Session>,
    /// One thread with [`CHECKER_STACK_SIZE`]. A pool, because the checker
    /// starts rayon jobs of its own: from a plain thread they would go to the
    /// global pool, whose workers may all be waiting for this answer.
    pool: rayon::ThreadPool,
}

impl Checker {
    /// Start a checker for the workspace at `cwd` that reads `texts` before
    /// the disk.
    pub fn start(cwd: &Path, texts: Arc<FileTexts>) -> Result<Self, String> {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .stack_size(CHECKER_STACK_SIZE)
            .thread_name(|_| CHECKER_THREAD.to_string())
            .build()
            .map_err(|error| error.to_string())?;
        quiet_checker_panics();
        let cwd = slashes(cwd);
        let api = run_on(&pool, move || {
            let disk = Box::new(bundled::wrap_fs(osvfs::fs()));
            tsrs_api::Session::new(SessionOptions::new(
                cwd,
                bundled::lib_path(),
                Arc::new(StepFs { disk, texts }),
                true,
            ))
        })?;
        Ok(Self { api, pool })
    }

    /// Ask a question of TypeScript's API: the answer is JSON, or a binary AST
    /// for `getSourceFile`.
    pub fn ask(&self, method: &str, params: &Value) -> Result<Vec<u8>, String> {
        let api = Arc::clone(&self.api);
        let (name, params) = (method.to_string(), params.to_string());
        run_on(&self.pool, move || {
            match api.handle_request(&name, params.as_bytes()) {
                Ok(Response::Json(text)) => Ok(text.into_bytes()),
                Ok(Response::Binary(bytes)) => Ok(bytes),
                Err(error) => Err(format!("{name}: {error}")),
            }
        })?
    }
}

impl Drop for Checker {
    fn drop(&mut self) {
        // Frees the programs, on the checker's thread. Nobody waits for it.
        let api = Arc::clone(&self.api);
        self.pool.spawn(move || {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| api.close()));
        });
    }
}

/// Run `work` on `pool` and only wait for it: a rayon worker that called
/// `install` would run other jobs of its own pool meanwhile, and one of those
/// could be waiting for the session we hold.
fn run_on<T: Send + 'static>(
    pool: &rayon::ThreadPool,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    let (answer, answered) = std::sync::mpsc::sync_channel(1);
    pool.spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
        let _ = answer.send(result.map_err(|_| "panicked".to_string()));
    });
    answered
        .recv()
        .unwrap_or_else(|_| Err("no answer".to_string()))
}

const CHECKER_THREAD: &str = "codemod-ts-types";

/// The CLI owns the terminal: a panic the checker recovers from is a question
/// without an answer, not a report on stderr.
fn quiet_checker_panics() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().name() != Some(CHECKER_THREAD) {
                previous(info);
            }
        }));
    });
}

/// A path as the checker spells it.
fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// A file's AST as the checker encodes it: a flat array of fixed-size nodes
/// in pre-order (`kind`, `pos`, `end`, `next`, `parent`, `data`, `flags`).
pub struct BinaryAst {
    data: Vec<u8>,
    nodes: usize,
    file: u64,
}

pub struct AstNode {
    /// TypeScript 7's `SyntaxKind`. A list has a number that is none.
    pub kind: u32,
    /// In UTF-16 units, `pos` including leading trivia.
    pub pos: u32,
    pub end: u32,
    /// The node it is directly in; lists do not count.
    pub parent: Option<u32>,
    /// A list of nodes, which is no node of its own.
    pub is_list: bool,
}

impl BinaryAst {
    /// `None` for the empty answer about a file the project does not have.
    pub fn new(data: Vec<u8>) -> Option<Self> {
        let nodes = u32_at(&data, HEADER_OFFSET_NODES)? as usize;
        let id = data.get(HEADER_OFFSET_SOURCE_FILE_ID..HEADER_OFFSET_SOURCE_FILE_ID + 8)?;
        let file = u64::from_le_bytes(id.try_into().ok()?);
        Some(Self { data, nodes, file })
    }

    /// What the handles of its nodes call the file by.
    pub fn file_id(&self) -> u64 {
        self.file
    }

    /// Every node, by its index.
    pub fn nodes(&self) -> impl Iterator<Item = AstNode> + '_ {
        let count = self.data.len().saturating_sub(self.nodes) / NODE_SIZE;
        (0..count as u32).map_while(|index| {
            let kind = self.field(index, NODE_OFFSET_KIND)?;
            Some(AstNode {
                kind,
                pos: self.field(index, NODE_OFFSET_POS)?,
                end: self.field(index, NODE_OFFSET_END)?,
                parent: self.parent(index),
                is_list: kind == SYNTAX_KIND_NODE_LIST,
            })
        })
    }

    fn field(&self, index: u32, offset: usize) -> Option<u32> {
        u32_at(&self.data, self.nodes + index as usize * NODE_SIZE + offset)
    }

    fn parent(&self, index: u32) -> Option<u32> {
        let mut parent = self.field(index, NODE_OFFSET_PARENT)?;
        // Lists sit between a node and its children.
        while self.field(parent, NODE_OFFSET_KIND)? == SYNTAX_KIND_NODE_LIST {
            parent = self.field(parent, NODE_OFFSET_PARENT)?;
        }
        Some(parent)
    }
}

fn u32_at(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}
