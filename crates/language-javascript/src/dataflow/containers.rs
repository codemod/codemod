//! Key-insensitive flow within an identified container slot. Build the
//! store/read lists once, not by scanning the workspace on each hop.

use super::{range_of, Builder, ContainerSlot, FileFlow};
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
    registry: Option<Registry>,
}

/// The extra evidence needed to follow a container read into a call target.
/// Track only fresh local bindings, not class slots or an aliased registry.
struct Registry {
    block: NodeId,
    init_end: u32,
    valid: bool,
    has_write: bool,
    events: Vec<(u32, RegistryEvent)>,
}

enum RegistryEvent {
    Write(RegistryKey, u32),
    ForgetKey(RegistryKey),
    Forget,
    Read {
        key: Option<RegistryKey>,
        node: u32,
        local: bool,
        member_call: Option<Span>,
    },
}

#[derive(PartialEq, Eq, Hash)]
enum RegistryKey {
    String(String),
    Number(u64),
    Boolean(bool),
    Null,
}

fn registry_key(expr: &Expression<'_>, kind: Container) -> Option<RegistryKey> {
    match expr.get_inner_expression() {
        Expression::StringLiteral(literal) => Some(RegistryKey::String(literal.value.to_string())),
        Expression::NumericLiteral(literal) if kind == Container::Map => {
            Some(RegistryKey::Number(literal.value.to_bits()))
        }
        Expression::NumericLiteral(literal)
            if literal.value.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&literal.value) =>
        {
            Some(RegistryKey::String((literal.value as u32).to_string()))
        }
        Expression::BooleanLiteral(literal) if kind == Container::Map => {
            Some(RegistryKey::Boolean(literal.value))
        }
        Expression::NullLiteral(_) if kind == Container::Map => Some(RegistryKey::Null),
        _ => None,
    }
}

impl Registry {
    fn write(&mut self, span: Span, key: Option<RegistryKey>, value: u32, unconditional: bool) {
        self.has_write = true;
        if unconditional {
            self.events.push((
                span.end,
                key.map_or(RegistryEvent::Forget, |key| {
                    RegistryEvent::Write(key, value)
                }),
            ));
        } else {
            self.valid = false;
        }
    }

    fn finish(mut self, flow: &mut FileFlow, kind: Container) {
        // Leave ordinary object property resolution alone if this object
        // was never populated as a registry.
        if kind == Container::Object && !self.has_write {
            return;
        }
        self.events.sort_unstable_by_key(|(at, event)| {
            // If a write ends exactly where a read starts, apply it first.
            (*at, matches!(event, RegistryEvent::Read { .. }))
        });
        let mut stored = FxHashMap::default();
        for (_, event) in self.events {
            match event {
                RegistryEvent::Write(key, value) => {
                    stored.insert(key, value);
                }
                RegistryEvent::ForgetKey(key) => {
                    stored.remove(&key);
                }
                RegistryEvent::Forget => stored.clear(),
                RegistryEvent::Read {
                    key,
                    node,
                    local,
                    member_call,
                } => {
                    let value = key
                        .filter(|_| self.valid && local)
                        .and_then(|key| stored.get(&key).copied());
                    flow.registry_reads.insert(node, value);
                    if let Some(call) = member_call {
                        flow.registry_member_calls.insert(range_of(call), node);
                    }
                }
            }
        }
    }
}

impl<'s, 'a> Builder<'s, 'a> {
    pub(super) fn computed_key(&self, member: &ComputedMemberExpression<'a>) -> Option<String> {
        member
            .static_property_name()
            .map(|name| name.to_string())
            .or_else(
                || match self.registry_key(&member.expression, Container::Object)? {
                    RegistryKey::String(name) => Some(name),
                    _ => None,
                },
            )
    }

