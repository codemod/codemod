//! Queries over [FileFlow] facts: value flow, mutations and the call graph.
//!
//! Value flow and mutations stay inside one module. The call graph crosses
//! modules: an imported callee is resolved by the host, which is the same
//! import/re-export resolution that answers go-to-definition.

use crate::facts::{
    Accessor, BoundEntriesSource, CallFact, CalleeFact, DeclaredType, FileFlow, MemberAccess, Name,
    TypeName,
};
use crate::inputs::{
    parameter_inputs, project_arguments, with_parameter_projection, without_parameter_inputs,
    InputsSlot,
};
use crate::once::BuildOnce;
pub(crate) mod receiver;
use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphEntry, CallGraphFile, CallGraphOptions,
    CallGraphResult, EntryPoint, FileFlowSteps, FlowDirection, FlowEdgeKind, FlowNodeKind,
    FlowOptions, FlowResult, FlowStep, FunctionRef, Mutation, MutationKind, MutationOptions,
    MutationsResult, SemanticError, SymbolLocation, UnparsedFile,
};
use parking_lot::RwLock;
use rayon::prelude::*;
pub use receiver::at_call_site;
use receiver::{dynamic_this, ReceiverContext};
use rustc_hash::{FxHashMap, FxHashSet};
use smallvec::{smallvec, SmallVec};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Most steps or call-graph entries one query returns.
const RESULT_LIMIT: usize = 50_000;

/// A target visible to `callers` but not an executable callee, such as the
/// signature implemented by a method at a call site.
pub struct CallerAlias {
    pub call_index: u32,
    pub target_path: PathBuf,
    pub target_function: u32,
    pub via: CallEdgeKind,
}

/// What the queries need from an analyzer.
pub trait FlowHost: Sync {
    /// The path files are cached under.
    fn canonical(&self, path: &Path) -> PathBuf;
    /// Facts for a file, built on first use.
    fn flow(&self, path: &Path) -> Option<Arc<FileFlow>>;
    fn content(&self, path: &Path) -> Option<Arc<str>>;
    /// Where the export export_name of the module specifier (imported
    /// from the file from) is declared: the declaring file and the range of
    /// the declaration's name, or of the export site when it has no name.
    fn resolve_import(
        &self,
        from: &Path,
        specifier: &str,
        export_name: &str,
    ) -> Option<(PathBuf, ByteRange)>;
    /// [`Self::resolve_import`] for a type: prefers the module's type
    /// declarations (a package's `types` entry, `foo.d.ts` beside `foo.js`)
    /// over JavaScript that declares no types.
    fn resolve_type_import(
        &self,
        from: &Path,
        specifier: &str,
        export_name: &str,
    ) -> Option<(PathBuf, ByteRange)> {
        self.resolve_import(from, specifier, export_name)
    }
    /// The file a module specifier (in the file from) resolves to, for
    /// `require()`. None when it does not resolve to a workspace file.
    fn module_path(&self, _from: &Path, _specifier: &str) -> Option<PathBuf> {
        None
    }
    /// Statically enumerated exports of a module namespace.
    fn namespace_exports(&self, _from: &Path, _specifier: &str) -> Vec<(PathBuf, ByteRange)> {
        Vec::new()
    }
    /// When `name` is not declared in the module `specifier` but is a module
    /// of its own (Python's `from pkg import mod`), a specifier for it, seen
    /// from the same file.
    fn submodule(&self, _from: &Path, _specifier: &str, _name: &str) -> Option<String> {
        None
    }
    /// Every file a "who calls this" query has to look at.
    fn workspace_files(&self) -> Vec<PathBuf>;
    /// Whether to exclude this file as an installed dependency. Providers
    /// that already distinguish workspace code can override the directory heuristic.
    fn is_installed_file(&self, path: &Path) -> bool {
        installed(path)
    }
    /// Why the module specifier (imported from the file from) could not be
    /// parsed, when it resolves to a file that does not parse.
    fn import_parse_error(&self, from: &Path, specifier: &str) -> Option<UnparsedFile>;
    /// Workspace files that could not be parsed.
    fn parse_failures(&self) -> Vec<UnparsedFile>;
    /// Where the callers table is kept between queries. None rebuilds it on
    /// every callers query.
    fn caller_index(&self) -> Option<&CallerIndexSlot>;
    /// What a workspace table built now would be built from: a hash of the
    /// workspace's files (the ones [`Self::workspace_files`] gives), their
    /// contents and the files that failed to parse. A table built by an
    /// earlier provider of the same workspace at the same stamp is the
    /// table this one would build, and is used instead (see
    /// [`CallerIndexSlot::offer`]). None (the default) never reuses one.
    fn domain_stamp(&self) -> Option<u64> {
        None
    }
    /// Whether the host models positional JavaScript parameter/property flow.
    fn parameter_inputs(&self) -> bool {
        false
    }
    /// Whether to specialize a parameter-guarded return for a known argument.
    fn refine_guarded_returns(&self) -> bool {
        false
    }
    /// Whether declared method signatures contextually type inline callbacks.
    fn contextual_callbacks(&self) -> bool {
        false
    }
    /// Whether directly nested receiver calls may use the fluent-chain budget.
    fn fluent_receiver_chains(&self) -> bool {
        false
    }
    /// Workspace field sites, for providers that resolve field declarations.
    fn field_index(&self) -> Option<&crate::FieldIndexSlot> {
        None
    }
    /// Where the property-flow index is kept between questions. None
    /// builds it again for every question.
    fn property_index(&self) -> Option<&crate::PropertyIndexSlot> {
        None
    }
    /// The workspace functions `object.property(…)` may call according to
    /// the type of `object`, for a call the values did not resolve. Empty
    /// when no type source is available.
    fn typed_method_targets(
        &self,
        _path: &Path,
        _flow: &FileFlow,
        _call: &CallFact,
    ) -> Vec<(PathBuf, u32)> {
        Vec::new()
    }
    /// Where the type checker says the member `object.property(…)` calls is
    /// declared, for a call that stays unresolved. None without types.
    fn typed_declaration(
        &self,
        _path: &Path,
        _flow: &FileFlow,
        _call: &CallFact,
    ) -> Option<FunctionRef> {
        None
    }
    /// The workspace functions a call calls, when the host's own analyzer
    /// resolves calls (Rust: rust-analyzer resolves paths, methods and
    /// trait dispatch). `Some(vec![])` means resolved to something outside
    /// the workspace (a library function). None: follow values instead.
    fn resolve_call(
        &self,
        _path: &Path,
        _flow: &FileFlow,
        _call: &CallFact,
    ) -> Option<Vec<(PathBuf, u32, CallEdgeKind)>> {
        None
    }
    /// Additional targets to index for `callers` in this file, not for forward
    /// call resolution or interprocedural data flow.
    fn caller_aliases(&self, _path: &Path) -> Vec<CallerAlias> {
        Vec::new()
    }
    /// Why the function at index `function` of `path` is called from outside
    /// the workspace's code: its package exports it, or a rule on the
    /// selector declares it. Empty without either.
    fn entry_points_of(&self, _path: &Path, _flow: &FileFlow, _function: u32) -> Vec<EntryPoint> {
        Vec::new()
    }
    /// `path` as answers show it: relative to the workspace root, with `/`.
    /// File scope: nothing outside the queried file is in scope, so a
    /// cross-call step never leaves it. Prototype for one-hop cross-call
    /// data flow.
    fn single_file(&self) -> bool {
        false
    }

    fn relative_path(&self, path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }
}

/// Which query [`applicable`] checks the node for.
#[derive(Clone, Copy)]
pub enum QueryKind {
    Flow,
    Mutations,
    Callers,
}

/// Whether a query applies to the node at `range`, or why not. The queries
/// themselves answer leniently (a range around a value answers for the
/// largest value inside it), so without this a statement would silently get
/// an answer about some expression in it.
pub fn applicable(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    kind: QueryKind,
) -> Result<(), SemanticError> {
    let path = host.canonical(path);
    let Some(flow) = host.flow(&path) else {
        return Ok(());
    };
    // A name that is not a value (`x` of `f(x=1)`): no answer, rather than
    // the answer for the call around it.
    if flow.is_not_value(range) && !matches!(kind, QueryKind::Callers) {
        return Ok(());
    }
    let not = |reason: &str| {
        Err(SemanticError::NotApplicable {
            reason: reason.to_string(),
        })
    };
    // A value at the range, or around it (a part of a value answers for it).
    let value = flow
        .locate(range)
        .filter(|&node| range.is_within(&flow.nodes[node as usize].range));
    match kind {
        QueryKind::Flow if value.is_none() => not(
            "there is no value here. Ask about an expression, a variable or parameter name, \
             or a call, not a statement or declaration",
        ),
        QueryKind::Mutations => {
            let Some(node) = value else {
                return not("there is no variable here. Ask about a variable's name or a use of it");
            };
            let is_variable = flow.nodes[node as usize].binding
                || flow.in_edges[node as usize]
                    .iter()
                    .any(|(_, edge)| *edge == FlowEdgeKind::Read);
            if is_variable {
                Ok(())
            } else {
                not("this is not a variable. Ask about a variable's name or a use of it (for `a.b`, ask about `a`)")
            }
        }
        // A call made by top-level code (the node a callers edge gives for
        // it, a decorator included) has no callers: the module runs it.
        QueryKind::Callers
            if functions_at(host, &path, range, true).is_empty()
                && flow.function_at(range).is_none()
                && !top_level_call(&flow, range) =>
        {
            not("there is no function here. Ask about a function, its name, a call to it, or code inside it")
        }
        _ => Ok(()),
    }
}

/// Whether `range` is a call top-level code makes: the call's own range,
/// or a node around it that starts with it (a Python `decorator` node runs
/// on to the end of its line).
fn top_level_call(flow: &FileFlow, range: ByteRange) -> bool {
    flow.calls.iter().any(|call| {
        call.function.is_none() && call.range.start == range.start && call.range.is_within(&range)
    })
}

pub fn data_flow(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    options: FlowOptions,
) -> FlowResult {
    let _receiver = ReceiverContext::for_query(host, path, range).map(ReceiverContext::enter);
    if options.one_hop {
        return crate::summary::one_hop(host, path, range, options);
    }
    if options.interprocedural {
        return data_flow_interprocedural(host, path, range, options);
    }
    let path = host.canonical(path);
    let (Some(flow), Some(content)) = (host.flow(&path), host.content(&path)) else {
        return FlowResult::default();
    };
    let Some(start) = flow.locate(range) else {
        return FlowResult::default();
    };

    let backward = options.direction == FlowDirection::Backward;
    let mut steps = Vec::new();
    let mut truncated = false;
    let mut seen_nodes = HashSet::from([start]);
    // Each step's index, so a node reached later can point back at it.
    let mut seen_steps: HashMap<(u32, FlowEdgeKind, Option<u32>), u32> = HashMap::new();
    let mut queue = VecDeque::from([(start, 0u32, None::<u32>)]);

    while let Some((current, depth, reached_by)) = queue.pop_front() {
        if options.max_depth.is_some_and(|max| depth >= max) {
            continue;
        }
        let edges = if backward {
            &flow.in_edges[current as usize]
        } else {
            &flow.out_edges[current as usize]
        };
        for &(other, edge) in edges {
            let call_edge = matches!(edge, FlowEdgeKind::Argument | FlowEdgeKind::Receiver);
            if backward && (edge == FlowEdgeKind::Return || (call_edge && !options.through_calls)) {
                continue;
            }
            // A builtin model's edge goes through a call (`p.then(cb)`).
            if !options.through_calls {
                let pair = if backward {
                    (other, current)
                } else {
                    (current, other)
                };
                if flow.model_edges.contains(&pair) {
                    continue;
                }
            }
            let node = &flow.nodes[other as usize];
            // A call is one step per argument position the value arrives at.
            let index = if edge == FlowEdgeKind::Argument {
                let (call, argument) = if backward {
                    (current, other)
                } else {
                    (other, current)
                };
                flow.call_by_node
                    .get(&call)
                    .and_then(|c| {
                        flow.calls[*c as usize]
                            .args
                            .iter()
                            .position(|a| *a == argument)
                    })
                    .map(|position| position as u32)
            } else {
                node.index
            };
            let key = (other, edge, index);
            let this_step = if let Some(&existing) = seen_steps.get(&key) {
                Some(existing)
            } else {
                if steps.len() >= RESULT_LIMIT {
                    truncated = true;
                    break;
                }
                seen_steps.insert(key, steps.len() as u32);
                steps.push(FlowStep {
                    range: node.range,
                    kind: node.kind,
                    via: edge,
                    name: node.name.as_deref().map(str::to_string),
                    index,
                    depth: depth + 1,
                    boundary: backward
                        && matches!(
                            node.kind,
                            FlowNodeKind::Parameter
                                | FlowNodeKind::Import
                                | FlowNodeKind::Global
                                | FlowNodeKind::This
                                | FlowNodeKind::Call
                        ),
                    from: reached_by,
                    from_file: None,
                    stop: false,
                    crossing: None,
                });
                Some(steps.len() as u32 - 1)
            };
            // A returned or stored value leaves the function or goes into the
            // heap: reported, not followed.
            let stop = options.stop_at.contains(edge)
                || (!backward
                    && (matches!(edge, FlowEdgeKind::Return | FlowEdgeKind::Store)
                        || (call_edge && !options.through_calls)));
            if !stop && seen_nodes.insert(other) {
                queue.push_back((other, depth + 1, this_step));
            }
        }
    }

    FlowResult {
        files: vec![FileFlowSteps {
            file_path: path,
            content,
            steps,
        }],
        truncated,
    }
}

/// Bindings that may hold the same value as start, start included: the ones
/// its value is copied into, and the ones it was copied from. The two walks
/// are separate, so two sources of one binding are not aliases of each other.
fn aliases(flow: &FileFlow, start: u32) -> HashSet<u32> {
    let mut bindings = HashSet::from([start]);
    for edges in [&flow.out_edges, &flow.in_edges] {
        let mut seen = HashSet::from([start]);
        let mut stack = vec![start];
        while let Some(current) = stack.pop() {
            for &(other, edge) in &edges[current as usize] {
                if !matches!(
                    edge,
                    FlowEdgeKind::Read | FlowEdgeKind::Assign | FlowEdgeKind::Alias
                ) || !seen.insert(other)
                {
                    continue;
                }
                if flow.nodes[other as usize].binding {
                    bindings.insert(other);
                }
                stack.push(other);
            }
        }
    }
    bindings
}

pub fn mutations(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    options: MutationOptions,
) -> MutationsResult {
    let path = host.canonical(path);
    let Some(flow) = host.flow(&path) else {
        return MutationsResult::default();
    };
    let Some(mut binding) = flow.locate(range) else {
        return MutationsResult::default();
    };
    if !flow.nodes[binding as usize].binding {
        let read = flow.in_edges[binding as usize]
            .iter()
            .find(|(_, edge)| *edge == FlowEdgeKind::Read);
        match read {
            Some((declared, _)) => binding = *declared,
            None => return MutationsResult::default(),
        }
    }

    let aliases = aliases(&flow, binding);
    let after_function = options.after.and_then(|after| flow.function_at(after));
    let mut found: Vec<Mutation> = Vec::new();

    for fact in &flow.mutations {
        if !aliases.contains(&fact.binding) {
            continue;
        }
        let via_alias = fact.binding != binding;
        let rebinds = fact.kind == MutationKind::Reassign
            || (fact.kind == MutationKind::Update && fact.name.is_none());
        // Rebinding another name leaves this binding's value alone.
        if via_alias && rebinds {
            continue;
        }
        let home = flow.nodes[fact.binding as usize].function;
        let deferred = fact.function != home;

        if let Some(after) = options.after {
            let later = fact.range.start >= after.end;
            let same_loop = flow
                .loops
                .iter()
                .any(|l| after.is_within(l) && fact.range.is_within(l));
            // A closure can run at any time, unless the point asked about
            // is inside that same closure.
            let any_time = deferred && fact.function != after_function;
            if !(later || same_loop || any_time) {
                continue;
            }
        }
        found.push(Mutation {
            range: fact.range,
            kind: fact.kind,
            confidence: fact.confidence,
            name: fact.name.as_deref().map(str::to_string),
            deferred,
            via_alias,
        });
    }

    found.sort_by_key(|m| (m.range.start, m.range.end));
    MutationsResult { mutations: found }
}

/// A function: its file and index, or None for a module's top-level code.
type FunctionKey = (PathBuf, Option<u32>);

/// Actual syntax supplying one argument, possibly at an earlier `.bind`.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct ArgumentSite {
    pub path: PathBuf,
    pub node: u32,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct BoundCall {
    /// None for a bind with a spread: identity is known, positions are not.
    pub(crate) args: Option<Vec<ArgumentSite>>,
    /// The receiver from the first bind, even if the function is bound again.
    pub(crate) receiver: Option<ArgumentSite>,
}

impl Default for BoundCall {
    fn default() -> Self {
        Self {
            args: Some(Vec::new()),
            receiver: None,
        }
    }
}

impl BoundCall {
    pub(crate) fn receiver_at(
        &self,
        path: &Path,
        call: &CallFact,
        mode: ArgumentMode,
    ) -> Option<ArgumentSite> {
        if call.is_new {
            return None;
        }
        self.receiver.clone().or_else(|| {
            Some(ArgumentSite {
                path: path.to_path_buf(),
                node: mode.receiver(call)?,
            })
        })
    }
}

type Invocation = (PathBuf, u32, CallEdgeKind, BoundCall, ArgumentMode);

/// Argument syntax is interpreted after resolving the target: an ordinary
/// method named `apply` or `call` keeps its original positional arguments.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ArgumentMode {
    Direct,
    Call,
    Apply,
}

impl ArgumentMode {
    pub(crate) fn args<'a>(self, flow: &'a FileFlow, call: &'a CallFact) -> Option<&'a [u32]> {
        match self {
            Self::Direct => Some(&call.args),
            Self::Call if call.arg_names.is_empty() => Some(call.args.get(1..).unwrap_or(&[])),
            Self::Call => None,
            Self::Apply => flow.apply_arguments.get(&call.range).map(AsRef::as_ref),
        }
    }

    pub(crate) fn receiver(self, call: &CallFact) -> Option<u32> {
        (self != Self::Direct && call.arg_names.first().is_none_or(Option::is_none))
            .then(|| call.args.first().copied())
            .flatten()
    }
}

/// Where a callee expression's value comes from.
#[derive(Clone)]
pub(crate) enum Origin {
    /// A function, class, object literal or call result.
    Node(PathBuf, Arc<FileFlow>, u32),
    /// A class instance, as opposed to the constructor value.
    Instance(PathBuf, Arc<FileFlow>, u32),
    /// import * as ns from specifier, seen from a file.
    Namespace(PathBuf, String),
    /// A parameter with known incoming sites when a property is read on it.
    Parameter(PathBuf, Arc<FileFlow>, u32),
    /// Entries of a namespace or object mapped to bound functions, projected by key.
    BoundEntries(PathBuf, Arc<FileFlow>, u32),
    Bound(Box<Origin>, BoundCall),
    /// A value of a declared type that is not a class (an interface, a type
    /// literal, a function type): index into `type_decls`.
    Type(PathBuf, Arc<FileFlow>, u32),
    /// A member declared without a body to run: a method signature, a
    /// `declare class` or `.d.ts` method. Calling it gives its declared
    /// return type; `this` is what it was found on.
    Signature {
        path: PathBuf,
        flow: Arc<FileFlow>,
        decl: u32,
        member: u32,
        this: Box<Origin>,
    },
}

