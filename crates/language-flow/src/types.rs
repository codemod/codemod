//! Declared types, for member lookups the values say nothing about.
//!
//! `this.repo.find` where `repo: Repo` is a field, `box.v.find` where
//! `box: Box<Repo>` and `class Box<T> { v: T }`, `xs[0].find` where
//! `xs: Repo[]`: the type of the receiver comes from what is written, never
//! guessed. A union of two types, `any`, a type parameter with no argument
//! or a type that is not a name or an array has no answer.
//!
//! Only lookups that are unresolved by the values ask here, so answers that
//! come from the values stay as they are.

use crate::facts::{FileFlow, TypeDeclKind, TypeRef, TypeTarget};
use crate::query::{origins, parent_classes, value_classes, FlowHost, Origin, MAX_CLASS_DEPTH};
use language_core::{FlowEdgeKind, FlowNodeKind};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Type references, members and aliases are followed at most this deep.
const MAX_TYPE_DEPTH: u32 = 8;

/// A resolved type.
#[derive(Clone, Debug)]
pub(crate) enum Ty {
    /// An instance of a class (its node), with its type arguments.
    Class(PathBuf, Arc<FileFlow>, u32, Vec<Option<Ty>>),
    /// An interface (index into [FileFlow::type_decls]), with its type
    /// arguments.
    Interface(PathBuf, Arc<FileFlow>, u32, Vec<Option<Ty>>),
    /// An array of the type.
    Array(Box<Ty>),
}

impl PartialEq for Ty {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Ty::Class(p, _, c, a), Ty::Class(q, _, d, b))
            | (Ty::Interface(p, _, c, a), Ty::Interface(q, _, d, b)) => p == q && c == d && a == b,
            (Ty::Array(a), Ty::Array(b)) => a == b,
            _ => false,
        }
    }
}

/// Where a named type is declared.
enum Home {
    Class(PathBuf, Arc<FileFlow>, u32),
    Decl(PathBuf, Arc<FileFlow>, u32),
}

/// The one type in `found`, or None when there are none or they differ.
fn single(found: Vec<Ty>) -> Option<Ty> {
    let mut found = found.into_iter();
    let first = found.next()?;
    found.all(|other| other == first).then_some(first)
}

/// What a type written in `path` means, with `env` for the type
/// parameters of the declaration it is written in.
pub(crate) fn resolve(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    ty: &TypeRef,
    env: &[Option<Ty>],
    depth: u32,
) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        return None;
    }
    match ty {
        TypeRef::Unknown => None,
        TypeRef::Param(position) => env.get(*position as usize).cloned().flatten(),
        TypeRef::Array(element) => resolve(host, path, flow, element, env, depth + 1)
            .map(|element| Ty::Array(Box::new(element))),
        TypeRef::Named { target, args } => {
            let args: Vec<Option<Ty>> = args
                .iter()
                .map(|arg| resolve(host, path, flow, arg, env, depth + 1))
                .collect();
            let home = match target {
                TypeTarget::Decl(decl) => Home::Decl(path.to_path_buf(), Arc::clone(flow), *decl),
                TypeTarget::Binding(binding) => locate(host, path, flow, *binding, depth + 1)?,
            };
            match home {
                Home::Class(path, flow, class) => Some(Ty::Class(path, flow, class, args)),
                Home::Decl(path, flow, decl) => match &flow.type_decls[decl as usize].kind {
                    TypeDeclKind::Interface { .. } => Some(Ty::Interface(path, flow, decl, args)),
                    TypeDeclKind::Alias(aliased) => {
                        let aliased = aliased.clone();
                        resolve(host, &path, &flow, &aliased, &args, depth + 1)
                    }
                },
            }
        }
    }
}

/// The class or interface/alias a binding in a type names: the class it
/// holds, or what an import names in its module.
fn locate(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    binding: u32,
    depth: u32,
) -> Option<Home> {
    if depth > MAX_TYPE_DEPTH {
        return None;
    }
    if let Some(import) = flow.imports.get(&binding) {
        if import.namespace {
            return None;
        }
        let (target, range) = host.resolve_import(path, &import.module, &import.name)?;
        let target_flow = host.flow(&target)?;
        if let Some(decl) = target_flow
            .type_decls
            .iter()
            .position(|decl| decl.range == range)
        {
            return Some(Home::Decl(target, target_flow, decl as u32));
        }
        let node = target_flow.exact(range)?;
        return locate(host, &target, &target_flow, node, depth + 1);
    }
    let mut found = Vec::new();
    origins(host, path, flow, binding, &mut HashSet::new(), &mut found);
    let mut classes = found.into_iter().filter_map(|origin| match origin {
        Origin::Node(path, flow, node) if flow.nodes[node as usize].kind == FlowNodeKind::Class => {
            Some((path, flow, node))
        }
        _ => None,
    });
    let (path, flow, class) = classes.next()?;
    if classes.any(|(p, _, c)| p != path || c != class) {
        return None;
    }
    Some(Home::Class(path, flow, class))
}

/// The type of member `name` (or `#name`) of a value of type `owner`.
pub(crate) fn member_type(host: &dyn FlowHost, owner: &Ty, name: &str, depth: u32) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        return None;
    }
    match owner {
        Ty::Array(_) => None,
        Ty::Class(path, flow, class, args) => {
            class_member_type(host, path, flow, *class, args, name, depth).or_else(|| {
                let private = format!("#{name}");
                class_member_type(host, path, flow, *class, args, &private, depth)
            })
        }
        Ty::Interface(path, flow, decl, args) => {
            interface_member_type(host, path, flow, *decl, args, name, depth)
        }
    }
}

