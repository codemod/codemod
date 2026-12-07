//! Ordered property copies and positional tuple projections. These queries
//! require one known local shape; they don't guess what an opaque spread
//! could overwrite.

use crate::facts::{CalleeFact, FileFlow, ObjectPart};
use language_core::{FlowEdgeKind, FlowNodeKind, MutationKind};

pub(crate) const MAX_DEPTH: u8 = 20;

/// Follow a single initialization, not a join of possible values. Shared
/// with the argument index for proving the identity of a caller's object.
pub(crate) fn local_value(flow: &FileFlow, node: u32, depth: u8) -> Option<u32> {
    if depth == 0 || flow.rebound_bindings.contains(&node) {
        return None;
    }
    let mut sources = flow.in_edges[node as usize].iter().filter(|(_, via)| {
        matches!(
            via,
            FlowEdgeKind::Read | FlowEdgeKind::Assign | FlowEdgeKind::Alias
        )
    });
    match sources.next() {
        None => Some(node),
        Some((source, _)) if sources.next().is_none() => local_value(flow, *source, depth - 1),
        _ => None,
    }
}

pub(crate) fn local_object(flow: &FileFlow, node: u32) -> Option<u32> {
    let value = local_value(flow, node, MAX_DEPTH)?;
    (flow.nodes[value as usize].kind == FlowNodeKind::Object).then_some(value)
}

enum Slot {
    Present(u32),
    Absent,
    Unknown,
}

fn slot(flow: &FileFlow, node: u32, key: &str, awaited: bool, depth: u8) -> Slot {
    if key == "__proto__" || depth == 0 {
        return Slot::Unknown;
    }
    let Some(node) = local_value(flow, node, depth) else {
        return Slot::Unknown;
    };
    if flow.unstable_shapes.contains(&node) {
        return Slot::Unknown;
    }
    if let Some(parts) = flow.object_copies.get(&node) {
        for part in parts.iter().rev() {
            let found = match part {
                ObjectPart::Member(name, value) if &**name == key => Slot::Present(*value),
                ObjectPart::Member(..) => Slot::Absent,
                ObjectPart::Spread(source) => slot(flow, *source, key, false, depth - 1),
                ObjectPart::Arguments(tuple) => arguments_slot(flow, *tuple, key, depth - 1),
                ObjectPart::Unknown => Slot::Unknown,
            };
            if !matches!(found, Slot::Absent) {
                return found;
            }
        }
        return Slot::Absent;
    }
    match flow.nodes[node as usize].kind {
        FlowNodeKind::Object if !flow.open_objects.contains(&node) => {
            let Some(value) = crate::query::object_entry(flow, node, key) else {
                return Slot::Absent;
            };
            if flow
                .fn_by_node
                .get(&value)
                .is_some_and(|f| flow.functions[*f as usize].accessor.is_some())
            {
                return Slot::Unknown;
            }
            Slot::Present(value)
        }
        FlowNodeKind::Call => {
            // A direct, unbound local factory with an unconditional return.
            let Some((returned, asynchronous)) = local_return(flow, node) else {
                return Slot::Unknown;
            };
            if asynchronous && !awaited {
                return Slot::Unknown;
            }
            slot(flow, returned, key, awaited, depth - 1)
        }
        _ => {
            // The value can be the destination of a positional destructure
            // (including a tuple produced by an awaited Promise.all).
            match tuple_projection(flow, node) {
                Some((tuple, value)) => slot(
                    flow,
                    value,
                    key,
                    flow.nodes[tuple as usize].kind == FlowNodeKind::Expression,
                    depth - 1,
                ),
                None => Slot::Unknown,
            }
        }
    }
}

fn arguments_slot(flow: &FileFlow, tuple: u32, key: &str, depth: u8) -> Slot {
    let Some(tuple) = local_value(flow, tuple, depth) else {
        return Slot::Unknown;
    };
    if flow.nodes[tuple as usize].kind != FlowNodeKind::Expression
        || flow.unstable_shapes.contains(&tuple)
    {
        return Slot::Unknown;
    }
    let Some(elements) = flow.array_elements.get(&tuple) else {
        return Slot::Unknown;
    };
    for element in elements.iter().rev() {
        let Some(value) = element else {
            return Slot::Unknown;
        };
        let found = slot(flow, *value, key, true, depth - 1);
        if !matches!(found, Slot::Absent) {
            return found;
        }
    }
    Slot::Absent
}

