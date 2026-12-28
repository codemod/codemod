//! What rust-analyzer resolves for the nodes of a file, as tables that the
//! nodes point into.

use std::collections::hash_map::Entry;
use std::hash::Hash;

use ra_ap_hir::{
    Access, Adt, AsAssocItem, AssocItemContainer, CallableKind, Crate, Field, FieldSource,
    Function, HasSource, HasVisibility, HirFileId, Impl, Local, Module, ModuleDef, PathResolution,
    Semantics, Static, Trait, TypeAlias, Visibility,
};
use ra_ap_ide::FileId;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::ast::{self, HasName};
use ra_ap_syntax::{AstNode, SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken, TextRange};
use rustc_hash::FxHashMap;

use super::implementations;
use super::project::{is_library, Loaded};
use crate::facts::Encoder;

/// What a node means: one of these in the last four bits of its word, and
/// above them a number in the table for that. 0 is nothing.
mod means {
    pub const LOCAL: u32 = 1;
    pub const FUNCTION: u32 = 2;
    /// A `const` or `static`.
    pub const GLOBAL: u32 = 3;
    /// `Self`, or an item that is none of the others.
    pub const ITEM: u32 = 4;
    /// Anything else that a path can name.
    pub const OTHER: u32 = 5;
    pub const FIELD: u32 = 6;
    /// Of a call: which function it calls.
    pub const CALL: u32 = 7;
    /// Of a call: it makes a tuple struct or an enum's variant.
    pub const CONSTRUCTOR: u32 = 8;
    /// Of a `fn`: the function that it declares.
    pub const DECLARED: u32 = 9;
}

fn word(what: u32, number: u32) -> u32 {
    number << 4 | what
}

/// Which nodes have a meaning.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Of {
    /// Paths, fields, calls, functions, and the names in the arguments of
    /// macros.
    All,
    Calls,
}

/// Rows with numbers, one for each key.
struct Table<K, V> {
    numbers: FxHashMap<K, u32>,
    rows: Vec<V>,
}

impl<K, V> Default for Table<K, V> {
    fn default() -> Self {
        Table {
            numbers: FxHashMap::default(),
            rows: Vec::new(),
        }
    }
}

impl<K: Hash + Eq, V> Table<K, V> {
    fn number(&mut self, key: K, row: impl FnOnce() -> V) -> u32 {
        match self.numbers.entry(key) {
            Entry::Occupied(found) => *found.get(),
            Entry::Vacant(free) => {
                self.rows.push(row());
                *free.insert(self.rows.len() as u32 - 1)
            }
        }
    }
}

/// A part of a file, whose number this is.
#[derive(Clone, Copy)]
struct Place {
    file: u32,
    range: TextRange,
}

struct FunctionRow {
    name: String,
    /// None in the expansion of a macro.
    place: Option<Place>,
    /// Where it starts after its attributes and comments.
    code: u32,
    /// How it takes `self`: 0 when it does not, then shared, exclusive and
    /// owned.
    receiver: u32,
    /// What it is an item of: 0 for a module, then a type, a type for a
    /// trait, and a trait.
    container: u32,
    has_body: bool,
}

struct CallRow {
    function: u32,
    /// For the function of a trait: which row of `implementations` has those
    /// it can stand for.
    implementations: Option<u32>,
}

struct ModuleRow {
    krate: u32,
    /// The modules from below the crate's root down to this one: the name,
    /// which a module in a block does not have, and whether it is `pub`.
    path: Vec<(Option<String>, bool)>,
}

struct CrateRow {
    name: Option<String>,
    /// It has a `fn main` at its root.
    has_main: bool,
}

/// A type or trait.
struct Owner {
    name: String,
    is_public: bool,
    module: u32,
}

enum Container {
    Module,
    Impl {
        /// None when it is not a struct, enum or union.
        of: Option<Owner>,
        /// With whether the trait is of a crate of the workspace.
        implemented: Option<(String, bool)>,
    },
    Trait(Owner),
}

struct DeclaredRow {
    name: String,
    module: u32,
    is_main: bool,
    is_test: bool,
    is_bench: bool,
    is_public: bool,
    container: Container,
}