/// Nodes visited by one origin search. A file's path is looked up once
/// on entry to its local walk, not hashed or copied for every syntax node.
pub(crate) struct Visits<'a> {
    home: &'a Path,
    other_files: FxHashMap<PathBuf, u32>,
    nodes: VisitedNodes,
    branch_log: SmallVec<[u64; 8]>,
    in_branch: bool,
}

// Most walks only visit a few syntax nodes. Keep those keys in the walk
// itself, and use a hash set once linear search would stop being cheap.
enum VisitedNodes {
    Inline(SmallVec<[u64; 8]>),
    Large(FxHashSet<u64>),
}

impl Default for VisitedNodes {
    fn default() -> Self {
        Self::Inline(SmallVec::new())
    }
}

impl VisitedNodes {
    fn insert(&mut self, key: u64) -> bool {
        match self {
            Self::Inline(keys) if keys.contains(&key) => false,
            Self::Inline(keys) if keys.len() < 8 => {
                keys.push(key);
                true
            }
            Self::Inline(keys) => {
                let mut large = FxHashSet::default();
                large.extend(keys.iter().copied());
                let inserted = large.insert(key);
                *self = Self::Large(large);
                inserted
            }
            Self::Large(keys) => keys.insert(key),
        }
    }

    fn remove(&mut self, key: u64) {
        match self {
            Self::Inline(keys) => {
                if let Some(i) = keys.iter().position(|&known| known == key) {
                    keys.swap_remove(i);
                }
            }
            Self::Large(keys) => {
                keys.remove(&key);
            }
        }
    }
}

impl<'a> Visits<'a> {
    pub(crate) fn new(path: &'a Path) -> Self {
        Self {
            home: path,
            other_files: FxHashMap::default(),
            nodes: VisitedNodes::default(),
            branch_log: SmallVec::new(),
            in_branch: false,
        }
    }

    fn file(&mut self, path: &Path) -> u32 {
        if self.home.as_os_str() == path.as_os_str() || self.home == path {
            return 0;
        }
        if let Some(&id) = self.other_files.get(path) {
            return id;
        }
        let id = u32::try_from(self.other_files.len() + 1)
            .expect("one origin walk cannot reach more than u32::MAX files");
        self.other_files.insert(path.to_path_buf(), id);
        id
    }

    fn insert(&mut self, file: u32, node: u32) -> bool {
        let key = (u64::from(file) << 32) | u64::from(node);
        if !self.nodes.insert(key) {
            return false;
        }
        if self.in_branch {
            self.branch_log.push(key);
        }
        true
    }

    /// The nested search sees everything the parent saw, but its newly
    /// visited nodes must not prune the parent's later branches. Undo
    /// just those insertions rather than cloning the whole set.
    fn branch<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let checkpoint = self.branch_log.len();
        let was_in_branch = std::mem::replace(&mut self.in_branch, true);
        let result = f(self);
        for key in self.branch_log.drain(checkpoint..) {
            self.nodes.remove(key);
        }
        self.in_branch = was_in_branch;
        result
    }
}

#[cfg(test)]
mod visit_tests {
    use super::*;

    #[test]
    fn a_branch_sees_its_parents_but_does_not_prune_its_siblings() {
        let local = Path::new("src/local.js");
        let remote = Path::new("src/remote.js");
        let mut seen = Visits::new(local);
        let local_id = seen.file(local);
        assert!(seen.insert(local_id, 0));
        seen.branch(|seen| {
            let remote_id = seen.file(remote);
            assert_ne!(local_id, remote_id);
            assert!(seen.insert(remote_id, 0));
            assert!(!seen.insert(local_id, 0));
            seen.branch(|seen| {
                assert!(!seen.insert(remote_id, 0));
                // Cross the inline capacity in the branch, and make sure
                // even the entries inserted before the switch roll back.
                for node in 1..50 {
                    assert!(seen.insert(local_id, node));
                }
            });
            for node in 1..50 {
                assert!(seen.insert(local_id, node));
            }
            assert!(!seen.insert(remote_id, 0));
        });
        let remote_id = seen.file(remote);
        assert!(seen.insert(remote_id, 0));
        assert!(seen.insert(local_id, 1));
        assert!(!seen.insert(local_id, 0));
    }
}

/// Follow a value back to the functions, classes and objects it may be,
/// through local aliases and imports.
pub(crate) fn origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    start: u32,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let file = seen.file(path);
    let mut stack: SmallVec<[u32; 8]> = smallvec![start];
    while let Some(current) = stack.pop() {
        if !seen.insert(file, current) {
            continue;
        }
        if let Some(value) = flow.registry_reads.get(&current) {
            // Don't fall back to unkeyed container hops or to earlier
            // object property stores, even if this read has no value.
            stack.extend(value.iter().copied());
            continue;
        }
        if flow.object_copies.contains_key(&current) || flow.array_elements.contains_key(&current) {
            out.push(Origin::Node(path.to_path_buf(), Arc::clone(flow), current));
            continue;
        }
        let node = &flow.nodes[current as usize];
        if let Some(&(class, is_static)) = flow.class_receivers.get(&current) {
            out.push(
                if let Some((path, flow, class)) = dynamic_this(host, path, flow, current) {
                    Origin::Instance(path, flow, class)
                } else if is_static {
                    Origin::Node(path.to_path_buf(), Arc::clone(flow), class)
                } else {
                    Origin::Instance(path.to_path_buf(), Arc::clone(flow), class)
                },
            );
            continue;
        }
        match node.kind {
            FlowNodeKind::Call => {
                if flow.bound_entries.contains_key(&current) {
                    out.push(Origin::BoundEntries(
                        path.to_path_buf(),
                        Arc::clone(flow),
                        current,
                    ));
                    continue;
                }
                // require("./m") is the module's exports.
                if let Some(specifier) = flow.requires.get(&current) {
                    out.push(Origin::Namespace(path.to_path_buf(), specifier.clone()));
                    commonjs_export(host, path, specifier, None, seen, out);
                } else {
                    out.push(Origin::Node(path.to_path_buf(), Arc::clone(flow), current));
                    // f(): what the functions it calls return.
                    returned_origins(host, path, flow, current, seen, out);
                }
                continue;
            }
            FlowNodeKind::Function
            | FlowNodeKind::Class
            | FlowNodeKind::Object
            | FlowNodeKind::Array => {
                out.push(Origin::Node(path.to_path_buf(), Arc::clone(flow), current));
                continue;
            }
            FlowNodeKind::This => {
                // `this` in a method is an instance of that class (an arrow
                // inside the method still sees it). A member read `this.Box`
                // then resolves like `new C().Box`, including a getter.
                if let Some(&function) = flow.explicit_this.get(&current) {
                    if host.parameter_inputs() {
                        with_parameter_projection(|| {
                            for receiver in crate::inputs::receiver_inputs(host, path, function) {
                                if let Some(input) = host.flow(&receiver.path) {
                                    origins(host, &receiver.path, &input, receiver.node, seen, out);
                                }
                            }
                        });
                    }
                } else if let Some(class_node) = flow.class_of(node.function) {
                    out.push(Origin::Node(
                        path.to_path_buf(),
                        Arc::clone(flow),
                        class_node,
                    ));
                }
                continue;
            }
            FlowNodeKind::Import => {
                if let Some(import) = flow.imports.get(&current) {
                    let value = (!import.namespace)
                        .then(|| host.resolve_import(path, &import.module, &import.name))
                        .flatten();
                    // A package's JavaScript declares no types: its `.d.ts`
                    // says what it exports.
                    let typed = (!import.namespace)
                        .then(|| host.resolve_type_import(path, &import.module, &import.name))
                        .flatten()
                        .filter(|typed| value.as_ref() != Some(typed));
                    if import.namespace {
                        out.push(Origin::Namespace(path.to_path_buf(), import.module.clone()));
                    } else if value.is_some() || typed.is_some() {
                        if let Some((target, range)) = value {
                            origins_at(host, &target, range, seen, out);
                        }
                        if let Some((target, range)) = typed {
                            origins_at(host, &target, range, seen, out);
                        }
                    } else if let Some(specifier) =
                        host.submodule(path, &import.module, &import.name)
                    {
                        out.push(Origin::Namespace(path.to_path_buf(), specifier));
                    } else {
                        // A CommonJS module imported with `import`; a default
                        // import and TypeScript's `import x = require()`
                        // (`export=`) are its `module.exports`.
                        let name = (import.name != "default" && import.name != "export=")
                            .then_some(import.name.as_str());
                        commonjs_export(host, path, &import.module, name, seen, out);
                    }
                }
                continue;
            }
            _ => {}
        }
        if node.kind == FlowNodeKind::Parameter
            && node.binding
            && host.parameter_inputs()
            && !flow.rebound_bindings.contains(&current)
        {
            match flow.parameter_properties.get(&current) {
                Some(Some(keys)) => with_parameter_projection(|| {
                    for input in parameter_inputs(host, path, flow, current) {
                        let Some(input_flow) = host.flow(&input.path) else {
                            continue;
                        };
                        seen.branch(|seen| {
                            projected_origins(
                                host,
                                &input.path,
                                &input_flow,
                                input.node,
                                keys,
                                seen,
                                out,
                            );
                        });
                    }
                }),
                Some(None) => {}
                None if !flow.variadic.contains_key(&current)
                    && !flow.instance_types.contains_key(&current)
                    && !flow.annotations.contains_key(&current) =>
                {
                    out.push(Origin::Parameter(
                        path.to_path_buf(),
                        Arc::clone(flow),
                        current,
                    ));
                }
                None => {}
            }
        }
        // `repo: OrderRepository`: whatever the declared type may be.
        if let Some(&declared) = flow.annotations.get(&current) {
            stack.push(declared);
        }
        instance_origins(host, path, flow, current, seen, out);
        // `q: QueryBuilder`, `declare const knex: Knex`.
        if let Some(ty) = flow.value_types.get(&current) {
            declared_origins(host, path, flow, ty, None, out);
        } else if host.contextual_callbacks() && !flow.rebound_bindings.contains(&current) {
            if let Some(&(call, argument)) = flow.callback_parameters.get(&current) {
                if let Some(parameter) = node.index {
                    contextual_callback_origins(
                        host,
                        path,
                        flow,
                        &flow.calls[call as usize],
                        argument,
                        parameter as usize,
                        out,
                    );
                }
            }
        }
        // `await import("./m")`, `import("./m").then((ns) => …)`: the
        // module's namespace (the promise of it stands for it too:
        // `.then(({ f }) => …)` destructures it).
        if let Some(specifier) = flow.dynamic_imports.get(&current) {
            out.push(Origin::Namespace(path.to_path_buf(), specifier.clone()));
            continue;
        }
        for &(source, edge) in &flow.in_edges[current as usize] {
            if edge == FlowEdgeKind::Derive {
                if let Some(specifier) = flow.dynamic_imports.get(&source) {
                    out.push(Origin::Namespace(path.to_path_buf(), specifier.clone()));
                }
            }
        }
        // `const [a, b] = v`, `v[1]`: the element of whatever v may be.
        for &(array, edge) in &flow.in_edges[current as usize] {
            if edge != FlowEdgeKind::Element {
                continue;
            }
            let position = match node.kind {
                FlowNodeKind::Member => node.name.as_deref().and_then(|n| n.parse::<u32>().ok()),
                _ => flow.element_index.get(&(array, current)).copied(),
            };
            let Some(position) = position else {
                iterated_origins(host, path, flow, array, seen, out);
                continue;
            };
            let mut bases = Vec::new();
            origins(host, path, flow, array, seen, &mut bases);
            for base in &bases {
                if let Origin::Node(base_path, base_flow, base_node) = base {
                    let element = base_flow
                        .array_elements
                        .get(base_node)
                        .and_then(|elements| elements.get(position as usize).copied().flatten());
                    if let Some(element) = element {
                        origins(host, base_path, base_flow, element, seen, out);
                    }
                }
            }
        }
        // `obj.f`, `ns.f`, `require("./m").f`, `const { f } = obj`: the
        // property of whatever the object may be.
        for &(object, edge) in &flow.in_edges[current as usize] {
            if edge != FlowEdgeKind::Property {
                continue;
            }
            let name = match node.kind {
                FlowNodeKind::Member => node.name.as_deref(),
                _ => flow
                    .property_keys
                    .get(&(object, current))
                    .map(String::as_str),
            };
            let Some(name) = name else {
                continue;
            };
            let mut bases = Vec::new();
            if flow.iterated_object_values.contains_key(&object) {
                iterated_origins(host, path, flow, object, seen, &mut bases);
            } else if name.starts_with('#') {
                receiver::lexical(|| origins(host, path, flow, object, seen, &mut bases));
            } else {
                origins(host, path, flow, object, seen, &mut bases);
            }
            for base in &bases {
                member_origins(host, base, name, seen, out);
            }
            // `const f = JWT.sign` after `JWT.sign = fn`, including when
            // JWT is an import and the assignment is in this file: the
            // value origins above are the imported object, which does not
            // hold this file's assignment.
            if let Some(binding) = binding_of_member_object(flow, object) {
                append_stored(host, path, flow, binding, name, seen, out);
            }
        }
        for &(source, edge) in &flow.in_edges[current as usize] {
            if matches!(
                edge,
                FlowEdgeKind::Read | FlowEdgeKind::Assign | FlowEdgeKind::Alias
            ) {
                stack.push(source);
            }
        }
    }
}

