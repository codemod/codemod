//! Python semantic analysis using Ruff's ty_ide.
//!
//! This module provides semantic analysis capabilities by delegating
//! to Ruff's ty_ide crate, which provides battle-tested goto-definition
//! and find-references functionality.

use crate::db::{create_db_with_files, package_roots_on_disk, PythonSemanticDb};
use crate::error::{PySemanticError, PySemanticResult};
use crate::ty::SnapshotSystem;
use language_core::{
    ByteRange, DefinitionKind, DefinitionOptions, DefinitionResult, FileReferences, FileSnapshot,
    ReferencesResult, SymbolKind, SymbolLocation,
};
use parking_lot::{Mutex, RwLock};
use rayon::prelude::*;
use ruff_db::files::File;
use ruff_db::parsed::parsed_module;
use ruff_db::source::source_text;
use ruff_db::system::SystemPathBuf;
use ruff_python_ast::visitor::{walk_stmt, Visitor};
use ruff_python_ast::Stmt;
use ruff_text_size::{Ranged, TextRange, TextSize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use ty_ide::{goto_definition, goto_references, NavigationTarget};

/// Convert ruff's TextRange to our ByteRange.
fn text_range_to_byte_range(range: ruff_text_size::TextRange) -> ByteRange {
    ByteRange::new(range.start().to_u32(), range.end().to_u32())
}

/// The definitions ty finds at `offset`, in an order that does not depend
/// on the database. ty sorts them by `File`, a salsa id handed out in the
/// order files are first touched, so on a step's shared database the order
/// depends on which questions ran first, on which thread: a constructor call
/// is both its class and the `__init__` it inherits from another file, and
/// either could come first. The target spelled like the name asked about
/// comes first (the class, as ty orders them within one file), then by path
/// and position.
fn definition_targets(
    db: &PythonSemanticDb,
    file: File,
    offset: TextSize,
) -> Option<Vec<NavigationTarget>> {
    let found = goto_definition(db, file, offset)?;
    let asked_text = source_text(db, file);
    let asked = asked_text
        .as_str()
        .get(found.range.range().start().to_usize()..found.range.range().end().to_usize());
    let mut keyed: Vec<_> = found
        .value
        .into_iter()
        .map(|target| {
            let text = source_text(db, target.file());
            let focus = target.focus_range();
            let named = asked.is_some()
                && text
                    .as_str()
                    .get(focus.start().to_usize()..focus.end().to_usize())
                    == asked;
            let path = target.file().path(db).as_str().to_string();
            ((!named, path, focus.start()), target)
        })
        .collect();
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    Some(keyed.into_iter().map(|(_, target)| target).collect())
}

/// References grouped by file, files in path order (a map's order would
/// vary between runs).
fn by_file(
    db: &PythonSemanticDb,
    found: impl IntoIterator<Item = (File, TextRange)>,
) -> ReferencesResult {
    let mut files: Vec<(PathBuf, Vec<SymbolLocation>)> = Vec::new();
    let mut index: HashMap<PathBuf, usize> = HashMap::new();
    for (ref_file, ref_range) in found {
        let ref_path = PathBuf::from(ref_file.path(db).as_str());
        let ref_range = text_range_to_byte_range(ref_range);
        let name = source_text(db, ref_file)
            .as_str()
            .get(ref_range.start as usize..ref_range.end as usize)
            .unwrap_or("")
            .to_string();
        let location = SymbolLocation::new(ref_path.clone(), ref_range, SymbolKind::Unknown, name);
        match index.get(&ref_path) {
            Some(&at) => files[at].1.push(location),
            None => {
                index.insert(ref_path.clone(), files.len());
                files.push((ref_path, vec![location]));
            }
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut result = ReferencesResult::new();
    for (file_path, locations) in files {
        let file_content = db
            .get_file(&file_path)
            .map(|f| source_text(db, f).to_string())
            .unwrap_or_default();
        result
            .files
            .push(FileReferences::new(file_path, file_content, locations));
    }
    result
}

/// File-scope analyzer using ty_ide.
///
/// This analyzer creates a fresh Salsa database for each operation,
/// which ensures thread safety at the cost of some performance.
/// For most use cases, this trade-off is acceptable.
#[derive(Debug, Default)]
pub struct FileScopeAnalyzer {
    // No state - database is created per-operation with just the target file
}

impl FileScopeAnalyzer {
    /// Create a new file-scope analyzer.
    pub fn new() -> Self {
        Self {}
    }

    /// Clear the cache (no-op since we don't cache).
    pub fn clear_cache(&self) {
        // No-op: database is created per-operation
    }

    /// Process a file (no-op since we don't cache in file scope mode).
    pub fn process_file(&self, _path: &Path, _content: &str) -> PySemanticResult<()> {
        // No-op: database is created per-operation with just the target file
        Ok(())
    }

    /// Get definition for a symbol at the given range.
    pub fn get_definition(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
        _options: DefinitionOptions,
    ) -> PySemanticResult<Option<DefinitionResult>> {
        let workspace_root = path.parent().unwrap_or(path);

        // create file contents map with just this file
        let mut file_contents = HashMap::new();
        file_contents.insert(path.to_path_buf(), content.to_string());

        let db = create_db_with_files(workspace_root, &file_contents)
            .map_err(|e| PySemanticError::Other(e.to_string()))?;

        let file = db
            .get_file(path)
            .ok_or_else(|| PySemanticError::FileNotCached {
                path: path.to_path_buf(),
            })?;

        let offset = TextSize::from(range.start);
        let result = goto_definition(&db, file, offset);

        if let Some(ranged_targets) = result {
            if let Some(target) = ranged_targets.value.into_iter().next() {
                let target_path = target.file().path(&db);
                let target_content = source_text(&db, target.file()).to_string();
                let focus_range = text_range_to_byte_range(target.focus_range());

                let name = target_content
                    .get(focus_range.start as usize..focus_range.end as usize)
                    .unwrap_or("")
                    .to_string();

                let location = SymbolLocation::new(
                    PathBuf::from(target_path.as_str()),
                    focus_range,
                    SymbolKind::Unknown, // ty_ide doesn't provide kind in NavigationTarget
                    name,
                );

                let kind = if target_path.as_str() == path.to_string_lossy().as_ref() {
                    DefinitionKind::Local
                } else {
                    DefinitionKind::External
                };

                return Ok(Some(DefinitionResult::new(location, target_content, kind)));
            }
        }

        Ok(None)
    }

    /// Find all references to a symbol at the given range.
    pub fn find_references(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
    ) -> PySemanticResult<ReferencesResult> {
        let workspace_root = path.parent().unwrap_or(path);

        // create file contents map with just this file
        let mut file_contents = HashMap::new();
        file_contents.insert(path.to_path_buf(), content.to_string());

        let db = create_db_with_files(workspace_root, &file_contents)
            .map_err(|e| PySemanticError::Other(e.to_string()))?;

        let file = db
            .get_file(path)
            .ok_or_else(|| PySemanticError::FileNotCached {
                path: path.to_path_buf(),
            })?;

        let offset = TextSize::from(range.start);
        let refs = goto_references(&db, file, offset, true); // include declaration

        Ok(match refs {
            Some(list) => by_file(&db, list.iter().map(|r| (r.file(), r.range()))),
            None => ReferencesResult::new(),
        })
    }

    /// Get cache stats (always empty since we don't cache).
    pub fn cache(&self) -> CacheStats {
        CacheStats { len: 0 }
    }
}

/// Workspace-scope analyzer using ty_ide.
///
/// One ty database per step, built on the first question and shared by every
/// later one (clones share its caches), so a references query reads and
/// indexes each file once per step instead of once per query. On a real file
/// system it holds every Python file under the workspace root, read through
/// the step's snapshot, so a file the run did not tell the provider about
/// (the file a step is running on, say) is still searched. On a virtual file
/// system it holds the files the run told the provider about.
pub struct WorkspaceScopeAnalyzer {
    workspace_root: PathBuf,
    /// The texts the run told the analyzer about, or a query passed in.
    file_contents: RwLock<HashMap<PathBuf, String>>,
    /// The step's file texts, on a real file system.
    snapshot: Option<Arc<FileSnapshot>>,
    /// Built on first use; dropped when a text it may have read changes,
    /// with the ty answers kept for it.
    db: Mutex<Option<(Box<PythonSemanticDb>, Arc<TyMemo>)>>,
}

/// ty's answers on one database, kept as long as it is: what ty says
/// depends only on the database, which is never changed (a text change
/// drops it and builds another). A references query follows import
/// aliases (see [`references_through_aliases`]), and a hot aliased name
/// (`_` for `gettext_lazy`) asks at the alias in each of hundreds of files
/// that import it, each a search of every file; the provider asks again
/// from the declaration, and the next query about the name again.
#[derive(Default)]
struct TyMemo {
    references: RwLock<HashMap<(File, TextSize), Option<TyReferences>>>,
    aliases: RwLock<HashMap<File, ImportAliasPairs>>,
}

/// ty's references at one place: each one's file and range.
type TyReferences = Arc<[(File, TextRange)]>;

/// A file's `from m import x as y`: (`x`, `y`) each.
type ImportAliasPairs = Arc<[(TextRange, TextRange)]>;

impl TyMemo {
    /// ty's references at `offset` in `file` (the declaration included).
    fn references(
        &self,
        db: &PythonSemanticDb,
        file: File,
        offset: TextSize,
    ) -> Option<TyReferences> {
        if let Some(found) = self.references.read().get(&(file, offset)) {
            return found.clone();
        }
        let found = ty_references(db, file, offset);
        self.references
            .write()
            .entry((file, offset))
            .or_insert(found)
            .clone()
    }

    /// Asks ty about each of `asks` not known yet, on the rayon pool, so
    /// a walk that then asks them one by one finds them kept. The answers
    /// are the ones asking one by one gives: each depends only on the
    /// database.
    fn prefetch(&self, db: &PythonSemanticDb, asks: Vec<(File, TextSize)>) {
        let asks: Vec<(File, TextSize)> = {
            let known = self.references.read();
            let mut seen = HashSet::new();
            asks.into_iter()
                .filter(|ask| !known.contains_key(ask) && seen.insert(*ask))
                .collect()
        };
        if asks.len() < 2 {
            return;
        }
        // A database handle is not shared between threads: each takes a
        // clone (sharing its caches).
        let shared = Mutex::new(db.clone());
        let found: Vec<_> = asks
            .into_par_iter()
            .map_init(
                || shared.lock().clone(),
                |db, (file, offset)| ((file, offset), ty_references(db, file, offset)),
            )
            .collect();
        let mut known = self.references.write();
        for (ask, answer) in found {
            known.entry(ask).or_insert(answer);
        }
    }

    /// Each `from m import x as y` in `file` ([`import_aliases`]).
    fn aliases(&self, db: &PythonSemanticDb, file: File) -> ImportAliasPairs {
        if let Some(found) = self.aliases.read().get(&file) {
            return Arc::clone(found);
        }
        let found: ImportAliasPairs = import_aliases(db, file).into();
        Arc::clone(self.aliases.write().entry(file).or_insert(found))
    }
}

/// ty's references at `offset` in `file`, the declaration included.
fn ty_references(db: &PythonSemanticDb, file: File, offset: TextSize) -> Option<TyReferences> {
    goto_references(db, file, offset, true).map(|list| {
        list.into_iter()
            .map(|target| (target.file(), target.range()))
            .collect()
    })
}

impl WorkspaceScopeAnalyzer {
    /// An analyzer over the files the run tells it about.
    pub fn new(workspace_root: PathBuf) -> Self {
        Self {
            workspace_root,
            file_contents: RwLock::new(HashMap::new()),
            snapshot: None,
            db: Mutex::new(None),
        }
    }

    /// An analyzer over the workspace on disk, read through `snapshot`.
    pub fn over_snapshot(workspace_root: PathBuf, snapshot: Arc<FileSnapshot>) -> Self {
        Self {
            snapshot: Some(snapshot),
            ..Self::new(workspace_root)
        }
    }

    /// Get the workspace root.
    #[allow(dead_code)]
    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    /// Clear the cache.
    pub fn clear(&self) {
        self.file_contents.write().clear();
        *self.db.lock() = None;
    }

    /// Process a file (store content for cross-file analysis).
    pub fn process_file(&self, path: &Path, content: &str) -> PySemanticResult<()> {
        // Canonicalize the path to handle symlinks (e.g., /var -> /private/var on macOS)
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        self.see(canonical, content);
        Ok(())
    }

    /// Record `content` as `path`'s text; a database that may have read
    /// another text for it is dropped.
    fn see(&self, path: PathBuf, content: &str) {
        let changed = {
            let mut contents = self.file_contents.write();
            if contents.get(&path).is_some_and(|known| known == content) {
                false
            } else {
                contents.insert(path.clone(), content.to_string());
                true
            }
        };
        if let Some(snapshot) = &self.snapshot {
            snapshot.pin(&path, content);
        }
        if changed {
            *self.db.lock() = None;
        }
    }

    /// The step's database, with `path` at `content` (the text the question
    /// is about).
    fn db_for(
        &self,
        path: &Path,
        content: &str,
    ) -> PySemanticResult<(PythonSemanticDb, Arc<TyMemo>)> {
        let current = match &self.snapshot {
            Some(snapshot) => snapshot
                .get_or_read(path, || std::fs::read_to_string(path))
                .ok()
                .is_some_and(|text| &*text == content),
            None => self
                .file_contents
                .read()
                .get(path)
                .is_some_and(|known| known == content),
        };
        if !current {
            self.see(path.to_path_buf(), content);
        }
        let mut slot = self.db.lock();
        if let Some((db, memo)) = slot.as_ref() {
            return Ok(((**db).clone(), Arc::clone(memo)));
        }
        let db = match &self.snapshot {
            Some(snapshot) => {
                let root =
                    SystemPathBuf::from_path_buf(self.workspace_root.clone()).map_err(|path| {
                        PySemanticError::Other(format!("not a UTF-8 path: {}", path.display()))
                    })?;
                let system = SnapshotSystem::new(&root, Arc::clone(snapshot));
                let roots = package_roots_on_disk(&self.workspace_root);
                PythonSemanticDb::over(&root, Arc::new(system), &roots)
            }
            None => create_db_with_files(&self.workspace_root, &self.file_contents.read()),
        }
        .map_err(|e| PySemanticError::Other(e.to_string()))?;
        let memo = Arc::new(TyMemo::default());
        *slot = Some((Box::new(db.clone()), Arc::clone(&memo)));
        Ok((db, memo))
    }

    /// Get definition for a symbol at the given range.
    pub fn get_definition(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
        _options: DefinitionOptions,
    ) -> PySemanticResult<Option<DefinitionResult>> {
        // Canonicalize the path to handle symlinks (e.g., /var -> /private/var on macOS)
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());

        // add current file to contents
        let (db, _) = self.db_for(&canonical, content)?;

        let file = db
            .get_file(&canonical)
            .ok_or_else(|| PySemanticError::FileNotCached {
                path: canonical.clone(),
            })?;

        let offset = TextSize::from(range.start);
        let result = definition_targets(&db, file, offset);

        if let Some(targets) = result {
            if let Some(target) = targets.into_iter().next() {
                let target_path = target.file().path(&db);
                let target_content = source_text(&db, target.file()).to_string();
                let focus_range = text_range_to_byte_range(target.focus_range());

                let name = target_content
                    .get(focus_range.start as usize..focus_range.end as usize)
                    .unwrap_or("")
                    .to_string();

                let location = SymbolLocation::new(
                    PathBuf::from(target_path.as_str()),
                    focus_range,
                    SymbolKind::Unknown,
                    name,
                );

                let kind = if target_path.as_str() == path.to_string_lossy().as_ref() {
                    DefinitionKind::Local
                } else {
                    DefinitionKind::External
                };

                return Ok(Some(DefinitionResult::new(location, target_content, kind)));
            }
        }

        Ok(None)
    }

    /// Find all references to a symbol at the given range.
    pub fn find_references(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
    ) -> PySemanticResult<ReferencesResult> {
        // Canonicalize the path to handle symlinks (e.g., /var -> /private/var on macOS)
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());

        let (db, memo) = self.db_for(&canonical, content)?;

        let file = db
            .get_file(&canonical)
            .ok_or_else(|| PySemanticError::FileNotCached {
                path: canonical.clone(),
            })?;

        let offset = TextSize::from(range.start);
        // ty matches uses against the first of its definitions there, in an
        // order that depends on the database (see [definition_targets]).
        // When they are in several files and the one asked about is in this
        // file (`Local(…)` with an `__init__` inherited from elsewhere), ask
        // at that declaration instead, which has just the one. One in
        // another file is not asked at: a name imported here is its import
        // to ty, not that declaration.
        let at = definition_targets(&db, file, offset)
            .filter(|targets| targets.iter().any(|t| t.file() != targets[0].file()))
            .and_then(|targets| targets.into_iter().next())
            .filter(|first| first.file() == file)
            .map_or(offset, |first| first.focus_range().start());
        let refs = references_through_aliases(&db, &memo, file, at);

        Ok(match refs {
            Some(list) => by_file(&db, list),
            None => ReferencesResult::new(),
        })
    }

    /// Get cache stats.
    pub fn cache(&self) -> CacheStats {
        CacheStats {
            len: self.file_contents.read().len(),
        }
    }
}

impl std::fmt::Debug for WorkspaceScopeAnalyzer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorkspaceScopeAnalyzer")
            .field("workspace_root", &self.workspace_root)
            .field("file_count", &self.file_contents.read().len())
            .finish()
    }
}

