//! Per-function data-flow summaries, and the one-hop lookup answers that
//! use them to follow values across calls.
//!
//! A summary says, for each parameter of a function, whether the value it
//! gets can come back out as the function's result, and whether the
//! function stores it somewhere that outlives the call. It is computed once
//! per function from the function's own facts (and its callees' summaries)
//! and reused at every call site, so a walk never has to go into a callee to
//! learn what its call returns.
//!
//! That is what keeps cross-call answers precise: a value passed by one
//! caller comes back to that caller's call, through the call's own
//! `argument` step, and never to another caller of the same function. The
//! steps into a callee (`parameter` forward, `return` backward) are there
//! for anyone who wants the path inside it; a walk that has taken one should
//! not then take a step out of the function to its callers
//! ([`Crossing::Out`]).

use crate::facts::{CallFact, FileFlow, Name, Variadic};
use crate::properties;
use crate::query::receiver::ReceiverContext;
use crate::query::{
    bind_invocations, for_each_call_site, has_call_site, invocations, is_boundary, ArgumentMode,
    ArgumentSite, FlowHost,
};
use language_core::{
    ByteRange, CallEdgeKind, Crossing, FileFlowSteps, FlowDirection, FlowEdgeKind, FlowNodeKind,
    FlowOptions, FlowResult, FlowStep, MutationKind,
};
use parking_lot::RwLock;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Summaries being computed at once (a call chain): past this, a callee is
/// treated as unknown, like a recursive one.
const MAX_NESTED: usize = 32;

/// What a function does with the value one parameter gets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParamFlow {
    /// The value, or something computed from it, can be the result.
    pub returns: bool,
    /// The value is stored where it outlives the call: a property of
    /// `this` or of something the function did not create, or a variable
    /// outside the function.
    pub stored: bool,
}

/// What a function does with its parameters' values.
#[derive(Debug, Default)]
pub struct Summary {
    /// By parameter position.
    pub params: Vec<ParamFlow>,
    /// The function reads `arguments`: any argument may go anywhere.
    pub opaque: bool,
}

impl Summary {
    /// What happens to the value at parameter `position`.
    pub fn param(&self, position: u32) -> ParamFlow {
        if self.opaque {
            return ParamFlow {
                returns: true,
                stored: true,
            };
        }
        self.params
            .get(position as usize)
            .copied()
            .unwrap_or_default()
    }
}

/// What summaries need of a file, worked out once per file.
struct FileInfo {
    /// Function index -> its parameter bindings.
    params: Vec<Vec<u32>>,
    /// Functions that read `arguments`.
    uses_arguments: FxHashSet<u32>,
}

impl FileInfo {
    fn of(flow: &FileFlow) -> Self {
        let mut params = vec![Vec::new(); flow.functions.len()];
        let mut uses_arguments = FxHashSet::default();
        for (id, node) in flow.nodes.iter().enumerate() {
            match (node.kind, node.function) {
                (FlowNodeKind::Parameter, Some(function)) if node.binding => {
                    params[function as usize].push(id as u32);
                }
                (FlowNodeKind::Global, Some(function))
                    if node.name.as_deref() == Some("arguments") =>
                {
                    uses_arguments.insert(function);
                }
                _ => {}
            }
        }
        FileInfo {
            params,
            uses_arguments,
        }
    }
}

type Key = (PathBuf, u32);
/// A cached value and the file content it was computed from.
type Cached<T> = (Arc<str>, Arc<T>);
/// The files a summary was computed from, with their content then: the
/// function's own file and every callee's, through the whole call chain.
type Read = Arc<[(PathBuf, Arc<str>)]>;

/// Summaries and file info kept between queries, next to the callers table
/// (cleared with it, when the workspace changes). Each entry remembers the
/// content it was computed from and is ignored once that changes: for a
/// summary, the content of every file it read, since a callee's edit can
/// change what its callers pass through.
///
/// With [`SummaryCache::keep_at`] the summaries are also kept in a file
/// between runs: written when the cache is dropped, read back on the first
/// query, and each one taken only if every file it read still has the same
/// content.
#[derive(Default)]
pub struct SummaryCache {
    summaries: RwLock<FxHashMap<Key, (Read, Arc<Summary>)>>,
    files: RwLock<FxHashMap<PathBuf, Cached<FileInfo>>>,
    kept_at: parking_lot::Mutex<Option<PathBuf>>,
    /// Read back from `kept_at`, not yet checked against the content.
    saved: parking_lot::Mutex<Vec<Saved>>,
}

/// A summary as kept on disk: the files it read by content hash.
struct Saved {
    key: Key,
    read: Vec<(PathBuf, u64)>,
    summary: Summary,
}

