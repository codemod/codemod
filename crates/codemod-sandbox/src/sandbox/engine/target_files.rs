//! Target-scoped file access for transforms and callbacks.

use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path, PathBuf};

use globset::GlobBuilder;
use rquickjs::loader::Resolver;
use rquickjs::module::{Declarations, Exports, ModuleDef};
use rquickjs::prelude::{Async, Func};
use rquickjs::{Ctx, Error, Exception, JsLifetime, Object, Result};

use super::PendingFiles;

pub const FS_REPLACEMENT: &str =
    "fs is not available in 2.0 workflows; use `import { files } from \"codemod/files\"` inside a callback";

/// Marks the replayed workflow body, where target reads are not allowed.
pub struct WorkflowBody;

unsafe impl<'js> JsLifetime<'js> for WorkflowBody {
    type Changed<'to> = WorkflowBody;
}

pub fn is_fs(name: &str) -> bool {
    matches!(
        name.strip_prefix("node:").unwrap_or(name),
        "fs" | "fs/promises"
    )
}

/// Run before the builtin and package resolvers.
pub struct WorkflowFsResolver(pub bool);

impl Resolver for WorkflowFsResolver {
    fn resolve(&mut self, _ctx: &Ctx<'_>, base: &str, name: &str) -> Result<String> {
        if is_fs(name) {
            if self.0 {
                return Ok(if name.ends_with("/promises") {
                    "codemod-internal:fs-promises"
                } else {
                    "codemod-internal:fs-compat"
                }
                .into());
            }
            return Err(Error::new_loading_message(name, FS_REPLACEMENT));
        }
        Err(Error::new_resolving(base, name))
    }
}

/// Directories `files.list(glob, { includeIgnored: true })` still skips:
/// dependencies, git's own files and build output, which can hold millions
/// of files. A glob that names one (`node_modules/pkg/**`) walks it.
pub const SKIPPED_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "dist",
    "build",
    "out",
    "target",
    ".next",
    ".nuxt",
    ".output",
    ".svelte-kit",
    ".turbo",
    ".cache",
    "coverage",
    "__pycache__",
    ".venv",
    "venv",
    ".tox",
    ".terraform",
    ".pnpm-store",
    ".yarn",
];

/// The files in git's index under `root`, or none outside a repository.
fn tracked_files(root: &Path) -> Vec<PathBuf> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .filter_map(|path| std::str::from_utf8(path).ok())
        .map(|path| root.join(path))
        .collect()
}

#[derive(Clone)]
pub struct TargetFiles {
    target: PathBuf,
    root: PathBuf,
    pending: PendingFiles,
}

// No references to JS values are stored here.
unsafe impl<'js> JsLifetime<'js> for TargetFiles {
    type Changed<'to> = TargetFiles;
}

impl TargetFiles {
    pub fn new(target: PathBuf, pending: PendingFiles) -> Self {
        let root = dunce::canonicalize(&target).unwrap_or_else(|_| target.clone());
        Self {
            target,
            root,
            pending,
        }
    }

    /// A write that bypassed these files (2.1's `root.write()`), for the
    /// run's report.
    pub fn note_direct_write(
        &self,
        path: &Path,
        before: Option<String>,
        after: &str,
        dry_run: bool,
    ) {
        self.pending.note_direct_write(path, before, after, dry_run);
    }

    pub fn created(&self) -> Vec<(String, String)> {
        self.pending
            .created()
            .into_iter()
            .filter_map(|(path, text)| Some((slash(path.strip_prefix(&self.root).ok()?), text)))
            .collect()
    }