pub struct Meanings<'a, 'db> {
    sema: &'a Semantics<'db, RootDatabase>,
    db: &'db RootDatabase,
    loaded: &'a Loaded,
    of: Of,
    files: Table<FileId, String>,
    /// Where the patterns are that bind a local.
    locals: Table<Local<'db>, Vec<TextRange>>,
    /// Where the name of a `const` or `static` is.
    globals: Table<ModuleDef, Option<Place>>,
    fields: Table<Field, Option<Place>>,
    functions: Table<Function, FunctionRow>,
    calls: Vec<CallRow>,
    implementations: Table<(Function, Option<TypeAlias>), Vec<u32>>,
    crates: Table<Crate, CrateRow>,
    modules: Table<Module, ModuleRow>,
    declared: Vec<DeclaredRow>,
    /// The resolved callee of the call that was entered last.
    callee: Option<(SyntaxNode, Option<PathResolution<'db>>)>,
}

impl<'a, 'db> Meanings<'a, 'db> {
    pub fn new(sema: &'a Semantics<'db, RootDatabase>, loaded: &'a Loaded, of: Of) -> Self {
        Meanings {
            sema,
            db: sema.db,
            loaded,
            of,
            files: Table::default(),
            locals: Table::default(),
            globals: Table::default(),
            fields: Table::default(),
            functions: Table::default(),
            calls: Vec::new(),
            implementations: Table::default(),
            crates: Table::default(),
            modules: Table::default(),
            declared: Vec::new(),
            callee: None,
        }
    }

    /// The word for an element.
    pub fn of(&mut self, element: &SyntaxElement) -> u32 {
        let found = match element {
            SyntaxElement::Token(token) => self.token(token),
            SyntaxElement::Node(node) => match node.kind() {
                SyntaxKind::CALL_EXPR => self.call(node),
                SyntaxKind::METHOD_CALL_EXPR => self.method_call(node),
                _ if self.of == Of::Calls => None,
                SyntaxKind::PATH_EXPR => self.path(node),
                SyntaxKind::FIELD_EXPR => self.field_expr(node),
                SyntaxKind::RECORD_EXPR_FIELD => self.record_field(node),
                SyntaxKind::FN => self.function_item(node),
                _ => None,
            },
        };
        found.unwrap_or(0)
    }

    fn path(&mut self, node: &SyntaxNode) -> Option<u32> {
        let resolution = match self.callee.take() {
            Some((callee, resolution)) if callee == *node => resolution,
            _ => self.resolve(node),
        };
        let found = match resolution? {
            PathResolution::Local(local) => word(means::LOCAL, self.local(local)),
            PathResolution::Def(ModuleDef::Function(function)) => {
                word(means::FUNCTION, self.function(function))
            }
            PathResolution::Def(def @ (ModuleDef::Const(_) | ModuleDef::Static(_))) => {
                word(means::GLOBAL, self.global(def))
            }
            PathResolution::Def(_) | PathResolution::SelfType(_) => word(means::ITEM, 0),
            _ => word(means::OTHER, 0),
        };
        Some(found)
    }

    fn resolve(&self, node: &SyntaxNode) -> Option<PathResolution<'db>> {
        let path = ast::PathExpr::cast(node.clone())?.path()?;
        self.sema.resolve_path(&path)
    }

    fn field_expr(&mut self, node: &SyntaxNode) -> Option<u32> {
        let expr = ast::FieldExpr::cast(node.clone())?;
        let field = self.sema.resolve_field(&expr)?.left()?;
        Some(word(means::FIELD, self.field(field)))
    }

    fn record_field(&mut self, node: &SyntaxNode) -> Option<u32> {
        let expr = ast::RecordExprField::cast(node.clone())?;
        let (field, _, _) = self.sema.resolve_record_field(&expr)?;
        Some(word(means::FIELD, self.field(field)))
    }

