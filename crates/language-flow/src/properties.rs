//! Property-level flow: a read of `o.p` linked to the places that store
//! `.p` on the same member, across functions and files.
//!
//! Which accesses are "the same member" is [`member_key`]: the receiver
//! must resolve to one declaration, or to one owner when the member is
//! declared nowhere. Anything unknown or ambiguous has no key and gets no
//! edge. See `PROPERTY_FLOW.md` next to this crate's `Cargo.toml`.

use crate::facts::{FileFlow, MemberAccess, Name};
use crate::once::BuildOnce;
use crate::query::{member_key, FlowHost, MemberKey};
use language_core::{FlowEdgeKind, FlowNodeKind};
use rustc_hash::FxHashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A store or read of a member.
pub(crate) struct Site {
    pub path: PathBuf,
    pub flow: Arc<FileFlow>,
    pub node: u32,
}

/// The member access whose whole expression is `node`.
fn access_at(flow: &FileFlow, node: u32) -> Option<&MemberAccess> {
    let range = flow.nodes.get(node as usize)?.range;
    if flow.nodes[node as usize].kind != FlowNodeKind::Member {
        return None;
    }
    flow.member_accesses.iter().find(|a| a.range == range)
}

/// `o.p = v`: the member node a value is stored into.
fn is_store_target(flow: &FileFlow, node: u32) -> bool {
    flow.in_edges[node as usize]
        .iter()
        .any(|(_, edge)| *edge == FlowEdgeKind::Store)
}

/// If the JS builder pinned a local object read to one reaching value, use
/// that evidence in the heap lookup too. A store may be represented by its
/// RHS (literal property) or by the member expression written to.
pub(crate) fn reaches_read(
    read_path: &Path,
    read_flow: &FileFlow,
    read: u32,
    store_path: &Path,
    store_flow: &FileFlow,
    store: u32,
) -> bool {
    let Some(Some(value)) = read_flow.registry_reads.get(&read) else {
        return true;
    };
    read_path == store_path
        && (store == *value
            || store_flow.in_edges[store as usize].contains(&(*value, FlowEdgeKind::Store)))
}

fn access_key(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    access: &MemberAccess,
) -> Option<MemberKey> {
    member_key(host, path, flow, access.receiver, &access.name)
}