    /// Resolve relative and target-local absolute paths, including new paths.
    /// A symlink isn't part of the workflow's file view.
    fn resolve(&self, input: &str) -> std::result::Result<PathBuf, String> {
        let outside =
            || format!("files: '{input}' must stay inside the target (symlinks are not followed)");
        let input = input.replace('\\', "/");
        let path = Path::new(&input);
        let relative = if path.is_absolute() {
            path.strip_prefix(&self.root)
                .or_else(|_| path.strip_prefix(&self.target))
                .map_err(|_| outside())?
        } else {
            path
        };
        let mut full = self.root.clone();
        for part in relative.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir if full != self.root => {
                    full.pop();
                }
                Component::Normal(part) => {
                    full.push(part);
                    match std::fs::symlink_metadata(&full) {
                        Ok(metadata) if metadata.is_symlink() => return Err(outside()),
                        Ok(_) => {}
                        Err(e) if missing(&e) => {}
                        Err(e) => return Err(format!("files: '{input}': {e}")),
                    }
                }
                _ => return Err(outside()),
            }
        }
        Ok(full)
    }

    pub fn read(&self, path: &str) -> std::result::Result<String, String> {
        let full = self.resolve(path)?;
        match self.kind(&full, false)? {
            "file" => self
                .pending
                .read(&full)
                .map_err(|e| format!("files.read('{path}'): {e}")),
            "directory" => Err(format!("files.read('{path}'): it is a directory")),
            _ => Err(format!("files.read('{path}'): no such file")),
        }
    }

    pub fn exists(&self, path: &str) -> std::result::Result<bool, String> {
        Ok(self.kind(&self.resolve(path)?, true)? != "missing")
    }

    pub fn is_file(&self, path: &str) -> std::result::Result<bool, String> {
        Ok(self.kind(&self.resolve(path)?, false)? == "file")
    }

    /// The target, links resolved.
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn create(&self, path: &str, text: String) -> std::result::Result<(), String> {
        let full = self.resolve(path)?;
        if self.kind(&full, true)? != "missing" {
            return Err(format!("files.create('{path}'): already exists"));
        }
        for parent in full.ancestors().skip(1).take_while(|p| *p != self.root) {
            if self.kind(parent, false)? == "file" {
                return Err(format!(
                    "files.create('{path}'): '{}' is a file",
                    parent.display()
                ));
            }
        }
        self.pending
            .create(full, text)
            .map_err(|e| format!("files.create('{path}'): {e}"))
    }

    /// 1.x `fs.writeFileSync`: a new file, or new text for one there.
    /// The change is the step's, committed with its other changes.
    pub fn write(&self, path: &str, text: String) -> std::result::Result<(), String> {
        let full = self.resolve(path)?;
        match self.kind(&full, true)? {
            "missing" => self.create(path, text),
            "file" => {
                let (_, taken) = self
                    .pending
                    .take(&full)
                    .map_err(|e| format!("EIO: writeFile('{path}'): {e}"))?;
                if taken.set(text) {
                    Ok(())
                } else {
                    Err(format!("EIO: writeFile('{path}'): the step is over"))
                }
            }
            _ => Err(format!(
                "EISDIR: illegal operation on a directory, open '{path}'"
            )),
        }
    }

    /// 1.x `fs.unlinkSync`: delete a file, when the step commits.
    pub fn remove(&self, path: &str) -> std::result::Result<(), String> {
        let full = self.resolve(path)?;
        match self.kind(&full, false)? {
            "file" => {}
            "missing" => {
                return Err(format!(
                    "ENOENT: no such file or directory, unlink '{path}'"
                ))
            }
            _ => return Err(format!("EPERM: operation not permitted, unlink '{path}'")),
        }
        let (_, taken) = self
            .pending
            .take(&full)
            .map_err(|e| format!("EIO: unlink('{path}'): {e}"))?;
        if taken.delete() {
            Ok(())
        } else {
            Err(format!("EIO: unlink('{path}'): the step is over"))
        }
    }

    pub fn list(&self, pattern: &str) -> std::result::Result<Vec<String>, String> {
        self.list_with(pattern, false)
    }

    /// [`Self::list`], or with `include_ignored` (`files.list(glob, {
    /// includeIgnored: true })`) also the files `.gitignore` ignores, such
    /// as `.env`, except in [`SKIPPED_DIRS`] unless the glob names one.
    pub fn list_with(
        &self,
        pattern: &str,
        include_ignored: bool,
    ) -> std::result::Result<Vec<String>, String> {
        let pattern = pattern.replace('\\', "/");
        if pattern.starts_with('/')
            || pattern.as_bytes().get(1) == Some(&b':')
            || pattern.split('/').any(|part| part == "..")
        {
            return Err(format!(
                "files.list('{pattern}'): the glob must stay inside the target"
            ));
        }
        let glob = GlobBuilder::new(pattern.trim_start_matches("./"))
            .literal_separator(true)
            .build()
            .map_err(|e| format!("files.list('{pattern}'): {e}"))?
            .compile_matcher();
        let mut paths = BTreeSet::new();
        // Directories the glob names as written are walked anyway.
        let named: std::collections::HashSet<String> = pattern
            .split('/')
            .filter(|part| !part.contains(['*', '?', '[', ']', '{', '}']))
            .map(str::to_string)
            .collect();
        // The files `forEachFile` and `astGrep` would select: ignored
        // directories (`node_modules`, build output) can hold millions of
        // files, and walking them took minutes and gigabytes.
        let mut walk = ignore::WalkBuilder::new(&self.root);
        walk.standard_filters(false);
        if include_ignored {
            let named = named.clone();
            walk.filter_entry(move |entry| {
                let name = entry.file_name().to_string_lossy();
                name != ".git"
                    && !(entry.file_type().is_some_and(|kind| kind.is_dir())
                        && SKIPPED_DIRS.contains(&name.as_ref())
                        && !named.contains(name.as_ref()))
            });
        } else {
            walk.git_ignore(true)
                .git_global(true)
                .git_exclude(true)
                .require_git(false)
                .parents(true)
                .ignore(true)
                .filter_entry(|entry| entry.file_name() != ".git");
        }
        // The walked files by inode: git's index can name one of them
        // differently (on macOS git stores names precomposed, NFC, while the
        // disk keeps NFD, and the index can hold two paths that differ only
        // by case for one file), and that path is the same file.
        #[cfg(target_os = "macos")]
        let mut walked = std::collections::HashSet::new();
        for entry in walk.build() {
            let entry = entry.map_err(|e| e.to_string())?;
            if entry.file_type().is_some_and(|kind| kind.is_file()) {
                #[cfg(target_os = "macos")]
                if let Some(ino) = entry.ino() {
                    walked.insert(ino);
                }
                let full = entry.path();
                if let Ok(relative) = full.strip_prefix(&self.root) {
                    if glob.is_match(relative) && self.pending.presence(full) != Some(false) {
                        paths.insert(slash(relative));
                    }
                }
            }
        }
        // A committed file is part of the repository even when an ignore
        // rule (or, with `includeIgnored`, a skipped folder) matches it (a
        // tracked `.vscode/settings.json`), as for git. Not through a folder
        // replaced by a link since: `files.read` refuses that path.
        for full in tracked_files(&self.root) {
            let metadata = std::fs::symlink_metadata(&full);
            #[cfg(target_os = "macos")]
            if metadata.as_ref().is_ok_and(|meta| {
                use std::os::unix::fs::MetadataExt;
                walked.contains(&meta.ino())
            }) {
                continue;
            }
            let is_file = metadata.is_ok_and(|meta| meta.is_file()) && !self.through_link(&full);
            if let Ok(relative) = full.strip_prefix(&self.root) {
                if is_file && glob.is_match(relative) && self.pending.presence(&full) != Some(false)
                {
                    paths.insert(slash(relative));
                }
            }
        }
        // A file created in this step is listed as it will be once written.
        for full in self.pending.new_paths() {
            if let Ok(relative) = full.strip_prefix(&self.root) {
                if glob.is_match(relative) && !self.walk_skips(&full, include_ignored, &named) {
                    paths.insert(slash(relative));
                }
            }
        }
        Ok(paths.into_iter().collect())
    }

    /// Whether a folder between the target and `full` is a link.
    fn through_link(&self, full: &Path) -> bool {
        full.ancestors()
            .skip(1)
            .take_while(|dir| *dir != self.root && dir.starts_with(&self.root))
            .any(|dir| std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_symlink()))
    }

    /// Whether the walk in [`Self::list_with`] would leave out `full`, a
    /// file not on disk yet: in `.git`, in a skipped folder the glob doesn't
    /// name (with `include_ignored`), or matched by the walk's ignore files
    /// (without), the deepest rule deciding.
    fn walk_skips(
        &self,
        full: &Path,
        include_ignored: bool,
        named: &std::collections::HashSet<String>,
    ) -> bool {
        let Ok(relative) = full.strip_prefix(&self.root) else {
            return true;
        };
        let folders: Vec<String> = relative
            .parent()
            .into_iter()
            .flat_map(Path::components)
            .map(|part| part.as_os_str().to_string_lossy().into_owned())
            .collect();
        if folders.iter().any(|name| name == ".git") {
            return true;
        }
        if include_ignored {
            return folders
                .iter()
                .any(|name| SKIPPED_DIRS.contains(&name.as_str()) && !named.contains(name));
        }
        // The target's parents' ignore files count too, as in the walk.
        // `.git/info/exclude` can be at the worktree root, above a
        // subdirectory target, and git's global ignore file is somewhere
        // outside the target entirely; both are read by the walk.
        let mut dirs: Vec<PathBuf> = self.root.ancestors().map(Path::to_path_buf).collect();
        dirs.reverse();
        let mut dir = self.root.clone();
        for name in &folders {
            dir.push(name);
            dirs.push(dir.clone());
        }
        // One matcher per ignore source and directory, in the walk's
        // precedence order: `.ignore`, `.gitignore`, `.git/info/exclude`.
        // Built once, so matching the levels below reads no more files.
        let mut sources: [Vec<Option<ignore::gitignore::Gitignore>>; 3] =
            [Vec::new(), Vec::new(), Vec::new()];
        for dir in &dirs {
            for (index, name) in [".ignore", ".gitignore"].into_iter().enumerate() {
                let mut builder = ignore::gitignore::GitignoreBuilder::new(dir);
                let file = dir.join(name);
                if file.is_file() {
                    builder.add(file);
                }
                sources[index].push(builder.build().ok());
            }
            let mut builder = ignore::gitignore::GitignoreBuilder::new(dir);
            let exclude = dir.join(".git/info/exclude");
            if exclude.is_file() {
                builder.add(exclude);
            }
            sources[2].push(builder.build().ok());
        }
        // As the walk descends, match each folder below the target and then
        // the file itself: a rule from a folder that was pruned is never
        // read, and a whitelist only wins at its own level. Within each
        // source the deepest applicable rule decides; the sources are
        // consulted in order, then git's global ignore file. Parent rules
        // see paths relative to the target root, as the walk's absolute
        // parent matchers do, so they cannot prune the target itself.
        let (global, _) = ignore::gitignore::Gitignore::global();
        let mut levels: Vec<&Path> = full
            .ancestors()
            .take_while(|level| *level != self.root.as_path())
            .collect();
        levels.reverse();
        for (index, level) in levels.iter().enumerate() {
            let level = *level;
            let is_dir = index + 1 < levels.len();
            let parent = level.parent();
            let parent_path = self.root.join(level.file_name().unwrap_or_default());
            let mut whitelisted = false;
            'sources: for source in &sources {
                for (i, matcher) in source.iter().enumerate().rev() {
                    let Some(matcher) = matcher else { continue };
                    if !parent.is_some_and(|p| p.starts_with(&dirs[i])) {
                        continue;
                    }
                    let path = if dirs[i].starts_with(&self.root) {
                        level
                    } else {
                        &parent_path
                    };
                    let found = matcher.matched(path, is_dir);
                    if found.is_ignore() {
                        return true;
                    }
                    if found.is_whitelist() {
                        whitelisted = true;
                        break 'sources;
                    }
                }
            }
            if !whitelisted && global.matched(level, is_dir).is_ignore() {
                return true;
            }
        }
        false
    }

    fn kind(
        &self,
        full: &Path,
        check_pending_dirs: bool,
    ) -> std::result::Result<&'static str, String> {
        match self.pending.presence(full) {
            Some(true) => return Ok("file"),
            Some(false) => return Ok("missing"),
            None => {}
        }
        match std::fs::metadata(full) {
            Ok(meta) if meta.is_file() => return Ok("file"),
            Ok(meta) if meta.is_dir() => return Ok("directory"),
            Ok(_) => return Ok("other"),
            Err(e) if missing(&e) => {}
            Err(e) => return Err(format!("files: '{}': {e}", full.display())),
        }
        if check_pending_dirs
            && self
                .pending
                .new_paths()
                .iter()
                .any(|path| path.starts_with(full))
        {
            return Ok("directory");
        }
        Ok("missing")
    }

    fn dir_entries(&self, path: &str) -> std::result::Result<Vec<(String, &'static str)>, String> {
        let full = self.resolve(path)?;
        if self.kind(&full, true)? != "directory" {
            return Err(format!("readdir('{path}'): not a directory"));
        }
        let mut names = BTreeSet::new();
        match std::fs::read_dir(&full) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry.map_err(|e| e.to_string())?;
                    if !entry.file_type().map_err(|e| e.to_string())?.is_symlink() {
                        names.insert(entry.file_name().to_string_lossy().into_owned());
                    }
                }
            }
            Err(e) if missing(&e) => {}
            Err(e) => return Err(e.to_string()),
        }
        for path in self.pending.new_paths() {
            if let Some(Component::Normal(name)) = path
                .strip_prefix(&full)
                .ok()
                .and_then(|p| p.components().next())
            {
                names.insert(name.to_string_lossy().into_owned());
            }
        }
        let mut entries = Vec::new();
        for name in names {
            let kind = self.kind(&full.join(&name), true)?;
            if kind != "missing" {
                entries.push((name, kind));
            }
        }
        Ok(entries)
    }
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn missing(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

fn with_files<'js, T>(
    ctx: &Ctx<'js>,
    f: impl FnOnce(&TargetFiles) -> std::result::Result<T, String>,
) -> Result<T> {
    let files = ctx.userdata::<TargetFiles>().ok_or_else(|| {
        Exception::throw_message(
            ctx,
            "files is only available in a workflow callback or a JSSG transform",
        )
    })?;
    f(&files).map_err(|e| Exception::throw_message(ctx, &e))
}