fn content_hash(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

impl SummaryCache {
    pub fn clear(&self) {
        self.summaries.write().clear();
        self.files.write().clear();
    }

    /// Keep the summaries in `file` between runs. The caller names the file
    /// so that it changes whenever anything besides the content of the
    /// files read could change a summary (the engine, its settings, how
    /// imports resolve).
    pub fn keep_at(&self, file: PathBuf) {
        *self.saved.lock() = std::fs::read(&file)
            .ok()
            .and_then(|bytes| decode(&bytes))
            .unwrap_or_default();
        *self.kept_at.lock() = Some(file);
    }

    /// Take the summaries read back whose files are unchanged.
    fn restore(&self, host: &dyn FlowHost) {
        let saved = std::mem::take(&mut *self.saved.lock());
        if saved.is_empty() {
            return;
        }
        let mut contents: FxHashMap<PathBuf, Option<(u64, Arc<str>)>> = FxHashMap::default();
        let mut summaries = self.summaries.write();
        for entry in saved {
            let read: Option<Vec<(PathBuf, Arc<str>)>> = entry
                .read
                .into_iter()
                .map(|(file, hash)| {
                    let now = contents
                        .entry(file.clone())
                        .or_insert_with(|| {
                            let text = host.content(&file)?;
                            Some((content_hash(&text), text))
                        })
                        .clone()?;
                    (now.0 == hash).then_some((file, now.1))
                })
                .collect();
            if let Some(read) = read {
                summaries
                    .entry(entry.key)
                    .or_insert_with(|| (read.into(), Arc::new(entry.summary)));
            }
        }
    }
}

impl Drop for SummaryCache {
    fn drop(&mut self) {
        let Some(file) = self.kept_at.get_mut().take() else {
            return;
        };
        let mut out = Vec::new();
        for ((path, function), (read, summary)) in self.summaries.get_mut().iter() {
            put_str(&mut out, path);
            out.extend(function.to_le_bytes());
            out.push(summary.opaque as u8);
            out.extend((summary.params.len() as u32).to_le_bytes());
            out.extend(
                summary
                    .params
                    .iter()
                    .map(|p| p.returns as u8 | (p.stored as u8) << 1),
            );
            out.extend((read.len() as u32).to_le_bytes());
            for (file, content) in read.iter() {
                put_str(&mut out, file);
                out.extend(content_hash(content).to_le_bytes());
            }
        }
        let tmp = file.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::write(&tmp, out).is_err() || std::fs::rename(&tmp, &file).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

fn put_str(out: &mut Vec<u8>, path: &Path) {
    let bytes = path.as_os_str().as_encoded_bytes();
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes);
}

fn decode(mut bytes: &[u8]) -> Option<Vec<Saved>> {
    fn take<'a>(bytes: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        let (head, rest) = (bytes.get(..n)?, bytes.get(n..)?);
        *bytes = rest;
        Some(head)
    }
    fn u32_(bytes: &mut &[u8]) -> Option<u32> {
        Some(u32::from_le_bytes(take(bytes, 4)?.try_into().ok()?))
    }
    fn path(bytes: &mut &[u8]) -> Option<PathBuf> {
        let n = u32_(bytes)? as usize;
        let text = std::str::from_utf8(take(bytes, n)?).ok()?;
        Some(PathBuf::from(text))
    }
    let mut saved = Vec::new();
    while !bytes.is_empty() {
        let key = (path(&mut bytes)?, u32_(&mut bytes)?);
        let opaque = take(&mut bytes, 1)?[0] != 0;
        let n = u32_(&mut bytes)? as usize;
        let params = take(&mut bytes, n)?
            .iter()
            .map(|b| ParamFlow {
                returns: b & 1 != 0,
                stored: b & 2 != 0,
            })
            .collect();
        let mut read = Vec::new();
        for _ in 0..u32_(&mut bytes)? {
            let file = path(&mut bytes)?;
            read.push((
                file,
                u64::from_le_bytes(take(&mut bytes, 8)?.try_into().ok()?),
            ));
        }
        saved.push(Saved {
            key,
            read,
            summary: Summary { params, opaque },
        });
    }
    Some(saved)
}

fn same(a: &Arc<str>, b: &Arc<str>) -> bool {
    Arc::ptr_eq(a, b) || a == b
}

/// A workspace function a call may call.
#[derive(Clone)]
pub(crate) struct Target {
    pub path: PathBuf,
    pub flow: Arc<FileFlow>,
    pub function: u32,
    pub via: CallEdgeKind,
    pub bound: Option<Vec<ArgumentSite>>,
    pub mode: ArgumentMode,
}

/// Where an argument lands in a callee.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Lands {
    /// The parameter at this position.
    Param(u32),
    /// No parameter takes it (an extra argument).
    Nowhere,
}

/// Where each argument of a call lands in one callee.
pub(crate) struct Landing {
    pub args: Vec<(u32, Lands)>,
    /// The parameter the call's receiver is (Python's `self`).
    pub receiver: Option<u32>,
}

thread_local! {
    /// Calls summarizing has resolved on this thread (see [`calls_resolved`]).
    static RESOLVED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many calls summaries have resolved on this thread so far: each
/// call once per query and receiver context. For tests that check a
/// query does not resolve the same call again and again.
#[doc(hidden)]
pub fn calls_resolved() -> usize {
    RESOLVED.with(std::cell::Cell::get)
}

/// Summaries for one query: the shared cache when the host keeps one, and
/// the call chain being summarized.
pub(crate) struct Summaries<'h> {
    host: &'h dyn FlowHost,
    single: bool,
    cache: Option<&'h SummaryCache>,
    local: FxHashMap<Key, (Read, Arc<Summary>)>,
    files: FxHashMap<PathBuf, Arc<FileInfo>>,
    active: FxHashSet<Key>,
    /// For each summary being computed (innermost last), the files it has
    /// read so far.
    reading: Vec<FxHashMap<PathBuf, Arc<str>>>,
    /// What each call resolved to in this query, by file, call and the
    /// receiver context it was resolved under. Resolving a method call
    /// walks its receiver's origins back through returned values, which in
    /// mutually recursive code (a schema converter calling itself through
    /// a dozen sites) is a deep walk; summarizing such a function asks
    /// about the same calls again for every parameter and every edge.
    resolved: FxHashMap<(PathBuf, ByteRange, Option<ReceiverContext>), Vec<Target>>,
}

impl<'h> Summaries<'h> {
    pub(crate) fn new(host: &'h dyn FlowHost) -> Self {
        let cache = host.caller_index().map(|slot| slot.summaries());
        if let Some(cache) = cache {
            cache.restore(host);
        }
        Summaries {
            host,
            single: host.single_file(),
            cache,
            local: FxHashMap::default(),
            files: FxHashMap::default(),
            active: FxHashSet::default(),
            reading: Vec::new(),
            resolved: FxHashMap::default(),
        }
    }

