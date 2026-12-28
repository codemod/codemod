//! `commitChanges(changes)` from `codemod/workflow`: edits in any file of the target
//! and whole-file changes, checked together. A commit is all or nothing: an
//! overlap, a new syntax error, an edit to a file it deletes or a path outside
//! the target throws, and nothing of it is kept. What it keeps waits for the
//! end of the step, where the workflow merges every callback's commits.

use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use rquickjs::{prelude::Opt, Array, Ctx, Exception, FromJs, Result, Value};
use sha2::{Digest, Sha256};

use super::splice::{apply_resolved, resolve, Overlaps, Resolved};
use super::types::JsEdit;
use crate::sandbox::engine::execution_engine::{JssgFileChanges, TargetDirectory};

/// One change a commit keeps, with paths relative to the target (`/`
/// separators). Edits are on the file as the step started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Committed {
    Edits {
        path: String,
        /// The bytes these offsets were resolved against, without retaining
        /// a copy of the file in every callback that edited it.
        base_hash: [u8; 32],
        edits: Vec<Resolved>,
        /// Whether the merged file must parse as well as before.
        check: bool,
        /// Whether the workflow host got this change from `file.write`,
        /// not from AST edits submitted with `commitChanges`.
        whole_file_write: bool,
    },
    Create {
        path: String,
        text: String,
    },
    Move {
        from: String,
        to: String,
        base_hash: Option<[u8; 32]>,
    },
    Delete {
        path: String,
        base_hash: Option<[u8; 32]>,
    },
}

impl Committed {
    /// The file the change is about: where it is at the step's start, or
    /// the file it creates.
    pub fn path(&self) -> &str {
        match self {
            Self::Edits { path, .. } | Self::Create { path, .. } | Self::Delete { path, .. } => {
                path
            }
            Self::Move { from, .. } => from,
        }
    }
}

/// Where commits wait for the end of the step. Shared with the host, which
/// takes them after each callback.
#[derive(Debug, Clone, Default)]
pub struct CommitSink(pub Arc<Mutex<Vec<Committed>>>);

impl CommitSink {
    pub fn take(&self) -> Vec<Committed> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

/// `globalThis.__codemodCommit(changes, options)`, which `codemod/workflow`'s
/// `commit` calls.
pub fn install(ctx: &Ctx<'_>) -> Result<()> {
    let commit = rquickjs::Function::new(ctx.clone(), commit_rjs)?.with_name("commitChanges")?;
    ctx.globals().set("__codemodCommit", commit)
}

fn commit_rjs<'js>(ctx: Ctx<'js>, changes: Value<'js>, options: Opt<Value<'js>>) -> Result<usize> {
    let throw =
        |message: String| Exception::throw_message(&ctx, &format!("commitChanges(): {message}"));
    let (target, file_changes) = match (
        ctx.userdata::<TargetDirectory>().map(|t| t.0.clone()),
        ctx.userdata::<JssgFileChanges>().map(|c| (*c).clone()),
    ) {
        (Some(target), Some(changes)) if changes.pending.is_some() => (target, changes),
        _ => {
            return Err(throw(
                "works inside a forEachFile callback, a function step or a reducer".into(),
            ))
        }
    };
    let pending = file_changes.pending.expect("checked above");
    let Some(sink) = file_changes.commits.clone() else {
        return Err(throw(
            "works inside a forEachFile callback, a function step or a reducer".into(),
        ));
    };
    let options = match options.0.filter(|v| !v.is_undefined() && !v.is_null()) {
        None => None,
        Some(value) => match value.into_object() {
            Some(object) => Some(object),
            None => {
                return Err(throw(
                    "options must be an object: { overlaps, check }".into(),
                ))
            }
        },
    };
    let (overlaps, check) = match options {
        Some(options) => {
            let overlaps = match options.get::<_, Option<String>>("overlaps")?.as_deref() {
                None | Some("error") => Overlaps::Error,
                Some("first-wins") => Overlaps::FirstWins,
                Some(other) => {
                    return Err(throw(format!(
                        "overlaps is \"error\" or \"first-wins\", not {other:?}"
                    )))
                }
            };
            (
                overlaps,
                options.get::<_, Option<bool>>("check")?.unwrap_or(true),
            )
        }
        None => (Overlaps::Error, true),
    };
    let Some(items) = changes.as_array() else {
        return Err(throw(
            "expects an array of edits and file changes (createFile, moveFile, deleteFile from codemod/files)".into(),
        ));
    };
    let workspace = Workspace {
        target: &target,
        pending: &pending,
    };
    let request = read_request(&ctx, items, &workspace).map_err(&throw)?;
    let committed = request.check(&workspace, overlaps, check).map_err(&throw)?;
    let kept = committed.len();
    sink.0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .extend(committed);
    // How many entries this call added, so a forEachFile batch can tell
    // whose they are (workflow's js/callback_prelude.ts).
    Ok(kept)
}