fn read(ctx: Ctx<'_>, path: String) -> Result<String> {
    with_files(&ctx, |files| files.read(&path))
}

fn exists(ctx: Ctx<'_>, path: String) -> Result<bool> {
    with_files(&ctx, |files| files.exists(&path))
}

fn list<'js>(
    ctx: Ctx<'js>,
    glob: String,
    options: rquickjs::prelude::Opt<Object<'js>>,
) -> Result<Vec<String>> {
    let include_ignored = match options.0 {
        Some(options) => options
            .get::<_, Option<bool>>("includeIgnored")?
            .unwrap_or(false),
        None => false,
    };
    with_files(&ctx, |files| files.list_with(&glob, include_ignored))
}

/// `files.create`, deprecated in 2.1 for `commitChanges([createFile(...)])`.
fn create(ctx: Ctx<'_>, path: String, text: String) -> Result<()> {
    crate::sandbox::runtime_module::deprecated(&ctx, "files.create");
    with_files(&ctx, |files| files.create(&path, text))
}

/// What `files.create` does, for the 1.x `fs` shim, which is not deprecated.
fn create_file_now(ctx: Ctx<'_>, path: String, text: String) -> Result<()> {
    with_files(&ctx, |files| files.create(&path, text))
}

fn kind(ctx: Ctx<'_>, path: String) -> Result<&'static str> {
    with_files(&ctx, |files| files.kind(&files.resolve(&path)?, true))
}

fn directory(ctx: Ctx<'_>, path: String) -> Result<String> {
    with_files(&ctx, |files| {
        files
            .dir_entries(&path)
            .map(|entries| serde_json::json!(entries).to_string())
    })
}

fn write(ctx: Ctx<'_>, path: String, text: String) -> Result<()> {
    with_files(&ctx, |files| files.write(&path, text))
}

fn remove(ctx: Ctx<'_>, path: String) -> Result<()> {
    with_files(&ctx, |files| files.remove(&path))
}

fn mkdir(ctx: Ctx<'_>, path: String) -> Result<()> {
    // Legacy mkdir only validates the target boundary. If a later write is
    // recorded, its parent directories are created when the step commits.
    with_files(&ctx, |files| files.resolve(&path).map(|_| ()))
}

async fn defer() {
    tokio::task::yield_now().await;
}

/// A path argument of `createFile`, `moveFile` or `deleteFile`: a
/// non-empty string. `commitChanges()` checks it stays inside the target.
fn path_argument(ctx: &Ctx<'_>, call: &str, value: &rquickjs::Value<'_>) -> Result<String> {
    match value.as_string().map(|s| s.to_string()).transpose()? {
        Some(path) if !path.is_empty() => Ok(path),
        _ => Err(Exception::throw_type(
            ctx,
            &format!("{call} expects a non-empty path relative to the target"),
        )),
    }
}

/// A frozen `FileChange` for `commitChanges()`.
fn file_change<'js>(ctx: &Ctx<'js>, fields: &[(&str, String)]) -> Result<Object<'js>> {
    let change = Object::new(ctx.clone())?;
    for (name, value) in fields {
        change.set(*name, value.as_str())?;
    }
    let freeze: rquickjs::Function = ctx.eval("Object.freeze")?;
    freeze.call((change,))
}