    fn call(&mut self, node: &SyntaxNode) -> Option<u32> {
        let callee = ast::CallExpr::cast(node.clone())?.expr()?;
        // The callee's path already has the implementation that the types of
        // the call select, where its type can still name the trait.
        let mut function = None;
        let mut path = None;
        if let ast::Expr::PathExpr(expr) = &callee {
            let resolution = self.resolve(expr.syntax());
            if let Some(PathResolution::Def(ModuleDef::Function(found))) = &resolution {
                function = Some(*found);
            }
            self.callee = Some((expr.syntax().clone(), resolution));
            path = expr.path();
        }
        let function = match function {
            Some(function) => function,
            None => match self.sema.resolve_expr_as_callable(&callee)?.kind() {
                CallableKind::Function(function) => function,
                CallableKind::TupleStruct(_) | CallableKind::TupleEnumVariant(_) => {
                    return Some(word(means::CONSTRUCTOR, 0))
                }
                _ => return None,
            },
        };
        let implementations = self.trait_of(function).map(|tr| {
            let receiver = path.and_then(|path| implementations::receiver(self.sema, &path));
            let alias = receiver.and_then(|ty| implementations::associated_type(self.db, &ty));
            self.implementations(tr, function, alias)
        });
        Some(self.called(function, implementations))
    }

