//! Types worked out from the code when ty has none: what a workspace
//! function without a return annotation returns, the element of an
//! annotated collection a loop walks, and the results of well-known
//! SQLAlchemy and Django ORM calls, whose model class is written in the call.
//!
//! The ORM shapes are matched by method name and by where the value comes
//! from ([`ORM_CALLS`]), not by the library's types: those are usually not
//! installed where a codemod runs, so ty types `db.session.scalar(…)` as
//! Unknown. A shape is only taken when its model is a class the workspace
//! defines; anything else stays unknown.

use crate::flow_host::PyFlow;
use crate::ty::split_top;
use language_core::{FlowEdgeKind, FlowNodeKind};
use language_flow::query::FlowHost;
use language_flow::walk;
use language_flow::{CallFact, CalleeFact, FileFlow};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

thread_local! {
    /// The (file, node) ORM values being worked out on this thread, each
    /// with the depth of its frame ([walk::depth]).
    static ORM_IN_PROGRESS: RefCell<Vec<((PathBuf, u32), u32)>> = const { RefCell::new(Vec::new()) };
}

/// What an ORM value is, with its model class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Orm {
    /// A SQLAlchemy session (`db.session`, `session`); no model.
    Session,
    /// `select(M)`, and the statement its `.where(…)` and the like build.
    Select,
    /// The legacy `session.query(M)`.
    Query,
    /// `session.scalars(select(M))`, `….scalars()`.
    ScalarResult,
    /// `session.execute(select(M))`: rows, not models, until `.scalars()`.
    Result,
    /// Django's `M.objects`.
    Manager,
    /// A Django queryset, `M.objects.filter(…)`.
    QuerySet,
    /// An instance of the model.
    Model,
    /// A list of the model.
    List,
}

/// What a call on an ORM value gives.
#[derive(Debug, Clone, Copy)]
enum Gives {
    /// Another ORM value of the same model.
    To(Orm),
    /// A value of the model its first argument names: `session.get(M, id)`.
    ModelArgument(Orm),
    /// A value of the model of its first argument, a `select(M)`:
    /// `session.scalar(select(M))`.
    SelectArgument(Orm),
}

/// Calls on ORM values: (receiver, methods, result). One table for
/// SQLAlchemy 1.x/2.x sessions and Django managers and querysets; a method
/// that is not listed gives no type.
const ORM_CALLS: &[(Orm, &[&str], Gives)] = &[
    // SQLAlchemy sessions.
    (Orm::Session, &["get"], Gives::ModelArgument(Orm::Model)),
    (Orm::Session, &["query"], Gives::ModelArgument(Orm::Query)),
    (Orm::Session, &["scalar"], Gives::SelectArgument(Orm::Model)),
    (
        Orm::Session,
        &["scalars"],
        Gives::SelectArgument(Orm::ScalarResult),
    ),
    (
        Orm::Session,
        &["execute"],
        Gives::SelectArgument(Orm::Result),
    ),
    // `select(M)` refined.
    (
        Orm::Select,
        &[
            "where",
            "filter",
            "filter_by",
            "order_by",
            "limit",
            "offset",
            "join",
            "outerjoin",
            "options",
            "distinct",
            "group_by",
            "having",
            "execution_options",
        ],
        Gives::To(Orm::Select),
    ),
    // `session.query(M)`.
    (
        Orm::Query,
        &[
            "filter",
            "filter_by",
            "where",
            "order_by",
            "limit",
            "offset",
            "join",
            "outerjoin",
            "options",
            "distinct",
            "group_by",
            "having",
            "execution_options",
        ],
        Gives::To(Orm::Query),
    ),
    (
        Orm::Query,
        &["first", "one", "one_or_none", "get", "scalar"],
        Gives::To(Orm::Model),
    ),
    (Orm::Query, &["all"], Gives::To(Orm::List)),
    // Results.
    (
        Orm::ScalarResult,
        &["first", "one", "one_or_none"],
        Gives::To(Orm::Model),
    ),
    (Orm::ScalarResult, &["all"], Gives::To(Orm::List)),
    (Orm::ScalarResult, &["unique"], Gives::To(Orm::ScalarResult)),
    (Orm::Result, &["scalars"], Gives::To(Orm::ScalarResult)),
    (
        Orm::Result,
        &["scalar", "scalar_one", "scalar_one_or_none"],
        Gives::To(Orm::Model),
    ),
    (Orm::Result, &["unique"], Gives::To(Orm::Result)),
    // Django managers and querysets.
    (
        Orm::Manager,
        &["get", "first", "last", "create", "earliest", "latest"],
        Gives::To(Orm::Model),
    ),
    (
        Orm::QuerySet,
        &["get", "first", "last", "create", "earliest", "latest"],
        Gives::To(Orm::Model),
    ),
    (
        Orm::Manager,
        &[
            "all",
            "filter",
            "exclude",
            "order_by",
            "select_related",
            "prefetch_related",
            "distinct",
            "annotate",
            "using",
            "only",
            "defer",
            "none",
        ],
        Gives::To(Orm::QuerySet),
    ),
    (
        Orm::QuerySet,
        &[
            "all",
            "filter",
            "exclude",
            "order_by",
            "select_related",
            "prefetch_related",
            "distinct",
            "annotate",
            "using",
            "only",
            "defer",
            "none",
            "reverse",
        ],
        Gives::To(Orm::QuerySet),
    ),
];