/// `createFile(path, text)`: a new file, for `commitChanges()`.
fn create_file<'js>(
    ctx: Ctx<'js>,
    path: rquickjs::Value<'js>,
    text: rquickjs::Value<'js>,
) -> Result<Object<'js>> {
    let call = "createFile(path, text)";
    let path = path_argument(&ctx, call, &path)?;
    let Some(text) = text.as_string().map(|s| s.to_string()).transpose()? else {
        return Err(Exception::throw_type(&ctx, &format!("{call} expects text")));
    };
    file_change(
        &ctx,
        &[("op", "create".into()), ("path", path), ("text", text)],
    )
}

/// `moveFile(from, to)`: move a file, for `commitChanges()`.
fn move_file<'js>(
    ctx: Ctx<'js>,
    from: rquickjs::Value<'js>,
    to: rquickjs::Value<'js>,
) -> Result<Object<'js>> {
    let call = "moveFile(from, to)";
    let from = path_argument(&ctx, call, &from)?;
    let to = path_argument(&ctx, call, &to)?;
    file_change(&ctx, &[("op", "move".into()), ("from", from), ("to", to)])
}

/// `deleteFile(path)`: delete a file, for `commitChanges()`.
fn delete_file<'js>(ctx: Ctx<'js>, path: rquickjs::Value<'js>) -> Result<Object<'js>> {
    let path = path_argument(&ctx, "deleteFile(path)", &path)?;
    file_change(&ctx, &[("op", "delete".into()), ("path", path)])
}

