//! A local fallback for a class factory's result when ty can't resolve its member.
//! Let ty resolve the bindings; only fill in the result of a direct `return
//! cls(...)` or `return Self(...)`. This isn't a general return-type inference.

use crate::db::PythonSemanticDb;
use ruff_db::files::{File, FileRange};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor, TraversalSignal};
use ruff_python_ast::{self as ast, AnyNodeRef, Expr, Stmt};
use ruff_text_size::{Ranged, TextRange, TextSize};
use std::cell::Cell;
use std::collections::HashSet;
use ty_ide::{goto_definition, NavigationTarget, NavigationTargets, RangedValue};
use ty_python_semantic::types::ide_support::all_members;
use ty_python_semantic::types::{SpecialFormType, Type};
use ty_python_semantic::{HasType, SemanticModel};

thread_local! {
    static SYMBOLS_2_1: Cell<bool> = const { Cell::new(false) };
}

/// Answer a synchronous symbol query as in 2.1, without the factory fallback.
/// Scoped to the query rather than the provider, which may serve newer contexts too.
#[doc(hidden)]
pub fn with_2_1_symbols<T>(query: impl FnOnce() -> T) -> T {
    SYMBOLS_2_1.with(|mode| {
        struct Restore<'a>(&'a Cell<bool>, bool);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }
        let _restore = Restore(mode, mode.replace(true));
        query()
    })
}

pub(crate) fn symbols_2_1() -> bool {
    SYMBOLS_2_1.get()
}

pub(crate) fn definition(
    db: &PythonSemanticDb,
    file: File,
    at: TextSize,
) -> Option<RangedValue<NavigationTargets>> {
    let found = goto_definition(db, file, at);
    if SYMBOLS_2_1.get() {
        return found;
    }
    found
        .filter(|found| (&found.value).into_iter().next().is_some())
        .or_else(|| {
            let parsed = parsed_module(db, file).load(db);
            let module = parsed.syntax();
            let attr = attribute_at(module, at)?;
            let fallback = FactoryFallback::new(db, file, module);
            let target = NavigationTarget::new(file, fallback.member(attr)?);
            Some(RangedValue {
                range: FileRange::new(file, attr.attr.range),
                value: std::iter::once(target).collect(),
            })
        })
}

pub(crate) fn references(
    db: &PythonSemanticDb,
    file: File,
    at: TextSize,
    search: impl FnOnce(TextSize) -> Option<Vec<(File, TextRange)>>,
) -> Option<Vec<(File, TextRange)>> {
    if SYMBOLS_2_1.get() {
        return search(at);
    }
    let Some((method, uses)) = additional_references(db, file, at) else {
        return search(at);
    };
    let mut refs = search(method.start()).unwrap_or_default();
    let mut seen: HashSet<_> = refs.iter().copied().collect();
    refs.extend(
        std::iter::once(method)
            .chain(uses)
            .map(|range| (file, range))
            .filter(|target| seen.insert(*target)),
    );
    Some(refs)
}

/// The method and additional local references ty missed, if any.
fn additional_references(
    db: &PythonSemanticDb,
    file: File,
    at: TextSize,
) -> Option<(TextRange, Vec<TextRange>)> {
    let parsed = parsed_module(db, file).load(db);
    let module = parsed.syntax();
    let member = unique_local_target(file, definition(db, file, at)?.value)?;
    let (class, method) = find_at(module, member.start(), |node| match node {
        AnyNodeRef::StmtClassDef(class) => class
            .body
            .iter()
            .find_map(|stmt| match stmt {
                Stmt::FunctionDef(method) if method.name.range == member => Some(method),
                _ => None,
            })
            .map(|method| (class, method)),
        _ => None,
    })?;
    if !class
        .body
        .iter()
        .any(|stmt| matches!(stmt, Stmt::FunctionDef(method) if returned_call(method).is_some()))
    {
        return None;
    }

    let fallback = FactoryFallback::new(db, file, module);
    struct Uses<'a, 'db> {
        fallback: &'a FactoryFallback<'a, 'db>,
        name: &'a str,
        member: TextRange,
        found: Vec<TextRange>,
    }
    impl<'a> SourceOrderVisitor<'a> for Uses<'_, '_> {
        fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
            if let AnyNodeRef::ExprAttribute(attr) = node {
                if attr.attr.as_str() == self.name
                    && self.fallback.member(attr) == Some(self.member)
                    && !has_definition(self.fallback.db, self.fallback.file, attr.attr.start())
                {
                    self.found.push(attr.attr.range);
                }
            }
            TraversalSignal::Traverse
        }
    }
    let mut uses = Uses {
        fallback: &fallback,
        name: method.name.as_str(),
        member,
        found: Vec::new(),
    };
    source_order::walk_body(&mut uses, &module.body);
    (!uses.found.is_empty()).then_some((member, uses.found))
}

struct FactoryFallback<'a, 'db> {
    db: &'db PythonSemanticDb,
    file: File,
    module: &'a ast::ModModule,
    model: SemanticModel<'db>,
}

impl<'a, 'db> FactoryFallback<'a, 'db> {
    fn new(db: &'db PythonSemanticDb, file: File, module: &'a ast::ModModule) -> Self {
        Self {
            db,
            file,
            module,
            model: SemanticModel::new(db, file),
        }
    }

    fn local_definition(&self, at: TextSize) -> Option<TextRange> {
        unique_local_target(self.file, goto_definition(self.db, self.file, at)?.value)
    }

