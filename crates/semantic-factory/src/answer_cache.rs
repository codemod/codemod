//! Perf research prototype: semantic answers kept on disk between runs.
//!
//! Switched on by `CODEMOD_SEMANTIC_CACHE_DIR=<dir>`. A provider's answers
//! are saved under a fingerprint of everything they can depend on: the
//! engine binary, the provider's settings and language, and every file under
//! the workspace root (path and content hash; size and modification time
//! under `node_modules/` and `target/`). A run whose fingerprint matches a
//! saved one answers from the file; any difference starts cold. Within a
//! run, the cache steps aside for good once a file's text differs from what
//! was fingerprinted (an edit, or a dry run's overlay), so an answer is never
//! served for text it was not computed on.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use language_core::{
    ByteRange, CallGraphOptions, CallGraphResult, DefinitionOptions, DefinitionResult, EntryPoint,
    EntryPointRule, FlowOptions, FlowResult, FunctionEntryPoints, Import, ImportersResult,
    MutationOptions, MutationsResult, ProviderMode, ReferencesResult, SemanticProvider,
    SemanticResult, SpecifierOptions,
};
use serde::{de::DeserializeOwned, Serialize};

type Key = [u8; 16];

/// Wraps `inner` when the switch is on and the scope has a root on disk.
pub(crate) fn wrap(
    inner: Arc<dyn SemanticProvider>,
    root: &Path,
    language_family: usize,
    settings: String,
) -> Arc<dyn SemanticProvider> {
    let Some(dir) = std::env::var_os("CODEMOD_SEMANTIC_CACHE_DIR") else {
        return inner;
    };
    Arc::new(CachedProvider {
        inner,
        store: Store {
            dir: PathBuf::from(dir),
            root: root.to_path_buf(),
            family: language_family,
            settings,
            state: OnceLock::new(),
            fresh: Mutex::default(),
            texts: Mutex::default(),
            off: AtomicBool::new(false),
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
        },
    })
}

struct Loaded {
    /// Hex fingerprint of the inputs; names the file.
    fingerprint: String,
    /// Content hash of each file under the root, by absolute path.
    hashes: HashMap<PathBuf, [u8; 32]>,
    saved: HashMap<Key, Vec<u8>>,
}

struct Store {
    dir: PathBuf,
    root: PathBuf,
    family: usize,
    settings: String,
    state: OnceLock<Option<Loaded>>,
    fresh: Mutex<HashMap<Key, Vec<u8>>>,
    texts: Mutex<HashMap<PathBuf, Arc<str>>>,
    /// Set once a file's text differs from the fingerprint's.
    off: AtomicBool,
    hits: AtomicU64,
    misses: AtomicU64,
}

impl Store {
    fn loaded(&self) -> Option<&Loaded> {
        if self.off.load(Ordering::Relaxed) {
            return None;
        }
        self.state
            .get_or_init(|| {
                let started = std::time::Instant::now();
                let (fingerprint, hashes) = fingerprint(&self.root, self.family, &self.settings)?;
                let saved = read_entries(&self.file_for(&fingerprint)).unwrap_or_default();
                if std::env::var_os("CODEMOD_SEMANTIC_CACHE_LOG").is_some() {
                    eprintln!(
                        "[answer-cache] family {} fingerprint {} ({} files) in {:?}, {} saved answers",
                        self.family,
                        &fingerprint[..12],
                        hashes.len(),
                        started.elapsed(),
                        saved.len()
                    );
                }
                Some(Loaded {
                    fingerprint,
                    hashes,
                    saved,
                })
            })
            .as_ref()
    }

    fn file_for(&self, fingerprint: &str) -> PathBuf {
        self.dir
            .join(hex(&blake3::hash(self.root.as_os_str().as_encoded_bytes()).as_bytes()[..8]))
            .join(format!("{}-{fingerprint}.bin", self.prefix()))
    }

    /// Names the provider (language and settings); one saved file each.
    fn prefix(&self) -> String {
        format!(
            "{}-{}",
            self.family,
            hex(&blake3::hash(self.settings.as_bytes()).as_bytes()[..4])
        )
    }