    // A primitive key does not change through an immutable lexical alias.
    // Do not enumerate values for a parameter or an arbitrary expression.
    fn registry_key(&self, expr: &Expression<'a>, kind: Container) -> Option<RegistryKey> {
        let scoping = self.semantic.scoping();
        let mut expr = expr;
        for _ in 0..8 {
            if let Some(key) = registry_key(expr, kind) {
                return Some(key);
            }
            let Expression::Identifier(ident) = expr.get_inner_expression() else {
                return None;
            };
            let symbol = scoping.get_reference(ident.reference_id()).symbol_id()?;
            if !scoping
                .symbol_flags(symbol)
                .contains(super::SymbolFlags::ConstVariable)
            {
                return None;
            }
            let AstKind::VariableDeclarator(decl) = self
                .semantic
                .nodes()
                .kind(scoping.symbol_declaration(symbol))
            else {
                return None;
            };
            if !matches!(&decl.id.kind, BindingPatternKind::BindingIdentifier(_))
                || decl.span.end > ident.span.start
            {
                return None;
            }
            expr = decl.init.as_ref()?;
        }
        None
    }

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
            let registry = if matches!(slot, Slot::Binding(_)) {
                self.local_registry(node.id(), init)
            } else {
                None
            };
            slots
                .entry(slot)
                .and_modify(|slot| {
                    slot.escaped = true;
                    slot.registry = None;
                })
                .or_insert(Candidate {
                    kind,
                    init_write,
                    escaped: false,
                    reads: Vec::new(),
                    stores: Vec::new(),
                    registry,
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
            if candidate.init_write == Some(span)
                || (candidate.escaped && candidate.registry.is_none())
            {
                continue;
            }
            at = self.registry_outer_expression(at);
            let span = nodes.kind(at).span();
            let parent = nodes.parent_id(at);
            if let Some(registry) = &mut candidate.registry {
                if !self.registry_use(registry, candidate.kind, at) {
                    registry.valid = false;
                }
            }
            if candidate.escaped {
                continue;
            }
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
            if let Some(registry) = slot.registry.take() {
                registry.finish(&mut self.flow, slot.kind);
            }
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

    fn local_registry(&mut self, declarator: NodeId, init: &Expression<'a>) -> Option<Registry> {
        let nodes = self.semantic.nodes();
        let decl = nodes.parent_id(declarator);
        let block = nodes.parent_id(decl);
        if !self.is_registry_block(block) {
            return None;
        }
        let mut events = Vec::new();
        match init.get_inner_expression() {
            Expression::ObjectExpression(object) => {
                for property in &object.properties {
                    let ObjectPropertyKind::ObjectProperty(property) = property else {
                        return None;
                    };
                    let key = property.key.static_name()?;
                    if property.computed
                        || property.kind != PropertyKind::Init
                        || key == "__proto__"
                    {
                        return None;
                    }
                    events.push((
                        property.span.end,
                        RegistryEvent::Write(
                            RegistryKey::String(key.to_string()),
                            self.node(property.value.span()),
                        ),
                    ));
                }
            }
            Expression::NewExpression(new)
                if new.arguments.is_empty()
                    && self.is_global(new.callee.get_inner_expression(), "Map") => {}
            _ => return None,
        }
        Some(Registry {
            block,
            init_end: init.span().end,
            valid: true,
            has_write: false,
            events,
        })
    }

    fn is_registry_block(&self, node: NodeId) -> bool {
        matches!(
            self.semantic.nodes().kind(node),
            AstKind::Program(_) | AstKind::FunctionBody(_) | AstKind::BlockStatement(_)
        )
    }

    fn registry_outer_expression(&self, mut node: NodeId) -> NodeId {
        let nodes = self.semantic.nodes();
        while matches!(
            nodes.parent_kind(node),
            AstKind::ParenthesizedExpression(_)
                | AstKind::TSAsExpression(_)
                | AstKind::TSNonNullExpression(_)
                | AstKind::TSSatisfiesExpression(_)
                | AstKind::TSTypeAssertion(_)
        ) {
            node = nodes.parent_id(node);
        }
        node
    }

    fn registry_use(&mut self, registry: &mut Registry, kind: Container, receiver: NodeId) -> bool {
        let nodes = self.semantic.nodes();
        let receiver_span = nodes.kind(receiver).span();
        let member = nodes.parent_id(receiver);
        // Returning the object from its allocation block cannot change
        // earlier reads. Other escapes still invalidate the registry.
        if kind == Container::Object
            && nodes.parent_id(member) == registry.block
            && matches!(nodes.kind(member), AstKind::ReturnStatement(_))
        {
            return true;
        }
        // The presence guard reads a key without handing the object to
        // unknown code. The guard itself does not establish a receiver.
        if kind == Container::Object
            && matches!(nodes.kind(member), AstKind::BinaryExpression(binary)
                if binary.operator == BinaryOperator::In
                    && binary.right.span() == receiver_span
                    && matches!(binary.left.get_inner_expression(), Expression::StringLiteral(_)))
        {
            return true;
        }
        let key = match nodes.kind(member) {
            AstKind::StaticMemberExpression(m) if m.object.span() == receiver_span => {
                Some(RegistryKey::String(m.property.name.to_string()))
            }
            AstKind::ComputedMemberExpression(m) if m.object.span() == receiver_span => {
                self.registry_key(&m.expression, kind)
            }
            _ => return false, // Rebinding, aliasing or passing the registry away.
        };
        let outer = self.registry_outer_expression(member);
        let site = nodes.parent_id(outer);
        let member_span = nodes.kind(member).span();
        let outer_span = nodes.kind(outer).span();
        let block = registry.block;
        if receiver_span.start < registry.init_end {
            registry.valid = false;
        }
        let statement_in_block = |id| {
            let parent = nodes.parent_id(id);
            matches!(nodes.kind(parent), AstKind::ExpressionStatement(_))
                && nodes.parent_id(parent) == block
        };
        let (read, key, member_call) = match kind {
            Container::Map => {
                let (Some(RegistryKey::String(method)), AstKind::CallExpression(call)) =
                    (key, nodes.kind(site))
                else {
                    return false;
                };
                if call.callee.span() != outer_span {
                    return false;
                }
                match (method.as_str(), &call.arguments[..]) {
                    ("set", [key, value]) if value.as_expression().is_some() => {
                        let key = key
                            .as_expression()
                            .and_then(|key| self.registry_key(key, kind));
                        let unconditional = statement_in_block(site);
                        registry.write(call.span, key, self.node(value.span()), unconditional);
                        return true;
                    }
                    ("get", [key]) => (
                        site,
                        key.as_expression()
                            .and_then(|key| self.registry_key(key, kind)),
                        None,
                    ),
                    ("has", [_]) => return true,
                    ("clear", []) | ("delete", [_]) if statement_in_block(site) => {
                        registry.events.push((call.span.end, RegistryEvent::Forget));
                        return true;
                    }
                    _ => return false,
                }
            }
            Container::Object => match nodes.kind(site) {
                AstKind::AssignmentExpression(assign) if assign.left.span() == outer_span => {
                    let ordinary_key =
                        matches!(&key, Some(RegistryKey::String(name)) if name != "__proto__");
                    let simple = ordinary_key && assign.operator == AssignmentOperator::Assign;
                    let unconditional = simple && statement_in_block(site);
                    // A straight-line write in an if arm may not happen.
                    // Don't resolve later reads of this key, but the RHS
                    // itself still sees the old value. Loops and other
                    // constructs may revisit this write, so aren't handled.
                    if simple
                        && !unconditional
                        && matches!(nodes.parent_kind(site), AstKind::ExpressionStatement(_))
                        && self.registry_if_scope(nodes.parent_id(site), block)
                    {
                        registry.has_write = true;
                        registry
                            .events
                            .push((assign.span.end, RegistryEvent::ForgetKey(key.unwrap())));
                        return true;
                    }
                    registry.write(
                        assign.span,
                        key,
                        self.node(assign.right.span()),
                        unconditional,
                    );
                    return true;
                }
                AstKind::CallExpression(call) if call.callee.span() == outer_span => {
                    (member, key, Some(call.span))
                }
                _ => (member, key, None),
            },
            _ => return false,
        };
        let mut cursor = nodes.parent_id(read);
        // Nested function/class bodies can execute at a different time.
        while !self.is_registry_block(cursor) {
            match nodes.kind(cursor) {
                AstKind::ArrowFunctionExpression(_) | AstKind::Function(_) | AstKind::Class(_) => {
                    break;
                }
                // A non-simple write is not a read (including a nested
                // assignment target, `delete`, or an update).
                AstKind::AssignmentExpression(a)
                    if a.left.span().start <= member_span.start
                        && member_span.end <= a.left.span().end =>
                {
                    registry.has_write = true;
                    return false;
                }
                AstKind::UnaryExpression(u) if u.operator == UnaryOperator::Delete => {
                    registry.has_write = true;
                    return false;
                }
                AstKind::UpdateExpression(_)
                | AstKind::ForInStatement(_)
                | AstKind::ForOfStatement(_) => {
                    registry.has_write = true;
                    return false;
                }
                AstKind::TaggedTemplateExpression(_) => {
                    return false;
                }
                _ => {}
            }
            cursor = nodes.parent_id(cursor);
        }
        let local = cursor == block
            || (kind == Container::Object
                && self.is_registry_block(cursor)
                && self.registry_if_scope(cursor, block));
        let span = nodes.kind(read).span();
        registry.events.push((
            span.start,
            RegistryEvent::Read {
                key,
                node: self.node(span),
                local,
                member_call,
            },
        ));
        true
    }

    /// Is this statement nested in `block` only by non-repeating if arms?
    fn registry_if_scope(&self, mut cursor: NodeId, block: NodeId) -> bool {
        let nodes = self.semantic.nodes();
        loop {
            if cursor == block {
                return true;
            }
            let parent = nodes.parent_id(cursor);
            match nodes.kind(parent) {
                AstKind::IfStatement(branch) if nodes.kind(cursor).span() != branch.test.span() => {
                }
                AstKind::BlockStatement(_) | AstKind::FunctionBody(_) => {}
                _ => return false,
            }
            cursor = parent;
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
