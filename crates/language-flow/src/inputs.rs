//! Bounded JavaScript argument and property projections. The input table is
//! seeded from syntax-resolved calls and bind captures, without following
//! parameters. This keeps caller discovery out of its own dependency graph.

use crate::facts::{BoundEntriesSource, FileFlow, Name};
use crate::once::BuildOnce;
use crate::query::{
    bind_invocations, invocations, object_entry, origins, ArgumentSite, FlowHost, Origin,
    DEFAULT_MAX_CALLERS,
};
use language_core::{FlowEdgeKind, FlowNodeKind};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct InputsSlot {
    incoming: BuildOnce<IncomingIndex>,
    projected: BuildOnce<ProjectedReads>,
}

impl InputsSlot {
    pub(crate) fn warm(&self, host: &dyn FlowHost) {
        self.incoming
            .get_or_build(|| IncomingIndex::build(host, None));
    }

    pub(crate) fn clear(&self) {
        self.incoming.clear();
        self.projected.clear();
    }
}

thread_local! {
    static PARAMETER_INPUTS_DISABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PROJECTION_DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

pub(crate) fn without_parameter_inputs<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            PARAMETER_INPUTS_DISABLED.set(self.0);
        }
    }
    let _restore = Restore(PARAMETER_INPUTS_DISABLED.replace(true));
    f()
}

/// Keep mutually recursive parameter/property lookups bounded even when
/// factory calls start a fresh local origin walk.
pub(crate) fn with_parameter_projection(f: impl FnOnce()) {
    let depth = PROJECTION_DEPTH.get();
    if PARAMETER_INPUTS_DISABLED.get() || depth >= 3 {
        return;
    }
    struct Restore(u8);
    impl Drop for Restore {
        fn drop(&mut self) {
            PROJECTION_DEPTH.set(self.0);
        }
    }
    let _restore = Restore(PROJECTION_DEPTH.replace(depth + 1));
    f();
}

/// Initial, syntax-resolved invocations only. This intentionally does not
/// discover more inputs from the parameter-derived callees it enables.
#[derive(Default)]
struct IncomingIndex {
    sites: FxHashMap<(PathBuf, u32), Vec<IncomingSite>>,
    contents: HashMap<PathBuf, Arc<str>>,
    object_stores: HashMap<ArgumentSite, HashMap<Name, Vec<ArgumentSite>>>,
}

#[derive(PartialEq, Eq)]
struct IncomingSite {
    args: Vec<ArgumentSite>,
    receiver: Option<ArgumentSite>,
}

impl IncomingIndex {
    fn build(host: &dyn FlowHost, only: Option<&Path>) -> Self {
        let contribution = |path: &Path| {
            let Some(flow) = host.flow(path) else {
                return (Vec::new(), false);
            };
            let calls = crate::query::receiver::lexical(|| {
                without_parameter_inputs(|| {
                    let mut found = Vec::new();
                    for call in &flow.calls {
                        if call.is_jsx {
                            continue;
                        }
                        let site = |node| ArgumentSite {
                            path: path.to_path_buf(),
                            node,
                        };
                        for (target, function, _, bound, mode) in
                            invocations(host, path, &flow, call, false)
                        {
                            let receiver = bound.receiver_at(path, call, mode);
                            let args = match (bound.args, mode.args(&flow, call)) {
                                (Some(mut bound), Some(actual)) if call.arg_names.is_empty() => {
                                    bound.extend(actual.iter().copied().map(site));
                                    bound
                                }
                                _ => Vec::new(),
                            };
                            if receiver.is_some() || !args.is_empty() {
                                found.push(((target, function), IncomingSite { args, receiver }));
                            }
                        }
                        if call.arg_names.is_empty() {
                            for (target, function, bound) in
                                bind_invocations(host, path, &flow, call)
                            {
                                if let Some(args) = bound.args.filter(|args| !args.is_empty()) {
                                    found.push((
                                        (target, function),
                                        IncomingSite {
                                            args,
                                            receiver: None,
                                        },
                                    ));
                                }
                            }
                        }
                    }
                    found
                })
            });
            (calls, !flow.binding_stores.is_empty())
        };
        let mut files =
            only.map_or_else(|| host.workspace_files(), |path| vec![path.to_path_buf()]);
        files.retain(|file| !host.is_installed_file(file));
        files.sort();
        let contributions: Vec<_> = if only.is_some() {
            files.iter().map(|path| contribution(path)).collect()
        } else {
            files.par_iter().map(|path| contribution(path)).collect()
        };
        let mut writers = Vec::new();
        let mut index = Self::from_sites(files.iter().zip(contributions).flat_map(
            |(path, (calls, writes))| {
                if writes {
                    writers.push(path.clone());
                }
                calls
            },
        ));
        index.contents = files
            .into_iter()
            .filter_map(|path| Some((path.clone(), host.content(&path)?)))
            .collect();
        index.index_object_stores(host, &writers);
        index
    }