/// The target and its files as the step started.
struct Workspace<'a> {
    target: &'a Path,
    pending: &'a crate::sandbox::engine::PendingFiles,
}

impl Workspace<'_> {
    /// `path` (absolute, or relative to the target) relative to the target,
    /// with `/` separators: an error when it is outside.
    fn relative(&self, path: &str) -> std::result::Result<String, String> {
        let given = Path::new(path);
        let outside = || format!("'{path}' is outside the target");
        if given
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(outside());
        }
        let relative: PathBuf = if given.is_absolute() {
            match given.strip_prefix(self.target) {
                Ok(relative) => relative.to_path_buf(),
                Err(_) => {
                    let canonical = |p: &Path| dunce::canonicalize(p).unwrap_or(p.to_path_buf());
                    canonical(given)
                        .strip_prefix(canonical(self.target))
                        .map_err(|_| outside())?
                        .to_path_buf()
                }
            }
        } else {
            given.to_path_buf()
        };
        let parts: Vec<String> = relative
            .components()
            .filter_map(|c| match c {
                Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect();
        if parts.is_empty() {
            return Err(outside());
        }
        Ok(parts.join("/"))
    }

    fn full(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.target.to_path_buf(), |path, part| path.join(part))
    }

    /// The file's text as the step started: `NotFound` when there is no
    /// file, `InvalidData` when it is not UTF-8 text.
    fn text(&self, relative: &str) -> std::io::Result<String> {
        self.pending.text_at_step_start(&self.full(relative))
    }

    /// Whether the file was there as the step started, text or not.
    fn exists(&self, relative: &str) -> bool {
        self.pending.exists_at_step_start(&self.full(relative))
    }
}

/// What one `commitChanges()` call was given, sorted out.
#[derive(Default)]
struct Request {
    /// Edits by file, in the order the files first appear.
    edits: Vec<(String, Vec<JsEdit>)>,
    creates: Vec<(String, String)>,
    moves: Vec<(String, String)>,
    deletes: Vec<String>,
}

fn read_request<'js>(
    ctx: &Ctx<'js>,
    items: &Array<'js>,
    workspace: &Workspace<'_>,
) -> std::result::Result<Request, String> {
    let mut request = Request::default();
    for (index, item) in items.iter::<Value>().enumerate() {
        let item = item.map_err(|e| e.to_string())?;
        let Some(object) = item.as_object() else {
            return Err(format!(
                "item {index} is not an edit or a file change (createFile, moveFile, deleteFile from codemod/files)"
            ));
        };
        let op: Option<String> = object.get("op").map_err(|e| e.to_string())?;
        let string = |key: &str| -> std::result::Result<String, String> {
            object
                .get::<_, Option<String>>(key)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| {
                    format!(
                        "item {index} ({}) has no {key}",
                        op.as_deref().unwrap_or("edit")
                    )
                })
        };
        match op.as_deref() {
            Some("create") => {
                let path = workspace.relative(&string("path")?)?;
                request.creates.push((path, string("text")?));
            }
            Some("move") => {
                let from = workspace.relative(&string("from")?)?;
                let to = workspace.relative(&string("to")?)?;
                request.moves.push((from, to));
            }
            Some("delete") => {
                request.deletes.push(workspace.relative(&string("path")?)?);
            }
            Some(other) => {
                return Err(format!(
                    "item {index} has op {other:?}: file changes are \"create\", \"move\" and \"delete\""
                ))
            }
            None => {
                let edit = JsEdit::from_js(ctx, item.clone()).map_err(|_| {
                    format!(
                        "item {index} is not an edit (node.replace(), codemod/ast-edit) or a file change (createFile, moveFile, deleteFile from codemod/files)"
                    )
                })?;
                let Some(file) = edit.file().map(str::to_string) else {
                    return Err(format!(
                        "the edit at {}..{} (item {index}) has no file: it was made on parsed text. Make it on parse(file) or on a node a lookup gave",
                        edit.start_pos, edit.end_pos
                    ));
                };
                let path = workspace.relative(&file)?;
                match request.edits.iter_mut().find(|(p, _)| *p == path) {
                    Some((_, edits)) => edits.push(edit),
                    None => request.edits.push((path, vec![edit])),
                }
            }
        }
    }
    Ok(request)
}

