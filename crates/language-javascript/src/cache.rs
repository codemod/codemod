//! Symbol cache for incremental indexing.

use language_core::{ByteRange, SymbolKind};
use parking_lot::RwLock;
use std::sync::OnceLock;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// The export name TypeScript gives `export = x`: what
/// `import x = require("m")` binds, and what a default import binds when the
/// module has no default export.
pub const EXPORT_EQUALS: &str = "export=";

/// Information about a symbol defined in a file.
#[derive(Debug, Clone)]
pub struct Symbol {
    /// The name of the symbol
    pub name: String,
    /// The kind of symbol
    pub kind: SymbolKind,
    /// Byte range in the source file
    pub range: ByteRange,
    /// Unique symbol ID (from oxc)
    pub symbol_id: u32,
}

/// Information about an imported symbol.
#[derive(Debug, Clone)]
pub struct ImportedSymbol {
    /// Local name (how it's used in this file)
    pub local_name: String,
    /// Original name from the module
    pub imported_name: Option<String>,
    /// Module specifier (e.g., "./utils" or "react")
    pub module_specifier: String,
    /// Byte range of the import statement
    pub range: ByteRange,
    /// Whether this is a default import
    pub is_default: bool,
    /// Whether this is a namespace import (import * as X)
    #[allow(dead_code)]
    pub is_namespace: bool,
}

/// Information about an exported symbol.
#[derive(Debug, Clone)]
pub struct ExportedSymbol {
    /// Name of the export
    pub name: String,
    /// Local symbol ID that this export refers to
    pub local_symbol_id: Option<u32>,
    /// Byte range of the export
    pub range: ByteRange,
    /// Whether this is the default export
    pub is_default: bool,
    /// Whether this is a re-export (export { x } from './other')
    pub re_export_from: Option<String>,
    /// Name of the binding this export refers to: the local binding for
    /// `export { a as b }`, or the name in the source module for
    /// `export { a as b } from './other'`. `None` for `export *` and
    /// declaration exports.
    pub local_name: Option<String>,
    /// Byte range of the export specifier (`a as b`), when the export
    /// comes from an `export { … }` clause.
    pub specifier_range: Option<ByteRange>,
    /// Byte range of the local name inside the specifier (`a` in `a as b`).
    pub local_range: Option<ByteRange>,
}

/// Information about a reference to a symbol.
#[derive(Debug, Clone)]
pub struct SymbolReference {
    /// The symbol ID being referenced
    pub symbol_id: u32,
    /// Byte range of the reference
    pub range: ByteRange,
}

/// Cached symbols for a single file.
#[derive(Debug, Clone, Default)]
pub struct FileSymbols {
    /// All symbols defined in this file
    pub symbols: Vec<Symbol>,
    /// All imports in this file
    pub imports: Vec<ImportedSymbol>,
    /// Names destructured from a dynamic import
    /// (`const { a } = await import("./m")`), as named imports. Kept apart
    /// from `imports`, which only holds import declarations.
    pub dynamic_imports: Vec<ImportedSymbol>,
    /// All exports from this file
    pub exports: Vec<ExportedSymbol>,
    /// All references in this file
    pub references: Vec<SymbolReference>,
    /// See [`FileSymbols::export_name_at`].
    pub(crate) export_names: OnceLock<HashMap<ByteRange, Option<String>>>,
    /// Executable function range -> canonical OXC binding, when the
    /// function's syntax name is not the binding used by package exports.
    pub(crate) entry_function_bindings: HashMap<ByteRange, u32>,
    /// Source content hash (for invalidation)
    pub content_hash: u64,
    /// Lookups by range and id, built on first use (see [`Lookups`]).
    pub(crate) lookups: LazyLookups,
}

/// Indexes over a file's symbols and references, so a query on a large file
/// (a bundle with 100k references) does not scan all of them. Each answers
/// exactly what the scan it replaces did.
#[derive(Debug)]
pub(crate) struct Lookups {
    references: SpanIndex,
    symbols: SpanIndex,
    /// Symbol id to the position of the first symbol with it.
    symbol_ids: HashMap<u32, usize>,
}

