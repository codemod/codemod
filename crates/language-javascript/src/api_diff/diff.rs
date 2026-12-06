//! The changes between two API surfaces, each marked breaking or not.
//!
//! Matching, in order:
//! 1. by module, qualified name and kind (the same export);
//! 2. a module that is gone, whose exports now come from a new module
//!    (most of them by name), is renamed: its exports are compared there;
//! 3. what is left of the removed and added declarations pairs up as moves
//!    (same name and kind, another module or container) and renames (same
//!    module, container and kind, another name, a similar signature or the
//!    same body);
//! 4. the rest is removed or added. Members of a removed or added
//!    container are not listed one by one.
//!
//! Breaking, for a consumer that imports and calls the API:
//! - removing, renaming or moving an export or member;
//! - a required parameter added, a parameter removed, a parameter made
//!   required, a parameter type narrowed; a return type widened;
//! - a property made required or narrowed where the API takes its type
//!   (an input); made optional or widened where the API returns it;
//! - a type parameter added without a default, removed, or constrained
//!   differently;
//! - any other change of a type (not a union growing or shrinking).
//!
//! An optional parameter added, an overload added, a member or export
//! added, a type alias widened: not breaking.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::Serialize;

use super::normalize::similarity;
use super::surface::{param_text, ApiEntry, ApiSurface, Callable, EntryKind, Ty};

/// What kind of change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeKind {
    ModuleRemoved,
    ModuleRenamed,
    ModuleAdded,
    Removed,
    Renamed,
    Moved,
    Signature,
    Type,
    /// Newly `@deprecated`: still there, on its way out.
    Deprecated,
    Added,
}

/// One side of a change: where the declaration is at that ref.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Side {
    #[serde(rename = "ref")]
    pub reference: String,
    pub module: String,
    pub symbol: String,
    pub file: String,
    pub line: u32,
    pub signature: String,
}

/// A change of the public API.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiChange {
    pub kind: ChangeKind,
    pub breaking: bool,
    /// The qualified name (at `from`, or at `to` for an addition).
    pub symbol: String,
    pub symbol_kind: EntryKind,
    /// Every public module the change shows through (`codemod:ai` and
    /// `codemod/ai` export the same declarations).
    pub modules: Vec<String>,
    pub from: Option<Side>,
    pub to: Option<Side>,
    /// One line, for people.
    pub description: String,
    /// The individual differences of a signature or type change.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<Detail>,
    /// How alike the two declarations are, for renames and moves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub similarity: Option<f32>,
    /// The declaration was marked `@experimental` at `from`: a breaking
    /// change to it breaks no stability promise.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub experimental: bool,
}

/// One difference inside a signature change.
#[derive(Debug, Clone, Serialize)]
pub struct Detail {
    pub breaking: bool,
    pub description: String,
}

/// The refs compared.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RefInfo {
    #[serde(rename = "ref")]
    pub reference: String,
    pub commit: String,
    pub modules: usize,
    pub entries: usize,
}

/// Counts of the changes.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub total: usize,
    pub breaking: usize,
    /// Breaking changes to declarations that were not `@experimental`.
    pub breaking_stable: usize,
    pub non_breaking: usize,
    pub by_kind: BTreeMap<String, usize>,
}

/// The result of [`diff_surfaces`] / [`super::api_diff`].
#[derive(Debug, Clone, Serialize)]
pub struct ApiDiff {
    pub from: RefInfo,
    pub to: RefInfo,
    pub summary: Summary,
    pub changes: Vec<ApiChange>,
}

/// Whether the API takes values of a named type, returns them, or both.
#[derive(Debug, Clone, Copy, Default)]
struct Role {
    input: bool,
    output: bool,
}