/// Modules `select` is imported from.
const SELECT_MODULES: &[&str] = &[
    "sqlalchemy",
    "sqlalchemy.future",
    "sqlalchemy.sql",
    "sqlalchemy.sql.expression",
    "sqlmodel",
];

/// Annotated types whose element a loop walks: `list[Repo]` gives `Repo`.
const ITERABLES: &[&str] = &[
    "list",
    "List",
    "Sequence",
    "MutableSequence",
    "Iterable",
    "Iterator",
    "Collection",
    "set",
    "Set",
    "frozenset",
    "FrozenSet",
    "AbstractSet",
    "MutableSet",
    "QuerySet",
    "ScalarResult",
    "Query",
];

/// An ORM value and its model's class name ("" for a session).
#[derive(Debug, Clone)]
struct OrmValue {
    kind: Orm,
    model: String,
    /// Where the model class is declared: (file, class node).
    class: Option<(PathBuf, u32)>,
}

impl OrmValue {
    /// As `typeInfo()` gives it: `Conversation`, `list[Conversation]`,
    /// `QuerySet[Order]`. None for a session or a result of rows.
    fn printed(&self) -> Option<String> {
        let model = &self.model;
        Some(match self.kind {
            Orm::Session | Orm::Result => return None,
            Orm::Model => model.clone(),
            Orm::List => format!("list[{model}]"),
            Orm::Select => format!("Select[{model}]"),
            Orm::Query => format!("Query[{model}]"),
            Orm::ScalarResult => format!("ScalarResult[{model}]"),
            Orm::Manager => format!("Manager[{model}]"),
            Orm::QuerySet => format!("QuerySet[{model}]"),
        })
    }
}

/// The element type of an annotated collection: `list[Repo]` and
/// `typing.Sequence[Repo]` give `Repo`, `tuple[Repo, ...]` too. None for
/// mappings and anything else.
pub(crate) fn element_type(collection: &str) -> Option<String> {
    let collection = collection.trim();
    let open = collection.find('[')?;
    let inner = collection[open + 1..].strip_suffix(']')?;
    let head = &collection[..open];
    let head = head.rsplit('.').next().unwrap_or(head);
    let args: Vec<&str> = split_top(inner, ",").into_iter().map(str::trim).collect();
    match (head, args.as_slice()) {
        ("tuple" | "Tuple", [element, "..."]) => Some(element.to_string()),
        (head, [element]) if ITERABLES.contains(&head) && !element.is_empty() => {
            Some(element.to_string())
        }
        _ => None,
    }
}