/// [`Lookups`], built the first time a query needs them. A clone starts
/// empty, as the clone may be changed.
#[derive(Debug, Default)]
pub(crate) struct LazyLookups(std::sync::OnceLock<Lookups>);

impl Clone for LazyLookups {
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// Ranges sorted by start, to find the ones containing a range without
/// visiting the others.
#[derive(Debug)]
struct SpanIndex {
    /// (start, end, position in the original list), sorted by start.
    spans: Vec<(u32, u32, usize)>,
    /// The largest end among `spans[..=i]`.
    max_end: Vec<u32>,
}

impl SpanIndex {
    fn new(ranges: impl Iterator<Item = ByteRange>) -> Self {
        let mut spans: Vec<(u32, u32, usize)> = ranges
            .enumerate()
            .map(|(at, range)| (range.start, range.end, at))
            .collect();
        spans.sort_unstable();
        let mut max_end = Vec::with_capacity(spans.len());
        let mut largest = 0;
        for &(_, end, _) in &spans {
            largest = largest.max(end);
            max_end.push(largest);
        }
        Self { spans, max_end }
    }

    /// Positions (in the original list) of the ranges containing `range`,
    /// in no particular order.
    fn containing(&self, range: ByteRange) -> impl Iterator<Item = usize> + '_ {
        let below = self
            .spans
            .partition_point(|&(start, _, _)| start <= range.start);
        (0..below)
            .rev()
            .take_while(move |&i| self.max_end[i] >= range.end)
            .filter(move |&i| self.spans[i].1 >= range.end)
            .map(move |i| self.spans[i].2)
    }
}

impl FileSymbols {
    fn lookups(&self) -> &Lookups {
        self.lookups.0.get_or_init(|| {
            let mut symbol_ids = HashMap::with_capacity(self.symbols.len());
            for (at, symbol) in self.symbols.iter().enumerate() {
                symbol_ids.entry(symbol.symbol_id).or_insert(at);
            }
            Lookups {
                references: SpanIndex::new(self.references.iter().map(|r| r.range)),
                symbols: SpanIndex::new(self.symbols.iter().map(|s| s.range)),
                symbol_ids,
            }
        })
    }

    /// The first reference (in `references` order) whose range contains
    /// `range`.
    pub fn reference_containing(&self, range: ByteRange) -> Option<&SymbolReference> {
        let first = self.lookups().references.containing(range).min()?;
        Some(&self.references[first])
    }
}

impl FileSymbols {
    /// Create empty file symbols.
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }

    /// The name the declaration at `range` is exported under from this file
    /// (`"default"` for the default export), or None when it is not exported.
    /// Re-exports of other modules are not counted.
    pub fn export_name_at(&self, range: ByteRange) -> Option<String> {
        // Built on the first call: the first symbol at each range, named by
        // the first export of it.
        let names = self.export_names.get_or_init(|| {
            let mut exported = HashMap::new();
            for export in self.exports.iter().filter(|e| e.re_export_from.is_none()) {
                if let Some(id) = export.local_symbol_id {
                    exported.entry(id).or_insert(export);
                }
            }
            let mut names = HashMap::new();
            for symbol in &self.symbols {
                names.entry(symbol.range).or_insert_with(|| {
                    exported.get(&symbol.symbol_id).map(|export| {
                        if export.is_default {
                            "default".to_string()
                        } else {
                            export.name.clone()
                        }
                    })
                });
            }
            names
        });
        names.get(&range).cloned().flatten()
    }

    /// Find a symbol by its byte range.
    pub fn find_symbol_at(&self, range: ByteRange) -> Option<&Symbol> {
        // The tightest symbol that contains or matches the range; the first
        // one listed among equally tight ones.
        let at = self
            .lookups()
            .symbols
            .containing(range)
            .min_by_key(|&at| (self.symbols[at].range.len(), at))?;
        Some(&self.symbols[at])
    }

    /// Find a symbol by its ID.
    pub fn find_symbol_by_id(&self, symbol_id: u32) -> Option<&Symbol> {
        Some(&self.symbols[*self.lookups().symbol_ids.get(&symbol_id)?])
    }

    /// Find an import at the given byte range.
    pub fn find_import_at(&self, range: ByteRange) -> Option<&ImportedSymbol> {
        self.imports.iter().find(|i| i.range.overlaps(&range))
    }

    /// Find all references to a symbol.
    pub fn find_references_to(&self, symbol_id: u32) -> Vec<&SymbolReference> {
        self.references
            .iter()
            .filter(|r| r.symbol_id == symbol_id)
            .collect()
    }

    /// Find an export by name.
    pub fn find_export_by_name(&self, name: &str) -> Option<&ExportedSymbol> {
        self.exports.iter().find(|e| e.name == name)
    }

    /// Find a re-export specifier (`export { a as b } from './x'`) whose
    /// specifier span contains the given range.
    pub fn find_reexport_specifier_at(&self, range: ByteRange) -> Option<&ExportedSymbol> {
        self.exports.iter().find(|e| {
            e.re_export_from.is_some()
                && e.specifier_range
                    .is_some_and(|r| r.start <= range.start && r.end >= range.end)
        })
    }

    /// Get the default export.
    pub fn get_default_export(&self) -> Option<&ExportedSymbol> {
        self.exports.iter().find(|e| e.is_default)
    }
}

