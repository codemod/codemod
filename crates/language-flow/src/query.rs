//! Queries over [FileFlow] facts: value flow, mutations and the call graph.
//!
//! Value flow and mutations stay inside one module. The call graph crosses
//! modules: an imported callee is resolved by the host, which is the same
//! import/re-export resolution that answers go-to-definition.

use crate::facts::{Accessor, CallFact, CalleeFact, ClassMemberFact, FileFlow, Name, TypeDeclKind};
use crate::once::BuildOnce;
use crate::property::Scope;
use crate::types;
use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphEntry, CallGraphFile, CallGraphOptions,
    CallGraphResult, EntryPoint, FileFlowSteps, FlowDirection, FlowEdgeKind, FlowNodeKind,
    FlowOptions, FlowResult, FlowStep, FunctionRef, Mutation, MutationKind, MutationOptions,
    MutationsResult, SemanticError, ThroughCalls, UnparsedFile,
};
use parking_lot::RwLock;
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `file`'s text ([`FlowHost::content`]) when `keep` holds for it. The
/// text is checked first ([`FlowHost::text`]), so a scan of the workspace
/// builds facts only for the files it keeps.
/// Whether `text` has `finder`'s needle: [`str::contains`], faster on a
/// scan of every file of the workspace.
pub(crate) fn has(finder: &memchr::memmem::Finder<'_>, text: &str) -> bool {
    finder.find(text.as_bytes()).is_some()
}

pub(crate) fn content_with(
    host: &dyn FlowHost,
    file: &Path,
    keep: impl Fn(&str) -> bool,
) -> Option<Arc<str>> {
    if !host.text(file).is_some_and(|text| keep(&text)) {
        return None;
    }
    host.content(file).filter(|content| keep(content))
}

/// Most steps or call-graph entries one query returns.
const RESULT_LIMIT: usize = 50_000;