    fn index_object_stores(&mut self, host: &dyn FlowHost, writers: &[PathBuf]) {
        let mut stores = HashMap::<ArgumentSite, HashMap<Name, Vec<ArgumentSite>>>::new();
        for path in writers {
            let Some(flow) = host.flow(path) else {
                continue;
            };
            for (&binding, values) in &flow.binding_stores {
                let Some(original) =
                    crate::aggregates::local_value(&flow, binding, crate::aggregates::MAX_DEPTH)
                else {
                    continue;
                };
                let parameter = &flow.nodes[original as usize];
                if parameter.kind != FlowNodeKind::Parameter
                    || flow.parameter_properties.contains_key(&original)
                    || flow.variadic.contains_key(&original)
                {
                    continue;
                }
                let (Some(function), Some(position)) = (parameter.function, parameter.index) else {
                    continue;
                };
                let args = self.arguments(host, path, function, Some(position));
                for arg in args {
                    let Some(owner) = ObjectOwner::from_argument(host, &arg) else {
                        continue;
                    };
                    let keys = stores.entry(owner.0).or_default();
                    for (name, value) in values {
                        keys.entry(name.clone()).or_default().push(ArgumentSite {
                            path: path.clone(),
                            node: *value,
                        });
                    }
                }
            }
        }
        self.object_stores = stores;
    }

    fn from_sites(sites: impl IntoIterator<Item = ((PathBuf, u32), IncomingSite)>) -> Self {
        let mut index = Self::default();
        for (target, args) in sites {
            let sites = index.sites.entry(target).or_default();
            if sites.len() <= DEFAULT_MAX_CALLERS as usize && !sites.contains(&args) {
                sites.push(args);
            }
        }
        index
    }

    fn unchanged(&self, host: &dyn FlowHost, path: &Path) -> bool {
        self.contents.get(path).is_some_and(|previous| {
            host.content(path)
                .is_some_and(|now| Arc::ptr_eq(previous, &now) || **previous == *now)
        })
    }

    fn arguments(
        &self,
        host: &dyn FlowHost,
        path: &Path,
        function: u32,
        position: Option<u32>,
    ) -> Vec<ArgumentSite> {
        let Some(sites) = self.sites.get(&(path.to_path_buf(), function)) else {
            return Vec::new();
        };
        if sites.len() > DEFAULT_MAX_CALLERS as usize || !self.unchanged(host, path) {
            return Vec::new();
        }
        distinct_arguments(
            sites
                .iter()
                .filter_map(|site| match position {
                    Some(position) => site.args.get(position as usize),
                    None => site.receiver.as_ref(),
                })
                .filter(|site| self.unchanged(host, &site.path))
                .cloned()
                .collect(),
        )
    }