/// Cached entry containing both symbols and source content.
#[derive(Debug, Clone)]
struct CacheEntry {
    symbols: Arc<FileSymbols>,
    content: Arc<str>,
}

/// A file's symbols and text, shared.
pub(crate) type SharedEntry = (Arc<FileSymbols>, Arc<str>);

/// Thread-safe symbol cache for multiple files.
#[derive(Debug, Default)]
pub struct SymbolCache {
    /// Map from file path to cached symbols and content
    files: RwLock<HashMap<PathBuf, CacheEntry>>,
    /// Which cached files import or re-export which export names, kept up
    /// to date with `files` (written under its lock).
    postings: RwLock<NamePostings>,
    /// Bumped whenever a file is added, replaced or removed.
    generation: AtomicU64,
}

/// The import name of an import: `default` for a default import, else the
/// name imported (the local name when it is not renamed).
pub(crate) fn import_export_name(import: &ImportedSymbol) -> &str {
    if import.is_default {
        "default"
    } else {
        import
            .imported_name
            .as_deref()
            .unwrap_or(&import.local_name)
    }
}

/// What one file adds to [`NamePostings`].
struct FileKeys {
    /// Export names it imports (not as a namespace, statically or from a
    /// dynamic import) or re-exports from another module.
    names: Vec<String>,
    /// It imports a module as a namespace: any member may be used.
    namespace: bool,
    /// (name in the source module, name exported): its `export { a as b }
    /// from` and its exports of imported bindings.
    edges: Vec<(String, String)>,
}

impl FileKeys {
    fn of(symbols: &FileSymbols) -> Self {
        let mut names = Vec::new();
        let mut namespace = false;
        for import in symbols.imports.iter().chain(&symbols.dynamic_imports) {
            if import.is_namespace {
                namespace = true;
            } else {
                names.push(import_export_name(import).to_string());
            }
        }
        let mut edges = Vec::new();
        for export in &symbols.exports {
            if export.name == "*" {
                continue;
            }
            if export.re_export_from.is_some() {
                if let Some(local) = &export.local_name {
                    names.push(local.clone());
                    edges.push((local.clone(), export.name.clone()));
                }
                continue;
            }
            // `import { a } …; export { a as b }`: `b` forwards `a`.
            let Some(symbol) = export
                .local_symbol_id
                .and_then(|id| symbols.find_symbol_by_id(id))
            else {
                continue;
            };
            let import = symbols.imports.iter().find(|i| {
                i.local_name == symbol.name
                    && i.range.start <= symbol.range.start
                    && i.range.end >= symbol.range.end
            });
            if let Some(import) = import.filter(|i| !i.is_namespace) {
                edges.push((import_export_name(import).to_string(), export.name.clone()));
            }
        }
        names.sort();
        names.dedup();
        FileKeys {
            names,
            namespace,
            edges,
        }
    }
}