/// The roles of named types in a surface. A type a parameter holds is an
/// input, one a return type or value holds an output; a parameter of a
/// function type flips that (a callback's parameter is an output). The types
/// a property or method of an input or output type names inherit its role,
/// transitively.
fn roles(surface: &ApiSurface) -> HashMap<String, Role> {
    let mut members_by_container: HashMap<&str, Vec<&ApiEntry>> = HashMap::new();
    let mut by_name: HashMap<&str, Vec<&ApiEntry>> = HashMap::new();
    for entry in &surface.entries {
        match &entry.container {
            Some(container) => members_by_container
                .entry(container)
                .or_default()
                .push(entry),
            None => by_name.entry(&entry.path).or_default().push(entry),
        }
    }
    // (name, input?)
    let mut queue: Vec<(String, bool)> = Vec::new();
    fn mark(ty: &Ty, input: bool, queue: &mut Vec<(String, bool)>) {
        for (name, positive) in &ty.refs {
            queue.push((name.clone(), if *positive { input } else { !input }));
        }
    }
    fn callable(callable: &Callable, input: bool, queue: &mut Vec<(String, bool)>) {
        for param in &callable.params {
            if let Some(ty) = &param.ty {
                mark(ty, input, queue);
            }
        }
        if let Some(ret) = &callable.ret {
            mark(ret, !input, queue);
        }
    }
    for entry in &surface.entries {
        if entry.container.is_none() {
            for signature in &entry.callables {
                callable(signature, true, &mut queue);
            }
            if entry.kind == EntryKind::Variable {
                if let Some(ty) = &entry.ty {
                    mark(ty, false, &mut queue);
                }
            }
        }
    }
    let mut roles: HashMap<String, Role> = HashMap::new();
    while let Some((name, input)) = queue.pop() {
        let role = roles.entry(name.clone()).or_default();
        if (input && role.input) || (!input && role.output) {
            continue;
        }
        if input {
            role.input = true;
        } else {
            role.output = true;
        }
        // `symbols()` members are reached through the function.
        let call = format!("{name}()");
        for container in [name.as_str(), call.as_str()] {
            for member in members_by_container.get(container).into_iter().flatten() {
                if let Some(ty) = &member.ty {
                    mark(ty, input, &mut queue);
                }
                for signature in &member.callables {
                    // An input object's method is called by the API: its
                    // parameters are outputs.
                    callable(signature, !input, &mut queue);
                }
            }
        }
        for entry in by_name.get(name.as_str()).into_iter().flatten() {
            if let Some(ty) = &entry.ty {
                mark(ty, input, &mut queue);
            }
        }
    }
    roles
}

type Key = (String, String, EntryKind);

fn key(entry: &ApiEntry) -> Key {
    (entry.module.clone(), entry.path.clone(), entry.kind)
}

struct Differ {
    roles_a: HashMap<String, Role>,
    roles_b: HashMap<String, Role>,
    changes: Vec<ApiChange>,
}

fn side(entry: &ApiEntry) -> Side {
    Side {
        reference: String::new(),
        module: entry.module.clone(),
        symbol: entry.path.clone(),
        file: entry.file.clone(),
        line: entry.line,
        signature: entry.signature.clone(),
    }
}

/// The role of a member's container (or of the entry itself).
fn role_of(roles: &HashMap<String, Role>, entry: &ApiEntry) -> Role {
    let name = entry.container.as_deref().unwrap_or(entry.path.as_str());
    let base = name.split('.').next_back().unwrap_or(name);
    roles.get(base).copied().unwrap_or_default()
}

/// How the union members of `b` relate to `a`'s.
enum Relation {
    Same,
    Narrowed,
    Widened,
    Changed,
}

fn relation(a: &Ty, b: &Ty) -> Relation {
    if a.text == b.text {
        return Relation::Same;
    }
    let sa: BTreeSet<&str> = a.union.iter().map(String::as_str).collect();
    let sb: BTreeSet<&str> = b.union.iter().map(String::as_str).collect();
    let ia: BTreeSet<&str> = a.intersection.iter().map(String::as_str).collect();
    let ib: BTreeSet<&str> = b.intersection.iter().map(String::as_str).collect();
    if sa == sb {
        Relation::Same
    } else if ia.len() > 1 && ib.is_subset(&ia) {
        // `A & B` → `A`: fewer constraints.
        Relation::Widened
    } else if (ib.len() > 1 && ia.is_subset(&ib)) || sb.is_subset(&sa) {
        // `A` → `A & B`, or fewer union members.
        Relation::Narrowed
    } else if sa.is_subset(&sb) {
        Relation::Widened
    } else if matches!(a.text.as_str(), "any" | "unknown") {
        Relation::Narrowed
    } else if matches!(b.text.as_str(), "any" | "unknown") {
        Relation::Widened
    } else {
        Relation::Changed
    }
}

fn opt_text(ty: &Option<Ty>) -> &str {
    ty.as_ref().map_or("any", |ty| ty.text.as_str())
}

fn detail(details: &mut Vec<Detail>, breaking: bool, description: String) {
    details.push(Detail {
        breaking,
        description,
    });
}

