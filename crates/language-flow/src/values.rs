//! `throughCalls: "values"`: which calls pass a value on to their result,
//! and which method calls add a value to a container.
//!
//! A walk in this mode goes through a call only when the call's result is
//! the value, a piece of it, or a copy of it in another form: string
//! methods and formatting, `str()` / `String()`, container builders, and
//! workspace functions whose summary says the parameter comes back out. A
//! constructor (`new X(…)`, a class called) or a call nothing is known about
//! (`Order.objects.create(…)`) stops it, so what such a call builds is not
//! taken for the value.

use crate::facts::{CallFact, CalleeFact, FileFlow};
use crate::summary::Summaries;
use language_core::{
    CallEdgeKind, FlowEdgeKind, FlowNodeKind, MutationConfidence, MutationKind, ThroughCalls,
};
use std::path::Path;
use std::sync::Arc;

/// Methods whose result is computed from their receiver and arguments:
/// strings (Python and JavaScript), and arrays that come back as arrays.
const VALUE_METHODS: &[&str] = &[
    // Python str / bytes
    "lower",
    "upper",
    "casefold",
    "strip",
    "lstrip",
    "rstrip",
    "replace",
    "format",
    "format_map",
    "join",
    "split",
    "rsplit",
    "splitlines",
    "partition",
    "rpartition",
    "encode",
    "decode",
    "title",
    "capitalize",
    "swapcase",
    "removeprefix",
    "removesuffix",
    "zfill",
    "ljust",
    "rjust",
    "center",
    "expandtabs",
    "translate",
    // JavaScript String
    "toLowerCase",
    "toUpperCase",
    "toLocaleLowerCase",
    "toLocaleUpperCase",
    "trim",
    "trimStart",
    "trimEnd",
    "trimLeft",
    "trimRight",
    "padStart",
    "padEnd",
    "normalize",
    "replaceAll",
    "substring",
    "substr",
    "charAt",
    "repeat",
    "toString",
    "valueOf",
    // JavaScript Array (and String) pieces and copies
    "slice",
    "concat",
    "at",
    "flat",
    "filter",
    "find",
    "findLast",
    "toSorted",
    "toReversed",
];

/// Methods that read a value out of a container: the result comes from the
/// receiver (and `get`'s default, its second argument), not from the key.
/// Not followed on a module (`requests.get(url)`) or with keyword
/// arguments (`Model.objects.get(pk=x)`, a query, not a lookup).
const ACCESSOR_METHODS: &[&str] = &["get", "pop", "copy", "items", "values", "entries"];

/// Builtin functions whose result is the argument in another form.
const VALUE_FUNCTIONS: &[&str] = &[
    // Python
    "str",
    "repr",
    "ascii",
    "bytes",
    "format",
    "list",
    "dict",
    "tuple",
    "set",
    "frozenset",
    "sorted",
    "reversed",
    "enumerate",
    "zip",
    // JavaScript
    "String",
    "structuredClone",
    "encodeURIComponent",
    "encodeURI",
    "decodeURIComponent",
    "decodeURI",
];

/// `object.property(…)` builtins whose result is the argument in another
/// form, by (object, property).
const VALUE_STATICS: &[(&str, &str)] = &[
    ("Array", "from"),
    ("Array", "of"),
    ("Object", "assign"),
    ("Object", "fromEntries"),
    ("Object", "entries"),
    ("Object", "values"),
    ("JSON", "stringify"),
    ("JSON", "parse"),
    ("json", "dumps"),
    ("json", "loads"),
    ("copy", "copy"),
    ("copy", "deepcopy"),
];

/// Methods that add their arguments to the receiver, and the first argument
/// position that is a value (before it: a key or an index).
const ADDING_METHODS: &[(&str, usize)] = &[
    // Python
    ("append", 0),
    ("extend", 0),
    ("insert", 1),
    ("add", 0),
    ("update", 0),
    ("setdefault", 1),
    ("appendleft", 0),
    ("extendleft", 0),
    // JavaScript
    ("push", 0),
    ("unshift", 0),
    ("set", 1),
    ("splice", 2),
];

