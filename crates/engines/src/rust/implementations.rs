//! The functions that a trait's function can stand for, by the type of its
//! receiver. rust-analyzer picks the trait's function; when the receiver is an
//! associated type (`T::Output`), only the types that this one is bound to
//! count, not all that implement the trait.

use ra_ap_hir::{
    AsAssocItem, AssocItem, AssocItemContainer, Function, HasSource, Impl, ModuleDef,
    PathResolution, Semantics, Trait, Type, TypeAlias,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast::{self, HasGenericParams};
use rustc_hash::FxHashSet;

/// The functions with the name of `function` in the implementations of its
/// trait. With an `alias` only in those for a type that it can be.
pub fn of(
    db: &RootDatabase,
    tr: Trait,
    function: Function,
    alias: Option<TypeAlias>,
) -> Vec<Function> {
    let name = function.name(db);
    let bindings = alias.map(|alias| bindings(db, alias));
    let is_bound = |implementation: &Impl| {
        bindings.as_ref().is_none_or(|bindings| {
            let of = implementation.self_ty(db).instantiate_with_errors();
            bindings.iter().any(|it| it.could_unify_with(db, &of))
        })
    };
    Impl::all_for_trait(db, tr)
        .into_iter()
        .filter(|implementation| !implementation.is_negative(db) && is_bound(implementation))
        .flat_map(|implementation| implementation.items(db))
        .filter_map(|item| match item {
            AssocItem::Function(found) if found.name(db) == name => Some(found),
            _ => None,
        })
        .collect()
}

/// The type before the last `::` of a path to an associated function. An
/// alias stands for what it is written as, as often as that is one again.
pub fn receiver<'db>(sema: &Semantics<'db, RootDatabase>, path: &ast::Path) -> Option<Type<'db>> {
    let mut qualifier = path.qualifier()?;
    let mut seen = FxHashSet::default();
    loop {
        if let Some(anchor) = qualifier.segment()?.type_anchor() {
            return sema.resolve_type(&anchor.ty()?);
        }
        let PathResolution::Def(ModuleDef::TypeAlias(alias)) = sema.resolve_path(&qualifier)?
        else {
            return None;
        };
        if !seen.insert(alias) {
            return None;
        }
        let written = sema.source(alias)?.value.ty()?;
        let ty = sema.resolve_type(&written)?;
        if ty.as_associated_type_parent_trait(sema.db).is_some() {
            return Some(ty);
        }
        let ast::Type::PathType(written) = written else {
            return None;
        };
        qualifier = written.path()?;
    }
}

/// The associated type that a type is. HIR tells the trait of a projection
/// but not which of its items it is: this makes the projection of each from
/// the types inside, and wants an equal one.
pub fn associated_type<'db>(db: &'db RootDatabase, ty: &Type<'db>) -> Option<TypeAlias> {
    let ty = ty.strip_references();
    let parent = ty.as_associated_type_parent_trait(db)?;
    // HIR can only normalize ordinary associated types.
    if parent.type_or_const_param_count(db, false) != 0 {
        return None;
    }
    let mut found = None;
    for item in parent.items(db) {
        let AssocItem::TypeAlias(alias) = item else {
            continue;
        };
        let is_ordinary = alias
            .source(db)
            .is_some_and(|source| source.value.generic_param_list().is_none());
        if !is_ordinary {
            continue;
        }
        let mut matches = false;
        ty.walk(db, |inner| {
            if !matches && inner != ty {
                matches = inner.normalize_trait_assoc_type(db, &[], alias).as_ref() == Some(&ty);
            }
        });
        if matches && found.replace(alias).is_some() {
            return None;
        }
    }
    found
}

/// The types that the implementations of its trait bind an associated type
/// to. Where one does not, its default counts.
fn bindings<'db>(db: &'db RootDatabase, alias: TypeAlias) -> Vec<Type<'db>> {
    let Some(AssocItemContainer::Trait(parent)) =
        alias.as_assoc_item(db).map(|item| item.container(db))
    else {
        return Vec::new();
    };
    let name = alias.name(db);
    Impl::all_for_trait(db, parent)
        .into_iter()
        .filter(|implementation| !implementation.is_negative(db))
        .filter_map(|implementation| {
            implementation
                .items(db)
                .into_iter()
                .filter_map(AssocItem::as_type_alias)
                .find(|item| item.name(db) == name)
                .or_else(|| alias.has_type(db).then_some(alias))
                .map(|item| item.ty(db))
                .filter(|ty| !ty.is_unknown())
                .map(|ty| ty.instantiate_with_errors())
        })
        .collect()
}