/// The differences of a value type: `input` says the API takes it,
/// `output` that it returns it.
fn type_details(what: &str, a: &Option<Ty>, b: &Option<Ty>, role: Role, details: &mut Vec<Detail>) {
    let (Some(ta), Some(tb)) = (a, b) else {
        if a.is_some() != b.is_some() {
            detail(
                details,
                true,
                format!("{what} type `{}` → `{}`", opt_text(a), opt_text(b)),
            );
        }
        return;
    };
    let unknown_role = !role.input && !role.output;
    match relation(ta, tb) {
        Relation::Same => {}
        Relation::Narrowed => detail(
            details,
            role.input || unknown_role,
            format!("{what} type narrowed: `{}` → `{}`", ta.text, tb.text),
        ),
        Relation::Widened => detail(
            details,
            role.output,
            format!("{what} type widened: `{}` → `{}`", ta.text, tb.text),
        ),
        Relation::Changed => detail(
            details,
            true,
            format!("{what} type changed: `{}` → `{}`", ta.text, tb.text),
        ),
    }
}

fn type_param_details(
    a: &[super::surface::TypeParam],
    b: &[super::surface::TypeParam],
    details: &mut Vec<Detail>,
) {
    for (index, pb) in b.iter().enumerate() {
        match a.get(index) {
            None => detail(
                details,
                pb.default.is_none(),
                format!(
                    "type parameter `{}` added{}",
                    pb.name,
                    if pb.default.is_some() {
                        " with a default"
                    } else {
                        ""
                    }
                ),
            ),
            Some(pa) => {
                if pa.constraint != pb.constraint {
                    detail(
                        details,
                        true,
                        format!(
                            "type parameter `{}` constraint `{}` → `{}`",
                            pb.name,
                            pa.constraint.as_deref().unwrap_or("none"),
                            pb.constraint.as_deref().unwrap_or("none")
                        ),
                    );
                }
                if pa.default.is_some() && pb.default.is_none() {
                    detail(
                        details,
                        true,
                        format!("type parameter `{}` lost its default", pb.name),
                    );
                }
            }
        }
    }
    for pa in a.iter().skip(b.len()) {
        detail(
            details,
            true,
            format!("type parameter `{}` removed", pa.name),
        );
    }
}

/// Whether `new` takes every call `old` took: each old parameter is there,
/// as optional or more, with the same or a wider type, and any extra
/// parameter is optional.
fn covers(new: &Callable, old: &Callable) -> bool {
    old.type_params.len() <= new.type_params.len()
        && old.params.iter().enumerate().all(|(index, po)| {
            new.params.get(index).is_some_and(|pn| {
                pn.rest == po.rest
                    && (pn.optional || !po.optional)
                    && match (&po.ty, &pn.ty) {
                        (Some(to), Some(tn)) => {
                            matches!(relation(to, tn), Relation::Same | Relation::Widened)
                        }
                        (None, None) => true,
                        (_, Some(tn)) => matches!(tn.text.as_str(), "any" | "unknown"),
                        (Some(_), None) => true,
                    }
            })
        })
        && new
            .params
            .iter()
            .skip(old.params.len())
            .all(|param| param.optional || param.rest)
}

/// The differences between two signatures of a callable.
fn callable_details(a: &Callable, b: &Callable, details: &mut Vec<Detail>) {
    type_param_details(&a.type_params, &b.type_params, details);
    let input = Role {
        input: true,
        output: false,
    };
    for (index, pb) in b.params.iter().enumerate() {
        let Some(pa) = a.params.get(index) else {
            let required = !pb.optional && !pb.rest;
            detail(
                details,
                required,
                format!(
                    "{} parameter `{}` added",
                    if required { "required" } else { "optional" },
                    param_text(pb)
                ),
            );
            continue;
        };
        let what = format!("parameter `{}`", pb.name);
        if pa.rest != pb.rest {
            detail(
                details,
                true,
                format!("{what}: `{}` → `{}`", param_text(pa), param_text(pb)),
            );
            continue;
        }
        if pa.optional && !pb.optional {
            detail(details, true, format!("{what} made required"));
        } else if !pa.optional && pb.optional {
            detail(details, false, format!("{what} made optional"));
        }
        type_details(&what, &pa.ty, &pb.ty, input, details);
    }
    for pa in a.params.iter().skip(b.params.len()) {
        detail(
            details,
            true,
            format!("parameter `{}` removed", param_text(pa)),
        );
    }
    let ret_a = a.ret.as_ref().map(|ret| ret.text.as_str());
    let ret_b = b.ret.as_ref().map(|ret| ret.text.as_str());
    match (ret_a, ret_b) {
        (Some("void"), Some(_)) | (None, _) | (_, None) => {}
        _ => type_details(
            "return",
            &a.ret,
            &b.ret,
            Role {
                input: false,
                output: true,
            },
            details,
        ),
    }
}