fn class_member_type(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class: u32,
    args: &[Option<Ty>],
    name: &str,
    depth: u32,
) -> Option<Ty> {
    let own: Vec<_> = flow
        .class_members
        .get(&class)
        .into_iter()
        .flatten()
        .filter(|member| &*member.name == name)
        .collect();
    if !own.is_empty() {
        let declared: Vec<Ty> = own
            .iter()
            .filter_map(|member| member.ty.as_ref())
            .filter_map(|ty| resolve(host, path, flow, ty, args, depth + 1))
            .collect();
        if !declared.is_empty() {
            return single(declared);
        }
        // `repo = new Repo()`: what the field's initializer makes.
        if own.iter().any(|member| member.ty.is_some()) {
            return None;
        }
        let mut found = Vec::new();
        for (field, node) in flow.class_fields.get(&class).into_iter().flatten() {
            if &**field != name {
                continue;
            }
            for &(value, edge) in &flow.in_edges[*node as usize] {
                if edge == FlowEdgeKind::Store {
                    for (p, f, c) in value_classes(host, path, flow, value) {
                        found.push(Ty::Class(p, f, c, Vec::new()));
                    }
                }
            }
        }
        return single(found);
    }
    if depth >= MAX_CLASS_DEPTH.min(MAX_TYPE_DEPTH) {
        return None;
    }
    // Inherited: the parent's type parameters are not known from here.
    let found: Vec<Ty> = parent_classes(host, path, flow, class)
        .into_iter()
        .filter_map(|(p, f, c)| class_member_type(host, &p, &f, c, &[], name, depth + 1))
        .collect();
    single(found)
}

fn interface_member_type(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    decl: u32,
    args: &[Option<Ty>],
    name: &str,
    depth: u32,
) -> Option<Ty> {
    let TypeDeclKind::Interface { members, extends } = &flow.type_decls[decl as usize].kind else {
        return None;
    };
    let own: Vec<_> = members
        .iter()
        .filter(|member| &*member.name == name)
        .collect();
    if !own.is_empty() {
        let declared: Vec<Ty> = own
            .iter()
            .filter_map(|member| member.ty.as_ref())
            .filter_map(|ty| resolve(host, path, flow, ty, args, depth + 1))
            .collect();
        return single(declared);
    }
    let found: Vec<Ty> = extends
        .iter()
        .filter_map(|parent| resolve(host, path, flow, parent, args, depth + 1))
        .filter_map(|parent| member_type(host, &parent, name, depth + 1))
        .collect();
    single(found)
}

/// The declared type of the value at `node`: a binding's annotation, the
/// declared type of a member of a typed receiver (`this.repo`,
/// `svc.client`, `box.v`), an element of a typed array (`xs[0]`,
/// `for (const r of xs)`), through local aliases. `this` in a class body is
/// an instance of the class. None when there is no one answer.
pub(crate) fn type_of(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    depth: u32,
) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        return None;
    }
    let mut found: Vec<Ty> = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = vec![node];
    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        let n = &flow.nodes[current as usize];
        if n.kind == FlowNodeKind::This {
            if let Some(&class) = flow.this_class.get(&current) {
                found.push(Ty::Class(
                    path.to_path_buf(),
                    Arc::clone(flow),
                    class,
                    Vec::new(),
                ));
            }
            continue;
        }
        // A declared type is what the binding holds, whatever is assigned.
        if let Some(ty) = flow.binding_types.get(&current) {
            if let Some(ty) = resolve(host, path, flow, ty, &[], depth + 1) {
                found.push(ty);
            }
            continue;
        }
        for &(source, edge) in &flow.in_edges[current as usize] {
            match edge {
                FlowEdgeKind::Read | FlowEdgeKind::Assign | FlowEdgeKind::Alias => {
                    stack.push(source);
                }
                // `recv.name`, `const { name } = recv`.
                FlowEdgeKind::Property => {
                    let name = match n.kind {
                        FlowNodeKind::Member => n.name.as_deref().map(str::to_string),
                        _ if n.binding => flow.property_keys.get(&(source, current)).cloned(),
                        _ => None,
                    };
                    let Some(name) = name else { continue };
                    if let Some(owner) = type_of(host, path, flow, source, depth + 1) {
                        if let Some(ty) = member_type(host, &owner, &name, depth + 1) {
                            found.push(ty);
                        }
                    }
                }
                // `xs[0]`, `for (const r of xs)`, `xs.forEach((r) => …)`.
                FlowEdgeKind::Element => {
                    if let Some(Ty::Array(element)) = type_of(host, path, flow, source, depth + 1) {
                        found.push(*element);
                    }
                }
                _ => {}
            }
        }
    }
    single(found)
}

/// The classes in the workspace whose `implements` clause names the
/// interface `decl` of `path`.
pub(crate) fn implementers(
    host: &dyn FlowHost,
    path: &Path,
    decl: u32,
) -> Vec<(PathBuf, Arc<FileFlow>, u32)> {
    let Some(flow) = host.flow(path) else {
        return Vec::new();
    };
    let name = Arc::clone(&flow.type_decls[decl as usize].name);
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
    for file in files {
        if !host
            .content(&file)
            .is_some_and(|content| content.contains("implements") && content.contains(&*name))
        {
            continue;
        }
        let Some(file_flow) = host.flow(&file) else {
            continue;
        };
        for (class, implemented) in &file_flow.class_implements {
            let names_it = implemented.iter().any(|ty| {
                matches!(
                    resolve(host, &file, &file_flow, ty, &[], 0),
                    Some(Ty::Interface(p, _, d, _)) if p == path && d == decl
                )
            });
            if names_it {
                found.push((file.clone(), Arc::clone(&file_flow), *class));
            }
        }
    }
    found
}