fn iterated_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    iterable: u32,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let Some(&object) = flow.iterated_object_values.get(&iterable) else {
        return;
    };
    // Re-entry through an alias/assignment inside the loop must not start
    // enumerating the same collection again.
    let file = seen.file(path);
    if !seen.insert(file, iterable) {
        return;
    }
    let mut origins_of_object = Vec::new();
    origins(host, path, flow, object, seen, &mut origins_of_object);
    for origin in origins_of_object {
        match origin {
            Origin::Namespace(from, specifier) => {
                for (path, range) in host.namespace_exports(&from, &specifier) {
                    origins_at(host, &path, range, seen, out);
                }
            }
            Origin::Node(path, flow, node) if !flow.open_objects.contains(&node) => {
                for (name, value) in flow.object_members.get(&node).into_iter().flatten() {
                    if object_entry(&flow, node, name) == Some(*value) {
                        let accessor = flow
                            .fn_by_node
                            .get(value)
                            .and_then(|f| flow.functions[*f as usize].accessor);
                        accessor_or_value(host, &path, &flow, *value, accessor, seen, out);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Follow an annotation's constructor binding, but use its instances as the
/// receiver. Do not add type identifiers to value flow.
fn instance_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    annotated: u32,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let Some(&binding) = flow.instance_types.get(&annotated) else {
        return;
    };
    let mut classes = Vec::new();
    // Keep the constructor visit separate: the original value may also
    // flow to the constructor, and instance and static lookups differ.
    seen.branch(|seen| origins(host, path, flow, binding, seen, &mut classes));
    for class in classes {
        if let Origin::Node(path, flow, node) = class {
            if flow.nodes[node as usize].kind == FlowNodeKind::Class {
                out.push(Origin::Instance(path, flow, node));
            }
        }
    }
}

/// Origins of the values of a declared type: a class's instances, or the
/// declared type itself. `this` stands for `TypeName::This`.
fn declared_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    ty: &[TypeName],
    this: Option<&Origin>,
    out: &mut Vec<Origin>,
) {
    for name in ty {
        if *name == TypeName::This {
            out.extend(this.cloned());
            continue;
        }
        for (decl_path, decl_flow, decl) in type_decls_of(host, path, flow, *name, 0) {
            match decl_flow.type_decls[decl as usize].class_node {
                Some(class) => out.push(Origin::Instance(decl_path, decl_flow, class)),
                None => out.push(Origin::Type(decl_path, decl_flow, decl)),
            }
        }
    }
}

/// Use the written function type of an inline callback's argument slot.
/// This is a type hint only, not a value-flow edge or a call to the callback.
fn contextual_callback_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    argument: usize,
    parameter: usize,
    out: &mut Vec<Origin>,
) {
    thread_local! {
        static DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }
    struct Restore(u8);
    impl Drop for Restore {
        fn drop(&mut self) {
            DEPTH.set(self.0);
        }
    }
    let depth = DEPTH.get();
    if depth >= 3 {
        return;
    }
    // A receiver can itself depend on the callback parameter being resolved.
    let _restore = Restore(DEPTH.replace(depth + 1));
    let mut callees = Vec::new();
    callee_origins(host, path, flow, &call.callee, &mut callees);
    let Some(Origin::Node(target, target_flow, function)) = callees.first() else {
        return;
    };
    if !callees
        .iter()
        .all(|c| matches!(c, Origin::Node(file, _, node) if file == target && node == function))
    {
        return;
    }
    let Some(signatures) = target_flow.callback_signatures.get(function) else {
        return;
    };
    let mut types = signatures
        .iter()
        .filter(|s| (s.min_args..=s.max_args).contains(&call.args.len()))
        .filter_map(|s| s.callbacks.iter().find(|(i, _)| *i == argument))
        .map(|(_, types)| types.get(parameter).and_then(Option::as_ref));
    // Only signatures with a written function type give contextual types.
    // If those overloads disagree, don't choose between them.
    let Some(Some(ty)) = types.next() else {
        return;
    };
    if !types.all(|other| other == Some(ty)) {
        return;
    }
    let this = if ty.contains(&TypeName::This) {
        let CalleeFact::Member { object, .. } = &call.callee else {
            return;
        };
        let owners = member_owners(host, path, flow, *object);
        let Some(owner) = owners.owners.first().filter(|first| {
            !owners.partial
                && owners.owners.iter().all(|owner| {
                    owner.path == first.path
                        && owner.node == first.node
                        && owner.is_static == first.is_static
                })
        }) else {
            return;
        };
        Some(
            if owner.is_static || owner.flow.nodes[owner.node as usize].kind == FlowNodeKind::Object
            {
                Origin::Node(owner.path.clone(), Arc::clone(&owner.flow), owner.node)
            } else {
                Origin::Instance(owner.path.clone(), Arc::clone(&owner.flow), owner.node)
            },
        )
    } else {
        None
    };
    declared_origins(host, target, target_flow, ty, this.as_ref(), out);
}

/// Type aliases of aliases are followed this deep at most.
const MAX_ALIAS_DEPTH: u32 = 8;

/// The declarations a type name stands for, through imports and aliases.
fn type_decls_of(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    name: TypeName,
    depth: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let (path, flow, decl) = match name {
        TypeName::This => return Vec::new(),
        TypeName::Local(decl) => (path.to_path_buf(), Arc::clone(flow), decl),
        TypeName::Import(binding) => match imported_type(host, path, flow, binding) {
            Some(found) => found,
            None => return Vec::new(),
        },
    };
    let alias = flow.type_decls[decl as usize].alias.clone();
    match alias {
        None => vec![(path, flow, decl)],
        Some(Some(ty)) if depth < MAX_ALIAS_DEPTH => ty
            .iter()
            .flat_map(|name| type_decls_of(host, &path, &flow, *name, depth + 1))
            .collect(),
        Some(_) => Vec::new(),
    }
}

/// The type declaration an import binding names, in the module's type
/// declarations.
fn imported_type(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    binding: u32,
) -> Option<(PathBuf, Arc<FileFlow>, u32)> {
    let import = flow.imports.get(&binding).filter(|i| !i.namespace)?;
    let (target, range) = host.resolve_type_import(path, &import.module, &import.name)?;
    let target_flow = host.flow(&target)?;
    let decl = target_flow
        .type_decls
        .iter()
        .position(|decl| decl.name_range == Some(range))?;
    Some((target, target_flow, decl as u32))
}

/// What a call returns by declaration: the callee's declared return type,
/// its type's call (or, for `new`, construct) signatures, a method
/// signature's return type. Nothing when they do not say or disagree.
fn declared_results(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    out: &mut Vec<Origin>,
) {
    let mut callees = Vec::new();
    callee_origins(host, path, flow, &call.callee, &mut callees);
    for callee in &callees {
        match callee {
            Origin::Node(callee_path, callee_flow, node)
                if !call.is_new
                    && callee_flow.nodes[*node as usize].kind == FlowNodeKind::Function =>
            {
                if let Some(ty) = callee_flow.return_types.get(node) {
                    declared_origins(host, callee_path, callee_flow, ty, None, out);
                }
            }
            Origin::Type(type_path, type_flow, decl) => {
                let decl = &type_flow.type_decls[*decl as usize];
                let signatures = if call.is_new {
                    &decl.constructs
                } else {
                    &decl.calls
                };
                if let Some(ty) = agreed(signatures) {
                    declared_origins(host, type_path, type_flow, &ty, None, out);
                }
            }
            Origin::Signature {
                path: member_path,
                flow: member_flow,
                decl,
                member,
                this,
            } if !call.is_new => {
                let member = &member_flow.type_decls[*decl as usize].members[*member as usize];
                if let Some(ty) = &member.ty {
                    declared_origins(host, member_path, member_flow, ty, Some(this), out);
                }
            }
            _ => {}
        }
    }
}

/// The return type every signature agrees on. Overloads that return
/// different types, called without picking one, are not known.
fn agreed(signatures: &[(ByteRange, Option<DeclaredType>)]) -> Option<DeclaredType> {
    let (_, first) = signatures.first()?;
    let first = first.as_ref()?;
    signatures
        .iter()
        .all(|(_, ty)| ty.as_ref() == Some(first))
        .then(|| first.clone())
}

/// A member declared on a type (not inherited): a method gives its
/// signature, a property the values of its type. True when one is declared.
#[allow(clippy::too_many_arguments)]
fn declared_member_here(
    host: &dyn FlowHost,
    this: &Origin,
    path: &Path,
    flow: &Arc<FileFlow>,
    decl: u32,
    property: &str,
    is_static: bool,
    out: &mut Vec<Origin>,
) -> bool {
    let mut declared = false;
    for (index, member) in flow.type_decls[decl as usize].members.iter().enumerate() {
        if &*member.name != property || member.is_static != is_static {
            continue;
        }
        declared = true;
        if member.kind == language_core::SymbolKind::Method {
            out.push(Origin::Signature {
                path: path.to_path_buf(),
                flow: Arc::clone(flow),
                decl,
                member: index as u32,
                this: Box::new(this.clone()),
            });
        } else if let Some(ty) = &member.ty {
            declared_origins(host, path, flow, ty, Some(this), out);
        }
    }
    declared
}

/// A member of a value of a declared type, else of the types it extends.
#[allow(clippy::too_many_arguments)]
fn type_member(
    host: &dyn FlowHost,
    this: &Origin,
    path: &Path,
    flow: &Arc<FileFlow>,
    decl: u32,
    property: &str,
    depth: u32,
    out: &mut Vec<Origin>,
) {
    if declared_member_here(host, this, path, flow, decl, property, false, out)
        || depth >= MAX_CLASS_DEPTH
    {
        return;
    }
    for name in flow.type_decls[decl as usize].extends.clone() {
        for (parent_path, parent_flow, parent) in type_decls_of(host, path, flow, name, 0) {
            match parent_flow.type_decls[parent as usize].class_node {
                Some(class) => class_signature(
                    host,
                    this,
                    &parent_path,
                    &parent_flow,
                    class,
                    property,
                    depth + 1,
                    out,
                ),
                None => type_member(
                    host,
                    this,
                    &parent_path,
                    &parent_flow,
                    parent,
                    property,
                    depth + 1,
                    out,
                ),
            }
        }
    }
}

/// A class member with no body to run (a `declare class` or `.d.ts`
/// method, a field with only a type), else the nearest up its `extends`
/// chain. Used when no method or field value was found.
#[allow(clippy::too_many_arguments)]
fn class_signature(
    host: &dyn FlowHost,
    this: &Origin,
    path: &Path,
    flow: &Arc<FileFlow>,
    class: u32,
    property: &str,
    depth: u32,
    out: &mut Vec<Origin>,
) {
    if let Some(&decl) = flow.class_types.get(&class) {
        if declared_member_here(host, this, path, flow, decl, property, false, out) {
            return;
        }
    }
    if depth >= MAX_CLASS_DEPTH {
        return;
    }
    for (parent_path, parent_flow, parent) in parent_classes(host, path, flow, class) {
        class_signature(
            host,
            this,
            &parent_path,
            &parent_flow,
            parent,
            property,
            depth + 1,
            out,
        );
    }
}

/// The declared members a property access names on a declared type, else
/// on the types it extends.
fn type_definition(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    decl: u32,
    name: &str,
    depth: u32,
    found: &mut Vec<SymbolLocation>,
) {
    let start = found.len();
    for member in &flow.type_decls[decl as usize].members {
        if &*member.name == name && !member.is_static {
            found.push(SymbolLocation::new(
                path.to_path_buf(),
                member.name_range,
                member.kind,
                name.to_string(),
            ));
        }
    }
    if found.len() > start || depth >= MAX_CLASS_DEPTH {
        return;
    }
    for parent in flow.type_decls[decl as usize].extends.clone() {
        for (parent_path, parent_flow, parent) in type_decls_of(host, path, flow, parent, 0) {
            match parent_flow.type_decls[parent as usize].class_node {
                Some(class) => MemberLookup::new(host, name, false, found).visit(
                    &parent_path,
                    &parent_flow,
                    class,
                    depth + 1,
                ),
                None => type_definition(
                    host,
                    &parent_path,
                    &parent_flow,
                    parent,
                    name,
                    depth + 1,
                    found,
                ),
            }
        }
    }
}

/// The declarations a member call lands on when it calls no workspace
/// function: a method signature, a `declare class` or `.d.ts` method.
/// (file, declaration, name). Nothing runs there, so a callees walk stops
/// at them. A plain call of a `declare function` or a call signature gets
/// no edge: it has no member, and no body.
fn declared_targets(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
) -> Vec<(PathBuf, ByteRange, Option<Name>)> {
    if call.is_jsx
        || call.is_new
        || !matches!(call.callee, CalleeFact::Member { .. })
        || flow.registry_member_calls.contains_key(&call.range)
    {
        return Vec::new();
    }
    let mut callees = Vec::new();
    callee_origins(host, path, flow, &call.callee, &mut callees);
    let mut found = Vec::new();
    for callee in callees {
        if let Origin::Signature {
            path,
            flow,
            decl,
            member,
            ..
        } = callee
        {
            let member = &flow.type_decls[decl as usize].members[member as usize];
            found.push((path, member.range, Some(Name::clone(&member.name))));
        }
    }
    found.sort_by(|a, b| (&a.0, a.1.start, a.1.end).cmp(&(&b.0, b.1.start, b.1.end)));
    found.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    found
}

/// Non-syntactic hops through returned values (factories, aliases, etc.).
const MAX_RETURN_DEPTH: usize = 8;
/// Absolute stack bound even when following a chain of explicit receivers.
const MAX_CHAIN_DEPTH: usize = 32;

type ReturnKey = (PathBuf, u32, Option<ReceiverContext>);

struct ReturnFrame {
    key: ReturnKey,
    non_chain_depth: usize,
}

thread_local! {
    /// The calls returned_origins is resolving, on this thread.
    static RETURNS_IN_PROGRESS: std::cell::RefCell<Vec<ReturnFrame>> =
        const { std::cell::RefCell::new(Vec::new()) };
    /// The targets of the calls returned_origins resolved in the walk under
    /// way on this thread.
    static RETURN_TARGETS: std::cell::RefCell<HashMap<ReturnKey, Vec<Invocation>>> =
        std::cell::RefCell::new(HashMap::new());
    /// The declared results also resolve the receiver in a fresh walk.
    static RETURN_DECLARATIONS: std::cell::RefCell<HashMap<ReturnKey, Vec<Origin>>> =
        std::cell::RefCell::new(HashMap::new());
}

/// The values a call may return: the return values of the workspace
/// functions it calls (`const [s, setS] = createSignal()`).
fn returned_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call_node: u32,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let Some(&call) = flow.call_by_node.get(&call_node) else {
        return;
    };
    let call = &flow.calls[call as usize];
    if call.is_jsx {
        return;
    }
    // f.bind(…) retains the function and the argument sites. A method named
    // bind on an ordinary object still goes through normal call resolution.
    if let Some(object) = bind_receiver(host, flow, call) {
        let mut found = Vec::new();
        seen.branch(|seen| origins(host, path, flow, object, seen, &mut found));
        let before = out.len();
        out.extend(
            found
                .into_iter()
                .filter_map(|origin| bind_origin(origin, path, call)),
        );
        if out.len() != before {
            return;
        }
    }
    // Resolving the call starts a fresh receiver walk, which can come back
    // here through chains of factories or construct signatures. Don't
    // reenter a call on the stack. A receiver that is itself a call,
    // `x.f().g()`, walks strictly into the source expression; give those
    // links their own budget without deepening general return searches.
    let key = (
        path.to_path_buf(),
        call_node,
        ReceiverContext::current(path, call.function),
    );
    let entered = RETURNS_IN_PROGRESS.with(|calls| {
        let mut calls = calls.borrow_mut();
        let mut non_chain_depth = calls.last().map_or(1, |parent| parent.non_chain_depth + 1);
        if host.fluent_receiver_chains() {
            if let Some(parent) = calls.last().filter(|parent| parent.key.0 == path) {
                if let Some(&id) = flow.call_by_node.get(&parent.key.1) {
                    if matches!(
                        flow.calls[id as usize].callee,
                        CalleeFact::Member { object, .. } if object == call_node
                    ) {
                        non_chain_depth = parent.non_chain_depth;
                    }
                }
            }
        }
        if non_chain_depth > MAX_RETURN_DEPTH
            || calls.len() >= MAX_CHAIN_DEPTH
            || calls.iter().any(|frame| frame.key == key)
        {
            false
        } else {
            calls.push(ReturnFrame {
                key: key.clone(),
                non_chain_depth,
            });
            true
        }
    });
    if !entered {
        return;
    }
    // A call met again in the same walk is not resolved again: `q = q.where(…)`
    // written n times makes each of those calls reach the n others, and
    // resolving them anew every time is n^MAX_RETURN_DEPTH walks.
    let targets = if call.is_new {
        // `new C()` of a workspace class is handled where its members are
        // looked up; a construct signature says what other `new`s make.
        Vec::new()
    } else {
        let known = RETURN_TARGETS.with(|known| known.borrow().get(&key).cloned());
        match known {
            Some(targets) => targets,
            None => {
                let targets = invocations(host, path, flow, call, true);
                RETURN_TARGETS
                    .with(|known| known.borrow_mut().insert(key.clone(), targets.clone()));
                targets
            }
        }
    };
    for invocation in targets {
        let (target_path, target, _, bound, argument_mode) = &invocation;
        let Some(target_flow) = host.flow(target_path) else {
            continue;
        };
        let _receiver =
            ReceiverContext::of_invocation(host, path, flow, call, &target_flow, &invocation)
                .map(ReceiverContext::enter);
        let function_node = target_flow.functions[*target as usize].node;
        if let Some(&position) = target_flow.instance_return_parameters.get(&function_node) {
            // `make(Subclass)` returns a Subclass, not an instance of T's
            // upper bound. Use the actual argument at this invocation.
            let target = crate::summary::Target {
                path: target_path.clone(),
                flow: Arc::clone(&target_flow),
                function: *target,
                via: invocation.2,
                bound: bound.args.clone(),
                mode: *argument_mode,
            };
            if let Some(landing) = crate::summary::Summaries::new(host).landing(flow, call, &target)
            {
                for (argument, lands) in landing.args {
                    if lands != crate::summary::Lands::Param(position) {
                        continue;
                    }
                    let mut classes = Vec::new();
                    origins(
                        host,
                        path,
                        flow,
                        argument,
                        &mut Visits::new(path),
                        &mut classes,
                    );
                    for class in classes {
                        if let Origin::Node(path, flow, node) = class {
                            if flow.nodes[node as usize].kind == FlowNodeKind::Class {
                                out.push(Origin::Instance(path, flow, node));
                            }
                        }
                    }
                }
            }
        }
        let mut returned: Vec<u32> = target_flow.in_edges[function_node as usize]
            .iter()
            .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
            .map(|(value, _)| *value)
            .collect();
        if host.refine_guarded_returns()
            && *argument_mode == ArgumentMode::Direct
            && bound.args.as_ref().is_some_and(Vec::is_empty)
            && call.arg_names.is_empty()
        {
            if let Some(guard) = target_flow.guarded_returns.get(&function_node) {
                let truthy = match call.args.get(guard.parameter) {
                    Some(argument) => flow.argument_truthiness.get(argument).copied(),
                    None => Some(false), // an omitted, non-defaulted parameter is undefined
                };
                if let Some(truthy) = truthy {
                    for value in &mut returned {
                        if *value == guard.expression {
                            *value = if truthy { guard.yes } else { guard.no };
                        }
                    }
                }
            }
        }
        // `def get_repo() -> Repo`: what the declared return type may be.
        if let Some(&declared) = target_flow.annotations.get(&function_node) {
            returned.push(declared);
        }
        instance_origins(host, target_path, &target_flow, function_node, seen, out);
        for value in returned {
            origins(host, target_path, &target_flow, value, seen, out);
        }
    }
    // Resolve call and construct signatures under the same bound and
    // memoization as value targets, or this route still repeats the walk.
    let declared = RETURN_DECLARATIONS.with(|known| known.borrow().get(&key).cloned());
    if let Some(declared) = declared {
        out.extend(declared);
    } else {
        let mut declared = Vec::new();
        declared_results(host, path, flow, call, &mut declared);
        out.extend(declared.iter().cloned());
        RETURN_DECLARATIONS.with(|known| known.borrow_mut().insert(key.clone(), declared));
    }
    let walk_done = RETURNS_IN_PROGRESS.with(|calls| {
        let mut calls = calls.borrow_mut();
        calls.pop();
        calls.is_empty()
    });
    // What a call resolves to inside a walk depends on the calls that walk
    // is in the middle of, so the targets are only kept for that walk.
    if walk_done {
        RETURN_TARGETS.with(|known| known.borrow_mut().clear());
        RETURN_DECLARATIONS.with(|known| known.borrow_mut().clear());
    }
}

/// What a CommonJS module exports: `module.exports` as a whole (name
/// None), or one property of it (`exports.f = …`, `module.exports = { f }`).
fn commonjs_export(
    host: &dyn FlowHost,
    from: &Path,
    specifier: &str,
    name: Option<&str>,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let Some(target) = host.module_path(from, specifier) else {
        return;
    };
    let Some(flow) = host.flow(&target) else {
        return;
    };
    let mut whole = Vec::new();
    for (export, value) in &flow.commonjs_exports {
        match (name, export) {
            (_, None) => whole.push(*value),
            (Some(name), Some(export)) if name == export => {
                origins(host, &target, &flow, *value, seen, out);
            }
            _ => {}
        }
    }
    match name {
        None => {
            for value in whole {
                origins(host, &target, &flow, value, seen, out);
            }
        }
        Some(name) => {
            let mut bases = Vec::new();
            for value in whole {
                origins(host, &target, &flow, value, seen, &mut bases);
            }
            for base in &bases {
                member_origins(host, base, name, seen, out);
            }
        }
    }
}

/// Origins of a declaration in another file: its binding, or, for an export
/// site with no name (export default () => {}), the values written there.
fn origins_at(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let Some(flow) = host.flow(path) else {
        return;
    };
    if let Some(module) = flow.namespace_reexports.get(&range) {
        out.push(Origin::Namespace(path.to_path_buf(), module.clone()));
        return;
    }
    if let Some(node) = flow.exact(range) {
        origins(host, path, &flow, node, seen, out);
        return;
    }
    // A typed binding's symbol span is `name: Type`, wider than the name
    // the flow graph keeps. The name is the binding; the initializer sits
    // outside that span, so it is reached by following the binding.
    let inside: Vec<(u32, ByteRange)> = flow
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            n.range.is_within(&range)
                && (n.binding
                    || matches!(
                        n.kind,
                        FlowNodeKind::Function | FlowNodeKind::Class | FlowNodeKind::Object
                    ))
        })
        .map(|(index, n)| (index as u32, n.range))
        .collect();
    for (index, node_range) in &inside {
        let nested = inside
            .iter()
            .any(|(other, outer)| other != index && node_range.is_within(outer));
        if !nested {
            origins(host, path, &flow, *index, seen, out);
        }
    }
}

fn method_of(flow: &FileFlow, class_node: u32, name: &str) -> Option<u32> {
    flow.class_methods
        .get(&class_node)?
        .iter()
        .find(|(method, _)| &**method == name)
        .map(|(_, function)| *function)
}

/// The values stored in a class field by its initializer.
/// Values assigned to `this.name` in a method of `class_node`.
///
/// The write is its own member node (`this.#box ||= make()`), not the field
/// declaration, so a read of the same private (or instance) field does not
/// see the store unless this is asked.
fn this_member_stores(flow: &FileFlow, class_node: u32, property: &str) -> Vec<u32> {
    // A store on `this` sits inside a method of the class, so only the nodes
    // inside its methods can be one: no need to look through the whole file.
    let mut members: Vec<u32> = flow
        .functions
        .iter()
        .filter(|function| function.class_node == Some(class_node))
        .flat_map(|function| flow.nodes_within(function.range))
        .filter(|&index| {
            let node = &flow.nodes[index as usize];
            node.kind == FlowNodeKind::Member && node.name.as_deref() == Some(property)
        })
        .collect();
    members.sort_unstable();
    members.dedup();
    let mut values = Vec::new();
    for index in members {
        let index = index as usize;
        let Some(object) = flow.in_edges[index]
            .iter()
            .find(|(_, edge)| *edge == FlowEdgeKind::Property)
            .map(|(source, _)| *source)
        else {
            continue;
        };
        let object = &flow.nodes[object as usize];
        if object.kind != FlowNodeKind::This || flow.class_of(object.function) != Some(class_node) {
            continue;
        }
        values.extend(
            flow.in_edges[index]
                .iter()
                .filter(|(_, edge)| *edge == FlowEdgeKind::Store)
                .map(|(value, _)| *value),
        );
    }
    values
}

fn field_values(flow: &FileFlow, class_node: u32, name: &str) -> Vec<u32> {
    flow.class_fields
        .get(&class_node)
        .into_iter()
        .flatten()
        .filter(|(field, _)| &**field == name)
        .flat_map(|(_, node)| {
            flow.in_edges[*node as usize]
                .iter()
                .filter(|(_, edge)| *edge == FlowEdgeKind::Store)
                .map(|(value, _)| *value)
                .chain(flow.annotations.get(node).copied())
        })
        .collect()
}