    fn answer<T: Serialize + DeserializeOwned>(
        &self,
        parts: &[&dyn std::fmt::Debug],
        compute: impl FnOnce() -> SemanticResult<T>,
    ) -> SemanticResult<T> {
        let Some(loaded) = self.loaded() else {
            return compute();
        };
        let mut hasher = blake3::Hasher::new();
        for part in parts {
            hasher.update(format!("{part:?}").as_bytes());
            hasher.update(&[0]);
        }
        let mut key = [0u8; 16];
        key.copy_from_slice(&hasher.finalize().as_bytes()[..16]);
        let found = loaded
            .saved
            .get(&key)
            .cloned()
            .or_else(|| self.fresh.lock().ok()?.get(&key).cloned());
        if let Some(bytes) = found {
            let restored = serde_json::from_slice(&bytes)
                .ok()
                .and_then(|mut json| restore_contents(&mut json).then_some(json));
            if let Some(value) = restored.and_then(|json| serde_json::from_value(json).ok()) {
                self.hits.fetch_add(1, Ordering::Relaxed);
                return Ok(value);
            }
        }
        self.misses.fetch_add(1, Ordering::Relaxed);
        let value = compute()?;
        if !self.off.load(Ordering::Relaxed) {
            if let Ok(mut json) = serde_json::to_value(&value) {
                strip_contents(&mut json, &loaded.hashes);
                let Ok(bytes) = serde_json::to_vec(&json) else {
                    return Ok(value);
                };
                if let Ok(mut fresh) = self.fresh.lock() {
                    fresh.insert(key, bytes);
                }
            }
        }
        Ok(value)
    }

    /// New text for `file`: the cache steps aside unless it is the text
    /// that was fingerprinted.
    fn notified(&self, file: &Path, content: &str) {
        let Some(loaded) = self.loaded() else {
            return;
        };
        let known = loaded
            .hashes
            .get(file)
            .or_else(|| loaded.hashes.get(&file.canonicalize().ok()?));
        if known != Some(blake3::hash(content.as_bytes()).as_bytes()) {
            if std::env::var_os("CODEMOD_SEMANTIC_CACHE_LOG").is_some() {
                eprintln!("[answer-cache] off: new text for {}", file.display());
            }
            self.off.store(true, Ordering::Relaxed);
        }
    }

