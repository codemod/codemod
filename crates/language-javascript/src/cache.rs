//! Symbol cache for incremental indexing.

use language_core::{ByteRange, SymbolKind};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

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
    /// `references` positions sorted by start, and the longest reference's
    /// length, so a lookup by range reads a few neighbours instead of every
    /// reference in the file. Built on the first lookup.
    pub(crate) references_by_start: OnceLock<(Vec<u32>, u32)>,
    /// See [`FileSymbols::export_name_at`].
    pub(crate) export_names: OnceLock<HashMap<ByteRange, Option<String>>>,
    /// Executable function range -> canonical OXC binding, when the
    /// function's syntax name is not the binding used by package exports.
    pub(crate) entry_function_bindings: HashMap<ByteRange, u32>,
    /// Source content hash (for invalidation)
    pub content_hash: u64,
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
        // Find the tightest symbol that contains or matches the range
        self.symbols
            .iter()
            .filter(|s| s.range.start <= range.start && s.range.end >= range.end)
            .min_by_key(|s| s.range.len())
    }

    /// Find a symbol by its ID.
    pub fn find_symbol_by_id(&self, symbol_id: u32) -> Option<&Symbol> {
        // Symbols are pushed in ID order, so the ID is usually the position.
        self.symbols
            .get(symbol_id as usize)
            .filter(|s| s.symbol_id == symbol_id)
            .or_else(|| self.symbols.iter().find(|s| s.symbol_id == symbol_id))
    }

    /// The first reference, in `references` order, whose range contains `range`.
    pub fn find_reference_at(&self, range: ByteRange) -> Option<&SymbolReference> {
        let (by_start, longest) = self.references_by_start.get_or_init(|| {
            let mut by_start: Vec<u32> = (0..self.references.len() as u32).collect();
            by_start.sort_by_key(|&i| self.references[i as usize].range.start);
            let longest = self.references.iter().map(|r| r.range.len()).max();
            (by_start, longest.unwrap_or(0))
        });
        let start_of = |i: &u32| self.references[*i as usize].range.start;
        // A reference that contains `range` starts no earlier than
        // `range.end - longest` and no later than `range.start`.
        let from = by_start.partition_point(|i| start_of(i) < range.end.saturating_sub(*longest));
        let to = by_start.partition_point(|i| start_of(i) <= range.start);
        by_start
            .get(from..to)?
            .iter()
            .filter(|&&i| self.references[i as usize].range.end >= range.end)
            .min()
            .map(|&i| &self.references[i as usize])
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

/// A file's text as a caller holds it. Shared text is kept as it is, so
/// later queries that hand in the same text are recognized by address.
pub trait Text {
    fn as_str(&self) -> &str;
    fn shared(&self) -> Arc<str>;
    /// The shared text itself, when this already is one.
    fn as_shared(&self) -> Option<&Arc<str>> {
        None
    }
}

impl Text for str {
    fn as_str(&self) -> &str {
        self
    }
    fn shared(&self) -> Arc<str> {
        self.into()
    }
}

impl Text for String {
    fn as_str(&self) -> &str {
        self
    }
    fn shared(&self) -> Arc<str> {
        self.as_str().into()
    }
}

impl Text for Arc<str> {
    fn as_str(&self) -> &str {
        self
    }
    fn shared(&self) -> Arc<str> {
        Arc::clone(self)
    }
    fn as_shared(&self) -> Option<&Arc<str>> {
        Some(self)
    }
}

/// Thread-safe symbol cache for multiple files.
#[derive(Debug, Default)]
pub struct SymbolCache {
    /// Map from file path to cached symbols and content
    files: RwLock<HashMap<PathBuf, CacheEntry>>,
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

    /// Whether the cached text is `candidate`. The cache keeps the caller's
    /// shared text ([`Text::shared`]), so a repeat query hands in the same
    /// buffer and needs no byte comparison. Text indexed from another copy
    /// is compared once, then the cache keeps the caller's copy.
    pub fn content_matches(&self, path: &Path, candidate: &(impl Text + ?Sized)) -> bool {
        let candidate_text = candidate.as_str();
        let compared = match self.files.read().get(path) {
            None => return false,
            Some(e) if std::ptr::eq(e.content.as_ptr(), candidate_text.as_ptr())
                && e.content.len() == candidate_text.len() =>
            {
                return true
            }
            Some(e) if &*e.content != candidate_text => return false,
            Some(e) => Arc::clone(&e.content),
        };
        if let Some(shared) = candidate.as_shared() {
            if let Some(e) = self.files.write().get_mut(path) {
                if Arc::ptr_eq(&e.content, &compared) {
                    e.content = Arc::clone(shared);
                }
            }
        }
        true
    }

    /// Check if a file is in the cache.
    pub fn contains(&self, path: &Path) -> bool {
        self.files.read().contains_key(path)
    }

    /// Insert or update cached symbols and content for a file.
    pub fn insert(&self, path: PathBuf, symbols: FileSymbols, content: impl Into<Arc<str>>) {
        self.files.write().insert(
            path,
            CacheEntry {
                symbols: Arc::new(symbols),
                content: content.into(),
            },
        );
    }

    /// Remove a file from the cache.
    #[allow(dead_code)]
    pub fn remove(&self, path: &Path) -> Option<(Arc<FileSymbols>, Arc<str>)> {
        self.files
            .write()
            .remove(path)
            .map(|e| (e.symbols, e.content))
    }

    /// Clear the entire cache.
    pub fn clear(&self) {
        self.files.write().clear();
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
    fn a_reference_lookup_by_range_matches_a_scan_of_every_reference() {
        // Out of order, nested and repeated ranges.
        let ranges = [(30, 34), (0, 3), (10, 25), (12, 15), (12, 15), (40, 41), (5, 9)];
        let symbols = FileSymbols {
            references: ranges
                .iter()
                .enumerate()
                .map(|(i, &(start, end))| SymbolReference {
                    symbol_id: i as u32,
                    range: ByteRange::new(start, end),
                })
                .collect(),
            ..Default::default()
        };
        for start in 0..45 {
            for end in start..45 {
                let range = ByteRange::new(start, end);
                let scan = symbols
                    .references
                    .iter()
                    .find(|r| r.range.start <= range.start && r.range.end >= range.end);
                assert_eq!(
                    symbols.find_reference_at(range).map(|r| r.symbol_id),
                    scan.map(|r| r.symbol_id),
                    "{range:?}"
                );
            }
        }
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
}
