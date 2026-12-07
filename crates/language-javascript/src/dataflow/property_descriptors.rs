//! Own properties installed on local object literals or by class constructors.
//! A literal descriptor tells us the member's value even without a field declaration.

use super::*;

struct Definition<'b, 'a> {
    target: &'b Expression<'a>,
    name: &'b str,
    value: &'b Expression<'a>,
    getter: bool,
    configurable: bool,
}

impl<'s, 'a> Builder<'s, 'a> {
    pub(super) fn collect_property_descriptors(&mut self) {
        let nodes = self.semantic.nodes();
        let scoping = self.semantic.scoping();
        // A local function called directly from a constructor with `this`
        // installs on that class, not on every object passed to the helper.
        let mut initializers = FxHashMap::<(SymbolId, usize), Vec<u32>>::default();
        let mut definitions = Vec::new();
        for node in nodes.iter() {
            let AstKind::CallExpression(call) = node.kind() else {
                continue;
            };
            if let Some(definition) = self.property_definition(call) {
                definitions.push((node.id(), definition));
                continue;
            }
            let Some(class) = self.constructor_class(node.id()) else {
                continue;
            };
            let Expression::Identifier(callee) = call.callee.get_inner_expression() else {
                continue;
            };
            let Some(symbol) = scoping.get_reference(callee.reference_id()).symbol_id() else {
                continue;
            };
            if call.optional
                || !self.local_initializer(symbol)
                || call.arguments.iter().any(Argument::is_spread)
            {
                continue;
            }
            for (index, argument) in call.arguments.iter().enumerate() {
                if matches!(
                    argument
                        .as_expression()
                        .map(Expression::get_inner_expression),
                    Some(Expression::ThisExpression(_))
                ) {
                    initializers.entry((symbol, index)).or_default().push(class);
                }
            }
        }

        for (site, definition) in definitions {
            let owners = if let Some(object) = self.local_descriptor_object(definition.target) {
                vec![self.node(object)]
            } else {
                match definition.target {
                    Expression::ThisExpression(_) => {
                        self.constructor_class(site).into_iter().collect()
                    }
                    Expression::Identifier(target) => self
                        .initializer_parameter(site, target)
                        .and_then(|key| initializers.get(&key).cloned())
                        .unwrap_or_default(),
                    _ => Vec::new(),
                }
            };
            let values = self.descriptor_values(&definition);
            if owners.is_empty() {
                // A descriptor on a plain parameter is a store on the
                // caller's object, not a property of all matching parameters.
                // Reuse the shared-allocation index, and don't infer an
                // effect from configurable descriptors on an unknown target.
                if definition.getter
                    && !definition.configurable
                    && matches!(definition.target, Expression::Identifier(target)
                        if self.binding_of(target).is_some_and(|binding|
                            self.flow.nodes[binding as usize].kind == FlowNodeKind::Parameter))
                {
                    for value in values {
                        self.note_binding_store(definition.target, definition.name, value);
                    }
                }
                continue;
            }
            let name = self.intern(definition.name);
            for owner in owners {
                self.flow
                    .descriptor_values
                    .entry(owner)
                    .or_default()
                    .extend(values.iter().map(|&value| (name.clone(), value)));
            }
        }
    }

    /// Only attach a descriptor to a concrete allocation. A parameter,
    /// reassigned binding or member expression doesn't identify one.
    fn local_descriptor_object(&self, mut target: &Expression<'a>) -> Option<Span> {
        let scoping = self.semantic.scoping();
        let mut seen = FxHashSet::default();
        loop {
            match target.get_inner_expression() {
                Expression::ObjectExpression(object) => return Some(object.span),
                Expression::Identifier(ident) => {
                    let symbol = scoping.get_reference(ident.reference_id()).symbol_id()?;
                    if !seen.insert(symbol)
                        || scoping
                            .get_resolved_references(symbol)
                            .any(|r| r.is_write())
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
                    if !decl
                        .id
                        .get_binding_identifier()
                        .is_some_and(|i| i.symbol_id() == symbol)
                    {
                        return None;
                    }
                    target = decl.init.as_ref()?;
                }
                _ => return None,
            }
        }
    }

