//! The flow, mutation, call-graph and entry-point queries for Rust: a
//! [`FlowHost`] over [`crate::facts`], with calls resolved by
//! rust-analyzer instead of by following values.

use crate::cache::{self, Inputs};
use crate::facts::{self, Built};
use crate::workspace::{nested_workspaces, rust_files, NestedWorkspace, RaWorkspace};
use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, CallGraphResult, EntryPoint,
    EntryPointRule, FlowOptions, FlowResult, FunctionEntry, FunctionEntryPoints, FunctionRef,
    MutationOptions, MutationsResult, SemanticError, SemanticResult, UnparsedFile,
};
use language_flow::query::{self, CallerAlias, CallerIndexSlot, FlowHost, QueryKind};
use language_flow::{CallFact, FieldIndexSlot, FileFlow};
use parking_lot::{Mutex, RwLock};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// Rust facts by file, over one rust-analyzer database per workspace (or,
/// in file scope, per file).
pub struct RsFlow {
    /// The workspace root. None in file scope: each file stands alone.
    root: Option<PathBuf>,
    pub(crate) resolution_2_1: bool,
    nested_workspaces: OnceLock<Vec<NestedWorkspace>>,
    /// rust-analyzer databases keyed by Cargo workspace root (or by file
    /// in file scope). The analysis target can contain independent workspaces.
    workspaces: RwLock<HashMap<PathBuf, Arc<Result<RaWorkspace, String>>>>,
    /// Held while a workspace loads, so threads asking at once load it once.
    loading: Mutex<()>,
    /// What the workspace at `root` was loaded from, to keep it for the next
    /// provider when this one is dropped ([`cache`]).
    inputs: Mutex<Option<Inputs>>,
    files: RwLock<HashMap<PathBuf, Arc<Built>>>,
    callers: CallerIndexSlot,
    fields: FieldIndexSlot,
    entry_point_rules: RwLock<Vec<EntryPointRule>>,
}

impl std::fmt::Debug for RsFlow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RsFlow")
            .field("root", &self.root)
            .field("files", &self.files.read().len())
            .finish()
    }
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

impl RsFlow {
    pub fn new(root: Option<PathBuf>) -> Self {
        RsFlow {
            root: root.map(|r| canonical(&r)),
            resolution_2_1: false,
            nested_workspaces: OnceLock::new(),
            workspaces: RwLock::default(),
            loading: Mutex::new(()),
            inputs: Mutex::new(None),
            files: RwLock::default(),
            callers: CallerIndexSlot::default(),
            fields: FieldIndexSlot::default(),
            entry_point_rules: RwLock::default(),
        }
    }

    pub fn clear(&self) {
        self.workspaces.write().clear();
        *self.inputs.lock() = None;
        self.files.write().clear();
        self.callers.clear();
        self.fields.clear();
    }

    fn nested_workspaces(&self, root: &Path) -> &[NestedWorkspace] {
        if self.resolution_2_1 {
            return &[];
        }
        self.nested_workspaces
            .get_or_init(|| nested_workspaces(root))
    }

    /// The rust-analyzer database that knows `path`.
    pub(crate) fn workspace(
        &self,
        path: &Path,
    ) -> SemanticResult<Arc<Result<RaWorkspace, String>>> {
        let key = match &self.root {
            Some(root) => self
                .nested_workspaces(root)
                .iter()
                .filter(|nested| nested.owns(path))
                .max_by_key(|nested| nested.dir.components().count())
                .map_or(root, |nested| &nested.dir)
                .clone(),
            None => path.to_path_buf(),
        };
        if let Some(found) = self.workspaces.read().get(&key) {
            return Ok(Arc::clone(found));
        }
        let _loading = self.loading.lock();
        if let Some(found) = self.workspaces.read().get(&key) {
            return Ok(Arc::clone(found));
        }
        let loaded = match &self.root {
            // The target's own workspace is kept across providers (see
            // `cache`); a nested Cargo workspace, or a 2.1 compatibility
            // provider's, loads on its own.
            Some(root) if key == *root && !self.resolution_2_1 => {
                let (loaded, inputs) = cache::take(root).unwrap_or_else(|| {
                    let inputs = Inputs::read(root);
                    let loaded = RaWorkspace::load(root, root, &inputs.rs_files, true);
                    let inputs = match &loaded {
                        Ok(ws) => inputs.with_crates_of(ws),
                        Err(message) => {
                            log::warn!("rust-analyzer could not load {}: {message}", key.display());
                            inputs
                        }
                    };
                    (Arc::new(loaded), inputs)
                });
                *self.inputs.lock() = Some(inputs);
                loaded
            }
            Some(root) => Arc::new(RaWorkspace::load(
                &key,
                root,
                &rust_files(&key),
                !self.resolution_2_1,
            )),
            None => {
                let loaded = RaWorkspace::load_detached(
                    path.parent().unwrap_or(path),
                    &[path.to_path_buf()],
                );
                if let Err(message) = &loaded {
                    log::warn!("rust-analyzer could not load {}: {message}", key.display());
                }
                Arc::new(loaded)
            }
        };
        self.workspaces
            .write()
            .entry(key)
            .or_insert_with(|| Arc::clone(&loaded));
        Ok(loaded)
    }

