//! Declared types, for call and member resolution: interfaces, type
//! aliases, type literals, function types, classes (with or without method
//! bodies), `declare function` signatures, and the types written on
//! bindings and function returns.
//!
//! Only what is written is recorded. A type the lookups cannot follow (a
//! keyword such as `any`, a type parameter, a global like `Promise`, a
//! conditional or mapped type, `ns.Type`) is left out, so they answer
//! nothing rather than guess.

use super::{range_of, Builder};
use language_core::{ByteRange, SymbolKind};
use language_flow::facts::{CallbackSignature, DeclaredType, TypeDecl, TypeMember, TypeName};
use oxc::ast::ast::*;
use oxc::ast::AstKind;
use oxc::semantic::{ReferenceId, SymbolFlags};
use oxc::span::{GetSpan, Span};

impl<'s, 'a> Builder<'s, 'a> {
    /// A signature's range without its trailing `;` or `,`, as syntax
    /// trees other than OXC's (tree-sitter's) see the signature node.
    fn signature_range(&self, span: Span) -> ByteRange {
        let text = self
            .source
            .get(span.start as usize..span.end as usize)
            .unwrap_or("");
        let trimmed = text.trim_end_matches([';', ',']).trim_end();
        ByteRange::new(span.start, span.start + trimmed.len() as u32)
    }

    /// Record the module's declared types. Runs after bindings are known.
    pub(super) fn collect_types(&mut self) {
        let nodes = self.semantic.nodes();
        // Named declarations first, so a member's type can name one written
        // further down the file.
        for node in nodes.iter() {
            match node.kind() {
                AstKind::TSInterfaceDeclaration(interface) => {
                    self.named_decl(&interface.id, interface.span, None);
                }
                AstKind::TSTypeAliasDeclaration(alias) => {
                    self.named_decl(&alias.id, alias.span, None);
                }
                AstKind::Class(class) => {
                    let class_node = self.node(class.span);
                    let decl = match &class.id {
                        Some(id) => self.named_decl(id, class.span, Some(class_node)),
                        None => self.push_decl(TypeDecl {
                            class_node: Some(class_node),
                            ..TypeDecl::new(range_of(class.span))
                        }),
                    };
                    self.flow.class_types.insert(class_node, decl);
                }
                _ => {}
            }
        }
        for node in nodes.iter() {
            match node.kind() {
                AstKind::TSInterfaceDeclaration(interface) => {
                    let Some(decl) = self.decl_of(&interface.id, interface.span) else {
                        continue;
                    };
                    let extends: Vec<TypeName> = interface
                        .extends
                        .iter()
                        .filter_map(|heritage| match &heritage.expression {
                            Expression::Identifier(ident) => {
                                self.type_names_of(ident.reference_id())
                            }
                            _ => None,
                        })
                        .flatten()
                        .collect();
                    self.flow.type_decls[decl as usize].extends = extends;
                    self.signatures(decl, &interface.body.body);
                }
                AstKind::TSTypeAliasDeclaration(alias) => {
                    let Some(decl) = self.decl_of(&alias.id, alias.span) else {
                        continue;
                    };
                    match &alias.type_annotation {
                        // `type A = { … }`, `type A = (t) => B`: the members
                        // and signatures are A's own.
                        TSType::TSTypeLiteral(literal) => self.signatures(decl, &literal.members),
                        TSType::TSFunctionType(function) => {
                            let ty = self.declared_type(&function.return_type.type_annotation);
                            self.flow.type_decls[decl as usize]
                                .calls
                                .push((range_of(function.span), ty));
                        }
                        TSType::TSConstructorType(constructor) => {
                            let ty = self.declared_type(&constructor.return_type.type_annotation);
                            self.flow.type_decls[decl as usize]
                                .constructs
                                .push((range_of(constructor.span), ty));
                        }
                        other => {
                            let ty = self.declared_type(other);
                            self.flow.type_decls[decl as usize].alias = Some(ty);
                        }
                    }
                }
                AstKind::Class(class) => {
                    let class_node = self.node(class.span);
                    if let Some(&decl) = self.flow.class_types.get(&class_node) {
                        self.class_members(decl, class);
                    }
                }
                AstKind::Function(function) => self.function_types(function),
                AstKind::ArrowFunctionExpression(arrow) => {
                    if let Some(ty) = arrow
                        .return_type
                        .as_ref()
                        .and_then(|ty| self.declared_type(&ty.type_annotation))
                    {
                        let value = self.node(arrow.span);
                        self.flow.return_types.insert(value, ty);
                    }
                }
                AstKind::VariableDeclarator(variable) => self.binding_type(&variable.id),
                AstKind::FormalParameter(parameter) => self.binding_type(&parameter.pattern),
                _ => {}
            }
        }
    }

