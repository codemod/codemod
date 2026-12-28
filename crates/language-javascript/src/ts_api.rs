//! Types from the TypeScript checker, run in this process: `tsrs`, the Rust
//! port of TypeScript 7. Opt-in: code that imports `types` from
//! `codemod/semantic`.
//!
//! We ask through [`tsrs_api::Session`], TypeScript's own programmatic API
//! (`typescript/unstable/sync`) without the pipe: a method name and JSON
//! parameters. It changes between TypeScript minors, so the `tsrs` crates are
//! pinned to one version in the workspace's `Cargo.toml`. Positions are UTF-16
//! offsets. Declarations come back as node handles
//! (`index.kind.#file.path`), an index into the file's binary AST
//! (`getSourceFile`), where each node is a fixed-size record with its `pos`
//! and `end`.
//!
//! Nothing is loaded until the first question. A checker that fails to start
//! is not tried again: questions then get no answer. A panic in the checker
//! costs the question that hit it. `CODEMOD_TS_API=off` keeps types off even
//! when a workflow asks for them.
//!
//! Answers describe the step's start, like every semantic answer: the
//! checker reads each file once per step. It reads them through [`StepFs`]: a
//! file the run told the provider about (an earlier step's edit, which a dry
//! run keeps in memory) comes from [`FileTexts`], anything else from the
//! disk. The checker never writes.

use language_core::ByteRange;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::SystemTime;
use tsrs_api::{Handler, Response, SessionOptions};
use tsrs_api_codec::format::{
    HEADER_OFFSET_NODES, HEADER_OFFSET_SOURCE_FILE_ID, NODE_OFFSET_END, NODE_OFFSET_KIND,
    NODE_OFFSET_PARENT, NODE_OFFSET_POS, NODE_SIZE, SYNTAX_KIND_NODE_LIST,
};
use tsrs_ast::Kind;
use tsrs_vfs::{bundled, osvfs, Entries, FileInfo, FS};

/// Most members an interface or property signature may resolve to. Past
/// that the call is left unresolved (with the signature as its declaration):
/// a member that many objects write is not worth one edge per object.
pub(crate) const MAX_IMPLEMENTATIONS: usize = 16;

/// The checker recurses deeply on nested types; TypeScript's own threads get
/// as much. Only the pages used cost memory.
const CHECKER_STACK_SIZE: usize = 512 << 20;

/// Nodes that write a member.
const MEMBER_WRITE_KINDS: [u32; 5] = [
    Kind::PropertyDeclaration as u32,
    Kind::MethodDeclaration as u32,
    Kind::GetAccessor as u32,
    Kind::PropertyAssignment as u32,
    Kind::ShorthandPropertyAssignment as u32,
];

/// A declaration the checker pointed at.
#[derive(Debug, Clone)]
pub(crate) struct TsDecl {
    /// The file, as the workspace spells it when known.
    pub path: PathBuf,
    /// The node's range in UTF-16 units, `pos` including leading trivia.
    pub pos16: u32,
    pub end16: u32,
    /// In a library: `node_modules` or a `.d.ts` file.
    pub library: bool,
    /// The checker's node handle, for follow-up questions.
    handle: NodeHandle,
}

impl TsDecl {
    /// The declaration's syntax kind number (TypeScript 7's `SyntaxKind`).
    #[cfg(test)]
    pub fn kind(&self) -> u32 {
        self.handle.kind
    }
}

/// The members a signature resolves to: empty when there are more than
/// [`MAX_IMPLEMENTATIONS`].
#[derive(Debug, Clone, Default)]
pub(crate) struct Related {
    pub decls: Vec<TsDecl>,
}

/// A node, as the checker names it: `index.kind.#file.path`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct NodeHandle {
    index: u32,
    kind: u32,
    /// The parsed file (one text parsed with one set of options).
    file: u64,
    /// The file's path, lowercase on a case-insensitive file system.
    path: String,
}