    fn property_definition<'b>(&self, call: &'b CallExpression<'a>) -> Option<Definition<'b, 'a>> {
        let Expression::StaticMemberExpression(member) = call.callee.get_inner_expression() else {
            return None;
        };
        if call.optional
            || member.optional
            || member.property.name != "defineProperty"
            || !self.is_global(&member.object, "Object")
        {
            return None;
        }
        let [target, key, descriptor] = call.arguments.as_slice() else {
            return None;
        };
        let target = target.as_expression()?.get_inner_expression();
        let Expression::StringLiteral(key) = key.as_expression()?.get_inner_expression() else {
            return None;
        };
        let Expression::ObjectExpression(descriptor) =
            descriptor.as_expression()?.get_inner_expression()
        else {
            return None;
        };
        let mut contents = None;
        let mut configurable = false;
        let mut keys = FxHashSet::default();
        for property in &descriptor.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                return None;
            };
            if property.computed || property.kind != PropertyKind::Init {
                return None;
            }
            let name = property.key.static_name()?;
            if !keys.insert(name.clone()) {
                return None;
            }
            match name.as_ref() {
                "get" | "value" if contents.is_none() => {
                    contents = Some((&property.value, name == "get"));
                }
                "configurable" => {
                    let Expression::BooleanLiteral(value) = property.value.get_inner_expression()
                    else {
                        return None;
                    };
                    configurable = value.value;
                }
                "enumerable" | "writable" | "set" => {}
                _ => return None,
            }
        }
        let (value, getter) = contents?;
        if (getter && keys.contains("writable")) || (!getter && keys.contains("set")) {
            return None;
        }
        Some(Definition {
            target,
            name: key.value.as_str(),
            value: value.get_inner_expression(),
            getter,
            configurable,
        })
    }

    fn constructor_class(&self, site: NodeId) -> Option<u32> {
        let function = self.enclosing_fn(site)?;
        let id = self.fn_ast[function as usize];
        matches!(
            self.semantic.nodes().parent_kind(id),
            AstKind::MethodDefinition(method) if method.kind == MethodDefinitionKind::Constructor
        )
        .then_some(self.flow.functions[function as usize].class_node)
        .flatten()
    }

    fn local_initializer(&self, symbol: SymbolId) -> bool {
        let scoping = self.semantic.scoping();
        matches!(
            self.semantic.nodes().kind(scoping.symbol_declaration(symbol)),
            AstKind::Function(function) if function.id.is_some() && !function.r#async && !function.generator
        ) && !scoping
            .get_resolved_references(symbol)
            .any(|reference| reference.is_write())
    }

    fn initializer_parameter(
        &self,
        site: NodeId,
        target: &IdentifierReference<'a>,
    ) -> Option<(SymbolId, usize)> {
        let enclosing = self.enclosing_fn(site)?;
        let AstKind::Function(function) =
            self.semantic.nodes().kind(self.fn_ast[enclosing as usize])
        else {
            return None;
        };
        let scoping = self.semantic.scoping();
        let target = scoping.get_reference(target.reference_id()).symbol_id()?;
        if scoping
            .get_resolved_references(target)
            .any(|reference| reference.is_write())
        {
            return None;
        }
        let position = function.params.items.iter().position(|param| {
            param
                .pattern
                .get_binding_identifier()
                .is_some_and(|ident| ident.symbol_id() == target)
        })?;
        Some((function.id.as_ref()?.symbol_id(), position))
    }

    fn descriptor_values(&mut self, definition: &Definition<'_, 'a>) -> Vec<u32> {
        if !definition.getter {
            return vec![self.node(definition.value.span())];
        }
        let (span, lazy) = match definition.value {
            Expression::FunctionExpression(getter) if !getter.r#async && !getter.generator => (
                getter.span,
                definition
                    .configurable
                    .then(|| self.lazy_getter_value(getter.body.as_deref()?, definition.name))
                    .flatten(),
            ),
            Expression::ArrowFunctionExpression(getter) if !getter.r#async => {
                (getter.span, self.lazy_local_getter_value(&getter.body))
            }
            _ => return Vec::new(),
        };
        let node = self.node(span);
        let mut values: Vec<_> = self.in_edges[node as usize]
            .iter()
            .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
            .map(|(source, _)| *source)
            .collect();
        if let Some((read, value)) = lazy {
            let read = self.node(read);
            values.retain(|source| *source != read);
            values.push(self.node(value));
        }
        values
    }

    /// A closed-over, initially empty cache with exactly one write:
    /// `cache ??= build(); return cache`. Other initialization or rebinding
    /// would make the returned value ambiguous.
    fn lazy_local_getter_value(&self, body: &FunctionBody<'a>) -> Option<(Span, Span)> {
        let [Statement::ExpressionStatement(store), Statement::ReturnStatement(ret)] =
            body.statements.as_slice()
        else {
            return None;
        };
        let Expression::AssignmentExpression(store) = store.expression.get_inner_expression()
        else {
            return None;
        };
        if !matches!(
            store.operator,
            AssignmentOperator::LogicalNullish | AssignmentOperator::LogicalOr
        ) {
            return None;
        }
        let AssignmentTarget::AssignmentTargetIdentifier(target) = &store.left else {
            return None;
        };
        let argument = ret.argument.as_ref()?;
        let Expression::Identifier(read) = argument.get_inner_expression() else {
            return None;
        };
        let scoping = self.semantic.scoping();
        let symbol = scoping.get_reference(target.reference_id()).symbol_id()?;
        if scoping.get_reference(read.reference_id()).symbol_id()? != symbol
            || scoping
                .get_resolved_references(symbol)
                .filter(|reference| reference.is_write())
                .count()
                != 1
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
        (decl.init.is_none()
            && decl.span.end <= body.span.start
            && decl.id.get_binding_identifier().is_some())
        .then_some((argument.span(), store.right.span()))
    }

    /// A configurable getter can replace itself with a data property:
    /// `Object.defineProperty(this, "p", { value }); return this.p`.
    /// Use the value at that matching return, not the recursive read.
    fn lazy_getter_value(&self, body: &FunctionBody<'a>, name: &str) -> Option<(Span, Span)> {
        let [.., Statement::ExpressionStatement(store), Statement::ReturnStatement(ret)] =
            body.statements.as_slice()
        else {
            return None;
        };
        let Expression::CallExpression(call) = store.expression.get_inner_expression() else {
            return None;
        };
        let store = self.property_definition(call)?;
        let argument = ret.argument.as_ref()?;
        let Expression::StaticMemberExpression(read) = argument.get_inner_expression() else {
            return None;
        };
        (!store.getter
            && matches!(store.target, Expression::ThisExpression(_))
            && store.name == name
            && !read.optional
            && matches!(
                read.object.get_inner_expression(),
                Expression::ThisExpression(_)
            )
            && read.property.name == name)
            .then(|| (argument.span(), store.value.span()))
    }
}