/// The key a store site stores under: an `o.p = v` target, a class field
/// with an initializer, an object literal property's value, or a
/// constructor parameter property.
fn site_key(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Option<(MemberKey, Name)> {
    if let Some(access) = access_at(flow, node) {
        if !is_store_target(flow, node) {
            return None;
        }
        return Some((
            access_key(host, path, flow, access)?,
            Arc::clone(&access.name),
        ));
    }
    let range = flow.nodes[node as usize].range;
    let declared = |name: &Name, decl: language_core::ByteRange| {
        Some((
            MemberKey::Declared(path.to_path_buf(), decl),
            Arc::clone(name),
        ))
    };
    // `class C { p = init }`: the field node spans the whole definition.
    for (class, fields) in &flow.class_fields {
        if let Some((name, _)) = fields.iter().find(|(_, field)| *field == node) {
            let decl = flow
                .member_declarations
                .get(class)
                .into_iter()
                .flatten()
                .find(|d| &d.name == name && d.range.is_within(&range));
            if let Some(decl) = decl {
                return declared(name, decl.range);
            }
            // A Python class attribute (`x = 0` in the body) declares
            // nothing: it is the class's undeclared slot, as `self.x` is.
            if !flow.bound_self {
                return None;
            }
            return Some((
                MemberKey::Undeclared {
                    path: path.to_path_buf(),
                    owner: *class,
                    is_static: false,
                    name: Arc::clone(name),
                },
                Arc::clone(name),
            ));
        }
    }
    // `{ p: v }`: the declaration is the key just before the value.
    for (object, members) in &flow.object_members {
        if let Some((name, _)) = members.iter().find(|(_, value)| *value == node) {
            let decl = flow
                .member_declarations
                .get(object)
                .into_iter()
                .flatten()
                .filter(|d| &d.name == name && d.range.end <= range.start)
                .max_by_key(|d| d.range.end)?;
            return declared(name, decl.range);
        }
    }
    // `constructor(private p: T)`: the parameter is declared as a member.
    let n = &flow.nodes[node as usize];
    if n.kind == FlowNodeKind::Parameter && n.binding {
        let decl = flow
            .member_declarations
            .values()
            .flatten()
            .find(|d| d.range == range)?;
        return declared(&decl.name, decl.range);
    }
    None
}

/// The members a value at `node` is stored in: `node` is a store site, or
/// flows into one with a `store` edge.
pub(crate) fn stored_keys(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Vec<(MemberKey, Name)> {
    let mut keys = Vec::new();
    let mut add = |key: Option<(MemberKey, Name)>| {
        if let Some(key) = key {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    };
    add(site_key(host, path, flow, node));
    for &(target, edge) in &flow.out_edges[node as usize] {
        if edge == FlowEdgeKind::Store {
            add(site_key(host, path, flow, target));
        }
    }
    keys
}

/// The member a read `o.p` at `node` reads, when it is certain.
pub(crate) fn read_key(
    host: &dyn FlowHost,
    path: &Path,
    flow: &Arc<FileFlow>,
    node: u32,
) -> Option<(MemberKey, Name)> {
    let access = access_at(flow, node)?;
    if is_store_target(flow, node) {
        return None;
    }
    Some((
        access_key(host, path, flow, access)?,
        Arc::clone(&access.name),
    ))
}

/// Which files read or write each property name, among the workspace's own
/// files (installed dependencies are left out).
#[derive(Default)]
struct PropertyIndex(FxHashMap<Name, Vec<PathBuf>>);

impl PropertyIndex {
    fn add(&mut self, path: &Path, flow: &FileFlow) {
        for access in &flow.member_accesses {
            let files = self.0.entry(Arc::clone(&access.name)).or_default();
            if files.last().map(PathBuf::as_path) != Some(path) {
                files.push(path.to_path_buf());
            }
        }
    }

    fn build(host: &dyn FlowHost) -> Self {
        let mut files: Vec<PathBuf> = host
            .workspace_files()
            .into_iter()
            .filter(|file| !host.is_installed_file(file))
            .collect();
        files.sort_unstable();
        let mut index = Self::default();
        for file in files {
            if let Some(flow) = host.flow(&file) {
                index.add(&file, &flow);
            }
        }
        index
    }
}

/// The workspace's property index, built on the first property-flow
/// question and kept until new content arrives for some file.
#[derive(Default)]
pub struct PropertyIndexSlot(BuildOnce<PropertyIndex>);

impl PropertyIndexSlot {
    pub fn clear(&self) {
        self.0.clear();
    }
}

/// The files to look for accesses to `name` in: the queried file alone in
/// file scope, else the workspace's own files that mention the name, and
/// the queried file.
fn files(host: &dyn FlowHost, path: &Path, name: &str) -> Vec<PathBuf> {
    if host.single_file() {
        return vec![path.to_path_buf()];
    }
    let shared = host.property_index().map(|slot| {
        slot.0
            .get_or_build(|| crate::query::receiver::lexical(|| PropertyIndex::build(host)))
    });
    let local;
    let index = match shared.as_deref() {
        Some(index) => index,
        None => {
            local = PropertyIndex::build(host);
            &local
        }
    };
    let mut files = index.0.get(name).cloned().unwrap_or_default();
    if !files.iter().any(|file| file == path) {
        files.push(path.to_path_buf());
    }
    files
}

/// Every access to `name` in scope with this key: (site, is a store).
fn accesses(host: &dyn FlowHost, path: &Path, key: &MemberKey, name: &str) -> Vec<(Site, bool)> {
    let mut found = Vec::new();
    for file in files(host, path, name) {
        let Some(flow) = host.flow(&file) else {
            continue;
        };
        for access in flow.member_accesses.iter().filter(|a| &*a.name == name) {
            let Some(node) = flow.exact(access.range) else {
                continue;
            };
            if flow.nodes[node as usize].kind != FlowNodeKind::Member {
                continue;
            }
            if access_key(host, &file, &flow, access).as_ref() != Some(key) {
                continue;
            }
            let store = is_store_target(&flow, node);
            found.push((
                Site {
                    path: file.clone(),
                    flow: Arc::clone(&flow),
                    node,
                },
                store,
            ));
        }
    }
    found
}

/// The reads of a member.
pub(crate) fn reads_of(host: &dyn FlowHost, path: &Path, key: &MemberKey, name: &str) -> Vec<Site> {
    accesses(host, path, key, name)
        .into_iter()
        .filter(|(_, store)| !store)
        .map(|(site, _)| site)
        .collect()
}

/// The places a member is stored: `o.p = v` targets, and for a declared
/// member, its initializer (field, object literal value, parameter
/// property).
pub(crate) fn stores_of(
    host: &dyn FlowHost,
    path: &Path,
    key: &MemberKey,
    name: &str,
) -> Vec<Site> {
    let mut found: Vec<Site> = accesses(host, path, key, name)
        .into_iter()
        .filter(|(_, store)| *store)
        .map(|(site, _)| site)
        .collect();
    let (decl_path, decl) = match key {
        MemberKey::Declared(decl_path, decl) => (decl_path, decl),
        MemberKey::Undeclared {
            path: owner_path,
            owner,
            ..
        } => {
            // Python class attributes: `x = 0` in the class body.
            if host.single_file() && owner_path != path {
                return found;
            }
            let Some(flow) = host.flow(owner_path) else {
                return found;
            };
            if !flow.bound_self {
                return found;
            }
            for (field_name, field) in flow.class_fields.get(owner).into_iter().flatten() {
                if &**field_name == name
                    && access_at(&flow, *field).is_none()
                    && is_store_target(&flow, *field)
                {
                    found.push(Site {
                        path: owner_path.clone(),
                        flow: Arc::clone(&flow),
                        node: *field,
                    });
                }
            }
            return found;
        }
    };
    if host.single_file() && decl_path != path {
        return found;
    }
    let Some(flow) = host.flow(decl_path) else {
        return found;
    };
    let mut push = |node: u32| {
        found.push(Site {
            path: decl_path.clone(),
            flow: Arc::clone(&flow),
            node,
        })
    };
    let owner = flow
        .member_declarations
        .iter()
        .find(|(_, decls)| decls.iter().any(|d| d.range == *decl))
        .map(|(owner, _)| *owner);
    if let Some(owner) = owner {
        for (field_name, field) in flow.class_fields.get(&owner).into_iter().flatten() {
            let range = flow.nodes[*field as usize].range;
            if &**field_name == name && decl.is_within(&range) && is_store_target(&flow, *field) {
                push(*field);
            }
        }
        let value = flow
            .object_members
            .get(&owner)
            .into_iter()
            .flatten()
            .filter(|(member, value)| {
                &**member == name && flow.nodes[*value as usize].range.start >= decl.end
            })
            .min_by_key(|(_, value)| flow.nodes[*value as usize].range.start);
        if let Some((_, value)) = value {
            push(*value);
        }
    }
    if let Some(node) = flow.exact(*decl) {
        let n = &flow.nodes[node as usize];
        if n.kind == FlowNodeKind::Parameter && n.binding {
            push(node);
        }
    }
    found
}