    fn method_call(&mut self, node: &SyntaxNode) -> Option<u32> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let function = self.sema.resolve_method_call(&call)?;
        let implementations = self.trait_of(function).map(|tr| {
            let receiver = call.receiver().and_then(|it| self.sema.type_of_expr(&it));
            let alias = receiver
                .and_then(|found| implementations::associated_type(self.db, &found.original));
            self.implementations(tr, function, alias)
        });
        Some(self.called(function, implementations))
    }

    fn called(&mut self, function: Function, implementations: Option<u32>) -> u32 {
        let function = self.function(function);
        self.calls.push(CallRow {
            function,
            implementations,
        });
        word(means::CALL, self.calls.len() as u32 - 1)
    }

    fn trait_of(&self, function: Function) -> Option<Trait> {
        function.as_assoc_item(self.db)?.container_trait(self.db)
    }

    /// The functions that implement one of a trait, but for those of
    /// libraries. With an `alias` only those for a type that it can be.
    fn implementations(&mut self, tr: Trait, function: Function, alias: Option<TypeAlias>) -> u32 {
        let key = (function, alias);
        if let Some(found) = self.implementations.numbers.get(&key) {
            return *found;
        }
        let mut found = implementations::of(self.db, tr, function, alias);
        found.retain(|function| !self.is_of_library(*function));
        let found = found.into_iter().map(|it| self.function(it)).collect();
        self.implementations.number(key, || found)
    }

    fn is_of_library(&self, function: Function) -> bool {
        function
            .source(self.db)
            .and_then(|source| source.file_id.file_id())
            .is_some_and(|file| is_library(self.db, file.file_id(self.db)))
    }

    /// A name in what a macro is given: the local that it is in the macro's
    /// expansion.
    fn token(&mut self, token: &SyntaxToken) -> Option<u32> {
        if token.kind() != SyntaxKind::IDENT || self.of != Of::All || !is_macro_argument(token) {
            return None;
        }
        let local = self
            .sema
            .descend_into_macros(token.clone())
            .into_iter()
            .find_map(|token| {
                let path = token.parent_ancestors().find_map(ast::Path::cast)?;
                match self.sema.resolve_path(&path)? {
                    PathResolution::Local(local) => Some(local),
                    _ => None,
                }
            })?;
        Some(word(means::LOCAL, self.local(local)))
    }

    fn local(&mut self, local: Local<'db>) -> u32 {
        self.locals.number(local, || {
            let sources = local.sources(self.db);
            sources.iter().map(|it| it.syntax().text_range()).collect()
        })
    }

    fn place(&mut self, file: HirFileId, range: TextRange) -> Option<Place> {
        let file = file.file_id()?.file_id(self.db);
        let path = self.loaded.path(file)?.to_str().unwrap_or_default();
        Some(Place {
            file: self.files.number(file, || path.to_string()),
            range,
        })
    }

    fn named(&mut self, source: Option<ra_ap_hir::InFile<impl HasName>>) -> Option<Place> {
        let source = source?;
        self.place(source.file_id, source.value.name()?.syntax().text_range())
    }

    fn global(&mut self, def: ModuleDef) -> u32 {
        let place = match def {
            _ if self.globals.numbers.contains_key(&def) => None,
            ModuleDef::Const(it) => self.named(it.source(self.db)),
            ModuleDef::Static(it) => self.named(Static::source(it, self.db)),
            _ => None,
        };
        self.globals.number(def, || place)
    }

    fn field(&mut self, field: Field) -> u32 {
        if let Some(found) = self.fields.numbers.get(&field) {
            return *found;
        }
        let place = field.source(self.db).and_then(|source| {
            let range = match &source.value {
                FieldSource::Named(field) => field.name()?.syntax().text_range(),
                FieldSource::Pos(field) => field.syntax().text_range(),
            };
            self.place(source.file_id, range)
        });
        self.fields.number(field, || place)
    }

    fn function(&mut self, function: Function) -> u32 {
        if let Some(found) = self.functions.numbers.get(&function) {
            return *found;
        }
        let source = function.source(self.db);
        let place = source.as_ref().and_then(|source| {
            let range = source.value.syntax().text_range();
            self.place(source.file_id, range)
        });
        let receiver = match function.self_param(self.db).map(|it| it.access(self.db)) {
            None => 0,
            Some(Access::Shared) => 1,
            Some(Access::Exclusive) => 2,
            Some(Access::Owned) => 3,
        };
        let container = match function.as_assoc_item(self.db) {
            None => 0,
            Some(item) => match item.container(self.db) {
                AssocItemContainer::Impl(it) if it.trait_(self.db).is_none() => 1,
                AssocItemContainer::Impl(_) => 2,
                AssocItemContainer::Trait(_) => 3,
            },
        };
        let row = FunctionRow {
            name: function.name(self.db).as_str().to_string(),
            place,
            code: source.map_or(0, |source| code_start(source.value.syntax())),
            receiver,
            container,
            has_body: function.has_body(self.db),
        };
        self.functions.number(function, || row)
    }

    fn function_item(&mut self, node: &SyntaxNode) -> Option<u32> {
        let function = self.sema.to_def(&ast::Fn::cast(node.clone())?)?;
        let db = self.db;
        let container = match function.as_assoc_item(db).map(|item| item.container(db)) {
            Some(AssocItemContainer::Impl(it)) => self.implementation(it),
            Some(AssocItemContainer::Trait(it)) => Container::Trait(Owner {
                name: it.name(db).as_str().to_string(),
                is_public: it.visibility(db) == Visibility::Public,
                module: self.module(it.module(db)),
            }),
            None => Container::Module,
        };
        let row = DeclaredRow {
            name: function.name(db).as_str().to_string(),
            module: self.module(function.module(db)),
            is_main: function.is_main(db),
            is_test: function.is_test(db),
            is_bench: function.is_bench(db),
            is_public: function.visibility(db) == Visibility::Public,
            container,
        };
        self.declared.push(row);
        Some(word(means::DECLARED, self.declared.len() as u32 - 1))
    }

    fn implementation(&mut self, implementation: Impl) -> Container {
        let db = self.db;
        let of = implementation.self_ty(db).as_adt();
        let implemented = implementation.trait_(db).map(|it| {
            let name = it.name(db).as_str().to_string();
            (name, it.module(db).krate(db).origin(db).is_local())
        });
        Container::Impl {
            of: of.map(|adt: Adt| Owner {
                name: adt.name(db).as_str().to_string(),
                is_public: adt.visibility(db) == Visibility::Public,
                module: self.module(adt.module(db)),
            }),
            implemented,
        }
    }

    fn module(&mut self, module: Module) -> u32 {
        let db = self.db;
        let krate = self.krate(module.krate(db));
        self.modules.number(module, || ModuleRow {
            krate,
            path: module
                .path_to_root(db)
                .into_iter()
                .rev()
                .filter(|it| !it.is_crate_root(db))
                .map(|it| {
                    let name = it.name(db).map(|name| name.as_str().to_string());
                    (name, it.visibility(db) == Visibility::Public)
                })
                .collect(),
        })
    }

    fn krate(&mut self, krate: Crate) -> u32 {
        let db = self.db;
        self.crates.number(krate, || CrateRow {
            name: krate.display_name(db).map(|name| name.to_string()),
            has_main: krate
                .root_module(db)
                .declarations(db)
                .into_iter()
                .any(|def| matches!(def, ModuleDef::Function(it) if it.is_main(db))),
        })
    }

    pub fn encode<'t>(&'t self, out: &mut Encoder<'t>) {
        rows(out, &self.files.rows, |out, path| out.text(path));
        rows(out, &self.locals.rows, |out, sources| {
            rows(out, sources, |out, range| span(out, *range));
        });
        rows(out, &self.globals.rows, |out, at| place(out, *at));
        rows(out, &self.fields.rows, |out, at| place(out, *at));
        rows(out, &self.functions.rows, |out, function| {
            out.text(&function.name);
            place(out, function.place);
            out.word(function.code);
            out.word(function.receiver);
            out.word(function.container);
            out.word(function.has_body.into());
        });
        rows(out, &self.calls, |out, call| {
            out.word(call.function);
            out.option(call.implementations);
        });
        rows(out, &self.implementations.rows, |out, functions| {
            rows(out, functions, |out, function| out.word(*function));
        });
        rows(out, &self.crates.rows, |out, krate| {
            out.option_text(krate.name.as_deref());
            out.word(krate.has_main.into());
        });
        rows(out, &self.modules.rows, |out, module| {
            out.word(module.krate);
            rows(out, &module.path, |out, (name, is_public)| {
                out.option_text(name.as_deref());
                out.word((*is_public).into());
            });
        });
        rows(out, &self.declared, |out, function| {
            out.text(&function.name);
            out.word(function.module);
            out.word(function.is_main.into());
            out.word(function.is_test.into());
            out.word(function.is_bench.into());
            out.word(function.is_public.into());
            container(out, &function.container);
        });
    }
}