    fn save(&self) {
        let Some(Some(loaded)) = self.state.get() else {
            return;
        };
        if std::env::var_os("CODEMOD_SEMANTIC_CACHE_LOG").is_some() {
            eprintln!(
                "[answer-cache] family {}: {} hits, {} misses{}",
                self.family,
                self.hits.load(Ordering::Relaxed),
                self.misses.load(Ordering::Relaxed),
                if self.off.load(Ordering::Relaxed) { " (stepped aside)" } else { "" }
            );
        }
        let fresh = std::mem::take(&mut *self.fresh.lock().unwrap_or_else(|e| e.into_inner()));
        if fresh.is_empty() || self.off.load(Ordering::Relaxed) {
            return;
        }
        let file = self.file_for(&loaded.fingerprint);
        let Some(parent) = file.parent() else { return };
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
        // Another provider of this run may have saved since this one loaded.
        let mut all = read_entries(&file).unwrap_or_default();
        all.extend(loaded.saved.iter().map(|(k, v)| (*k, v.clone())));
        all.extend(fresh);
        let tmp = file.with_extension(format!("tmp{}", std::process::id()));
        if write_entries(&tmp, &all).is_ok() && std::fs::rename(&tmp, &file).is_ok() {
            // Keep one fingerprint per root and language.
            let prefix = format!("{}-", self.prefix());
            if let Ok(entries) = std::fs::read_dir(parent) {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name.starts_with(&prefix) && entry.path() != file && name.ends_with(".bin") {
                        let _ = std::fs::remove_file(entry.path());
                    }
                }
            }
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// Answers carry whole files' text next to their paths. Text that matches
/// the fingerprinted file is left out and read back from disk on load.
fn strip_contents(json: &mut serde_json::Value, hashes: &HashMap<PathBuf, [u8; 32]>) {
    match json {
        serde_json::Value::Object(map) => {
            let same = match (path_of(map), map.get("content")) {
                (Some(path), Some(serde_json::Value::String(text))) => {
                    hashes.get(Path::new(path)) == Some(blake3::hash(text.as_bytes()).as_bytes())
                }
                _ => false,
            };
            if same {
                map.insert("content".into(), serde_json::Value::Null);
            }
            map.values_mut().for_each(|v| strip_contents(v, hashes));
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(|v| strip_contents(v, hashes)),
        _ => {}
    }
}

/// The file an object's `content` is the text of: `file_path` beside it,
/// or a definition's `location.filePath`.
fn path_of(map: &serde_json::Map<String, serde_json::Value>) -> Option<&str> {
    map.get("file_path")
        .or_else(|| map.get("location")?.get("filePath"))?
        .as_str()
}

fn restore_contents(json: &mut serde_json::Value) -> bool {
    match json {
        serde_json::Value::Object(map) => {
            if let (Some(path), Some(serde_json::Value::Null)) = (path_of(map), map.get("content")) {
                let Ok(text) = std::fs::read_to_string(path) else {
                    return false;
                };
                map.insert("content".into(), serde_json::Value::String(text));
            }
            map.values_mut().all(restore_contents)
        }
        serde_json::Value::Array(items) => items.iter_mut().all(restore_contents),
        _ => true,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hash of the engine, the settings and every file under `root`.
fn fingerprint(
    root: &Path,
    family: usize,
    settings: &str,
) -> Option<(String, HashMap<PathBuf, [u8; 32]>)> {
    let mut entries = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".git");
    for entry in walker {
        let entry = entry.ok()?;
        if !entry.file_type().is_file() {
            continue;
        }
        entries.push(entry.into_path());
    }
    entries.sort();
    let hashes: Vec<(PathBuf, Option<[u8; 32]>, String)> = std::thread::scope(|scope| {
        let chunks: Vec<_> = entries
            .chunks(entries.len().div_ceil(4).max(1))
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|path| {
                            let stat_only = path
                                .strip_prefix(root)
                                .map(|rel| {
                                    rel.components().any(|c| {
                                        matches!(
                                            c.as_os_str().to_str(),
                                            Some("node_modules" | "target")
                                        )
                                    })
                                })
                                .unwrap_or(true);
                            let meta = std::fs::metadata(path).ok();
                            let stat = meta
                                .as_ref()
                                .map(|m| format!("{}:{:?}", m.len(), m.modified().ok()))
                                .unwrap_or_default();
                            let hash = (!stat_only)
                                .then(|| std::fs::read(path).ok())
                                .flatten()
                                .map(|bytes| *blake3::hash(&bytes).as_bytes());
                            (path.clone(), hash, stat)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        chunks
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"answer-cache v1\0");
    let exe = std::env::current_exe()
        .ok()
        .and_then(|exe| std::fs::metadata(exe).ok())
        .map(|m| format!("{}:{:?}", m.len(), m.modified().ok()))
        .unwrap_or_default();
    hasher.update(exe.as_bytes());
    hasher.update(format!("\0{family}\0{settings}\0").as_bytes());
    let mut by_path = HashMap::with_capacity(hashes.len());
    for (path, hash, stat) in hashes {
        let rel = path.strip_prefix(root).unwrap_or(&path);
        hasher.update(rel.as_os_str().as_encoded_bytes());
        hasher.update(&[0]);
        match hash {
            Some(hash) => {
                hasher.update(&hash);
                by_path.insert(path, hash);
            }
            None => {
                hasher.update(stat.as_bytes());
            }
        }
        hasher.update(&[0]);
    }
    Some((hex(&hasher.finalize().as_bytes()[..16]), by_path))
}

fn read_entries(file: &Path) -> Option<HashMap<Key, Vec<u8>>> {
    let mut bytes = Vec::new();
    std::fs::File::open(file).ok()?.read_to_end(&mut bytes).ok()?;
    let mut map = HashMap::new();
    let mut at = 0usize;
    while at + 20 <= bytes.len() {
        let mut key = [0u8; 16];
        key.copy_from_slice(&bytes[at..at + 16]);
        let len = u32::from_le_bytes(bytes[at + 16..at + 20].try_into().ok()?) as usize;
        at += 20;
        let value = bytes.get(at..at + len)?.to_vec();
        at += len;
        map.insert(key, value);
    }
    Some(map)
}

fn write_entries(file: &Path, map: &HashMap<Key, Vec<u8>>) -> std::io::Result<()> {
    let mut out = std::io::BufWriter::new(std::fs::File::create(file)?);
    for (key, value) in map {
        out.write_all(key)?;
        out.write_all(&(value.len() as u32).to_le_bytes())?;
        out.write_all(value)?;
    }
    out.flush()
}

struct CachedProvider {
    inner: Arc<dyn SemanticProvider>,
    store: Store,
}

impl Drop for CachedProvider {
    fn drop(&mut self) {
        self.store.save();
    }
}

impl CachedProvider {
    fn rules(&self) -> Vec<EntryPointRule> {
        self.inner.entry_point_rules()
    }
}

impl SemanticProvider for CachedProvider {
    fn get_definition(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: DefinitionOptions,
    ) -> SemanticResult<Option<DefinitionResult>> {
        self.store.answer(&[&"definition", &file_path, &range, &options], || {
            self.inner.get_definition(file_path, range, options)
        })
    }

    fn find_references(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<ReferencesResult> {
        self.store.answer(&[&"references", &file_path, &range], || {
            self.inner.find_references(file_path, range)
        })
    }

    fn get_type(&self, file_path: &Path, range: ByteRange) -> SemanticResult<Option<String>> {
        self.store.answer(&[&"type", &file_path, &range], || {
            self.inner.get_type(file_path, range)
        })
    }

    fn types_unavailable(&self, file_path: &Path) -> Option<String> {
        self.inner.types_unavailable(file_path)
    }

    fn get_data_flow(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        let rules = self.rules();
        let mut flow = self.store.answer(&[&"flow", &file_path, &range, &options, &rules], || {
            self.inner.get_data_flow(file_path, range, options)
        })?;
        // Answers read back hold their own copy of each file's text; share
        // one copy per file, as the provider's own answers do.
        if let Ok(mut texts) = self.store.texts.lock() {
            for file in &mut flow.files {
                let shared = texts
                    .entry(file.file_path.clone())
                    .or_insert_with(|| file.content.clone());
                if *shared == file.content {
                    file.content = shared.clone();
                }
            }
        }
        Ok(flow)
    }

    fn get_call_graph(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        let rules = self.rules();
        self.store.answer(&[&"calls", &file_path, &range, &options, &rules], || {
            self.inner.get_call_graph(file_path, range, options)
        })
    }

    fn prepare(&self, files: &[PathBuf]) {
        self.inner.prepare(files)
    }

    fn get_mutations(
        &self,
        file_path: &Path,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        self.store.answer(&[&"mutations", &file_path, &range, &options], || {
            self.inner.get_mutations(file_path, range, options)
        })
    }

    fn resolve_module(&self, from_file: &Path, specifier: &str) -> SemanticResult<Option<PathBuf>> {
        self.store.answer(&[&"module", &from_file, &specifier], || {
            self.inner.resolve_module(from_file, specifier)
        })
    }

    fn resolve_export(
        &self,
        module_path: &Path,
        export_name: &str,
    ) -> SemanticResult<Option<DefinitionResult>> {
        self.store.answer(&[&"export", &module_path, &export_name], || {
            self.inner.resolve_export(module_path, export_name)
        })
    }

    fn specifier_for(
        &self,
        from_file: &Path,
        target: &Path,
        options: &SpecifierOptions,
    ) -> SemanticResult<Option<String>> {
        self.store.answer(&[&"specifier", &from_file, &target, options], || {
            self.inner.specifier_for(from_file, target, options)
        })
    }

    fn importers(&self, target: &Path) -> SemanticResult<ImportersResult> {
        self.store
            .answer(&[&"importers", &target], || self.inner.importers(target))
    }

    fn imports(&self, file: &Path) -> SemanticResult<Vec<Import>> {
        self.store
            .answer(&[&"imports", &file], || self.inner.imports(file))
    }

    fn public_specifiers(&self, file: &Path) -> SemanticResult<Vec<String>> {
        self.store
            .answer(&[&"public", &file], || self.inner.public_specifiers(file))
    }

    fn set_entry_point_rules(&self, rules: Vec<EntryPointRule>) {
        self.inner.set_entry_point_rules(rules)
    }

    fn entry_point_rules(&self) -> Vec<EntryPointRule> {
        self.inner.entry_point_rules()
    }

    fn get_entry_points(
        &self,
        file_path: &Path,
        range: ByteRange,
    ) -> SemanticResult<Vec<EntryPoint>> {
        let rules = self.rules();
        self.store.answer(&[&"entry", &file_path, &range, &rules], || {
            self.inner.get_entry_points(file_path, range)
        })
    }

    fn list_entry_points(&self, language: &str) -> SemanticResult<Vec<FunctionEntryPoints>> {
        self.inner.list_entry_points(language)
    }

    fn notify_file_processed(&self, file_path: &Path, content: &str) -> SemanticResult<()> {
        self.store.notified(file_path, content);
        self.inner.notify_file_processed(file_path, content)
    }

    fn snapshot_content(&self, file_path: &Path) -> Option<std::sync::Arc<str>> {
        self.inner.snapshot_content(file_path)
    }

    fn supports_language(&self, lang: &str) -> bool {
        self.inner.supports_language(lang)
    }

    fn mode(&self) -> ProviderMode {
        self.inner.mode()
    }
}
