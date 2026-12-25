//! A small Cargo project on disk, and short ways to ask about it.
//!
//! Most fixtures are a single `shop` crate under `src/`. Loading rust-analyzer
//! with the standard library for every test dominates CI (tens of seconds each),
//! so those fixtures reuse one process-wide workspace and only rewrite file
//! texts. Layouts that need a custom manifest, a subdirectory root, a binary
//! target, or a path outside `SRC_SLOTS` still get a fresh load.
#![allow(dead_code)]

use language_core::{
    ByteRange, CallGraphDirection, CallGraphOptions, FlowDirection, FlowOptions, SemanticProvider,
};
use language_rust::RaSemanticProvider;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use tempfile::TempDir;

// The shared shop sets `autobins = false` so its idle `src/main.rs` slot is
// not a binary target; fixtures with a binary get an owned project instead.
const MANIFEST: &str =
    "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\nautobins = false\n";
const DEFAULT_MANIFEST: &str =
    "[package]\nname = \"shop\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// Every `src/` path simple fixtures use. Present at first load so later tests
/// can `mod` them without rebuilding the crate graph from scratch.
const SRC_SLOTS: &[&str] = &[
    "src/lib.rs",
    "src/main.rs",
    "src/a.rs",
    "src/api.rs",
    "src/b.rs",
    "src/backend.rs",
    "src/billing/invoice.rs",
    "src/billing/mod.rs",
    "src/caller.rs",
    "src/card.rs",
    "src/cash.rs",
    "src/client.rs",
    "src/first.rs",
    "src/helper.rs",
    "src/key.rs",
    "src/one.rs",
    "src/order.rs",
    "src/other.rs",
    "src/report.rs",
    "src/second.rs",
    "src/soft.rs",
    "src/tax.rs",
    "src/two.rs",
    "src/unrelated.rs",
    "src/vault.rs",
];

const BOOTSTRAP_LIB: &str = "\
pub mod a;\n\
pub mod api;\n\
pub mod b;\n\
pub mod backend;\n\
pub mod billing;\n\
pub mod caller;\n\
pub mod card;\n\
pub mod cash;\n\
pub mod client;\n\
pub mod first;\n\
pub mod helper;\n\
pub mod key;\n\
pub mod one;\n\
pub mod order;\n\
pub mod other;\n\
pub mod report;\n\
pub mod second;\n\
pub mod soft;\n\
pub mod tax;\n\
pub mod two;\n\
pub mod unrelated;\n\
pub mod vault;\n\
";

struct SharedShop {
    _dir: TempDir,
    root: PathBuf,
    provider: RaSemanticProvider,
}

fn shared_shop() -> &'static Mutex<SharedShop> {
    static SHOP: OnceLock<Mutex<SharedShop>> = OnceLock::new();
    SHOP.get_or_init(|| Mutex::new(SharedShop::create()))
}

impl SharedShop {
    fn create() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
        for slot in SRC_SLOTS {
            let path = root.join(slot);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, bootstrap_text(slot)).unwrap();
        }
        let provider = RaSemanticProvider::workspace_scope(root.clone());
        // Force one full load (including the standard library) up front.
        let _ = provider.list_entry_points("rust");
        SharedShop {
            _dir: dir,
            root,
            provider,
        }
    }

    fn apply(&mut self, files: &[(&str, &str)]) {
        let wanted: HashMap<&str, &str> = files.iter().copied().collect();
        let manifest = wanted.get("Cargo.toml").copied().unwrap_or(MANIFEST);
        std::fs::write(self.root.join("Cargo.toml"), manifest).unwrap();
        self.provider.clear_snapshot();
        for slot in SRC_SLOTS {
            let text = wanted.get(slot).copied().unwrap_or_else(|| idle_text(slot));
            let path = self.root.join(slot);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
            self.provider.set_file_text(&path, text);
        }
    }
}

fn bootstrap_text(slot: &str) -> &'static str {
    match slot {
        "src/lib.rs" => BOOTSTRAP_LIB,
        "src/main.rs" => "fn main() {}\n",
        "src/billing/mod.rs" => "pub mod invoice;\n",
        _ => "// shared fixture slot\n",
    }
}

fn idle_text(slot: &str) -> &'static str {
    match slot {
        "src/main.rs" => "fn main() {}\n",
        _ => "//\n",
    }
}