    /// Run `f` with the database that knows `path`.
    pub(crate) fn with_workspace<T>(
        &self,
        path: &Path,
        f: impl FnOnce(&RaWorkspace, &Path) -> T,
    ) -> SemanticResult<T> {
        let path = canonical(path);
        let workspace = self.workspace(&path)?;
        match &*workspace {
            Ok(ws) => Ok(f(ws, &path)),
            Err(message) => Err(SemanticError::Internal(format!(
                "rust-analyzer could not load the workspace: {message}"
            ))),
        }
    }

    /// Use `content` for `path` from now on (the file as the step sees it).
    pub fn update(&self, path: &Path, content: &str) {
        let path = canonical(path);
        let Ok(workspace) = self.workspace(&path) else {
            return;
        };
        let Ok(ws) = &*workspace else {
            return;
        };
        if ws.text(&path).is_some_and(|old| &*old == content) {
            return;
        }
        ws.set_text(&path, content);
        // Facts hold call targets and field declarations resolved across files.
        self.files.write().clear();
        self.callers.clear();
        self.fields.clear();
    }

    fn built(&self, path: &Path) -> Option<Arc<Built>> {
        self.built_at(path, None)
    }

    fn built_at(&self, path: &Path, callers_start: Option<ByteRange>) -> Option<Arc<Built>> {
        if let Some(found) = self.files.read().get(path) {
            return Some(Arc::clone(found));
        }
        let workspace = self.workspace(path).ok()?;
        let ws = workspace.as_ref().as_ref().ok()?;
        let root = self
            .root
            .as_deref()
            .unwrap_or_else(|| path.parent().unwrap_or(path));
        let built = Arc::new(facts::build(
            ws,
            path,
            root,
            self.resolution_2_1,
            callers_start,
        )?);
        self.files
            .write()
            .entry(path.to_path_buf())
            .or_insert_with(|| Arc::clone(&built));
        Some(built)
    }

    pub fn data_flow(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
        options: FlowOptions,
    ) -> SemanticResult<FlowResult> {
        self.update(path, content);
        query::applicable(self, path, range, QueryKind::Flow)?;
        Ok(query::data_flow(self, path, range, options))
    }

    pub fn call_graph(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
        options: CallGraphOptions,
    ) -> SemanticResult<CallGraphResult> {
        self.update(path, content);
        if options.direction == CallGraphDirection::Callers {
            if self.root.is_some() {
                self.built_at(&canonical(path), Some(range));
            }
            query::applicable(self, path, range, QueryKind::Callers)?;
        }
        Ok(query::call_graph(self, path, range, options))
    }

    pub fn mutations(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
        options: MutationOptions,
    ) -> SemanticResult<MutationsResult> {
        self.update(path, content);
        query::applicable(self, path, range, QueryKind::Mutations)?;
        Ok(query::mutations(self, path, range, options))
    }

    pub fn entry_points(
        &self,
        path: &Path,
        content: &str,
        range: ByteRange,
    ) -> SemanticResult<Vec<EntryPoint>> {
        self.update(path, content);
        query::applicable(self, path, range, QueryKind::Callers)?;
        Ok(query::entry_points(self, path, range))
    }

    /// Every function in the workspace something outside its code calls.
    pub fn all_entry_points(&self) -> Vec<FunctionEntryPoints> {
        query::all_entry_points(self)
            .into_iter()
            .map(|(file_path, range, entry_points)| FunctionEntryPoints {
                file_path,
                range,
                entry_points,
            })
            .collect()
    }

    pub fn set_entry_point_rules(&self, rules: Vec<EntryPointRule>) {
        *self.entry_point_rules.write() = rules;
    }

    /// The index of the function of `flow` written at exactly `range`.
    fn function_at(flow: &FileFlow, range: ByteRange) -> Option<u32> {
        flow.functions
            .iter()
            .position(|f| f.range == range)
            .map(|i| i as u32)
    }
}

impl Drop for RsFlow {
    /// Keep the workspace for the next provider of the same root.
    fn drop(&mut self) {
        let (Some(root), Some(inputs)) = (self.root.take(), self.inputs.get_mut().take()) else {
            return;
        };
        if let Some(workspace) = self.workspaces.get_mut().remove(&root) {
            cache::put(root, inputs, workspace);
        }
    }
}

impl FlowHost for RsFlow {
    fn canonical(&self, path: &Path) -> PathBuf {
        canonical(path)
    }

    fn flow(&self, path: &Path) -> Option<Arc<FileFlow>> {
        self.built(path).map(|built| Arc::clone(&built.flow))
    }

    fn content(&self, path: &Path) -> Option<Arc<str>> {
        let workspace = self.workspace(path).ok()?;
        workspace.as_ref().as_ref().ok()?.text(path)
    }