impl NodeHandle {
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.splitn(4, '.');
        Some(Self {
            index: parts.next()?.parse().ok()?,
            kind: parts.next()?.parse().ok()?,
            file: parts.next()?.strip_prefix('#')?.parse().ok()?,
            path: parts.next()?.to_string(),
        })
    }

    /// The form questions take.
    fn request(&self) -> String {
        format!("{}.#{}", self.index, self.file)
    }

    fn library(&self) -> bool {
        self.path.contains("/node_modules/") || self.path.ends_with(".d.ts")
    }
}

/// File texts the checker reads instead of the disk.
#[derive(Debug, Default)]
pub(crate) struct FileTexts(parking_lot::RwLock<Texts>);

#[derive(Debug, Default)]
struct Texts {
    exact: HashMap<PathBuf, Arc<str>>,
    /// By lowercase path, for a case-insensitive file system.
    folded: HashMap<String, Arc<str>>,
}

impl FileTexts {
    pub(crate) fn set(&self, path: &Path, text: &str) {
        let text: Arc<str> = text.into();
        let mut texts = self.0.write();
        texts
            .folded
            .insert(slashes(path).to_lowercase(), Arc::clone(&text));
        texts.exact.insert(path.to_path_buf(), text);
    }

    /// The text for a path the checker asked about, matching case only on a
    /// case-sensitive file system.
    fn get(&self, path: &str, case_sensitive: bool) -> Option<Arc<str>> {
        let texts = self.0.read();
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
pub(crate) fn library_text(path: &Path) -> Option<&'static str> {
    bundled::embedded_file(path.to_str()?)
}

pub(crate) struct TsTypes {
    cwd: PathBuf,
    texts: Arc<FileTexts>,
    session: Mutex<Option<Session>>,
    dead: AtomicBool,
}

impl std::fmt::Debug for TsTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TsTypes({})", self.cwd.display())
    }
}

impl TsTypes {
    /// The checker for a workspace, unless `CODEMOD_TS_API=off`.
    pub(crate) fn new(workspace_root: &Path, texts: Arc<FileTexts>) -> Option<Self> {
        if std::env::var_os("CODEMOD_TS_API").is_some_and(|value| value == "off") {
            return None;
        }
        Some(Self {
            cwd: workspace_root.to_path_buf(),
            texts,
            session: Mutex::new(None),
            dead: AtomicBool::new(false),
        })
    }

    fn with_session<T: Default>(&self, f: impl FnOnce(&mut Session) -> Result<T, String>) -> T {
        if self.dead.load(Ordering::Relaxed) {
            return T::default();
        }
        let mut guard = self.session.lock();
        if guard.is_none() {
            match Session::start(&self.cwd, Arc::clone(&self.texts)) {
                Ok(session) => *guard = Some(session),
                Err(error) => {
                    log::warn!("TypeScript checker did not start: {error}");
                    self.dead.store(true, Ordering::Relaxed);
                    return T::default();
                }
            }
        }
        let session = guard.as_mut().expect("started above");
        match f(session) {
            Ok(value) => value,
            Err(error) => {
                log::debug!("TypeScript checker: {error}");
                T::default()
            }
        }
    }

    /// Open together those of `files` no loaded project lists (a crawl's next
    /// level), before they are asked about one at a time. Each open otherwise
    /// rebuilds the inferred project, which grows with every library file a
    /// crawl walks into. Answers are the same.
    pub(crate) fn open_ahead(&self, files: &[PathBuf]) {
        self.with_session(|s| {
            let new: Vec<&Path> = files
                .iter()
                .map(PathBuf::as_path)
                .filter(|file| {
                    !s.file_project.contains_key(*file)
                        && !s.root_owner.contains_key(&s.server_path(file))
                })
                .collect();
            // One file is opened when it is asked about, if it is.
            if new.len() < 2 {
                return Ok(());
            }
            s.open(&new)
        })
    }

    /// Questions and time spent per method so far.
    #[cfg(test)]
    pub(crate) fn stats(&self) -> Vec<(String, u32, std::time::Duration)> {
        let guard = self.session.lock();
        let mut out: Vec<_> = guard
            .iter()
            .flat_map(|s| s.stats.iter())
            .map(|(method, (count, time))| (method.clone(), *count, *time))
            .collect();
        out.sort_by_key(|stat| std::cmp::Reverse(stat.2));
        out
    }