/// Whether the value at argument `position` of `call` (None: its receiver)
/// comes out in the call's result, for `throughCalls: "values"`.
pub(crate) fn passes_value(
    summaries: &mut Summaries,
    path: &Path,
    flow: &Arc<FileFlow>,
    call: &CallFact,
    position: Option<usize>,
) -> bool {
    if call.is_new || call.is_jsx {
        return false;
    }
    // A workspace function: what its summary says (a wrapper returns what
    // it is given), unless it is a class being built.
    let targets = summaries.targets(path, flow, call);
    if !targets.is_empty() {
        if targets.iter().any(|t| t.via == CallEdgeKind::Constructor) {
            return false;
        }
        return summaries.through_call(path, flow, call, position).returns;
    }
    let keywords = call.arg_names.iter().any(|name| {
        name.as_deref()
            .is_some_and(|n| !matches!(n, "*" | "**" | "..."))
    });
    match &call.callee {
        CalleeFact::Node(callee) => {
            let node = &flow.nodes[*callee as usize];
            node.kind == FlowNodeKind::Global
                && node
                    .name
                    .as_deref()
                    .is_some_and(|name| VALUE_FUNCTIONS.contains(&name))
        }
        CalleeFact::Member { object, property } => {
            let property = &**property;
            if VALUE_METHODS.contains(&property) {
                return true;
            }
            let object_node = &flow.nodes[*object as usize];
            if let Some(object_name) = object_node.name.as_deref() {
                let module = matches!(
                    object_node.kind,
                    FlowNodeKind::Global | FlowNodeKind::Import
                ) || flow.in_edges[*object as usize].iter().any(|(from, edge)| {
                    *edge == FlowEdgeKind::Read
                        && flow.nodes[*from as usize].kind == FlowNodeKind::Import
                });
                if module {
                    return position.is_some() && VALUE_STATICS.contains(&(object_name, property));
                }
            }
            if ACCESSOR_METHODS.contains(&property) && !keywords {
                return match position {
                    None => true,
                    Some(at) => property == "get" && at >= 1,
                };
            }
            false
        }
    }
}

/// The variable a method call adds the value at argument `position` to:
/// `items` for `items.append(x)`, `arr.push(x)`, `map.set(k, x)`. Only a
/// variable the method is called on directly.
pub(crate) fn added_to(flow: &FileFlow, call: &CallFact, position: usize) -> Option<u32> {
    let CalleeFact::Member { object, property } = &call.callee else {
        return None;
    };
    let (_, first) = ADDING_METHODS
        .iter()
        .find(|(name, _)| *name == &**property)?;
    if position < *first || call.arg_names.get(position).is_some_and(Option::is_some) {
        return None;
    }
    let mutation = flow.mutations.iter().find(|m| {
        m.kind == MutationKind::MethodCall
            && m.confidence == MutationConfidence::Likely
            && m.range == call.range
    })?;
    let binding = mutation.binding;
    let direct = flow.in_edges[*object as usize]
        .iter()
        .any(|(from, edge)| *from == binding && *edge == FlowEdgeKind::Read);
    direct.then_some(binding)
}

/// `via: "mutate"` steps from `node`: forward, from an argument of an
/// adding method call to the variable it adds to; backward, from a
/// variable to the values added to it.
pub(crate) fn mutate_links(flow: &FileFlow, node: u32, backward: bool) -> Vec<u32> {
    let mut links = Vec::new();
    if backward {
        if !flow.nodes[node as usize].binding {
            return links;
        }
        for call in flow.calls.iter() {
            for (position, &argument) in call.args.iter().enumerate() {
                if added_to(flow, call, position) == Some(node) && !links.contains(&argument) {
                    links.push(argument);
                }
            }
        }
        return links;
    }
    for &(call_node, edge) in &flow.out_edges[node as usize] {
        if edge != FlowEdgeKind::Argument {
            continue;
        }
        let Some(&call) = flow.call_by_node.get(&call_node) else {
            continue;
        };
        let call = &flow.calls[call as usize];
        for (position, _) in call.args.iter().enumerate().filter(|(_, a)| **a == node) {
            if let Some(binding) = added_to(flow, call, position) {
                if !links.contains(&binding) {
                    links.push(binding);
                }
            }
        }
    }
    links
}

/// Whether a walk stops at an `argument` or `receiver` edge between
/// `current` and `other`: never with `throughCalls: true`, always with
/// `false`, and with `"values"` unless the call passes the value on.
#[allow(clippy::too_many_arguments)]
pub(crate) fn call_blocked(
    mode: ThroughCalls,
    summaries: &mut Summaries,
    path: &Path,
    flow: &Arc<FileFlow>,
    current: u32,
    other: u32,
    edge: FlowEdgeKind,
    backward: bool,
) -> bool {
    match mode {
        ThroughCalls::All => false,
        ThroughCalls::None => true,
        ThroughCalls::Values => match edge_call(flow, current, other, edge, backward) {
            Some((call, position)) => !passes_value(summaries, path, flow, call, position),
            None => false,
        },
    }
}

/// The call an `argument` or `receiver` edge between `current` and `other`
/// goes into, and the position the value has in it (None: the receiver).
pub(crate) fn edge_call(
    flow: &FileFlow,
    current: u32,
    other: u32,
    edge: FlowEdgeKind,
    backward: bool,
) -> Option<(&CallFact, Option<usize>)> {
    let (call_node, value) = if backward {
        (current, other)
    } else {
        (other, current)
    };
    let call = &flow.calls[*flow.call_by_node.get(&call_node)? as usize];
    let position = match edge {
        FlowEdgeKind::Receiver => None,
        _ => Some(call.args.iter().position(|a| *a == value)?),
    };
    Some((call, position))
}