    fn info(&mut self, path: &Path, flow: &FileFlow) -> Arc<FileInfo> {
        if let Some(info) = self.files.get(path) {
            return Arc::clone(info);
        }
        let content = self.host.content(path);
        let cached = match (self.cache, &content) {
            (Some(cache), Some(content)) => cache
                .files
                .read()
                .get(path)
                .filter(|(then, _)| same(then, content))
                .map(|(_, info)| Arc::clone(info)),
            _ => None,
        };
        let info = cached.unwrap_or_else(|| {
            let info = Arc::new(FileInfo::of(flow));
            if let (Some(cache), Some(content)) = (self.cache, content) {
                cache
                    .files
                    .write()
                    .insert(path.to_path_buf(), (content, Arc::clone(&info)));
            }
            info
        });
        self.files.insert(path.to_path_buf(), Arc::clone(&info));
        info
    }

    /// Parameter bindings of a function.
    pub(crate) fn params(&mut self, path: &Path, flow: &FileFlow, function: u32) -> Vec<u32> {
        self.info(path, flow)
            .params
            .get(function as usize)
            .cloned()
            .unwrap_or_default()
    }

    /// The workspace functions a call may call (in file scope, only those
    /// in the same file). Not JSX, not callbacks, and not installed
    /// packages: a call into one carries everything, as an unknown call
    /// does, so summarizing never wanders through a dependency's code.
    pub(crate) fn targets(
        &mut self,
        path: &Path,
        flow: &Arc<FileFlow>,
        call: &CallFact,
    ) -> Vec<Target> {
        if call.is_jsx {
            return Vec::new();
        }
        // The flow facts of a file are fixed for a query, so a call is
        // known by its file and range.
        let key = (path.to_path_buf(), call.range, ReceiverContext::active());
        if let Some(found) = self.resolved.get(&key) {
            return found.clone();
        }
        let found = self.resolve(path, flow, call);
        self.resolved.insert(key, found.clone());
        found
    }

    fn resolve(&self, path: &Path, flow: &Arc<FileFlow>, call: &CallFact) -> Vec<Target> {
        RESOLVED.with(|resolved| resolved.set(resolved.get() + 1));
        invocations(self.host, path, flow, call, true)
            .into_iter()
            .filter(|(target, _, via, _, _)| {
                !matches!(
                    via,
                    CallEdgeKind::Callback | CallEdgeKind::Decorator | CallEdgeKind::Getter
                ) && (!self.single || target == path)
                    && !self.host.is_installed_file(target)
            })
            .filter_map(|(target, function, via, bound, mode)| {
                let flow = self.host.flow(&target)?;
                Some(Target {
                    path: target,
                    flow,
                    function,
                    via,
                    bound: bound.args,
                    mode,
                })
            })
            .collect()
    }

    /// The summary of a function, or None when it can't be had: it is being
    /// summarized already (recursion) or the call chain is too deep. A
    /// caller treats None as "may return anything it is given".
    pub(crate) fn of(&mut self, path: &Path, function: u32) -> Option<Arc<Summary>> {
        let key = (path.to_path_buf(), function);
        if let Some((read, found)) = self.local.get(&key) {
            let (read, found) = (Arc::clone(read), Arc::clone(found));
            self.note_read(&read);
            return Some(found);
        }
        let content = self.host.content(path)?;
        if let Some(cache) = self.cache {
            let cached = cache
                .summaries
                .read()
                .get(&key)
                .map(|(read, summary)| (Arc::clone(read), Arc::clone(summary)));
            if let Some((read, summary)) = cached {
                let current = read.iter().all(|(file, then)| {
                    self.host.content(file).is_some_and(|now| same(then, &now))
                });
                if current {
                    self.note_read(&read);
                    self.local.insert(key, (read, Arc::clone(&summary)));
                    return Some(summary);
                }
            }
        }
        if self.active.contains(&key) || self.active.len() >= MAX_NESTED {
            return None;
        }
        let flow = self.host.flow(path)?;
        self.active.insert(key.clone());
        self.reading
            .push(FxHashMap::from_iter([(key.0.clone(), content)]));
        let summary = Arc::new(crate::query::receiver::lexical(|| {
            self.compute(path, &flow, function)
        }));
        let read: Read = self.reading.pop().unwrap_or_default().into_iter().collect();
        self.active.remove(&key);
        self.note_read(&read);
        if let Some(cache) = self.cache {
            cache
                .summaries
                .write()
                .insert(key.clone(), (Arc::clone(&read), Arc::clone(&summary)));
        }
        self.local.insert(key, (read, Arc::clone(&summary)));
        Some(summary)
    }

    /// The summary being computed, if any, depends on these files too.
    fn note_read(&mut self, read: &[(PathBuf, Arc<str>)]) {
        if let Some(reading) = self.reading.last_mut() {
            for (file, content) in read {
                reading
                    .entry(file.clone())
                    .or_insert_with(|| Arc::clone(content));
            }
        }
    }

