//! Property flow across functions: a read of `o.p` and the stores into `.p`
//! of the same object in other functions (`via: "field"` steps).
//!
//! "The same object" is decided by the receiver, never guessed:
//! - `this` in a class body, a `new C()`, what holds one, or a binding
//!   declared as `C` (`x: Svc`, `x: Svc | null`, `type S = Svc`) is an
//!   instance of `C`, and so is a member declared as `C` of one
//!   (`this.repo` with `repo: Repo`, a generic `box.v` with
//!   `box: Box<Repo>`) or an element of a `C[]`. Stores and reads
//!   link along the `extends` chain: a store in a base class reaches reads in
//!   its subclasses and the other way round, not across sibling classes.
//!   Python's `self` (a method's first parameter) is the same.
//! - A module-level binding (`config.p`), here or imported, is one object.
//! - An object literal is one object when it is evaluated once: at module
//!   level, or in a function both accesses are inside of.
//!
//! Anything else (a parameter with no type, `any`, a computed key `o[k]`, a
//! value returned by a call that builds a new object each time) has no
//! owner, so nothing links.
//!
//! Class field initializers (`count = 0`) and an object literal's own
//! properties (`{ debug: false }`) are stores too. `const { p } = o` reads
//! `o.p`. Stores and reads in the same function are not linked: the walk
//! inside a function already sees them in order.

use crate::facts::{CalleeFact, FileFlow};
use crate::once::BuildOnce;
use crate::query::{
    declared_type_names, origins, parent_classes, FlowHost, Origin, MAX_CLASS_DEPTH,
};
use language_core::{FlowEdgeKind, FlowNodeKind};
use parking_lot::{Mutex, RwLock};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// An object a property belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Owner {
    /// Instances of a class (its node).
    Class(PathBuf, u32),
    /// One object literal.
    Object(PathBuf, u32),
    /// A module-level binding.
    Binding(PathBuf, u32),
}

/// For each object a receiver may be: its owner first, then (for a class)
/// the classes it extends.
type Chains = Vec<Vec<Owner>>;

/// Which files a link may land in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// The queried file only.
    File,
    /// Every workspace file (unless the host is single-file).
    Workspace,
}

/// One property access at a node.
struct Access {
    /// The property name, without a private `#`.
    name: String,
    store: bool,
    how: Receiver,
}

#[derive(Clone, Copy)]
enum Receiver {
    /// `o.p`, `o.p = v`, `const { p } = o`: the object's node.
    Object(u32),
    /// A class field's initializer.
    Field(u32),
    /// An object literal's own property.
    Literal(u32),
}

fn bare(name: &str) -> &str {
    name.trim_start_matches('#')
}

fn has_in(flow: &FileFlow, node: u32, kind: FlowEdgeKind) -> bool {
    flow.in_edges[node as usize].iter().any(|(_, e)| *e == kind)
}

/// The property accesses at a node: usually none or one; a value written
/// into an object literal that is itself a read (`{ p: this.q }`) has two.
fn accesses(flow: &FileFlow, node: u32) -> Vec<Access> {
    let mut found = Vec::new();
    let n = &flow.nodes[node as usize];
    for (class, fields) in &flow.class_fields {
        for (name, field) in fields {
            if *field == node && has_in(flow, node, FlowEdgeKind::Store) {
                found.push(Access {
                    name: bare(name).to_string(),
                    store: true,
                    how: Receiver::Field(*class),
                });
            }
        }
    }
    for (object, members) in &flow.object_members {
        for (name, value) in members {
            if *value == node {
                found.push(Access {
                    name: bare(name).to_string(),
                    store: true,
                    how: Receiver::Literal(*object),
                });
            }
        }
    }
    found_with_read(flow, node, n, found)
}

fn found_with_read(
    flow: &FileFlow,
    node: u32,
    n: &crate::facts::FlowNode,
    mut found: Vec<Access>,
) -> Vec<Access> {
    for &(object, edge) in &flow.in_edges[node as usize] {
        if edge != FlowEdgeKind::Property {
            continue;
        }
        let name = match n.kind {
            FlowNodeKind::Member => n.name.as_deref().map(str::to_string),
            _ if n.binding => flow.property_keys.get(&(object, node)).cloned(),
            _ => None,
        };
        let Some(name) = name else { continue };
        found.push(Access {
            name: bare(&name).to_string(),
            store: n.kind == FlowNodeKind::Member && has_in(flow, node, FlowEdgeKind::Store),
            how: Receiver::Object(object),
        });
    }
    found
}