/// `codemod/files`: `files` (reads of the target, and the deprecated
/// `files.create`), and the whole-file changes `commitChanges()` from
/// `codemod/workflow` takes: `createFile`, `moveFile` and `deleteFile`.
pub struct FilesModule;

impl ModuleDef for FilesModule {
    fn declare(declare: &Declarations) -> Result<()> {
        declare
            .declare("files")?
            .declare("createFile")?
            .declare("moveFile")?
            .declare("deleteFile")?;
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        let files = Object::new(ctx.clone())?;
        files.set("read", Func::from(read))?;
        files.set("exists", Func::from(exists))?;
        files.set("list", Func::from(list))?;
        // Deprecated: `commitChanges([createFile(path, text)])`. Still works.
        files.set("create", Func::from(create))?;
        let freeze: rquickjs::Function = ctx.eval("Object.freeze")?;
        let files: Object = freeze.call((files,))?;
        exports.export("files", files)?;
        let functions: [(&str, rquickjs::Function); 3] = [
            (
                "createFile",
                rquickjs::Function::new(ctx.clone(), create_file)?,
            ),
            ("moveFile", rquickjs::Function::new(ctx.clone(), move_file)?),
            (
                "deleteFile",
                rquickjs::Function::new(ctx.clone(), delete_file)?,
            ),
        ];
        for (name, function) in functions {
            exports.export(name, function.with_name(name)?)?;
        }
        Ok(())
    }
}

pub(super) struct CompatFsHost;

impl ModuleDef for CompatFsHost {
    fn declare(declare: &Declarations) -> Result<()> {
        declare
            .declare("kind")?
            .declare("directory")?
            .declare("mkdir")?
            .declare("write")?
            .declare("create")?
            .declare("remove")?
            .declare("defer")?;
        Ok(())
    }

    fn evaluate<'js>(_: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        exports
            .export("kind", Func::from(kind))?
            .export("directory", Func::from(directory))?
            .export("mkdir", Func::from(mkdir))?
            .export("write", Func::from(write))?
            .export("create", Func::from(create_file_now))?
            .export("remove", Func::from(remove))?
            .export("defer", Func::from(Async(defer)))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_are_visible_in_their_transaction_and_rolled_back_on_failure() {
        let target = tempfile::tempdir().unwrap();
        let pending = PendingFiles::default();
        let files = TargetFiles::new(target.path().to_path_buf(), pending.clone());
        let transaction = pending.begin();
        files.create("dir/new.txt", "text".to_string()).unwrap();
        assert!(files.exists("dir").unwrap());
        assert_eq!(files.read("dir/new.txt").unwrap(), "text");
        assert_eq!(files.list("**/*.txt").unwrap(), ["dir/new.txt"]);
        assert!(files.create("dir", String::new()).is_err());
        assert!(files.create("dir/new.txt", String::new()).is_err());
        transaction.finish(false);
        assert!(!files.exists("dir").unwrap());
        assert!(files.created().is_empty());
    }

    /// The 1.x fs shim's writes: new text for a file there, and deletes,
    /// both kept for the commit and gone with a failed transaction.
    #[test]
    fn writes_overwrite_and_removes_delete_in_their_transaction() {
        let target = tempfile::tempdir().unwrap();
        std::fs::write(target.path().join("a.txt"), "old").unwrap();
        let pending = PendingFiles::default();
        let files = TargetFiles::new(target.path().to_path_buf(), pending.clone());
        let transaction = pending.begin();
        files.write("a.txt", "new".to_string()).unwrap();
        assert_eq!(files.read("a.txt").unwrap(), "new");
        files.write("b.txt", "b".to_string()).unwrap();
        files.write("b.txt", "bb".to_string()).unwrap();
        assert_eq!(files.read("b.txt").unwrap(), "bb");
        files.remove("a.txt").unwrap();
        assert!(!files.exists("a.txt").unwrap());
        assert!(files.remove("a.txt").unwrap_err().starts_with("ENOENT"));
        assert!(files.list("*.txt").unwrap() == ["b.txt"]);
        files.write("a.txt", "again".to_string()).unwrap();
        assert_eq!(files.read("a.txt").unwrap(), "again");
        files.remove("a.txt").unwrap();
        assert_eq!(pending.deleted().len(), 1);
        assert!(files
            .write(".", String::new())
            .unwrap_err()
            .starts_with("EISDIR"));
        transaction.finish(false);
        assert_eq!(files.read("a.txt").unwrap(), "old");
        assert!(!files.exists("b.txt").unwrap());
        assert!(pending.deleted().is_empty());
        assert_eq!(
            std::fs::read_to_string(target.path().join("a.txt")).unwrap(),
            "old"
        );
    }