    /// Where each argument of `call` lands in `target`. None when it can't
    /// be told (a spread or unpacked argument, a bound method called as a
    /// plain function).
    pub(crate) fn landing(
        &mut self,
        caller: &FileFlow,
        call: &CallFact,
        target: &Target,
    ) -> Option<Landing> {
        let flow = &target.flow;
        let fact = flow.functions.get(target.function as usize)?;
        let method = flow.bound_self
            && fact.class_node.is_some()
            && !flow
                .decorators
                .get(&target.function)
                .is_some_and(|names| names.iter().any(|n| n.ends_with("staticmethod")));
        let offset = match (method, target.via) {
            (false, _) => 0,
            (true, CallEdgeKind::Method | CallEdgeKind::Type | CallEdgeKind::Constructor) => 1,
            (true, _) => return None,
        } + target.bound.as_ref()?.len() as u32;
        let params = self.params(&target.path, flow, target.function);
        let param = |position: u32| {
            params.iter().copied().find(|&p| {
                flow.nodes[p as usize].index == Some(position) && !flow.variadic.contains_key(&p)
            })
        };
        let variadic = |kind: Variadic| {
            params
                .iter()
                .copied()
                .find(|p| flow.variadic.get(p) == Some(&kind))
                .and_then(|p| flow.nodes[p as usize].index)
        };
        let actual = target.mode.args(caller, call)?;
        let mut args = Vec::with_capacity(actual.len());
        for (position, &argument) in actual.iter().enumerate() {
            let name: Option<&Name> = if target.mode == ArgumentMode::Direct {
                call.arg_names.get(position).and_then(Option::as_ref)
            } else {
                None
            };
            let lands = match name.map(|n| &**n) {
                None => {
                    let at = position as u32 + offset;
                    match param(at) {
                        Some(_) => Lands::Param(at),
                        None => match variadic(Variadic::Positional) {
                            Some(rest) if rest <= at => Lands::Param(rest),
                            _ => Lands::Nowhere,
                        },
                    }
                }
                Some("..." | "*" | "**") => return None,
                Some(keyword) => {
                    let named = params.iter().copied().find(|&p| {
                        let node = &flow.nodes[p as usize];
                        node.name.as_deref() == Some(keyword)
                            && node.index.is_some_and(|i| i >= offset)
                            && !flow.variadic.contains_key(&p)
                    });
                    match named.and_then(|p| flow.nodes[p as usize].index) {
                        Some(at) => Lands::Param(at),
                        None => match variadic(Variadic::Keywords) {
                            Some(at) => Lands::Param(at),
                            None => Lands::Nowhere,
                        },
                    }
                }
            };
            args.push((argument, lands));
        }
        let receiver = (method && target.via != CallEdgeKind::Constructor).then_some(0);
        Some(Landing { args, receiver })
    }

    /// What a call does with the value it gets at an argument node
    /// (None: as the receiver): whether its result can carry it, and
    /// whether it is stored. Unknown callees carry everything.
    fn through_call(
        &mut self,
        path: &Path,
        flow: &Arc<FileFlow>,
        call: &CallFact,
        argument: Option<u32>,
    ) -> ParamFlow {
        // A call we can't see into may return the value and may keep it.
        let unknown = ParamFlow {
            returns: true,
            stored: true,
        };
        let targets = self.targets(path, flow, call);
        if targets.is_empty() {
            return unknown;
        }
        let mut found = ParamFlow::default();
        for target in &targets {
            if argument.is_some() && argument == target.mode.receiver(call) {
                return unknown;
            }
            let Some(landing) = self.landing(flow, call, target) else {
                return unknown;
            };
            let lands = match argument {
                Some(arg) => Some(
                    landing
                        .args
                        .iter()
                        .find(|(node, _)| *node == arg)
                        .map_or(Lands::Nowhere, |(_, lands)| *lands),
                ),
                None => landing.receiver.map(Lands::Param),
            };
            let Some(lands) = lands else {
                // A JavaScript receiver: `this` is not summarized.
                return unknown;
            };
            let Lands::Param(at) = lands else {
                continue;
            };
            let Some(summary) = self.of(&target.path, target.function) else {
                return unknown;
            };
            let flows = summary.param(at);
            found.returns |= flows.returns;
            found.stored |= flows.stored;
        }
        // `new C(x)`: the result is the instance, which may hold x.
        if call.is_new || targets.iter().any(|t| t.via == CallEdgeKind::Constructor) {
            found.returns = true;
        }
        found
    }

    fn compute(&mut self, path: &Path, flow: &Arc<FileFlow>, function: u32) -> Summary {
        let info = self.info(path, flow);
        let opaque = info.uses_arguments.contains(&function);
        let mut params: Vec<ParamFlow> = Vec::new();
        if opaque {
            return Summary { params, opaque };
        }
        for &binding in info.params.get(function as usize).into_iter().flatten() {
            let Some(position) = flow.nodes[binding as usize].index else {
                continue;
            };
            let flows = self.walk(path, flow, function, binding);
            let position = position as usize;
            if params.len() <= position {
                params.resize(position + 1, ParamFlow::default());
            }
            params[position].returns |= flows.returns;
            params[position].stored |= flows.stored;
        }
        Summary { params, opaque }
    }