/// The workspace functions a value may be (through aliases and imports).
pub fn functions_from(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Vec<(PathBuf, u32)> {
    let mut found = Vec::new();
    origins(host, path, flow, node, &mut Visits::new(path), &mut found);
    let mut functions = Vec::new();
    for origin in &found {
        if is_function(origin) {
            functions_of(host, origin, &mut functions);
        }
    }
    functions
}

/// Classes deeper than this in an `extends` chain are not looked at.
const MAX_CLASS_DEPTH: u32 = 16;

/// The classes a class extends (`class A extends B`), through local aliases
/// and imports. Empty for `extends mixin(B)` and other expressions.
fn parent_classes(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class_node: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let Some(&parent) = flow.class_extends.get(&class_node) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    origins(host, path, flow, parent, &mut Visits::new(path), &mut found);
    found
        .into_iter()
        .filter_map(|origin| match origin {
            Origin::Node(path, flow, node)
                if flow.nodes[node as usize].kind == FlowNodeKind::Class =>
            {
                Some((path, flow, node))
            }
            _ => None,
        })
        .collect()
}

/// A class's constructor, or the nearest one up its `extends` chain.
fn constructor_of(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class_node: u32,
    depth: u32,
    out: &mut Vec<(PathBuf, u32)>,
) {
    // `__init__` is Python's constructor.
    if let Some(function) = method_of(flow, class_node, "constructor")
        .or_else(|| method_of(flow, class_node, "__init__"))
    {
        out.push((path.to_path_buf(), function));
        return;
    }
    if depth >= MAX_CLASS_DEPTH {
        return;
    }
    for (parent_path, parent_flow, parent) in parent_classes(host, path, flow, class_node) {
        constructor_of(host, &parent_path, &parent_flow, parent, depth + 1, out);
    }
}

/// The functions an origin stands for when it is called.
fn functions_of(host: &dyn FlowHost, origin: &Origin, out: &mut Vec<(PathBuf, u32)>) {
    if let Origin::Bound(origin, _) = origin {
        functions_of(host, origin, out);
        return;
    }
    let Origin::Node(path, flow, node) = origin else {
        return;
    };
    match flow.nodes[*node as usize].kind {
        FlowNodeKind::Function => {
            if let Some(function) = flow.fn_by_node.get(node) {
                out.push((path.clone(), *function));
            }
        }
        FlowNodeKind::Class => constructor_of(host, path, flow, *node, 0, out),
        _ => {}
    }
}

fn is_function(origin: &Origin) -> bool {
    match origin {
        Origin::Bound(origin, _) => is_function(origin),
        Origin::Node(_, flow, node) => flow.nodes[*node as usize].kind == FlowNodeKind::Function,
        _ => false,
    }
}

fn bind_origin(origin: Origin, path: &Path, call: &CallFact) -> Option<Origin> {
    let (value, mut bound) = match origin {
        Origin::Bound(value, earlier) => (value, earlier),
        origin if is_function(&origin) || is_class(&origin) => (
            Box::new(origin),
            BoundCall {
                receiver: ArgumentMode::Call.receiver(call).map(|node| ArgumentSite {
                    path: path.to_path_buf(),
                    node,
                }),
                ..BoundCall::default()
            },
        ),
        _ => return None,
    };
    bound.args = bound
        .args
        .filter(|_| call.arg_names.is_empty())
        .map(|mut args| {
            args.extend(call.args.iter().skip(1).map(|&node| ArgumentSite {
                path: path.to_path_buf(),
                node,
            }));
            args
        });
    Some(Origin::Bound(value, bound))
}

fn is_class(origin: &Origin) -> bool {
    match origin {
        Origin::Bound(value, _) => is_class(value),
        Origin::Node(_, flow, node) => flow.nodes[*node as usize].kind == FlowNodeKind::Class,
        _ => false,
    }
}

fn projected_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    keys: &[impl AsRef<str>],
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let mut bases = Vec::new();
    origins(host, path, flow, node, seen, &mut bases);
    let mut projected = Vec::new();
    for (index, key) in keys.iter().enumerate() {
        let key = key.as_ref();
        if index == 0 {
            let argument = ArgumentSite {
                path: path.to_path_buf(),
                node,
            };
            if let Some(owner) = crate::inputs::ObjectOwner::from_argument(host, &argument) {
                for store in crate::inputs::object_stores(host, &owner, key) {
                    if let Some(store_flow) = host.flow(&store.path) {
                        origins(
                            host,
                            &store.path,
                            &store_flow,
                            store.node,
                            seen,
                            &mut projected,
                        );
                    }
                }
            }
        }
        for base in &bases {
            if let Origin::Node(_, flow, node) = base {
                if flow.open_objects.contains(node) && !flow.object_copies.contains_key(node) {
                    continue;
                }
            }
            member_origins(host, base, key, seen, &mut projected);
        }
        std::mem::swap(&mut bases, &mut projected);
        projected.clear();
    }
    out.extend(bases);
}

/// Bindings this value was assigned to in this file (`const JWT = obj`,
/// `const J = JWT`). A property stored on one of them is a property of the
/// value.
fn bindings_holding(flow: &FileFlow, start: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = vec![start];
    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        if flow.nodes[current as usize].binding {
            found.push(current);
        }
        for &(next, edge) in &flow.out_edges[current as usize] {
            if matches!(
                edge,
                FlowEdgeKind::Assign | FlowEdgeKind::Read | FlowEdgeKind::Alias
            ) {
                stack.push(next);
            }
        }
    }
    found
}

/// The binding a member expression's object reads (`JWT` in `JWT.sign`,
/// through `(JWT)` and `JWT!`).
fn binding_of_member_object(flow: &FileFlow, object: u32) -> Option<u32> {
    let mut current = object;
    let mut seen = HashSet::new();
    loop {
        if !seen.insert(current) {
            return None;
        }
        for &(source, edge) in &flow.in_edges[current as usize] {
            if edge == FlowEdgeKind::Read && flow.nodes[source as usize].binding {
                return Some(source);
            }
        }
        current = flow.in_edges[current as usize]
            .iter()
            .find(|(_, edge)| *edge == FlowEdgeKind::Alias)
            .map(|(source, _)| *source)?;
    }
}

/// Values assigned to `binding.property` (`JWT.sign = fn`).
fn append_stored(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    binding: u32,
    property: &str,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    let Some(stores) = flow.binding_stores.get(&binding) else {
        return;
    };
    let values = stores
        .iter()
        .filter(|(name, _)| &**name == property)
        .map(|(_, value)| *value);
    for value in values {
        origins(host, path, flow, value, seen, out);
    }
}