    fn stores(&self, host: &dyn FlowHost, owner: &ObjectOwner, key: &str) -> Vec<ArgumentSite> {
        self.object_stores
            .get(&owner.0)
            .filter(|_| self.unchanged(host, &owner.0.path))
            .and_then(|keys| keys.get(key))
            .into_iter()
            .flatten()
            .filter(|site| self.unchanged(host, &site.path))
            .cloned()
            .collect()
    }
}

/// A caller's unambiguous local object allocation site, not a parameter
/// name, structural type, or the name of a member.
pub(crate) struct ObjectOwner(ArgumentSite);

impl ObjectOwner {
    pub(crate) fn from_argument(host: &dyn FlowHost, arg: &ArgumentSite) -> Option<Self> {
        let flow = host.flow(&arg.path)?;
        let node = crate::aggregates::local_object(&flow, arg.node)?;
        Some(Self(ArgumentSite {
            path: arg.path.clone(),
            node,
        }))
    }
}

pub(crate) fn object_stores(
    host: &dyn FlowHost,
    owner: &ObjectOwner,
    key: &str,
) -> Vec<ArgumentSite> {
    if PARAMETER_INPUTS_DISABLED.get() {
        return Vec::new();
    }
    if host.single_file() {
        IncomingIndex::build(host, Some(&owner.0.path)).stores(host, owner, key)
    } else if let Some(slot) = host.caller_index() {
        slot.inputs()
            .incoming
            .get_or_build(|| IncomingIndex::build(host, None))
            .stores(host, owner, key)
    } else {
        Vec::new()
    }
}

pub(crate) fn parameter_inputs(
    host: &dyn FlowHost,
    path: &Path,
    flow: &FileFlow,
    node: u32,
) -> Vec<ArgumentSite> {
    if PARAMETER_INPUTS_DISABLED.get() {
        return Vec::new();
    }
    let parameter = &flow.nodes[node as usize];
    let (Some(function), Some(position)) = (parameter.function, parameter.index) else {
        return Vec::new();
    };
    incoming(host, path, function, Some(position))
}

pub(crate) fn receiver_inputs(
    host: &dyn FlowHost,
    path: &Path,
    function: u32,
) -> Vec<ArgumentSite> {
    incoming(host, path, function, None)
}

fn incoming(
    host: &dyn FlowHost,
    path: &Path,
    function: u32,
    position: Option<u32>,
) -> Vec<ArgumentSite> {
    if PARAMETER_INPUTS_DISABLED.get() {
        Vec::new()
    } else if host.single_file() {
        IncomingIndex::build(host, Some(path)).arguments(host, path, function, position)
    } else if let Some(slot) = host.caller_index() {
        slot.inputs()
            .incoming
            .get_or_build(|| IncomingIndex::build(host, None))
            .arguments(host, path, function, position)
    } else {
        Vec::new()
    }
}

/// Source sites for a static projection, including scalar member values
/// that are not meaningful in call resolution.
pub(crate) fn project_arguments(
    host: &dyn FlowHost,
    flow: &FileFlow,
    parameter: u32,
    arguments: Vec<ArgumentSite>,
) -> Vec<ArgumentSite> {
    match flow.parameter_properties.get(&parameter) {
        Some(Some(keys)) => project_sites(host, arguments, keys, None),
        Some(None) => Vec::new(),
        None => distinct_arguments(arguments),
    }
}

fn distinct_arguments(arguments: Vec<ArgumentSite>) -> Vec<ArgumentSite> {
    let mut seen = HashSet::new();
    arguments
        .into_iter()
        .filter(|arg| seen.insert(arg.clone()))
        .collect()
}

