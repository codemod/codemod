//! OXC integration for parsing and semantic analysis.

use crate::cache::{
    hash_content, ExportedSymbol, FileSymbols, ImportedSymbol, Symbol, SymbolReference,
    EXPORT_EQUALS,
};
use crate::dataflow::{facts_from_semantic, FileFlow};
use crate::error::JsSemanticError;
use language_core::{ByteRange, SymbolKind};
use oxc::allocator::Allocator;
use oxc::ast::ast::{
    Argument, Declaration, ExportDefaultDeclarationKind, ExportNamedDeclaration, Expression,
    ImportDeclaration, ImportDeclarationSpecifier, ModuleDeclaration, ModuleExportName, Statement,
    TSExportAssignment, TSModuleReference,
};
use oxc::ast::AstKind;
use oxc::parser::Parser;
use oxc::semantic::{Scoping, SemanticBuilder, SymbolFlags};
use oxc::span::{GetSpan, SourceType, Span};
use std::path::Path;

/// How to parse `file_path`, by its extension. JavaScript files (`.js`,
/// `.mjs`, `.cjs`) are parsed with JSX on, as ast-grep's JavaScript grammar
/// does: React projects often keep components in `.js` files. TypeScript
/// keeps the extension's choice, since in `.ts` `<T>(x) => x` is a generic
/// arrow function, not JSX.
pub(crate) fn source_type_for(file_path: &Path) -> SourceType {
    let source_type = SourceType::from_path(file_path).unwrap_or_default();
    if source_type.is_javascript() {
        source_type.with_jsx(true)
    } else {
        source_type
    }
}

/// Parse a JavaScript/TypeScript file and extract semantic information.
pub fn parse_and_analyze(file_path: &Path, content: &str) -> Result<FileSymbols, JsSemanticError> {
    analyze(file_path, content, false, false).map(|(symbols, _)| symbols)
}