/// The values origin.property may be: a namespace or module export, an
/// object literal member, a class's method or static field, or the method
/// of an instance made with `new`.
fn member_origins(
    host: &dyn FlowHost,
    origin: &Origin,
    property: &str,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    match origin {
        Origin::Instance(path, flow, class) => {
            let before = out.len();
            descriptor_member(host, path, flow, *class, property, seen, out);
            class_member(path, flow, *class, property, host, seen, out);
            if out.len() == before {
                class_signature(host, origin, path, flow, *class, property, 0, out);
            }
        }
        Origin::Type(path, flow, decl) => {
            type_member(host, origin, path, flow, *decl, property, 0, out);
        }
        Origin::Signature { .. } => {}
        Origin::Bound(_, _) => {}
        Origin::Parameter(path, flow, node) => with_parameter_projection(|| {
            for input in parameter_inputs(host, path, flow, *node) {
                if let Some(input_flow) = host.flow(&input.path) {
                    seen.branch(|seen| {
                        projected_origins(
                            host,
                            &input.path,
                            &input_flow,
                            input.node,
                            &[property],
                            seen,
                            out,
                        );
                    });
                }
            }
        }),
        Origin::BoundEntries(path, flow, node) => {
            let Some(map) = flow.bound_entries.get(node) else {
                return;
            };
            let Some(call) = flow.call_by_node.get(&map.bind) else {
                return;
            };
            let mut found = Vec::new();
            seen.branch(|seen| match &map.source {
                BoundEntriesSource::Namespace(module) => {
                    if let Some((target, range)) = host.resolve_import(path, module, property) {
                        origins_at(host, &target, range, seen, &mut found);
                    }
                }
                BoundEntriesSource::Object(object) => {
                    if let Some(value) = object_entry(flow, *object, property) {
                        origins(host, path, flow, value, seen, &mut found);
                    }
                }
            });
            out.extend(
                found
                    .into_iter()
                    .filter_map(|origin| bind_origin(origin, path, &flow.calls[*call as usize])),
            );
        }
        Origin::Namespace(from, specifier) => {
            if let Some((target, range)) = host.resolve_import(from, specifier, property) {
                origins_at(host, &target, range, seen, out);
            } else if let Some(submodule) = host.submodule(from, specifier, property) {
                out.push(Origin::Namespace(from.clone(), submodule));
            } else {
                commonjs_export(host, from, specifier, Some(property), seen, out);
            }
        }
        Origin::Node(path, flow, node) if flow.object_copies.contains_key(node) => {
            if let Some(value) = crate::aggregates::copied_member(flow, *node, property) {
                origins(host, path, flow, value, seen, out);
            }
            return;
        }
        Origin::Node(path, flow, node) => match flow.nodes[*node as usize].kind {
            FlowNodeKind::Object => {
                descriptor_member(host, path, flow, *node, property, seen, out);
                let member = flow
                    .object_members
                    .get(node)
                    .and_then(|members| members.iter().rev().find(|(name, _)| &**name == property));
                if let Some((_, value)) = member {
                    let accessor = flow
                        .fn_by_node
                        .get(value)
                        .and_then(|f| flow.functions[*f as usize].accessor);
                    accessor_or_value(host, path, flow, *value, accessor, seen, out);
                }
            }
            FlowNodeKind::Class => class_member(path, flow, *node, property, host, seen, out),
            // new C().method()
            FlowNodeKind::Call => {
                // `new C()`, or `C()` where calling a class makes an
                // instance (Python): only class origins are used below.
                let constructed = flow
                    .call_by_node
                    .get(node)
                    .map(|call| &flow.calls[*call as usize])
                    .filter(|call| !call.is_jsx);
                if let Some(CallFact {
                    callee: CalleeFact::Node(callee),
                    ..
                }) = constructed
                {
                    let mut classes = Vec::new();
                    origins(host, path, flow, *callee, seen, &mut classes);
                    for class in &classes {
                        if let Origin::Node(class_path, class_flow, class_node) = class {
                            if class_flow.nodes[*class_node as usize].kind == FlowNodeKind::Class {
                                let before = out.len();
                                if constructed.is_some_and(|call| call.is_new) {
                                    descriptor_member(
                                        host,
                                        class_path,
                                        class_flow,
                                        *class_node,
                                        property,
                                        seen,
                                        out,
                                    );
                                }
                                class_member(
                                    class_path,
                                    class_flow,
                                    *class_node,
                                    property,
                                    host,
                                    seen,
                                    out,
                                );
                                if out.len() == before {
                                    let this = Origin::Instance(
                                        class_path.clone(),
                                        Arc::clone(class_flow),
                                        *class_node,
                                    );
                                    class_signature(
                                        host,
                                        &this,
                                        class_path,
                                        class_flow,
                                        *class_node,
                                        property,
                                        0,
                                        out,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        },
    }
    // `const JWT = {}; JWT.sign = fn` and `class JWT {}; JWT.sign = fn`:
    // the function is not a member of the literal or the class. It is stored
    // on a binding that holds this value. Walk to those bindings only when
    // some binding in the file stores this property.
    if let Origin::Node(path, flow, node) = origin {
        let stored = flow
            .binding_stores
            .values()
            .flatten()
            .any(|(name, _)| &**name == property);
        if stored {
            for binding in bindings_holding(flow, *node) {
                append_stored(host, path, flow, binding, property, seen, out);
            }
        }
    }
}

pub(crate) fn object_entry(flow: &FileFlow, object: u32, property: &str) -> Option<u32> {
    flow.object_members
        .get(&object)?
        .iter()
        .rev()
        .find_map(|(name, value)| (&**name == property).then_some(*value))
}

/// The unique declared member a property access points at. Unlike callee
/// resolution, this stops at the declaration, even for a field without a
/// value, a getter, or a field whose value is another function.
pub fn member_definition(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    access: &MemberAccess,
) -> Option<SymbolLocation> {
    let _receiver =
        ReceiverContext::for_query(host, path, access.range).map(ReceiverContext::enter);
    let owners = if access.name.starts_with('#') {
        receiver::lexical(|| member_owners(host, path, flow, access.receiver))
    } else {
        member_owners(host, path, flow, access.receiver)
    };
    let mut found = declarations_on(host, &owners.owners, &access.name);
    for (path, flow, decl) in owners.types {
        type_definition(host, &path, &flow, decl, &access.name, 0, &mut found);
    }
    sort_declarations(&mut found);
    if found.len() == 1 {
        found.pop()
    } else {
        None
    }
}

/// A class (its instances, or the class itself when `is_static`) or an
/// object literal whose members an access may read.
#[derive(Clone)]
pub(crate) struct Owner {
    pub path: PathBuf,
    pub flow: Arc<FileFlow>,
    pub node: u32,
    pub is_static: bool,
}

/// What a receiver may be, as member owners.
pub(crate) struct Owners {
    pub owners: Vec<Owner>,
    types: Vec<(PathBuf, Arc<FileFlow>, u32)>,
    /// Some origin of the receiver is not an owner (a function, an array, a
    /// namespace, a call with no workspace callee): the owners may not be
    /// all it is.
    pub partial: bool,
}

/// The classes, instances and object literals a receiver may be.
pub(crate) fn member_owners(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    receiver: u32,
) -> Owners {
    collect_member_owners(host, path, flow, receiver, false)
}

fn collect_member_owners(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    receiver: u32,
    distinguish_class: bool,
) -> Owners {
    let mut receivers = Vec::new();
    origins(
        host,
        path,
        flow,
        receiver,
        &mut Visits::new(path),
        &mut receivers,
    );
    let mut owners = Vec::new();
    let mut types = Vec::new();
    let mut partial = receivers.is_empty();
    for origin in receivers {
        match origin {
            Origin::Instance(path, flow, class) => owners.push(Owner {
                path,
                flow,
                node: class,
                is_static: false,
            }),
            Origin::Node(path, flow, node) => match flow.nodes[node as usize].kind {
                FlowNodeKind::Class | FlowNodeKind::Object => {
                    // Python reaches a class through `self` and annotations
                    // (`repo: Repo`), meaning its instances; and an instance
                    // reads the class's attributes. One slot either way.
                    let is_static = flow.nodes[node as usize].kind == FlowNodeKind::Class
                        && (distinguish_class || !flow.bound_self);
                    owners.push(Owner {
                        path,
                        flow,
                        node,
                        is_static,
                    });
                }
                FlowNodeKind::Call => {
                    let Some(call) = flow
                        .call_by_node
                        .get(&node)
                        .map(|i| &flow.calls[*i as usize])
                    else {
                        partial = true;
                        continue;
                    };
                    let mut classes = Vec::new();
                    callee_origins(host, &path, &flow, &call.callee, &mut classes);
                    let is_class = |origin: &Origin| matches!(origin, Origin::Node(_, f, n) if f.nodes[*n as usize].kind == FlowNodeKind::Class);
                    // Python's `Repo()` is `new Repo()`: a call whose callee
                    // is only ever a class makes an instance of it.
                    let class_call = !classes.is_empty() && classes.iter().all(is_class);
                    if !call.is_new && !class_call {
                        // What the callees return is among the origins
                        // already; a call with none is unknown.
                        if call_targets(host, &path, &flow, call).is_empty() {
                            partial = true;
                        }
                        continue;
                    }
                    let before = owners.len();
                    for class in classes {
                        if let Origin::Node(path, flow, node) = class {
                            if flow.nodes[node as usize].kind == FlowNodeKind::Class {
                                owners.push(Owner {
                                    path,
                                    flow,
                                    node,
                                    is_static: false,
                                });
                            }
                        }
                    }
                    partial |= owners.len() == before;
                }
                _ => partial = true,
            },
            Origin::Type(path, flow, decl) => {
                types.push((path, flow, decl));
                partial = true;
            }
            Origin::Parameter(_, flow, node) if flow.value_types.contains_key(&node) => {}
            Origin::Namespace(_, _)
            | Origin::Signature { .. }
            | Origin::Parameter(..)
            | Origin::BoundEntries(..)
            | Origin::Bound(..) => partial = true,
        }
    }
    Owners {
        owners,
        types,
        partial,
    }
}

/// The declarations of `name` on the owners (up their `extends` chains),
/// sorted and without duplicates.
fn declarations_on(host: &dyn FlowHost, owners: &[Owner], name: &str) -> Vec<SymbolLocation> {
    let mut found = Vec::new();
    for owner in owners {
        MemberLookup::new(host, name, owner.is_static, &mut found).visit(
            &owner.path,
            &owner.flow,
            owner.node,
            0,
        );
    }
    sort_declarations(&mut found);
    found
}

fn sort_declarations(found: &mut Vec<SymbolLocation>) {
    found.sort_unstable_by(|a, b| {
        (&a.file_path, a.range.start, a.range.end).cmp(&(&b.file_path, b.range.start, b.range.end))
    });
    found.dedup();
}

/// Which member slot a property access reads or writes, when that is
/// certain. Two accesses with equal keys read and write the same slot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MemberKey {
    /// The member's one declaration: file and the range of its name.
    Declared(PathBuf, ByteRange),
    /// A member declared nowhere, on exactly one owner (`this.p = v` in a
    /// plain JavaScript constructor): the owner's file and node.
    Undeclared {
        path: PathBuf,
        owner: u32,
        is_static: bool,
        name: Name,
    },
}

/// The member key of `receiver.name`, or None when the receiver may be
/// something unknown, may be several owners, or the name is a method or
/// accessor (code that runs, not a slot holding a value). See
/// `PROPERTY_FLOW.md`.
pub(crate) fn member_key(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    receiver: u32,
    name: &Name,
) -> Option<MemberKey> {
    let owners = || member_owners(host, path, flow, receiver);
    let Owners {
        owners, partial, ..
    } = if name.starts_with('#') {
        receiver::lexical(owners)
    } else {
        owners()
    };
    if partial || owners.is_empty() {
        return None;
    }
    let mut found = declarations_on(host, &owners, name);
    match found.len() {
        0 => {
            let first = &owners[0];
            let same = owners.iter().all(|o| {
                o.path == first.path && o.node == first.node && o.is_static == first.is_static
            });
            if !same {
                return None;
            }
            let (path, owner) = writing_class(host, &first.path, &first.flow, first.node, name)?;
            Some(MemberKey::Undeclared {
                path,
                owner,
                is_static: first.is_static,
                name: Arc::clone(name),
            })
        }
        1 => {
            let decl = found.pop()?;
            if decl.kind == language_core::SymbolKind::Method {
                return None;
            }
            Some(MemberKey::Declared(decl.file_path, decl.range))
        }
        _ => None,
    }
}

/// The class an undeclared member `name` of `class` lives on: the
/// nearest one up the `extends` chain that writes it (`self.p = v` in one
/// of its methods, a class attribute), else `class` itself. None when the
/// nearest class that has `name` has it as a method: code, not a slot.
fn writing_class(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class: u32,
    name: &str,
) -> Option<(PathBuf, u32)> {
    let mut current = (path.to_path_buf(), Arc::clone(flow), class);
    for _ in 0..MAX_CLASS_DEPTH {
        let (path, flow, class) = &current;
        if method_of(flow, *class, name).is_some() {
            return None;
        }
        let writes = flow
            .class_fields
            .get(class)
            .is_some_and(|fields| fields.iter().any(|(field, _)| &**field == name));
        if writes {
            return Some((path.clone(), *class));
        }
        match parent_classes(host, path, flow, *class).into_iter().next() {
            Some(parent) => current = parent,
            None => break,
        }
    }
    Some((path.to_path_buf(), class))
}

fn callee_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    callee: &CalleeFact,
    out: &mut Vec<Origin>,
) {
    let mut seen = Visits::new(path);
    match callee {
        CalleeFact::Node(node) => origins(host, path, flow, *node, &mut seen, out),
        CalleeFact::Member { object, property } => {
            let mut bases = Vec::new();
            origins(host, path, flow, *object, &mut seen, &mut bases);
            for base in &bases {
                member_origins(host, base, property, &mut seen, out);
            }
        }
    }
}

struct MemberLookup<'a> {
    host: &'a dyn FlowHost,
    name: &'a str,
    is_static: bool,
    found: &'a mut Vec<SymbolLocation>,
}

impl<'a> MemberLookup<'a> {
    fn new(
        host: &'a dyn FlowHost,
        name: &'a str,
        is_static: bool,
        found: &'a mut Vec<SymbolLocation>,
    ) -> Self {
        Self {
            host,
            name,
            is_static,
            found,
        }
    }

    fn visit(&mut self, path: &Path, flow: &Arc<FileFlow>, owner: u32, depth: u32) {
        let start = self.found.len();
        // A getter/setter pair or overloads declare one member: the first
        // declaration stands for it.
        if let Some(decl) = flow
            .member_declarations
            .get(&owner)
            .into_iter()
            .flatten()
            .find(|decl| decl.is_static == self.is_static && &*decl.name == self.name)
        {
            self.found.push(SymbolLocation::new(
                path.to_path_buf(),
                decl.range,
                decl.kind,
                self.name.to_string(),
            ));
        }
        // A subclass's declaration shadows one with the same name.
        if self.found.len() == start && depth < MAX_CLASS_DEPTH {
            for (path, flow, parent) in parent_classes(self.host, path, flow, owner) {
                self.visit(&path, &flow, parent, depth + 1);
            }
        }
    }
}

/// What reading a member gives: a plain member's value, a getter's
/// return values, nothing for a setter.
fn accessor_or_value(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    value: u32,
    accessor: Option<Accessor>,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    match accessor {
        None => origins(host, path, flow, value, seen, out),
        Some(Accessor::Set) => {}
        Some(Accessor::Get) => {
            let returned: Vec<u32> = flow.in_edges[value as usize]
                .iter()
                .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
                .map(|(source, _)| *source)
                .collect();
            for source in returned {
                origins(host, path, flow, source, seen, out);
            }
        }
    }
}

/// Properties defined on an object literal or on a class's instances (not
/// the constructor). The descriptor may be installed on only some paths.
fn descriptor_member(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    owner: u32,
    property: &str,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    for (name, value) in flow.descriptor_values.get(&owner).into_iter().flatten() {
        if &**name == property {
            origins(host, path, flow, *value, seen, out);
        }
    }
}

/// A class's method, or the value of its field, else the nearest one up
/// its `extends` chain.
fn class_member(
    path: &Path,
    flow: &Arc<FileFlow>,
    class_node: u32,
    property: &str,
    host: &dyn FlowHost,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
) {
    class_member_at(path, flow, class_node, property, host, seen, out, 0);
}

#[allow(clippy::too_many_arguments)]
fn class_member_at(
    path: &Path,
    flow: &Arc<FileFlow>,
    class_node: u32,
    property: &str,
    host: &dyn FlowHost,
    seen: &mut Visits<'_>,
    out: &mut Vec<Origin>,
    depth: u32,
) {
    if let Some(function) = method_of(flow, class_node, property) {
        let fact = &flow.functions[function as usize];
        accessor_or_value(host, path, flow, fact.node, fact.accessor, seen, out);
        return;
    }
    let mut fields = field_values(flow, class_node, property);
    // `this.#box ||= make()` stores on the write, not on the field
    // declaration. A later `this.#box` is that same slot.
    fields.extend(this_member_stores(flow, class_node, property));
    let before = out.len();
    for (_, field) in flow
        .class_fields
        .get(&class_node)
        .into_iter()
        .flatten()
        .filter(|(name, _)| &**name == property)
    {
        instance_origins(host, path, flow, *field, seen, out);
    }
    if !fields.is_empty() || out.len() > before {
        for value in fields {
            origins(host, path, flow, value, seen, out);
        }
        return;
    }
    if depth >= MAX_CLASS_DEPTH {
        return;
    }
    for (parent_path, parent_flow, parent) in parent_classes(host, path, flow, class_node) {
        class_member_at(
            &parent_path,
            &parent_flow,
            parent,
            property,
            host,
            seen,
            out,
            depth + 1,
        );
    }
}

/// The functions origin.property(…) may call.
fn member_functions(
    host: &dyn FlowHost,
    origin: &Origin,
    property: &str,
    out: &mut Vec<(PathBuf, u32, BoundCall)>,
) {
    let mut found = Vec::new();
    let path = match origin {
        Origin::Node(path, ..)
        | Origin::Namespace(path, ..)
        | Origin::Instance(path, ..)
        | Origin::Parameter(path, ..)
        | Origin::BoundEntries(path, ..)
        | Origin::Type(path, ..) => path,
        Origin::Signature { .. } | Origin::Bound(..) => return,
    };
    member_origins(host, origin, property, &mut Visits::new(path), &mut found);
    for origin in &found {
        invocation_functions(host, origin, out);
    }
}

fn invocation_functions(
    host: &dyn FlowHost,
    origin: &Origin,
    out: &mut Vec<(PathBuf, u32, BoundCall)>,
) {
    let args = match origin {
        Origin::Bound(_, args) => args.clone(),
        _ => BoundCall::default(),
    };
    let mut functions = Vec::new();
    functions_of(host, origin, &mut functions);
    out.extend(
        functions
            .into_iter()
            .map(|(path, function)| (path, function, args.clone())),
    );
}

/// The workspace functions a call may call, without asking the type
/// checker (the callers table, which asks lazily: see [CallerIndex]).
fn call_targets_untyped(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    call_targets_with(host, path, flow, call, false)
}

/// The workspace functions a call may call.
pub fn call_targets(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    call_targets_with(host, path, flow, call, true)
}

fn call_targets_with(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    typed: bool,
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    let mut found = HashSet::new();
    invocations(host, path, flow, call, typed)
        .into_iter()
        .map(|(path, function, via, _, _)| (path, function, via))
        .filter(|target| found.insert(target.clone()))
        .collect()
}

pub(crate) fn invocations(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    typed: bool,
) -> Vec<Invocation> {
    if let Some(mut resolved) = host.resolve_call(path, flow, call) {
        resolved.dedup();
        return resolved
            .into_iter()
            .map(|(p, f, via)| (p, f, via, BoundCall::default(), ArgumentMode::Direct))
            .collect();
    }
    let mut functions = Vec::new();
    let mut seen = Visits::new(path);
    let registry_member = flow
        .registry_member_calls
        .get(&call.range)
        .copied()
        .map(CalleeFact::Node);
    let via = match registry_member.as_ref().unwrap_or(&call.callee) {
        CalleeFact::Member { object, property } => {
            let is_super = flow.super_nodes.contains(object);
            if is_super
                || (flow.nodes[*object as usize].kind == FlowNodeKind::This
                    && !flow.explicit_this.contains_key(object))
            {
                // this.m(): a method or function-valued field of the class or
                // its parents. super.m(): of its parents only.
                let mut found = Vec::new();
                if let Some(class) = flow.class_of(call.function) {
                    if is_super {
                        for (parent_path, parent_flow, parent) in
                            parent_classes(host, path, flow, class)
                        {
                            class_member(
                                &parent_path,
                                &parent_flow,
                                parent,
                                property,
                                host,
                                &mut seen,
                                &mut found,
                            );
                        }
                    } else if let Some((p, f, c)) = (!property.starts_with('#'))
                        .then(|| dynamic_this(host, path, flow, *object))
                        .flatten()
                    {
                        member_origins(
                            host,
                            &Origin::Instance(p, f, c),
                            property,
                            &mut seen,
                            &mut found,
                        );
                    } else {
                        if flow.class_receivers.get(object) == Some(&(class, false)) {
                            descriptor_member(
                                host, path, flow, class, property, &mut seen, &mut found,
                            );
                        }
                        class_member(path, flow, class, property, host, &mut seen, &mut found);
                    }
                }
                for origin in &found {
                    invocation_functions(host, origin, &mut functions);
                }
            } else {
                let mut found = Vec::new();
                origins(host, path, flow, *object, &mut seen, &mut found);
                for origin in &found {
                    if !matches!(origin, Origin::Parameter(..)) {
                        member_functions(host, origin, property, &mut functions);
                    }
                }
                if functions.is_empty() {
                    for origin in &found {
                        if matches!(origin, Origin::Parameter(..)) {
                            member_functions(host, origin, property, &mut functions);
                        }
                    }
                }
                // `JWT.sign = fn; JWT.sign()` when JWT's value has no member
                // of that name: an empty object, a class, or an import the
                // assignment is local to. The binding holds the store.
                if let Some(binding) = binding_of_member_object(flow, *object) {
                    let mut stored = Vec::new();
                    append_stored(
                        host,
                        path,
                        flow,
                        binding,
                        property,
                        &mut Visits::new(path),
                        &mut stored,
                    );
                    for origin in &stored {
                        invocation_functions(host, origin, &mut functions);
                    }
                }
                // f.call(this, …), f.apply(this, args): f.
                if functions.is_empty() && matches!(&**property, "call" | "apply") {
                    let mode = if &**property == "call" {
                        ArgumentMode::Call
                    } else {
                        ArgumentMode::Apply
                    };
                    let mut indirect = Vec::new();
                    for origin in &found {
                        let mut targets = Vec::new();
                        invocation_functions(host, origin, &mut targets);
                        let can_map = is_function(origin) && !matches!(origin, Origin::Bound(..));
                        indirect.extend(targets.into_iter().map(|(p, f, mut bound)| {
                            let (args, mode) = if !host.parameter_inputs() {
                                (bound, ArgumentMode::Direct)
                            } else if !can_map {
                                // `.call` cannot override a bound receiver. Keep
                                // existing graph targets without inventing flow.
                                bound.args = None;
                                (bound, ArgumentMode::Direct)
                            } else {
                                (bound, mode)
                            };
                            (p, f, CallEdgeKind::Method, args, mode)
                        }));
                    }
                    if !indirect.is_empty() && !call.is_jsx {
                        let mut seen_indirect = HashSet::new();
                        indirect.retain(|target| seen_indirect.insert(target.clone()));
                        return indirect;
                    }
                }
                if typed
                    && functions.is_empty()
                    && !call.is_jsx
                    && !ReceiverContext::applies(path, call.function)
                {
                    let mut typed = host.typed_method_targets(path, flow, call);
                    typed.dedup();
                    return typed
                        .into_iter()
                        .map(|(path, function)| {
                            (
                                path,
                                function,
                                CallEdgeKind::Type,
                                BoundCall::default(),
                                ArgumentMode::Direct,
                            )
                        })
                        .collect();
                }
            }
            if call.is_jsx {
                CallEdgeKind::Jsx
            } else {
                CallEdgeKind::Method
            }
        }
        // super(...): the parent class's constructor.
        CalleeFact::Node(callee) if flow.super_nodes.contains(callee) => {
            if let Some(class) = flow.class_of(call.function) {
                let mut constructors = Vec::new();
                for (parent_path, parent_flow, parent) in parent_classes(host, path, flow, class) {
                    constructor_of(
                        host,
                        &parent_path,
                        &parent_flow,
                        parent,
                        0,
                        &mut constructors,
                    );
                }
                functions.extend(
                    constructors
                        .into_iter()
                        .map(|(p, f)| (p, f, BoundCall::default())),
                );
            }
            CallEdgeKind::Constructor
        }
        CalleeFact::Node(callee) => {
            let mut found = Vec::new();
            origins(host, path, flow, *callee, &mut seen, &mut found);
            for origin in &found {
                invocation_functions(host, origin, &mut functions);
            }
            let class_call = found.iter().any(is_class);
            if call.is_new || class_call {
                CallEdgeKind::Constructor
            } else if call.is_jsx {
                CallEdgeKind::Jsx
            } else if registry_member.is_some() {
                CallEdgeKind::Method
            } else {
                CallEdgeKind::Direct
            }
        }
    };
    let mut found = HashSet::new();
    functions
        .into_iter()
        .filter(|target| found.insert(target.clone()))
        .map(|(path, function, args)| (path, function, via, args, ArgumentMode::Direct))
        .collect()
}

/// Functions handed to a call the analysis cannot see into. They are
/// assumed to be called: items.map(f), setTimeout(f), app.get("/", f).
///
/// `resolved` are the call's own targets. When there are some, a function
/// argument is a callback only if one of them may call (or pass on) the
/// parameter it lands in: `register(fn)` storing `fn` counts, a parameter
/// that is never used does not.
pub fn callback_targets(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    resolved: &[(PathBuf, u32, CallEdgeKind)],
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    without_parameter_inputs(|| callback_targets_local(host, path, flow, call, resolved))
}

fn callback_targets_local(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    resolved: &[(PathBuf, u32, CallEdgeKind)],
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    if !bind_invocations(host, path, flow, call).is_empty() {
        return Vec::new();
    }
    let mut functions = Vec::new();
    let mut seen = Visits::new(path);
    let mut positional = None;
    let mut arguments = call.args.to_vec();
    if let Some(elements) = ArgumentMode::Apply.args(flow, call).filter(|_| {
        !resolved.is_empty()
            && host.parameter_inputs()
            && positional
                .get_or_insert_with(|| invocations(host, path, flow, call, true))
                .iter()
                .any(|(_, _, _, _, mode)| *mode == ArgumentMode::Apply)
    }) {
        arguments.extend_from_slice(elements);
    }
    for argument in arguments {
        let mut found = Vec::new();
        origins(host, path, flow, argument, &mut seen, &mut found);
        if !found.iter().any(is_function) {
            continue;
        }
        if !resolved.is_empty() {
            let may_call = if host.parameter_inputs() {
                positional
                    .get_or_insert_with(|| invocations(host, path, flow, call, true))
                    .iter()
                    .any(|(target_path, target, _, args, mode)| {
                        args.args.as_ref().is_some_and(|args| {
                            mode.args(flow, call).is_some_and(|actual| {
                                actual.iter().enumerate().any(|(position, &node)| {
                                    node == argument
                                        && parameter_may_be_called(
                                            host,
                                            target_path,
                                            *target,
                                            (position + args.len()) as u32,
                                        )
                                })
                            })
                        })
                    })
            } else {
                let Some(position) = call.args.iter().position(|&node| node == argument) else {
                    continue;
                };
                resolved.iter().any(|(target_path, target, _)| {
                    parameter_may_be_called(host, target_path, *target, position as u32)
                })
            };
            if !may_call {
                continue;
            }
        }
        for origin in &found {
            if is_function(origin) {
                functions_of(host, origin, &mut functions);
            }
        }
    }
    let via = if flow.descriptor_decorators.contains(&call.range) {
        CallEdgeKind::Decorator
    } else {
        CallEdgeKind::Callback
    };
    functions
        .into_iter()
        .map(|(path, function)| (path, function, via))
        .collect()
}

/// Bind captures supply arguments, but do not invoke the function.
pub(crate) fn bind_invocations(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
) -> Vec<(PathBuf, u32, BoundCall)> {
    let Some(object) = bind_receiver(host, flow, call) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    origins(host, path, flow, object, &mut Visits::new(path), &mut found);
    let mut targets = Vec::new();
    for origin in found {
        if let Some(bound) = bind_origin(origin, path, call) {
            invocation_functions(host, &bound, &mut targets);
        }
    }
    targets
}

/// Resolve a member of a concrete receiver site without consulting the
/// incoming index (which may be in the process of being built).
pub(crate) fn receiver_member_invocations(
    host: &dyn FlowHost,
    receiver: &ArgumentSite,
    property: &str,
) -> Vec<(PathBuf, u32, BoundCall)> {
    let Some(flow) = host.flow(&receiver.path) else {
        return Vec::new();
    };
    let mut bases = Vec::new();
    origins(
        host,
        &receiver.path,
        &flow,
        receiver.node,
        &mut Visits::new(&receiver.path),
        &mut bases,
    );
    let mut targets = Vec::new();
    for base in &bases {
        member_functions(host, base, property, &mut targets);
    }
    targets
}

pub(crate) fn bind_argument_invocations(
    host: &dyn FlowHost,
    path: &Path,
    call: &CallFact,
    argument: &ArgumentSite,
) -> Vec<(PathBuf, u32, BoundCall)> {
    let Some(flow) = host.flow(&argument.path) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    origins(
        host,
        &argument.path,
        &flow,
        argument.node,
        &mut Visits::new(&argument.path),
        &mut values,
    );
    let mut targets = Vec::new();
    for value in values.into_iter().filter(is_function) {
        if let Some(bound) = bind_origin(value, path, call) {
            invocation_functions(host, &bound, &mut targets);
        }
    }
    targets
}

pub(crate) fn bind_receiver(host: &dyn FlowHost, flow: &FileFlow, call: &CallFact) -> Option<u32> {
    if !host.parameter_inputs() || call.is_new || call.is_jsx {
        return None;
    }
    let CalleeFact::Member { object, property } = &call.callee else {
        return None;
    };
    (&**property == "bind"
        && !binding_of_member_object(flow, *object).is_some_and(|binding| {
            flow.binding_stores
                .get(&binding)
                .is_some_and(|stores| stores.iter().any(|(name, _)| &**name == "bind"))
        }))
    .then_some(*object)
}

/// Whether a function may call the value it gets as parameter `position`,
/// or hand it to code that might: it is called, passed to a call, stored,
/// captured, returned. False only when the parameter provably goes nowhere.
fn parameter_may_be_called(host: &dyn FlowHost, path: &Path, function: u32, position: u32) -> bool {
    let Some(flow) = host.flow(path) else {
        return true;
    };
    let parameter = flow.nodes.iter().position(|node| {
        node.binding
            && node.kind == FlowNodeKind::Parameter
            && node.index == Some(position)
            && node.function == Some(function)
    });
    // Destructured, rest, or `arguments`: no single binding to follow.
    let Some(parameter) = parameter else {
        return true;
    };
    let mut seen = HashSet::from([parameter as u32]);
    let mut stack = vec![parameter as u32];
    while let Some(current) = stack.pop() {
        let is_callee = flow.calls.iter().any(|call| match &call.callee {
            CalleeFact::Node(callee) => *callee == current,
            // cb.call(...), cb.apply(...)
            CalleeFact::Member { object, .. } => *object == current,
        });
        if is_callee {
            return true;
        }
        for &(next, edge) in &flow.out_edges[current as usize] {
            match edge {
                FlowEdgeKind::Read | FlowEdgeKind::Assign | FlowEdgeKind::Alias => {
                    if seen.insert(next) {
                        stack.push(next);
                    }
                }
                FlowEdgeKind::Property | FlowEdgeKind::Element | FlowEdgeKind::Derive => {}
                _ => return true,
            }
        }
    }
    false
}

/// Resolve a Python property read to the getter that runs. Access on the
/// class itself returns the descriptor; ordinary attributes do not call code.
fn getter_targets(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    read: &CallFact,
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    let CalleeFact::Member { object, property } = &read.callee else {
        return Vec::new();
    };
    let receiver = &flow.nodes[*object as usize];
    let owners = if receiver.kind == FlowNodeKind::This {
        if flow
            .decorators
            .get(&receiver.function.unwrap_or(u32::MAX))
            .is_some_and(|names| names.iter().any(|name| &**name == "classmethod"))
        {
            return Vec::new();
        }
        flow.class_of(receiver.function)
            .map(|node| Owner {
                path: path.to_path_buf(),
                flow: Arc::clone(flow),
                node,
                is_static: false,
            })
            .into_iter()
            .collect()
    } else {
        collect_member_owners(host, path, flow, *object, true).owners
    };

    let mut found = Vec::new();
    for owner in owners.into_iter().filter(|owner| !owner.is_static) {
        find_getter(host, owner, property, &mut found, 0);
    }
    found.sort_unstable_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    found.dedup();
    found
}

fn find_getter(
    host: &dyn FlowHost,
    owner: Owner,
    property: &str,
    found: &mut Vec<(PathBuf, u32, CallEdgeKind)>,
    depth: u32,
) {
    let Owner {
        path, flow, node, ..
    } = owner;
    if let Some(function) = method_of(&flow, node, property) {
        if flow.functions[function as usize].accessor == Some(Accessor::Get) {
            found.push((path, function, CallEdgeKind::Getter));
        }
        return;
    }
    if depth == MAX_CLASS_DEPTH
        || flow
            .class_fields
            .get(&node)
            .is_some_and(|fields| fields.iter().any(|(name, _)| &**name == property))
    {
        return;
    }
    for (path, flow, node) in parent_classes(host, &path, &flow, node) {
        find_getter(
            host,
            Owner {
                path,
                flow,
                node,
                is_static: false,
            },
            property,
            found,
            depth + 1,
        );
    }
}

fn unresolved_kind(call: &CallFact) -> CallEdgeKind {
    match &call.callee {
        CalleeFact::Member { .. } if call.is_jsx => CallEdgeKind::Jsx,
        CalleeFact::Member { .. } => CallEdgeKind::Method,
        CalleeFact::Node(_) if call.is_new => CallEdgeKind::Constructor,
        CalleeFact::Node(_) if call.is_jsx => CallEdgeKind::Jsx,
        CalleeFact::Node(_) => CallEdgeKind::Direct,
    }
}

/// The functions a syntax range stands for: a function or its name, a call
/// (its callees), a reference to a function, or, with outermost, the
/// functions declared inside it.
fn functions_at(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    outermost: bool,
) -> Vec<FunctionKey> {
    let Some(flow) = host.flow(path) else {
        return Vec::new();
    };
    let named: Vec<FunctionKey> = flow
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| f.range == range || f.name_range == Some(range))
        .map(|(index, _)| (path.to_path_buf(), Some(index as u32)))
        .collect();
    if !named.is_empty() {
        return named;
    }

    if let Some(node) = flow.exact(range) {
        let mut functions = Vec::new();
        if let Some(call) = flow.call_by_node.get(&node) {
            for (target, function, _) in
                call_targets(host, path, &flow, &flow.calls[*call as usize])
            {
                functions.push((target, function));
            }
        } else {
            let mut found = Vec::new();
            origins(host, path, &flow, node, &mut Visits::new(path), &mut found);
            for origin in &found {
                functions_of(host, origin, &mut functions);
            }
        }
        if !functions.is_empty() {
            return functions
                .into_iter()
                .map(|(path, function)| (path, Some(function)))
                .collect();
        }
    }

    // export const f = () => {} asked about as a whole statement.
    if !outermost {
        return Vec::new();
    }
    outermost_functions(&flow, path, range)
}

/// The functions inside range that are not inside another one of them.
/// The workspace functions a declaration the type checker pointed at
/// stands for: the outermost functions written inside it (a method, an
/// arrow-function field or property), else the functions its value may be
/// (`{ m }`, `m: f`, `m = f`).
pub fn declaration_functions(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
) -> Vec<(PathBuf, u32)> {
    let Some(flow) = host.flow(path) else {
        return Vec::new();
    };
    let written: Vec<(PathBuf, u32)> = outermost_functions(&flow, path, range)
        .into_iter()
        .filter_map(|(path, function)| Some((path, function?)))
        .collect();
    if !written.is_empty() {
        return written;
    }
    // The value written to the member.
    let mut values: Vec<u32> = flow
        .object_members
        .values()
        .chain(flow.class_fields.values())
        .flatten()
        .map(|(_, node)| *node)
        .filter(|node| flow.nodes[*node as usize].range.is_within(&range))
        .collect();
    if values.is_empty() {
        values.extend(
            flow.nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.range.is_within(&range))
                .max_by_key(|(_, n)| n.range.len())
                .map(|(index, _)| index as u32),
        );
    }
    let mut functions = Vec::new();
    let mut seen = Visits::new(path);
    for value in values {
        let mut found = Vec::new();
        origins(host, path, &flow, value, &mut seen, &mut found);
        for origin in &found {
            functions_of(host, origin, &mut functions);
        }
    }
    functions.sort();
    functions.dedup();
    functions
}

fn outermost_functions(flow: &FileFlow, path: &Path, range: ByteRange) -> Vec<FunctionKey> {
    let inside: Vec<(usize, ByteRange)> = flow
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| f.range.is_within(&range))
        .map(|(index, f)| (index, f.range))
        .collect();
    inside
        .iter()
        .filter(|(index, inner)| {
            !inside
                .iter()
                .any(|(other, outer)| other != index && inner.is_within(outer))
        })
        .map(|(index, _)| (path.to_path_buf(), Some(*index as u32)))
        .collect()
}

/// Call-graph entries, grouped by file as they are found.
#[derive(Default)]
struct Entries {
    files: Vec<(PathBuf, Vec<CallGraphEntry>)>,
    count: usize,
}

impl Entries {
    fn push(&mut self, path: &Path, entry: CallGraphEntry) -> bool {
        if self.count >= RESULT_LIMIT {
            return false;
        }
        self.count += 1;
        // Entries come grouped by file, so the newest group is the likely one.
        match self.files.iter_mut().rev().find(|(file, _)| file == path) {
            Some((_, entries)) => entries.push(entry),
            None => self.files.push((path.to_path_buf(), vec![entry])),
        }
        true
    }

    /// The result, with each file's content from content (the content the
    /// entries' ranges point into).
    fn finish(
        self,
        content: impl Fn(&Path) -> Option<Arc<str>>,
        truncated: bool,
        unparsed: Vec<UnparsedFile>,
    ) -> CallGraphResult {
        CallGraphResult {
            files: self
                .files
                .into_iter()
                .filter_map(|(file_path, entries)| {
                    Some(CallGraphFile {
                        content: content(&file_path)?.to_string(),
                        file_path,
                        entries,
                    })
                })
                .collect(),
            truncated,
            unparsed,
        }
    }
}

pub fn call_graph(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    options: CallGraphOptions,
) -> CallGraphResult {
    let path = host.canonical(path);
    let _receiver = ReceiverContext::for_query(host, &path, range).map(ReceiverContext::enter);
    match options.direction {
        CallGraphDirection::Callees => {
            // The whole module: the calls made while it is evaluated.
            if is_whole_module(host, &path, range) {
                return callees(host, vec![(path, None)], None, options);
            }
            // A call or JSX element: what it calls.
            if let Some((function, call)) = call_at(host, &path, range) {
                return callees(
                    host,
                    vec![(path, function)],
                    Some(FirstStep::Call(call)),
                    options,
                );
            }
            let start = functions_at(host, &path, range, false);
            if !start.is_empty() {
                return callees(host, start, None, options);
            }
            let Some(flow) = host.flow(&path) else {
                return CallGraphResult::default();
            };
            let enclosing = flow.function_at(range);
            let calls_inside = graph_calls(&flow)
                .any(|call| call.function == enclosing && call.range.is_within(&range));
            // `export const f = () => {}` as a whole statement: f.
            if !calls_inside {
                let declared = outermost_functions(&flow, &path, range);
                if !declared.is_empty() {
                    return callees(host, declared, None, options);
                }
            }
            // Any other code (`<div>…</div>`, a block, a statement): the
            // calls written inside it.
            callees(
                host,
                vec![(path, enclosing)],
                Some(FirstStep::Within(range)),
                options,
            )
        }
        CallGraphDirection::Callers => {
            let start = target_functions(host, &path, range);
            if start.is_empty() {
                return CallGraphResult::default();
            }
            callers(host, start, options)
        }
    }
}

/// The functions a callers question about `range` is about: the function
/// it names or is, else the one it is in.
fn target_functions(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Vec<FunctionKey> {
    let start = functions_at(host, path, range, true);
    if !start.is_empty() {
        return start;
    }
    host.flow(path)
        .and_then(|flow| flow.function_at(range))
        .map(|function| vec![(path.to_path_buf(), Some(function))])
        .unwrap_or_default()
}

/// Entry points of `key`.
fn entry_points_of_key(host: &dyn FlowHost, key: &FunctionKey) -> Vec<EntryPoint> {
    let Some(function) = key.1 else {
        return Vec::new();
    };
    let Some(flow) = host.flow(&key.0) else {
        return Vec::new();
    };
    host.entry_points_of(&key.0, &flow, function)
}

/// Why the function at `range` is called from outside the workspace's
/// code. `callers()` never includes these: an entry point is not a call site.
pub fn entry_points(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Vec<EntryPoint> {
    let path = host.canonical(path);
    let mut found: Vec<EntryPoint> = target_functions(host, &path, range)
        .iter()
        .flat_map(|key| entry_points_of_key(host, key))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// Every function in the workspace that is called from outside its code,
/// with why: `(file, function range, entry points)`, in file and range order.
pub fn all_entry_points(host: &dyn FlowHost) -> Vec<(PathBuf, ByteRange, Vec<EntryPoint>)> {
    let mut found = Vec::new();
    for path in host.workspace_files() {
        let Some(flow) = host.flow(&path) else {
            continue;
        };
        for (index, fact) in flow.functions.iter().enumerate() {
            let mut entries = host.entry_points_of(&path, &flow, index as u32);
            if entries.is_empty() {
                continue;
            }
            entries.sort();
            entries.dedup();
            found.push((path.clone(), fact.range, entries));
        }
    }
    found.sort_by(|a, b| (&a.0, a.1.start, a.1.end).cmp(&(&b.0, b.1.start, b.1.end)));
    found
}

/// Where a callees walk starts inside its first function.
#[derive(Clone, Copy)]
enum FirstStep {
    /// Only this call.
    Call(u32),
    /// Only the calls inside this range.
    Within(ByteRange),
}

/// True when range covers all of the file's code (the program node).
fn is_whole_module(host: &dyn FlowHost, path: &Path, range: ByteRange) -> bool {
    let Some(content) = host.content(path) else {
        return false;
    };
    let first = content.len() - content.trim_start().len();
    let last = content.trim_end().len();
    last > first && range.start as usize <= first && range.end as usize >= last
}

/// Graph indices name explicit calls first, then implicit getter sites.
fn graph_calls(flow: &FileFlow) -> impl Iterator<Item = &CallFact> {
    flow.calls.iter().chain(&flow.getter_reads)
}

/// The call at range, with the function it is made from: the call or `new`
/// expression itself, or for JSX the element, its opening tag or its name.
fn call_at(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Option<(Option<u32>, u32)> {
    let flow = host.flow(path)?;
    let found = flow
        .exact(range)
        .and_then(|node| flow.call_by_node.get(&node).copied())
        .or_else(|| {
            graph_calls(&flow)
                .enumerate()
                .find(|(index, call)| {
                    // The opening tag starts with the element; the tag name
                    // right after its `<`.
                    (*index >= flow.calls.len() && call.range == range)
                        || (call.is_jsx
                            && range.is_within(&call.range)
                            && (range.start == call.range.start
                                || range.start == call.range.start + 1))
                })
                .map(|(index, _)| index as u32)
        })?;
    let call = graph_calls(&flow).nth(found as usize)?;
    Some((call.function, found))
}

/// Walk from start. With first, the first step takes only some calls of the
/// start function instead of all of them.
fn callees(
    host: &dyn FlowHost,
    start: Vec<FunctionKey>,
    first: Option<FirstStep>,
    options: CallGraphOptions,
) -> CallGraphResult {
    let mut entries = Entries::default();
    let mut truncated = false;
    let mut visited: HashSet<_> = if first.is_some() {
        HashSet::new()
    } else {
        start.iter().cloned().map(|key| (key, None)).collect()
    };
    // One entry per call site and callee (as callers() answers per call).
    let mut reported: HashSet<(FunctionKey, PathBuf, u32)> = HashSet::new();
    let mut files_seen: HashSet<PathBuf> = HashSet::new();
    let mut unparsed: Vec<UnparsedFile> = Vec::new();
    let mut queue: VecDeque<_> = start.into_iter().map(|key| (key, 0, None)).collect();

    'walk: while let Some(((path, function), depth, receiver)) = queue.pop_front() {
        let _receiver = receiver.map(ReceiverContext::enter);
        if options.max_depth.is_some_and(|max| depth >= max) {
            continue;
        }
        let Some(flow) = host.flow(&path) else {
            continue;
        };
        // An import that does not parse hides the callees in it.
        if files_seen.insert(path.clone()) {
            let mut modules: Vec<&String> = flow.imports.values().map(|i| &i.module).collect();
            modules.sort();
            modules.dedup();
            for module in modules {
                if let Some(failure) = host.import_parse_error(&path, module) {
                    if !unparsed.iter().any(|u| u.file_path == failure.file_path) {
                        unparsed.push(failure);
                    }
                }
            }
        }
        let first_step = if depth == 0 { first } else { None };
        for (index, call) in graph_calls(&flow).enumerate() {
            let wanted = match first_step {
                None => true,
                Some(FirstStep::Call(only)) => index as u32 == only,
                Some(FirstStep::Within(range)) => call.range.is_within(&range),
            };
            if call.function != function || !wanted {
                continue;
            }
            let getter = index >= flow.calls.len();
            let invocations = if getter {
                Vec::new()
            } else {
                invocations(host, &path, &flow, call, true)
            };
            let mut targets: Vec<_> = invocations
                .iter()
                .map(|(p, f, via, _, _)| (p.clone(), *f, *via))
                .collect();
            if getter {
                targets = getter_targets(host, &path, &flow, call);
                if targets.is_empty() {
                    continue;
                }
            }
            // No workspace function: a declaration it lands on (a `.d.ts`
            // method, a `declare function`), where the walk stops.
            let declared = if targets.is_empty() {
                declared_targets(host, &path, &flow, call)
            } else {
                Vec::new()
            };
            for (target_path, range, name) in &declared {
                let entry = CallGraphEntry {
                    range: *range,
                    name: name.as_deref().map(str::to_string),
                    resolved: true,
                    via: unresolved_kind(call),
                    depth: depth + 1,
                    call_site: Some((path.clone(), call.range)),
                    callee: None,
                    declaration: None,
                };
                if !entries.push(target_path, entry) {
                    truncated = true;
                    break 'walk;
                }
            }
            if targets.is_empty() && declared.is_empty() {
                let unresolved = CallGraphEntry {
                    range: call.range,
                    name: Some(call.callee_text.to_string()),
                    resolved: false,
                    via: unresolved_kind(call),
                    depth: depth + 1,
                    call_site: Some((path.clone(), call.range)),
                    callee: None,
                    declaration: if ReceiverContext::applies(&path, call.function) {
                        None
                    } else {
                        host.typed_declaration(&path, &flow, call)
                    },
                };
                if !entries.push(&path, unresolved) {
                    truncated = true;
                    break 'walk;
                }
            }
            let callbacks = callback_targets(host, &path, &flow, call, &targets);
            targets.extend(callbacks);
            for (target_path, target, via) in targets {
                let key = (target_path.clone(), Some(target));
                // Direct callees: one entry per call site. Deeper: per function.
                let site = if depth == 0 {
                    (path.clone(), call.range.start)
                } else {
                    (PathBuf::new(), 0)
                };
                let Some(target_flow) = host.flow(&target_path) else {
                    continue;
                };
                if options.transitive && !options.stop_at.contains(via) {
                    let receiver = invocations
                        .iter()
                        .find(|(p, f, kind, _, _)| {
                            p == &target_path && *f == target && *kind == via
                        })
                        .and_then(|invocation| {
                            ReceiverContext::of_invocation(
                                host,
                                &path,
                                &flow,
                                call,
                                &target_flow,
                                invocation,
                            )
                        });
                    if visited.insert((key.clone(), receiver.clone())) {
                        if visited.len() > RESULT_LIMIT {
                            truncated = true;
                            break 'walk;
                        }
                        queue.push_back((key.clone(), depth + 1, receiver));
                    }
                }
                if !reported.insert((key, site.0, site.1)) {
                    continue;
                }
                let fact = &target_flow.functions[target as usize];
                let entry = CallGraphEntry {
                    range: fact.range,
                    name: fact.name.as_deref().map(str::to_string),
                    resolved: true,
                    via,
                    depth: depth + 1,
                    call_site: Some((path.clone(), call.range)),
                    callee: None,
                    declaration: None,
                };
                if !entries.push(&target_path, entry) {
                    truncated = true;
                    break 'walk;
                }
            }
        }
    }
    entries.finish(|file| host.content(file), truncated, unparsed)
}

/// A call in the callers table: calling file id, call index, how.
type CallSiteRef = (u32, u32, CallEdgeKind);

/// Every call in the workspace, by the function it may call, with the facts
/// and content it was built from. Kept between queries (see
/// [CallerIndexSlot]), so callers answers are a snapshot of the workspace as
/// it was when the first callers query ran.
pub struct CallerIndex {
    /// What callers answers need of each file, as it was: its functions and
    /// calls. The full facts are not kept, so they can leave the cache.
    sites: HashMap<PathBuf, FileSites>,
    contents: HashMap<PathBuf, Arc<str>>,
    /// By called function (file id, function index): calling file id, call
    /// index, how.
    calls_of: FxHashMap<(u32, u32), Vec<CallSiteRef>>,
    caller_aliases: FxHashMap<(u32, u32), Vec<CallSiteRef>>,
    /// Files by id: the workspace files in path order, then files only
    /// called into.
    paths: Vec<PathBuf>,
    file_ids: HashMap<PathBuf, u32>,
    /// Member calls (`x.m()`) the values left unresolved, by property name:
    /// (file id, call index). Types resolve them lazily, for the names a
    /// callers query asks about, instead of asking the checker about every
    /// call while the table is built.
    unresolved_members: HashMap<Name, Vec<(u32, u32)>>,
    /// Edges found through types so far, and the names already asked about.
    typed: RwLock<TypedCalls>,
    unparsed: Vec<UnparsedFile>,
}

/// Calls found through types, by called function.
#[derive(Default)]
struct TypedCalls {
    names: HashSet<Name>,
    calls_of: HashMap<FunctionKey, Vec<(u32, u32, CallEdgeKind)>>,
}

impl CallerIndex {
    fn build(host: &dyn FlowHost) -> Self {
        let mut index = CallerIndex {
            sites: HashMap::new(),
            contents: HashMap::new(),
            calls_of: FxHashMap::default(),
            caller_aliases: FxHashMap::default(),
            paths: Vec::new(),
            file_ids: HashMap::new(),
            unresolved_members: HashMap::new(),
            typed: RwLock::new(TypedCalls::default()),
            unparsed: Vec::new(),
        };
        // Calls made inside installed packages are left out: no codemod asks
        // who in a dependency calls its function, and a dependency's
        // bundled files (react-dom's minified build) take long to resolve.
        let mut files = host.workspace_files();
        files.retain(|file| !host.is_installed_file(file));
        files.sort();
        // Each file's calls are resolved on their own, in parallel; the
        // table is then put together in file order. Only the compact sites
        // are kept, so a file's full facts can leave the cache once done.
        let contributions: Vec<_> = files
            .into_par_iter()
            .filter_map(|file| {
                let (Some(flow), Some(content)) = (host.flow(&file), host.content(&file)) else {
                    return None;
                };
                let (calls, unresolved) = receiver::lexical(|| file_calls(host, &file, &flow));
                let sites = FileSites::of(&flow);
                let aliases = host.caller_aliases(&file);
                Some((file, sites, content, calls, unresolved, aliases))
            })
            .collect();
        for (file, ..) in &contributions {
            index.file_id(file);
        }
        for (file, sites, content, calls, unresolved, aliases) in contributions {
            let file_id = index.file_ids[&file];
            for (name, call_index) in unresolved {
                index
                    .unresolved_members
                    .entry(name)
                    .or_default()
                    .push((file_id, call_index));
            }
            for ((target_path, target), call_index, via) in calls {
                let Some(target) = target else {
                    continue;
                };
                let target_file = index.file_id(&target_path);
                index
                    .calls_of
                    .entry((target_file, target))
                    .or_default()
                    .push((file_id, call_index, via));
            }
            for alias in aliases {
                let target_file = index.file_id(&alias.target_path);
                index
                    .caller_aliases
                    .entry((target_file, alias.target_function))
                    .or_default()
                    .push((file_id, alias.call_index, alias.via));
            }
            index.sites.insert(file.clone(), sites);
            index.contents.insert(file, content);
        }
        index.unparsed = host.parse_failures();
        index
    }

    /// The id of a file, given one if it has none yet.
    fn file_id(&mut self, path: &Path) -> u32 {
        if let Some(id) = self.file_ids.get(path) {
            return *id;
        }
        let id = self.paths.len() as u32;
        self.paths.push(path.to_path_buf());
        self.file_ids.insert(path.to_path_buf(), id);
        id
    }

    /// The calls of a function: the table's, plus those found through
    /// types. The first time a function name is asked about, the unresolved
    /// member calls with that property name are resolved by type (when the
    /// host has types), in files whose content has not changed since the
    /// table was built.
    fn calls_to(&self, host: &dyn FlowHost, key: &FunctionKey) -> Vec<(u32, u32, CallEdgeKind)> {
        let (path, Some(function)) = key else {
            return Vec::new();
        };
        let mut out: Vec<_> = self
            .file_ids
            .get(path)
            .and_then(|file| self.calls_of.get(&(*file, *function)))
            .cloned()
            .unwrap_or_default();
        let name = self
            .sites
            .get(path)
            .and_then(|sites| sites.functions.get(*function as usize)?.1.clone());
        if let Some(name) = name {
            if !self.typed.read().names.contains(&name) {
                self.resolve_typed(host, &name);
            }
            if let Some(typed) = self.typed.read().calls_of.get(key) {
                out.extend(typed.iter().copied());
            }
        }
        out
    }

    fn alias_calls_to(&self, key: &FunctionKey) -> &[CallSiteRef] {
        self.file_ids
            .get(&key.0)
            .zip(key.1)
            .and_then(|(file, function)| self.caller_aliases.get(&(*file, function)))
            .map_or(&[], Vec::as_slice)
    }

    fn resolve_typed(&self, host: &dyn FlowHost, name: &Name) {
        let mut found: Vec<(FunctionKey, (u32, u32, CallEdgeKind))> = Vec::new();
        for (file_id, call_index) in self.unresolved_members.get(name).into_iter().flatten() {
            let path = &self.paths[*file_id as usize];
            let (Some(flow), Some(content)) = (host.flow(path), host.content(path)) else {
                continue;
            };
            let unchanged = self
                .contents
                .get(path)
                .is_some_and(|then| Arc::ptr_eq(then, &content) || **then == *content);
            let Some(call) = flow.calls.get(*call_index as usize).filter(|_| unchanged) else {
                continue;
            };
            for (target_path, target) in host.typed_method_targets(path, &flow, call) {
                found.push((
                    (target_path, Some(target)),
                    (*file_id, *call_index, CallEdgeKind::Type),
                ));
            }
        }
        let mut typed = self.typed.write();
        typed.names.insert(name.clone());
        for (target, call) in found {
            let calls = typed.calls_of.entry(target).or_default();
            if !calls.contains(&call) {
                calls.push(call);
            }
        }
    }

    /// The snapshot's key for a function found in its file's current facts:
    /// the same function when the file is unchanged, otherwise the one with
    /// the same range and name, if the snapshot has one.
    fn key_for(&self, host: &dyn FlowHost, key: &FunctionKey) -> Option<FunctionKey> {
        let (path, Some(function)) = key else {
            return Some(key.clone());
        };
        // A file the walk did not cover (outside the workspace root): its
        // calls are keyed by the facts it had then, which are all there is.
        let Some(snapshot) = self.sites.get(path) else {
            return Some(key.clone());
        };
        let current = host.flow(path)?;
        // Same content, same facts: the function has the same index.
        let unchanged = match (self.contents.get(path), host.content(path)) {
            (Some(then), Some(now)) => Arc::ptr_eq(then, &now) || then == &now,
            _ => false,
        };
        if unchanged {
            return Some(key.clone());
        }
        let fact = current.functions.get(*function as usize)?;
        snapshot
            .functions
            .iter()
            .position(|(range, name)| *range == fact.range && *name == fact.name)
            .map(|index| (path.clone(), Some(index as u32)))
    }
}

/// A file's functions (range, name) and calls (range, calling function),
/// as the callers table saw them.
struct FileSites {
    functions: Box<[(ByteRange, Option<Name>)]>,
    calls: Box<[(ByteRange, Option<u32>)]>,
}

impl FileSites {
    fn of(flow: &FileFlow) -> Self {
        FileSites {
            functions: flow
                .functions
                .iter()
                .map(|f| (f.range, f.name.clone()))
                .collect(),
            calls: graph_calls(flow).map(|c| (c.range, c.function)).collect(),
        }
    }
}

/// One file's contribution to the callers table: each call's targets, as
/// (target function, call index, how), and the member calls left for types
/// (property name, call index). Depends only on the file's facts and what
/// its imports resolve to, so a changed file's part can be rebuilt alone.
#[allow(clippy::type_complexity)]
fn file_calls(
    host: &dyn FlowHost,
    file: &Path,
    flow: &Arc<FileFlow>,
) -> (Vec<(FunctionKey, u32, CallEdgeKind)>, Vec<(Name, u32)>) {
    let mut calls = Vec::new();
    let mut unresolved = Vec::new();
    for (call_index, call) in graph_calls(flow).enumerate() {
        if call_index >= flow.calls.len() {
            for (target_path, target, via) in getter_targets(host, file, flow, call) {
                calls.push(((target_path, Some(target)), call_index as u32, via));
            }
            continue;
        }
        let mut targets = call_targets_untyped(host, file, flow, call);
        if targets.is_empty()
            && !call.is_jsx
            && !flow.registry_member_calls.contains_key(&call.range)
        {
            if let CalleeFact::Member { property, .. } = &call.callee {
                unresolved.push((property.clone(), call_index as u32));
            }
        }
        let callbacks = callback_targets(host, file, flow, call, &targets);
        targets.extend(callbacks);
        for (target_path, target, via) in targets {
            calls.push(((target_path, Some(target)), call_index as u32, via));
        }
    }
    (calls, unresolved)
}

/// A file of an installed package (`node_modules`, `site-packages`).
fn installed(path: &Path) -> bool {
    path.components().any(|part| {
        matches!(
            part.as_os_str().to_str(),
            Some("node_modules" | "site-packages" | "dist-packages")
        )
    })
}

/// Holds the [CallerIndex] between queries. Built once: threads that ask
/// while it is being built wait for that build (see [`BuildOnce`]).
#[derive(Default)]
pub struct CallerIndexSlot(
    BuildOnce<CallerIndex>,
    crate::summary::SummaryCache,
    InputsSlot,
);

impl CallerIndexSlot {
    fn get_or_build(&self, host: &dyn FlowHost) -> Arc<CallerIndex> {
        // Build on the caller's thread before entering the callers table's
        // pool. Its workers may look up inputs, but must never wait for
        // another build on that same pool.
        if host.parameter_inputs() {
            self.2.warm(host);
        }
        self.0.get_or_build_stamped(
            || {
                let [incoming, projected] = self.2.stamps();
                crate::once::mix_stamps(&[host.domain_stamp(), incoming, projected])
            },
            || CallerIndex::build(host),
        )
    }

    /// The built tables (callers, inputs), with what they were built from,
    /// for the next provider of the same workspace. Function summaries are
    /// not kept.
    pub fn kept(&self) -> KeptCallerTables {
        KeptCallerTables {
            callers: self.0.kept(),
            inputs: self.2.kept(),
        }
    }

    /// Offer tables an earlier provider of the same workspace built. Each
    /// is used only if this provider would build it from the same files,
    /// contents and parse failures (see [`FlowHost::domain_stamp`]); the
    /// host must also know the files' resolution has not changed.
    pub fn offer(&self, kept: KeptCallerTables) {
        if let Some(callers) = kept.callers {
            self.0.offer(callers);
        }
        self.2.offer(kept.inputs);
    }

    pub fn clear(&self) {
        self.0.clear();
        self.1.clear();
        self.2.clear();
    }

    pub(crate) fn inputs(&self) -> &InputsSlot {
        &self.2
    }

    /// Function summaries kept between queries, cleared with the table.
    pub(crate) fn summaries(&self) -> &crate::summary::SummaryCache {
        &self.1
    }

    /// Build the table now (prototype measurement: its one-off cost).
    pub fn warm(&self, host: &dyn FlowHost) {
        let _ = self.get_or_build(host);
    }
}

/// Tables a [`CallerIndexSlot`] built, kept for the next provider (see
/// [`CallerIndexSlot::kept`]).
#[derive(Default)]
pub struct KeptCallerTables {
    callers: Option<(u64, Arc<CallerIndex>)>,
    inputs: crate::inputs::KeptInputs,
}

impl std::fmt::Debug for KeptCallerTables {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KeptCallerTables")
            .field("callers", &self.callers.is_some())
            .finish()
    }
}

impl std::fmt::Debug for CallerIndexSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CallerIndexSlot")
            .field("built", &self.0.get().is_some())
            .finish()
    }
}

/// Visit the direct call sites of a function, stopping when `visit` returns
/// true. Callbacks pass the function as a value rather than calling it.
fn visit_call_sites(
    host: &dyn FlowHost,
    path: &Path,
    function: u32,
    mut visit: impl FnMut(&Path, &Arc<FileFlow>, u32, CallEdgeKind) -> bool,
) -> bool {
    if host.single_file() {
        let Some(flow) = host.flow(path) else {
            return false;
        };
        for (call_index, call) in flow.calls.iter().enumerate() {
            if call.is_jsx {
                continue;
            }
            for (target, f, via) in call_targets(host, path, &flow, call) {
                if target == path && f == function && via != CallEdgeKind::Callback {
                    if visit(path, &flow, call_index as u32, via) {
                        return true;
                    }
                    break;
                }
            }
        }
        return false;
    }
    let index = match host.caller_index() {
        Some(slot) => slot.get_or_build(host),
        None => Arc::new(CallerIndex::build(host)),
    };
    let Some(key) = index.key_for(host, &(path.to_path_buf(), Some(function))) else {
        return false;
    };
    let mut current_file = None;
    let mut current_flow = None;
    for (file_id, call_index, via) in index.calls_to(host, &key) {
        if matches!(
            via,
            CallEdgeKind::Callback | CallEdgeKind::Decorator | CallEdgeKind::Getter
        ) {
            continue;
        }
        let site = &index.paths[file_id as usize];
        if current_file != Some(file_id) {
            current_file = Some(file_id);
            current_flow = host.flow(site);
        }
        let Some(flow) = &current_flow else {
            continue;
        };
        // The table is a snapshot: skip a call the file no longer has.
        let expected = index
            .sites
            .get(site)
            .and_then(|sites| sites.calls.get(call_index as usize))
            .map(|(range, _)| *range);
        if flow.calls.get(call_index as usize).map(|c| c.range) != expected {
            continue;
        }
        if visit(site, flow, call_index, via) {
            return true;
        }
    }
    false
}

pub(crate) fn for_each_call_site(
    host: &dyn FlowHost,
    path: &Path,
    function: u32,
    mut visit: impl FnMut(&Path, &Arc<FileFlow>, u32, CallEdgeKind),
) {
    visit_call_sites(host, path, function, |site, flow, call, via| {
        visit(site, flow, call, via);
        false
    });
}

pub(crate) fn has_call_site(host: &dyn FlowHost, path: &Path, function: u32) -> bool {
    visit_call_sites(host, path, function, |_, _, _, _| true)
}

/// The function `key` stands for, as the callers walk reports it.
fn callee_ref(index: &CallerIndex, key: &FunctionKey) -> Option<FunctionRef> {
    let (range, name) = index.sites.get(&key.0)?.functions.get(key.1? as usize)?;
    Some(FunctionRef {
        file_path: key.0.clone(),
        range: *range,
        name: name.as_deref().map(str::to_string),
    })
}

fn callers(
    host: &dyn FlowHost,
    start: Vec<FunctionKey>,
    options: CallGraphOptions,
) -> CallGraphResult {
    let index = match host.caller_index() {
        Some(slot) => slot.get_or_build(host),
        None => Arc::new(CallerIndex::build(host)),
    };
    let start: Vec<FunctionKey> = start
        .iter()
        .filter_map(|key| index.key_for(host, key))
        .collect();

    let mut entries = Entries::default();
    let mut truncated = false;
    let mut visited: HashSet<FunctionKey> = start.iter().cloned().collect();
    let mut reported: HashSet<(u32, u32)> = HashSet::new();
    let mut queue: VecDeque<(FunctionKey, u32)> = start.into_iter().map(|key| (key, 0)).collect();

    'walk: while let Some((key, depth)) = queue.pop_front() {
        if options.max_depth.is_some_and(|max| depth >= max) {
            continue;
        }
        for (file_id, call_index, via) in index
            .calls_to(host, &key)
            .iter()
            .chain(index.alias_calls_to(&key))
        {
            if !reported.insert((*file_id, *call_index)) {
                continue;
            }
            let file = &index.paths[*file_id as usize];
            let Some(sites) = index.sites.get(file) else {
                continue;
            };
            let (call_range, call_function) = sites.calls[*call_index as usize];
            let caller = call_function.map(|f| &sites.functions[f as usize]);
            let entry = CallGraphEntry {
                range: caller.map_or(call_range, |(range, _)| *range),
                name: Some(
                    caller
                        .map(|(_, name)| name.as_deref().unwrap_or("<anonymous>").to_string())
                        .unwrap_or_else(|| "<module>".to_string()),
                ),
                resolved: true,
                via: *via,
                depth: depth + 1,
                call_site: Some((file.clone(), call_range)),
                callee: callee_ref(&index, &key),
                declaration: None,
            };
            if !entries.push(file, entry) {
                truncated = true;
                break 'walk;
            }
            let caller_key = (file.clone(), call_function);
            if options.transitive
                && call_function.is_some()
                && !options.stop_at.contains(*via)
                && visited.insert(caller_key.clone())
            {
                queue.push_back((caller_key, depth + 1));
            }
        }
    }
    entries.finish(
        |file| index.contents.get(file).cloned(),
        truncated,
        index.unparsed.clone(),
    )
}