fn project_sites(
    host: &dyn FlowHost,
    mut arguments: Vec<ArgumentSite>,
    keys: &[Name],
    inputs: Option<&IncomingIndex>,
) -> Vec<ArgumentSite> {
    for key in keys {
        let mut projected = Vec::new();
        for arg in arguments {
            if let Some(owner) = ObjectOwner::from_argument(host, &arg) {
                projected.extend(match inputs {
                    Some(index) => index.stores(host, &owner, key),
                    None => object_stores(host, &owner, key),
                });
            }
            let Some(flow) = host.flow(&arg.path) else {
                continue;
            };
            let mut bases = Vec::new();
            origins(
                host,
                &arg.path,
                &flow,
                arg.node,
                &mut HashSet::new(),
                &mut bases,
            );
            for base in bases {
                match base {
                    Origin::Node(path, flow, object)
                        if flow.object_copies.contains_key(&object) =>
                    {
                        if let Some(node) = crate::aggregates::copied_member(&flow, object, key) {
                            projected.push(ArgumentSite { path, node });
                        }
                    }
                    Origin::Node(path, flow, object) if !flow.open_objects.contains(&object) => {
                        if let Some((_, node)) = flow
                            .object_members
                            .get(&object)
                            .and_then(|members| members.iter().rev().find(|(name, _)| name == key))
                        {
                            if !flow
                                .fn_by_node
                                .get(node)
                                .is_some_and(|f| flow.functions[*f as usize].accessor.is_some())
                            {
                                projected.push(ArgumentSite { path, node: *node });
                            }
                        }
                    }
                    Origin::Namespace(path, module) => {
                        if let Some((path, range)) = host.resolve_import(&path, &module, key) {
                            if let Some(node) = host.flow(&path).and_then(|f| f.locate(range)) {
                                projected.push(ArgumentSite { path, node });
                            }
                        }
                    }
                    Origin::BoundEntries(path, flow, node) => {
                        if let Some(map) = flow.bound_entries.get(&node) {
                            let present = match &map.source {
                                BoundEntriesSource::Namespace(module) => {
                                    host.resolve_import(&path, module, key).is_some()
                                }
                                BoundEntriesSource::Object(object) => {
                                    object_entry(&flow, *object, key).is_some()
                                }
                            };
                            if present {
                                projected.push(ArgumentSite {
                                    path,
                                    node: map.bind,
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        arguments = distinct_arguments(projected);
    }
    distinct_arguments(arguments)
}

/// A projection on an incoming parameter, e.g. `options.name` or a
/// destructured `name`. Follow only local aliases on the receiving side.
fn parameter_projections(flow: &FileFlow, node: u32) -> Vec<(u32, Vec<Name>)> {
    let fact = &flow.nodes[node as usize];
    if let Some(keys) = flow.parameter_properties.get(&node) {
        return keys
            .as_ref()
            .map(|keys| (node, keys.to_vec()))
            .into_iter()
            .collect();
    }
    if fact.kind != FlowNodeKind::Member {
        return Vec::new();
    }
    let Some(key) = &fact.name else {
        return Vec::new();
    };
    let mut stack: Vec<_> = flow.in_edges[node as usize]
        .iter()
        .filter_map(|(from, via)| (*via == FlowEdgeKind::Property).then_some(*from))
        .collect();
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        let fact = &flow.nodes[current as usize];
        if fact.binding
            && fact.kind == FlowNodeKind::Parameter
            && !flow.rebound_bindings.contains(&current)
            && !flow.variadic.contains_key(&current)
        {
            let mut keys = match flow.parameter_properties.get(&current) {
                Some(Some(keys)) => keys.to_vec(),
                Some(None) => continue,
                None => Vec::new(),
            };
            keys.push(key.clone());
            found.push((current, keys));
        } else {
            stack.extend(
                flow.in_edges[current as usize]
                    .iter()
                    .filter_map(|(source, edge)| {
                        matches!(
                            edge,
                            FlowEdgeKind::Read | FlowEdgeKind::Assign | FlowEdgeKind::Alias
                        )
                        .then_some(*source)
                    }),
            );
        }
    }
    found
}

fn is_member_write(flow: &FileFlow, node: u32) -> bool {
    flow.in_edges[node as usize]
        .iter()
        .any(|(_, edge)| *edge == FlowEdgeKind::Store)
}

pub(crate) fn member_inputs(
    host: &dyn FlowHost,
    path: &Path,
    flow: &FileFlow,
    node: u32,
) -> Vec<ArgumentSite> {
    if !host.parameter_inputs()
        || flow.nodes[node as usize].kind != FlowNodeKind::Member
        || is_member_write(flow, node)
    {
        return Vec::new();
    }
    distinct_arguments(
        parameter_projections(flow, node)
            .into_iter()
            .flat_map(|(param, keys)| {
                project_sites(host, parameter_inputs(host, path, flow, param), &keys, None)
            })
            .collect(),
    )
}

#[derive(Default)]
struct ProjectedReads(HashMap<ArgumentSite, Vec<ArgumentSite>>);

impl ProjectedReads {
    fn build(host: &dyn FlowHost, inputs: &IncomingIndex) -> Self {
        let mut index = Self::default();
        let mut files: Vec<_> = inputs.sites.keys().map(|(path, _)| path).collect();
        files.sort();
        files.dedup();
        for path in files {
            let Some(flow) = host.flow(path) else {
                continue;
            };
            for (node, fact) in flow.nodes.iter().enumerate() {
                let node = node as u32;
                if (fact.kind != FlowNodeKind::Member
                    && !flow.parameter_properties.contains_key(&node))
                    || is_member_write(&flow, node)
                {
                    continue;
                }
                for (param, keys) in parameter_projections(&flow, node) {
                    let fact = &flow.nodes[param as usize];
                    let (Some(function), Some(position)) = (fact.function, fact.index) else {
                        continue;
                    };
                    let args = inputs.arguments(host, path, function, Some(position));
                    for source in project_sites(host, args, &keys, Some(inputs)) {
                        // Only store sites from the same content snapshot.
                        if inputs.unchanged(host, &source.path) {
                            index.0.entry(source).or_default().push(ArgumentSite {
                                path: path.clone(),
                                node,
                            });
                        }
                    }
                }
            }
        }
        index
    }
}

pub(crate) fn projected_reads(
    host: &dyn FlowHost,
    path: &Path,
    flow: &FileFlow,
    node: u32,
) -> Vec<ArgumentSite> {
    let fact = &flow.nodes[node as usize];
    if !host.parameter_inputs()
        || !(fact.binding
            || fact.kind == FlowNodeKind::Function
            || flow
                .binding_stores
                .values()
                .any(|stores| stores.iter().any(|(_, stored)| *stored == node))
            || flow.out_edges[node as usize].iter().any(|(other, via)| {
                *via == FlowEdgeKind::Store
                    || flow.object_members.contains_key(other)
                    || flow.out_edges[*other as usize]
                        .iter()
                        .any(|(next, _)| flow.object_members.contains_key(next))
            }))
    {
        return Vec::new();
    }
    let (inputs, reads) = if host.single_file() {
        let inputs = Arc::new(IncomingIndex::build(host, Some(path)));
        let reads = Arc::new(without_parameter_inputs(|| {
            ProjectedReads::build(host, &inputs)
        }));
        (inputs, reads)
    } else if let Some(slot) = host.caller_index() {
        let inputs = slot
            .inputs()
            .incoming
            .get_or_build(|| IncomingIndex::build(host, None));
        let reads = slot
            .inputs()
            .projected
            .get_or_build(|| without_parameter_inputs(|| ProjectedReads::build(host, &inputs)));
        (inputs, reads)
    } else {
        return Vec::new();
    };
    if !inputs.unchanged(host, path) {
        return Vec::new();
    }
    distinct_arguments(
        reads
            .0
            .get(&ArgumentSite {
                path: path.to_path_buf(),
                node,
            })
            .into_iter()
            .flatten()
            .filter(|site| inputs.unchanged(host, &site.path))
            .cloned()
            .collect(),
    )
}