    fn push_decl(&mut self, decl: TypeDecl) -> u32 {
        let index = self.flow.type_decls.len() as u32;
        self.flow.type_decls.push(decl);
        index
    }

    /// A declaration with a name. The name range is the symbol's, which is
    /// what an import of it resolves to.
    fn named_decl(&mut self, id: &BindingIdentifier<'a>, span: Span, class: Option<u32>) -> u32 {
        let name = self.intern(id.name.as_str());
        let decl = self.push_decl(TypeDecl {
            name: Some(name),
            name_range: Some(range_of(id.span)),
            class_node: class,
            ..TypeDecl::new(range_of(span))
        });
        self.type_symbols
            .entry(id.symbol_id())
            .or_default()
            .push((span.start, decl));
        decl
    }

    fn decl_of(&self, id: &BindingIdentifier<'a>, span: Span) -> Option<u32> {
        self.type_symbols
            .get(&id.symbol_id())?
            .iter()
            .find(|(start, _)| *start == span.start)
            .map(|(_, decl)| *decl)
    }

    /// The declarations a type name written at a reference stands for:
    /// a local interface, alias or class (every declaration of a merged
    /// interface), or an import. None for anything else.
    fn type_names_of(&self, reference: ReferenceId) -> Option<Vec<TypeName>> {
        let scoping = self.semantic.scoping();
        let symbol = scoping.get_reference(reference).symbol_id()?;
        let flags = scoping.symbol_flags(symbol);
        if flags.intersects(SymbolFlags::Class | SymbolFlags::Interface | SymbolFlags::TypeAlias) {
            let decls = self.type_symbols.get(&symbol)?;
            return Some(
                decls
                    .iter()
                    .map(|(_, decl)| TypeName::Local(*decl))
                    .collect(),
            );
        }
        let binding = self.binding_for_symbol(symbol)?;
        self.flow
            .imports
            .get(&binding)
            .filter(|import| !import.namespace)
            .map(|_| vec![TypeName::Import(binding)])
    }

    /// A written type as names the lookups can follow, or None.
    fn declared_type(&mut self, ty: &TSType<'a>) -> Option<DeclaredType> {
        let mut names = Vec::new();
        self.type_parts(ty, &mut names)?;
        (!names.is_empty()).then(|| names.into_boxed_slice())
    }

    fn type_parts(&mut self, ty: &TSType<'a>, out: &mut Vec<TypeName>) -> Option<()> {
        match ty {
            TSType::TSTypeReference(reference) => {
                let TSTypeName::IdentifierReference(ident) = &reference.type_name else {
                    return None;
                };
                out.extend(self.type_names_of(ident.reference_id())?);
            }
            TSType::TSUnionType(union) => {
                for part in &union.types {
                    // `T | null`, `T | undefined`: no members to find there.
                    if matches!(
                        part,
                        TSType::TSNullKeyword(_)
                            | TSType::TSUndefinedKeyword(_)
                            | TSType::TSVoidKeyword(_)
                    ) {
                        continue;
                    }
                    self.type_parts(part, out)?;
                }
            }
            TSType::TSParenthesizedType(inner) => self.type_parts(&inner.type_annotation, out)?,
            TSType::TSThisType(_) => out.push(TypeName::This),
            TSType::TSTypeLiteral(literal) => {
                let decl = self.push_decl(TypeDecl::new(range_of(literal.span)));
                self.signatures(decl, &literal.members);
                out.push(TypeName::Local(decl));
            }
            TSType::TSFunctionType(function) => {
                let returns = self.declared_type(&function.return_type.type_annotation);
                let decl = self.push_decl(TypeDecl {
                    calls: vec![(range_of(function.span), returns)],
                    ..TypeDecl::new(range_of(function.span))
                });
                out.push(TypeName::Local(decl));
            }
            TSType::TSConstructorType(constructor) => {
                let returns = self.declared_type(&constructor.return_type.type_annotation);
                let decl = self.push_decl(TypeDecl {
                    constructs: vec![(range_of(constructor.span), returns)],
                    ..TypeDecl::new(range_of(constructor.span))
                });
                out.push(TypeName::Local(decl));
            }
            _ => return None,
        }
        Some(())
    }