/// One file of an interprocedural walk: its facts and the steps found in it.
struct WalkFile {
    path: PathBuf,
    flow: Arc<FileFlow>,
    content: Arc<str>,
    steps: Vec<FlowStep>,
    /// (node, edge, index) -> step, so a step is reported once.
    step_at: HashMap<(u32, FlowEdgeKind, Option<u32>), u32>,
}

/// Calls an interprocedural walk remembers: entering a callee deeper than
/// this treats the call as unknown (its result derived from its arguments).
const MAX_CALL_STACK: usize = 4;
/// Times a walk may leave a function it did not enter through a call
/// (a parameter to every caller, a return to every call site).
const MAX_ASCENTS: u8 = 4;
/// (node, call context) pairs one interprocedural walk may visit. The
/// contexts multiply the nodes, so without this a walk over a large
/// workspace can run for a very long time; past it the answer is cut and
/// `truncated` is set.
pub(crate) const MAX_WALK_STATES: usize = 20_000;
/// Call sites one such step fans out to, when the query does not say.
pub(crate) const DEFAULT_MAX_CALLERS: u32 = 16;

/// The calls an interprocedural walk came in through (innermost last), and
/// how many times it has left a function it did not enter.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
struct CallContext {
    stack: Vec<(usize, u32)>,
    ascents: u8,
}