fn is_reusable(files: &[(&str, &str)]) -> bool {
    // The shared crate graph was loaded once without a binary target, and
    // `apply` only rewrites files that existed at that load.
    files.iter().all(|(path, text)| match *path {
        "Cargo.toml" => compatible_library_manifest(text),
        "src/main.rs" => false,
        _ => SRC_SLOTS.contains(path),
    })
}

fn compatible_library_manifest(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed == DEFAULT_MANIFEST.trim() || trimmed == MANIFEST.trim()
}

enum Kind {
    /// Holds the process-wide shop lock for this fixture's lifetime so parallel
    /// tests cannot overwrite each other's files mid-query.
    Shared(MutexGuard<'static, SharedShop>),
    Owned(Box<OwnedShop>),
}

struct OwnedShop {
    _dir: TempDir,
    root: PathBuf,
    provider: RaSemanticProvider,
}

pub struct Project {
    kind: Kind,
}

impl Project {
    /// A crate named `shop` with these files (a `Cargo.toml` of your own
    /// replaces the default one).
    pub fn new(files: &[(&str, &str)]) -> Self {
        if is_reusable(files) {
            let mut guard = shared_shop()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.apply(files);
            return Project {
                kind: Kind::Shared(guard),
            };
        }
        Self::owned("", files)
    }

    /// Analyze a subdirectory so fixtures can include sibling dependencies.
    pub fn with_root(subdir: &str, files: &[(&str, &str)]) -> Self {
        Self::owned(subdir, files)
    }

