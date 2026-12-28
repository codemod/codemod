//! Repair ty's missing submodule attribute when a preceding absolute
//! `from pkg.sub import ...` already loaded that exact submodule. ty's
//! module-literal attributes track `import pkg.sub`, not `from` imports.

use crate::db::PythonSemanticDb;
use ruff_db::files::File;
use ruff_db::parsed::parsed_module;
use ruff_python_ast::visitor::{walk_expr, Visitor};
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_text_size::{Ranged, TextRange, TextSize};
use ty_python_semantic::types::Type;
use ty_python_semantic::{
    definitions_for_attribute, definitions_for_imported_symbol, HasType, ImportAliasResolution,
    ResolvedDefinition, SemanticModel,
};

pub(crate) fn definition(
    db: &PythonSemanticDb,
    file: File,
    at: TextSize,
) -> Option<(File, TextRange)> {
    let parsed = parsed_module(db, file).load(db);
    let module = parsed.syntax();
    let attr = crate::factory::attribute_at(module, at)?;
    ModuleAttributes::new(db, file, module).target(attr)
}

pub(crate) fn references(
    db: &PythonSemanticDb,
    file: File,
    module: &ast::ModModule,
    name: &str,
    target: (File, TextRange),
) -> Vec<TextRange> {
    if !module
        .body
        .iter()
        .filter_map(absolute_from)
        .any(|(_, name)| name.contains('.'))
    {
        return Vec::new();
    }
    struct Matches<'db, 'ast, 'name> {
        resolver: ModuleAttributes<'db, 'ast>,
        name: &'name str,
        target: (File, TextRange),
        found: Vec<TextRange>,
    }
    impl<'ast> Visitor<'ast> for Matches<'_, 'ast, '_> {
        fn visit_expr(&mut self, expr: &'ast Expr) {
            if let Expr::Attribute(attr) = expr {
                if attr.attr.as_str() == self.name
                    && self.resolver.target(attr) == Some(self.target)
                {
                    self.found.push(attr.attr.range());
                }
            }
            walk_expr(self, expr);
        }
    }

    let mut finder = Matches {
        resolver: ModuleAttributes::new(db, file, module),
        name,
        target,
        found: Vec::new(),
    };
    finder.visit_body(&module.body);
    finder.found
}

fn absolute_from(stmt: &Stmt) -> Option<(&ast::StmtImportFrom, &str)> {
    match stmt {
        Stmt::ImportFrom(import) if import.level == 0 => {
            Some((import, import.module.as_ref()?.as_str()))
        }
        _ => None,
    }
}

struct ModuleAttributes<'db, 'ast> {
    db: &'db PythonSemanticDb,
    file: File,
    module: &'ast ast::ModModule,
    model: SemanticModel<'db>,
}

impl<'db, 'ast> ModuleAttributes<'db, 'ast> {
    fn new(db: &'db PythonSemanticDb, file: File, module: &'ast ast::ModModule) -> Self {
        Self {
            db,
            file,
            module,
            model: SemanticModel::new(db, file),
        }
    }

    fn target(&self, attr: &ast::ExprAttribute) -> Option<(File, TextRange)> {
        // `pkg.sub.name` only. Do not guess from text if `pkg` is shadowed,
        // the receiver already has a type or the package declares `sub`.
        let Expr::Attribute(submodule) = attr.value.as_ref() else {
            return None;
        };
        if !matches!(submodule.value.as_ref(), Expr::Name(_)) {
            return None;
        }
        let Type::ModuleLiteral(package) = submodule.value.inferred_type(&self.model) else {
            return None;
        };
        let module = package.module(self.db);
        let qualified = format!("{}.{}", module.name(self.db), submodule.attr.as_str());
        let import = self
            .module
            .body
            .iter()
            .take_while(|stmt| stmt.start() < submodule.start())
            .filter_map(absolute_from)
            .find_map(|(import, name)| (name == qualified.as_str()).then_some(import))?;
        if !attr.value.inferred_type(&self.model).is_unknown()
            || !definitions_for_attribute(self.db, self.file, submodule).is_empty()
        {
            return None;
        }

        // Resolve inside the proven submodule via ty, including aliases. A
        // missing, ambiguous, or non-symbol landing is deliberately skipped.
        let definitions = definitions_for_imported_symbol(
            self.db,
            self.file,
            import,
            attr.attr.as_str(),
            ImportAliasResolution::ResolveAliases,
        );
        let [ResolvedDefinition::Definition(def)] = definitions.as_slice() else {
            return None;
        };
        let file = def.file(self.db);
        let parsed = parsed_module(self.db, file).load(self.db);
        let range = def.focus_range(self.db, &parsed);
        Some((range.file(), range.range()))
    }
}