    /// The Rust facts write a reference to a function or constant of
    /// another file as an import of `file` named `start-end`.
    fn resolve_import(
        &self,
        _from: &Path,
        specifier: &str,
        export_name: &str,
    ) -> Option<(PathBuf, ByteRange)> {
        let (start, end) = export_name.split_once('-')?;
        Some((
            PathBuf::from(specifier),
            ByteRange::new(start.parse().ok()?, end.parse().ok()?),
        ))
    }

    fn workspace_files(&self) -> Vec<PathBuf> {
        match &self.root {
            Some(root) => {
                let mut files = Vec::new();
                let nested = self
                    .nested_workspaces(root)
                    .iter()
                    .map(|nested| &nested.dir);
                for project in std::iter::once(root).chain(nested) {
                    if let Some(Ok(ws)) = self.workspace(project).ok().as_deref() {
                        // A walk of every file follows (the callers table): ask
                        // the conditional views about all of them first, one
                        // view at a time, instead of holding every view's database.
                        ws.prepare_views(root, self.resolution_2_1);
                        files.extend(ws.local_files());
                    }
                }
                files.sort_unstable();
                files.dedup();
                files
            }
            None => self.files.read().keys().cloned().collect(),
        }
    }

    fn is_installed_file(&self, _path: &Path) -> bool {
        // The provider only indexes and emits targets for RA's local files.
        // A workspace can itself be checked out under e.g. `node_modules`.
        false
    }

    fn import_parse_error(&self, _from: &Path, _specifier: &str) -> Option<UnparsedFile> {
        // rust-analyzer's parser recovers from errors: every file parses.
        None
    }

    fn parse_failures(&self) -> Vec<UnparsedFile> {
        Vec::new()
    }

    fn caller_index(&self) -> Option<&CallerIndexSlot> {
        Some(&self.callers)
    }

    fn field_index(&self) -> Option<&FieldIndexSlot> {
        self.root.as_ref().map(|_| &self.fields)
    }

    fn resolve_call(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Option<Vec<(PathBuf, u32, CallEdgeKind)>> {
        let built = self.built(path)?;
        let node = flow.exact(call.range)?;
        let index = *flow.call_by_node.get(&node)?;
        let targets = built.resolved.calls.get(index as usize)?.as_ref()?;
        let mut out = Vec::new();
        for (target, range, kind) in targets {
            let Some(target_flow) = self.flow(target) else {
                continue;
            };
            if let Some(function) = Self::function_at(&target_flow, *range) {
                out.push((target.clone(), function, *kind));
            }
        }
        Some(out)
    }

    fn typed_declaration(
        &self,
        path: &Path,
        flow: &FileFlow,
        call: &CallFact,
    ) -> Option<FunctionRef> {
        let node = flow.exact(call.range)?;
        let index = *flow.call_by_node.get(&node)? as usize;
        self.built(path)?.resolved.declarations.get(&index).cloned()
    }

    fn caller_aliases(&self, path: &Path) -> Vec<CallerAlias> {
        let Some(built) = self.built(path) else {
            return Vec::new();
        };
        let mut aliases = Vec::new();
        for (&call_index, signatures) in &built.resolved.trait_signatures {
            for (target_path, range) in signatures {
                let Some(flow) = self.flow(target_path) else {
                    continue;
                };
                if let Some(target_function) = Self::function_at(&flow, *range) {
                    aliases.push(CallerAlias {
                        call_index: call_index as u32,
                        target_path: target_path.clone(),
                        target_function,
                        via: CallEdgeKind::Type,
                    });
                }
            }
        }
        aliases.sort_by_key(|alias| alias.call_index);
        aliases
    }

    fn entry_points_of(&self, path: &Path, flow: &FileFlow, function: u32) -> Vec<EntryPoint> {
        let Some(built) = self.built(path) else {
            return Vec::new();
        };
        let mut out = built
            .resolved
            .entry_points
            .get(&function)
            .cloned()
            .unwrap_or_default();
        let rules = self.entry_point_rules.read();
        if !rules.is_empty() {
            if let Some(fact) = flow.functions.get(function as usize) {
                let exports: Vec<String> = match &fact.name {
                    Some(name) if out.iter().any(|e| e.kind == "export") => vec![name.to_string()],
                    _ => Vec::new(),
                };
                let decorators: Vec<String> = flow
                    .decorators
                    .get(&function)
                    .map(|names| names.iter().map(|n| n.to_string()).collect())
                    .unwrap_or_default();
                let file = self.relative_path(path);
                out.extend(language_core::declared_entry_points(
                    &rules,
                    &FunctionEntry {
                        file: &file,
                        name: fact.name.as_deref(),
                        exports: &exports,
                        decorators: &decorators,
                    },
                ));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    fn relative_path(&self, path: &Path) -> String {
        let relative = match &self.root {
            Some(root) => path.strip_prefix(root).unwrap_or(path),
            None => path,
        };
        relative.to_string_lossy().replace('\\', "/")
    }
}