/// References of the name at `offset`, followed through import aliases:
/// `from m import x as y` binds `y` to `x`, so the uses of `y` are uses of
/// `x`'s definition, and a use of `y` reaches `x`'s other references. ty's
/// own references stop at the alias, in both directions.
fn references_through_aliases(
    db: &PythonSemanticDb,
    memo: &TyMemo,
    file: File,
    offset: TextSize,
) -> Option<Vec<(File, TextRange)>> {
    // Enough for chains of re-imports under new names; a real program has few.
    const MAX_QUERIES: usize = 64;
    let parallel = rayon::current_num_threads() > 1;
    let mut asked: HashSet<(File, TextSize)> = HashSet::new();
    let mut queue = vec![(file, offset)];
    let mut seen: HashSet<(File, TextRange)> = HashSet::new();
    let mut found = Vec::new();
    let mut any = false;
    while let Some((at_file, at)) = queue.pop() {
        if asked.len() >= MAX_QUERIES || !asked.insert((at_file, at)) {
            continue;
        }
        if parallel && !queue.is_empty() {
            // The questions this walk may ask next, asked together (only
            // as many as it may still ask): ty searches every file for
            // each.
            let budget = MAX_QUERIES - asked.len();
            let next: Vec<(File, TextSize)> = std::iter::once((at_file, at))
                .chain(
                    queue
                        .iter()
                        .rev()
                        .filter(|ask| !asked.contains(*ask))
                        .copied(),
                )
                .take(budget + 1)
                .collect();
            memo.prefetch(db, next);
        }
        let Some(list) = memo.references(db, at_file, at) else {
            continue;
        };
        any = true;
        for &(ref_file, ref_range) in list.iter() {
            if !seen.insert((ref_file, ref_range)) {
                continue;
            }
            found.push((ref_file, ref_range));
            let pairs = memo.aliases(db, ref_file);
            for &(name, asname) in pairs.iter() {
                if name == ref_range {
                    queue.push((ref_file, asname.start()));
                } else if asname == ref_range {
                    // ty answers `x` in `x as y` with `y`'s uses: ask at
                    // the definition `x` names instead.
                    let defs = goto_definition(db, ref_file, name.start());
                    for def in defs.into_iter().flat_map(|d| d.value) {
                        queue.push((def.file(), def.focus_range().start()));
                    }
                }
            }
        }
    }
    any.then_some(found)
}