fn change(
    kind: ChangeKind,
    breaking: bool,
    a: Option<&ApiEntry>,
    b: Option<&ApiEntry>,
    description: String,
    details: Vec<Detail>,
    similarity: Option<f32>,
) -> ApiChange {
    let entry = a.or(b).expect("a change has a side");
    let mut modules = Vec::new();
    for side in [a, b].into_iter().flatten() {
        if !modules.contains(&side.module) {
            modules.push(side.module.clone());
        }
    }
    ApiChange {
        kind,
        breaking,
        symbol: entry.path.clone(),
        symbol_kind: entry.kind,
        modules,
        from: a.map(side),
        to: b.map(side),
        description,
        details,
        similarity,
        experimental: a.or(b).is_some_and(|entry| entry.experimental),
    }
}

impl Differ {
    /// Compares one declaration at both refs: the change, if any.
    fn compare(&self, a: &ApiEntry, b: &ApiEntry) -> Option<ApiChange> {
        let mut details = Vec::new();
        let role = {
            let ra = role_of(&self.roles_a, a);
            let rb = role_of(&self.roles_b, b);
            Role {
                input: ra.input || rb.input,
                output: ra.output || rb.output,
            }
        };
        type_param_details(&a.type_params, &b.type_params, &mut details);
        if a.heritage != b.heritage {
            let gone: Vec<&String> = a
                .heritage
                .iter()
                .filter(|h| !b.heritage.contains(h))
                .collect();
            detail(
                &mut details,
                !gone.is_empty(),
                format!(
                    "heritage `{}` → `{}`",
                    a.heritage.join(" "),
                    b.heritage.join(" ")
                ),
            );
        }
        if a.kind.is_callable() {
            self.callables(a, b, &mut details);
        } else {
            let what = match a.kind {
                EntryKind::Type => "alias".to_string(),
                EntryKind::Variable => "value".to_string(),
                _ => "property".to_string(),
            };
            if a.kind == EntryKind::Property || a.kind == EntryKind::Method {
                if a.optional && !b.optional {
                    detail(
                        &mut details,
                        role.input || !role.output,
                        "made required".to_string(),
                    );
                } else if !a.optional && b.optional {
                    detail(
                        &mut details,
                        role.output || !role.input,
                        "made optional".to_string(),
                    );
                }
                if !a.readonly && b.readonly {
                    detail(&mut details, role.input, "made readonly".to_string());
                }
            }
            let role = if a.kind == EntryKind::Variable {
                Role {
                    input: false,
                    output: true,
                }
            } else {
                role
            };
            type_details(&what, &a.ty, &b.ty, role, &mut details);
            if matches!(
                a.kind,
                EntryKind::IndexSignature | EntryKind::EnumMember | EntryKind::External
            ) && a.signature != b.signature
            {
                detail(
                    &mut details,
                    true,
                    format!("`{}` → `{}`", a.signature, b.signature),
                );
            }
        }
        if details.is_empty() {
            if a.deprecated.is_none() {
                if let Some(note) = &b.deprecated {
                    return Some(change(
                        ChangeKind::Deprecated,
                        false,
                        Some(a),
                        Some(b),
                        format!(
                            "`{}` ({}) deprecated{}",
                            a.path,
                            kind_name(a.kind),
                            if note.is_empty() {
                                String::new()
                            } else {
                                format!(": {note}")
                            }
                        ),
                        Vec::new(),
                        None,
                    ));
                }
            }
            // A declaration that only moved to another file: noted once, on
            // the export, not on each member.
            return (a.file != b.file && a.container.is_none()).then(|| {
                change(
                    ChangeKind::Moved,
                    false,
                    Some(a),
                    Some(b),
                    format!(
                        "`{}` moved from {} to {}, still exported from `{}`",
                        a.path, a.file, b.file, b.module
                    ),
                    Vec::new(),
                    Some(1.0),
                )
            });
        }
        let breaking = details.iter().any(|detail| detail.breaking);
        let kind = if a.kind.is_callable() {
            ChangeKind::Signature
        } else {
            ChangeKind::Type
        };
        let summary: Vec<&str> = details
            .iter()
            .map(|detail| detail.description.as_str())
            .collect();
        Some(change(
            kind,
            breaking,
            Some(a),
            Some(b),
            format!(
                "`{}` ({}): {}",
                a.path,
                kind_name(a.kind),
                summary.join("; ")
            ),
            details,
            None,
        ))
    }