    fn owned(subdir: &str, files: &[(&str, &str)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let root = base.join(subdir);
        for (path, text) in files {
            let path = base.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        if !root.join("Cargo.toml").exists() {
            std::fs::write(root.join("Cargo.toml"), DEFAULT_MANIFEST).unwrap();
        }
        let provider = RaSemanticProvider::workspace_scope(root.clone());
        Project {
            kind: Kind::Owned(Box::new(OwnedShop {
                _dir: dir,
                root,
                provider,
            })),
        }
    }

    fn root(&self) -> &Path {
        match &self.kind {
            Kind::Shared(shop) => &shop.root,
            Kind::Owned(shop) => &shop.root,
        }
    }

    pub fn provider(&self) -> &RaSemanticProvider {
        match &self.kind {
            Kind::Shared(shop) => &shop.provider,
            Kind::Owned(shop) => &shop.provider,
        }
    }

    /// A crate like [`Self::new`] makes, but always with its own workspace,
    /// never the shared one: for tests that count loads or edit across steps.
    pub fn fresh(files: &[(&str, &str)]) -> Self {
        Self::owned("", files)
    }

    fn owned_shop(&mut self) -> &mut OwnedShop {
        match &mut self.kind {
            Kind::Owned(shop) => shop,
            Kind::Shared(_) => panic!("steps and edits need a project of its own: Project::fresh"),
        }
    }

    /// A new provider for the same root, as the next workflow step makes.
    pub fn next_step(&mut self) {
        let shop = self.owned_shop();
        shop.provider = RaSemanticProvider::workspace_scope(shop.root.clone());
    }

    /// Write `text` to `file` on disk, as a step's edit does.
    pub fn write(&mut self, file: &str, text: &str) {
        self.owned_shop();
        let path = self.path(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub fn path(&self, file: &str) -> PathBuf {
        self.root().join(file)
    }

    fn text(&self, file: &str) -> String {
        std::fs::read_to_string(self.path(file)).unwrap()
    }

    /// The range of `needle` in `file`; `needle#2` is its second occurrence.
    pub fn range(&self, file: &str, needle: &str) -> ByteRange {
        let (needle, nth) = match needle.rsplit_once('#') {
            Some((needle, n)) if n.parse::<usize>().is_ok() => (needle, n.parse().unwrap()),
            _ => (needle, 1),
        };
        let text = self.text(file);
        let start = text
            .match_indices(needle)
            .nth(nth - 1)
            .unwrap_or_else(|| panic!("{needle:?} #{nth} not in {file}"))
            .0;
        ByteRange::new(start as u32, (start + needle.len()) as u32)
    }

    /// `file:text`, for a range of a file the answer names.
    fn describe(&self, file: &std::path::Path, content: &str, range: ByteRange) -> String {
        let relative = file
            .strip_prefix(self.root())
            .unwrap_or(file)
            .to_string_lossy();
        let text = &content[range.start as usize..range.end as usize];
        format!("{relative}:{}", first_line(text))
    }

    /// Where the name at `needle` is declared, as `file:text`.
    pub fn definition(&self, file: &str, needle: &str) -> Option<String> {
        let found = self
            .provider()
            .get_definition(
                &self.path(file),
                self.range(file, needle),
                Default::default(),
            )
            .unwrap()?;
        Some(self.describe(
            &found.location.file_path,
            &found.content,
            found.location.range,
        ))
    }

    /// Every use of the name at `needle`, as `file:text`.
    pub fn references(&self, file: &str, needle: &str) -> Vec<String> {
        let found = self
            .provider()
            .find_references(&self.path(file), self.range(file, needle))
            .unwrap();
        found
            .files
            .iter()
            .flat_map(|f| {
                f.locations
                    .iter()
                    .map(|l| self.describe(&f.file_path, &f.content, l.range))
            })
            .collect()
    }

    pub fn type_of(&self, file: &str, needle: &str) -> Option<String> {
        self.provider()
            .get_type(&self.path(file), self.range(file, needle))
            .unwrap()
    }

    fn calls(&self, file: &str, needle: &str, direction: CallGraphDirection) -> Vec<String> {
        let options = CallGraphOptions {
            direction,
            ..Default::default()
        };
        let found = self
            .provider()
            .get_call_graph(&self.path(file), self.range(file, needle), options)
            .unwrap();
        let mut out: Vec<String> = found
            .files
            .iter()
            .flat_map(|f| {
                f.entries.iter().map(|e| {
                    // A function as its header: `pub fn vat(net: u32) -> u32`.
                    let name = self.describe(&f.file_path, &f.content, e.range);
                    let name = name.split(" {").next().unwrap_or(&name).to_string();
                    if e.resolved {
                        format!("{name} ({})", e.via.as_str())
                    } else {
                        format!("{name} (unresolved)")
                    }
                })
            })
            .collect();
        out.sort();
        out
    }

    /// The functions the function at `needle` calls: `file:fn header (via)`.
    pub fn callees(&self, file: &str, needle: &str) -> Vec<String> {
        self.calls(file, needle, CallGraphDirection::Callees)
    }

    /// The functions that call the function at `needle`.
    pub fn callers(&self, file: &str, needle: &str) -> Vec<String> {
        self.calls(file, needle, CallGraphDirection::Callers)
    }

    fn flow(&self, file: &str, needle: &str, direction: FlowDirection) -> Vec<String> {
        let options = FlowOptions {
            direction,
            interprocedural: true,
            ..Default::default()
        };
        let found = self
            .provider()
            .get_data_flow(&self.path(file), self.range(file, needle), options)
            .unwrap();
        let mut out: Vec<String> = found
            .files
            .iter()
            .flat_map(|f| {
                f.steps
                    .iter()
                    .map(|s| self.describe(&f.file_path, &f.content, s.range))
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Where the value at `needle` comes from.
    pub fn sources(&self, file: &str, needle: &str) -> Vec<String> {
        self.flow(file, needle, FlowDirection::Backward)
    }

    /// Where the value at `needle` goes.
    pub fn uses(&self, file: &str, needle: &str) -> Vec<String> {
        self.flow(file, needle, FlowDirection::Forward)
    }

    /// Field store/load edges from one-hop `calls` or `returns`, as `file:text via edge`.
    pub fn hops(&self, file: &str, needle: &str, direction: FlowDirection) -> Vec<String> {
        let options = FlowOptions {
            direction,
            one_hop: true,
            call_steps: true,
            ..Default::default()
        };
        let found = self
            .provider()
            .get_data_flow(&self.path(file), self.range(file, needle), options)
            .unwrap();
        let mut out: Vec<String> = found
            .files
            .iter()
            .flat_map(|f| {
                f.steps
                    .iter()
                    .filter(|s| matches!(s.via.as_str(), "store" | "property"))
                    .map(|s| {
                        let node = self.describe(&f.file_path, &f.content, s.range);
                        assert!(s.crossing.is_none(), "unexpected call crossing at {node}");
                        format!("{node} via {}", s.via.as_str())
                    })
            })
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Every entry point in the workspace, as `kind label`.
    pub fn entry_points(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .provider()
            .list_entry_points("rust")
            .unwrap()
            .into_iter()
            .flat_map(|f| f.entry_points)
            .map(|e| format!("{} {}", e.kind, e.label))
            .collect();
        out.sort();
        out
    }
}

fn first_line(text: &str) -> &str {
    let line = text.lines().next().unwrap_or("");
    line.trim_end_matches('{').trim_end()
}

/// Whether `list` has an item containing `wanted`.
pub fn has(list: &[String], wanted: &str) -> bool {
    list.iter().any(|item| item.contains(wanted))
}