    /// Where the value of `start` (a parameter of `function`) goes inside
    /// the function, nested functions included.
    fn walk(&mut self, path: &Path, flow: &Arc<FileFlow>, function: u32, start: u32) -> ParamFlow {
        let function_node = flow.functions[function as usize].node;
        let inside = |at: Option<u32>| {
            let mut current = at;
            while let Some(f) = current {
                if f == function {
                    return true;
                }
                current = flow.functions[f as usize].parent;
            }
            false
        };
        let mut found = ParamFlow::default();
        let mut seen = FxHashSet::from_iter([start]);
        let mut stack = vec![start];
        let mut push = |node: u32, stack: &mut Vec<u32>| {
            if seen.insert(node) {
                stack.push(node);
            }
        };
        while let Some(current) = stack.pop() {
            for &(other, edge) in &flow.out_edges[current as usize] {
                match edge {
                    FlowEdgeKind::Return => {
                        if other == function_node {
                            found.returns = true;
                        } else if flow
                            .fn_by_node
                            .get(&other)
                            .is_some_and(|&inner| inside(flow.functions[inner as usize].parent))
                        {
                            // Returned from a closure: the closure's value
                            // carries it, and so does each call to it here.
                            push(other, &mut stack);
                            let inner = flow.fn_by_node[&other];
                            for call in flow.calls.iter().filter(|c| inside(c.function)) {
                                let calls_it = self
                                    .targets(path, flow, call)
                                    .iter()
                                    .any(|t| t.function == inner && t.path == path);
                                if calls_it {
                                    if let Some(node) = flow.exact(call.range) {
                                        push(node, &mut stack);
                                    }
                                }
                            }
                        } else {
                            found.stored = true;
                        }
                    }
                    FlowEdgeKind::Store => {
                        // Into a local object or a parameter: that value now
                        // holds it. Into `this` or anything else: stored.
                        match store_root(flow, other) {
                            Some(root)
                                if inside(flow.nodes[root as usize].function)
                                    && matches!(
                                        flow.nodes[root as usize].kind,
                                        FlowNodeKind::Variable | FlowNodeKind::Parameter
                                    ) =>
                            {
                                if flow.nodes[root as usize].kind == FlowNodeKind::Parameter {
                                    found.stored = true;
                                }
                                push(root, &mut stack);
                            }
                            _ => found.stored = true,
                        }
                    }
                    FlowEdgeKind::Argument | FlowEdgeKind::Receiver => {
                        let Some(&call_index) = flow.call_by_node.get(&other) else {
                            push(other, &mut stack);
                            continue;
                        };
                        let call = &flow.calls[call_index as usize];
                        let argument = (edge == FlowEdgeKind::Argument).then_some(current);
                        let flows = self.through_call(path, flow, call, argument);
                        found.stored |= flows.stored;
                        if flows.returns {
                            push(other, &mut stack);
                        }
                        // `out.push(value)`, `out.append(value)` on a method
                        // we can't see into: out may now hold the value.
                        if edge == FlowEdgeKind::Argument
                            && self.targets(path, flow, call).is_empty()
                        {
                            if let Some(root) = method_call_root(flow, call.range)
                                .filter(|&root| inside(flow.nodes[root as usize].function))
                            {
                                push(root, &mut stack);
                            }
                        }
                    }
                    _ => {
                        let node = &flow.nodes[other as usize];
                        if inside(node.function) {
                            push(other, &mut stack);
                        } else {
                            // A variable outside the function.
                            found.stored = true;
                        }
                    }
                }
            }
        }
        found
    }
}

/// The binding whose object a property write writes into: `o` for
/// `o.p = v` and `o.a.b = v`. None for `this.p = v` and unknown targets.
fn store_root(flow: &FileFlow, member: u32) -> Option<u32> {
    let range = flow.nodes[member as usize].range;
    flow.mutations
        .iter()
        .filter(|m| {
            matches!(m.kind, MutationKind::PropertyWrite | MutationKind::Update)
                && range.is_within(&m.range)
        })
        .min_by_key(|m| m.range.len())
        .map(|m| m.binding)
}

/// The variable a method call `x.m(...)` (at `call`) may change: x, or the
/// variable x is read from (`a.b.m()`: a).
fn method_call_root(flow: &FileFlow, call: ByteRange) -> Option<u32> {
    flow.mutations
        .iter()
        .find(|m| m.kind == MutationKind::MethodCall && m.range == call)
        .map(|m| m.binding)
        .filter(|&root| {
            matches!(
                flow.nodes[root as usize].kind,
                FlowNodeKind::Variable | FlowNodeKind::Parameter
            )
        })
}

/// The variable a store at `target` (`o.p = v`, `o["p"] = v`, `a.b.p = v`)
/// writes into: o, or the variable the object is read from (a).
fn stored_into(flow: &FileFlow, target: u32) -> Option<u32> {
    let range = flow.nodes[target as usize].range;
    flow.mutations
        .iter()
        .filter(|m| {
            m.kind == MutationKind::PropertyWrite
                && m.range.start <= range.start
                && range.end <= m.range.end
        })
        .min_by_key(|m| m.range.len())
        .map(|m| m.binding)
        .filter(|&root| {
            matches!(
                flow.nodes[root as usize].kind,
                FlowNodeKind::Variable | FlowNodeKind::Parameter
            )
        })
}

/// A step a one-hop answer reports.
struct Hop {
    file: usize,
    node: u32,
    via: FlowEdgeKind,
    index: Option<u32>,
    boundary: bool,
    stop: bool,
    crossing: Option<Crossing>,
}

