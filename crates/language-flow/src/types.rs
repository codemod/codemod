//! Declared types, for member lookups the values say nothing about.
//!
//! `this.repo.find` where `repo: Repo` is a field, `box.v.find` where
//! `box: Box<Repo>` and `class Box<T> { v: T }` (or a subclass of
//! `Box<Repo>`), `xs[0].find` where `xs: Repo[]`, `Readonly<Repo>`,
//! `this.getRepo().find` where `getRepo(): Repo` or every return is a
//! `Repo`, `(await load()).find` where `load(): Promise<Repo>`: the type
//! of the receiver comes from what is written, never guessed. A union of
//! two types, `any`, a type parameter with no argument or a type that is
//! not a name or an array has no answer.
//!
//! Only lookups that are unresolved by the values ask here, so answers that
//! come from the values stay as they are.

use crate::facts::{CallFact, FileFlow, Name, TypeDeclKind, TypeRef, TypeTarget};
use crate::query::{
    call_targets_untyped, origins, parent_classes, value_classes, FlowHost, Origin, MAX_CLASS_DEPTH,
};
use crate::walk;
use language_core::{CallEdgeKind, FlowEdgeKind, FlowNodeKind};
use std::cell::RefCell;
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
    /// A promise of the type.
    Promise(Box<Ty>),
    /// The type with only some of its members: `Pick` (`true`) or `Omit`.
    Keys(Box<Ty>, Arc<[Name]>, bool),
}

impl PartialEq for Ty {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Ty::Class(p, _, c, a), Ty::Class(q, _, d, b))
            | (Ty::Interface(p, _, c, a), Ty::Interface(q, _, d, b)) => p == q && c == d && a == b,
            (Ty::Array(a), Ty::Array(b)) | (Ty::Promise(a), Ty::Promise(b)) => a == b,
            (Ty::Keys(a, x, k), Ty::Keys(b, y, l)) => a == b && x == y && k == l,
            _ => false,
        }
    }
}

impl Ty {
    /// The type member `name` is looked up on: through `Pick` and `Omit`
    /// when they keep `name`, None when they leave it out.
    pub(crate) fn for_member(&self, name: &str) -> Option<&Ty> {
        match self {
            Ty::Keys(inner, keys, keep) => {
                let listed = keys.iter().any(|key| &**key == name);
                if listed == *keep {
                    inner.for_member(name)
                } else {
                    None
                }
            }
            other => Some(other),
        }
    }
}

/// What `await` of a value of the type gives.
fn awaited(ty: Ty) -> Ty {
    match ty {
        Ty::Promise(inner) => *inner,
        other => other,
    }
}

/// A call (true) or function (false) node whose result type is being worked out.
type ResultKey = (PathBuf, u32, bool);

thread_local! {
    /// The calls and functions whose result types are being worked out, on
    /// this thread: a call's type can need the call again (`a = b.m()`,
    /// `b = a.n()`, recursive functions).
    /// Each with the depth of its frame ([walk::depth]).
    static RESULTS_IN_PROGRESS: RefCell<Vec<(ResultKey, u32)>> =
        const { RefCell::new(Vec::new()) };
    /// The values whose types [type_of] is working out, on this thread: a
    /// value's type can need the value again (`b = b.inner`, a top-level
    /// `var` whose reads reach all its bindings).
    /// Each with the depth of its frame ([walk::depth]).
    static TYPES_IN_PROGRESS: RefCell<Vec<((PathBuf, u32), u32)>> =
        const { RefCell::new(Vec::new()) };
}