/// Parse a file once for its symbols and, when `with_flow` is set, its
/// value-flow facts from the same semantic model.
pub fn analyze(
    file_path: &Path,
    content: &str,
    with_flow: bool,
    legacy_syntax: bool,
) -> Result<(FileSymbols, Option<FileFlow>), JsSemanticError> {
    let allocator = Allocator::default();

    // Determine source type from file extension
    let source_type = source_type_for(file_path);

    // Parse the source
    let parser_return = Parser::new(&allocator, content, source_type).parse();

    if !parser_return.errors.is_empty() {
        let error_messages: Vec<String> =
            parser_return.errors.iter().map(|e| e.to_string()).collect();
        return Err(JsSemanticError::ParseError {
            path: file_path.to_path_buf(),
            message: error_messages.join("; "),
        });
    }

    let program = parser_return.program;

    // Build semantic information
    let semantic_return = SemanticBuilder::new().build(&program);

    if !semantic_return.errors.is_empty() {
        let error_messages: Vec<String> = semantic_return
            .errors
            .iter()
            .map(|e| e.to_string())
            .collect();
        return Err(JsSemanticError::ParseError {
            path: file_path.to_path_buf(),
            message: error_messages.join("; "),
        });
    }

    let semantic = semantic_return.semantic;
    let scoping = semantic.scoping();

    let mut file_symbols = FileSymbols {
        content_hash: hash_content(content),
        ..Default::default()
    };

    // Extract symbols from the symbol table
    for symbol_id in scoping.symbol_ids() {
        let name = scoping.symbol_name(symbol_id).to_string();
        let flags = scoping.symbol_flags(symbol_id);
        let span = scoping.symbol_span(symbol_id);

        let kind = symbol_flags_to_kind(flags);

        file_symbols.symbols.push(Symbol {
            name,
            kind,
            range: span_to_byte_range(span),
            symbol_id: symbol_id.index() as u32,
        });

        // TypeScript overload signatures and their implementation share
        // one OXC binding. Package exports name that binding; an entry point
        // should label the executable body, without moving symbol answers.
        if source_type.is_typescript() {
            for redeclaration in scoping.symbol_redeclarations(symbol_id) {
                if let AstKind::Function(function) =
                    semantic.nodes().kind(redeclaration.declaration)
                {
                    if function.body.is_some() {
                        file_symbols
                            .entry_function_bindings
                            .insert(span_to_byte_range(function.span), symbol_id.index() as u32);
                    }
                }
            }
        }

        // Extract references for this symbol
        for reference_id in scoping.get_resolved_reference_ids(symbol_id) {
            let reference = scoping.get_reference(*reference_id);
            // Get span from the semantic's reference_span method
            let ref_span = semantic.reference_span(reference);
            file_symbols.references.push(SymbolReference {
                symbol_id: symbol_id.index() as u32,
                range: span_to_byte_range(ref_span),
            });
        }
    }

    // Extract imports and exports from the AST
    for stmt in &program.body {
        // `import x = require("m")`: binds the module's `export =`. Only a
        // literal module; `import x = A.B` aliases a namespace, not a module.
        if let Statement::TSImportEqualsDeclaration(decl) = stmt {
            if let TSModuleReference::ExternalModuleReference(external) = &decl.module_reference {
                file_symbols.imports.push(ImportedSymbol {
                    local_name: decl.id.name.to_string(),
                    imported_name: Some(EXPORT_EQUALS.to_string()),
                    module_specifier: external.expression.value.to_string(),
                    range: span_to_byte_range(decl.span),
                    is_default: false,
                    is_namespace: false,
                });
            }
            continue;
        }
        // Use as_module_declaration() to check if this is a module declaration
        if let Some(module_decl) = stmt.as_module_declaration() {
            match module_decl {
                ModuleDeclaration::ImportDeclaration(import_decl) => {
                    extract_imports(import_decl, &mut file_symbols);
                }
                ModuleDeclaration::ExportNamedDeclaration(export_decl) => {
                    extract_named_exports(export_decl, &mut file_symbols, scoping);
                }
                ModuleDeclaration::ExportDefaultDeclaration(export_decl) => {
                    let range = span_to_byte_range(export_decl.span);
                    let local_symbol_id = match &export_decl.declaration {
                        ExportDefaultDeclarationKind::Identifier(id) => id
                            .reference_id
                            .get()
                            .and_then(|reference| scoping.get_reference(reference).symbol_id())
                            .map(|symbol| symbol.index() as u32)
                            .or_else(|| {
                                file_symbols
                                    .symbols
                                    .iter()
                                    .find(|s| s.name == id.name.as_str())
                                    .map(|s| s.symbol_id)
                            }),
                        // `export default function Name() {}` / `class Name {}`:
                        // the default export is that binding, so uses through
                        // default imports are its references.
                        ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                            function.id.as_ref().and_then(|id| {
                                let range = span_to_byte_range(id.span);
                                file_symbols
                                    .symbols
                                    .iter()
                                    .find(|s| s.range == range)
                                    .map(|s| s.symbol_id)
                            })
                        }
                        ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                            class.id.as_ref().and_then(|id| {
                                let range = span_to_byte_range(id.span);
                                file_symbols
                                    .symbols
                                    .iter()
                                    .find(|s| s.range == range)
                                    .map(|s| s.symbol_id)
                            })
                        }
                        _ => None,
                    };
                    file_symbols.exports.push(ExportedSymbol {
                        name: "default".to_string(),
                        local_symbol_id,
                        range,
                        is_default: true,
                        re_export_from: None,
                        local_name: None,
                        specifier_range: None,
                        local_range: None,
                    });
                }
                ModuleDeclaration::ExportAllDeclaration(export_all) => {
                    let range = span_to_byte_range(export_all.span);
                    // `export * as ns from './x'` exports a single namespace
                    // binding named `ns`; plain `export *` forwards every name.
                    let name = export_all
                        .exported
                        .as_ref()
                        .map(|n| n.name().to_string())
                        .unwrap_or_else(|| "*".to_string());
                    file_symbols.exports.push(ExportedSymbol {
                        name,
                        local_symbol_id: None,
                        range,
                        is_default: false,
                        re_export_from: Some(export_all.source.value.to_string()),
                        local_name: None,
                        specifier_range: None,
                        local_range: None,
                    });
                }
                ModuleDeclaration::TSExportAssignment(assignment) => {
                    file_symbols
                        .exports
                        .push(export_equals(assignment, scoping));
                }
                _ => {}
            }
        }
    }

    if source_type.is_typescript() {
        // Parentheses and type assertions do not stop the initializer from
        // being the exported binding's function. Record its binding only
        // for entry-point queries; call graph names and symbol spans are
        // unchanged.
        for node in semantic.nodes().iter() {
            let AstKind::VariableDeclarator(declaration) = node.kind() else {
                continue;
            };
            let (Some(binding), Some(init)) =
                (declaration.id.get_binding_identifier(), &declaration.init)
            else {
                continue;
            };
            let function = init.get_inner_expression();
            if function.span() != init.span()
                && matches!(
                    function,
                    Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
                )
            {
                file_symbols.entry_function_bindings.insert(
                    span_to_byte_range(function.span()),
                    binding.symbol_id().index() as u32,
                );
            }
        }
    }

    file_symbols.dynamic_imports = destructured_dynamic_imports(&semantic);

    let flow = with_flow.then(|| facts_from_semantic(&semantic, content, legacy_syntax));
    Ok((file_symbols, flow))
}

