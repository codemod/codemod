//! Configuration types for semantic analysis.

use std::path::PathBuf;
use vfs::VfsPath;

/// Determines the scope of semantic analysis.
#[derive(Debug, Clone, Default)]
pub enum SemanticScope {
    /// Single-file analysis with no cross-file resolution.
    ///
    /// - Fast startup, no upfront indexing
    /// - Only finds references within the same file
    /// - Best for quick dry runs or high-level analysis
    #[default]
    FileScope,

    /// Workspace-wide analysis with full cross-file support.
    ///
    /// - Full workspace analysis when semantic queries are made
    /// - Indexes files lazily on first query
    /// - Accurate cross-file references
    /// - Higher memory usage, slower initial queries
    WorkspaceScope {
        /// Root directory of the workspace for resolving modules.
        root: PathBuf,
    },
}

/// Strategy for enumerating the workspace when building the cross-file
/// symbol index. Only relevant for [`SemanticScope::WorkspaceScope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WorkspaceWalker {
    /// Use `ignore::WalkBuilder` against the real filesystem; honors
    /// `.gitignore`. Required when the backing storage is a real disk.
    #[default]
    Ignore,
    /// Recursively read the configured VFS via `VfsPath::read_dir`. Use
    /// when the backing storage is virtual (e.g. a MemoryFS seeded from a
    /// database manifest) — the `ignore` crate can't see these entries.
    Vfs,
}

/// Configuration for creating semantic providers.
#[derive(Clone, Default)]
pub struct SemanticConfig {
    /// The scope of semantic analysis.
    pub scope: SemanticScope,
    /// Optional virtual filesystem root for file operations.
    /// If None, the provider will use the real filesystem (PhysicalFS).
    pub fs_root: Option<VfsPath>,
    /// How to enumerate workspace files during indexing.
    pub walker: WorkspaceWalker,
    /// Where types come from. Off by default.
    pub types: SemanticTypes,
    /// Resolve JavaScript and TypeScript modules as codemod 2.1 did, for a
    /// package in 2.1 compatibility mode: `./a.js` does not name `a.ts`.
    pub resolution_2_1: bool,
    /// The files a lookup that needs the whole workspace (references of an
    /// export, callers, importers) reads, when not every file of it: a
    /// `forEachFile` step's selection (`SemanticWalk::Selection`).
    /// Workspace scope only.
    pub selection: Option<std::sync::Arc<Vec<PathBuf>>>,
}

/// Which files a workspace-scope provider reads for a lookup that needs
/// every file (references of an exported symbol, callers, importers): the
/// `semanticScope` option of `forEachFile`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SemanticWalk {
    /// Every file of the workspace (the default): the provider walks the
    /// target for them.
    #[default]
    Workspace,
    /// Only a `forEachFile` step's final selection (`include`, `exclude`
    /// and `containing` applied), with its current text. A file outside it
    /// is read only to resolve to it (an import's target), never searched:
    /// a use in it is not seen. No effect on Rust: rust-analyzer loads
    /// crates whole.
    Selection,
}

/// Where a provider gets types from (`typeInfo()`, method calls resolved
/// by the receiver's type). Workspace scope only. A step that imports
/// `types` turns them on for every language it asks about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SemanticTypes {
    /// No types (the default).
    #[default]
    Off,
    /// On: the TypeScript 7 checker for JavaScript and TypeScript (the
    /// binary `CODEMOD_TS_API` names, else the workspace's own
    /// `typescript@7.0` install), and ty, Ruff's checker, for Python.
    Ts7,
}

impl std::fmt::Debug for SemanticConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SemanticConfig")
            .field("scope", &self.scope)
            .field("fs_root", &self.fs_root.as_ref().map(|_| "<VfsPath>"))
            .field("walker", &self.walker)
            .field("types", &self.types)
            .field("resolution_2_1", &self.resolution_2_1)
            .field(
                "selection",
                &self.selection.as_ref().map(|files| files.len()),
            )
            .finish()
    }
}

impl SemanticConfig {
    /// Create a file-scope configuration (single-file analysis).
    pub fn file_scope() -> Self {
        Self {
            scope: SemanticScope::FileScope,
            fs_root: None,
            walker: WorkspaceWalker::Ignore,
            types: SemanticTypes::Off,
            resolution_2_1: false,
            selection: None,
        }
    }

    /// Create a file-scope configuration with a custom virtual filesystem.
    pub fn file_scope_with_fs(fs_root: VfsPath) -> Self {
        Self {
            scope: SemanticScope::FileScope,
            fs_root: Some(fs_root),
            walker: WorkspaceWalker::Ignore,
            types: SemanticTypes::Off,
            resolution_2_1: false,
            selection: None,
        }
    }

    /// Create a workspace-scope configuration (workspace-wide analysis).
    pub fn workspace_scope(root: PathBuf) -> Self {
        Self {
            scope: SemanticScope::WorkspaceScope { root },
            fs_root: None,
            walker: WorkspaceWalker::Ignore,
            types: SemanticTypes::Off,
            resolution_2_1: false,
            selection: None,
        }
    }

    /// Create a workspace-scope configuration with a custom virtual filesystem.
    pub fn workspace_scope_with_fs(root: PathBuf, fs_root: VfsPath) -> Self {
        Self {
            scope: SemanticScope::WorkspaceScope { root },
            fs_root: Some(fs_root),
            walker: WorkspaceWalker::Ignore,
            types: SemanticTypes::Off,
            resolution_2_1: false,
            selection: None,
        }
    }

    /// Where types come from (`SemanticTypes::Ts7` turns the checker on).
    pub fn with_types(mut self, types: SemanticTypes) -> Self {
        self.types = types;
        self
    }

    /// Resolve modules as codemod 2.1 did (2.1 compatibility mode).
    pub fn with_2_1_resolution(mut self, enabled: bool) -> Self {
        self.resolution_2_1 = enabled;
        self
    }

    /// Keep whole-workspace lookups to `files` (`None`: every file).
    pub fn with_selection(mut self, files: Option<std::sync::Arc<Vec<PathBuf>>>) -> Self {
        self.selection = files;
        self
    }

    /// Override the workspace walker used during indexing. No-op for
    /// file-scope configurations since they don't walk.
    pub fn with_walker(mut self, walker: WorkspaceWalker) -> Self {
        self.walker = walker;
        self
    }
}
