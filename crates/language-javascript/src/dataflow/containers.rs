//! Key-insensitive flow within an identified container slot. Build the
//! store/read lists once, not by scanning the workspace on each hop.

use super::{Builder, ContainerSlot};
use oxc::ast::{ast::*, AstKind};
use oxc::semantic::NodeId;
use oxc::span::{GetSpan, Span};
use rustc_hash::FxHashMap;

#[derive(PartialEq, Eq, Hash)]
enum Slot {
    Binding(u32),
    // Like property flow, `this` fields are abstracted by their class,
    // not by individual runtime instances. Static fields are separate.
    Field {
        owner: u32,
        is_static: bool,
        private: bool,
        name: String,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Container {
    Map,
    Set,
    Array,
    Object,
}

struct Candidate {
    kind: Container,
    /// The sole assignment initializing an otherwise empty field, if any.
    init_write: Option<Span>,
    escaped: bool,
    reads: Vec<u32>,
    stores: Vec<u32>,
}

impl<'s, 'a> Builder<'s, 'a> {
    pub(super) fn collect_containers(&mut self) {
        let nodes = self.semantic.nodes();
        let mut slots = FxHashMap::<Slot, Candidate>::default();
        for node in nodes.iter() {
            let (slot, init, init_write) = match node.kind() {
                AstKind::VariableDeclarator(decl) => {
                    let (BindingPatternKind::BindingIdentifier(ident), Some(init)) =
                        (&decl.id.kind, &decl.init)
                    else {
                        continue;
                    };
                    // An exported variable may be used by unknown code.
                    let parent = nodes.parent_id(node.id());
                    if matches!(nodes.parent_kind(parent), AstKind::ExportNamedDeclaration(_)) {
                        continue;
                    }
                    let Some(binding) = self.binding_for_symbol(ident.symbol_id()) else {
                        continue;
                    };
                    (Slot::Binding(binding), init, None)
                }
                AstKind::PropertyDefinition(field) if !field.computed => {
                    let (Some(init), Some(owner)) = (&field.value, self.member_class(node.id())) else {
                        continue;
                    };
                    let (name, private) = match &field.key {
                        PropertyKey::PrivateIdentifier(key) => (key.name.to_string(), true),
                        key => {
                            let Some(name) = key.static_name() else { continue; };
                            (name.to_string(), false)
                        }
                    };
                    (Slot::Field { owner, is_static: field.r#static, private, name }, init, None)
                }
                AstKind::AssignmentExpression(assign)
                    if matches!(
                        assign.operator,
                        AssignmentOperator::LogicalOr | AssignmentOperator::LogicalNullish
                    ) || (assign.operator == AssignmentOperator::Assign
                        && self.enclosing_fn(node.id()).is_some_and(|f| {
                            matches!(nodes.parent_kind(self.fn_ast[f as usize]),
                                AstKind::MethodDefinition(m) if m.kind == MethodDefinitionKind::Constructor)
                        })) =>
                {
                    let (object, name, private) = match &assign.left {
                        AssignmentTarget::StaticMemberExpression(m) => {
                            (&m.object, m.property.name.as_str(), false)
                        }
                        AssignmentTarget::PrivateFieldExpression(m) => {
                            (&m.object, m.field.name.as_str(), true)
                        }
                        _ => continue,
                    };
                    let Some(slot) = self.this_slot(node.id(), object, name, private) else {
                        continue;
                    };
                    (slot, &assign.right, Some(assign.left.span()))
                }
                _ => continue,
            };
            let Some(kind) = self.container_kind(init) else {
                continue;
            };
            slots
                .entry(slot)
                .and_modify(|slot| slot.escaped = true)
                .or_insert(Candidate {
                    kind,
                    init_write,
                    escaped: false,
                    reads: Vec::new(),
                    stores: Vec::new(),
                });
        }
        if slots.is_empty() {
            return;
        }

        for node in nodes.iter() {
            let mut at = node.id();
            let slot = match node.kind() {
                AstKind::IdentifierReference(ident) => self.binding_of(ident).map(Slot::Binding),
                AstKind::StaticMemberExpression(m) => {
                    self.this_slot(at, &m.object, m.property.name.as_str(), false)
                }
                AstKind::PrivateFieldExpression(m) => {
                    self.this_slot(at, &m.object, m.field.name.as_str(), true)
                }
                AstKind::ComputedMemberExpression(m) => m
                    .static_property_name()
                    .and_then(|name| self.this_slot(at, &m.object, &name, false)),
                _ => None,
            };
            let Some(candidate) = slot.as_ref().and_then(|key| slots.get_mut(key)) else {
                continue;
            };
            let span = node.kind().span();
            if candidate.escaped || candidate.init_write == Some(span) {
                continue;
            }
            while matches!(
                nodes.parent_kind(at),
                AstKind::ParenthesizedExpression(_)
                    | AstKind::TSAsExpression(_)
                    | AstKind::TSNonNullExpression(_)
                    | AstKind::TSSatisfiesExpression(_)
                    | AstKind::TSTypeAssertion(_)
            ) {
                at = nodes.parent_id(at);
            }
            let span = nodes.kind(at).span();
            let parent = nodes.parent_id(at);
            let handled = match nodes.kind(parent) {
                AstKind::ComputedMemberExpression(m)
                    if m.object.span() == span
                        && matches!(candidate.kind, Container::Array | Container::Object) =>
                {
                    match nodes.parent_kind(parent) {
                        AstKind::AssignmentExpression(a) if a.left.span() == m.span => {
                            if a.operator == AssignmentOperator::Assign {
                                candidate.stores.push(self.node(a.right.span()));
                                true
                            } else {
                                false
                            }
                        }
                        // An opaque method gets the container as `this`.
                        AstKind::CallExpression(c) if c.callee.span() == m.span => false,
                        _ => {
                            candidate.reads.push(self.node(m.span));
                            true
                        }
                    }
                }
                AstKind::StaticMemberExpression(m) if m.object.span() == span => {
                    self.container_method(candidate, parent, m.property.name.as_str())
                }
                AstKind::ForOfStatement(f)
                    if f.right.span() == span
                        && matches!(candidate.kind, Container::Array | Container::Set) =>
                {
                    // The ordinary Element edge continues to the loop binding.
                    candidate.reads.push(self.node(span));
                    true
                }
                _ => false,
            };
            // Don't guess through aliases, unknown calls, or replacements.
            candidate.escaped = !handled;
        }

        for mut slot in slots.into_values() {
            if slot.escaped || slot.reads.is_empty() || slot.stores.is_empty() {
                continue;
            }
            slot.reads.sort_unstable();
            slot.reads.dedup();
            slot.stores.sort_unstable();
            slot.stores.dedup();
            let index = self.flow.container_slots.len() as u32;
            for (nodes, store) in [(&slot.reads, false), (&slot.stores, true)] {
                for &node in nodes {
                    self.flow
                        .container_sites
                        .entry(node)
                        .or_default()
                        .push((index, store));
                }
            }
            self.flow.container_slots.push(ContainerSlot {
                reads: slot.reads,
                stores: slot.stores,
            });
        }
    }

    fn this_slot(
        &mut self,
        at: NodeId,
        object: &Expression<'a>,
        name: &str,
        private: bool,
    ) -> Option<Slot> {
        let object = object.get_inner_expression();
        if !matches!(object, Expression::ThisExpression(_)) {
            return None;
        }
        let (owner, is_static) = self.class_this(at, object.span())?;
        Some(Slot::Field {
            owner,
            is_static,
            private,
            name: name.to_owned(),
        })
    }

    fn container_kind(&self, init: &Expression<'a>) -> Option<Container> {
        match init.get_inner_expression() {
            Expression::ArrayExpression(_) => Some(Container::Array),
            Expression::ObjectExpression(_) => Some(Container::Object),
            Expression::NewExpression(new) => {
                let callee = new.callee.get_inner_expression();
                if self.is_global(callee, "Map") || self.is_global(callee, "WeakMap") {
                    Some(Container::Map)
                } else if self.is_global(callee, "Set") {
                    Some(Container::Set)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn container_method(&mut self, slot: &mut Candidate, member: NodeId, name: &str) -> bool {
        let nodes = self.semantic.nodes();
        let call_id = nodes.parent_id(member);
        let AstKind::CallExpression(call) = nodes.kind(call_id) else {
            // Non-call use of a method may overwrite it or alias a function.
            return false;
        };
        if call.callee.span() != nodes.kind(member).span() {
            return false;
        }
        use Container::*;
        match (slot.kind, name) {
            (Map, "set") | (Set, "add") => {
                // Chainable methods return the container itself. Only track
                // a standalone mutation; otherwise the result is an alias.
                if !matches!(nodes.parent_kind(call_id), AstKind::ExpressionStatement(_)) {
                    return false;
                }
                let pos = usize::from(slot.kind == Map);
                if call.arguments.len() != pos + 1
                    || call.arguments.iter().any(|a| a.as_expression().is_none())
                {
                    return false;
                }
                slot.stores.push(self.node(call.arguments[pos].span()));
            }
            (Array, "push") => {
                if call.arguments.iter().any(|a| a.as_expression().is_none()) {
                    return false;
                }
                slot.stores
                    .extend(call.arguments.iter().map(|a| self.node(a.span())));
            }
            (Map, "get") | (Array, "find" | "findLast" | "at") => {
                slot.reads.push(self.node(call.span));
            }
            (Array | Set, "values") => {
                if !matches!(nodes.parent_kind(call_id),
                    AstKind::ForOfStatement(f) if f.right.span() == call.span)
                {
                    return false;
                }
                slot.reads.push(self.node(call.span));
            }
            (Map | Set, "has" | "delete" | "clear") => {}
            _ => return false,
        }
        true
    }
}