    /// Ask, in one question, for the symbols at every byte offset in
    /// `offsets` (the property names of a file's method calls). Later
    /// [`Self::declarations_at`] questions about them are answered from
    /// memory. A file is asked about once.
    pub(crate) fn prefetch(&self, file: &Path, content: &str, offsets: &[u32]) {
        self.with_session(|s| {
            if !s.prefetched.insert(file.to_path_buf()) || offsets.is_empty() {
                return Ok(());
            }
            let Some(project) = s.project_for(file)? else {
                return Ok(());
            };
            let positions: Vec<u32> = offsets.iter().map(|o| utf16_of(content, *o)).collect();
            let symbols = s.request_json(
                "getSymbolsAtPositions",
                &json!({ "snapshot": s.snapshot, "project": project, "file": slashes(file), "positions": positions }),
            )?;
            for (offset, symbol) in offsets.iter().zip(symbols.as_array().into_iter().flatten()) {
                s.symbols
                    .insert((file.to_path_buf(), *offset), declaration_handles(symbol));
            }
            Ok(())
        })
    }

    /// Declarations of the symbol at a byte offset: for the property name
    /// of `x.save()`, where `save` is declared on `x`'s type. Library
    /// declarations are included (`library: true`).
    pub(crate) fn declarations_at(&self, file: &Path, content: &str, offset: u32) -> Vec<TsDecl> {
        self.with_session(|s| {
            let Some(project) = s.project_for(file)? else {
                return Ok(Vec::new());
            };
            let key = (file.to_path_buf(), offset);
            let handles = match s.symbols.get(&key) {
                Some(handles) => handles.clone(),
                None => {
                    let position = utf16_of(content, offset);
                    let symbol = s.request_json(
                        "getSymbolAtPosition",
                        &json!({ "snapshot": s.snapshot, "project": project, "file": slashes(file), "position": position }),
                    )?;
                    let handles = declaration_handles(&symbol);
                    s.symbols.insert(key, handles.clone());
                    handles
                }
            };
            s.decls(project, handles)
        })
    }

    /// Declarations that implement or write a signature (an interface's
    /// method -> the class methods that implement it; a property signature
    /// -> the object literals that set it), by the checker's
    /// find-all-references. Workspace declarations only, at most
    /// [`MAX_IMPLEMENTATIONS`].
    pub(crate) fn related_declarations(&self, from: &Path, decl: &TsDecl) -> Related {
        self.with_session(|s| {
            if let Some(found) = s.related.get(&decl.handle) {
                return Ok(found.clone());
            }
            let Some(project) = s.project_for(from)? else {
                return Ok(Related::default());
            };
            // The checker answers for the declaration's name, not the
            // declaration node.
            let Some(name) = s.name_of(project, &decl.handle)? else {
                return Ok(Related::default());
            };
            let entries = s.request_json(
                "getReferencedSymbolsForNode",
                &json!({ "snapshot": s.snapshot, "project": project, "node": name.request(), "position": 0 }),
            )?;
            // Other definitions (a class method implementing an interface
            // method), and references that write the member: `{ m }`,
            // `{ m: v }`, `m() {}`, `m = v` in an object or class typed by
            // the interface. Those are references to the same symbol, so the
            // checker lists them under the declaration's own entry.
            let mut handles = Vec::new();
            for entry in entries.as_array().into_iter().flatten() {
                if let Some(definition) = entry.get("definition").and_then(node_handle) {
                    if definition != decl.handle {
                        handles.push(definition);
                    }
                }
                for reference in entry
                    .get("references")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(node_handle)
                {
                    if let Some(parent) = s.member_write_parent(project, &reference)? {
                        if parent != decl.handle {
                            handles.push(parent);
                        }
                    }
                }
            }
            handles.sort();
            handles.dedup();
            let decls: Vec<TsDecl> = s
                .decls(project, handles)?
                .into_iter()
                .filter(|d| !d.library)
                .collect();
            let found = Related {
                decls: if decls.len() > MAX_IMPLEMENTATIONS {
                    Vec::new()
                } else {
                    decls
                },
            };
            s.related.insert(decl.handle.clone(), found.clone());
            Ok(found)
        })
    }