/// The steps one edge away from the node at `range`, each with depth 1:
/// the file's own edges (with `across_calls`, cut where a callee's summary
/// says the value doesn't come back), or with `call_steps` only the steps
/// into callees and out to callers.
pub fn one_hop(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    options: FlowOptions,
) -> FlowResult {
    let path = host.canonical(path);
    let (Some(flow), Some(_)) = (host.flow(&path), host.content(&path)) else {
        return FlowResult::default();
    };
    let Some(start) = flow.locate(range) else {
        return FlowResult::default();
    };
    let backward = options.direction == FlowDirection::Backward;
    let mut files: Vec<(PathBuf, Arc<FileFlow>)> = vec![(path.clone(), Arc::clone(&flow))];
    let mut file_ids: HashMap<PathBuf, usize> = HashMap::from([(path.clone(), 0)]);
    let mut open = |p: &Path, f: &Arc<FileFlow>| -> usize {
        if let Some(&id) = file_ids.get(p) {
            return id;
        }
        files.push((p.to_path_buf(), Arc::clone(f)));
        file_ids.insert(p.to_path_buf(), files.len() - 1);
        files.len() - 1
    };
    let mut hops: Vec<Hop> = Vec::new();
    let call_steps = options.call_steps;
    let mut summaries = (options.across_calls || call_steps).then(|| Summaries::new(host));
    let node = flow.nodes[start as usize].clone();

    // The call at the queried node, with its targets (backward only).
    let call_here = flow
        .call_by_node
        .get(&start)
        .map(|&c| &flow.calls[c as usize]);
    let edges = if backward {
        &flow.in_edges[start as usize]
    } else {
        &flow.out_edges[start as usize]
    };
    for &(other, edge) in edges {
        let call_edge = matches!(edge, FlowEdgeKind::Argument | FlowEdgeKind::Receiver);
        if backward && (edge == FlowEdgeKind::Return || (call_edge && !options.through_calls)) {
            continue;
        }
        if !options.through_calls {
            let pair = if backward {
                (other, start)
            } else {
                (start, other)
            };
            if flow.model_edges.contains(&pair) {
                continue;
            }
        }
        let target_node = &flow.nodes[other as usize];
        let (call_node, argument) = if backward {
            (start, other)
        } else {
            (other, start)
        };
        let call = flow
            .call_by_node
            .get(&call_node)
            .map(|&c| &flow.calls[c as usize]);
        let positions: Vec<usize> = match (edge, call) {
            (FlowEdgeKind::Argument, Some(call)) => call
                .args
                .iter()
                .enumerate()
                .filter(|(_, a)| **a == argument)
                .map(|(p, _)| p)
                .collect(),
            _ => Vec::new(),
        };
        let indexes: Vec<Option<u32>> = if positions.is_empty() {
            vec![if edge == FlowEdgeKind::Argument {
                None
            } else {
                target_node.index
            }]
        } else {
            positions.iter().map(|p| Some(*p as u32)).collect()
        };
        // Stored into `o.p` or `o[k]`: the object holds the value now, so a
        // walk goes on at `o` (passing `o` whole to a log carries it).
        // Every later use of `o` counts, as a library call's result counts
        // as derived from its arguments.
        if !backward && !call_steps && edge == FlowEdgeKind::Store {
            if let Some(object) = stored_into(&flow, other).filter(|&object| object != start) {
                hops.push(Hop {
                    file: 0,
                    node: object,
                    via: FlowEdgeKind::Store,
                    index: None,
                    boundary: false,
                    stop: false,
                    crossing: None,
                });
            }
        }
        for index in indexes.into_iter().filter(|_| !call_steps) {
            // Stored or returned: the value leaves this walk here.
            let mut stop = !backward && matches!(edge, FlowEdgeKind::Return | FlowEdgeKind::Store);
            // Across calls, a call's result carries only what its callees'
            // summaries say comes back out.
            if let (true, Some(call), Some(summaries)) = (call_edge, call, summaries.as_mut()) {
                let argument = (edge == FlowEdgeKind::Argument).then_some(argument);
                let flows = summaries.through_call(&path, &flow, call, argument);
                if !flows.returns {
                    if backward {
                        continue;
                    }
                    stop = true;
                }
            }
            hops.push(Hop {
                file: 0,
                node: other,
                via: edge,
                index,
                boundary: backward && is_boundary(target_node.kind),
                stop,
                crossing: None,
            });
        }

        // Forward across calls: into the callee's parameter; a returned
        // value out to the function's call sites.
        let Some(summaries) = summaries.as_mut() else {
            continue;
        };
        if backward || !call_steps {
            continue;
        }
        match (edge, call) {
            (FlowEdgeKind::Argument | FlowEdgeKind::Receiver, Some(call)) => {
                if edge == FlowEdgeKind::Argument {
                    for (target, function, bound) in bind_invocations(host, &path, &flow, call) {
                        let Some(target_flow) = host.flow(&target) else {
                            continue;
                        };
                        if (host.single_file() && target != path) || host.is_installed_file(&target)
                        {
                            continue;
                        }
                        if let Some(receiver) = bound.receiver.filter(|site| {
                            site.path == path && site.node == start && positions.contains(&0)
                        }) {
                            // A captured receiver only feeds `this` if a call
                            // invokes this bound function (not just `bind`).
                            let invoked = crate::inputs::receiver_inputs(host, &target, function)
                                .contains(&receiver);
                            if invoked {
                                for node in crate::query::receiver_nodes(&target_flow, function) {
                                    hops.push(Hop {
                                        file: open(&target, &target_flow),
                                        node,
                                        via: FlowEdgeKind::Receiver,
                                        index: None,
                                        boundary: false,
                                        stop: false,
                                        crossing: Some(Crossing::Into),
                                    });
                                }
                            }
                        }
                        for (at, _) in bound
                            .args
                            .as_deref()
                            .unwrap_or_default()
                            .iter()
                            .enumerate()
                            .filter(|(_, arg)| {
                                arg.path == path
                                    && arg.node == start
                                    && positions.iter().any(|p| *p != 0)
                            })
                        {
                            for param in summaries.params(&target, &target_flow, function) {
                                if target_flow.nodes[param as usize].index == Some(at as u32)
                                    && !target_flow.parameter_properties.contains_key(&param)
                                {
                                    hops.push(Hop {
                                        file: open(&target, &target_flow),
                                        node: param,
                                        via: FlowEdgeKind::Parameter,
                                        index: Some(at as u32),
                                        boundary: false,
                                        stop: false,
                                        crossing: Some(Crossing::Into),
                                    });
                                }
                            }
                        }
                    }
                }
                for target in summaries.targets(&path, &flow, call) {
                    if edge == FlowEdgeKind::Argument && target.mode.receiver(call) == Some(start) {
                        let file = open(&target.path, &target.flow);
                        for node in crate::query::receiver_nodes(&target.flow, target.function) {
                            hops.push(Hop {
                                file,
                                node,
                                via: FlowEdgeKind::Receiver,
                                index: None,
                                boundary: false,
                                stop: false,
                                crossing: Some(Crossing::Into),
                            });
                        }
                    }
                    let Some(landing) = summaries.landing(&flow, call, &target) else {
                        continue;
                    };
                    let lands: Vec<Lands> = if edge == FlowEdgeKind::Receiver {
                        landing.receiver.map(Lands::Param).into_iter().collect()
                    } else {
                        landing
                            .args
                            .iter()
                            .filter_map(|&(node, lands)| (node == start).then_some(lands))
                            .collect()
                    };
                    for lands in lands {
                        let Lands::Param(at) = lands else { continue };
                        let file = open(&target.path, &target.flow);
                        for param in summaries.params(&target.path, &target.flow, target.function) {
                            if target.flow.nodes[param as usize].index == Some(at)
                                && !target.flow.parameter_properties.contains_key(&param)
                            {
                                hops.push(Hop {
                                    file,
                                    node: param,
                                    via: FlowEdgeKind::Parameter,
                                    index: Some(at),
                                    boundary: false,
                                    stop: false,
                                    crossing: Some(Crossing::Into),
                                });
                            }
                        }
                    }
                }
            }
            (FlowEdgeKind::Return, _) => {
                let Some(&function) = flow.fn_by_node.get(&other) else {
                    continue;
                };
                for_each_call_site(
                    host,
                    &path,
                    function,
                    |site_path, site_flow, call_index, _| {
                        let Some(site) = site_flow
                            .calls
                            .get(call_index as usize)
                            .and_then(|call| site_flow.exact(call.range))
                        else {
                            return;
                        };
                        let file = open(site_path, site_flow);
                        hops.push(Hop {
                            file,
                            node: site,
                            via: FlowEdgeKind::Return,
                            index: None,
                            boundary: false,
                            stop: false,
                            crossing: Some(Crossing::Out),
                        });
                    },
                );
            }
            _ => {}
        }
    }

    // Backward across calls: a call's result to its callees' returned
    // values; a parameter to its callers' arguments.
    if let (true, true, Some(summaries)) = (call_steps, backward, summaries.as_mut()) {
        let backward_targets =
            call_here.map_or_else(Vec::new, |call| summaries.targets(&path, &flow, call));
        let constructor = call_here.is_some_and(|c| c.is_new)
            || backward_targets
                .iter()
                .any(|t| t.via == CallEdgeKind::Constructor);
        if !constructor {
            for target in &backward_targets {
                let function_node = target.flow.functions[target.function as usize].node;
                let file = open(&target.path, &target.flow);
                for &(value, edge) in &target.flow.in_edges[function_node as usize] {
                    if edge == FlowEdgeKind::Return {
                        hops.push(Hop {
                            file,
                            node: value,
                            via: FlowEdgeKind::Return,
                            index: None,
                            boundary: is_boundary(target.flow.nodes[value as usize].kind),
                            stop: false,
                            crossing: Some(Crossing::Into),
                        });
                    }
                }
            }
        }
        // A parameter has no property read, but a provider can attach
        // explicit field facts. When there are such facts, keep opening
        // the call-site files in their original order; the heap hops use
        // that order too.
        let skip_expansion = options.skip_caller_steps && !flow.field_accesses.contains_key(&start);
        if let (false, true, FlowNodeKind::Parameter, Some(function), Some(position)) = (
            skip_expansion,
            node.binding,
            node.kind,
            node.function,
            node.index,
        ) {
            let parameter_inputs = host.parameter_inputs();
            let mut inputs = if parameter_inputs {
                crate::inputs::parameter_inputs(host, &path, &flow, start)
            } else {
                Vec::new()
            };
            for_each_call_site(
                host,
                &path,
                function,
                |site_path, site_flow, call_index, via| {
                    let Some(call) = site_flow.calls.get(call_index as usize) else {
                        return;
                    };
                    // The reverse index supplies the direct target. Only hosts
                    // that model bind captures need to recover invocation metadata.
                    // No captures means a known empty prefix, not unknown arguments.
                    let direct = (!parameter_inputs).then(|| Target {
                        path: path.clone(),
                        flow: Arc::clone(&flow),
                        function,
                        via,
                        bound: Some(Vec::new()),
                        mode: ArgumentMode::Direct,
                    });
                    let resolved = if parameter_inputs {
                        summaries.targets(site_path, site_flow, call)
                    } else {
                        Vec::new()
                    };
                    for target in direct.into_iter().chain(resolved) {
                        if target.path != path || target.function != function {
                            continue;
                        }
                        if let Some(argument) = target
                            .bound
                            .as_ref()
                            .and_then(|args| args.get(position as usize))
                        {
                            inputs.push(argument.clone());
                        }
                        let Some(landing) = summaries.landing(site_flow, call, &target) else {
                            continue;
                        };
                        inputs.extend(
                            landing
                                .args
                                .iter()
                                .filter(|(_, lands)| *lands == Lands::Param(position))
                                .map(|&(node, _)| ArgumentSite {
                                    path: site_path.to_path_buf(),
                                    node,
                                }),
                        );
                        if landing.receiver == Some(position) {
                            if let crate::facts::CalleeFact::Member { object, .. } = &call.callee {
                                inputs.push(ArgumentSite {
                                    path: site_path.to_path_buf(),
                                    node: *object,
                                });
                            }
                        }
                    }
                },
            );
            for input in crate::inputs::project_arguments(host, &flow, start, inputs) {
                if host.single_file() && input.path != path {
                    continue;
                }
                let Some(input_flow) = host.flow(&input.path) else {
                    continue;
                };
                hops.push(Hop {
                    file: open(&input.path, &input_flow),
                    node: input.node,
                    via: FlowEdgeKind::Parameter,
                    index: Some(position),
                    boundary: is_boundary(input_flow.nodes[input.node as usize].kind),
                    stop: false,
                    crossing: Some(Crossing::Out),
                });
            }
        }
        if !skip_expansion {
            if let Some(&function) = flow.explicit_this.get(&start) {
                for input in crate::inputs::receiver_inputs(host, &path, function) {
                    let Some(input_flow) = host.flow(&input.path) else {
                        continue;
                    };
                    hops.push(Hop {
                        file: open(&input.path, &input_flow),
                        node: input.node,
                        via: FlowEdgeKind::Receiver,
                        index: None,
                        boundary: is_boundary(input_flow.nodes[input.node as usize].kind),
                        stop: false,
                        crossing: Some(Crossing::Out),
                    });
                }
            }
        }
    }

    // Through the heap: a stored value to the reads of the same member,
    // anywhere; a read back to the places that member is stored. Only for
    // a member the receiver pins down (see PROPERTY_FLOW.md and `fields`).
    if call_steps {
        let (projections, crossing) = if backward {
            (
                crate::inputs::member_inputs(host, &path, &flow, start),
                Crossing::Out,
            )
        } else {
            (
                crate::inputs::projected_reads(host, &path, &flow, start),
                Crossing::Into,
            )
        };
        for site in projections {
            if host.single_file() && path != site.path {
                continue;
            }
            let Some(site_flow) = host.flow(&site.path) else {
                continue;
            };
            let target = &site_flow.nodes[site.node as usize];
            hops.push(Hop {
                file: open(&site.path, &site_flow),
                node: site.node,
                via: FlowEdgeKind::Property,
                index: target.index,
                boundary: backward && is_boundary(target.kind),
                stop: false,
                crossing: Some(crossing),
            });
        }
        let sites = if backward {
            properties::read_key(host, &path, &flow, start)
                .map(|(key, name)| properties::stores_of(host, &path, &key, &name))
                .unwrap_or_default()
                .into_iter()
                .filter(|site| {
                    properties::reaches_read(&path, &flow, start, &site.path, &site.flow, site.node)
                })
                .collect()
        } else {
            let mut sites = Vec::new();
            for (key, name) in properties::stored_keys(host, &path, &flow, start) {
                sites.extend(
                    properties::reads_of(host, &path, &key, &name)
                        .into_iter()
                        .filter(|site| {
                            properties::reaches_read(
                                &site.path, &site.flow, site.node, &path, &flow, start,
                            )
                        }),
                );
            }
            sites
        };
        let via = if backward {
            FlowEdgeKind::Store
        } else {
            FlowEdgeKind::Property
        };
        let sites = sites
            .into_iter()
            .map(|site| (site.path, site.flow, site.node));
        let fields = crate::fields::sites(host, &path, &flow, start, backward)
            .into_iter()
            .map(|site| (site.path, site.flow, site.node));
        let containers = flow
            .container_hops(start, backward)
            .map(|node| (path.clone(), Arc::clone(&flow), node));
        let aggregates: &[u32] = if backward {
            flow.aggregate_sources
                .get(&start)
                .map_or(&[], std::slice::from_ref)
        } else {
            flow.aggregate_reads.get(&start).map_or(&[], Vec::as_slice)
        };
        let aggregate_sites = aggregates
            .iter()
            .map(|&node| (path.clone(), Arc::clone(&flow), node));
        for (site_path, site_flow, node) in
            sites.chain(fields).chain(containers).chain(aggregate_sites)
        {
            if site_path == path && node == start {
                continue;
            }
            let file = open(&site_path, &site_flow);
            hops.push(Hop {
                file,
                node,
                via,
                index: None,
                boundary: false,
                stop: false,
                crossing: None,
            });
        }
    }

    // A parameter with callers in scope, or a call into the workspace, is
    // not where the value stops any more (for a walk that takes call steps).
    if let (true, Some(summaries)) = (call_steps, summaries.as_mut()) {
        for hop in hops.iter_mut().filter(|h| h.boundary) {
            let hop_flow = &files[hop.file].1;
            let hop_path = &files[hop.file].0;
            let n = &hop_flow.nodes[hop.node as usize];
            hop.boundary = match n.kind {
                FlowNodeKind::Parameter => match (n.binding, n.function) {
                    (true, Some(function)) => !has_call_site(host, hop_path, function),
                    _ => true,
                },
                FlowNodeKind::Call => match hop_flow.call_by_node.get(&hop.node) {
                    Some(&c) => summaries
                        .targets(hop_path, hop_flow, &hop_flow.calls[c as usize])
                        .is_empty(),
                    None => true,
                },
                _ => true,
            };
        }
    }

    let mut steps: Vec<Vec<FlowStep>> = vec![Vec::new(); files.len()];
    let mut seen: FxHashSet<(usize, u32, FlowEdgeKind, Option<u32>)> = FxHashSet::default();
    for hop in hops {
        if !seen.insert((hop.file, hop.node, hop.via, hop.index)) {
            continue;
        }
        // Leave forward return sites in the file ordering even when
        // omitted: the same file might also have a later callee or heap hop.
        if options.skip_caller_steps && hop.crossing == Some(Crossing::Out) {
            continue;
        }
        let n = &files[hop.file].1.nodes[hop.node as usize];
        steps[hop.file].push(FlowStep {
            range: n.range,
            kind: n.kind,
            via: hop.via,
            name: n.name.as_deref().map(str::to_string),
            index: hop.index,
            depth: 1,
            boundary: hop.boundary,
            from: None,
            from_file: None,
            stop: hop.stop,
            crossing: hop.crossing,
        });
    }
    FlowResult {
        files: files
            .into_iter()
            .zip(steps)
            .enumerate()
            .filter(|(i, (_, steps))| *i == 0 || !steps.is_empty())
            .filter_map(|(_, ((file_path, _), steps))| {
                let content = host.content(&file_path)?;
                Some(FileFlowSteps {
                    file_path,
                    content,
                    steps,
                })
            })
            .collect(),
        truncated: false,
    }
}