/// Reverse postings over the cached files: by export name, the files whose
/// imports or re-exports name it, and the names exports forward under
/// another name. Used to narrow which files can reach an exported symbol
/// before resolving their imports (see [`SymbolCache::reference_candidates`]).
#[derive(Debug, Default)]
struct NamePostings {
    names: HashMap<String, HashSet<Arc<Path>>>,
    namespace: HashSet<Arc<Path>>,
    /// Name in a source module -> names it is exported under, with how many
    /// exports say so.
    edges: HashMap<String, HashMap<String, u32>>,
}

impl NamePostings {
    fn add(&mut self, path: &Path, symbols: &FileSymbols) {
        let keys = FileKeys::of(symbols);
        let path: Arc<Path> = Arc::from(path);
        for name in keys.names {
            self.names
                .entry(name)
                .or_default()
                .insert(Arc::clone(&path));
        }
        if keys.namespace {
            self.namespace.insert(path);
        }
        for (from, to) in keys.edges {
            *self.edges.entry(from).or_default().entry(to).or_default() += 1;
        }
    }

    fn remove(&mut self, path: &Path, symbols: &FileSymbols) {
        let keys = FileKeys::of(symbols);
        for name in keys.names {
            if let Some(files) = self.names.get_mut(&name) {
                files.remove(path);
                if files.is_empty() {
                    self.names.remove(&name);
                }
            }
        }
        if keys.namespace {
            self.namespace.remove(path);
        }
        for (from, to) in keys.edges {
            if let Some(targets) = self.edges.get_mut(&from) {
                if let Some(count) = targets.get_mut(&to) {
                    *count -= 1;
                    if *count == 0 {
                        targets.remove(&to);
                    }
                }
                if targets.is_empty() {
                    self.edges.remove(&from);
                }
            }
        }
    }
}

impl SymbolCache {
    /// Create a new empty cache.
    pub fn new() -> Self {
        Self::default()
    }

    /// Get cached symbols and content for a file.
    pub fn get(&self, path: &Path) -> Option<(Arc<FileSymbols>, Arc<str>)> {
        self.files
            .read()
            .get(path)
            .map(|e| (Arc::clone(&e.symbols), Arc::clone(&e.content)))
    }

    /// Content hash of a cached file, without cloning its symbols.
    /// [`FileSymbols::export_name_at`] for a cached file, without cloning it.
    pub fn export_name_at(&self, path: &Path, range: ByteRange) -> Option<String> {
        self.files.read().get(path)?.symbols.export_name_at(range)
    }

    pub(crate) fn entry_function_binding(
        &self,
        path: &Path,
        function: ByteRange,
    ) -> Option<(ByteRange, String)> {
        let files = self.files.read();
        let symbols = &files.get(path)?.symbols;
        let binding =
            symbols.find_symbol_by_id(*symbols.entry_function_bindings.get(&function)?)?;
        Some((binding.range, binding.name.clone()))
    }

    pub fn content_hash(&self, path: &Path) -> Option<u64> {
        self.files.read().get(path).map(|e| e.symbols.content_hash)
    }

    /// Content of a cached file.
    pub fn content(&self, path: &Path) -> Option<Arc<str>> {
        self.files.read().get(path).map(|e| Arc::clone(&e.content))
    }

    pub fn content_matches(&self, path: &Path, candidate: &str) -> bool {
        self.files
            .read()
            .get(path)
            .map(|e| same_text(&e.content, candidate) || &*e.content == candidate)
            .unwrap_or(false)
    }

    /// Keep `content` as the cached copy of `path` when it has the same
    /// text, so later [`Self::content_matches`] calls with it compare a
    /// pointer instead of the whole file.
    pub fn adopt(&self, path: &Path, content: &Arc<str>) {
        let matches = match self.files.read().get(path) {
            Some(entry) => {
                if Arc::ptr_eq(&entry.content, content) {
                    return;
                }
                *entry.content == **content
            }
            None => return,
        };
        if matches {
            if let Some(entry) = self.files.write().get_mut(path) {
                if *entry.content == **content {
                    entry.content = Arc::clone(content);
                }
            }
        }
    }