/// What the queries need from an analyzer.
pub trait FlowHost: Sync {
    /// The path files are cached under.
    fn canonical(&self, path: &Path) -> PathBuf;
    /// Facts for a file, built on first use.
    fn flow(&self, path: &Path) -> Option<Arc<FileFlow>>;
    fn content(&self, path: &Path) -> Option<Arc<str>>;
    /// A file's text, for a scan that skips files without a name: where
    /// [`FlowHost::content`] has a text, the same one (None only where it
    /// has none). A host may answer without building the file's facts,
    /// which a scan of the workspace then builds only for the files it
    /// keeps.
    fn text(&self, path: &Path) -> Option<Arc<str>> {
        self.content(path)
    }
    /// Where the export export_name of the module specifier (imported
    /// from the file from) is declared: the declaring file and the range of
    /// the declaration's name, or of the export site when it has no name.
    fn resolve_import(
        &self,
        from: &Path,
        specifier: &str,
        export_name: &str,
    ) -> Option<(PathBuf, ByteRange)>;
    /// The file a module specifier (in the file from) resolves to, for
    /// `require()`. None when it does not resolve to a workspace file.
    fn module_path(&self, _from: &Path, _specifier: &str) -> Option<PathBuf> {
        None
    }
    /// When `name` is not declared in the module `specifier` but is a module
    /// of its own (Python's `from pkg import mod`), a specifier for it, seen
    /// from the same file.
    fn submodule(&self, _from: &Path, _specifier: &str, _name: &str) -> Option<String> {
        None
    }
    /// Where a name the file `from` uses but does not bind is declared,
    /// when one of its star imports (Python's `from m import *`) brings it
    /// in: as for [`FlowHost::resolve_import`].
    fn resolve_unbound(&self, _from: &Path, _name: &str) -> Option<(PathBuf, ByteRange)> {
        None
    }
    /// Every file a "who calls this" query has to look at.
    fn workspace_files(&self) -> Vec<PathBuf>;
    /// Why the module specifier (imported from the file from) could not be
    /// parsed, when it resolves to a file that does not parse.
    fn import_parse_error(&self, from: &Path, specifier: &str) -> Option<UnparsedFile>;
    /// Workspace files that could not be parsed.
    fn parse_failures(&self) -> Vec<UnparsedFile>;
    /// Where the callers table is kept between queries. None rebuilds it on
    /// every callers query.
    fn caller_index(&self) -> Option<&CallerIndexSlot>;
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
    /// Whether [`FlowHost::typed_method_targets`] answers a method call the
    /// values leave unresolved before the receiver's declared type does:
    /// a type checker's answer stays what it was, and declared types only
    /// fill in where it has none. Default: declared types first.
    fn checker_first(&self) -> bool {
        false
    }
    /// The class (file, class node) instances of which the call at `node`
    /// gives, when the host knows it from more than the values and declared
    /// types: Python's well-known ORM calls (`session.get(Order, id)`).
    /// Only asked for a call that resolves to no workspace function.
    fn call_result_class(
        &self,
        _path: &Path,
        _flow: &Arc<FileFlow>,
        _node: u32,
    ) -> Option<(PathBuf, u32)> {
        None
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
    let values_mode = options.through_calls == ThroughCalls::Values;
    let mut summaries = crate::summary::Summaries::new(host);

    while let Some((current, depth, reached_by)) = queue.pop_front() {
        if options.max_depth.is_some_and(|max| depth >= max) {
            continue;
        }
        let mut edges: Vec<(u32, FlowEdgeKind)> = if backward {
            flow.in_edges[current as usize].to_vec()
        } else {
            flow.out_edges[current as usize].to_vec()
        };
        // The same property in other functions of this file.
        edges.extend(
            crate::property::links(host, &path, &flow, current, backward, Scope::File)
                .into_iter()
                .map(|(_, _, link)| (link, FlowEdgeKind::Field)),
        );
        if values_mode {
            edges.extend(
                crate::values::mutate_links(&flow, current, backward)
                    .into_iter()
                    .map(|link| (link, FlowEdgeKind::Mutate)),
            );
        }
        for (other, edge) in edges {
            let call_edge = matches!(edge, FlowEdgeKind::Argument | FlowEdgeKind::Receiver);
            let blocked = call_edge
                && crate::values::call_blocked(
                    options.through_calls,
                    &mut summaries,
                    &path,
                    &flow,
                    current,
                    other,
                    edge,
                    backward,
                );
            if backward && (edge == FlowEdgeKind::Return || blocked) {
                continue;
            }
            // A builtin model's edge goes through a call (`p.then(cb)`).
            if options.through_calls.none() {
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
                    statement: flow.statement_of(other, Some(current), edge, backward),
                });
                Some(steps.len() as u32 - 1)
            };
            // A returned or stored value leaves the function or goes into the
            // heap: reported, not followed (a store goes on to the reads of
            // the property in other functions, `field`).
            let stop = options.stop_at.contains(edge)
                || (!backward
                    && (edge == FlowEdgeKind::Return
                        || (edge == FlowEdgeKind::Store
                            && crate::property::links(
                                host,
                                &path,
                                &flow,
                                other,
                                false,
                                Scope::File,
                            )
                            .is_empty())
                        || blocked));
            if !stop && seen_nodes.insert(other) {
                queue.push_back((other, depth + 1, this_step));
            }
        }
    }

    FlowResult {
        files: vec![FileFlowSteps {
            file_path: path,
            content: content.to_string(),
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

/// Where a callee expression's value comes from.
pub(crate) enum Origin {
    /// A function, class, object literal or call result.
    Node(PathBuf, Arc<FileFlow>, u32),
    /// import * as ns from specifier, seen from a file.
    Namespace(PathBuf, String),
}

/// Follow a value back to the functions, classes and objects it may be,
/// through local aliases and imports.
pub(crate) fn origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    start: u32,
    seen: &mut HashSet<(PathBuf, u32)>,
    out: &mut Vec<Origin>,
) {
    let mut stack = vec![start];
    while let Some(current) = stack.pop() {
        if !seen.insert((path.to_path_buf(), current)) {
            continue;
        }
        let node = &flow.nodes[current as usize];
        match node.kind {
            FlowNodeKind::Call => {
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
            FlowNodeKind::Import => {
                if let Some(import) = flow.imports.get(&current) {
                    if import.namespace {
                        out.push(Origin::Namespace(path.to_path_buf(), import.module.clone()));
                    } else if let Some((target, range)) =
                        host.resolve_import(path, &import.module, &import.name)
                    {
                        origins_at(host, &target, range, seen, out);
                    } else if let Some(specifier) =
                        host.submodule(path, &import.module, &import.name)
                    {
                        out.push(Origin::Namespace(path.to_path_buf(), specifier));
                    } else {
                        // A CommonJS module imported with `import`.
                        let name = (import.name != "default").then_some(import.name.as_str());
                        commonjs_export(host, path, &import.module, name, seen, out);
                    }
                }
                continue;
            }
            // A name no scope binds: what a star import brings in.
            FlowNodeKind::Global if !flow.star_imports.is_empty() => {
                if let Some(name) = node.name.as_deref() {
                    if let Some((target, range)) = host.resolve_unbound(path, name) {
                        origins_at(host, &target, range, seen, out);
                    }
                }
                continue;
            }
            _ => {}
        }
        // `repo: OrderRepository`: whatever the declared type may be.
        if let Some(&declared) = flow.annotations.get(&current) {
            stack.push(declared);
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
            origins(host, path, flow, object, seen, &mut bases);
            for base in &bases {
                member_origins(host, base, name, seen, out);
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

/// Calls whose returns are being followed nest at most this deep.
const MAX_RETURN_DEPTH: usize = 8;

/// The calls returned_origins is resolving, on this thread.
static RETURNS: crate::walk::Stack = crate::walk::Stack {
    name: "returns",
    limit: Some(MAX_RETURN_DEPTH),
};

/// The values a call may return: the return values of the workspace
/// functions it calls (`const [s, setS] = createSignal()`).
fn returned_origins(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call_node: u32,
    seen: &mut HashSet<(PathBuf, u32)>,
    out: &mut Vec<Origin>,
) {
    let Some(&call) = flow.call_by_node.get(&call_node) else {
        return;
    };
    let call = &flow.calls[call as usize];
    if call.is_new || call.is_jsx {
        return;
    }
    // f.bind(…) is f, with some arguments filled in.
    if let CalleeFact::Member { object, property } = &call.callee {
        if &**property == "bind" {
            origins(host, path, flow, *object, seen, out);
            return;
        }
    }
    // Resolving the call starts a new walk (call_targets), which can come
    // back here: f()() inside f, chains of factories. Each call is entered
    // once per walk, and no deeper than MAX_RETURN_DEPTH.
    let Some(key) = crate::walk::check(&RETURNS, path, call_node, 0) else {
        return;
    };
    let _entered = key.enter();
    let targets = call_targets(host, path, flow, call);
    // A queued function's result is not the call's (`task.delay(x)`).
    for (target_path, target, _) in targets
        .into_iter()
        .filter(|(_, _, via)| *via != CallEdgeKind::Queue)
    {
        let Some(target_flow) = host.flow(&target_path) else {
            continue;
        };
        let function_node = target_flow.functions[target as usize].node;
        let mut returned: Vec<u32> = target_flow.in_edges[function_node as usize]
            .iter()
            .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
            .map(|(value, _)| *value)
            .collect();
        // `def get_repo() -> Repo`: what the declared return type may be.
        if let Some(&declared) = target_flow.annotations.get(&function_node) {
            returned.push(declared);
        }
        for value in returned {
            origins(host, &target_path, &target_flow, value, seen, out);
        }
    }
}

/// What a CommonJS module exports: `module.exports` as a whole (name
/// None), or one property of it (`exports.f = …`, `module.exports = { f }`).
fn commonjs_export(
    host: &dyn FlowHost,
    from: &Path,
    specifier: &str,
    name: Option<&str>,
    seen: &mut HashSet<(PathBuf, u32)>,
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
    seen: &mut HashSet<(PathBuf, u32)>,
    out: &mut Vec<Origin>,
) {
    let Some(flow) = host.flow(path) else {
        return;
    };
    if let Some(node) = flow.exact(range) {
        origins(host, path, &flow, node, seen, out);
        return;
    }
    let inside: Vec<(u32, ByteRange)> = flow
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            n.range.is_within(&range)
                && matches!(
                    n.kind,
                    FlowNodeKind::Function | FlowNodeKind::Class | FlowNodeKind::Object
                )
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
    origins(host, path, flow, node, &mut HashSet::new(), &mut found);
    let mut functions = Vec::new();
    for origin in &found {
        if let Origin::Node(_, origin_flow, origin_node) = origin {
            if origin_flow.nodes[*origin_node as usize].kind == FlowNodeKind::Function {
                functions_of(host, origin, &mut functions);
            }
        }
    }
    functions
}

/// A declaration [member_of_call_result] lands on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberDeclaration {
    pub path: PathBuf,
    /// The name as written in the declaration (the method key, the
    /// property, the function's name), else the whole value.
    pub range: ByteRange,
    pub name: Option<String>,
    pub kind: language_core::SymbolKind,
}

/// The declaration `name_range` (the property in `f().name`,
/// `new C().name`, or `x.name` where `x` holds what a call returns) means:
/// the member of what the callee returns or constructs. One declaration,
/// or None when there is none or several: nothing is guessed.
pub fn member_of_call_result(
    host: &dyn FlowHost,
    path: &Path,
    name_range: ByteRange,
) -> Option<MemberDeclaration> {
    let flow = host.flow(path)?;
    let content = host.content(path)?;
    let name = content.get(name_range.start as usize..name_range.end as usize)?;
    // The member expression ends with its property.
    let member = (0..flow.nodes.len() as u32).find(|&index| {
        let node = &flow.nodes[index as usize];
        node.kind == FlowNodeKind::Member
            && node.range.end == name_range.end
            && node.range.start < name_range.start
            && node.name.as_deref() == Some(name)
    })?;
    let object = flow.in_edges[member as usize]
        .iter()
        .find(|(_, edge)| *edge == FlowEdgeKind::Property)
        .map(|(object, _)| *object)?;
    // Only a call's result: other members keep their answer.
    let mut bases = Vec::new();
    origins(host, path, &flow, object, &mut HashSet::new(), &mut bases);
    let from_call = bases.iter().any(|base| {
        matches!(base, Origin::Node(_, f, n) if f.nodes[*n as usize].kind == FlowNodeKind::Call)
    });
    if !from_call {
        return None;
    }
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    for base in &bases {
        member_origins(host, base, name, &mut seen, &mut found);
    }
    let mut declarations: Vec<MemberDeclaration> = Vec::new();
    for origin in &found {
        let Origin::Node(origin_path, origin_flow, node) = origin else {
            continue;
        };
        let fact = &origin_flow.nodes[*node as usize];
        let declaration = match fact.kind {
            FlowNodeKind::Function => {
                let function = origin_flow
                    .fn_by_node
                    .get(node)
                    .map(|f| &origin_flow.functions[*f as usize]);
                let kind = if function.is_some_and(|f| f.class_node.is_some()) {
                    language_core::SymbolKind::Method
                } else {
                    language_core::SymbolKind::Function
                };
                MemberDeclaration {
                    path: origin_path.clone(),
                    range: function.and_then(|f| f.name_range).unwrap_or(fact.range),
                    name: function.and_then(|f| f.name.as_deref()).map(str::to_string),
                    kind,
                }
            }
            FlowNodeKind::Class => MemberDeclaration {
                path: origin_path.clone(),
                range: fact.range,
                name: fact.name.as_deref().map(str::to_string),
                kind: language_core::SymbolKind::Class,
            },
            _ => continue,
        };
        if !declarations.contains(&declaration) {
            declarations.push(declaration);
        }
    }
    match declarations.len() {
        1 => declarations.pop(),
        _ => None,
    }
}

/// A class or interface member declaration a member access lands on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DeclaredMember {
    path: PathBuf,
    owner: MemberOwner,
    fact: ClassMemberFact,
}

/// What declares a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MemberOwner {
    /// A class node.
    Class(u32),
    /// An interface (index into [FileFlow::type_decls]).
    Interface(u32),
}

/// The member expression whose property is at `name_range` (`x` or `#x`
/// in `this.x`, `svc.x`, `this.#x`): its node, its object's node, and the
/// name as the class declares it (`#x` for a private member).
fn member_access_at(
    flow: &FileFlow,
    content: &str,
    name_range: ByteRange,
) -> Option<(u32, u32, String)> {
    let (start, end) = (name_range.start as usize, name_range.end as usize);
    let text = content.get(start..end)?;
    let (bare, private) = match text.strip_prefix('#') {
        Some(bare) => (bare, true),
        None => (text, content.get(..start)?.ends_with('#')),
    };
    if bare.is_empty() {
        return None;
    }
    let member = flow.nodes.iter().position(|node| {
        node.kind == FlowNodeKind::Member
            && node.range.end == name_range.end
            && node.range.start < name_range.start
            && node.name.as_deref() == Some(bare)
    })? as u32;
    // `a.x`, `a.#x`; not `a["x"]`, whose object comes in as an element.
    let object = flow.in_edges[member as usize]
        .iter()
        .find(|(_, edge)| *edge == FlowEdgeKind::Property)
        .map(|(object, _)| *object)?;
    let name = if private {
        format!("#{bare}")
    } else {
        bare.to_string()
    };
    Some((member, object, name))
}

/// The bindings whose declared types name what `start` may hold
/// (`other: Svc`), through local aliases.
pub(crate) fn declared_type_names(flow: &FileFlow, start: u32) -> Vec<u32> {
    let mut seen = HashSet::new();
    let mut stack = vec![start];
    let mut found = Vec::new();
    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        if let Some(&named) = flow.type_names.get(&current) {
            found.push(named);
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
    found
}

/// The classes the object of a member access is an instance of (or is,
/// for a static access): `this` in a class body, `super`, a `new C()`,
/// what holds one, a parameter or variable declared as `C`, the class
/// itself.
fn receiver_classes(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    member: u32,
    object: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    if flow.nodes[object as usize].kind == FlowNodeKind::This {
        return flow
            .this_class
            .get(&object)
            .map(|class| vec![(path.to_path_buf(), Arc::clone(flow), *class)])
            .unwrap_or_default();
    }
    if flow.super_nodes.contains(&object) {
        return match flow.class_of(flow.nodes[member as usize].function) {
            Some(class) => parent_classes(host, path, flow, class),
            None => Vec::new(),
        };
    }
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    origins(host, path, flow, object, &mut seen, &mut found);
    for named in declared_type_names(flow, object) {
        origins(host, path, flow, named, &mut seen, &mut found);
    }
    classes_of_origins(host, &found)
}

/// The classes a value may be an instance of (or be): a `new C()`, what
/// holds one, the class itself.
pub(crate) fn value_classes(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let mut found = Vec::new();
    origins(host, path, flow, node, &mut HashSet::new(), &mut found);
    classes_of_origins(host, &found)
}

/// The one class the value at `node` is (the class itself, here or through
/// an import), as (file, class node). None when it may be anything else.
pub fn class_value(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Option<(PathBuf, u32)> {
    let mut found = Vec::new();
    origins(host, path, flow, node, &mut HashSet::new(), &mut found);
    let mut class = None;
    for origin in found {
        let Origin::Node(p, f, n) = origin else {
            return None;
        };
        if f.nodes[n as usize].kind != FlowNodeKind::Class {
            return None;
        }
        match &class {
            Some((q, m)) if *q != p || *m != n => return None,
            Some(_) => {}
            None => class = Some((p, n)),
        }
    }
    class
}

fn classes_of_origins(host: &dyn FlowHost, found: &[Origin]) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let mut classes: Vec<(PathBuf, Arc<FileFlow>, u32)> = Vec::new();
    let mut push = |found_path: &PathBuf, found_flow: &Arc<FileFlow>, class: u32| {
        if !classes
            .iter()
            .any(|(p, _, c)| p == found_path && *c == class)
        {
            classes.push((found_path.clone(), Arc::clone(found_flow), class));
        }
    };
    for origin in found {
        let Origin::Node(origin_path, origin_flow, node) = origin else {
            continue;
        };
        match origin_flow.nodes[*node as usize].kind {
            FlowNodeKind::Class => push(origin_path, origin_flow, *node),
            // `new C()`, or `C()` where calling a class makes an instance.
            FlowNodeKind::Call => {
                let callee = origin_flow
                    .call_by_node
                    .get(node)
                    .map(|call| &origin_flow.calls[*call as usize])
                    .filter(|call| !call.is_jsx)
                    .and_then(|call| match call.callee {
                        CalleeFact::Node(callee) => Some(callee),
                        CalleeFact::Member { .. } => None,
                    });
                let Some(callee) = callee else {
                    continue;
                };
                let mut callee_origins = Vec::new();
                origins(
                    host,
                    origin_path,
                    origin_flow,
                    callee,
                    &mut HashSet::new(),
                    &mut callee_origins,
                );
                for class in &callee_origins {
                    if let Origin::Node(class_path, class_flow, class_node) = class {
                        if class_flow.nodes[*class_node as usize].kind == FlowNodeKind::Class {
                            push(class_path, class_flow, *class_node);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    classes
}

/// The declarations of `name` in a class, else in the nearest class up its
/// `extends` chain that declares it.
fn declared_members(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class: u32,
    name: &str,
    depth: u32,
    out: &mut Vec<DeclaredMember>,
) {
    let own: Vec<&ClassMemberFact> = flow
        .class_members
        .get(&class)
        .into_iter()
        .flatten()
        .filter(|member| &*member.name == name)
        .collect();
    if !own.is_empty() {
        for fact in own {
            let declared = DeclaredMember {
                path: path.to_path_buf(),
                owner: MemberOwner::Class(class),
                fact: fact.clone(),
            };
            if !out.contains(&declared) {
                out.push(declared);
            }
        }
        return;
    }
    if depth >= MAX_CLASS_DEPTH {
        return;
    }
    for (parent_path, parent_flow, parent) in parent_classes(host, path, flow, class) {
        declared_members(
            host,
            &parent_path,
            &parent_flow,
            parent,
            name,
            depth + 1,
            out,
        );
    }
}

/// The declarations of `name` in an interface, else in the interfaces (or
/// classes) it extends.
fn interface_declared_members(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    decl: u32,
    name: &str,
    depth: u32,
    out: &mut Vec<DeclaredMember>,
) {
    let TypeDeclKind::Interface { members, extends } = &flow.type_decls[decl as usize].kind else {
        return;
    };
    let mut own = false;
    for fact in members.iter().filter(|member| &*member.name == name) {
        own = true;
        let declared = DeclaredMember {
            path: path.to_path_buf(),
            owner: MemberOwner::Interface(decl),
            fact: fact.clone(),
        };
        if !out.contains(&declared) {
            out.push(declared);
        }
    }
    if own || depth >= MAX_CLASS_DEPTH {
        return;
    }
    for parent in extends {
        match types::resolve(host, path, flow, parent, &[], 0) {
            Some(types::Ty::Interface(p, f, d, _)) => {
                interface_declared_members(host, &p, &f, d, name, depth + 1, out);
            }
            Some(types::Ty::Class(p, f, c, _)) => {
                declared_members(host, &p, &f, c, name, depth + 1, out);
            }
            _ => {}
        }
    }
}

/// The declarations of `name` on a declared type.
fn type_declared_members(host: &dyn FlowHost, ty: &types::Ty, name: &str) -> Vec<DeclaredMember> {
    let mut out = Vec::new();
    match ty.for_member(name) {
        Some(types::Ty::Class(p, f, c, _)) => declared_members(host, p, f, *c, name, 0, &mut out),
        Some(types::Ty::Interface(p, f, d, _)) => {
            interface_declared_members(host, p, f, *d, name, 0, &mut out);
        }
        _ => {}
    }
    out
}

/// What a member access means: the class member declarations `name` has on
/// the receiver's classes. When the values give no class, the receiver's
/// declared type (`this.repo.find` with `repo: Repo`, `x: IRepo`,
/// `box.v` with `box: Box<Repo>`): see [types::type_of].
fn member_access_targets(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    member: u32,
    object: u32,
    name: &str,
) -> Vec<DeclaredMember> {
    member_access_targets_with(host, path, flow, member, object, name).0
}

/// [member_access_targets], and whether the answer came from the
/// receiver's declared type rather than its values.
fn member_access_targets_with(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    member: u32,
    object: u32,
    name: &str,
) -> (Vec<DeclaredMember>, bool) {
    let mut out = Vec::new();
    let classes = receiver_classes(host, path, flow, member, object);
    if classes.is_empty() {
        if let Some(ty) = types::type_of(host, path, flow, object, 0) {
            return (type_declared_members(host, &ty, name), true);
        }
    }
    for (class_path, class_flow, class) in classes {
        declared_members(host, &class_path, &class_flow, class, name, 0, &mut out);
    }
    (out, false)
}

/// The class member declaration the property at `name_range` means
/// (`this.x`, `svc.x` where `svc` holds a `new Svc()` or is declared
/// `Svc`, `super.x`): the member of the receiver's class, or of the
/// nearest class up its `extends` chain that declares it. For a getter and
/// setter pair, the first in the source. None when the receiver's class is
/// not known, or it could be more than one class.
pub fn class_member_definition(
    host: &dyn FlowHost,
    path: &Path,
    name_range: ByteRange,
) -> Option<MemberDeclaration> {
    let flow = host.flow(path)?;
    let content = host.content(path)?;
    let (member, object, name) = member_access_at(&flow, &content, name_range)?;
    let (mut targets, typed) = member_access_targets_with(host, path, &flow, member, object, &name);
    if typed && !targets.is_empty() {
        // What the values of a call's result say comes first, as it did
        // before declared types were read (`knex(t).whereRaw`).
        if let Some(found) = member_of_call_result(host, path, name_range) {
            return Some(found);
        }
    }
    let first = targets.first()?;
    if targets
        .iter()
        .any(|t| t.path != first.path || t.owner != first.owner)
    {
        return None;
    }
    targets.sort_by_key(|t| t.fact.range.start);
    let target = targets.swap_remove(0);
    Some(MemberDeclaration {
        path: target.path,
        range: target.fact.range,
        name: Some(target.fact.name.to_string()),
        kind: target.fact.kind,
    })
}

/// The member declared at `range` (its name, or inside it): the class or
/// interface, and the declaration.
fn class_member_declared_at(
    flow: &FileFlow,
    range: ByteRange,
) -> Option<(MemberOwner, ClassMemberFact)> {
    let in_class = flow.class_members.iter().find_map(|(class, members)| {
        members
            .iter()
            .find(|member| range.is_within(&member.range))
            .map(|member| (MemberOwner::Class(*class), member.clone()))
    });
    in_class.or_else(|| {
        flow.type_decls
            .iter()
            .enumerate()
            .find_map(|(index, decl)| match &decl.kind {
                TypeDeclKind::Interface { members, .. } => members
                    .iter()
                    .find(|member| range.is_within(&member.range))
                    .map(|member| (MemberOwner::Interface(index as u32), member.clone())),
                TypeDeclKind::Alias(_) => None,
            })
    })
}

/// The members that answer for `target` too: for an interface's member,
/// the member of the one class in the workspace that implements it; for a
/// class's member, the member of each interface it implements that has no
/// other implementation. Nothing when an interface has several.
fn counterparts(host: &dyn FlowHost, target: &DeclaredMember) -> Vec<DeclaredMember> {
    let mut out = Vec::new();
    let name = &*target.fact.name;
    match target.owner {
        MemberOwner::Interface(decl) => {
            if let [(p, f, c)] = types::implementers(host, &target.path, decl).as_slice() {
                declared_members(host, p, f, *c, name, 0, &mut out);
            }
        }
        MemberOwner::Class(class) => {
            let Some(flow) = host.flow(&target.path) else {
                return out;
            };
            // A Python protocol or abstract class with one concrete
            // subclass answers like an interface with one implementation.
            if flow.abstract_classes.contains(&class) {
                if let [(p, f, c)] = concrete_subclasses(host, &target.path, class).as_slice() {
                    declared_members(host, p, f, *c, name, 0, &mut out);
                }
            }
            for (p, f, parent) in parent_classes(host, &target.path, &flow, class) {
                if !f.abstract_classes.contains(&parent) {
                    continue;
                }
                let only_this = matches!(
                    concrete_subclasses(host, &p, parent).as_slice(),
                    [(sp, _, sc)] if *sp == target.path && *sc == class
                );
                if only_this {
                    declared_members(host, &p, &f, parent, name, 0, &mut out);
                }
            }
            for implemented in flow.class_implements.get(&class).into_iter().flatten() {
                let Some(types::Ty::Interface(p, f, d, _)) =
                    types::resolve(host, &target.path, &flow, implemented, &[], 0)
                else {
                    continue;
                };
                let implementers = types::implementers(host, &p, d);
                let only_this = matches!(
                    implementers.as_slice(),
                    [(ip, _, ic)] if *ip == target.path && *ic == class
                );
                if only_this {
                    interface_declared_members(host, &p, &f, d, name, 0, &mut out);
                }
            }
        }
    }
    out.retain(|member| member != target);
    out
}

/// The classes in the workspace that extend the class `class` of `path`
/// directly and are not abstract themselves.
fn concrete_subclasses(
    host: &dyn FlowHost,
    path: &Path,
    class: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let Some(flow) = host.flow(path) else {
        return Vec::new();
    };
    let Some(name) = flow.nodes[class as usize].name.clone() else {
        return Vec::new();
    };
    let mut files = vec![path.to_path_buf()];
    if !host.single_file() {
        for file in host.workspace_files() {
            let file = host.canonical(&file);
            if !files.contains(&file) {
                files.push(file);
            }
        }
    }
    let mut found = Vec::new();
    let finder = memchr::memmem::Finder::new(&*name);
    for file in files {
        if content_with(host, &file, |text| has(&finder, text)).is_none() {
            continue;
        }
        let Some(file_flow) = host.flow(&file) else {
            continue;
        };
        let mut classes: Vec<u32> = file_flow.class_extends.keys().copied().collect();
        classes.sort_unstable();
        for sub in classes {
            if file_flow.abstract_classes.contains(&sub) {
                continue;
            }
            let extends_it = parent_classes(host, &file, &file_flow, sub)
                .iter()
                .any(|(p, _, c)| p == path && *c == class);
            if extends_it {
                found.push((file.clone(), Arc::clone(&file_flow), sub));
            }
        }
    }
    found
}

/// Uses of the class member whose name is at `range` (a method, accessor,
/// field or constructor parameter property): every `this.x` in the class
/// and its subclasses, and `recv.x` anywhere in the workspace where the
/// receiver is known to be the class or a subclass (see
/// [class_member_definition]). Each use is the property name's range.
/// None when `range` is not on a class member's name.
pub fn class_member_references(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
) -> Option<MemberReferences> {
    let flow = host.flow(path)?;
    let (owner, declared) = class_member_declared_at(&flow, range)?;
    let target = DeclaredMember {
        path: path.to_path_buf(),
        owner,
        fact: declared.clone(),
    };
    let private = declared.name.starts_with('#');
    let bare = declared.name.trim_start_matches('#');
    // An interface's member and its one implementation answer for each
    // other: each other's uses, and the other declaration.
    let others = counterparts(host, &target);
    let mut found: Vec<(PathBuf, ByteRange)> = others
        .iter()
        .map(|other| (other.path.clone(), other.fact.range))
        .collect();
    let mut targets = others;
    targets.push(target);
    let finder = memchr::memmem::Finder::new(bare);
    for file in host.workspace_files() {
        let Some(content) = content_with(host, &file, |text| has(&finder, text)) else {
            continue;
        };
        let Some(file_flow) = host.flow(&file) else {
            continue;
        };
        for node in &file_flow.nodes {
            if node.kind != FlowNodeKind::Member || node.name.as_deref() != Some(bare) {
                continue;
            }
            let end = node.range.end;
            let Some(start) = end.checked_sub(bare.len() as u32) else {
                continue;
            };
            let name_range = ByteRange::new(start, end);
            let Some((member, object, name)) = member_access_at(&file_flow, &content, name_range)
            else {
                continue;
            };
            if name != *declared.name {
                continue;
            }
            let lands_on = member_access_targets(host, &file, &file_flow, member, object, &name);
            if lands_on.iter().any(|t| targets.contains(t)) {
                // `#x` is one name in the syntax tree.
                let start = if private { start - 1 } else { start };
                let site = (file.clone(), ByteRange::new(start, end));
                if !found.contains(&site) {
                    found.push(site);
                }
            }
        }
    }
    Some(MemberReferences {
        name: declared.name.to_string(),
        kind: declared.kind,
        uses: found,
    })
}

/// The uses [class_member_references] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberReferences {
    /// The member's name as declared (`#x` for a private member).
    pub name: String,
    pub kind: language_core::SymbolKind,
    /// (file, the property name's range) for each use.
    pub uses: Vec<(PathBuf, ByteRange)>,
}

/// Classes deeper than this in an `extends` chain are not looked at.
pub(crate) const MAX_CLASS_DEPTH: u32 = 16;

/// The classes a class extends (`class A extends B`), through local aliases
/// and imports. Empty for `extends mixin(B)` and other expressions.
pub(crate) fn parent_classes(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class_node: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let Some(&parent) = flow.class_extends.get(&class_node) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    origins(host, path, flow, parent, &mut HashSet::new(), &mut found);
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

/// The values origin.property may be: a namespace or module export, an
/// object literal member, a class's method or static field, or the method
/// of an instance made with `new`.
fn member_origins(
    host: &dyn FlowHost,
    origin: &Origin,
    property: &str,
    seen: &mut HashSet<(PathBuf, u32)>,
    out: &mut Vec<Origin>,
) {
    match origin {
        Origin::Namespace(from, specifier) => {
            if let Some((target, range)) = host.resolve_import(from, specifier, property) {
                origins_at(host, &target, range, seen, out);
            } else if let Some(submodule) = host.submodule(from, specifier, property) {
                out.push(Origin::Namespace(from.clone(), submodule));
            } else {
                commonjs_export(host, from, specifier, Some(property), seen, out);
            }
        }
        Origin::Node(path, flow, node) => match flow.nodes[*node as usize].kind {
            FlowNodeKind::Object => {
                let member = flow
                    .object_members
                    .get(node)
                    .and_then(|members| members.iter().find(|(name, _)| &**name == property));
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
                                class_member(
                                    class_path,
                                    class_flow,
                                    *class_node,
                                    property,
                                    host,
                                    seen,
                                    out,
                                );
                            }
                        }
                    }
                }
            }
            _ => {}
        },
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
    seen: &mut HashSet<(PathBuf, u32)>,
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

/// A class's method, or the value of its field, else the nearest one up
/// its `extends` chain.
fn class_member(
    path: &Path,
    flow: &Arc<FileFlow>,
    class_node: u32,
    property: &str,
    host: &dyn FlowHost,
    seen: &mut HashSet<(PathBuf, u32)>,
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
    seen: &mut HashSet<(PathBuf, u32)>,
    out: &mut Vec<Origin>,
    depth: u32,
) {
    if let Some(function) = method_of(flow, class_node, property) {
        let fact = &flow.functions[function as usize];
        accessor_or_value(host, path, flow, fact.node, fact.accessor, seen, out);
        return;
    }
    let fields = field_values(flow, class_node, property);
    if !fields.is_empty() {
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
    out: &mut Vec<(PathBuf, u32)>,
) {
    let mut found = Vec::new();
    member_origins(host, origin, property, &mut HashSet::new(), &mut found);
    for origin in &found {
        functions_of(host, origin, out);
    }
}

/// The method `object.property(…)` calls by the object's declared type
/// (`this.repo.find()` with `repo: Repo`), for a call the values leave
/// unresolved.
fn declared_method_targets(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    object: u32,
    property: &str,
) -> Vec<(PathBuf, u32)> {
    let mut functions = Vec::new();
    let declared = types::type_of(host, path, flow, object, 0);
    if let Some(types::Ty::Class(p, f, class, _)) = declared
        .as_ref()
        .and_then(|ty| ty.for_member(property))
        .cloned()
    {
        let mut found = Vec::new();
        class_member(
            &p,
            &f,
            class,
            property,
            host,
            &mut HashSet::new(),
            &mut found,
        );
        for origin in &found {
            functions_of(host, origin, &mut functions);
        }
    }
    functions
}

/// Runs `work` with method calls following values only (`on`), not the
/// receiver's declared type, restoring the setting after: the callers
/// table resolves a file's calls so (see [file_calls]).
pub(crate) fn with_values_only<T>(on: bool, work: impl FnOnce() -> T) -> T {
    crate::walk::with_values_only(on, work)
}

/// The workspace functions a call may call, without asking the type
/// checker (the callers table, which asks lazily: see [CallerIndex]).
pub(crate) fn call_targets_untyped(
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
    if let Some(mut resolved) = host.resolve_call(path, flow, call) {
        resolved.dedup();
        return resolved;
    }
    // Memoized ([crate::walk::memo]): a call's result asks for its
    // targets, and a chain of calls on values built by calls asks for each
    // call's once per way of reaching it.
    let Some(index) = call_index(flow, call) else {
        return call_targets_of(host, path, flow, call, typed);
    };
    let query = crate::walk::Query {
        kind: "call targets",
        path,
        node: index,
        extra: typed as u64,
        depth: 0,
    };
    let shared = host.caller_index().map(CallerIndexSlot::walks);
    crate::walk::memo(query, shared, || {
        call_targets_of(host, path, flow, call, typed)
    })
}

/// Where `call` is in `flow.calls`, if it is one of them.
fn call_index(flow: &FileFlow, call: &CallFact) -> Option<u32> {
    let size = std::mem::size_of::<CallFact>();
    let start = flow.calls.as_ptr() as usize;
    let at = call as *const CallFact as usize;
    let offset = at.checked_sub(start)?;
    let index = offset / size;
    (offset % size == 0 && index < flow.calls.len()).then_some(index as u32)
}

/// [call_targets_with], worked out.
fn call_targets_of(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    typed: bool,
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    let mut functions = Vec::new();
    let mut seen = HashSet::new();
    let via = match &call.callee {
        CalleeFact::Member { object, property } => {
            let is_super = flow.super_nodes.contains(object);
            if is_super || flow.nodes[*object as usize].kind == FlowNodeKind::This {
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
                    } else {
                        class_member(path, flow, class, property, host, &mut seen, &mut found);
                    }
                }
                for origin in &found {
                    functions_of(host, origin, &mut functions);
                }
            } else {
                let mut found = Vec::new();
                origins(host, path, flow, *object, &mut seen, &mut found);
                // `task.s(x)`, `task.signature(...)`: task, queued.
                // A function, not a class's constructor (`Repo.s(x)`).
                if call.is_queued {
                    for origin in &found {
                        if matches!(origin, Origin::Node(_, f, n) if f.nodes[*n as usize].kind == FlowNodeKind::Function)
                        {
                            functions_of(host, origin, &mut functions);
                        }
                    }
                    if !functions.is_empty() {
                        functions.dedup();
                        return functions
                            .into_iter()
                            .map(|(path, function)| (path, function, CallEdgeKind::Queue))
                            .collect();
                    }
                }
                for origin in &found {
                    member_functions(host, origin, property, &mut functions);
                }
                // f.call(this, …), f.apply(this, args): f.
                if functions.is_empty() && matches!(&**property, "call" | "apply") {
                    for origin in &found {
                        functions_of(host, origin, &mut functions);
                    }
                }
                // A type checker that comes first answers before declared
                // types: its answers stay as they were.
                if typed && functions.is_empty() && !call.is_jsx && host.checker_first() {
                    let mut typed = host.typed_method_targets(path, flow, call);
                    typed.dedup();
                    if !typed.is_empty() {
                        return typed
                            .into_iter()
                            .map(|(path, function)| (path, function, CallEdgeKind::Type))
                            .collect();
                    }
                }
                // `this.repo.find()` with `repo: Repo`, `svc.find()` with
                // `svc: Svc | null`: the method of the declared class.
                if functions.is_empty() && !call.is_jsx && !crate::walk::values_only() {
                    functions = declared_method_targets(host, path, flow, *object, property);
                }
                if typed && functions.is_empty() && !call.is_jsx && !host.checker_first() {
                    let mut typed = host.typed_method_targets(path, flow, call);
                    typed.dedup();
                    return typed
                        .into_iter()
                        .map(|(path, function)| (path, function, CallEdgeKind::Type))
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
                for (parent_path, parent_flow, parent) in parent_classes(host, path, flow, class) {
                    constructor_of(host, &parent_path, &parent_flow, parent, 0, &mut functions);
                }
            }
            CallEdgeKind::Constructor
        }
        CalleeFact::Node(callee) => {
            let mut found = Vec::new();
            origins(host, path, flow, *callee, &mut seen, &mut found);
            for origin in &found {
                functions_of(host, origin, &mut functions);
            }
            let class_call = found.iter().any(|origin| {
                matches!(origin, Origin::Node(_, f, n) if f.nodes[*n as usize].kind == FlowNodeKind::Class)
            });
            if call.is_queued {
                CallEdgeKind::Queue
            } else if call.is_new || class_call {
                CallEdgeKind::Constructor
            } else if call.is_jsx {
                CallEdgeKind::Jsx
            } else {
                CallEdgeKind::Direct
            }
        }
    };
    functions.dedup();
    functions
        .into_iter()
        .map(|(path, function)| (path, function, via))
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
    let mut functions = Vec::new();
    let mut seen = HashSet::new();
    for (position, argument) in call.args.iter().enumerate() {
        if !resolved.is_empty()
            && !resolved.iter().any(|(target_path, target, _)| {
                parameter_may_be_called(host, target_path, *target, position as u32)
            })
        {
            continue;
        }
        let mut found = Vec::new();
        origins(host, path, flow, *argument, &mut seen, &mut found);
        for origin in &found {
            if let Origin::Node(_, origin_flow, node) = origin {
                if origin_flow.nodes[*node as usize].kind == FlowNodeKind::Function {
                    functions_of(host, origin, &mut functions);
                }
            }
        }
    }
    functions
        .into_iter()
        .map(|(path, function)| (path, function, CallEdgeKind::Callback))
        .collect()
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

fn unresolved_kind(call: &CallFact) -> CallEdgeKind {
    match &call.callee {
        CalleeFact::Member { .. } if call.is_jsx => CallEdgeKind::Jsx,
        CalleeFact::Member { .. } => CallEdgeKind::Method,
        CalleeFact::Node(_) if call.is_queued => CallEdgeKind::Queue,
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
            origins(host, path, &flow, node, &mut HashSet::new(), &mut found);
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
    let mut seen = HashSet::new();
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
        match self.files.iter_mut().find(|(file, _)| file == path) {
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
            let calls_inside = flow
                .calls
                .iter()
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

/// The call at range, with the function it is made from: the call or `new`
/// expression itself, or for JSX the element, its opening tag or its name.
fn call_at(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Option<(Option<u32>, u32)> {
    let flow = host.flow(path)?;
    let found = flow
        .exact(range)
        .and_then(|node| flow.call_by_node.get(&node).copied())
        .or_else(|| {
            flow.calls
                .iter()
                .position(|call| {
                    // The opening tag starts with the element; the tag name
                    // right after its `<`.
                    call.is_jsx
                        && range.is_within(&call.range)
                        && (range.start == call.range.start || range.start == call.range.start + 1)
                })
                .map(|index| index as u32)
        })?;
    Some((flow.calls[found as usize].function, found))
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
    let mut visited: HashSet<FunctionKey> = if first.is_some() {
        HashSet::new()
    } else {
        start.iter().cloned().collect()
    };
    // One entry per call site and callee (as callers() answers per call).
    let mut reported: HashSet<(FunctionKey, PathBuf, u32)> = HashSet::new();
    let mut files_seen: HashSet<PathBuf> = HashSet::new();
    let mut unparsed: Vec<UnparsedFile> = Vec::new();
    let mut queue: VecDeque<(FunctionKey, u32)> = start.into_iter().map(|key| (key, 0)).collect();

    'walk: while let Some(((path, function), depth)) = queue.pop_front() {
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
        for (index, call) in flow.calls.iter().enumerate() {
            let wanted = match first_step {
                None => true,
                Some(FirstStep::Call(only)) => index as u32 == only,
                Some(FirstStep::Within(range)) => call.range.is_within(&range),
            };
            if call.function != function || !wanted {
                continue;
            }
            let mut targets = call_targets(host, &path, &flow, call);
            if targets.is_empty() {
                let unresolved = CallGraphEntry {
                    range: call.range,
                    name: Some(call.callee_text.to_string()),
                    resolved: false,
                    via: unresolved_kind(call),
                    depth: depth + 1,
                    call_site: Some((path.clone(), call.range)),
                    callee: None,
                    declaration: host.typed_declaration(&path, &flow, call),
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
                if !reported.insert((key.clone(), site.0, site.1)) {
                    continue;
                }
                let Some(target_flow) = host.flow(&target_path) else {
                    continue;
                };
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
                if options.transitive
                    && !options.stop_at.contains(via)
                    && visited.insert(key.clone())
                {
                    queue.push_back((key, depth + 1));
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
        files.retain(|file| !installed(file));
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
                let (calls, unresolved) = file_calls(host, &file, &flow);
                let sites = FileSites::of(&flow);
                Some((file, sites, content, calls, unresolved))
            })
            .collect();
        for (file, ..) in &contributions {
            index.file_id(file);
        }
        for (file, sites, content, calls, unresolved) in contributions {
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
            // The receiver's declared type first, as call_targets follows
            // it (file_calls left it for now).
            if let CalleeFact::Member { object, property } = &call.callee {
                let on_class = flow.super_nodes.contains(object)
                    || flow.nodes[*object as usize].kind == FlowNodeKind::This;
                let declared = if on_class {
                    Vec::new()
                } else {
                    // The walks inside follow declared types again, as
                    // call_targets does.
                    with_values_only(false, || {
                        declared_method_targets(host, path, &flow, *object, property)
                    })
                };
                if !declared.is_empty() {
                    for (target_path, target) in declared {
                        found.push((
                            (target_path, Some(target)),
                            (*file_id, *call_index, CallEdgeKind::Method),
                        ));
                    }
                    continue;
                }
            }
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
            calls: flow.calls.iter().map(|c| (c.range, c.function)).collect(),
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
    for (call_index, call) in flow.calls.iter().enumerate() {
        // Values only: a receiver's declared type is followed when a
        // callers query asks about the method's name (see
        // [CallerIndex::resolve_typed]), not for every call here. Working
        // out a type asks for call targets, which ask for types again, and
        // each walk starts afresh: on a value reassigned from calls on
        // itself (`B = B.run()` on branches) that takes minutes per file.
        let mut targets = with_values_only(true, || call_targets_untyped(host, file, flow, call));
        let mut callbacks = None;
        let member = match &call.callee {
            CalleeFact::Member { object, property } if targets.is_empty() => {
                Some((*object, property))
            }
            _ => None,
        };
        if let Some((object, property)) = member {
            // Which functions passed in are called back depends on the
            // targets (see [callback_targets]): those need the declared
            // type now, worked out from values inside.
            let passed = with_values_only(true, || callback_targets(host, file, flow, call, &[]));
            let on_class = flow.super_nodes.contains(&object)
                || flow.nodes[object as usize].kind == FlowNodeKind::This;
            if !passed.is_empty() && !on_class && !call.is_jsx {
                targets = with_values_only(true, || {
                    declared_method_targets(host, file, flow, object, property)
                })
                .into_iter()
                .map(|(path, function)| (path, function, CallEdgeKind::Method))
                .collect();
            }
            if targets.is_empty() {
                callbacks = Some(passed);
            }
        }
        if targets.is_empty() && !call.is_jsx {
            if let CalleeFact::Member { property, .. } = &call.callee {
                unresolved.push((property.clone(), call_index as u32));
            }
        }
        let callbacks = callbacks.unwrap_or_else(|| {
            with_values_only(true, || callback_targets(host, file, flow, call, &targets))
        });
        targets.extend(callbacks);
        for (target_path, target, via) in targets {
            calls.push(((target_path, Some(target)), call_index as u32, via));
        }
    }
    (calls, unresolved)
}

/// A file of an installed package (`node_modules`, `site-packages`).
pub(crate) fn installed(path: &Path) -> bool {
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
    crate::property::PropertySlot,
    crate::walk::WalkMemo,
);

impl CallerIndexSlot {
    fn get_or_build(&self, host: &dyn FlowHost) -> Arc<CallerIndex> {
        self.0.get_or_build(|| CallerIndex::build(host))
    }

    pub fn clear(&self) {
        self.0.clear();
        self.1.clear();
        self.2.clear();
        self.3.clear();
    }

    /// The walks' answers that depend on nothing around them, kept for
    /// the step ([crate::walk::memo]), cleared with the table and on an
    /// edit.
    pub fn walks(&self) -> &crate::walk::WalkMemo {
        &self.3
    }

    /// What `via: "field"` links keep between queries, cleared with the
    /// table.
    pub fn properties(&self) -> &crate::property::PropertySlot {
        &self.2
    }

    /// `file`'s content changed (`edited`), or it is new to the workspace.
    /// The callers table stays a snapshot; the field links' index follows
    /// the change.
    pub fn file_changed(&self, file: &Path, edited: bool) {
        self.2.changed(file, edited);
        if edited {
            self.3.clear();
        }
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

impl std::fmt::Debug for CallerIndexSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CallerIndexSlot")
            .field("built", &self.0.get().is_some())
            .finish()
    }
}

/// The calls of a function (in file scope, only those in its own file),
/// as (calling file, call index, how). Callbacks are left out: the function
/// is passed, not called, there.
pub(crate) fn call_sites_of(
    host: &dyn FlowHost,
    path: &Path,
    function: u32,
) -> Vec<(PathBuf, u32, CallEdgeKind)> {
    if host.single_file() {
        let Some(flow) = host.flow(path) else {
            return Vec::new();
        };
        let mut sites = Vec::new();
        for (call_index, call) in flow.calls.iter().enumerate() {
            if call.is_jsx {
                continue;
            }
            for (target, f, via) in call_targets(host, path, &flow, call) {
                if target == path && f == function && via != CallEdgeKind::Callback {
                    sites.push((path.to_path_buf(), call_index as u32, via));
                    break;
                }
            }
        }
        return sites;
    }
    let index = match host.caller_index() {
        Some(slot) => slot.get_or_build(host),
        None => Arc::new(CallerIndex::build(host)),
    };
    let Some(key) = index.key_for(host, &(path.to_path_buf(), Some(function))) else {
        return Vec::new();
    };
    let mut sites = Vec::new();
    for (file_id, call_index, via) in index.calls_to(host, &key) {
        if via == CallEdgeKind::Callback {
            continue;
        }
        let site = &index.paths[file_id as usize];
        let Some(flow) = host.flow(site) else {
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
        sites.push((site.clone(), call_index, via));
    }
    sites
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
        for (file_id, call_index, via) in index.calls_to(host, &key).iter() {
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
    /// `queued`: also functions the call only queues (`task.delay(x)`),
    /// which get its arguments but do not make its result.
    fn targets(&mut self, file: usize, call_node: u32, queued: bool) -> Vec<(usize, u32)> {
        let flow = Arc::clone(&self.files[file].flow);
        let Some(&call) = flow.call_by_node.get(&call_node) else {
            return Vec::new();
        };
        let call = &flow.calls[call as usize];
        if call.is_jsx {
            return Vec::new();
        }
        let path = self.files[file].path.clone();
        call_targets(self.host, &path, &flow, call)
            .into_iter()
            .filter(|(_, _, via)| queued || *via != CallEdgeKind::Queue)
            .filter_map(|(target_path, function, _)| Some((self.open(&target_path)?, function)))
            .collect()
    }

    /// Call sites of a function, from the workspace callers table: (file,
    /// call node), for calls that pass arguments positionally. `queued`:
    /// also calls that only queue it (they pass it arguments but do not
    /// get what it returns).
    fn call_sites(&mut self, file: usize, function: u32, queued: bool) -> Vec<(usize, u32)> {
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
            if matches!(via, CallEdgeKind::Callback)
                || (!queued && matches!(via, CallEdgeKind::Queue))
            {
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
        statement: Option<ByteRange>,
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
            statement,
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
    let values_mode = options.through_calls == ThroughCalls::Values;
    let mut summaries = crate::summary::Summaries::new(host);
    let mut seen: HashSet<WalkAt> = HashSet::from([(file, start, CallContext::default())]);
    let mut queue: VecDeque<Queued> =
        VecDeque::from([((file, start, CallContext::default()), 0, None)]);

    // Leaving a function not entered through a call: where to, within the caps.
    // Returns the call sites with their context, and whether a cap cut them.
    let ascend =
        |walk: &mut Walk, file: usize, function: u32, context: &CallContext, queued: bool| {
            if context.ascents >= MAX_ASCENTS {
                return (Vec::new(), true);
            }
            let mut sites = walk.call_sites(file, function, queued);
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
            let targets = walk.targets(file, current, false);
            if backward {
                for &(target_file, function) in &targets {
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
        if backward && node.binding && node.kind == FlowNodeKind::Parameter {
            if let (Some(function), Some(position)) = (node.function, node.index) {
                let sites = match context.stack.split_last() {
                    Some((site, rest)) => vec![(
                        *site,
                        CallContext {
                            stack: rest.to_vec(),
                            ascents: context.ascents,
                        },
                    )],
                    None => {
                        let (sites, cut) = ascend(&mut walk, file, function, &context, true);
                        capped |= cut;
                        sites
                    }
                };
                for ((site_file, call_node), site_context) in sites {
                    let site_flow = Arc::clone(&walk.files[site_file].flow);
                    let call = &site_flow.calls[site_flow.call_by_node[&call_node] as usize];
                    if let Some(&argument) = call.args.get(position as usize) {
                        let n = &site_flow.nodes[argument as usize];
                        let boundary = is_boundary(n.kind);
                        next.push((
                            site_file,
                            argument,
                            FlowEdgeKind::Assign,
                            Some(position),
                            boundary,
                            true,
                            site_context,
                        ));
                    }
                }
            }
        }

        let mut edges: Vec<(u32, FlowEdgeKind)> = if backward {
            flow.in_edges[current as usize].to_vec()
        } else {
            flow.out_edges[current as usize].to_vec()
        };
        if values_mode {
            edges.extend(
                crate::values::mutate_links(&flow, current, backward)
                    .into_iter()
                    .map(|link| (link, FlowEdgeKind::Mutate)),
            );
        }
        let path_here = walk.files[file].path.clone();
        for (other, edge) in edges {
            let call_edge = matches!(edge, FlowEdgeKind::Argument | FlowEdgeKind::Receiver);
            // The callee is known: its returns stand for "derived from the
            // arguments".
            if backward && call_edge && resolved_call {
                continue;
            }
            let blocked = call_edge
                && crate::values::call_blocked(
                    options.through_calls,
                    &mut summaries,
                    &path_here,
                    &flow,
                    current,
                    other,
                    edge,
                    backward,
                );
            if backward && (edge == FlowEdgeKind::Return || blocked) {
                continue;
            }
            if options.through_calls.none() {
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
                let inner = context.enter((file, other));
                let targets = if inner.is_some() {
                    walk.targets(file, other, true)
                } else {
                    Vec::new()
                };
                if let (false, Some(inner)) = (targets.is_empty(), inner) {
                    // Into the callee's parameter, remembering the call.
                    let position = flow.call_by_node.get(&other).and_then(|c| {
                        flow.calls[*c as usize]
                            .args
                            .iter()
                            .position(|a| *a == current)
                    });
                    if let Some(position) = position {
                        for (target_file, function) in targets {
                            for parameter in walk.parameters(target_file, function, position as u32)
                            {
                                next.push((
                                    target_file,
                                    parameter,
                                    FlowEdgeKind::Assign,
                                    Some(position as u32),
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
                        let (sites, cut) = ascend(&mut walk, file, function, &context, false);
                        capped |= cut;
                        sites
                    }
                };
                for ((site_file, call_node), site_context) in sites {
                    // Entered through `task.delay(x)`: what the task
                    // returns does not come back out of that call.
                    let site_flow = &walk.files[site_file].flow;
                    if site_flow
                        .call_by_node
                        .get(&call_node)
                        .is_some_and(|&c| site_flow.calls[c as usize].is_queued)
                    {
                        continue;
                    }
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
            // A store goes on only to the reads of the property elsewhere.
            let follow = !(!backward
                && ((edge == FlowEdgeKind::Store
                    && crate::property::links(
                        host,
                        &walk.files[file].path.clone(),
                        &flow,
                        other,
                        false,
                        Scope::Workspace,
                    )
                    .is_empty())
                    || blocked));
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

        // The same property in other functions: the stores a read sees, the
        // reads a store reaches. Like leaving a function for its callers,
        // this is not through a call, so it counts against the ascents.
        let links =
            crate::property::links(host, &path_here, &flow, current, backward, Scope::Workspace);
        if !links.is_empty() {
            if context.ascents >= MAX_ASCENTS {
                capped = true;
            } else {
                let away = CallContext {
                    stack: Vec::new(),
                    ascents: context.ascents + 1,
                };
                for (link_path, _, link) in links {
                    let Some(link_file) = walk.open(&link_path) else {
                        continue;
                    };
                    next.push((
                        link_file,
                        link,
                        FlowEdgeKind::Field,
                        None,
                        false,
                        true,
                        away.clone(),
                    ));
                }
            }
        }

        for (to_file, to, via, index, boundary, follow, to_context) in next {
            // Parameters and calls are boundaries only when the walk cannot
            // go on through them.
            let boundary = boundary && {
                let kind = walk.files[to_file].flow.nodes[to as usize].kind;
                match kind {
                    FlowNodeKind::Call => walk.targets(to_file, to, false).is_empty(),
                    FlowNodeKind::Parameter => {
                        let n = walk.files[to_file].flow.nodes[to as usize].clone();
                        match (n.function, n.binding) {
                            (Some(function), true) => {
                                to_context.stack.is_empty()
                                    && (to_context.ascents >= MAX_ASCENTS
                                        || walk.call_sites(to_file, function, true).is_empty())
                            }
                            _ => true,
                        }
                    }
                    _ => true,
                }
            };
            let statement = walk.files[to_file].flow.statement_of(
                to,
                (to_file == file).then_some(current),
                via,
                backward,
            );
            let Some(step) = walk.push(
                to_file,
                to,
                via,
                index,
                depth + 1,
                reached_by,
                boundary,
                statement,
            ) else {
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
                content: f.content.to_string(),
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
