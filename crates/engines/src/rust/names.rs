//! Where names are declared and used, the types of nodes, and the modules of
//! crates.

use ra_ap_hir::{Crate, HirDisplay, Module, Semantics, Type};
use ra_ap_ide::{FilePosition, FindAllRefsConfig, GotoDefinitionConfig, NavigationTarget};
use ra_ap_ide_db::ra_fixture::RaFixtureConfig;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{ast, AstNode, SyntaxElement, SyntaxNode, TextRange};
use rustc_hash::FxHashMap;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

use super::project::Loaded;
use super::tree::kind_name;

fn fixtures<'a>() -> RaFixtureConfig<'a> {
    RaFixtureConfig {
        disable_ra_fixture: true,
        ..RaFixtureConfig::default()
    }
}

fn span(range: TextRange) -> (u32, u32) {
    (range.start().into(), range.end().into())
}

fn target(loaded: &Loaded, found: &NavigationTarget) -> Value {
    json!({
        "file": loaded.path(found.file_id),
        "name": found.name.as_str(),
        "kind": found.kind.map(|kind| format!("{kind:?}")),
        "range": span(found.full_range),
        "focus": found.focus_range.map(span),
    })
}

/// What the name at an offset can be declared as. Null when there is no name.
pub fn definition(loaded: &Loaded, file: &Path, offset: u32) -> Option<Value> {
    let config = GotoDefinitionConfig {
        ra_fixture: fixtures(),
    };
    let position = FilePosition {
        file_id: loaded.id(file)?,
        offset: offset.into(),
    };
    let found = loaded.ask(|analysis| analysis.goto_definition(position, &config))?;
    Some(found.info.iter().map(|it| target(loaded, it)).collect())
}

/// What the name at an offset is declared as, and by file where it is used.
pub fn references(loaded: &Loaded, file: &Path, offset: u32) -> Option<Value> {
    let config = FindAllRefsConfig {
        search_scope: None,
        ra_fixture: fixtures(),
        exclude_imports: false,
        exclude_tests: false,
    };
    let position = FilePosition {
        file_id: loaded.id(file)?,
        offset: offset.into(),
    };
    let found = loaded.ask(|analysis| analysis.find_all_refs(position, &config))?;
    let found = found.iter().map(|search| {
        let places = search.references.iter().map(|(file, places)| {
            let places = places.iter().map(|(range, _)| span(*range));
            (loaded.path(*file), places.collect::<Vec<_>>())
        });
        let declared = search.declaration.as_ref();
        json!({
            "declared": declared.map(|it| target(loaded, &it.nav)),
            "places": places.collect::<Vec<_>>(),
        })
    });
    Some(found.collect())
}

/// One way to ask for a type.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Typed {
    Expression,
    Pattern,
    /// What a name in a pattern is bound to.
    Binding,
    Receiver,
    /// The signature of a `fn`.
    Function,
    /// A type that is written.
    Written,
}

/// A node by its kind and range.
type At = (String, u32, u32);

/// The type of the first of these nodes that has one, as text.
pub fn type_of(loaded: &Loaded, file: &Path, nodes: &[(Typed, At)]) -> Option<String> {
    let file = loaded.id(file)?;
    loaded.with_db(|db| {
        let sema = Semantics::new(db);
        let source = sema.parse_guess_edition(file);
        let target = sema
            .file_to_module_def(file)?
            .krate(db)
            .to_display_target(db);
        let shown = |ty: Type| ty.display_truncated(db, None, target).to_string();
        nodes.iter().find_map(|(typed, at)| {
            let node = node_at(source.syntax(), at)?;
            match typed {
                Typed::Expression => {
                    let found = sema.type_of_expr(&ast::Expr::cast(node)?)?;
                    Some(shown(found.original))
                }
                Typed::Pattern => {
                    let found = sema.type_of_pat(&ast::Pat::cast(node)?)?;
                    Some(shown(found.original))
                }
                Typed::Binding => sema
                    .type_of_binding_in_pat(&ast::IdentPat::cast(node)?)
                    .map(shown),
                Typed::Receiver => sema.type_of_self(&ast::SelfParam::cast(node)?).map(shown),
                Typed::Function => {
                    let function = sema.to_def(&ast::Fn::cast(node)?)?;
                    Some(function.display(db, target).to_string())
                }
                Typed::Written => sema.resolve_type(&ast::Type::cast(node)?).map(shown),
            }
        })
    })
}

fn node_at(root: &SyntaxNode, (kind, start, end): &At) -> Option<SyntaxNode> {
    let range = TextRange::new((*start).into(), (*end).into());
    let innermost = match root.covering_element(range) {
        SyntaxElement::Node(node) => node,
        SyntaxElement::Token(token) => token.parent()?,
    };
    innermost
        .ancestors()
        .take_while(|node| node.text_range() == range)
        .find(|node| kind_name(node.kind()) == *kind)
}

fn module_of(loaded: &Loaded, db: &RootDatabase, file: &Path) -> Option<Module> {
    Semantics::new(db).file_to_module_def(loaded.id(file)?)
}

/// The module whose own file this is: the number of its crate, its number
/// among the crate's modules, and its `mod` item.
pub fn module(loaded: &Loaded, file: &Path) -> Option<Value> {
    loaded.with_db(|db| {
        let module = module_of(loaded, db, file)?;
        let krate = module.krate(db);
        let item = module.declaration_source_range(db).map(|found| {
            let file = found.file_id.original_file(db).file_id(db);
            json!({ "file": loaded.path(file), "range": span(found.value) })
        });
        Some(json!({
            "crate": Crate::all(db).iter().position(|it| *it == krate),
            "number": krate.modules(db).iter().position(|it| *it == module),
            "name": module.name(db).map(|name| name.as_str().to_string()),
            "item": item,
        }))
    })
}

/// The modules of the crate with this number, each with its name, the number
/// of its parent and the file that its items are in, and the crates that this
/// one can name.
pub fn modules(loaded: &Loaded, number: usize) -> Option<Value> {
    loaded.with_db(|db| {
        let crates = Crate::all(db);
        let krate = *crates.get(number)?;
        let modules = krate.modules(db);
        let numbers: FxHashMap<Module, usize> = modules
            .iter()
            .enumerate()
            .map(|(at, it)| (*it, at))
            .collect();
        let modules = modules.iter().map(|module| {
            let file = module.definition_source_file_id(db).original_file(db);
            (
                module.name(db).map(|name| name.as_str().to_string()),
                module.parent(db).and_then(|it| numbers.get(&it).copied()),
                loaded.path(file.file_id(db)),
            )
        });
        let dependencies = krate.dependencies(db).into_iter().filter_map(|it| {
            let at = crates.iter().position(|other| *other == it.krate)?;
            Some((it.name.as_str().to_string(), at))
        });
        Some(json!({
            "name": krate.display_name(db).map(|name| name.to_string()),
            "modules": modules.collect::<Vec<_>>(),
            "dependencies": dependencies.collect::<Vec<_>>(),
        }))
    })
}