    fn annotation(&mut self, annotation: Option<&TSTypeAnnotation<'a>>) -> Option<DeclaredType> {
        self.declared_type(&annotation?.type_annotation)
    }

    /// An interface's or type literal's members and signatures.
    fn signatures(&mut self, decl: u32, signatures: &[TSSignature<'a>]) {
        for signature in signatures {
            match signature {
                TSSignature::TSPropertySignature(property) if !property.computed => {
                    let ty = self.annotation(property.type_annotation.as_deref());
                    self.member(
                        decl,
                        &property.key,
                        property.span,
                        SymbolKind::Property,
                        false,
                        ty,
                    );
                }
                TSSignature::TSMethodSignature(method) if !method.computed => {
                    let ty = self.annotation(method.return_type.as_deref());
                    let kind = match method.kind {
                        TSMethodSignatureKind::Method => SymbolKind::Method,
                        _ => SymbolKind::Property,
                    };
                    // A setter's "return type" is not the property's.
                    let ty = match method.kind {
                        TSMethodSignatureKind::Set => None,
                        _ => ty,
                    };
                    self.member(decl, &method.key, method.span, kind, false, ty);
                }
                TSSignature::TSCallSignatureDeclaration(call) => {
                    let ty = self.annotation(call.return_type.as_deref());
                    let range = self.signature_range(call.span);
                    self.flow.type_decls[decl as usize].calls.push((range, ty));
                }
                TSSignature::TSConstructSignatureDeclaration(construct) => {
                    let ty = self.annotation(construct.return_type.as_deref());
                    let range = self.signature_range(construct.span);
                    self.flow.type_decls[decl as usize]
                        .constructs
                        .push((range, ty));
                }
                _ => {}
            }
        }
    }

    /// A class's methods and fields, with their declared types, including
    /// methods with no body (`declare class`, a `.d.ts`, `abstract`).
    fn class_members(&mut self, decl: u32, class: &Class<'a>) {
        for (index, element) in class.body.body.iter().enumerate() {
            match element {
                ClassElement::MethodDefinition(method)
                    if method.kind != MethodDefinitionKind::Constructor && !method.computed =>
                {
                    let ty = match method.kind {
                        MethodDefinitionKind::Set => None,
                        _ => self.annotation(method.value.return_type.as_deref()),
                    };
                    let kind = match method.kind {
                        MethodDefinitionKind::Method => SymbolKind::Method,
                        _ => SymbolKind::Property,
                    };
                    self.member(decl, &method.key, method.span, kind, method.r#static, ty);
                    if kind == SymbolKind::Method && method.value.body.is_some() {
                        self.method_callbacks(method, &class.body.body[..index]);
                    }
                }
                ClassElement::PropertyDefinition(property) if !property.computed => {
                    let ty = self.annotation(property.type_annotation.as_deref());
                    self.member(
                        decl,
                        &property.key,
                        property.span,
                        SymbolKind::Property,
                        property.r#static,
                        ty,
                    );
                }
                _ => {}
            }
        }
    }

    fn method_callbacks(&mut self, method: &MethodDefinition<'a>, preceding: &[ClassElement<'a>]) {
        let name = method.key.static_name();
        if name.is_none() {
            return;
        }
        // TypeScript puts a method's overloads immediately before its body.
        // Do not use the (often wider) implementation signature in that case.
        let mut signatures = Vec::new();
        for element in preceding.iter().rev() {
            let ClassElement::MethodDefinition(overload) = element else {
                break;
            };
            if overload.value.body.is_some()
                || overload.computed
                || overload.r#static != method.r#static
                || overload.key.static_name() != name
            {
                break;
            }
            signatures.push(self.callback_signature(&overload.value.params));
        }
        if signatures.is_empty() {
            signatures.push(self.callback_signature(&method.value.params));
        }
        self.save_callbacks(method.value.span, signatures);
    }

    fn callback_signature(&mut self, params: &FormalParameters<'a>) -> CallbackSignature {
        let mut callbacks = Vec::new();
        for (index, param) in params.items.iter().enumerate() {
            let Some(annotation) = &param.pattern.type_annotation else {
                continue;
            };
            let mut ty = &annotation.type_annotation;
            while let TSType::TSParenthesizedType(inner) = ty {
                ty = &inner.type_annotation;
            }
            if let TSType::TSFunctionType(callback) = ty {
                let types = callback
                    .params
                    .items
                    .iter()
                    .map(|p| self.annotation(p.pattern.type_annotation.as_deref()))
                    .collect();
                callbacks.push((index, types));
            }
        }
        let min_args = params
            .items
            .iter()
            .rposition(|p| {
                !p.pattern.optional
                    && !matches!(&p.pattern.kind, BindingPatternKind::AssignmentPattern(_))
            })
            .map_or(0, |index| index + 1);
        CallbackSignature {
            min_args,
            max_args: if params.rest.is_some() {
                usize::MAX
            } else {
                params.items.len()
            },
            callbacks,
        }
    }

    fn save_callbacks(&mut self, span: Span, signatures: Vec<CallbackSignature>) {
        if signatures.iter().any(|s| !s.callbacks.is_empty()) {
            let node = self.node(span);
            self.flow.callback_signatures.insert(node, signatures);
        }
    }

    /// Add a member. A second signature of the same name is an overload: it
    /// stays one member, whose type is known only if every overload agrees.
    fn member(
        &mut self,
        decl: u32,
        key: &PropertyKey<'a>,
        span: Span,
        kind: SymbolKind,
        is_static: bool,
        ty: Option<DeclaredType>,
    ) {
        let Some(name) = key.static_name() else {
            return;
        };
        let name = self.intern(&name);
        let range = self.signature_range(span);
        let members = &mut self.flow.type_decls[decl as usize].members;
        if let Some(existing) = members
            .iter_mut()
            .find(|m| m.name == name && m.is_static == is_static)
        {
            if existing.ty != ty {
                existing.ty = None;
            }
            return;
        }
        members.push(TypeMember {
            name,
            name_range: range_of(key.span()),
            range,
            kind,
            is_static,
            ty,
        });
    }

    /// A function's declared return type. A function with no body (`declare
    /// function`, a `.d.ts` export, overload signatures with no
    /// implementation) has no value: its binding gets a function type made
    /// of its signatures instead.
    fn function_types(&mut self, function: &Function<'a>) {
        let returns = self.annotation(function.return_type.as_deref());
        if function.body.is_some() {
            if let Some(ty) = returns {
                let value = self.node(function.span);
                self.flow.return_types.insert(value, ty);
            }
            return;
        }
        let Some(id) = &function.id else {
            return;
        };
        let symbol = id.symbol_id();
        let scoping = self.semantic.scoping();
        let nodes = self.semantic.nodes();
        // Overload signatures of an implementation: the implementation is
        // the function.
        let declarations = std::iter::once(scoping.symbol_declaration(symbol)).chain(
            scoping
                .symbol_redeclarations(symbol)
                .iter()
                .map(|redeclaration| redeclaration.declaration),
        );
        let implemented = declarations
            .into_iter()
            .any(|declaration| matches!(nodes.kind(declaration), AstKind::Function(f) if f.body.is_some()));
        if implemented {
            return;
        }
        let Some(binding) = self.binding_for_symbol(symbol) else {
            return;
        };
        let call = (self.signature_range(function.span), returns);
        let existing = self
            .flow
            .value_types
            .get(&binding)
            .and_then(|ty| match ty.as_ref() {
                [TypeName::Local(decl)] => Some(*decl),
                _ => None,
            })
            .filter(|decl| self.flow.type_decls[*decl as usize].class_node.is_none());
        match existing {
            Some(decl) => self.flow.type_decls[decl as usize].calls.push(call),
            None => {
                let name = self.intern(id.name.as_str());
                let decl = self.push_decl(TypeDecl {
                    name: Some(name),
                    calls: vec![call],
                    ..TypeDecl::new(range_of(function.span))
                });
                self.flow
                    .value_types
                    .insert(binding, vec![TypeName::Local(decl)].into_boxed_slice());
            }
        }
    }

    /// `x: T`: the binding's declared type.
    fn binding_type(&mut self, pattern: &BindingPattern<'a>) {
        let Some(binding) = pattern
            .get_binding_identifier()
            .and_then(|id| self.binding_for_symbol(id.symbol_id()))
        else {
            return;
        };
        if let Some(ty) = self.annotation(pattern.type_annotation.as_deref()) {
            self.flow.value_types.insert(binding, ty);
        }
    }
}