    /// The type of the expression or declaration name with exactly this
    /// byte range, as the checker prints it.
    pub(crate) fn type_at(&self, file: &Path, content: &str, range: ByteRange) -> Option<String> {
        self.with_session(|s| {
            let Some(project) = s.project_for(file)? else {
                return Ok(None);
            };
            let Some(ast) = s.source_file(project, &slashes(file))? else {
                return Ok(None);
            };
            let Some(index) = ast.node_with_range(content, range) else {
                return Ok(None);
            };
            let handle = format!("{index}.#{}", ast.file_id());
            let ty = s.request_json(
                "getTypeAtLocation",
                &json!({ "snapshot": s.snapshot, "project": project, "location": handle }),
            )?;
            let Some(id) = ty.get("id").and_then(Value::as_u64) else {
                return Ok(None);
            };
            let text = s.request_json(
                "typeToString",
                &json!({ "snapshot": s.snapshot, "project": project, "type": id, "location": handle }),
            )?;
            Ok(text.as_str().map(str::to_string))
        })
    }
}

struct Session {
    checker: Checker,
    case_sensitive: bool,
    snapshot: u64,
    /// File -> its project's id (None: no project).
    file_project: HashMap<PathBuf, Option<String>>,
    /// Server path of a project's root file -> the project's id.
    root_owner: HashMap<String, String>,
    /// Project id -> the handle questions name it by. An inferred project
    /// gets a new one when it is rebuilt.
    project_handles: HashMap<String, u64>,
    /// Server path -> the path as the workspace spells it.
    real_paths: HashMap<String, PathBuf>,
    /// Binary ASTs by [`NodeHandle::file`]. Files are not edited during a
    /// session.
    asts: HashMap<u64, Arc<BinaryAst>>,
    /// (project handle, server path) -> the file's key in `asts`.
    project_files: HashMap<(u64, String), u64>,
    related: HashMap<NodeHandle, Related>,
    /// Declaration handles of the symbol at (file, byte offset).
    symbols: HashMap<(PathBuf, u32), Vec<NodeHandle>>,
    /// Files whose method calls were asked about in one batch.
    prefetched: HashSet<PathBuf>,
    /// Questions and time spent, by method (for the corpus metric).
    stats: HashMap<String, (u32, std::time::Duration)>,
}

/// The checker and the thread it runs on.
struct Checker {
    api: Arc<tsrs_api::Session>,
    /// One thread with [`CHECKER_STACK_SIZE`]. A pool, because the checker
    /// starts rayon jobs of its own: from a plain thread they would go to the
    /// global pool, whose workers may all be waiting for this answer.
    pool: rayon::ThreadPool,
}

