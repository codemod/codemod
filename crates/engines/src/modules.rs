//! What modules import and export, for the context that `ask()` shows a
//! decision model: which files a file uses, and which use it.

use std::path::Path;

use oxc::allocator::Allocator;
use oxc::ast::ast::{
    Declaration, ExportDefaultDeclarationKind, ImportDeclarationSpecifier, ModuleDeclaration,
};
use oxc::parser::Parser;
use oxc::span::SourceType;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{failure, message, read};

/// The body of a `read` message is the texts of the modules, one after another.
#[derive(Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
enum Request {
    /// The absolute path of what is at `path`, links resolved and in the
    /// letter case the disk has.
    RealPath { path: String },
    /// The facts of each module: its path, and the size of its text.
    Read {
        root: String,
        modules: Vec<(String, usize)>,
    },
}

pub(crate) fn run(input: &[u8]) -> Vec<u8> {
    let answered = read(input).and_then(|(request, body)| match request {
        Request::RealPath { path } => Ok(json!(dunce::canonicalize(path)
            .ok()
            .and_then(|real| Some(real.to_str()?.to_string())))),
        Request::Read { root, modules } => read_modules(&root, &modules, body).map(Value::from),
    });
    match answered {
        Ok(value) => message(&json!({ "value": value }), &[]),
        Err(why) => failure(why),
    }
}

fn read_modules(
    root: &str,
    modules: &[(String, usize)],
    mut texts: &[u8],
) -> Result<Vec<Value>, String> {
    let resolver = crate::resolver::resolver("");
    let mut out = Vec::with_capacity(modules.len());
    for (path, size) in modules {
        let (text, rest) = texts
            .split_at_checked(*size)
            .ok_or("the message is too short")?;
        texts = rest;
        let resolve = |specifier: &str| -> Option<String> {
            let from = Path::new(root).join(Path::new(path).parent()?);
            let found = resolver.resolve(&from, specifier).ok()?.full_path();
            let real = dunce::canonicalize(&found).unwrap_or(found);
            Some(real.to_str()?.to_string())
        };
        let text = std::str::from_utf8(text).map_err(|e| e.to_string())?;
        out.push(facts(Path::new(path), text, &resolve));
    }
    Ok(out)
}

/// `imports`: `[local, file, name]`; `reexports`: `[exported, file, name]`;
/// `aliases`: `[exported, local]`; `declared`: names; `stars`: files. A file
/// is null when its specifier leads to none, and a name for the whole module.
fn facts(path: &Path, text: &str, resolve: &dyn Fn(&str) -> Option<String>) -> Value {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::mjs());
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let (mut imports, mut reexports, mut aliases) = (Vec::new(), Vec::new(), Vec::new());
    let (mut declared, mut stars) = (Vec::new(), Vec::new());
    for statement in &parsed.program.body {
        match statement.as_module_declaration() {
            Some(ModuleDeclaration::ImportDeclaration(import)) if !import.import_kind.is_type() => {
                let file = resolve(&import.source.value);
                let before = imports.len();
                for specifier in import.specifiers.iter().flatten() {
                    use ImportDeclarationSpecifier::*;
                    let (local, name) = match specifier {
                        ImportSpecifier(s) if s.import_kind.is_type() => continue,
                        ImportSpecifier(s) => (&s.local, Some(s.imported.name().to_string())),
                        ImportDefaultSpecifier(s) => (&s.local, Some("default".to_string())),
                        ImportNamespaceSpecifier(s) => (&s.local, None),
                    };
                    imports.push(json!([local.name.as_str(), file, name]));
                }
                if imports.len() == before {
                    imports.push(json!(["", file, null]));
                }
            }
            Some(ModuleDeclaration::ExportNamedDeclaration(export))
                if !export.export_kind.is_type() =>
            {
                let file = export.source.as_ref().map(|source| resolve(&source.value));
                for s in &export.specifiers {
                    let (exported, local) = (s.exported.name(), s.local.name());
                    match &file {
                        Some(_) if s.export_kind.is_type() => {}
                        Some(file) => {
                            reexports.push(json!([exported.as_str(), file, local.as_str()]))
                        }
                        None => aliases.push(json!([exported.as_str(), local.as_str()])),
                    }
                }
                match &export.declaration {
                    Some(Declaration::VariableDeclaration(variables)) => {
                        for declarator in &variables.declarations {
                            for binding in declarator.id.get_binding_identifiers() {
                                declared.push(binding.name.to_string());
                            }
                        }
                    }
                    Some(other) => declared.extend(other.id().map(|id| id.name.to_string())),
                    None => {}
                }
            }
            Some(ModuleDeclaration::ExportDefaultDeclaration(export)) => {
                match &export.declaration {
                    // `export default name`: the name may be an import.
                    ExportDefaultDeclarationKind::Identifier(id) => {
                        aliases.push(json!(["default", id.name.as_str()]));
                    }
                    _ => declared.push("default".into()),
                }
            }
            Some(ModuleDeclaration::ExportAllDeclaration(export))
                if !export.export_kind.is_type() =>
            {
                let file = resolve(&export.source.value);
                match &export.exported {
                    Some(name) => reexports.push(json!([name.name().as_str(), file, null])),
                    None => stars.push(file),
                }
            }
            _ => {}
        }
    }
    json!({ "imports": imports, "reexports": reexports, "aliases": aliases, "declared": declared, "stars": stars })
}