/// ty's answer with its `Unknown` arms replaced by what the code shows:
/// `Unknown | None` and `Conversation` give `Conversation | None`. None when
/// ty's answer has no `Unknown` arm, or the inferred type has one.
pub(crate) fn fill_unknown(from_ty: &str, inferred: &str) -> Option<String> {
    let ty_arms = split_top(from_ty, " | ");
    let inferred_arms = split_top(inferred, " | ");
    if !ty_arms.contains(&"Unknown") || inferred_arms.contains(&"Unknown") {
        return None;
    }
    let mut arms: Vec<&str> = Vec::new();
    for arm in ty_arms {
        let replaced = if arm == "Unknown" {
            inferred_arms.clone()
        } else {
            vec![arm]
        };
        for arm in replaced {
            if !arms.contains(&arm) {
                arms.push(arm);
            }
        }
    }
    Some(arms.join(" | "))
}

impl PyFlow {
    /// The type of the ORM value at `node`, printed. None when it is not
    /// one of the shapes in [`ORM_CALLS`].
    pub(crate) fn orm_type(&self, path: &Path, flow: &Arc<FileFlow>, node: u32) -> Option<String> {
        self.orm_value(path, flow, node, 0)?.printed()
    }

    /// The model class an instance of which the ORM call at `node` gives
    /// (`session.get(Order, id)`, `….scalars().first()`): (file, class
    /// node). None for anything but one model instance.
    pub(crate) fn orm_model_class(
        &self,
        path: &Path,
        flow: &Arc<FileFlow>,
        node: u32,
    ) -> Option<(PathBuf, u32)> {
        let value = self.orm_value(path, flow, node, 0)?;
        (value.kind == Orm::Model).then_some(value.class).flatten()
    }

    /// Where the class the value at `node` names is declared.
    fn class_at(&self, path: &Path, flow: &Arc<FileFlow>, node: u32) -> Option<(PathBuf, u32)> {
        language_flow::query::class_value(self, path, flow, node)
    }

    /// What the value at `node` is as an ORM value. A node already being
    /// worked out on this thread gives None: a value built from itself in
    /// a loop (`session = session.get(…)`) comes back here through
    /// [`PyFlow::type_of_node`] (asked for a receiver's declared type),
    /// which starts its own count, so `depth` alone does not end it. Kept
    /// for the rest of the walk ([`walk::kept`]).
    fn orm_value(
        &self,
        path: &Path,
        flow: &Arc<FileFlow>,
        node: u32,
        depth: u32,
    ) -> Option<OrmValue> {
        if depth > 12 {
            walk::cut();
            return None;
        }
        let key = (path.to_path_buf(), node);
        let refused =
            ORM_IN_PROGRESS.with(|keys| match keys.borrow().iter().find(|(k, _)| *k == key) {
                Some((_, at)) => {
                    walk::cut_at(*at);
                    true
                }
                None => false,
            });
        if refused {
            return None;
        }
        walk::kept("orm value", path, node, || {
            ORM_IN_PROGRESS.with(|keys| keys.borrow_mut().push((key.clone(), walk::depth())));
            let found = self.orm_value_of(path, flow, node, depth);
            ORM_IN_PROGRESS.with(|keys| keys.borrow_mut().retain(|(k, _)| *k != key));
            found
        })
    }

    fn orm_value_of(
        &self,
        path: &Path,
        flow: &Arc<FileFlow>,
        node: u32,
        depth: u32,
    ) -> Option<OrmValue> {
        let fact = &flow.nodes[node as usize];
        match fact.kind {
            FlowNodeKind::Call => {
                let call = &flow.calls[*flow.call_by_node.get(&node)? as usize];
                return self.orm_call(path, flow, call, depth);
            }
            // `M.objects`, M a workspace class.
            FlowNodeKind::Member if fact.name.as_deref() == Some("objects") => {
                let object = flow.in_edges[node as usize]
                    .iter()
                    .find(|(_, edge)| *edge == FlowEdgeKind::Property)?
                    .0;
                let model = self.class_named(path, flow, object)?;
                return Some(OrmValue {
                    kind: Orm::Manager,
                    model,
                    class: self.class_at(path, flow, object),
                });
            }
            _ => {}
        }
        // A read: what the binding holds; a binding: what it was assigned.
        flow.in_edges[node as usize]
            .iter()
            .filter(|(_, edge)| {
                *edge == FlowEdgeKind::Read || (fact.binding && *edge == FlowEdgeKind::Assign)
            })
            .find_map(|(source, _)| self.orm_value(path, flow, *source, depth + 1))
    }