impl Checker {
    fn start(cwd: &Path, texts: Arc<FileTexts>) -> Result<Self, String> {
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

    fn ask(&self, method: &str, params: &Value) -> Result<Vec<u8>, String> {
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

impl Session {
    fn start(cwd: &Path, texts: Arc<FileTexts>) -> Result<Self, String> {
        Ok(Self {
            checker: Checker::start(cwd, texts)?,
            case_sensitive: osvfs::fs().use_case_sensitive_file_names(),
            snapshot: 0,
            file_project: HashMap::new(),
            root_owner: HashMap::new(),
            project_handles: HashMap::new(),
            real_paths: HashMap::new(),
            asts: HashMap::new(),
            project_files: HashMap::new(),
            related: HashMap::new(),
            symbols: HashMap::new(),
            prefetched: HashSet::new(),
            stats: HashMap::new(),
        })
    }

    fn server_path(&self, path: &Path) -> String {
        let text = slashes(path);
        if self.case_sensitive {
            text
        } else {
            text.to_lowercase()
        }
    }

    fn real_path(&mut self, server_path: &str) -> PathBuf {
        if let Some(real) = self.real_paths.get(server_path) {
            return real.clone();
        }
        let real = if self.case_sensitive || bundled::is_bundled(server_path) {
            PathBuf::from(server_path)
        } else {
            recover_case(Path::new(server_path))
        };
        self.real_paths
            .insert(server_path.to_string(), real.clone());
        real
    }

    /// Open `files` in a new snapshot, and note the project of each and
    /// which project lists which root file. A file outside every project
    /// lands in the inferred project, and opens persist, so opening files
    /// together leaves the checker as opening them one by one would, without
    /// rebuilding the inferred project once per file.
    fn open(&mut self, files: &[&Path]) -> Result<(), String> {
        let names: Vec<String> = files.iter().map(|file| slashes(file)).collect();
        let previous = self.snapshot;
        let response = if previous == 0 {
            self.request_json("createSnapshot", &json!({ "openFiles": names }))?
        } else {
            self.request_json(
                "updateSnapshot",
                &json!({ "snapshot": previous, "changes": { "openFiles": names } }),
            )?
        };
        self.snapshot = response
            .get("snapshot")
            .and_then(Value::as_u64)
            .ok_or("no snapshot")?;
        if previous != 0 && previous != self.snapshot {
            let _ = self.request_json("release", &json!({ "snapshot": previous }));
        }
        // The projects this snapshot added or changed.
        for project in array(&response, "projects") {
            let (Some(id), Some(handle)) = (
                project.get("id").and_then(Value::as_str),
                project.get("handle").and_then(Value::as_u64),
            ) else {
                continue;
            };
            self.project_handles.insert(id.to_string(), handle);
            let config = project.get("parsedCommandLine").unwrap_or(&Value::Null);
            for root in array(config, "fileNames").filter_map(Value::as_str) {
                let server = self.server_path(Path::new(root));
                self.real_paths.insert(server.clone(), PathBuf::from(root));
                self.root_owner
                    .entry(server)
                    .or_insert_with(|| id.to_string());
            }
        }
        let operation = response.get("operation").unwrap_or(&Value::Null);
        for (file, opened) in files.iter().zip(array(operation, "openedFiles")) {
            let project = opened.get("project").and_then(Value::as_str);
            self.real_paths
                .insert(self.server_path(file), file.to_path_buf());
            self.file_project
                .insert(file.to_path_buf(), project.map(str::to_string));
        }
        Ok(())
    }

    /// The handle of the project a file belongs to: a project already loaded
    /// that lists it, else the one the checker opens for it (nearest
    /// tsconfig, or an inferred project).
    fn project_for(&mut self, file: &Path) -> Result<Option<u64>, String> {
        if !self.file_project.contains_key(file) {
            match self.root_owner.get(&self.server_path(file)).cloned() {
                Some(project) => {
                    self.file_project.insert(file.to_path_buf(), Some(project));
                }
                None => self.open(&[file])?,
            }
        }
        Ok(self
            .file_project
            .get(file)
            .and_then(Option::as_ref)
            .and_then(|id| self.project_handles.get(id))
            .copied())
    }

    /// A project's AST of a file.
    fn source_file(&mut self, project: u64, path: &str) -> Result<Option<Arc<BinaryAst>>, String> {
        let key = (project, self.server_path(Path::new(path)));
        if let Some(ast) = self
            .project_files
            .get(&key)
            .and_then(|id| self.asts.get(id))
        {
            return Ok(Some(Arc::clone(ast)));
        }
        let data = self.request(
            "getSourceFile",
            &json!({ "snapshot": self.snapshot, "project": project, "file": path }),
        )?;
        let Some(ast) = BinaryAst::new(data) else {
            return Ok(None);
        };
        let ast = Arc::new(ast);
        self.project_files.insert(key, ast.file_id());
        self.asts.insert(ast.file_id(), Arc::clone(&ast));
        Ok(Some(ast))
    }

    /// The AST a handle's index points into.
    fn ast_of(
        &mut self,
        project: u64,
        handle: &NodeHandle,
    ) -> Result<Option<Arc<BinaryAst>>, String> {
        if let Some(ast) = self.asts.get(&handle.file) {
            return Ok(Some(Arc::clone(ast)));
        }
        let real = slashes(&self.real_path(&handle.path));
        self.source_file(project, &real)
    }

    /// The handle of a declaration's name identifier.
    fn name_of(&mut self, project: u64, handle: &NodeHandle) -> Result<Option<NodeHandle>, String> {
        let Some(ast) = self.ast_of(project, handle)? else {
            return Ok(None);
        };
        Ok(ast
            .name_child(handle.index)
            .map(|(index, kind)| NodeHandle {
                index,
                kind,
                ..handle.clone()
            }))
    }

    /// The handle of a reference's parent when the parent writes a member:
    /// a property assignment (`m: v`, `{ m }`), method, field or accessor.
    fn member_write_parent(
        &mut self,
        project: u64,
        reference: &NodeHandle,
    ) -> Result<Option<NodeHandle>, String> {
        if reference.library() {
            return Ok(None);
        }
        let Some(ast) = self.ast_of(project, reference)? else {
            return Ok(None);
        };
        let Some(index) = ast.parent(reference.index) else {
            return Ok(None);
        };
        let Some((kind, _, _)) = ast.record(index as usize) else {
            return Ok(None);
        };
        Ok(MEMBER_WRITE_KINDS.contains(&kind).then(|| NodeHandle {
            index,
            kind,
            ..reference.clone()
        }))
    }

    /// Declarations for node handles, with library ones (`node_modules`,
    /// `.d.ts`) marked.
    fn decls(&mut self, project: u64, handles: Vec<NodeHandle>) -> Result<Vec<TsDecl>, String> {
        let mut out = Vec::new();
        for handle in handles {
            let Some(ast) = self.ast_of(project, &handle)? else {
                continue;
            };
            if let Some((_, pos16, end16)) = ast.record(handle.index as usize) {
                out.push(TsDecl {
                    path: self.real_path(&handle.path),
                    pos16,
                    end16,
                    library: handle.library(),
                    handle,
                });
            }
        }
        Ok(out)
    }

    fn request_json(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        let bytes = self.request(method, params)?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{method}: {e}"))
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Vec<u8>, String> {
        let started = std::time::Instant::now();
        let result = self.checker.ask(method, params);
        let stat = self.stats.entry(method.to_string()).or_default();
        stat.0 += 1;
        stat.1 += started.elapsed();
        result
    }
}

/// A path as the checker spells it.
fn slashes(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn array<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn node_handle(value: &Value) -> Option<NodeHandle> {
    NodeHandle::parse(value.as_str()?)
}

fn declaration_handles(symbol: &Value) -> Vec<NodeHandle> {
    array(symbol, "declarations")
        .filter_map(node_handle)
        .collect()
}

/// The checker lowercases paths on a case-insensitive file system. The
/// spelling on disk, component by component; as given where a directory
/// cannot be read.
fn recover_case(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        let name = component.as_os_str();
        let found = std::fs::read_dir(if out.as_os_str().is_empty() {
            Path::new(".")
        } else {
            &out
        })
        .ok()
        .and_then(|entries| {
            entries.flatten().map(|e| e.file_name()).find(|entry| {
                entry.to_string_lossy().to_lowercase() == name.to_string_lossy().to_lowercase()
            })
        });
        match (component, found) {
            (std::path::Component::Normal(_), Some(entry)) => out.push(entry),
            _ => out.push(name),
        }
    }
    out
}

/// A file's AST as the checker encodes it: a flat array of fixed-size nodes
/// in pre-order (`kind`, `pos`, `end`, `next`, `parent`, `data`, `flags`).
struct BinaryAst {
    data: Vec<u8>,
    nodes: usize,
    file: u64,
}

impl BinaryAst {
    /// `None` for the empty answer about a file the project does not have.
    fn new(data: Vec<u8>) -> Option<Self> {
        let nodes = u32_at(&data, HEADER_OFFSET_NODES)? as usize;
        let id = data.get(HEADER_OFFSET_SOURCE_FILE_ID..HEADER_OFFSET_SOURCE_FILE_ID + 8)?;
        let file = u64::from_le_bytes(id.try_into().ok()?);
        Some(Self { data, nodes, file })
    }

    /// The [`NodeHandle::file`] of its nodes.
    fn file_id(&self) -> u64 {
        self.file
    }

    fn node_count(&self) -> usize {
        self.data.len().saturating_sub(self.nodes) / NODE_SIZE
    }

    /// A node's kind, `pos` and `end`.
    fn record(&self, index: usize) -> Option<(u32, u32, u32)> {
        let base = self.nodes + index * NODE_SIZE;
        Some((
            u32_at(&self.data, base + NODE_OFFSET_KIND)?,
            u32_at(&self.data, base + NODE_OFFSET_POS)?,
            u32_at(&self.data, base + NODE_OFFSET_END)?,
        ))
    }

    /// The first identifier child of a node (a declaration's name).
    fn name_child(&self, index: u32) -> Option<(u32, u32)> {
        let (_, _, end) = self.record(index as usize)?;
        for child in index as usize + 1..self.node_count() {
            let (kind, pos, _) = self.record(child)?;
            if kind != SYNTAX_KIND_NODE_LIST && pos >= end {
                return None;
            }
            if (kind == Kind::Identifier as u32 || kind == Kind::PrivateIdentifier as u32)
                && self.parent(child as u32) == Some(index)
            {
                return Some((child as u32, kind));
            }
        }
        None
    }

    fn parent(&self, index: u32) -> Option<u32> {
        let parent_of = |index: u32| {
            let base = self.nodes + index as usize * NODE_SIZE;
            u32_at(&self.data, base + NODE_OFFSET_PARENT)
        };
        let mut parent = parent_of(index)?;
        // Lists sit between a node and its children.
        while self.record(parent as usize)?.0 == SYNTAX_KIND_NODE_LIST {
            parent = parent_of(parent)?;
        }
        Some(parent)
    }

    /// The deepest node whose range, without leading trivia, is exactly
    /// range (bytes of content).
    fn node_with_range(&self, content: &str, range: ByteRange) -> Option<usize> {
        let start16 = utf16_of(content, range.start);
        let end16 = utf16_of(content, range.end);
        let mut found = None;
        for index in 1..self.node_count() {
            let Some((kind, pos, end)) = self.record(index) else {
                break;
            };
            if kind == SYNTAX_KIND_NODE_LIST || end != end16 || pos > start16 {
                continue;
            }
            if skip_trivia(content, byte_of(content, pos)) == range.start {
                found = Some(index);
            }
        }
        found
    }
}

fn u32_at(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

/// UTF-16 offset of a byte offset.
pub(crate) fn utf16_of(content: &str, byte: u32) -> u32 {
    let byte = (byte as usize).min(content.len());
    if content.is_ascii() {
        return byte as u32;
    }
    content
        .get(..byte)
        .map(|s| s.encode_utf16().count() as u32)
        .unwrap_or(byte as u32)
}

/// Byte offset of a UTF-16 offset.
pub(crate) fn byte_of(content: &str, utf16: u32) -> u32 {
    if content.is_ascii() {
        return utf16.min(content.len() as u32);
    }
    let mut units = 0u32;
    for (index, ch) in content.char_indices() {
        if units >= utf16 {
            return index as u32;
        }
        units += ch.len_utf16() as u32;
    }
    content.len() as u32
}

/// The first byte at or after `from` that is not whitespace or a comment.
pub(crate) fn skip_trivia(content: &str, from: u32) -> u32 {
    let bytes = content.as_bytes();
    let mut i = from as usize;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c => i += 1,
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i += 2;
            }
            _ if content[i..].starts_with('\u{feff}') => i += 3,
            _ => break,
        }
    }
    i.min(bytes.len()) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types(root: &Path) -> TsTypes {
        TsTypes {
            cwd: root.to_path_buf(),
            texts: Default::default(),
            session: Mutex::new(None),
            dead: AtomicBool::new(false),
        }
    }

    fn workspace(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        for (name, text) in files {
            let path = root.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        (dir, root)
    }

    #[test]
    fn offsets_round_trip_through_utf16() {
        let text = "// é\nconst x = \"😀\"; x";
        let x = text.rfind('x').unwrap() as u32;
        let u16 = utf16_of(text, x);
        assert_eq!(u16, x - 1 - 2);
        assert_eq!(byte_of(text, u16), x);
    }

    #[test]
    fn trivia_is_skipped() {
        let text = "a  /* c */ // d\n  b";
        assert_eq!(skip_trivia(text, 1), text.find('b').unwrap() as u32);
    }

    #[test]
    fn the_checker_answers_types_and_declarations() {
        let content = "// é\nclass C { m() {} }\nconst c: C = new C();\nc.m();\n";
        let (_dir, root) = workspace(&[("a.ts", content)]);
        let (types, file) = (types(&root), root.join("a.ts"));
        let c = content.rfind("c.m").unwrap() as u32;
        assert_eq!(
            types
                .type_at(&file, content, ByteRange::new(c, c + 1))
                .as_deref(),
            Some("C")
        );
        types.prefetch(&file, content, &[c + 2]);
        let decls = types.declarations_at(&file, content, c + 2);
        assert_eq!(decls.len(), 1);
        let start = skip_trivia(content, byte_of(content, decls[0].pos16)) as usize;
        let end = byte_of(content, decls[0].end16) as usize;
        assert_eq!(&content[start..end], "m() {}");
        assert_eq!(decls[0].path, file);
        assert!(!decls[0].library);
    }

    #[test]
    fn a_library_declaration_has_its_text() {
        let content = "[1].map(String);\n";
        let (_dir, root) = workspace(&[("a.ts", content)]);
        let map = content.find("map").unwrap() as u32;
        let decls = types(&root).declarations_at(&root.join("a.ts"), content, map);
        assert!(decls[0].library);
        let text = library_text(&decls[0].path).expect("a library file");
        let start = skip_trivia(text, byte_of(text, decls[0].pos16)) as usize;
        assert!(text[start..].starts_with("map<U>("), "{:?}", decls[0]);
    }

    /// The checker reads what the run told the provider, not the disk.
    #[test]
    fn texts_of_the_step_win_over_the_disk() {
        let content = "import { v } from \"./b\";\nv;\n";
        let (_dir, root) =
            workspace(&[("a.ts", content), ("b.ts", "export const v = 1 as number;")]);
        let types = types(&root);
        types
            .texts
            .set(&root.join("b.ts"), "export const v = \"s\" as string;");
        let v = content.rfind('v').unwrap() as u32;
        assert_eq!(
            types
                .type_at(&root.join("a.ts"), content, ByteRange::new(v, v + 1))
                .as_deref(),
            Some("string")
        );
    }

    /// Every worker of rayon's global pool waits for an answer at once. The
    /// checker's own rayon jobs (it lists a project's folders in parallel when
    /// there are many) must not need one of them.
    #[test]
    fn answers_while_the_global_pool_waits() {
        use rayon::prelude::*;
        let content = "const c = { m: 1 };\nc;\n";
        let names: Vec<String> = (0..256).map(|i| format!("d{i}/f.ts")).collect();
        let mut files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), content)).collect();
        files.push(("tsconfig.json", "{ \"include\": [\"**/*.ts\"] }"));
        let (_dir, root) = workspace(&files);
        let types = types(&root);
        let c = content.rfind('c').unwrap() as u32;
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let answers: Vec<Option<String>> = names
                .par_iter()
                .map(|n| types.type_at(&root.join(n), content, ByteRange::new(c, c + 1)))
                .collect();
            let _ = done.send(answers);
        });
        let answers = finished
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("deadlock");
        assert!(
            answers
                .iter()
                .all(|a| a.as_deref() == Some("{ m: number; }")),
            "{answers:?}"
        );
    }

    #[test]
    fn handles_parse() {
        let handle = NodeHandle::parse("12.175.#7./users/x/a.b.ts").unwrap();
        assert_eq!((handle.index, handle.kind, handle.file), (12, 175, 7));
        assert_eq!(handle.path, "/users/x/a.b.ts");
        assert_eq!(handle.request(), "12.#7");
    }
}