    /// Check if a file is in the cache.
    pub fn contains(&self, path: &Path) -> bool {
        self.files.read().contains_key(path)
    }

    /// Insert or update cached symbols and content for a file.
    pub fn insert(&self, path: PathBuf, symbols: FileSymbols, content: String) {
        self.insert_shared(path, Arc::new(symbols), content.into());
    }

    /// The generation of the cache: it changes whenever a file is added,
    /// replaced or removed.
    pub(crate) fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    /// The cached files that may import or re-export a symbol exported under
    /// `names` (the names its own module exports it as): files whose imports
    /// or re-exports name one of them, or a name an export forwards one of
    /// them under (`export { a as b }`, followed until no new name comes),
    /// and every file with a namespace import. A superset only for the files
    /// cached now: compare [`Self::generation`] before and after using it.
    pub(crate) fn reference_candidates(&self, names: &[String]) -> HashSet<PathBuf> {
        let postings = self.postings.read();
        let mut reached: HashSet<String> = names.iter().cloned().collect();
        let mut queue: Vec<String> = names.to_vec();
        while let Some(name) = queue.pop() {
            let mut next: Vec<String> = postings
                .edges
                .get(&name)
                .into_iter()
                .flat_map(|targets| targets.keys().cloned())
                .collect();
            // A default import binds `export =` when there is no default.
            if name == EXPORT_EQUALS {
                next.push("default".to_string());
            }
            for name in next {
                if reached.insert(name.clone()) {
                    queue.push(name);
                }
            }
        }
        let mut files: HashSet<PathBuf> = postings
            .namespace
            .iter()
            .map(|path| path.to_path_buf())
            .collect();
        for name in &reached {
            if let Some(found) = postings.names.get(name) {
                files.extend(found.iter().map(|path| path.to_path_buf()));
            }
        }
        files
    }

    /// Insert symbols and content already shared elsewhere (a file an
    /// earlier provider parsed).
    pub(crate) fn insert_shared(
        &self,
        path: PathBuf,
        symbols: Arc<FileSymbols>,
        content: Arc<str>,
    ) {
        let mut files = self.files.write();
        let mut postings = self.postings.write();
        let added = Arc::clone(&symbols);
        if let Some(old) = files.insert(path.clone(), CacheEntry { symbols, content }) {
            postings.remove(&path, &old.symbols);
        }
        postings.add(&path, &added);
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    /// Take every entry out of the cache.
    pub(crate) fn drain(&self) -> Vec<(PathBuf, SharedEntry)> {
        let mut files = self.files.write();
        *self.postings.write() = NamePostings::default();
        self.generation.fetch_add(1, Ordering::SeqCst);
        std::mem::take(&mut *files)
            .into_iter()
            .map(|(path, entry)| (path, (entry.symbols, entry.content)))
            .collect()
    }

    /// Remove a file from the cache.
    #[allow(dead_code)]
    pub fn remove(&self, path: &Path) -> Option<(Arc<FileSymbols>, Arc<str>)> {
        let mut files = self.files.write();
        let removed = files.remove(path)?;
        self.postings.write().remove(path, &removed.symbols);
        self.generation.fetch_add(1, Ordering::SeqCst);
        Some((removed.symbols, removed.content))
    }

    /// Clear the entire cache.
    pub fn clear(&self) {
        let mut files = self.files.write();
        files.clear();
        *self.postings.write() = NamePostings::default();
        self.generation.fetch_add(1, Ordering::SeqCst);
    }

    /// Get the number of cached files.
    pub fn len(&self) -> usize {
        self.files.read().len()
    }

    /// Check if the cache is empty.
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.files.read().is_empty()
    }

    /// Get all cached file paths.
    pub fn files(&self) -> Vec<PathBuf> {
        self.files.read().keys().cloned().collect()
    }
}