/// The class, then the classes it extends.
fn class_chain(host: &dyn FlowHost, path: &Path, flow: &Arc<FileFlow>, class: u32) -> Vec<Owner> {
    let mut chain = vec![Owner::Class(path.to_path_buf(), class)];
    let mut frontier = vec![(path.to_path_buf(), Arc::clone(flow), class)];
    for _ in 0..MAX_CLASS_DEPTH {
        let mut next = Vec::new();
        for (p, f, c) in &frontier {
            for (pp, pf, pc) in parent_classes(host, p, f, *c) {
                let owner = Owner::Class(pp.clone(), pc);
                if !chain.contains(&owner) {
                    chain.push(owner);
                    next.push((pp, pf, pc));
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    chain
}

/// Whether `ancestor` is `function` or a function around it (None is the
/// module's top level, around everything).
fn encloses(flow: &FileFlow, ancestor: Option<u32>, function: Option<u32>) -> bool {
    let Some(ancestor) = ancestor else {
        return true;
    };
    let mut current = function;
    while let Some(index) = current {
        if index == ancestor {
            return true;
        }
        current = flow.functions[index as usize].parent;
    }
    false
}

/// The receiver is the class itself (`Svc.count`, a static access), not an
/// instance: it holds the class, by value, here or through an import.
fn static_receiver(host: &dyn FlowHost, path: &Path, flow: &Arc<FileFlow>, object: u32) -> bool {
    let mut seen = HashSet::new();
    let mut stack = vec![object];
    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        // A declared type: an instance.
        if flow.type_names.contains_key(&current) || flow.annotations.contains_key(&current) {
            continue;
        }
        match flow.nodes[current as usize].kind {
            FlowNodeKind::Class => return true,
            FlowNodeKind::Import => {
                let mut found = Vec::new();
                origins(host, path, flow, current, &mut HashSet::new(), &mut found);
                if found.iter().any(|o| {
                    matches!(o, Origin::Node(_, f, n) if f.nodes[*n as usize].kind == FlowNodeKind::Class)
                }) {
                    return true;
                }
                continue;
            }
            _ => {}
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
    false
}

/// Module-level bindings the value at `start` is read from, here or in the
/// module an import names.
fn module_bindings(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    start: u32,
    seen: &mut HashSet<(PathBuf, u32)>,
    out: &mut Vec<Owner>,
) {
    let mut stack = vec![start];
    while let Some(current) = stack.pop() {
        if !seen.insert((path.to_path_buf(), current)) {
            continue;
        }
        let node = &flow.nodes[current as usize];
        if node.binding && node.function.is_none() && node.kind == FlowNodeKind::Variable {
            let owner = Owner::Binding(path.to_path_buf(), current);
            if !out.contains(&owner) {
                out.push(owner);
            }
        }
        if node.kind == FlowNodeKind::Import {
            if let Some(import) = flow.imports.get(&current) {
                if !import.namespace {
                    if let Some((target, range)) =
                        host.resolve_import(path, &import.module, &import.name)
                    {
                        if let Some(target_flow) = host.flow(&target) {
                            if let Some(binding) = target_flow.exact(range) {
                                module_bindings(host, &target, &target_flow, binding, seen, out);
                            }
                        }
                    }
                }
            }
            continue;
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

/// The owners of what the object at `object` may be, seen from code in
/// `at_function`.
fn receiver_owners(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    object: u32,
    at_function: Option<u32>,
) -> Chains {
    let mut chains: Chains = Vec::new();
    let object_node = &flow.nodes[object as usize];
    if object_node.kind == FlowNodeKind::This {
        // JavaScript records the class a `this` belongs to; Python's `self`
        // is the instance of the class its method is in.
        let class = match flow.this_class.get(&object) {
            Some(&class) => Some(class),
            None if flow.bound_self => flow.class_of(object_node.function),
            None => None,
        };
        if let Some(class) = class {
            chains.push(class_chain(host, path, flow, class));
        }
        return chains;
    }
    if flow.super_nodes.contains(&object) {
        return chains;
    }
    // Method calls inside follow values only, not their receiver's declared
    // type (as the callers table does; see query::file_calls). Links ask
    // for the owners of every access named like the one asked about, in
    // the workspace, and there a call's result asks for its targets, a
    // method call the values leave unresolved asks for its receiver's
    // type, which asks for call results again, each walk afresh: on a value
    // rebuilt from calls on itself on branches (cal.com's slots.ts,
    // `t = t.set(…).set(…)`, `t = t.tz(…)` in a loop) one link took
    // minutes. Annotations are still followed.
    crate::query::with_values_only(true, || {
        let (is_static, mut chains) = value_owners(host, path, flow, object, at_function);
        // Nothing from the values: the receiver's declared class
        // (`this.repo.items` with `repo: Repo`, `x: Repo | null`).
        if chains.is_empty() && !is_static {
            if let Some(crate::types::Ty::Class(class_path, class_flow, class, _)) =
                crate::types::type_of(host, path, flow, object, 0)
            {
                chains.push(class_chain(host, &class_path, &class_flow, class));
            }
        }
        chains
    })
}

/// What [receiver_owners] finds from the values the object may be, and
/// whether it is a class itself (`C.x`).
fn value_owners(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    object: u32,
    at_function: Option<u32>,
) -> (bool, Chains) {
    let mut chains: Chains = Vec::new();
    let push = |chains: &mut Chains, chain: Vec<Owner>| {
        if !chains.contains(&chain) {
            chains.push(chain);
        }
    };
    let is_static = static_receiver(host, path, flow, object);
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    origins(host, path, flow, object, &mut seen, &mut found);
    for named in declared_type_names(flow, object) {
        origins(host, path, flow, named, &mut seen, &mut found);
    }
    for origin in &found {
        let Origin::Node(origin_path, origin_flow, node) = origin else {
            continue;
        };
        let origin_node = &origin_flow.nodes[*node as usize];
        match origin_node.kind {
            FlowNodeKind::Class if !is_static => {
                push(
                    &mut chains,
                    class_chain(host, origin_path, origin_flow, *node),
                );
            }
            FlowNodeKind::Call => {
                // `new C()`, or `C()` where calling a class makes an instance.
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
                            push(
                                &mut chains,
                                class_chain(host, class_path, class_flow, *class_node),
                            );
                        }
                    }
                }
            }
            // One object literal: one object only when it is evaluated once
            // for both accesses.
            FlowNodeKind::Object => {
                let evaluated_once = origin_node.function.is_none()
                    || (origin_path == path && encloses(flow, origin_node.function, at_function));
                if evaluated_once {
                    push(&mut chains, vec![Owner::Object(origin_path.clone(), *node)]);
                }
            }
            _ => {}
        }
    }
    let mut bindings = Vec::new();
    module_bindings(host, path, flow, object, &mut HashSet::new(), &mut bindings);
    for binding in bindings {
        push(&mut chains, vec![binding]);
    }
    (is_static, chains)
}

/// The owners of an access.
fn owners(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    access: &Access,
) -> Chains {
    let at_function = flow.nodes[node as usize].function;
    match access.how {
        Receiver::Object(object) => receiver_owners(host, path, flow, object, at_function),
        Receiver::Field(class) => vec![class_chain(host, path, flow, class)],
        Receiver::Literal(object) => {
            let literal = &flow.nodes[object as usize];
            let mut chains: Chains = Vec::new();
            if literal.function.is_none() || encloses(flow, literal.function, at_function) {
                chains.push(vec![Owner::Object(path.to_path_buf(), object)]);
            }
            // `const config = { … }` at module level: the binding too.
            for &(binding, edge) in &flow.out_edges[object as usize] {
                let b = &flow.nodes[binding as usize];
                if edge == FlowEdgeKind::Assign
                    && b.binding
                    && b.function.is_none()
                    && b.kind == FlowNodeKind::Variable
                {
                    chains.push(vec![Owner::Binding(path.to_path_buf(), binding)]);
                }
            }
            chains
        }
    }
}

/// Whether two accesses may be to the same object's property: one owner is
/// the other's, or a class the other's class extends (either way round).
fn same_object(a: &Chains, b: &Chains) -> bool {
    a.iter().any(|ca| {
        b.iter()
            .any(|cb| cb.contains(&ca[0]) || ca.contains(&cb[0]))
    })
}

/// The accesses `.name` in a file a link may land on, by role.
fn candidates(flow: &FileFlow, name: &str, store: bool) -> Vec<(u32, Access)> {
    let mut nodes: Vec<u32> = Vec::new();
    for (index, n) in flow.nodes.iter().enumerate() {
        let index = index as u32;
        let named = n.name.as_deref().map(bare) == Some(name);
        if (n.kind == FlowNodeKind::Member && named)
            || (!store && n.binding && has_in(flow, index, FlowEdgeKind::Property))
        {
            nodes.push(index);
        }
    }
    if store {
        // Object literal properties, and class fields (a Python class
        // attribute is a binding in the class body).
        let fields = flow.class_fields.values().flatten();
        for (member, value) in flow.object_members.values().flatten().chain(fields) {
            if bare(member) == name && !nodes.contains(value) {
                nodes.push(*value);
            }
        }
    }
    accesses_named(flow, &nodes, name, store)
}

/// The accesses `.name` by role at `nodes`, in order.
fn accesses_named(flow: &FileFlow, nodes: &[u32], name: &str, store: bool) -> Vec<(u32, Access)> {
    let mut found = Vec::new();
    for &index in nodes {
        for access in accesses(flow, index) {
            if access.name == name && access.store == store {
                found.push((index, access));
            }
        }
    }
    found
}

/// The nodes [`candidates`] looks at, for every name at once, less those
/// with no access under the name in the role: by bare name, (reads,
/// stores), each list in the order `candidates` builds it, so
/// `accesses_named` finds the same accesses in it. A binding with a
/// `Property` edge in is a read candidate of each key it is read under
/// (`candidates` takes it for any name, and `accesses` then keeps only
/// those keys).
fn candidate_nodes(flow: &FileFlow) -> HashMap<&str, NameNodes> {
    let mut by_name: HashMap<&str, (Vec<u32>, Vec<u32>)> = HashMap::new();
    for (index, n) in flow.nodes.iter().enumerate() {
        let index = index as u32;
        let member = match (n.kind, n.name.as_deref()) {
            (FlowNodeKind::Member, Some(name)) => Some(bare(name)),
            _ => None,
        };
        if let Some(name) = member {
            let (reads, stores) = by_name.entry(name).or_default();
            reads.push(index);
            stores.push(index);
        }
        if n.binding {
            for &(object, edge) in &flow.in_edges[index as usize] {
                if edge != FlowEdgeKind::Property {
                    continue;
                }
                // `found_with_read`: a member is read under its own name.
                let key = match member {
                    Some(name) => Some(name),
                    None if n.kind == FlowNodeKind::Member => None,
                    None => flow.property_keys.get(&(object, index)).map(|k| bare(k)),
                };
                if let Some(key) = key {
                    let reads = &mut by_name.entry(key).or_default().0;
                    if reads.last() != Some(&index) {
                        reads.push(index);
                    }
                }
            }
        }
    }
    let fields = flow.class_fields.values().flatten();
    for (member, value) in flow.object_members.values().flatten().chain(fields) {
        let stores = &mut by_name.entry(bare(member)).or_default().1;
        if !stores.contains(value) {
            stores.push(*value);
        }
    }
    // Only the nodes `accesses_named` keeps: an access under the name in
    // the list's role. A member is listed above under both roles and a
    // binding under any key; on a common name (`.map`) nearly every node
    // is a read, and a file whose list is empty is not opened. First, the
    // stores `accesses` finds at a node from the fields and literals.
    let mut stored: HashMap<u32, Vec<(&str, Receiver)>> = HashMap::new();
    for (class, fields) in &flow.class_fields {
        for (name, field) in fields {
            if has_in(flow, *field, FlowEdgeKind::Store) {
                let how = Receiver::Field(*class);
                stored.entry(*field).or_default().push((bare(name), how));
            }
        }
    }
    for (object, members) in &flow.object_members {
        for (name, value) in members {
            let how = Receiver::Literal(*object);
            stored.entry(*value).or_default().push((bare(name), how));
        }
    }
    // None without an access under `name` in the role at `node`; else
    // whether each is to an object of this file alone.
    let role = |node: u32, name: &str, store: bool| {
        let mut found = false;
        let mut local = true;
        if store {
            for (stored_name, how) in stored.get(&node).into_iter().flatten() {
                if *stored_name == name {
                    found = true;
                    local &= owned_here(flow, *how);
                }
            }
        }
        for access in found_with_read(flow, node, &flow.nodes[node as usize], Vec::new()) {
            if access.name == name && access.store == store {
                found = true;
                local &= owned_here(flow, access.how);
            }
        }
        found.then_some(local)
    };
    let mut out: HashMap<&str, NameNodes> = HashMap::with_capacity(by_name.len());
    for (name, (mut reads, mut stores)) in by_name {
        let (mut reads_local, mut stores_local) = (true, true);
        reads.retain(|&node| {
            role(node, name, false)
                .inspect(|l| reads_local &= l)
                .is_some()
        });
        stores.retain(|&node| {
            role(node, name, true)
                .inspect(|l| stores_local &= l)
                .is_some()
        });
        if reads.is_empty() && stores.is_empty() {
            continue;
        }
        out.insert(
            name,
            NameNodes {
                reads,
                stores,
                reads_local,
                stores_local,
            },
        );
    }
    out
}

/// A file's candidate nodes for one name, by role, and whether every
/// access in the role is owned here (see [`owned_here`]).
struct NameNodes {
    reads: Vec<u32>,
    stores: Vec<u32>,
    reads_local: bool,
    stores_local: bool,
}

/// Whether every owner an access may have (see [`owners`]) is in its own
/// file, decided from that file's facts alone: an object literal's own
/// property (the literal, or its module-level binding), or `this` or a
/// field of a class that extends nothing (`[the class]`; no class, no
/// owner). Such an access links only to accesses whose owners include an
/// object of that file.
fn owned_here(flow: &FileFlow, how: Receiver) -> bool {
    let extends_nothing = |class: u32| !flow.class_extends.contains_key(&class);
    match how {
        Receiver::Literal(_) => true,
        Receiver::Field(class) => extends_nothing(class),
        Receiver::Object(object) => {
            let node = &flow.nodes[object as usize];
            if node.kind == FlowNodeKind::This {
                match flow.this_class.get(&object) {
                    Some(&class) => extends_nothing(class),
                    None if flow.bound_self => {
                        flow.class_of(node.function).is_none_or(extends_nothing)
                    }
                    None => true,
                }
            } else {
                flow.super_nodes.contains(&object)
            }
        }
    }
}

fn owner_path(owner: &Owner) -> &Path {
    match owner {
        Owner::Class(path, _) | Owner::Object(path, _) | Owner::Binding(path, _) => path,
    }
}

/// The workspace files (other than `path`) whose text has `name`, in
/// workspace order: where a link may land, without an index.
fn scan_files(host: &dyn FlowHost, path: &Path, name: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::from([path.to_path_buf()]);
    for file in host.workspace_files() {
        let file = host.canonical(&file);
        if seen.contains(&file) {
            continue;
        }
        if host
            .content(&file)
            .is_some_and(|content| content.contains(name))
        {
            seen.insert(file.clone());
            files.push(file);
        }
    }
    files
}

/// One file's candidate nodes for a name, and whether every access in
/// the role is owned in the file ([`owned_here`]).
struct FileNodes {
    file: u32,
    reads: Box<[u32]>,
    stores: Box<[u32]>,
    reads_local: bool,
    stores_local: bool,
}

/// The workspace's property accesses by name: for each name, the files
/// with an access under it (workspace order) and the nodes `candidates`
/// would pick there. A file whose facts have no access named `p` gets no
/// link for `.p`, so the files are the ones scanning each file's text for
/// `p` finds that can link. Each file's lists hold for the content they
/// were built from; facts are a pure function of the content, so they stay
/// right as long as it does.
#[derive(Default)]
struct PropertyIndex {
    paths: Vec<PathBuf>,
    ids: HashMap<PathBuf, u32>,
    contents: Vec<Option<Arc<str>>>,
    by_name: HashMap<Box<str>, Vec<FileNodes>>,
}

type Lists = Vec<(Box<str>, NameNodes)>;

/// A file's lists and the content they were built from.
type BuiltLists = (Option<Arc<str>>, Lists);

/// A file's [`BuiltLists`]; None without facts.
type FileLists = Option<BuiltLists>;

/// A file's candidate nodes in a role from the index, and whether they are
/// all owned in the file; None when the index does not hold them.
type IndexedNodes = Option<(Vec<u32>, bool)>;

fn lists_of(host: &dyn FlowHost, file: &Path) -> FileLists {
    let content = host.content(file);
    let flow = host.flow(file)?;
    Some((content, lists_from(&flow)))
}

fn lists_from(flow: &FileFlow) -> Lists {
    candidate_nodes(flow)
        .into_iter()
        .map(|(name, nodes)| (Box::from(name), nodes))
        .collect()
}

impl PropertyIndex {
    /// The index of the workspace's files: each file's lists from `primed`
    /// when it has them, else from its facts.
    fn build(host: &dyn FlowHost, primed: &(dyn Fn(&Path) -> FileLists + Sync)) -> Self {
        let mut seen = HashSet::new();
        let files: Vec<PathBuf> = host
            .workspace_files()
            .into_iter()
            .map(|file| host.canonical(&file))
            .filter(|file| seen.insert(file.clone()))
            .collect();
        let per_file: Vec<(PathBuf, FileLists)> = files
            .into_par_iter()
            .map(|file| {
                let lists = primed(&file).or_else(|| lists_of(host, &file));
                (file, lists)
            })
            .collect();
        let mut index = PropertyIndex::default();
        for (file, lists) in per_file {
            index.add(file, lists);
        }
        index
    }

    /// A file at the end of the order (a file with no facts is kept, so a
    /// later change finds its place).
    fn add(&mut self, file: PathBuf, lists: FileLists) {
        let id = self.paths.len() as u32;
        self.ids.insert(file.clone(), id);
        self.paths.push(file);
        let (content, lists) = lists.unwrap_or_default();
        self.contents.push(content);
        self.put(id, lists);
    }

    fn put(&mut self, id: u32, lists: Lists) {
        for (name, nodes) in lists {
            let entries = self.by_name.entry(name).or_default();
            let at = entries.partition_point(|e| e.file < id);
            entries.insert(
                at,
                FileNodes {
                    file: id,
                    reads: nodes.reads.into(),
                    stores: nodes.stores.into(),
                    reads_local: nodes.reads_local,
                    stores_local: nodes.stores_local,
                },
            );
        }
    }

    /// Bring a file whose content changed, or that is new, up to date.
    fn refresh(&mut self, host: &dyn FlowHost, file: &Path) {
        let lists = lists_of(host, file);
        let Some(&id) = self.ids.get(file) else {
            self.add(file.to_path_buf(), lists);
            return;
        };
        for entries in self.by_name.values_mut() {
            entries.retain(|e| e.file != id);
        }
        self.by_name.retain(|_, entries| !entries.is_empty());
        let (content, lists) = lists.unwrap_or_default();
        self.contents[id as usize] = content;
        self.put(id, lists);
    }

    /// Whether `file`'s lists were built from its content now.
    fn current(&self, host: &dyn FlowHost, id: u32) -> bool {
        let built = &self.contents[id as usize];
        let now = host.content(&self.paths[id as usize]);
        match (built, &now) {
            (Some(built), Some(now)) => Arc::ptr_eq(built, now) || **built == **now,
            (None, None) => true,
            _ => false,
        }
    }
}

/// How an access's owners are memoized: the file, the node, and the
/// receiver.
type OwnersKey = (PathBuf, u32, u8, u32);

fn owners_key(path: &Path, node: u32, how: &Receiver) -> OwnersKey {
    let (kind, at) = match *how {
        Receiver::Object(object) => (0, object),
        Receiver::Field(class) => (1, class),
        Receiver::Literal(object) => (2, object),
    };
    (path.to_path_buf(), node, kind, at)
}

/// What field links keep between queries, with the callers table: the
/// property index (built on the first workspace link query) and the owners
/// of the accesses seen so far, both for the workspace as it is. A file
/// whose content changes, or that appears, is noted with
/// [`PropertySlot::changed`]: its index entry is brought up to date on the
/// next query; on an edit the owners, which may depend on any file, are
/// dropped.
///
/// While the index is built, a host that parses the workspace for it can
/// hand each file's lists over from the facts it just built
/// ([`PropertySlot::prime`]): a workspace's facts do not all stay cached,
/// and the build would parse every file again.
#[derive(Default)]
pub struct PropertySlot {
    index: BuildOnce<RwLock<PropertyIndex>>,
    changed: Mutex<HashSet<PathBuf>>,
    owners: RwLock<HashMap<OwnersKey, Arc<Chains>>>,
    collecting: AtomicBool,
    primed: Mutex<HashMap<PathBuf, BuiltLists>>,
}

impl PropertySlot {
    pub fn clear(&self) {
        self.index.clear();
        self.changed.lock().clear();
        self.owners.write().clear();
    }

    /// Whether the index is being built and takes [`PropertySlot::prime`].
    pub fn collecting(&self) -> bool {
        self.collecting.load(Ordering::Relaxed)
    }

    /// `file`'s facts, built from `content`, while the index is being
    /// built: its lists, for the build to take.
    pub fn prime(&self, file: &Path, content: Option<Arc<str>>, flow: &FileFlow) {
        if !self.collecting() {
            return;
        }
        let lists = lists_from(flow);
        self.primed
            .lock()
            .insert(file.to_path_buf(), (content, lists));
    }

    /// `file`'s content changed (`edited`), or it was added to the
    /// workspace. A file is added when something first needs it, so owners
    /// found before did not depend on it; an edit may change any of them.
    pub fn changed(&self, file: &Path, edited: bool) {
        self.changed.lock().insert(file.to_path_buf());
        if edited {
            self.owners.write().clear();
        }
    }

    fn index(&self, host: &dyn FlowHost) -> Arc<RwLock<PropertyIndex>> {
        let index = self.index.get_or_build(|| {
            // What changed so far, the build sees.
            self.changed.lock().clear();
            struct Collecting<'a>(&'a PropertySlot);
            impl Drop for Collecting<'_> {
                fn drop(&mut self) {
                    self.0.collecting.store(false, Ordering::Relaxed);
                    self.0.primed.lock().clear();
                }
            }
            self.collecting.store(true, Ordering::Relaxed);
            let _collecting = Collecting(self);
            let take = |file: &Path| self.primed.lock().remove(file);
            RwLock::new(PropertyIndex::build(host, &take))
        });
        let changed = std::mem::take(&mut *self.changed.lock());
        if !changed.is_empty() {
            let mut index = index.write();
            for file in changed {
                index.refresh(host, &file);
            }
        }
        index
    }

    fn owners(
        &self,
        host: &dyn FlowHost,
        path: &Path,
        flow: &Arc<FileFlow>,
        node: u32,
        access: &Access,
    ) -> Arc<Chains> {
        let key = owners_key(path, node, &access.how);
        if let Some(chains) = self.owners.read().get(&key) {
            return Arc::clone(chains);
        }
        let chains = Arc::new(owners(host, path, flow, node, access));
        self.owners.write().insert(key, Arc::clone(&chains));
        chains
    }
}

/// The owners of an access, memoized when the host keeps a slot.
fn owners_of(
    host: &dyn FlowHost,
    slot: Option<&PropertySlot>,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    access: &Access,
) -> Arc<Chains> {
    match slot {
        Some(slot) => slot.owners(host, path, flow, node, access),
        None => Arc::new(owners(host, path, flow, node, access)),
    }
}

/// Where the accesses named `name` may be, by file: the queried file first,
/// then the rest of the workspace (with `Scope::Workspace`), each with the
/// candidate nodes when the index has them for its current content, and
/// whether they are all owned in the file ([`owned_here`]).
fn files_for(
    host: &dyn FlowHost,
    slot: Option<&PropertySlot>,
    path: &Path,
    name: &str,
    backward: bool,
    scope: Scope,
) -> Vec<(PathBuf, IndexedNodes)> {
    let workspace = scope == Scope::Workspace && !host.single_file();
    let Some(slot) = slot.filter(|_| workspace) else {
        let mut files = vec![(path.to_path_buf(), None)];
        if workspace {
            files.extend(scan_files(host, path, name).into_iter().map(|f| (f, None)));
        }
        return files;
    };
    let index = slot.index(host);
    let index = index.read();
    let nodes = |e: &FileNodes| {
        if !index.current(host, e.file) {
            return None;
        }
        Some(if backward {
            (e.stores.to_vec(), e.stores_local)
        } else {
            (e.reads.to_vec(), e.reads_local)
        })
    };
    let entries = index.by_name.get(name).map(Vec::as_slice).unwrap_or(&[]);
    let mut files = Vec::with_capacity(entries.len() + 1);
    // The queried file: its own entry, or (no access under the name there,
    // or not a workspace file) the scan of its facts.
    let own = index.ids.get(path).copied();
    let here = match own {
        Some(id) => match entries.iter().find(|e| e.file == id) {
            Some(e) => nodes(e),
            None if index.current(host, id) => Some((Vec::new(), true)),
            None => None,
        },
        None => None,
    };
    files.push((path.to_path_buf(), here));
    for e in entries {
        if Some(e.file) == own {
            continue;
        }
        files.push((index.paths[e.file as usize].clone(), nodes(e)));
    }
    files
}

/// The other side of the property accesses at `node`: backward, the stores
/// a read may see; forward, the reads a store may reach. Only accesses in
/// other functions whose receiver is known to be the same object (see the
/// module docs). Each is (file, its facts, node).
pub fn links(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    backward: bool,
    scope: Scope,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let mut out: Vec<(PathBuf, Arc<FileFlow>, u32)> = Vec::new();
    // Backward from a read to the stores; forward from a store to the reads.
    let mine: Vec<Access> = accesses(flow, node)
        .into_iter()
        .filter(|a| a.store != backward)
        .collect();
    if mine.is_empty() {
        return out;
    }
    let slot = host.caller_index().map(|slot| slot.properties());
    let function = flow.nodes[node as usize].function;
    for access in mine {
        let chains = owners_of(host, slot, path, flow, node, &access);
        if chains.is_empty() {
            continue;
        }
        // The files this access's owners are in.
        let near: HashSet<&Path> = chains.iter().flatten().map(owner_path).collect();
        for (file, nodes) in files_for(host, slot, path, &access.name, backward, scope) {
            // No access of the wanted role there (a file that only reads
            // `.p`, for the stores into it), or only ones owned in the file
            // and this access has no owner there (`{ p: … }` literals
            // elsewhere): no link, and its facts, which may have to be
            // parsed again, are not needed.
            let nodes = match nodes {
                Some((nodes, local)) => {
                    if nodes.is_empty() || (local && !near.contains(file.as_path())) {
                        continue;
                    }
                    Some(nodes)
                }
                None => None,
            };
            let Some(file_flow) = (if file == path {
                Some(Arc::clone(flow))
            } else {
                host.flow(&file)
            }) else {
                continue;
            };
            let found = match nodes {
                Some(nodes) => accesses_named(&file_flow, &nodes, &access.name, backward),
                None => candidates(&file_flow, &access.name, backward),
            };
            for (other, other_access) in found {
                if file == path && file_flow.nodes[other as usize].function == function {
                    continue;
                }
                if out.iter().any(|(p, _, n)| *p == file && *n == other) {
                    continue;
                }
                let other_chains = owners_of(host, slot, &file, &file_flow, other, &other_access);
                if same_object(&chains, &other_chains) {
                    out.push((file.clone(), Arc::clone(&file_flow), other));
                }
            }
        }
    }
    out
}