    fn member(&self, attr: &ast::ExprAttribute) -> Option<TextRange> {
        // Don't replace a receiver type ty does know, even if it has no such member.
        if !matches!(attr.value.inferred_type(&self.model), Type::Dynamic(_)) {
            return None;
        }
        let receiver = match attr.value.as_ref() {
            Expr::Name(name) => {
                let binding = self.local_definition(name.start())?;
                if binding.end() > name.start() {
                    return None;
                }
                find_at(self.module, binding.start(), |node| match node {
                    AnyNodeRef::StmtAssign(assign) if matches!(assign.targets.as_slice(), [Expr::Name(target)] if target.range == binding) => {
                        Some(assign.value.as_ref())
                    }
                    _ => None,
                })?
            }
            receiver => receiver,
        };
        let Expr::Call(call) = receiver else {
            return None;
        };
        let Expr::Attribute(factory) = call.func.as_ref() else {
            return None;
        };
        // `Svc.make()`, not `svc.make()` nor an uncertain class.
        let Expr::Name(class_name) = factory.value.as_ref() else {
            return None;
        };
        let class_type = factory.value.inferred_type(&self.model);
        if !matches!(class_type, Type::ClassLiteral(_))
            || !matches!(call.func.inferred_type(&self.model), Type::BoundMethod(_))
        {
            return None;
        }
        let class_range = self.local_definition(class_name.start())?;
        let class = find_at(self.module, class_range.start(), |node| match node {
            AnyNodeRef::StmtClassDef(class) if class.name.range == class_range => Some(class),
            _ => None,
        })?;
        let factory_range = self.local_definition(factory.attr.start())?;
        let method = named_method(class, factory.attr.as_str())?;
        if method.name.range != factory_range {
            return None;
        }
        let returned = returned_call(method)?;
        let first = method
            .parameters
            .posonlyargs
            .iter()
            .chain(&method.parameters.args)
            .next()?;
        let returns_cls = matches!(returned.func.as_ref(), Expr::Name(name)
            if name.id == first.parameter.name.id);
        let returns_self = matches!(
            returned.func.inferred_type(&self.model),
            Type::SpecialForm(SpecialFormType::TypingSelf)
        );
        if !returns_cls && !returns_self {
            return None;
        }
        let method = named_method(class, attr.attr.as_str())?;
        let method_type = method.inferred_type(&self.model);
        // Don't point to a def statement that no longer supplies the member,
        // for example if a later assignment overwrote it in the class body.
        all_members(self.db, class_type)
            .iter()
            .any(|member| member.name.as_str() == attr.attr.as_str() && member.ty == method_type)
            .then_some(method.name.range)
    }
}

fn unique_local_target(file: File, targets: NavigationTargets) -> Option<TextRange> {
    let mut targets = targets.into_iter();
    let target = targets.next()?;
    (target.file() == file && targets.next().is_none()).then(|| target.focus_range())
}

fn named_method<'a>(class: &'a ast::StmtClassDef, name: &str) -> Option<&'a ast::StmtFunctionDef> {
    let mut methods = class.body.iter().filter_map(|stmt| match stmt {
        Stmt::FunctionDef(method) if method.name.as_str() == name => Some(method),
        _ => None,
    });
    let method = methods.next()?;
    methods.next().is_none().then_some(method)
}

fn returned_call(method: &ast::StmtFunctionDef) -> Option<&ast::ExprCall> {
    let [decorator] = method.decorator_list.as_slice() else {
        return None;
    };
    if !matches!(&decorator.expression, Expr::Name(name) if name.id.as_str() == "classmethod")
        || method.is_async
        || method.returns.is_some()
    {
        return None;
    }
    let body = match method.body.as_slice() {
        [Stmt::Expr(doc), rest @ ..] if matches!(&*doc.value, Expr::StringLiteral(_)) => rest,
        body => body,
    };
    let [Stmt::Return(ret)] = body else {
        return None;
    };
    match ret.value.as_deref()? {
        Expr::Call(call) => Some(call),
        _ => None,
    }
}

fn has_definition(db: &PythonSemanticDb, file: File, at: TextSize) -> bool {
    goto_definition(db, file, at).is_some_and(|found| found.value.into_iter().next().is_some())
}

pub(crate) fn attribute_at(module: &ast::ModModule, at: TextSize) -> Option<&ast::ExprAttribute> {
    find_at(module, at, |node| match node {
        AnyNodeRef::ExprAttribute(attr) if attr.attr.range.contains(at) => Some(attr),
        _ => None,
    })
}

fn find_at<'a, T>(
    module: &'a ast::ModModule,
    at: TextSize,
    select: impl FnMut(AnyNodeRef<'a>) -> Option<T>,
) -> Option<T> {
    struct Finder<F, T> {
        at: TextSize,
        select: F,
        found: Option<T>,
    }
    impl<'a, F: FnMut(AnyNodeRef<'a>) -> Option<T>, T> SourceOrderVisitor<'a> for Finder<F, T> {
        fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
            if self.found.is_some() || !node.range().contains(self.at) {
                return TraversalSignal::Skip;
            }
            self.found = (self.select)(node);
            if self.found.is_some() {
                TraversalSignal::Skip
            } else {
                TraversalSignal::Traverse
            }
        }
    }
    let mut finder = Finder {
        at,
        select,
        found: None,
    };
    source_order::walk_body(&mut finder, &module.body);
    finder.found
}