    fn callables(&self, a: &ApiEntry, b: &ApiEntry, details: &mut Vec<Detail>) {
        if a.optional != b.optional {
            detail(
                details,
                a.optional && !b.optional,
                format!("made {}", if b.optional { "optional" } else { "required" }),
            );
        }
        if a.callables.len() == 1 && b.callables.len() == 1 {
            callable_details(&a.callables[0], &b.callables[0], details);
            return;
        }
        let shapes_a: Vec<String> = a.callables.iter().map(Callable::shape).collect();
        let shapes_b: Vec<String> = b.callables.iter().map(Callable::shape).collect();
        let removed: Vec<&String> = shapes_a
            .iter()
            .filter(|shape| !shapes_b.contains(shape))
            .collect();
        let added: Vec<&String> = shapes_b
            .iter()
            .filter(|shape| !shapes_a.contains(shape))
            .collect();
        if removed.is_empty() {
            for shape in added {
                detail(details, false, format!("overload added: `{shape}`"));
            }
            return;
        }
        // Each overload that changed: fine when a new one still takes every
        // call it took; else against the most alike new one.
        let mut taken: HashSet<usize> = HashSet::new();
        for (ia, ca) in a.callables.iter().enumerate() {
            if !removed.contains(&&shapes_a[ia]) {
                continue;
            }
            if let Some(cb) = b.callables.iter().find(|cb| covers(cb, ca)) {
                let mut inner = Vec::new();
                type_details(
                    "return",
                    &ca.ret,
                    &cb.ret,
                    Role {
                        input: false,
                        output: true,
                    },
                    &mut inner,
                );
                for mut found in inner {
                    found.description =
                        format!("overload `{}`: {}", shapes_a[ia], found.description);
                    details.push(found);
                }
                continue;
            }
            let best = b
                .callables
                .iter()
                .enumerate()
                .filter(|(ib, _)| !taken.contains(ib) && !shapes_a.contains(&shapes_b[*ib]))
                .map(|(ib, cb)| (ib, similarity(&shapes_a[ia], &shapes_b[ib]), cb))
                .max_by(|x, y| x.1.total_cmp(&y.1));
            // The same overload when its parameters keep their names.
            let same_names = |cb: &Callable| {
                ca.params
                    .iter()
                    .zip(&cb.params)
                    .all(|(pa, pb)| pa.name == pb.name)
            };
            match best {
                Some((ib, score, cb)) if score >= 0.5 && same_names(cb) => {
                    taken.insert(ib);
                    let mut inner = Vec::new();
                    callable_details(ca, cb, &mut inner);
                    for mut found in inner {
                        found.description =
                            format!("overload `{}`: {}", shapes_a[ia], found.description);
                        details.push(found);
                    }
                }
                _ => detail(
                    details,
                    true,
                    format!("overload removed: `{}`", shapes_a[ia]),
                ),
            }
        }
        for (ib, shape) in shapes_b.iter().enumerate() {
            if !taken.contains(&ib) && !shapes_a.contains(shape) {
                detail(details, false, format!("overload added: `{shape}`"));
            }
        }
    }
}

/// How alike two declarations are, from 0 to 1.
pub(super) fn likeness(a: &ApiEntry, b: &ApiEntry) -> f32 {
    if a.body.is_some() && a.body == b.body {
        return 1.0;
    }
    if a.kind.is_callable() || (!a.callables.is_empty() && !b.callables.is_empty()) {
        let sa: Vec<String> = a.callables.iter().map(Callable::shape).collect();
        let sb: Vec<String> = b.callables.iter().map(Callable::shape).collect();
        if sa == sb {
            return 1.0;
        }
        return similarity(&sa.join(";"), &sb.join(";"));
    }
    if a.kind.is_container() || (a.kind == EntryKind::Type && a.ty.is_none()) {
        let ma: HashSet<&String> = a.members.iter().collect();
        let mb: HashSet<&String> = b.members.iter().collect();
        if ma.is_empty() && mb.is_empty() {
            return similarity(&a.signature, &b.signature);
        }
        return 2.0 * ma.intersection(&mb).count() as f32 / (ma.len() + mb.len()) as f32;
    }
    let ta = a.ty.as_ref().map_or("", |ty| ty.text.as_str());
    let tb = b.ty.as_ref().map_or("", |ty| ty.text.as_str());
    if ta == tb {
        1.0
    } else {
        similarity(ta, tb)
    }
}