    fn orm_call(
        &self,
        path: &Path,
        flow: &Arc<FileFlow>,
        call: &CallFact,
        depth: u32,
    ) -> Option<OrmValue> {
        let (object, property) = match &call.callee {
            CalleeFact::Node(callee) => {
                return self
                    .is_select(flow, *callee, false)
                    .then(|| self.select_of(path, flow, call))
                    .flatten();
            }
            CalleeFact::Member { object, property } => (*object, &**property),
        };
        // `sqlalchemy.select(M)`, `sa.select(M)`.
        if property == "select" && self.is_select(flow, object, true) {
            return self.select_of(path, flow, call);
        }
        let receiver = self.orm_value(path, flow, object, depth + 1).or_else(|| {
            self.is_session(path, flow, object).then(|| OrmValue {
                kind: Orm::Session,
                model: String::new(),
                class: None,
            })
        })?;
        let (_, _, gives) = ORM_CALLS
            .iter()
            .find(|(on, methods, _)| *on == receiver.kind && methods.contains(&property))?;
        let first = || {
            call.arg_names
                .first()
                .is_none_or(|name| name.is_none())
                .then(|| call.args.first().copied())
                .flatten()
        };
        match *gives {
            Gives::To(kind) => Some(OrmValue {
                kind,
                model: receiver.model,
                class: receiver.class,
            }),
            Gives::ModelArgument(kind) => {
                let model = first()?;
                Some(OrmValue {
                    kind,
                    model: self.class_named(path, flow, model)?,
                    class: self.class_at(path, flow, model),
                })
            }
            Gives::SelectArgument(kind) => {
                let select = self.orm_value(path, flow, first()?, depth + 1)?;
                (select.kind == Orm::Select).then_some(OrmValue {
                    kind,
                    model: select.model,
                    class: select.class,
                })
            }
        }
    }

    /// `select(M)` with M a workspace class, the one thing selected.
    fn select_of(&self, path: &Path, flow: &Arc<FileFlow>, call: &CallFact) -> Option<OrmValue> {
        let [model] = &*call.args else {
            return None;
        };
        if !call.arg_names.is_empty() {
            return None;
        }
        Some(OrmValue {
            kind: Orm::Select,
            model: self.class_named(path, flow, *model)?,
            class: self.class_at(path, flow, *model),
        })
    }

    /// Whether `node` reads SQLAlchemy's `select` (`namespace`: the module
    /// `select` is an attribute of, `import sqlalchemy as sa`).
    fn is_select(&self, flow: &FileFlow, node: u32, namespace: bool) -> bool {
        let Some(binding) = binding_of(flow, node) else {
            return false;
        };
        flow.imports.get(&binding).is_some_and(|import| {
            let module = if namespace {
                import.namespace.then_some(import.module.as_str())
            } else {
                (!import.namespace && import.name == "select").then_some(import.module.as_str())
            };
            module.is_some_and(|module| SELECT_MODULES.contains(&module))
        })
    }

    /// Whether `node` is a SQLAlchemy session by its name (`db.session`,
    /// `session`, `self._session`, `db_session`) or its declared type
    /// (`Session`, `AsyncSession`, `scoped_session`).
    fn is_session(&self, path: &Path, flow: &Arc<FileFlow>, node: u32) -> bool {
        let Some(content) = self.content(path) else {
            return false;
        };
        let range = flow.nodes[node as usize].range;
        let text = &content[range.start as usize..range.end as usize];
        let last = text.rsplit('.').next().unwrap_or(text).trim();
        let named = last.chars().all(|c| c.is_alphanumeric() || c == '_')
            && last.to_ascii_lowercase().ends_with("session");
        named
            || self
                .type_of_node(path, flow, node, 1)
                .is_some_and(|declared| {
                    let declared = declared.rsplit('.').next().unwrap_or(&declared);
                    matches!(declared, "Session" | "AsyncSession" | "scoped_session")
                })
    }

