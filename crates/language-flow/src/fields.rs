//! Field store/load across functions: a read of `s.field` linked to the
//! places that store the same field, and a stored value linked to those
//! reads.
//!
//! The language builder records the accesses ([`crate::facts::FieldAccess`])
//! and pins each one to the field's declaration ([`crate::facts::FieldKey`]).
//! Two accesses link only when both keys are equal. Unresolved fields, and
//! fields defined outside the workspace, are not recorded, so they get no
//! edge. Same name on two structs is two keys.
//!
//! The hops sit with the cross-call lookups (`calls` / `returns`), not with
//! `sources` / `uses`, which stay in one function. They have no `crossing`:
//! the heap is not a call, so a crawl that went into a callee can still
//! follow them. File scope scans only the queried file.
//!
//! Not recorded: a destructure (`let S { field } = s`), an index (`s[0]`),
//! a spread (`S { ..other }`). A read inside a closure is still a read, so
//! a closure that captures a field falls out of the same hop.

use crate::facts::{FieldKey, FileFlow};
use crate::once::BuildOnce;
use crate::query::FlowHost;
use language_core::FlowEdgeKind;
use rustc_hash::FxHashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub(crate) struct Site {
    pub path: PathBuf,
    pub flow: Arc<FileFlow>,
    pub node: u32,
}

#[derive(Default)]
struct FieldSites {
    reads: Vec<(Arc<Path>, u32)>,
    stores: Vec<(Arc<Path>, u32)>,
}

#[derive(Default)]
struct FieldIndex(FxHashMap<FieldKey, FieldSites>);

impl FieldIndex {
    fn add(&mut self, path: &Path, flow: &FileFlow) {
        if flow.field_accesses.is_empty() {
            return;
        }
        let path: Arc<Path> = Arc::from(path);
        for (&node, accesses) in &flow.field_accesses {
            for access in accesses {
                let sites = self.0.entry(access.key.clone()).or_default();
                let sites = if access.store {
                    &mut sites.stores
                } else {
                    &mut sites.reads
                };
                sites.push((Arc::clone(&path), node));
            }
        }
    }

    fn build(host: &dyn FlowHost) -> Self {
        let mut files: Vec<_> = host
            .workspace_files()
            .into_iter()
            .map(|file| host.canonical(&file))
            .collect();
        files.sort_unstable();
        files.dedup();
        let mut index = Self::default();
        for path in files {
            if let Some(flow) = host.flow(&path) {
                index.add(&path, &flow);
            }
        }
        index
    }
}

/// The workspace's field sites, built only when a query reaches a field.
#[derive(Default)]
pub struct FieldIndexSlot(BuildOnce<FieldIndex>);

impl FieldIndexSlot {
    pub fn clear(&self) {
        self.0.clear();
    }
}

fn keys(flow: &FileFlow, node: u32, backward: bool) -> Vec<&FieldKey> {
    let mut keys = Vec::new();
    let mut add = |node| {
        for access in flow.field_accesses.get(&node).into_iter().flatten() {
            if access.store != backward && !keys.contains(&&access.key) {
                keys.push(&access.key);
            }
        }
    };
    add(node);
    // Forward also starts at the value written into `s.field`.
    if !backward {
        for &(target, edge) in &flow.out_edges[node as usize] {
            if matches!(edge, FlowEdgeKind::Assign | FlowEdgeKind::Store) {
                add(target);
            }
        }
    }
    keys
}

/// The other sites of the fields `node` reads or stores.
///
/// Forward (`calls`): each read of a field this node stores. Backward
/// (`returns`): each store of the field this node reads.
pub(crate) fn sites(
    host: &dyn FlowHost,
    path: &Path,
    flow: &FileFlow,
    node: u32,
    backward: bool,
) -> Vec<Site> {
    if flow.field_accesses.is_empty() {
        return Vec::new();
    }
    let wanted = keys(flow, node, backward);
    if wanted.is_empty() {
        return Vec::new();
    }
    let workspace = (!host.single_file())
        .then(|| host.field_index())
        .flatten()
        .map(|slot| {
            slot.0
                .get_or_build(|| crate::query::receiver::lexical(|| FieldIndex::build(host)))
        });
    let local;
    let index = if let Some(workspace) = workspace.as_deref() {
        workspace
    } else {
        local = {
            let mut index = FieldIndex::default();
            index.add(path, flow);
            index
        };
        &local
    };
    let mut found: Vec<_> = wanted
        .into_iter()
        .filter_map(|key| index.0.get(key))
        .flat_map(|sites| {
            if backward {
                &sites.stores
            } else {
                &sites.reads
            }
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    found
        .into_iter()
        .filter_map(|(file, other)| {
            if file.as_ref() == path && *other == node {
                return None;
            }
            Some(Site {
                flow: host.flow(file)?,
                path: file.to_path_buf(),
                node: *other,
            })
        })
        .collect()
}