    #[test]
    fn list_leaves_out_ignored_files_as_for_each_file_does() {
        let target = tempfile::tempdir().unwrap();
        for path in [
            ".gitignore",
            ".github/CODEOWNERS",
            "src/a.ts",
            "node_modules/pkg/index.ts",
            "dist/a.ts",
            ".git/HEAD",
        ] {
            let file = target.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "x").unwrap();
        }
        std::fs::write(target.path().join(".gitignore"), "node_modules/\ndist/\n").unwrap();
        let files = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert_eq!(
            files.list("**/*").unwrap(),
            [".github/CODEOWNERS", ".gitignore", "src/a.ts"]
        );
    }

    #[test]
    fn list_keeps_committed_files_an_ignore_rule_matches() {
        let target = tempfile::tempdir().unwrap();
        for path in [".vscode/settings.json", ".vscode/local.json", "a.json"] {
            let file = target.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "{}").unwrap();
        }
        std::fs::write(target.path().join(".gitignore"), ".vscode/\n").unwrap();
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .arg("-C")
                .arg(target.path())
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        git(&["add", "-f", ".vscode/settings.json", "a.json"]);
        let files = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert_eq!(
            files.list("**/*.json").unwrap(),
            [".vscode/settings.json", "a.json"]
        );
    }

    #[test]
    fn include_ignored_finds_ignored_secrets_without_walking_dependencies() {
        let target = tempfile::tempdir().unwrap();
        for path in [
            ".env",
            "src/a.ts",
            "node_modules/pkg/.env",
            "dist/.env",
            ".git/config",
        ] {
            let file = target.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "x").unwrap();
        }
        std::fs::write(
            target.path().join(".gitignore"),
            ".env\nnode_modules/\ndist/\n",
        )
        .unwrap();
        let files = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert_eq!(files.list("**/.env").unwrap(), Vec::<String>::new());
        assert_eq!(files.list_with("**/.env", true).unwrap(), [".env"]);
        assert_eq!(
            files.list_with("node_modules/**/.env", true).unwrap(),
            ["node_modules/pkg/.env"]
        );
    }

    #[test]
    fn a_created_file_is_listed_as_it_will_be_once_written() {
        let target = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(target.path().join("src")).unwrap();
        std::fs::write(target.path().join(".gitignore"), "*.log\ngen/\n").unwrap();
        std::fs::write(target.path().join("src/.gitignore"), "!keep.log\n").unwrap();
        let pending = PendingFiles::default();
        let files = TargetFiles::new(target.path().to_path_buf(), pending.clone());
        let transaction = pending.begin();
        for path in [
            "src/a.ts",
            "src/debug.log",
            "src/keep.log",
            "gen/b.ts",
            "dist/c.ts",
            "node_modules/x/d.ts",
        ] {
            files.create(path, String::new()).unwrap();
        }
        let lists = |files: &TargetFiles| {
            (
                files.list("**/*").unwrap(),
                files.list_with("**/*", true).unwrap(),
                files.list_with("dist/*", true).unwrap(),
            )
        };
        let before = lists(&files);
        let has = |list: &[String], path: &str| list.iter().any(|p| p == path);
        assert!(has(&before.0, "src/a.ts") && has(&before.0, "src/keep.log"));
        assert!(!has(&before.0, "src/debug.log") && !has(&before.0, "gen/b.ts"));
        assert!(has(&before.1, "src/debug.log") && has(&before.1, "gen/b.ts"));
        assert!(!has(&before.1, "dist/c.ts") && !has(&before.1, "node_modules/x/d.ts"));
        assert_eq!(before.2, ["dist/c.ts"]);
        // The same once on disk.
        transaction.finish(true);
        for (path, _) in files.created() {
            let file = target.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let disk = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert_eq!(lists(&disk), before);
    }

    // macOS: git's index names a file NFC while the disk keeps its NFD name,
    // and can hold two paths that differ only by case for one file. Each
    // file is listed once, under its name on disk, as `forEachFile` visits it.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_tracked_file_the_index_names_differently_is_listed_once() {
        let target = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(target.path().join("src")).unwrap();
        let nfd = "src/cafe\u{301}.ts";
        std::fs::write(target.path().join(nfd), "x").unwrap();
        std::fs::write(target.path().join("src/Foo.ts"), "x").unwrap();
        let git = |args: &[&str]| {
            let output = std::process::Command::new("git")
                .arg("-C")
                .arg(target.path())
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?}");
            String::from_utf8(output.stdout).unwrap()
        };
        git(&["init", "-q"]);
        git(&["config", "core.precomposeunicode", "true"]);
        git(&["add", "-A"]);
        let blob = git(&["hash-object", "-w", "src/Foo.ts"]);
        let cacheinfo = format!("100644,{},src/foo.ts", blob.trim());
        git(&["update-index", "--add", "--cacheinfo", &cacheinfo]);
        assert!(
            git(&["-c", "core.quotepath=false", "ls-files"]).contains("src/caf\u{e9}.ts"),
            "git stores NFC"
        );
        let files = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert_eq!(files.list("src/*.ts").unwrap(), ["src/Foo.ts", nfd]);
    }

    #[cfg(unix)]
    #[test]
    fn a_tracked_folder_replaced_by_a_link_lists_nothing_through_it() {
        let target = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(target.path().join("lib")).unwrap();
        std::fs::write(target.path().join("lib/a.ts"), "x").unwrap();
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .arg("-C")
                .arg(target.path())
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        git(&["add", "lib/a.ts"]);
        std::fs::remove_dir_all(target.path().join("lib")).unwrap();
        std::fs::write(outside.path().join("a.ts"), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), target.path().join("lib")).unwrap();
        let files = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert!(files.list("**/*.ts").unwrap().is_empty());
        assert!(files.read("lib/a.ts").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn files_does_not_follow_symlinks() {
        let target = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.txt"), "outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), target.path().join("link")).unwrap();
        let files = TargetFiles::new(target.path().to_path_buf(), PendingFiles::default());
        assert!(files
            .read("link/secret.txt")
            .unwrap_err()
            .contains("inside the target"));
        assert!(files
            .exists("link/secret.txt")
            .unwrap_err()
            .contains("inside the target"));
        assert!(files
            .create("link/new.txt", String::new())
            .unwrap_err()
            .contains("inside the target"));
        assert!(files.list("**/*.txt").unwrap().is_empty());
        assert!(files
            .list("../*.txt")
            .unwrap_err()
            .contains("inside the target"));
    }

    /// Run one ignored test in a child process with an isolated HOME: git's
    /// global ignore config is process-global, so it can't be set in a test
    /// that shares the test binary with other tests.
    #[cfg(unix)]
    fn isolated_home_child(test: &str, home: &Path, target: &Path, ignored: &str) {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--ignored", test])
            .env("HOME", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("CODEMOD_TEST_TARGET", target)
            .env("CODEMOD_TEST_IGNORED", ignored)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{test}:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// A pending file must be listed as it will be once written: any ignore
    /// source the disk walk reads has to decide its fate too.
    #[cfg(unix)]
    fn pending_and_disk_lists_match() {
        let ignored = std::env::var("CODEMOD_TEST_IGNORED").unwrap();
        let ignored = ignored.as_str();
        let target = PathBuf::from(std::env::var_os("CODEMOD_TEST_TARGET").unwrap());
        std::fs::write(target.join("keep.ts"), "x").unwrap();
        let pending = PendingFiles::default();
        let files = TargetFiles::new(target.clone(), pending.clone());
        let transaction = pending.begin();
        files.create(ignored, String::new()).unwrap();
        let before = files.list("**/*").unwrap();
        transaction.finish(true);
        for (path, _) in files.created() {
            let file = target.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let disk = TargetFiles::new(target, PendingFiles::default());
        let after = disk.list("**/*").unwrap();
        assert!(
            !after.iter().any(|path| path == ignored),
            "the disk walk must leave out {ignored}, got {after:?}"
        );
        assert_eq!(before, after, "pending and disk lists differ for {ignored}");
    }

    /// `.git/info/exclude` in the worktree root, with a target below it.
    #[cfg(unix)]
    #[test]
    fn a_created_file_honors_repo_excludes_from_the_worktree_root() {
        let home = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let status = std::process::Command::new("git")
                .arg("-C")
                .arg(repo.path())
                .args(args)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        };
        git(&["init", "-q"]);
        std::fs::write(repo.path().join(".git/info/exclude"), "*.codemod-exclude\n").unwrap();
        let target = repo.path().join("sub");
        std::fs::create_dir_all(&target).unwrap();
        isolated_home_child(
            "sandbox::engine::target_files::tests::repo_exclude_child",
            home.path(),
            &target,
            "ignored.codemod-exclude",
        );
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "run by a_created_file_honors_repo_excludes_from_the_worktree_root"]
    fn repo_exclude_child() {
        pending_and_disk_lists_match();
    }

    /// Git's global ignore file, both at its default XDG path and through
    /// `core.excludesFile` in an isolated HOME's `.gitconfig`.
    #[cfg(unix)]
    #[test]
    fn a_created_file_honors_global_git_ignores() {
        let target = tempfile::tempdir().unwrap();
        let default_home = tempfile::tempdir().unwrap();
        let config = default_home.path().join(".config/git");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("ignore"), "*.codemod-global\nignored-dir/\n").unwrap();
        isolated_home_child(
            "sandbox::engine::target_files::tests::global_ignore_child",
            default_home.path(),
            target.path(),
            "ignored.codemod-global",
        );
        // A rule for a folder leaves out a pending file below it too.
        isolated_home_child(
            "sandbox::engine::target_files::tests::global_ignore_child",
            default_home.path(),
            target.path(),
            "ignored-dir/a.ts",
        );

        let config_home = tempfile::tempdir().unwrap();
        let custom = config_home.path().join("custom-ignore");
        std::fs::write(&custom, "*.codemod-custom\n").unwrap();
        std::fs::write(
            config_home.path().join(".gitconfig"),
            format!("[core]\n\texcludesFile = {}\n", custom.display()),
        )
        .unwrap();
        isolated_home_child(
            "sandbox::engine::target_files::tests::global_ignore_child",
            config_home.path(),
            target.path(),
            "ignored.codemod-custom",
        );
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "run by a_created_file_honors_global_git_ignores"]
    fn global_ignore_child() {
        pending_and_disk_lists_match();
    }

    /// The isolated-HOME child for the three pruned-directory parity cases.
    #[cfg(unix)]
    fn isolated_home_case(home: &Path, target: &Path, case: &str) {
        let test = "sandbox::engine::target_files::tests::parity_cases_child";
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--ignored", test])
            .env("HOME", home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("CODEMOD_TEST_TARGET", target)
            .env("CODEMOD_TEST_CASE", case)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{case}:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// A pending list must equal the disk walk's list once the files exist.
    #[cfg(unix)]
    fn parity_child(paths: &[&str]) {
        let target = PathBuf::from(std::env::var_os("CODEMOD_TEST_TARGET").unwrap());
        let pending = PendingFiles::default();
        let files = TargetFiles::new(target.clone(), pending.clone());
        let transaction = pending.begin();
        for path in paths {
            files.create(path, String::new()).unwrap();
        }
        let before = files.list("**/*").unwrap();
        transaction.finish(true);
        for (path, _) in files.created() {
            let file = target.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let disk = TargetFiles::new(target, PendingFiles::default());
        let after = disk.list("**/*").unwrap();
        assert_eq!(before, after, "pending and disk lists differ");
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "run by the pruned-directory parity tests"]
    fn parity_cases_child() {
        match std::env::var("CODEMOD_TEST_CASE").unwrap().as_str() {
            "global-pruned-dir" | "exclude-pruned-dir" => {
                parity_child(&["ignored-dir/keep.ts", "normal.txt"])
            }
            "outer-ignore" => parity_child(&["src/keep.ts", "normal.txt"]),
            "above-target" => parity_child(&["keep.ts", "a/b.ts"]),
            case => panic!("unknown case {case}"),
        }
    }

    /// A global rule for a folder prunes it; a whitelist inside it is never
    /// read by the walk, so it can't re-include a pending file there.
    #[cfg(unix)]
    #[test]
    fn a_whitelist_in_a_globally_pruned_dir_does_not_reinclude() {
        let home = tempfile::tempdir().unwrap();
        let config = home.path().join(".config/git");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("ignore"), "ignored-dir/\n").unwrap();
        let repo = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(repo.path().join("ignored-dir")).unwrap();
        std::fs::write(repo.path().join(".gitignore"), "!ignored-dir/keep.ts\n").unwrap();
        std::fs::write(repo.path().join("ignored-dir/.gitignore"), "!keep.ts\n").unwrap();
        isolated_home_case(home.path(), repo.path(), "global-pruned-dir");
    }

    /// The same with a worktree-root exclude above a subdirectory target.
    #[cfg(unix)]
    #[test]
    fn a_whitelist_in_an_exclude_pruned_dir_does_not_reinclude() {
        let home = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(repo.path())
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::write(repo.path().join(".git/info/exclude"), "ignored-dir/\n").unwrap();
        let target = repo.path().join("sub");
        std::fs::create_dir_all(target.join("ignored-dir")).unwrap();
        std::fs::write(target.join(".gitignore"), "!ignored-dir/keep.ts\n").unwrap();
        std::fs::write(target.join("ignored-dir/.gitignore"), "!keep.ts\n").unwrap();
        isolated_home_case(home.path(), &target, "exclude-pruned-dir");
    }

    /// `.ignore` has priority over `.gitignore` across depths, as in the
    /// walk's `matched_ignore`: an outer ignore beats a deeper whitelist.
    #[cfg(unix)]
    #[test]
    fn an_outer_ignore_beats_a_deeper_gitignore_whitelist() {
        let home = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        std::fs::write(repo.path().join(".ignore"), "*.ts\n").unwrap();
        std::fs::create_dir_all(repo.path().join("src")).unwrap();
        std::fs::write(repo.path().join("src/.gitignore"), "!keep.ts\n").unwrap();
        isolated_home_case(home.path(), repo.path(), "outer-ignore");
    }

    /// A parent rule naming the target folder must not prune the target
    /// itself: the walk never matches the root entry.
    #[cfg(unix)]
    #[test]
    fn a_parent_rule_naming_the_target_does_not_prune_it() {
        let home = tempfile::tempdir().unwrap();
        let repo = tempfile::tempdir().unwrap();
        std::fs::write(repo.path().join(".gitignore"), "sub/\n").unwrap();
        let target = repo.path().join("sub");
        std::fs::create_dir_all(&target).unwrap();
        isolated_home_case(home.path(), &target, "above-target");
    }

    /// The walk's precedence between ignore files, repo excludes and global
    /// ignores, `includeIgnored` and the sorted order all survive the fix.
    #[cfg(unix)]
    #[test]
    fn a_created_file_keeps_the_walks_ignore_precedence() {
        let home = tempfile::tempdir().unwrap();
        let config = home.path().join(".config/git");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(config.join("ignore"), "*.codemod-global\n").unwrap();
        let repo = tempfile::tempdir().unwrap();
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(repo.path())
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::write(
            repo.path().join(".git/info/exclude"),
            "*.codemod-exclude\n!keep.codemod-global\n",
        )
        .unwrap();
        std::fs::write(
            repo.path().join(".gitignore"),
            "!keep.codemod-exclude\ndist/\n",
        )
        .unwrap();
        std::fs::create_dir_all(repo.path().join("src")).unwrap();
        std::fs::write(
            repo.path().join("src/.gitignore"),
            "!keep-src.codemod-global\n",
        )
        .unwrap();
        isolated_home_child(
            "sandbox::engine::target_files::tests::precedence_child",
            home.path(),
            repo.path(),
            "",
        );
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "run by a_created_file_keeps_the_walks_ignore_precedence"]
    fn precedence_child() {
        let target = PathBuf::from(std::env::var_os("CODEMOD_TEST_TARGET").unwrap());
        let pending = PendingFiles::default();
        let files = TargetFiles::new(target.clone(), pending.clone());
        let transaction = pending.begin();
        for path in [
            "ignored.codemod-global",
            "keep.codemod-global",
            "ignored.codemod-exclude",
            "keep.codemod-exclude",
            "src/ignored.codemod-global",
            "src/keep-src.codemod-global",
            "dist/c.ts",
            "normal.ts",
        ] {
            files.create(path, String::new()).unwrap();
        }
        let lists = |files: &TargetFiles| {
            (
                files.list("**/*").unwrap(),
                files.list_with("**/*", true).unwrap(),
                files.list_with("dist/*", true).unwrap(),
            )
        };
        let before = lists(&files);
        transaction.finish(true);
        for (path, _) in files.created() {
            let file = target.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let disk = TargetFiles::new(target, PendingFiles::default());
        assert_eq!(lists(&disk), before);
        let (default, all, named) = &before;
        for path in [
            "keep.codemod-exclude",
            "keep.codemod-global",
            "src/keep-src.codemod-global",
        ] {
            assert!(default.contains(&path.to_string()), "{path} whitelist lost");
        }
        for path in [
            "ignored.codemod-global",
            "ignored.codemod-exclude",
            "src/ignored.codemod-global",
            "dist/c.ts",
        ] {
            assert!(!default.contains(&path.to_string()), "{path} not ignored");
        }
        assert!(default.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(all.contains(&"ignored.codemod-global".to_string()));
        assert!(!all.contains(&"dist/c.ts".to_string()));
        assert_eq!(named, &["dist/c.ts"]);
    }
}
