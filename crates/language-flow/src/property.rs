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
use crate::query::{
    declared_type_names, origins, parent_classes, FlowHost, Origin, MAX_CLASS_DEPTH,
};
use language_core::{FlowEdgeKind, FlowNodeKind};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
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
    let mut found = Vec::new();
    for index in nodes {
        for access in accesses(flow, index) {
            if access.name == name && access.store == store {
                found.push((index, access));
            }
        }
    }
    found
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
    let function = flow.nodes[node as usize].function;
    for access in mine {
        let chains = owners(host, path, flow, node, &access);
        if chains.is_empty() {
            continue;
        }
        let mut files = vec![path.to_path_buf()];
        if scope == Scope::Workspace && !host.single_file() {
            for file in host.workspace_files() {
                let file = host.canonical(&file);
                if files.contains(&file) {
                    continue;
                }
                if host
                    .content(&file)
                    .is_some_and(|content| content.contains(access.name.as_str()))
                {
                    files.push(file);
                }
            }
        }
        for file in files {
            let Some(file_flow) = (if file == path {
                Some(Arc::clone(flow))
            } else {
                host.flow(&file)
            }) else {
                continue;
            };
            for (other, other_access) in candidates(&file_flow, &access.name, backward) {
                if file == path && file_flow.nodes[other as usize].function == function {
                    continue;
                }
                if out.iter().any(|(p, _, n)| *p == file && *n == other) {
                    continue;
                }
                let other_chains = owners(host, &file, &file_flow, other, &other_access);
                if same_object(&chains, &other_chains) {
                    out.push((file.clone(), Arc::clone(&file_flow), other));
                }
            }
        }
    }
    out
}