/// Diffs two surfaces (refs are filled in by the caller).
pub fn diff_surfaces(a: &ApiSurface, b: &ApiSurface) -> ApiDiff {
    let mut differ = Differ {
        roles_a: roles(a),
        roles_b: roles(b),
        changes: Vec::new(),
    };
    let index_b: HashMap<Key, &ApiEntry> =
        b.entries.iter().map(|entry| (key(entry), entry)).collect();

    // 2. Renamed modules: gone, and most of their exports are in one new module.
    let gone: Vec<&String> = a.modules.difference(&b.modules).collect();
    let new: Vec<&String> = b.modules.difference(&a.modules).collect();
    let tops = |surface: &ApiSurface, module: &str| -> HashSet<String> {
        surface
            .entries
            .iter()
            .filter(|entry| entry.module == module && entry.container.is_none())
            .map(|entry| entry.path.clone())
            .collect()
    };
    let mut module_map: HashMap<String, String> = HashMap::new();
    for old in &gone {
        let names = tops(a, old);
        let best = new
            .iter()
            .map(|candidate| {
                let theirs = tops(b, candidate);
                let shared = names.intersection(&theirs).count();
                (shared, candidate)
            })
            .max_by_key(|(shared, _)| *shared);
        if let Some((shared, candidate)) = best {
            if shared > 0 && shared * 2 >= names.len() {
                module_map.insert((*old).clone(), (*candidate).clone());
            }
        }
    }
    let mut module_changes = Vec::new();
    let all_experimental = |module: &str| {
        let mut entries = a
            .entries
            .iter()
            .filter(|entry| entry.module == module)
            .peekable();
        entries.peek().is_some() && entries.all(|entry| entry.experimental)
    };
    for old in &gone {
        match module_map.get(*old) {
            Some(renamed) => module_changes.push(ApiChange {
                kind: ChangeKind::ModuleRenamed,
                breaking: true,
                symbol: (*old).clone(),
                symbol_kind: EntryKind::Namespace,
                modules: vec![(*old).clone(), renamed.clone()],
                from: None,
                to: None,
                description: format!("module `{old}` renamed to `{renamed}`"),
                details: Vec::new(),
                similarity: None,
                experimental: all_experimental(old),
            }),
            None => module_changes.push(ApiChange {
                kind: ChangeKind::ModuleRemoved,
                breaking: true,
                symbol: (*old).clone(),
                symbol_kind: EntryKind::Namespace,
                modules: vec![(*old).clone()],
                from: None,
                to: None,
                description: format!("module `{old}` removed"),
                details: Vec::new(),
                similarity: None,
                experimental: all_experimental(old),
            }),
        }
    }
    let renamed_targets: HashSet<&String> = module_map.values().collect();
    for added in &new {
        if !renamed_targets.contains(added) {
            module_changes.push(ApiChange {
                kind: ChangeKind::ModuleAdded,
                breaking: false,
                symbol: (*added).clone(),
                symbol_kind: EntryKind::Namespace,
                modules: vec![(*added).clone()],
                from: None,
                to: None,
                description: format!("module `{added}` added"),
                details: Vec::new(),
                similarity: None,
                experimental: false,
            });
        }
    }

    // 1-2. Exact matches, through renamed modules.
    let mut matched_b: HashSet<Key> = HashSet::new();
    let mut removed: Vec<&ApiEntry> = Vec::new();
    for entry in &a.entries {
        let mut wanted = key(entry);
        if let Some(renamed) = module_map.get(&entry.module) {
            wanted.0 = renamed.clone();
        }
        match index_b.get(&wanted) {
            Some(other) => {
                matched_b.insert(wanted);
                differ.changes.extend(differ.compare(entry, other));
            }
            None => removed.push(entry),
        }
    }
    let mut added: Vec<&ApiEntry> = b
        .entries
        .iter()
        .filter(|entry| !matched_b.contains(&key(entry)))
        .collect();

    // Containers that exist at only one ref: their members go with them.
    let removed_containers: HashSet<(String, String)> = removed
        .iter()
        .map(|entry| (entry.module.clone(), entry.path.clone()))
        .collect();
    let added_containers: HashSet<(String, String)> = added
        .iter()
        .map(|entry| (entry.module.clone(), entry.path.clone()))
        .collect();
    let in_gone_container = |entry: &ApiEntry, set: &HashSet<(String, String)>| {
        let mut container = entry.container.clone();
        while let Some(path) = container {
            if set.contains(&(entry.module.clone(), path.clone())) {
                return true;
            }
            container = path.rsplit_once('.').map(|(parent, _)| parent.to_string());
        }
        false
    };

    // 3. Moves and renames.
    let mut used_b: HashSet<usize> = HashSet::new();
    let mut paired_a: HashSet<usize> = HashSet::new();
    let mut pairs: Vec<(usize, usize, f32, ChangeKind)> = Vec::new();
    for (ia, ea) in removed.iter().enumerate() {
        if in_gone_container(ea, &removed_containers) {
            continue;
        }
        let mut best: Option<(usize, f32, ChangeKind)> = None;
        for (ib, eb) in added.iter().enumerate() {
            if used_b.contains(&ib) {
                continue;
            }
            // A method that became a property (or back) moving out of its
            // container into a new one: `SgNode.definition()` to
            // `symbols().definition`.
            let member_kinds = [EntryKind::Method, EntryKind::Property];
            let cross = eb.kind != ea.kind
                && member_kinds.contains(&ea.kind)
                && member_kinds.contains(&eb.kind)
                && eb.name == ea.name
                && eb.container.as_ref().is_some_and(|container| {
                    added_containers.contains(&(eb.module.clone(), container.clone()))
                        || !a.modules.contains(&eb.module)
                })
                && ea.container.as_ref().is_some_and(|container| {
                    !removed_containers.contains(&(ea.module.clone(), container.clone()))
                });
            if eb.kind != ea.kind && !cross {
                continue;
            }
            let kind = if eb.name == ea.name {
                ChangeKind::Moved
            } else if eb.module == ea.module && eb.container == ea.container {
                ChangeKind::Renamed
            } else {
                continue;
            };
            let score = if cross { 0.5 } else { likeness(ea, eb) };
            // Between equals, the module spelled alike (`codemod:ast-grep`
            // to `codemod:semantic`, not to `codemod/semantic`).
            let spelled = ea
                .module
                .chars()
                .zip(eb.module.chars())
                .take_while(|(x, y)| x == y)
                .count() as f32;
            let score_tied = score + spelled / 10_000.0;
            // A member moving between containers: only with the same
            // signature, not just the same common name.
            let threshold = match kind {
                ChangeKind::Moved if cross => 0.5,
                ChangeKind::Moved if ea.container.is_none() && eb.container.is_none() => 0.0,
                ChangeKind::Moved => 0.75,
                _ => 0.8,
            };
            if score < threshold {
                continue;
            }
            let better = match best {
                None => true,
                Some((_, best_score, best_kind)) => {
                    (kind == ChangeKind::Moved && best_kind != ChangeKind::Moved)
                        || (kind == best_kind && score_tied > best_score)
                }
            };
            if better {
                best = Some((ib, score_tied, kind));
            }
        }
        if let Some((ib, score, kind)) = best {
            // A member of a container that moved along with it is covered.
            used_b.insert(ib);
            paired_a.insert(ia);
            pairs.push((ia, ib, score, kind));
        }
    }
    let moved_containers: HashSet<(String, String)> = pairs
        .iter()
        .filter(|(ia, _, _, _)| removed[*ia].container.is_none())
        .map(|(ia, _, _, _)| (removed[*ia].module.clone(), removed[*ia].path.clone()))
        .collect();
    for (ia, ib, score, kind) in pairs {
        let (ea, eb) = (removed[ia], added[ib]);
        if ea.container.is_some() && in_gone_container(ea, &moved_containers) {
            continue;
        }
        let description = match kind {
            ChangeKind::Moved if ea.module != eb.module && ea.path == eb.path => format!(
                "`{}` moved from `{}` to `{}`",
                ea.path, ea.module, eb.module
            ),
            ChangeKind::Moved => format!(
                "`{}` ({}) moved to `{}` ({})",
                ea.path, ea.module, eb.path, eb.module
            ),
            _ => format!("`{}` renamed to `{}` in `{}`", ea.path, eb.path, ea.module),
        };
        let score = (score * 100.0).floor() / 100.0;
        let mut moved = change(
            kind,
            !ea.implicit,
            Some(ea),
            Some(eb),
            description,
            Vec::new(),
            Some(score),
        );
        if ea.kind != eb.kind {
            moved.description = format!("{}, now `{}`", moved.description, eb.signature);
        }
        // The signature can differ too: its details go on the move.
        if let Some(changed) = differ
            .compare(ea, eb)
            .filter(|changed| changed.kind != ChangeKind::Moved && ea.kind == eb.kind)
        {
            moved.description = format!(
                "{}; {}",
                moved.description,
                changed
                    .details
                    .iter()
                    .map(|detail| detail.description.as_str())
                    .collect::<Vec<_>>()
                    .join("; ")
            );
            moved.details = changed.details;
        }
        differ.changes.push(moved);
    }
    added = added
        .into_iter()
        .enumerate()
        .filter(|(ib, _)| !used_b.contains(ib))
        .map(|(_, entry)| entry)
        .collect();

    // 4. The rest. A declaration another of its modules moved moved
    // through this one too (`codemod:ast-grep` and `codemod/main` export
    // the same `DefinitionKind`).
    let moved_decls: HashMap<(String, u32, String), usize> = differ
        .changes
        .iter()
        .enumerate()
        .filter(|(_, change)| {
            change.breaking && matches!(change.kind, ChangeKind::Moved | ChangeKind::Renamed)
        })
        .filter_map(|(index, change)| {
            change
                .from
                .as_ref()
                .map(|from| ((from.file.clone(), from.line, from.symbol.clone()), index))
        })
        .collect();
    let mut also_moved: Vec<(usize, String)> = Vec::new();
    for (ia, entry) in removed.iter().enumerate() {
        if paired_a.contains(&ia)
            || in_gone_container(entry, &removed_containers)
            || in_gone_container(entry, &moved_containers)
        {
            continue;
        }
        if let Some(&index) = moved_decls.get(&(entry.file.clone(), entry.line, entry.path.clone()))
        {
            also_moved.push((index, entry.module.clone()));
            paired_a.insert(ia);
        }
    }
    for (index, module) in also_moved {
        let modules = &mut differ.changes[index].modules;
        if !modules.contains(&module) {
            modules.insert(0, module);
        }
    }
    for (ia, entry) in removed.iter().enumerate() {
        if paired_a.contains(&ia)
            || in_gone_container(entry, &removed_containers)
            || in_gone_container(entry, &moved_containers)
        {
            continue;
        }
        let gone_module =
            !b.modules.contains(&entry.module) && !module_map.contains_key(&entry.module);
        let mut description = if gone_module {
            format!("`{}` removed with module `{}`", entry.path, entry.module)
        } else {
            format!(
                "`{}` ({}) removed from `{}`",
                entry.path,
                kind_name(entry.kind),
                entry.module
            )
        };
        if entry.implicit {
            description.push_str(
                " (it had no `export`: exported only because declaration files export everything)",
            );
        }
        differ.changes.push(change(
            ChangeKind::Removed,
            !entry.implicit,
            Some(entry),
            None,
            description,
            Vec::new(),
            None,
        ));
    }
    for entry in &added {
        if in_gone_container(entry, &added_containers) {
            continue;
        }
        // A member added to an input type must be passed by every caller
        // when it is required.
        let role = role_of(&differ.roles_b, entry);
        let in_class = entry.container.as_ref().is_some_and(|container| {
            b.entries.iter().any(|other| {
                other.module == entry.module
                    && &other.path == container
                    && other.kind == EntryKind::Class
            })
        });
        let breaking = entry.container.is_some()
            && !in_class
            && matches!(entry.kind, EntryKind::Property | EntryKind::Method)
            && !entry.optional
            && role.input
            && !role.output;
        let description = format!(
            "`{}` ({}) added to `{}`{}",
            entry.path,
            kind_name(entry.kind),
            entry.module,
            if breaking {
                ", required in a type the API takes"
            } else {
                ""
            }
        );
        differ.changes.push(change(
            ChangeKind::Added,
            breaking,
            None,
            Some(entry),
            description,
            Vec::new(),
            None,
        ));
    }

    // The same declaration through several modules (`codemod:ai` and
    // `codemod/ai`): one change.
    let mut merged: Vec<ApiChange> = Vec::new();
    let mut at: HashMap<(ChangeKind, bool, String, String, String, String), usize> = HashMap::new();
    for change in module_changes.into_iter().chain(differ.changes) {
        let place = |side: &Option<Side>| {
            side.as_ref()
                .map(|side| format!("{}:{}:{}", side.file, side.line, side.symbol))
                .unwrap_or_default()
        };
        let key = (
            change.kind,
            change.breaking,
            change.symbol.clone(),
            place(&change.from),
            place(&change.to),
            if change.from.is_none() && change.to.is_none() {
                change.modules.join(",")
            } else {
                String::new()
            },
        );
        match at.get(&key) {
            Some(&index) => {
                for module in change.modules {
                    if !merged[index].modules.contains(&module) {
                        merged[index].modules.push(module);
                    }
                }
            }
            None => {
                at.insert(key, merged.len());
                merged.push(change);
            }
        }
    }
    merged.sort_by(|x, y| (!x.breaking, x.kind, &x.symbol).cmp(&(!y.breaking, y.kind, &y.symbol)));
    let mut summary = Summary::default();
    for change in &merged {
        summary.total += 1;
        if change.breaking {
            summary.breaking += 1;
            if !change.experimental {
                summary.breaking_stable += 1;
            }
        } else {
            summary.non_breaking += 1;
        }
        *summary
            .by_kind
            .entry(
                serde_json::to_value(change.kind)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default(),
            )
            .or_default() += 1;
    }
    ApiDiff {
        from: RefInfo {
            modules: a.modules.len(),
            entries: a.entries.len(),
            ..RefInfo::default()
        },
        to: RefInfo {
            modules: b.modules.len(),
            entries: b.entries.len(),
            ..RefInfo::default()
        },
        summary,
        changes: merged,
    }
}

fn kind_name(kind: EntryKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}