/// Run `f` unless `key` is already being worked out, or too many are.
fn once_on_stack<T>(key: (PathBuf, u32, bool), f: impl FnOnce() -> Option<T>) -> Option<T> {
    let refused = RESULTS_IN_PROGRESS.with(|keys| {
        let keys = keys.borrow();
        if let Some((_, depth)) = keys.iter().find(|(k, _)| *k == key) {
            walk::cut_at(*depth);
            true
        } else if keys.len() >= MAX_TYPE_DEPTH as usize {
            walk::cut();
            true
        } else {
            false
        }
    });
    if refused {
        return None;
    }
    walk::frame(|| {
        RESULTS_IN_PROGRESS.with(|keys| keys.borrow_mut().push((key.clone(), walk::depth())));
        let result = f();
        RESULTS_IN_PROGRESS.with(|keys| keys.borrow_mut().retain(|(k, _)| k != &key));
        result
    })
    .0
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
        walk::cut();
        return None;
    }
    match ty {
        TypeRef::Unknown => None,
        TypeRef::Param(position) => env.get(*position as usize).cloned().flatten(),
        TypeRef::Array(element) => resolve(host, path, flow, element, env, depth + 1)
            .map(|element| Ty::Array(Box::new(element))),
        TypeRef::Promise(inner) => resolve(host, path, flow, inner, env, depth + 1)
            .map(|inner| Ty::Promise(Box::new(inner))),
        TypeRef::Keys { inner, keys, keep } => resolve(host, path, flow, inner, env, depth + 1)
            .map(|inner| Ty::Keys(Box::new(inner), keys.iter().cloned().collect(), *keep)),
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
        walk::cut();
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
        walk::cut();
        return None;
    }
    match owner.for_member(name)? {
        Ty::Array(_) | Ty::Promise(_) | Ty::Keys(..) => None,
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
        walk::cut();
        return None;
    }
    // Inherited: `class RepoBox extends Box<Repo>` gives the parent its
    // type arguments, in terms of this class's own (`A<T> extends B<T>`).
    let parents = parent_classes(host, path, flow, class);
    let parent_args: Vec<Option<Ty>> = match (parents.len(), flow.class_extends_args.get(&class)) {
        (1, Some(written)) => written
            .iter()
            .map(|ty| resolve(host, path, flow, ty, args, depth + 1))
            .collect(),
        _ => Vec::new(),
    };
    let found: Vec<Ty> = parents
        .into_iter()
        .filter_map(|(p, f, c)| class_member_type(host, &p, &f, c, &parent_args, name, depth + 1))
        .collect();
    single(found)
}

/// The declared type of static member `name` of a class (a `static get`
/// or a typed `static` field), else of its parents.
fn static_member_type(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    class: u32,
    name: &str,
    depth: u32,
) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        walk::cut();
        return None;
    }
    let own: Vec<_> = flow
        .class_members
        .get(&class)
        .into_iter()
        .flatten()
        .filter(|member| member.is_static && &*member.name == name)
        .collect();
    if !own.is_empty() {
        let declared: Vec<Ty> = own
            .iter()
            .filter_map(|member| member.ty.as_ref())
            .filter_map(|ty| resolve(host, path, flow, ty, &[], depth + 1))
            .collect();
        return single(declared);
    }
    let found: Vec<Ty> = parent_classes(host, path, flow, class)
        .into_iter()
        .filter_map(|(p, f, c)| static_member_type(host, &p, &f, c, name, depth + 1))
        .collect();
    single(found)
}

/// The class a value is (the class itself, not an instance): `Repo` in
/// `Repo.instance`, local or imported. None unless every origin is that
/// one class.
fn class_object(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Option<(PathBuf, Arc<FileFlow>, u32)> {
    let mut found = Vec::new();
    origins(host, path, flow, node, &mut HashSet::new(), &mut found);
    let mut class: Option<(PathBuf, Arc<FileFlow>, u32)> = None;
    for origin in found {
        let Origin::Node(p, f, n) = origin else {
            return None;
        };
        if f.nodes[n as usize].kind != FlowNodeKind::Class {
            return None;
        }
        match &class {
            Some((q, _, m)) if *q != p || *m != n => return None,
            Some(_) => {}
            None => class = Some((p, f, n)),
        }
    }
    class
}

/// The type of what a call gives: `new C()` is a `C`; a call of
/// workspace functions is what they all return (see [function_result]).
fn call_result(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    depth: u32,
) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        walk::cut();
        return None;
    }
    let call = &flow.calls[*flow.call_by_node.get(&node)? as usize];
    if call.is_jsx {
        return None;
    }
    if call.is_new {
        return match value_classes(host, path, flow, node).as_slice() {
            [(p, f, c)] => Some(Ty::Class(p.clone(), Arc::clone(f), *c, Vec::new())),
            _ => None,
        };
    }
    // Kept for the rest of the walk: a chain of calls on values built by
    // calls asks for each one's result once per way of reaching it.
    walk::kept("call result", path, node, || {
        once_on_stack((path.to_path_buf(), node, true), || {
            call_result_of(host, path, flow, node, call, depth)
        })
    })
}

/// [call_result], worked out.
fn call_result_of(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    call: &CallFact,
    depth: u32,
) -> Option<Ty> {
    {
        let targets = call_targets_untyped(host, path, flow, call);
        if targets.is_empty() {
            // `Repo()` of a class with no constructor of its own (Python).
            if let [(p, f, c)] = value_classes(host, path, flow, node).as_slice() {
                return Some(Ty::Class(p.clone(), Arc::clone(f), *c, Vec::new()));
            }
            // What the host knows the call gives (Python's ORM calls).
            let (p, class) = host.call_result_class(path, flow, node)?;
            let f = host.flow(&p)?;
            return (f.nodes.get(class as usize)?.kind == FlowNodeKind::Class)
                .then_some(Ty::Class(p, f, class, Vec::new()));
        }
        if targets.iter().any(|t| t.2 == CallEdgeKind::Constructor) {
            // `Repo()` where calling a class makes an instance (Python).
            if !targets.iter().all(|t| t.2 == CallEdgeKind::Constructor) {
                return None;
            }
            return match value_classes(host, path, flow, node).as_slice() {
                [(p, f, c)] => Some(Ty::Class(p.clone(), Arc::clone(f), *c, Vec::new())),
                _ => None,
            };
        }
        let mut found = Vec::new();
        for (target_path, function, _) in targets {
            found.push(function_result(host, &target_path, function, depth + 1)?);
        }
        single(found)
    }
}