fn local_return(flow: &FileFlow, node: u32) -> Option<(u32, bool)> {
    let call = &flow.calls[*flow.call_by_node.get(&node)? as usize];
    let CalleeFact::Node(callee) = call.callee else {
        return None;
    };
    if call.is_new || !call.arg_names.is_empty() {
        return None;
    }
    let callee = local_value(flow, callee, MAX_DEPTH)?;
    flow.simple_returns.get(&callee).copied()
}

fn tuple_projection(flow: &FileFlow, node: u32) -> Option<(u32, u32)> {
    let mut edges = flow.in_edges[node as usize]
        .iter()
        .filter(|(_, edge)| *edge == FlowEdgeKind::Element);
    let &(tuple, _) = edges.next()?;
    if edges.next().is_some() {
        return None;
    }
    let position = flow
        .element_index
        .get(&(tuple, node))
        .copied()
        .or_else(|| {
            flow.nodes[node as usize]
                .name
                .as_deref()?
                .parse::<u32>()
                .ok()
        })?;
    let tuple = local_value(flow, tuple, MAX_DEPTH)?;
    flow.array_elements
        .get(&tuple)?
        .get(position as usize)?
        .map(|value| (tuple, value))
}

pub(crate) fn copied_member(flow: &FileFlow, node: u32, key: &str) -> Option<u32> {
    match slot(flow, node, key, false, MAX_DEPTH) {
        Slot::Present(value) => Some(value),
        Slot::Absent | Slot::Unknown => None,
    }
}

/// Index projections once per facts snapshot, so a forward lookup need not
/// search the file for uses of each copied value.
pub fn index(flow: &mut FileFlow) {
    let has_copies = !flow.object_copies.is_empty();
    let has_awaited_tuple = flow
        .array_elements
        .keys()
        .any(|&node| flow.nodes[node as usize].kind == FlowNodeKind::Expression);
    if !has_copies && !has_awaited_tuple {
        return;
    }
    if has_copies {
        let mut copy_calls = std::collections::HashSet::new();
        for node in flow.object_copies.keys() {
            if flow.nodes[*node as usize].kind == FlowNodeKind::Call {
                copy_calls.insert(flow.nodes[*node as usize].range);
            }
        }
        for mutation in &flow.mutations {
            let uncertain = match mutation.kind {
                MutationKind::PropertyWrite | MutationKind::Update | MutationKind::Delete => true,
                MutationKind::Escape => !copy_calls.contains(&mutation.range),
                // A borrowed tuple can be reordered or extended by a method
                // call, even when its binding isn't reassigned.
                MutationKind::MethodCall => has_awaited_tuple,
                _ => false,
            };
            if !uncertain {
                continue;
            }
            let Some(value) = local_value(flow, mutation.binding, MAX_DEPTH) else {
                continue;
            };
            if mutation.kind != MutationKind::MethodCall
                || (flow.nodes[value as usize].kind == FlowNodeKind::Expression
                    && flow.array_elements.contains_key(&value))
            {
                flow.unstable_shapes.insert(value);
            }
        }
    }
    for (node, fact) in flow.nodes.iter().enumerate() {
        let node = node as u32;
        if flow.in_edges[node as usize]
            .iter()
            .any(|(_, via)| *via == FlowEdgeKind::Store)
        {
            continue;
        }
        let copy = || {
            if !has_copies {
                return None;
            }
            let mut inputs = flow.in_edges[node as usize]
                .iter()
                .filter(|(_, via)| *via == FlowEdgeKind::Property);
            let &(source, _) = inputs.next()?;
            if inputs.next().is_some() {
                return None;
            }
            let key = if fact.kind == FlowNodeKind::Member {
                fact.name.as_deref()?
            } else {
                flow.property_keys.get(&(source, node))?.as_str()
            };
            let object = local_value(flow, source, MAX_DEPTH)?;
            flow.object_copies.get(&object)?;
            copied_member(flow, object, key)
        };
        let tuple = || {
            if !has_awaited_tuple {
                return None;
            }
            let (tuple, value) = tuple_projection(flow, node)?;
            (flow.nodes[tuple as usize].kind == FlowNodeKind::Expression).then_some(value)
        };
        if let Some(value) = copy().or_else(tuple) {
            flow.aggregate_sources.insert(node, value);
            flow.aggregate_reads.entry(value).or_default().push(node);
        }
    }
}