impl CallContext {
    fn enter(&self, site: (usize, u32)) -> Option<CallContext> {
        (self.stack.len() < MAX_CALL_STACK).then(|| {
            let mut stack = self.stack.clone();
            stack.push(site);
            CallContext {
                stack,
                ascents: self.ascents,
            }
        })
    }
}

/// Where an interprocedural walk is: a file (index), a node, and the calls
/// it came in through. Leaving a function goes back to the call it was
/// entered through, if any.
type WalkAt = (usize, u32, CallContext);
/// A step in a walk: file index, step index.
type StepRef = (usize, u32);
/// A queued node: where, depth, and the step it was reached by.
type Queued = (WalkAt, u32, Option<StepRef>);
type WalkTarget = (usize, u32, BoundCall, ArgumentMode);
/// A step to report: file, node, via, index, boundary, keep walking from
/// it, and the call its function was entered through.
type NextStep = (
    usize,
    u32,
    FlowEdgeKind,
    Option<u32>,
    bool,
    bool,
    CallContext,
);

struct Walk<'h> {
    host: &'h dyn FlowHost,
    backward: bool,
    files: Vec<WalkFile>,
    file_ids: HashMap<PathBuf, usize>,
    callers: Option<Arc<CallerIndex>>,
    truncated: bool,
    step_count: usize,
}

impl<'h> Walk<'h> {
    fn open(&mut self, path: &Path) -> Option<usize> {
        if let Some(&id) = self.file_ids.get(path) {
            return Some(id);
        }
        let flow = self.host.flow(path)?;
        let content = self.host.content(path)?;
        let id = self.files.len();
        self.files.push(WalkFile {
            path: path.to_path_buf(),
            flow,
            content,
            steps: Vec::new(),
            step_at: HashMap::new(),
        });
        self.file_ids.insert(path.to_path_buf(), id);
        Some(id)
    }