/// What a function returns: its declared return type, else the one type
/// every `return` gives (a `new C()`, a value of a declared type, the
/// result of another such call). A promise of it for an `async`
/// function. None for a generator, or when one return has no type.
fn function_result(host: &dyn FlowHost, path: &Path, function: u32, depth: u32) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        walk::cut();
        return None;
    }
    let flow = host.flow(path)?;
    let info = flow.function_returns.get(&function);
    if let Some(info) = info {
        if info.generator {
            return None;
        }
        if let Some(declared) = &info.declared {
            let ty = resolve(host, path, &flow, declared, &[], depth + 1)?;
            // Python's `async def f() -> Repo`: the call gives a coroutine
            // of it (TypeScript writes the promise itself).
            return Some(match ty {
                Ty::Promise(_) => ty,
                ty if info.is_async && !matches!(declared, TypeRef::Promise(_)) => {
                    Ty::Promise(Box::new(ty))
                }
                ty => ty,
            });
        }
    }
    let is_async = info.is_some_and(|info| info.is_async);
    let node = flow.functions.get(function as usize)?.node;
    once_on_stack((path.to_path_buf(), node, false), || {
        let returned: Vec<u32> = flow.in_edges[node as usize]
            .iter()
            .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
            .map(|(value, _)| *value)
            .collect();
        let mut found = Vec::new();
        for value in returned {
            let ty = type_of(host, path, &flow, value, depth + 1)?;
            // `return await load()` in an async function is the same promise.
            found.push(if is_async { awaited(ty) } else { ty });
        }
        let ty = single(found)?;
        Some(if is_async {
            Ty::Promise(Box::new(ty))
        } else {
            ty
        })
    })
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
/// `for (const r of xs)`), what a call returns (`this.getRepo()`,
/// `Repo.create()`, `new Repo()`), what `await` of a promise gives,
/// through local aliases. `this` in a class body is an instance of the
/// class. None when there is no one answer.
pub(crate) fn type_of(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    depth: u32,
) -> Option<Ty> {
    if depth > MAX_TYPE_DEPTH {
        walk::cut();
        return None;
    }
    // A value whose type is already being worked out ends the walk there:
    // `depth` alone ends it only MAX_TYPE_DEPTH times round the cycle,
    // where nothing is kept, so the walk branches at every binding each
    // time round (`B = B.B || B; B = B.run()` of a top-level `var`, then
    // calls on `B`: seconds per call).
    let key = (path.to_path_buf(), node);
    let refused =
        TYPES_IN_PROGRESS.with(|keys| match keys.borrow().iter().find(|(k, _)| *k == key) {
            Some((_, at)) => {
                walk::cut_at(*at);
                true
            }
            None => false,
        });
    if refused {
        return None;
    }
    walk::frame(|| {
        TYPES_IN_PROGRESS.with(|keys| keys.borrow_mut().push((key.clone(), walk::depth())));
        let found = type_of_uncut(host, path, flow, node, depth);
        TYPES_IN_PROGRESS.with(|keys| keys.borrow_mut().retain(|(k, _)| *k != key));
        found
    })
    .0
}

/// [type_of], worked out.
fn type_of_uncut(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
    depth: u32,
) -> Option<Ty> {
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
        if n.kind == FlowNodeKind::Call {
            if let Some(ty) = call_result(host, path, flow, current, depth + 1) {
                found.push(ty);
            }
            continue;
        }
        // `await x`: what x's promise resolves to.
        if flow.awaits.contains(&current) {
            for &(source, edge) in &flow.in_edges[current as usize] {
                if edge == FlowEdgeKind::Derive {
                    if let Some(ty) = type_of(host, path, flow, source, depth + 1) {
                        found.push(awaited(ty));
                    }
                }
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
                    } else if n.kind == FlowNodeKind::Member {
                        // `Repo.instance` with `static get instance(): Repo`.
                        if let Some((p, f, class)) = class_object(host, path, flow, source) {
                            if let Some(ty) =
                                static_member_type(host, &p, &f, class, &name, depth + 1)
                            {
                                found.push(ty);
                            }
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