/// Simple hash function for content (for cache invalidation).
/// Whether `candidate` is the very text `text` holds (same bytes in memory).
/// `text` keeps them alive, so no other text can be at that address.
pub(crate) fn same_text(text: &Arc<str>, candidate: &str) -> bool {
    std::ptr::eq(text.as_ptr(), candidate.as_ptr()) && text.len() == candidate.len()
}

pub fn hash_content(content: &str) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_cache_basic() {
        let cache = SymbolCache::new();
        let path = PathBuf::from("test.ts");

        assert!(!cache.contains(&path));
        assert!(cache.get(&path).is_none());

        let symbols = FileSymbols {
            symbols: vec![Symbol {
                name: "foo".to_string(),
                kind: SymbolKind::Function,
                range: ByteRange::new(0, 10),
                symbol_id: 1,
            }],
            ..Default::default()
        };

        cache.insert(path.clone(), symbols, "function foo() {}".to_string());

        assert!(cache.contains(&path));
        let (retrieved, content) = cache.get(&path).unwrap();
        assert_eq!(retrieved.symbols.len(), 1);
        assert_eq!(retrieved.symbols[0].name, "foo");
        assert_eq!(&*content, "function foo() {}");
    }

    #[test]
    fn test_file_symbols_find_at() {
        let symbols = FileSymbols {
            symbols: vec![
                Symbol {
                    name: "outer".to_string(),
                    kind: SymbolKind::Function,
                    range: ByteRange::new(0, 100),
                    symbol_id: 1,
                },
                Symbol {
                    name: "inner".to_string(),
                    kind: SymbolKind::Variable,
                    range: ByteRange::new(20, 40),
                    symbol_id: 2,
                },
            ],
            ..Default::default()
        };

        // Should find the tightest match
        let found = symbols.find_symbol_at(ByteRange::new(25, 30));
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "inner");

        // Should find outer when range is outside inner
        let found = symbols.find_symbol_at(ByteRange::new(50, 60));
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "outer");
    }

    #[test]
    fn test_hash_content() {
        let content1 = "function foo() {}";
        let content2 = "function bar() {}";
        let content1_copy = "function foo() {}";

        let hash1 = hash_content(content1);
        let hash2 = hash_content(content2);
        let hash1_copy = hash_content(content1_copy);

        assert_ne!(hash1, hash2);
        assert_eq!(hash1, hash1_copy);
    }

    /// The indexes answer exactly what the scans they replace did, overlaps,
    /// duplicate ranges, empty ranges and ties included.
    #[test]
    fn lookups_match_linear_scans() {
        let mut symbols = FileSymbols::default();
        let mut seed = 7u32;
        let mut next = move |below: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 8) % below
        };
        for id in 0..400 {
            let start = next(2_000);
            let range = ByteRange::new(start, start + next(40));
            symbols.symbols.push(Symbol {
                name: format!("s{id}"),
                kind: SymbolKind::Variable,
                range,
                // Some ids repeat: the first symbol with one wins.
                symbol_id: next(300),
            });
            let start = next(2_000);
            symbols.references.push(SymbolReference {
                symbol_id: next(300),
                range: ByteRange::new(start, start + next(25)),
            });
        }
        for _ in 0..3_000 {
            let start = next(2_100);
            let range = ByteRange::new(start, start + next(6));
            let scan_ref = symbols
                .references
                .iter()
                .find(|r| r.range.start <= range.start && r.range.end >= range.end);
            assert_eq!(
                symbols.reference_containing(range).map(|r| r as *const _),
                scan_ref.map(|r| r as *const _),
                "{range:?}"
            );
            let scan_symbol = symbols
                .symbols
                .iter()
                .filter(|s| s.range.start <= range.start && s.range.end >= range.end)
                .min_by_key(|s| s.range.len());
            assert_eq!(
                symbols.find_symbol_at(range).map(|s| s as *const _),
                scan_symbol.map(|s| s as *const _),
                "{range:?}"
            );
            let id = next(320);
            let scan_id = symbols.symbols.iter().find(|s| s.symbol_id == id);
            assert_eq!(
                symbols.find_symbol_by_id(id).map(|s| s as *const _),
                scan_id.map(|s| s as *const _)
            );
        }
    }
}