    /// The type a call of the un-annotated function `function` (in
    /// `target_path`) gives: the types of the values it returns, joined.
    /// None for a generator or a coroutine, or when one of the values has
    /// no type.
    pub(crate) fn returned_type(
        &self,
        target_path: &Path,
        target_flow: &Arc<FileFlow>,
        function: u32,
        depth: u32,
    ) -> Option<String> {
        let content = self.content(target_path)?;
        let fact = &target_flow.functions[function as usize];
        let text = &content[fact.range.start as usize..fact.range.end as usize];
        // `async def`: a call gives a coroutine.
        let before_def = &text[..text.find("def ")?];
        if before_def.trim_end().ends_with("async") {
            return None;
        }
        // A generator's call gives the generator: `yield` belongs to it.
        let generator = target_flow.nodes.iter().any(|node| {
            node.function == Some(function)
                && node.kind == FlowNodeKind::Expression
                && content[node.range.start as usize..node.range.end as usize].starts_with("yield")
        });
        if generator {
            return None;
        }
        let values: Vec<u32> = target_flow.in_edges[fact.node as usize]
            .iter()
            .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
            .map(|(value, _)| *value)
            .collect();
        if values.is_empty() {
            return None;
        }
        let mut arms: Vec<String> = Vec::new();
        for value in values {
            let found = self.type_of_node(target_path, target_flow, value, depth + 1)?;
            for arm in split_top(&found, " | ") {
                if !arms.iter().any(|known| known == arm) {
                    arms.push(arm.to_string());
                }
            }
        }
        if bare_return(&content, target_flow, function) && !arms.iter().any(|arm| arm == "None") {
            arms.push("None".to_string());
        }
        Some(arms.join(" | "))
    }
}

/// The binding a read reads, or `node` itself when it is one.
fn binding_of(flow: &FileFlow, node: u32) -> Option<u32> {
    if flow.nodes[node as usize].binding {
        return Some(node);
    }
    flow.in_edges[node as usize]
        .iter()
        .find(|(_, edge)| *edge == FlowEdgeKind::Read)
        .map(|(binding, _)| *binding)
}

/// Whether `function` has a `return` with no value of its own (not one of a
/// function nested in it).
fn bare_return(content: &str, flow: &FileFlow, function: u32) -> bool {
    let range = flow.functions[function as usize].range;
    let nested: Vec<_> = flow
        .functions
        .iter()
        .filter(|inner| inner.parent == Some(function))
        .map(|inner| inner.range)
        .collect();
    let mut at = range.start as usize;
    content[range.start as usize..range.end as usize]
        .split_inclusive('\n')
        .any(|line| {
            let start = at as u32;
            at += line.len();
            if nested
                .iter()
                .any(|inner| inner.start <= start && start < inner.end)
            {
                return false;
            }
            let code = line.split('#').next().unwrap_or("").trim();
            code == "return" || code == "return;"
        })
}

#[cfg(test)]
mod tests {
    use super::{element_type, fill_unknown};

    #[test]
    fn an_unknown_arm_is_filled_in_by_what_the_code_shows() {
        assert_eq!(
            fill_unknown("Unknown | None", "Conversation").as_deref(),
            Some("Conversation | None")
        );
        assert_eq!(
            fill_unknown("Unknown | None", "Conversation | None").as_deref(),
            Some("Conversation | None")
        );
        assert_eq!(fill_unknown("Conversation | None", "Order"), None);
        assert_eq!(fill_unknown("Unknown", "Unknown | int"), None);
    }

    #[test]
    fn the_element_of_an_annotated_collection() {
        assert_eq!(element_type("list[Repo]").as_deref(), Some("Repo"));
        assert_eq!(element_type("typing.List[Repo]").as_deref(), Some("Repo"));
        assert_eq!(
            element_type("Sequence[dict[str, int]]").as_deref(),
            Some("dict[str, int]")
        );
        assert_eq!(element_type("tuple[Repo, ...]").as_deref(), Some("Repo"));
        assert_eq!(element_type("QuerySet[Order]").as_deref(), Some("Order"));
        assert_eq!(element_type("tuple[Repo, int]"), None);
        assert_eq!(element_type("dict[str, Repo]"), None);
        assert_eq!(element_type("list"), None);
    }
}