/// Whether a token is in what a macro in an expression is given.
fn is_macro_argument(token: &SyntaxToken) -> bool {
    token
        .parent_ancestors()
        .take_while(|node| node.kind() == SyntaxKind::TOKEN_TREE)
        .last()
        .and_then(|arguments| arguments.parent()?.parent())
        .is_some_and(|node| node.kind() == SyntaxKind::MACRO_EXPR)
}

/// Where an item starts after its attributes and comments, as tree-sitter has
/// it.
fn code_start(item: &SyntaxNode) -> u32 {
    let is_before = |kind| {
        matches!(
            kind,
            SyntaxKind::ATTR | SyntaxKind::COMMENT | SyntaxKind::WHITESPACE
        )
    };
    let range = item
        .children_with_tokens()
        .find(|child| !is_before(child.kind()))
        .map_or(item.text_range(), |child| child.text_range());
    range.start().into()
}

fn rows<'a, T>(
    out: &mut Encoder<'a>,
    rows: &'a [T],
    mut each: impl FnMut(&mut Encoder<'a>, &'a T),
) {
    out.count(rows.len());
    for row in rows {
        each(out, row);
    }
}

fn span(out: &mut Encoder, range: TextRange) {
    out.word(range.start().into());
    out.word(range.end().into());
}

fn place(out: &mut Encoder, place: Option<Place>) {
    out.option(place.map(|place| place.file));
    if let Some(place) = place {
        span(out, place.range);
    }
}

fn container<'a>(out: &mut Encoder<'a>, container: &'a Container) {
    match container {
        Container::Module => out.word(0),
        Container::Impl { of, implemented } => {
            out.word(1);
            out.word(of.is_some().into());
            if let Some(of) = of {
                owner(out, of);
            }
            out.option_text(implemented.as_ref().map(|(name, _)| name.as_str()));
            out.word(implemented.as_ref().is_some_and(|(_, local)| *local).into());
        }
        Container::Trait(it) => {
            out.word(2);
            owner(out, it);
        }
    }
}

fn owner<'a>(out: &mut Encoder<'a>, owner: &'a Owner) {
    out.text(&owner.name);
    out.word(owner.is_public.into());
    out.word(owner.module);
}