    /// The workspace functions a call resolves to (not `new`, not JSX).
    fn targets(&mut self, file: usize, call_node: u32) -> Vec<WalkTarget> {
        let flow = Arc::clone(&self.files[file].flow);
        let Some(&call) = flow.call_by_node.get(&call_node) else {
            return Vec::new();
        };
        let call = &flow.calls[call as usize];
        if call.is_jsx {
            return Vec::new();
        }
        let path = self.files[file].path.clone();
        invocations(self.host, &path, &flow, call, true)
            .into_iter()
            .filter_map(|(target_path, function, _, bound, mode)| {
                Some((self.open(&target_path)?, function, bound, mode))
            })
            .collect()
    }

    /// Call sites of a function, from the workspace callers table: (file,
    /// call node), for calls that pass arguments positionally.
    fn call_sites(&mut self, file: usize, function: u32) -> Vec<(usize, u32)> {
        let index = match &self.callers {
            Some(index) => Arc::clone(index),
            None => {
                let index = match self.host.caller_index() {
                    Some(slot) => slot.get_or_build(self.host),
                    None => Arc::new(CallerIndex::build(self.host)),
                };
                self.callers = Some(Arc::clone(&index));
                index
            }
        };
        let key = (self.files[file].path.clone(), Some(function));
        let Some(key) = index.key_for(self.host, &key) else {
            return Vec::new();
        };
        let mut sites = Vec::new();
        for (file_id, call_index, via) in index.calls_to(self.host, &key).iter() {
            if matches!(
                via,
                CallEdgeKind::Callback | CallEdgeKind::Decorator | CallEdgeKind::Getter
            ) {
                continue;
            }
            let path = index.paths[*file_id as usize].clone();
            let Some(site_file) = self.open(&path) else {
                continue;
            };
            let flow = &self.files[site_file].flow;
            // The table is a snapshot: skip a call the file no longer has.
            let Some(call) = flow.calls.get(*call_index as usize) else {
                continue;
            };
            let expected = index
                .sites
                .get(&path)
                .and_then(|sites| sites.calls.get(*call_index as usize))
                .map(|(range, _)| *range);
            if expected != Some(call.range) {
                continue;
            }
            if let Some(node) = flow.exact(call.range) {
                sites.push((site_file, node));
            }
        }
        sites
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        file: usize,
        node: u32,
        via: FlowEdgeKind,
        index: Option<u32>,
        depth: u32,
        from: Option<(usize, u32)>,
        boundary: bool,
    ) -> Option<(usize, u32)> {
        if let Some(&existing) = self.files[file].step_at.get(&(node, via, index)) {
            return Some((file, existing));
        }
        if self.step_count >= RESULT_LIMIT {
            self.truncated = true;
            return None;
        }
        self.step_count += 1;
        let target = &mut self.files[file];
        let n = &target.flow.nodes[node as usize];
        let step = FlowStep {
            range: n.range,
            kind: n.kind,
            via,
            name: n.name.as_deref().map(str::to_string),
            index,
            depth,
            boundary,
            from: from.map(|(_, step)| step),
            from_file: from
                .and_then(|(from_file, _)| (from_file != file).then_some(from_file as u32)),
            stop: false,
            crossing: None,
        };
        target.steps.push(step);
        let at = target.steps.len() as u32 - 1;
        target.step_at.insert((node, via, index), at);
        Some((file, at))
    }

    /// Parameter bindings of a function at a position (several for a
    /// destructured parameter).
    fn parameters(&self, file: usize, function: u32, position: u32) -> Vec<u32> {
        let flow = &self.files[file].flow;
        (0..flow.nodes.len() as u32)
            .filter(|&n| {
                let node = &flow.nodes[n as usize];
                node.binding
                    && node.kind == FlowNodeKind::Parameter
                    && node.index == Some(position)
                    && node.function == Some(function)
            })
            .collect()
    }

    fn receivers(&self, file: usize, function: u32) -> Vec<u32> {
        receiver_nodes(&self.files[file].flow, function)
    }
}

pub(crate) fn receiver_nodes(flow: &FileFlow, function: u32) -> Vec<u32> {
    let mut receivers: Vec<_> = flow
        .explicit_this
        .iter()
        .filter_map(|(&node, &owner)| (owner == function).then_some(node))
        .collect();
    receivers.sort_unstable();
    receivers
}

/// [`data_flow`] with `interprocedural: true`.
fn data_flow_interprocedural(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    options: FlowOptions,
) -> FlowResult {
    let mut walk = Walk {
        host,
        backward: options.direction == FlowDirection::Backward,
        files: Vec::new(),
        file_ids: HashMap::new(),
        callers: None,
        truncated: false,
        step_count: 0,
    };
    let max_callers = options.max_callers.unwrap_or(DEFAULT_MAX_CALLERS) as usize;
    // A cap cut the answer short (it goes on with what it has).
    let mut capped = false;
    let Some(file) = walk.open(&host.canonical(path)) else {
        return FlowResult::default();
    };
    let Some(start) = walk.files[file].flow.locate(range) else {
        return FlowResult::default();
    };
    let backward = walk.backward;
    let mut seen: HashSet<WalkAt> = HashSet::from([(file, start, CallContext::default())]);
    let mut queue: VecDeque<Queued> =
        VecDeque::from([((file, start, CallContext::default()), 0, None)]);

    // Leaving a function not entered through a call: where to, within the caps.
    // Returns the call sites with their context, and whether a cap cut them.
    let ascend = |walk: &mut Walk, file: usize, function: u32, context: &CallContext| {
        if context.ascents >= MAX_ASCENTS {
            return (Vec::new(), true);
        }
        let mut sites = walk.call_sites(file, function);
        let cut = sites.len() > max_callers;
        sites.truncate(max_callers);
        let up = CallContext {
            stack: Vec::new(),
            ascents: context.ascents + 1,
        };
        let sites: Vec<_> = sites.into_iter().map(|site| (site, up.clone())).collect();
        (sites, cut)
    };

    while let Some(((file, current, context), depth, reached_by)) = queue.pop_front() {
        if walk.truncated || options.max_depth.is_some_and(|max| depth >= max) {
            continue;
        }
        let flow = Arc::clone(&walk.files[file].flow);
        let node = flow.nodes[current as usize].clone();
        // (file, node, via, index, boundary, follow, entered call)
        let mut next: Vec<NextStep> = Vec::new();

        // A call into the workspace: its result is what the callee returns
        // (while the call stack has room; past that, the call is unknown).
        let inner = context.enter((file, current));
        let resolved_call = node.kind == FlowNodeKind::Call && inner.is_some() && {
            let targets = walk.targets(file, current);
            if backward {
                for &(target_file, function, _, _) in &targets {
                    let target_flow = Arc::clone(&walk.files[target_file].flow);
                    let function_node = target_flow.functions[function as usize].node;
                    for &(value, edge) in &target_flow.in_edges[function_node as usize] {
                        if edge == FlowEdgeKind::Return {
                            next.push((
                                target_file,
                                value,
                                FlowEdgeKind::Return,
                                None,
                                is_boundary(target_flow.nodes[value as usize].kind),
                                true,
                                inner.clone().unwrap_or_default(),
                            ));
                        }
                    }
                }
            }
            !targets.is_empty()
        };

        // A parameter: the arguments at its callers (only the call the walk
        // came in through, when it did).
        let input = if node.binding && node.kind == FlowNodeKind::Parameter {
            node.function.zip(node.index).map(|(f, p)| (f, Some(p)))
        } else {
            flow.explicit_this.get(&current).map(|&f| (f, None))
        };
        if backward {
            if let Some((function, position)) = input {
                let sites = match context.stack.split_last() {
                    Some((site, rest)) => vec![(
                        *site,
                        CallContext {
                            stack: rest.to_vec(),
                            ascents: context.ascents,
                        },
                    )],
                    None => {
                        let (sites, cut) = ascend(&mut walk, file, function, &context);
                        capped |= cut;
                        sites
                    }
                };
                for ((site_file, call_node), site_context) in sites {
                    let site_flow = Arc::clone(&walk.files[site_file].flow);
                    let call = &site_flow.calls[site_flow.call_by_node[&call_node] as usize];
                    let args: Vec<_> = walk
                        .targets(site_file, call_node)
                        .into_iter()
                        .filter(|(to_file, target, _, _)| *to_file == file && *target == function)
                        .filter_map(|(_, _, bound, mode)| {
                            let Some(position) = position else {
                                return bound.receiver_at(&walk.files[site_file].path, call, mode);
                            };
                            let bound = bound.args?;
                            if let Some(input) = bound.get(position as usize) {
                                return Some(input.clone());
                            }
                            if !call.arg_names.is_empty() && host.parameter_inputs() {
                                return None;
                            }
                            let argument = *mode
                                .args(&site_flow, call)?
                                .get(position as usize - bound.len())?;
                            Some(ArgumentSite {
                                path: walk.files[site_file].path.clone(),
                                node: argument,
                            })
                        })
                        .collect();
                    for input in project_arguments(host, &flow, current, args) {
                        let Some(input_file) = walk.open(&input.path) else {
                            continue;
                        };
                        let argument = input.node;
                        let n = &walk.files[input_file].flow.nodes[argument as usize];
                        let boundary = is_boundary(n.kind);
                        let input_context =
                            if input_file == site_file && n.function == call.function {
                                site_context.clone()
                            } else {
                                // A value captured by bind may have been
                                // evaluated in a different function from
                                // the invocation. Its caller is not ours.
                                CallContext {
                                    stack: Vec::new(),
                                    ascents: site_context.ascents,
                                }
                            };
                        next.push((
                            input_file,
                            argument,
                            if position.is_some() {
                                FlowEdgeKind::Assign
                            } else {
                                FlowEdgeKind::Receiver
                            },
                            position,
                            boundary,
                            true,
                            input_context,
                        ));
                    }
                }
            }
        }

        let edges: Vec<(u32, FlowEdgeKind)> = if backward {
            flow.in_edges[current as usize].to_vec()
        } else {
            flow.out_edges[current as usize].to_vec()
        };
        for (other, edge) in edges {
            let call_edge = matches!(edge, FlowEdgeKind::Argument | FlowEdgeKind::Receiver);
            if backward && (edge == FlowEdgeKind::Return || (call_edge && !options.through_calls)) {
                continue;
            }
            // The callee is known: its returns stand for "derived from the
            // arguments".
            if backward && call_edge && resolved_call {
                continue;
            }
            if !options.through_calls {
                let pair = if backward {
                    (other, current)
                } else {
                    (current, other)
                };
                if flow.model_edges.contains(&pair) {
                    continue;
                }
            }
            if !backward && edge == FlowEdgeKind::Argument {
                if let Some(&call) = flow.call_by_node.get(&other) {
                    let path = walk.files[file].path.clone();
                    let bindings = bind_invocations(host, &path, &flow, &flow.calls[call as usize]);
                    for (target, function, bound) in bindings {
                        let Some(target_file) = walk.open(&target) else {
                            continue;
                        };
                        let source = ArgumentSite {
                            path: path.clone(),
                            node: current,
                        };
                        let is_receiver = bound.receiver.as_ref() == Some(&source);
                        let positions: Vec<_> = bound
                            .args
                            .as_deref()
                            .unwrap_or_default()
                            .iter()
                            .enumerate()
                            .filter_map(|(at, input)| (input == &source).then_some(at as u32))
                            .collect();
                        if !is_receiver && positions.is_empty() {
                            continue;
                        }
                        let (sites, cut) = ascend(&mut walk, target_file, function, &context);
                        capped |= cut;
                        for ((site_file, call_node), _) in sites {
                            let Some(inner) = context.enter((site_file, call_node)) else {
                                continue;
                            };
                            let site_flow = Arc::clone(&walk.files[site_file].flow);
                            let invocation =
                                &site_flow.calls[site_flow.call_by_node[&call_node] as usize];
                            let mut receiver_here = false;
                            let mut args_here = false;
                            for (f, fun, capture, _) in walk.targets(site_file, call_node) {
                                if f != target_file || fun != function {
                                    continue;
                                }
                                receiver_here |= is_receiver
                                    && !invocation.is_new
                                    && capture.receiver.as_ref() == Some(&source);
                                args_here |= bound.args.as_ref().is_some_and(|prefix| {
                                    capture
                                        .args
                                        .as_ref()
                                        .is_some_and(|args| args.starts_with(prefix))
                                });
                            }
                            if receiver_here {
                                for node in walk.receivers(target_file, function) {
                                    next.push((
                                        target_file,
                                        node,
                                        FlowEdgeKind::Receiver,
                                        None,
                                        false,
                                        true,
                                        inner.clone(),
                                    ));
                                }
                            }
                            if !args_here {
                                continue;
                            }
                            for &position in &positions {
                                for parameter in walk.parameters(target_file, function, position) {
                                    if !walk.files[target_file]
                                        .flow
                                        .parameter_properties
                                        .contains_key(&parameter)
                                    {
                                        next.push((
                                            target_file,
                                            parameter,
                                            FlowEdgeKind::Assign,
                                            Some(position),
                                            false,
                                            true,
                                            inner.clone(),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                let inner = context.enter((file, other));
                let targets = if inner.is_some() {
                    walk.targets(file, other)
                } else {
                    Vec::new()
                };
                if let (false, Some(inner)) = (targets.is_empty(), inner) {
                    // Into the callee's parameter, remembering the call.
                    if let Some(&call) = flow.call_by_node.get(&other) {
                        let call = &flow.calls[call as usize];
                        for (target_file, function, bound, mode) in targets {
                            if mode.receiver(call) == Some(current) {
                                for node in walk.receivers(target_file, function) {
                                    next.push((
                                        target_file,
                                        node,
                                        FlowEdgeKind::Receiver,
                                        None,
                                        false,
                                        true,
                                        inner.clone(),
                                    ));
                                }
                            }
                            if host.parameter_inputs() && !call.arg_names.is_empty() {
                                continue;
                            }
                            let Some(position) = mode
                                .args(&flow, call)
                                .and_then(|args| args.iter().position(|a| *a == current))
                            else {
                                continue;
                            };
                            let Some(bound) = bound.args else { continue };
                            let position = (position + bound.len()) as u32;
                            for parameter in walk.parameters(target_file, function, position) {
                                if walk.files[target_file]
                                    .flow
                                    .parameter_properties
                                    .contains_key(&parameter)
                                {
                                    continue;
                                }
                                next.push((
                                    target_file,
                                    parameter,
                                    FlowEdgeKind::Assign,
                                    Some(position),
                                    false,
                                    true,
                                    inner.clone(),
                                ));
                            }
                        }
                    }
                    continue;
                }
            }
            if !backward && edge == FlowEdgeKind::Return {
                // Out of the function: to the call it was entered through, or
                // to every call site.
                let Some(&function) = flow.fn_by_node.get(&other) else {
                    continue;
                };
                let sites = match context.stack.split_last() {
                    Some((site, rest)) => vec![(
                        *site,
                        CallContext {
                            stack: rest.to_vec(),
                            ascents: context.ascents,
                        },
                    )],
                    None => {
                        let (sites, cut) = ascend(&mut walk, file, function, &context);
                        capped |= cut;
                        sites
                    }
                };
                for ((site_file, call_node), site_context) in sites {
                    next.push((
                        site_file,
                        call_node,
                        FlowEdgeKind::Return,
                        None,
                        false,
                        true,
                        site_context,
                    ));
                }
                continue;
            }
            let n = &flow.nodes[other as usize];
            let index = if edge == FlowEdgeKind::Argument {
                let (call, argument) = if backward {
                    (current, other)
                } else {
                    (other, current)
                };
                flow.call_by_node.get(&call).and_then(|c| {
                    flow.calls[*c as usize]
                        .args
                        .iter()
                        .position(|a| *a == argument)
                        .map(|p| p as u32)
                })
            } else {
                n.index
            };
            let follow = !(!backward
                && (edge == FlowEdgeKind::Store || (call_edge && !options.through_calls)));
            next.push((
                file,
                other,
                edge,
                index,
                backward && is_boundary(n.kind),
                follow,
                context.clone(),
            ));
        }

        for (to_file, to, via, index, boundary, follow, to_context) in next {
            // Parameters and calls are boundaries only when the walk cannot
            // go on through them.
            let boundary = boundary && {
                let kind = walk.files[to_file].flow.nodes[to as usize].kind;
                match kind {
                    FlowNodeKind::Call => walk.targets(to_file, to).is_empty(),
                    FlowNodeKind::Parameter => {
                        let n = walk.files[to_file].flow.nodes[to as usize].clone();
                        match (n.function, n.binding) {
                            (Some(function), true) => {
                                to_context.stack.is_empty()
                                    && (to_context.ascents >= MAX_ASCENTS
                                        || walk.call_sites(to_file, function).is_empty())
                            }
                            _ => true,
                        }
                    }
                    _ => true,
                }
            };
            let Some(step) = walk.push(to_file, to, via, index, depth + 1, reached_by, boundary)
            else {
                break;
            };
            let stop = !follow || options.stop_at.contains(via);
            if stop {
                continue;
            }
            if seen.len() >= MAX_WALK_STATES {
                capped = true;
                continue;
            }
            if seen.insert((to_file, to, to_context.clone())) {
                queue.push_back(((to_file, to, to_context), depth + 1, Some(step)));
            }
        }
    }

    FlowResult {
        files: walk
            .files
            .into_iter()
            .map(|f| FileFlowSteps {
                file_path: f.path,
                content: f.content,
                steps: f.steps,
            })
            .collect(),
        truncated: walk.truncated || capped,
    }
}

pub(crate) fn is_boundary(kind: FlowNodeKind) -> bool {
    matches!(
        kind,
        FlowNodeKind::Parameter
            | FlowNodeKind::Import
            | FlowNodeKind::Global
            | FlowNodeKind::This
            | FlowNodeKind::Call
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_invocation_keeps_receiver_separate_from_positional_arguments() {
        let range = ByteRange::new(0, 20);
        let mut flow = FileFlow::default();
        let mut call = CallFact {
            range,
            function: None,
            callee: CalleeFact::Member {
                object: 7,
                property: Arc::from("apply"),
            },
            callee_text: Arc::from("f.apply"),
            args: Box::new([10, 11]),
            arg_names: Box::default(),
            is_new: false,
            is_jsx: false,
        };
        flow.apply_arguments.insert(range, Box::new([12, 13]));
        assert_eq!(ArgumentMode::Direct.args(&flow, &call), Some(&[10, 11][..]));
        assert_eq!(ArgumentMode::Direct.receiver(&call), None);
        assert_eq!(ArgumentMode::Call.args(&flow, &call), Some(&[11][..]));
        assert_eq!(ArgumentMode::Apply.args(&flow, &call), Some(&[12, 13][..]));
        assert_eq!(ArgumentMode::Apply.receiver(&call), Some(10));
        flow.apply_arguments.clear();
        assert_eq!(ArgumentMode::Apply.args(&flow, &call), None);
        assert_eq!(ArgumentMode::Apply.receiver(&call), Some(10));
        call.arg_names = Box::new([None, Some(Arc::from("..."))]);
        assert_eq!(ArgumentMode::Call.args(&flow, &call), None);
        assert_eq!(ArgumentMode::Call.receiver(&call), Some(10));
        call.arg_names.swap(0, 1);
        assert_eq!(ArgumentMode::Call.receiver(&call), None);
    }
}
