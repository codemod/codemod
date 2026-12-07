//! Recover the associated type behind a projected receiver without matching
//! method names across unrelated types. Rust-analyzer still picks the function.

use ra_ap_hir::{
    AsAssocItem, AssocItem, AssocItemContainer, HasSource, Impl, ModuleDef, PathResolution,
    Semantics, Type, TypeAlias,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast::{self, HasGenericParams};
use rustc_hash::FxHashSet;

/// The type before the last `::` of an associated function path. For a plain
/// alias use its RHS, following alias chains rather than comparing their names.
pub(crate) fn path_receiver<'db>(
    sema: &Semantics<'db, RootDatabase>,
    path: &ast::Path,
) -> Option<Type<'db>> {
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
        let rhs = sema.source(alias)?.value.ty()?;
        let ty = sema.resolve_type(&rhs)?;
        if ty.as_associated_type_parent_trait(sema.db).is_some() {
            return Some(ty);
        }
        let ast::Type::PathType(rhs) = rhs else {
            return None;
        };
        qualifier = rhs.path()?;
    }
}

/// HIR exposes the parent trait of a projection, but not the associated item.
/// Reconstruct the projection from the trait's items and the receiver's inner
/// types, and require equality with the original HIR type. This also works
/// when the receiver's type came from inference, not a written annotation.
pub(crate) fn associated_type<'db>(db: &'db RootDatabase, ty: &Type<'db>) -> Option<TypeAlias> {
    let ty = ty.strip_references();
    let parent = ty.as_associated_type_parent_trait(db)?;
    // The HIR normalization helper only supports ordinary associated types.
    if parent.type_or_const_param_count(db, false) != 0 {
        return None;
    }
    let mut found = None;
    for item in parent.items(db) {
        let AssocItem::TypeAlias(alias) = item else {
            continue;
        };
        let Some(source) = alias.source(db) else {
            continue;
        };
        if source.value.generic_param_list().is_some() {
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

/// The types bound to this associated item by known impls, not all types
/// that implement its bound. A default, where present, is also a binding.
pub(crate) fn bindings<'db>(db: &'db RootDatabase, alias: TypeAlias) -> Vec<Type<'db>> {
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