/// Each `from m import x as y` in `file`, anywhere in it: (`x`, `y`).
fn import_aliases(db: &PythonSemanticDb, file: File) -> Vec<(TextRange, TextRange)> {
    struct Aliases(Vec<(TextRange, TextRange)>);
    impl<'a> Visitor<'a> for Aliases {
        fn visit_stmt(&mut self, stmt: &'a Stmt) {
            if let Stmt::ImportFrom(import) = stmt {
                for alias in &import.names {
                    if let Some(asname) = &alias.asname {
                        if asname.id != alias.name.id {
                            self.0.push((alias.name.range(), asname.range()));
                        }
                    }
                }
            }
            walk_stmt(self, stmt);
        }
    }
    let parsed = parsed_module(db, file).load(db);
    let mut found = Aliases(Vec::new());
    found.visit_body(&parsed.syntax().body);
    found.0
}

/// Cache statistics.
pub struct CacheStats {
    len: usize,
}

impl CacheStats {
    pub fn len(&self) -> usize {
        self.len
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[allow(dead_code)]
    pub fn contains(&self, _path: &Path) -> bool {
        self.len > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_file_scope_analyzer_process_file() {
        let analyzer = FileScopeAnalyzer::new();
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("test.py");

        let content = r#"
x = 1
y = x + 2
"#;
        fs::write(&file_path, content).unwrap();

        let result = analyzer.process_file(&file_path, content);
        assert!(result.is_ok());
    }

    #[test]
    fn test_workspace_scope_analyzer_new() {
        let dir = TempDir::new().unwrap();
        let analyzer = WorkspaceScopeAnalyzer::new(dir.path().to_path_buf());
        assert_eq!(analyzer.workspace_root(), dir.path());
    }
}