/// `const { a, b: c } = await import("./m")`, also through a local helper
/// such as `const load = () => import("./m")` (`await load()`): each
/// destructured name binds that export of the module, as a named import does.
fn destructured_dynamic_imports(semantic: &oxc::semantic::Semantic) -> Vec<ImportedSymbol> {
    use oxc::ast::ast::{BindingPatternKind, FunctionBody};
    use oxc::ast::AstKind;

    /// The module a returned `import("m")` loads.
    fn returned_import(body: &FunctionBody, expression: bool) -> Option<String> {
        let returned = match body.statements.as_slice() {
            [Statement::ExpressionStatement(statement)] if expression => &statement.expression,
            [Statement::ReturnStatement(statement)] => statement.argument.as_ref()?,
            _ => return None,
        };
        imported_module(returned)
    }
    fn imported_module(expression: &Expression) -> Option<String> {
        match expression.without_parentheses() {
            Expression::ImportExpression(import) => match &import.source {
                Expression::StringLiteral(source) => Some(source.value.to_string()),
                _ => None,
            },
            Expression::AwaitExpression(inner) => imported_module(&inner.argument),
            _ => None,
        }
    }

    let scoping = semantic.scoping();
    // Local helpers that only return `import("m")`, by binding.
    let mut loaders: std::collections::HashMap<oxc::semantic::SymbolId, String> =
        std::collections::HashMap::new();
    for node in semantic.nodes().iter() {
        let (id, module) = match node.kind() {
            AstKind::VariableDeclarator(decl) => {
                let BindingPatternKind::BindingIdentifier(id) = &decl.id.kind else {
                    continue;
                };
                let module = match decl.init.as_ref().map(|init| init.without_parentheses()) {
                    Some(Expression::ArrowFunctionExpression(arrow)) => {
                        returned_import(&arrow.body, arrow.expression)
                    }
                    Some(Expression::FunctionExpression(function)) if !function.generator => {
                        function
                            .body
                            .as_ref()
                            .and_then(|body| returned_import(body, false))
                    }
                    _ => None,
                };
                (&**id, module)
            }
            // Calling a generator returns an iterator, not its return value.
            AstKind::Function(function) if !function.generator => {
                let Some(id) = &function.id else { continue };
                let module = function
                    .body
                    .as_ref()
                    .and_then(|body| returned_import(body, false));
                (id, module)
            }
            _ => continue,
        };
        if let (Some(symbol), Some(module)) = (id.symbol_id.get(), module) {
            // This is a binding-level inference, not a reaching-definitions
            // analysis. Even writes in another scope or branch may change the
            // helper before a call. A `var` redeclaration (including in a
            // `for...of` head) can also write without an OXC write reference.
            if scoping
                .get_resolved_references(symbol)
                .any(|r| r.is_write())
                || scoping.symbol_redeclarations(symbol).iter().any(|decl| {
                    if decl.span == id.span {
                        return false;
                    }
                    let nodes = semantic.nodes();
                    match nodes.kind(decl.declaration) {
                        // TypeScript overload signatures only declare types.
                        AstKind::Function(function) => function.body.is_some(),
                        // A bare `var x;` doesn't assign to x, except in a
                        // loop head where x receives each key or value.
                        AstKind::VariableDeclarator(other) => {
                            other.init.is_some()
                                || matches!(
                                    nodes.parent_kind(nodes.parent_id(decl.declaration)),
                                    AstKind::ForInStatement(_) | AstKind::ForOfStatement(_)
                                )
                        }
                        _ => true,
                    }
                })
            {
                continue;
            }
            loaders.insert(symbol, module);
        }
    }

    let mut imports = Vec::new();
    for node in semantic.nodes().iter() {
        let AstKind::VariableDeclarator(decl) = node.kind() else {
            continue;
        };
        let BindingPatternKind::ObjectPattern(object) = &decl.id.kind else {
            continue;
        };
        let Some(init) = &decl.init else { continue };
        // `import()` and the helpers above return promises. Destructuring a
        // promise itself doesn't read from the module namespace.
        let Expression::AwaitExpression(awaited) = init.without_parentheses() else {
            continue;
        };
        let init = awaited.argument.without_parentheses();
        let module = match init {
            Expression::ImportExpression(_) => imported_module(init),
            Expression::CallExpression(call) if call.arguments.is_empty() => {
                match call.callee.without_parentheses() {
                    Expression::Identifier(callee) => callee
                        .reference_id
                        .get()
                        .and_then(|reference| scoping.get_reference(reference).symbol_id())
                        .and_then(|symbol| loaders.get(&symbol).cloned()),
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(module) = module else { continue };
        for property in &object.properties {
            let leaf = match &property.value.kind {
                BindingPatternKind::AssignmentPattern(assignment) => &assignment.left.kind,
                other => other,
            };
            let (BindingPatternKind::BindingIdentifier(local), Some(key)) =
                (leaf, property.key.static_name())
            else {
                continue;
            };
            imports.push(ImportedSymbol {
                local_name: local.name.to_string(),
                imported_name: Some(key.to_string()),
                module_specifier: module.clone(),
                range: span_to_byte_range(property.span),
                is_default: false,
                is_namespace: false,
            });
        }
    }
    imports
}

/// `export = x` as an export named [`EXPORT_EQUALS`]: `x` is the local
/// binding it exports, `export = require("m")` forwards `m`'s own
/// `export =`, and any other expression is the value at the export site.
fn export_equals(assignment: &TSExportAssignment, scoping: &Scoping) -> ExportedSymbol {
    let mut export = ExportedSymbol {
        name: EXPORT_EQUALS.to_string(),
        local_symbol_id: None,
        range: span_to_byte_range(assignment.span),
        is_default: false,
        re_export_from: None,
        local_name: None,
        specifier_range: None,
        local_range: None,
    };
    match assignment.expression.without_parentheses() {
        Expression::Identifier(id) => {
            export.local_symbol_id = id
                .reference_id
                .get()
                .and_then(|reference| scoping.get_reference(reference).symbol_id())
                .map(|symbol| symbol.index() as u32);
        }
        Expression::CallExpression(call) if call.callee.is_specific_id("require") => {
            if let [Argument::StringLiteral(module)] = call.arguments.as_slice() {
                export.re_export_from = Some(module.value.to_string());
                export.local_name = Some(EXPORT_EQUALS.to_string());
            }
        }
        _ => {}
    }
    export
}

/// Convert OXC Span to ByteRange.
pub fn span_to_byte_range(span: Span) -> ByteRange {
    ByteRange::new(span.start, span.end)
}

/// Convert OXC SymbolFlags to SymbolKind.
fn symbol_flags_to_kind(flags: SymbolFlags) -> SymbolKind {
    if flags.contains(SymbolFlags::Function) {
        SymbolKind::Function
    } else if flags.contains(SymbolFlags::Class) {
        SymbolKind::Class
    } else if flags.contains(SymbolFlags::Interface) {
        SymbolKind::Interface
    } else if flags.contains(SymbolFlags::TypeAlias) {
        SymbolKind::Type
    } else if flags.contains(SymbolFlags::Enum) {
        SymbolKind::Enum
    } else if flags.contains(SymbolFlags::EnumMember) {
        SymbolKind::EnumMember
    } else if flags.contains(SymbolFlags::ConstVariable) {
        SymbolKind::Constant
    } else if flags.contains(SymbolFlags::FunctionScopedVariable)
        || flags.contains(SymbolFlags::BlockScopedVariable)
    {
        SymbolKind::Variable
    } else if flags.contains(SymbolFlags::Import) {
        SymbolKind::Import
    } else if flags.contains(SymbolFlags::TypeParameter) {
        SymbolKind::TypeParameter
    } else {
        SymbolKind::Unknown
    }
}

/// Extract import information from an import declaration.
fn extract_imports(import_decl: &ImportDeclaration, file_symbols: &mut FileSymbols) {
    let module_specifier = import_decl.source.value.to_string();

    if let Some(specifiers) = &import_decl.specifiers {
        for spec in specifiers {
            match spec {
                ImportDeclarationSpecifier::ImportSpecifier(named) => {
                    file_symbols.imports.push(ImportedSymbol {
                        local_name: named.local.name.to_string(),
                        imported_name: Some(named.imported.name().to_string()),
                        module_specifier: module_specifier.clone(),
                        range: span_to_byte_range(named.span),
                        is_default: false,
                        is_namespace: false,
                    });
                }
                ImportDeclarationSpecifier::ImportDefaultSpecifier(default) => {
                    file_symbols.imports.push(ImportedSymbol {
                        local_name: default.local.name.to_string(),
                        imported_name: None,
                        module_specifier: module_specifier.clone(),
                        range: span_to_byte_range(default.span),
                        is_default: true,
                        is_namespace: false,
                    });
                }
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(ns) => {
                    file_symbols.imports.push(ImportedSymbol {
                        local_name: ns.local.name.to_string(),
                        imported_name: None,
                        module_specifier: module_specifier.clone(),
                        range: span_to_byte_range(ns.span),
                        is_default: false,
                        is_namespace: true,
                    });
                }
            }
        }
    }
}

/// Extract named export information.
/// The symbol a declaration binds at `span`; by name only when no symbol is
/// there. A name alone could find a parameter or a nested local of the same
/// name declared earlier in the file.
fn declared_symbol(file_symbols: &FileSymbols, name: &str, span: Span) -> Option<u32> {
    let range = span_to_byte_range(span);
    file_symbols
        .symbols
        .iter()
        .find(|s| s.range == range)
        .or_else(|| file_symbols.symbols.iter().find(|s| s.name == name))
        .map(|s| s.symbol_id)
}

fn extract_named_exports(
    export_decl: &ExportNamedDeclaration,
    file_symbols: &mut FileSymbols,
    scoping: &Scoping,
) {
    let range = span_to_byte_range(export_decl.span);
    let re_export_from = export_decl.source.as_ref().map(|s| s.value.to_string());

    // Export specifiers (export { a, b })
    for spec in &export_decl.specifiers {
        let name = spec.exported.name().to_string();
        let local_name = spec.local.name().to_string();

        // A re-export (`export { a } from './x'`) has no local binding, even
        // when the barrel happens to declare something with the same name.
        let local_symbol_id = if re_export_from.is_some() {
            None
        } else {
            // The binding the name refers to here, not the first symbol
            // with that name.
            let resolved = match &spec.local {
                ModuleExportName::IdentifierReference(id) => id
                    .reference_id
                    .get()
                    .and_then(|reference| scoping.get_reference(reference).symbol_id())
                    .map(|symbol| symbol.index() as u32),
                _ => None,
            };
            resolved.or_else(|| {
                file_symbols
                    .symbols
                    .iter()
                    .find(|s| s.name == local_name)
                    .map(|s| s.symbol_id)
            })
        };

        file_symbols.exports.push(ExportedSymbol {
            name,
            local_symbol_id,
            range,
            is_default: false,
            re_export_from: re_export_from.clone(),
            local_name: Some(local_name),
            specifier_range: Some(span_to_byte_range(spec.span)),
            local_range: Some(span_to_byte_range(spec.local.span())),
        });
    }

    // Export declaration (export const x = ...)
    if let Some(decl) = &export_decl.declaration {
        match decl {
            Declaration::VariableDeclaration(var_decl) => {
                for declarator in &var_decl.declarations {
                    if let Some(id) = declarator.id.get_binding_identifier() {
                        let name_str = id.name.to_string();
                        let local_symbol_id = declared_symbol(file_symbols, &name_str, id.span);

                        file_symbols.exports.push(ExportedSymbol {
                            name: name_str,
                            local_symbol_id,
                            range,
                            is_default: false,
                            re_export_from: None,
                            local_name: None,
                            specifier_range: None,
                            local_range: None,
                        });
                    }
                }
            }
            Declaration::FunctionDeclaration(func_decl) => {
                if let Some(id) = &func_decl.id {
                    let name = id.name.to_string();
                    let local_symbol_id = declared_symbol(file_symbols, &name, id.span);

                    file_symbols.exports.push(ExportedSymbol {
                        name,
                        local_symbol_id,
                        range,
                        is_default: false,
                        re_export_from: None,
                        local_name: None,
                        specifier_range: None,
                        local_range: None,
                    });
                }
            }
            Declaration::ClassDeclaration(class_decl) => {
                if let Some(id) = &class_decl.id {
                    let name = id.name.to_string();
                    let local_symbol_id = declared_symbol(file_symbols, &name, id.span);

                    file_symbols.exports.push(ExportedSymbol {
                        name,
                        local_symbol_id,
                        range,
                        is_default: false,
                        re_export_from: None,
                        local_name: None,
                        specifier_range: None,
                        local_range: None,
                    });
                }
            }
            Declaration::TSTypeAliasDeclaration(type_alias) => {
                let name = type_alias.id.name.to_string();
                let local_symbol_id = declared_symbol(file_symbols, &name, type_alias.id.span);

                file_symbols.exports.push(ExportedSymbol {
                    name,
                    local_symbol_id,
                    range,
                    is_default: false,
                    re_export_from: None,
                    local_name: None,
                    specifier_range: None,
                    local_range: None,
                });
            }
            Declaration::TSInterfaceDeclaration(interface_decl) => {
                let name = interface_decl.id.name.to_string();
                let local_symbol_id = declared_symbol(file_symbols, &name, interface_decl.id.span);

                file_symbols.exports.push(ExportedSymbol {
                    name,
                    local_symbol_id,
                    range,
                    is_default: false,
                    re_export_from: None,
                    local_name: None,
                    specifier_range: None,
                    local_range: None,
                });
            }
            Declaration::TSEnumDeclaration(enum_decl) => {
                let name = enum_decl.id.name.to_string();
                let local_symbol_id = declared_symbol(file_symbols, &name, enum_decl.id.span);

                file_symbols.exports.push(ExportedSymbol {
                    name,
                    local_symbol_id,
                    range,
                    is_default: false,
                    re_export_from: None,
                    local_name: None,
                    specifier_range: None,
                    local_range: None,
                });
            }
            _ => {}
        }
    }
}

/// Find the symbol at a given byte range using the semantic model.
pub fn find_symbol_at_range(file_symbols: &FileSymbols, range: ByteRange) -> Option<&Symbol> {
    // First try to find an exact match or containing symbol
    file_symbols.find_symbol_at(range)
}

/// Find references in a file symbols to a given symbol ID.
#[allow(dead_code)]
pub fn find_references_in_file(
    file_symbols: &FileSymbols,
    symbol_id: u32,
) -> Vec<&SymbolReference> {
    file_symbols.find_references_to(symbol_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn javascript_files_parse_jsx_like_ast_grep() {
        let content = "const Local = () => null;\nexport default <Local />;\n";
        for name in ["page.js", "page.mjs", "page.cjs", "page.jsx"] {
            let symbols = parse_and_analyze(Path::new(name), content)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let local = symbols.symbols.iter().find(|s| s.name == "Local");
            assert!(local.is_some(), "{name}");
            assert!(
                build_file_flow_ok(name, content),
                "{name}: value flow should parse too"
            );
        }
    }

    fn build_file_flow_ok(name: &str, content: &str) -> bool {
        crate::dataflow::build_file_flow(Path::new(name), content).is_ok()
    }

    #[test]
    fn typescript_keeps_generic_arrows_and_refuses_jsx() {
        let generic = "const id = <T,>(x: T) => x;\nconst id2 = <T>(x: T): T => x;\n";
        assert!(parse_and_analyze(Path::new("id.ts"), generic).is_ok());
        assert!(parse_and_analyze(Path::new("id.mts"), generic).is_ok());
        // In `.ts`, `<Local />` is not JSX.
        let jsx = "const Local = () => null;\nexport default <Local />;\n";
        assert!(parse_and_analyze(Path::new("page.ts"), jsx).is_err());
        assert!(parse_and_analyze(Path::new("page.tsx"), jsx).is_ok());
    }

    #[test]
    fn test_parse_simple_function() {
        let content = r#"
function greet(name: string): string {
    return "Hello, " + name;
}
        "#;

        let result = parse_and_analyze(Path::new("test.ts"), content);
        assert!(result.is_ok());

        let symbols = result.unwrap();
        assert!(!symbols.symbols.is_empty());

        // Should have the function and parameter
        let func = symbols.symbols.iter().find(|s| s.name == "greet");
        assert!(func.is_some());
        assert_eq!(func.unwrap().kind, SymbolKind::Function);

        let param = symbols.symbols.iter().find(|s| s.name == "name");
        assert!(param.is_some());
    }

    #[test]
    fn test_parse_imports() {
        let content = r#"
import React from 'react';
import { useState, useEffect } from 'react';
import * as utils from './utils';
        "#;

        let result = parse_and_analyze(Path::new("test.tsx"), content);
        assert!(result.is_ok());

        let symbols = result.unwrap();
        assert_eq!(symbols.imports.len(), 4);

        // Default import
        let react_import = symbols.imports.iter().find(|i| i.local_name == "React");
        assert!(react_import.is_some());
        assert!(react_import.unwrap().is_default);

        // Named imports
        let use_state = symbols.imports.iter().find(|i| i.local_name == "useState");
        assert!(use_state.is_some());
        assert!(!use_state.unwrap().is_default);

        // Namespace import
        let utils_import = symbols.imports.iter().find(|i| i.local_name == "utils");
        assert!(utils_import.is_some());
        assert!(utils_import.unwrap().is_namespace);
    }

    #[test]
    fn test_parse_exports() {
        let content = r#"
export const FOO = 'foo';
export function bar() {}
export default class MyClass {}
export { something } from './other';
        "#;

        let result = parse_and_analyze(Path::new("test.ts"), content);
        assert!(result.is_ok());

        let symbols = result.unwrap();
        assert!(!symbols.exports.is_empty());

        // Named export
        let foo_export = symbols.exports.iter().find(|e| e.name == "FOO");
        assert!(foo_export.is_some());
        assert!(!foo_export.unwrap().is_default);

        // Default export
        let default_export = symbols.exports.iter().find(|e| e.is_default);
        assert!(default_export.is_some());

        // Re-export
        let re_export = symbols.exports.iter().find(|e| e.name == "something");
        assert!(re_export.is_some());
        assert!(re_export.unwrap().re_export_from.is_some());
    }

    #[test]
    fn test_parse_references() {
        let content = r#"
const x = 1;
const y = x + 2;
console.log(x, y);
        "#;

        let result = parse_and_analyze(Path::new("test.ts"), content);
        assert!(result.is_ok());

        let symbols = result.unwrap();

        // Should have references to x
        let x_symbol = symbols.symbols.iter().find(|s| s.name == "x");
        assert!(x_symbol.is_some());

        let x_refs = symbols.find_references_to(x_symbol.unwrap().symbol_id);
        assert!(!x_refs.is_empty());
    }

    #[test]
    fn test_parse_error_handling() {
        let content = r#"
function broken( {
    // Missing closing paren
}
        "#;

        let result = parse_and_analyze(Path::new("test.ts"), content);
        assert!(result.is_err());

        match result {
            Err(JsSemanticError::ParseError { path, message }) => {
                assert_eq!(path, PathBuf::from("test.ts"));
                assert!(!message.is_empty());
            }
            _ => panic!("Expected ParseError"),
        }
    }
}
