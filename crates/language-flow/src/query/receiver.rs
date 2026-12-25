//! An instance receiver belongs to an invocation, not a class declaration.

use super::{
    callee_origins, invocations, ArgumentMode, BoundCall, CallFact, CalleeFact, FileFlow, FlowHost,
    Invocation, Origin,
};
use crate::aggregates::{local_value, MAX_DEPTH};
use language_core::{ByteRange, FlowNodeKind};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

type Site = (PathBuf, ByteRange);

thread_local! {
    static SITE: RefCell<Option<Site>> = const { RefCell::new(None) };
    static RECEIVER: RefCell<Option<ReceiverContext>> = const { RefCell::new(None) };
}

fn scoped<T: 'static>(slot: &'static std::thread::LocalKey<RefCell<T>>, value: T) -> Restore<T> {
    Restore(slot, Some(slot.replace(value)))
}

pub(super) struct Restore<T: 'static>(&'static std::thread::LocalKey<RefCell<T>>, Option<T>);

impl<T> Drop for Restore<T> {
    fn drop(&mut self) {
        self.0.replace(self.1.take().expect("restore once"));
    }
}

/// Evaluate one synchronous lookup as reached from the specified member
/// call. Only the body that call resolves to can inherit its receiver.
pub fn at_call_site<T>(path: PathBuf, range: ByteRange, query: impl FnOnce() -> T) -> T {
    let _site = scoped(&SITE, Some((path, range)));
    query()
}

/// Global indices are never built using the receiver from a particular query.
pub(crate) fn lexical<T>(query: impl FnOnce() -> T) -> T {
    if RECEIVER.with(|r| r.borrow().is_none()) {
        return query();
    }
    let _receiver = scoped(&RECEIVER, None);
    query()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ReceiverContext {
    method_file: PathBuf,
    method: u32,
    instance_file: PathBuf,
    class: u32,
}

impl ReceiverContext {
    pub(super) fn applies(path: &Path, function: Option<u32>) -> bool {
        RECEIVER.with(|ctx| {
            ctx.borrow()
                .as_ref()
                .is_some_and(|ctx| ctx.matches(path, function))
        })
    }

    fn matches(&self, path: &Path, function: Option<u32>) -> bool {
        path == self.method_file && function == Some(self.method)
    }

    /// The receiver context lookups on this thread resolve under, whichever
    /// function it is for: part of what a call resolves to.
    pub(crate) fn active() -> Option<Self> {
        RECEIVER.with(|ctx| ctx.borrow().clone())
    }

    pub(super) fn current(path: &Path, function: Option<u32>) -> Option<Self> {
        RECEIVER.with(|ctx| {
            let ctx = ctx.borrow();
            ctx.as_ref()
                .filter(|ctx| ctx.matches(path, function))
                .cloned()
        })
    }

    pub(super) fn enter(self) -> Restore<Option<Self>> {
        scoped(&RECEIVER, Some(self))
    }

    pub(super) fn for_query(host: &dyn FlowHost, path: &Path, range: ByteRange) -> Option<Self> {
        let (site_file, site_range) = SITE.with(|site| site.borrow().clone())?;
        let path = host.canonical(path);
        let flow = host.flow(&path)?;
        let method = flow.function_at(range)?;
        let site_file = host.canonical(&site_file);
        if host.single_file() && site_file != path {
            return None;
        }
        let site_flow = host.flow(&site_file)?;
        let call =
            &site_flow.calls[*site_flow.call_by_node.get(&site_flow.exact(site_range)?)? as usize];
        let mut targets = invocations(host, &site_file, &site_flow, call, false).into_iter();
        let invocation = targets.next()?;
        if invocation.0 != path || invocation.1 != method || targets.next().is_some() {
            return None;
        }
        Self::of_invocation(host, &site_file, &site_flow, call, &flow, &invocation)
    }

    pub(super) fn of_invocation(
        host: &dyn FlowHost,
        path: &Path,
        flow: &Arc<FileFlow>,
        call: &CallFact,
        target_flow: &FileFlow,
        invocation: &Invocation,
    ) -> Option<Self> {
        let CalleeFact::Member { object, .. } = &call.callee else {
            return None;
        };
        let (target_path, target, via, bound, mode) = invocation;
        if call.is_new
            || call.is_jsx
            || flow.bound_self
            || *via != language_core::CallEdgeKind::Method
            || *bound != BoundCall::default()
            || *mode != ArgumentMode::Direct
        {
            return None;
        }
        let method = &target_flow.functions[*target as usize];
        let lexical_class = method.class_node?;
        let name = method.name_range?;
        if !target_flow
            .member_declarations
            .get(&lexical_class)?
            .iter()
            .any(|decl| {
                !decl.is_static
                    && decl.range == name
                    && decl.kind == language_core::SymbolKind::Method
            })
        {
            return None;
        }
        let value = local_value(flow, *object, MAX_DEPTH)?;
        let (instance_file, class) = if flow.super_nodes.contains(&value) {
            let inherited = Self::current(path, call.function)?;
            (inherited.instance_file, inherited.class)
        } else if let Some((path, _, class)) = dynamic_this(host, path, flow, value) {
            (path, class)
        } else {
            let allocation = &flow.calls[*flow.call_by_node.get(&value)? as usize];
            if !allocation.is_new {
                return None;
            }
            let mut classes = Vec::new();
            callee_origins(host, path, flow, &allocation.callee, &mut classes);
            let [Origin::Node(file, class_flow, class)] = classes.as_slice() else {
                return None;
            };
            if class_flow.nodes[*class as usize].kind != FlowNodeKind::Class {
                return None;
            }
            (file.clone(), *class)
        };
        Some(Self {
            method_file: target_path.to_path_buf(),
            method: *target,
            instance_file,
            class,
        })
    }
}

pub(super) fn dynamic_this(
    host: &dyn FlowHost,
    path: &Path,
    flow: &FileFlow,
    node: u32,
) -> Option<(PathBuf, Arc<FileFlow>, u32)> {
    let &(_, is_static) = flow.class_receivers.get(&node)?;
    if is_static {
        return None;
    }
    let context = ReceiverContext::current(path, flow.nodes[node as usize].function)?;
    let instance = host.flow(&context.instance_file)?;
    Some((context.instance_file, instance, context.class))
}