impl Request {
    fn check(
        self,
        workspace: &Workspace<'_>,
        overlaps: Overlaps,
        check: bool,
    ) -> std::result::Result<Vec<Committed>, String> {
        let mut committed = Vec::new();
        // Whole-file changes first: the edits are checked against them.
        let once = |touched: &[&str], path: &str, what: &str| -> std::result::Result<(), String> {
            if touched.contains(&path) {
                return Err(format!(
                    "'{path}' is {what} and also created, moved or deleted in the same commit"
                ));
            }
            Ok(())
        };
        let mut deleted: Vec<&str> = Vec::new();
        for path in &self.deletes {
            once(&deleted, path, "deleted")?;
            if !workspace.exists(path) {
                return Err(format!("deleteFile('{path}'): there is no such file"));
            }
            deleted.push(path);
        }
        // Paths moved, moved to or created. A path the commit deletes may be
        // moved to or created again: the file there is replaced.
        let mut touched: Vec<&str> = Vec::new();
        for (from, to) in &self.moves {
            once(&deleted, from, "moved")?;
            once(&touched, from, "moved")?;
            once(&touched, to, "a move's destination")?;
            if !workspace.exists(from) {
                return Err(format!("moveFile('{from}', '{to}'): there is no such file"));
            }
            if workspace.exists(to) && !deleted.contains(&to.as_str()) {
                return Err(format!("moveFile('{from}', '{to}'): '{to}' exists"));
            }
            touched.push(from);
            touched.push(to);
        }
        for (path, _) in &self.creates {
            once(&touched, path, "created")?;
            if workspace.exists(path) && !deleted.contains(&path.as_str()) {
                return Err(format!(
                    "createFile('{path}'): the file exists; edit it, or delete it in the same commit"
                ));
            }
            touched.push(path);
        }
        for (path, edits) in self.edits {
            if self.deletes.contains(&path) {
                return Err(format!("'{path}' is edited and deleted in the same commit"));
            }
            let base = match workspace.text(&path) {
                Ok(base) => base,
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                    return Err(format!(
                        "'{path}' is not UTF-8 text, so it cannot be edited"
                    ))
                }
                Err(_) if !workspace.exists(&path) => {
                    return Err(format!("'{path}' is not a file of the target"))
                }
                Err(e) => return Err(format!("'{path}' cannot be read: {e}")),
            };
            let expected = super::sg_node::text_id_of(&base);
            if let Some(edit) = edits
                .iter()
                .find(|e| e.tree().is_some_and(|t| t != expected))
            {
                return Err(format!(
                    "the edit at {path}:{}..{} was made on other text than the file as the step started (a root.edited() tree, or text parsed by hand); make edits on parse(file) or on a node a lookup gave",
                    edit.start_pos, edit.end_pos
                ));
            }
            let resolved = resolve(
                &base,
                edits.into_iter().map(JsEdit::into_splice).collect(),
                overlaps,
            )
            .map_err(|e| format!("{path}: {}", e.trim_start_matches("commitEdits: ")))?;
            if check {
                let after = apply_resolved(&base, &resolved);
                super::check::remember(&after.text, after.origins);
                if let Some(problem) =
                    super::check::new_syntax_error(None, &path, &base, &after.text)
                {
                    return Err(format!("{path}: {problem}"));
                }
            }
            committed.push(Committed::Edits {
                path,
                base_hash: Sha256::digest(base.as_bytes()).into(),
                edits: resolved,
                check,
                whole_file_write: false,
            });
        }
        let source_hash = |path: &str| {
            workspace
                .pending
                .source_hash(&workspace.full(path))
                .map_err(|e| format!("{path}: cannot read the file ({e})"))
        };
        for path in self.deletes {
            committed.push(Committed::Delete {
                base_hash: source_hash(&path)?,
                path,
            });
        }
        for (from, to) in self.moves {
            committed.push(Committed::Move {
                base_hash: source_hash(&from)?,
                from,
                to,
            });
        }
        committed.extend(
            self.creates
                .into_iter()
                .map(|(path, text)| Committed::Create { path, text }),
        );
        Ok(committed)
    }
}
