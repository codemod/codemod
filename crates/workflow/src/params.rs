//! The parameters a workflow declares: the members of the type its context
//! takes (`WorkflowContext<Params>`), with their doc comments, so a launcher
//! can offer them for editing.

use oxc::allocator::Allocator;
use std::path::Path;

use oxc::ast::ast::{Declaration, PropertyKey, Statement, TSSignature, TSType, TSTypeName};
use oxc::parser::Parser;
use oxc::span::{GetSpan, SourceType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredParam {
    pub name: String,
    /// The member's type as written (`string`, `boolean | string`).
    pub type_text: String,
    pub optional: bool,
    /// Its doc comment, without the comment markers and tags.
    pub description: Option<String>,
    /// Its doc comment's `@default` tag: JSON when it parses as JSON
    /// (`@default 2`, `@default "api"`), else the text.
    pub default: Option<serde_json::Value>,
    /// Its doc comment has a `@secret` tag: the value is a credential. The
    /// run uses it, but records, events and logs show
    /// `[redacted:param.<name>]` in its place, and a resume takes it again
    /// (`--param`).
    pub secret: bool,
}

/// The parameters `source` declares, in declaration order; none when it
/// declares no type for them or does not parse. The type is the one the
/// default export's context names: `WorkflowContext<Params>`,
/// `WorkflowContext<{ ... }>`, `{ params: Params }` or
/// `{ params: { ... } }`; else the one `WorkflowContext<...>` names
/// anywhere; else `Params`. A named type is an interface or a type alias of
/// an object type declared in `source` (see [`declared_params_in`] for one
/// imported).
pub fn declared_params(source: &str) -> Vec<DeclaredParam> {
    declared(source, None, None, 0).0
}

/// Like [`declared_params`], for the workflow file at `path` holding
/// `source`: a type it imports from a relative module (`./params.ts`) is
/// read from there.
pub fn declared_params_in(path: &Path, source: &str) -> Vec<DeclaredParam> {
    declared(source, path.parent(), None, 0).0
}

/// The parameters the workflow file at `path` declares, `workflow.ts` or
/// `workflow.yaml`; none when it cannot be read. YAML has no way to say that
/// a parameter is required, so its parameters are all optional, by name.
pub fn workflow_params(path: &Path) -> Vec<DeclaredParam> {
    use butterflow_models::schema::SimpleSchemaType;

    let Ok(source) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    if crate::engine::is_typescript(path) {
        return declared_params_in(path, &source);
    }
    let Ok(parsed) = serde_yaml::from_str::<butterflow_models::Workflow>(&source) else {
        return Vec::new();
    };
    let mut params: Vec<DeclaredParam> = parsed
        .params
        .map(|params| params.schema.properties)
        .unwrap_or_default()
        .into_iter()
        .map(|(name, property)| {
            let (type_text, default, secret) = match property.schema {
                SimpleSchemaType::String {
                    default,
                    secret,
                    one_of,
                    ..
                } => {
                    let values: Vec<String> = one_of
                        .into_iter()
                        .flatten()
                        .flat_map(|variant| variant.enum_values.unwrap_or_default())
                        .map(|value| format!("{value:?}"))
                        .collect();
                    let type_text = if values.is_empty() {
                        "string".to_string()
                    } else {
                        values.join(" | ")
                    };
                    (
                        type_text,
                        default.map(serde_json::Value::from),
                        secret == Some(true),
                    )
                }
                SimpleSchemaType::Number { default } => (
                    "number".to_string(),
                    default.map(serde_json::Value::Number),
                    false,
                ),
                SimpleSchemaType::Boolean { default } => (
                    "boolean".to_string(),
                    default.map(serde_json::Value::from),
                    false,
                ),
                SimpleSchemaType::Array { .. } => ("array".to_string(), None, false),
                SimpleSchemaType::Object { .. } => ("object".to_string(), None, false),
            };
            DeclaredParam {
                name,
                type_text,
                optional: true,
                description: property.description.or(property.name),
                default,
                secret,
            }
        })
        .collect();
    params.sort_by(|a, b| a.name.cmp(&b.name));
    params
}

/// How deep imports are followed to find the parameters' type.
const MAX_IMPORT_DEPTH: usize = 4;

/// Where a file's parameters are declared.
enum ParamsType<'p, 'a> {
    /// Members written where the context's type is.
    Inline(&'p oxc::allocator::Vec<'a, TSSignature<'a>>),
    /// A type of that name.
    Named(String),
}

/// The parameters `source` declares (or, given `name`, the members of the
/// type of that name it declares or imports), and the starts of the doc
/// comments in `source` they were read from. `dir`: the file's directory,
/// for imports.
fn declared(
    source: &str,
    dir: Option<&Path>,
    name: Option<&str>,
    depth: usize,
) -> (Vec<DeclaredParam>, Vec<u32>) {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if !parsed.errors.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let program = &parsed.program;
    let wanted = match name {
        Some(name) => ParamsType::Named(name.to_string()),
        None => params_type(program).unwrap_or_else(|| {
            ParamsType::Named(context_type_name(source).unwrap_or_else(|| "Params".to_string()))
        }),
    };
    let name = match wanted {
        ParamsType::Inline(members) => return members_of(source, program, members),
        ParamsType::Named(name) => name,
    };

    let declarations = program.body.iter().filter_map(|statement| match statement {
        Statement::ExportNamedDeclaration(export) => export.declaration.as_ref(),
        other => other.as_declaration(),
    });
    for declaration in declarations {
        let members = match declaration {
            Declaration::TSInterfaceDeclaration(interface) if interface.id.name == name => {
                &interface.body.body
            }
            Declaration::TSTypeAliasDeclaration(alias) if alias.id.name == name => {
                match &alias.type_annotation {
                    TSType::TSTypeLiteral(literal) => &literal.members,
                    _ => continue,
                }
            }
            _ => continue,
        };
        return members_of(source, program, members);
    }
    // Imported (or re-exported) from a relative module.
    let (Some(dir), true) = (dir, depth < MAX_IMPORT_DEPTH) else {
        return (Vec::new(), Vec::new());
    };
    for (module, imported) in imports_of(program, &name) {
        let Some(path) = resolve_relative(dir, &module) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let (params, _) = declared(&text, path.parent(), Some(&imported), depth + 1);
        if !params.is_empty() {
            return (params, Vec::new());
        }
    }
    (Vec::new(), Vec::new())
}

/// The modules `program` imports or re-exports the type `name` from, with
/// its name there.
fn imports_of(program: &oxc::ast::ast::Program<'_>, name: &str) -> Vec<(String, String)> {
    use oxc::ast::ast::ImportDeclarationSpecifier;
    let mut found = Vec::new();
    for statement in &program.body {
        match statement {
            Statement::ImportDeclaration(import) => {
                for specifier in import.specifiers.iter().flatten() {
                    if let ImportDeclarationSpecifier::ImportSpecifier(specifier) = specifier {
                        if specifier.local.name == name {
                            found.push((
                                import.source.value.to_string(),
                                specifier.imported.name().to_string(),
                            ));
                        }
                    }
                }
            }
            Statement::ExportNamedDeclaration(export) => {
                let Some(module) = &export.source else {
                    continue;
                };
                for specifier in &export.specifiers {
                    if specifier.exported.name() == name {
                        found.push((module.value.to_string(), specifier.local.name().to_string()));
                    }
                }
            }
            _ => {}
        }
    }
    found
}

/// The file a relative module specifier names, from `dir`: as written,
/// with a TypeScript extension, `.js` written for `.ts`, or an index file.
fn resolve_relative(dir: &Path, module: &str) -> Option<std::path::PathBuf> {
    if !(module.starts_with("./") || module.starts_with("../")) {
        return None;
    }
    let base = dir.join(module);
    let mut candidates = vec![base.clone()];
    for extension in ["ts", "mts", "d.ts", "js", "mjs"] {
        candidates.push(std::path::PathBuf::from(format!(
            "{}.{extension}",
            base.display()
        )));
    }
    for (written, source) in [("js", "ts"), ("mjs", "mts")] {
        if base.extension().is_some_and(|e| e == written) {
            candidates.push(base.with_extension(source));
        }
    }
    candidates.push(base.join("index.ts"));
    candidates.into_iter().find(|path| path.is_file())
}

/// Where the default export's context declares the parameters, if it says.
fn params_type<'p, 'a>(program: &'p oxc::ast::ast::Program<'a>) -> Option<ParamsType<'p, 'a>> {
    use oxc::ast::ast::{BindingPatternKind, ExportDefaultDeclarationKind, Expression};
    let first_param = |params: &'p oxc::ast::ast::FormalParameters<'a>| {
        params
            .items
            .first()
            .and_then(|param| param.pattern.type_annotation.as_ref())
            .map(|annotation| &annotation.type_annotation)
    };
    let of_expression = |expression: &'p Expression<'a>| match expression {
        Expression::ArrowFunctionExpression(arrow) => first_param(&arrow.params),
        Expression::FunctionExpression(function) => first_param(&function.params),
        _ => None,
    };
    let export = program.body.iter().find_map(|statement| match statement {
        Statement::ExportDefaultDeclaration(export) => Some(export),
        _ => None,
    })?;
    let context = match &export.declaration {
        ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
            first_param(&function.params)
        }
        ExportDefaultDeclarationKind::ArrowFunctionExpression(arrow) => first_param(&arrow.params),
        ExportDefaultDeclarationKind::FunctionExpression(function) => first_param(&function.params),
        // `export default main`, of a function declared in the file.
        ExportDefaultDeclarationKind::Identifier(id) => {
            program.body.iter().find_map(|statement| match statement {
                Statement::FunctionDeclaration(function)
                    if function.id.as_ref().is_some_and(|f| f.name == id.name) =>
                {
                    first_param(&function.params)
                }
                Statement::VariableDeclaration(variables) => variables
                    .declarations
                    .iter()
                    .find_map(|declarator| match &declarator.id.kind {
                        BindingPatternKind::BindingIdentifier(binding)
                            if binding.name == id.name =>
                        {
                            declarator.init.as_ref().and_then(of_expression)
                        }
                        _ => None,
                    }),
                _ => None,
            })
        }
        _ => None,
    }?;
    let params = match context {
        // `WorkflowContext<P>`
        TSType::TSTypeReference(reference) if matches!(&reference.type_name, TSTypeName::IdentifierReference(id) if id.name == "WorkflowContext") => {
            reference.type_arguments.as_ref()?.params.first()?
        }
        // `{ params: P }`
        TSType::TSTypeLiteral(literal) => literal.members.iter().find_map(|member| {
            let TSSignature::TSPropertySignature(property) = member else {
                return None;
            };
            let named = match &property.key {
                PropertyKey::StaticIdentifier(id) => id.name == "params",
                PropertyKey::StringLiteral(s) => s.value == "params",
                _ => false,
            };
            named
                .then_some(property.type_annotation.as_ref())
                .flatten()
                .map(|annotation| &annotation.type_annotation)
        })?,
        _ => return None,
    };
    match params {
        TSType::TSTypeLiteral(literal) => Some(ParamsType::Inline(&literal.members)),
        TSType::TSTypeReference(reference) => match &reference.type_name {
            TSTypeName::IdentifierReference(id) => Some(ParamsType::Named(id.name.to_string())),
            _ => None,
        },
        _ => None,
    }
}

/// The parameters `members` declare, and the starts of the doc comments
/// they were read from.
fn members_of(
    source: &str,
    program: &oxc::ast::ast::Program<'_>,
    members: &[TSSignature<'_>],
) -> (Vec<DeclaredParam>, Vec<u32>) {
    let mut comments = Vec::new();
    let params = members
        .iter()
        .filter_map(|member| {
            let TSSignature::TSPropertySignature(property) = member else {
                return None;
            };
            let name = match &property.key {
                PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                PropertyKey::StringLiteral(s) => s.value.to_string(),
                _ => return None,
            };
            let type_text = property
                .type_annotation
                .as_ref()
                .map(|annotation| {
                    let span = annotation.type_annotation.span();
                    source[span.start as usize..span.end as usize].to_string()
                })
                .unwrap_or_default();
            let start = property.span.start;
            let comment = program
                .comments
                .iter()
                .rfind(|comment| comment.span.end <= start)
                .filter(|comment| {
                    source[comment.span.end as usize..start as usize]
                        .trim()
                        .is_empty()
                });
            if let Some(comment) = comment {
                comments.push(comment.span.start);
            }
            let (description, default, secret) = comment
                .map(|comment| doc(&source[comment.span.start as usize..comment.span.end as usize]))
                .unwrap_or_default();
            Some(DeclaredParam {
                name,
                type_text,
                optional: property.optional,
                description,
                default,
                secret,
            })
        })
        .collect();
    (params, comments)
}

/// Whether every value of the type is text: `string`, a string literal, or a
/// union of those. A `--param` for such a parameter is kept as given rather
/// than read as JSON, so `--param version=4` stays `"4"`.
pub fn is_string_type(type_text: &str) -> bool {
    let members: Vec<&str> = type_text
        .trim()
        .trim_start_matches('|')
        .split('|')
        .map(str::trim)
        .collect();
    !type_text.trim().is_empty()
        && members.iter().all(|member| {
            *member == "string"
                || [('"', '"'), ('\'', '\''), ('`', '`')]
                    .iter()
                    .any(|(open, close)| {
                        member.len() >= 2 && member.starts_with(*open) && member.ends_with(*close)
                    })
        })
}

/// The names of the parameters `source` declares as text (see
/// [`is_string_type`]).
pub fn string_params(source: &str) -> Vec<String> {
    declared_params(source)
        .into_iter()
        .filter(|param| is_string_type(&param.type_text))
        .map(|param| param.name)
        .collect()
}

/// The name in the first `WorkflowContext<Name>` of the source.
fn context_type_name(source: &str) -> Option<String> {
    let name = extract_context_type(source)?;
    (!name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '$'))
    .then(|| name.to_string())
}

/// The text between `WorkflowContext<` and its closing `>`.
fn extract_context_type(source: &str) -> Option<&str> {
    let start = source.find("WorkflowContext<")? + "WorkflowContext<".len();
    let mut depth = 1usize;
    for (offset, ch) in source[start..].char_indices() {
        match ch {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return Some(source[start..start + offset].trim());
                }
            }
            _ => {}
        }
    }
    None
}

/// A doc comment's text, without the comment markers and tags, its
/// `@default` value, and whether it has a `@secret` tag.
fn doc(comment: &str) -> (Option<String>, Option<serde_json::Value>, bool) {
    let body = comment
        .strip_prefix("/**")
        .or_else(|| comment.strip_prefix("/*"))
        .map(|rest| rest.strip_suffix("*/").unwrap_or(rest))
        .or_else(|| comment.strip_prefix("//"))
        .unwrap_or(comment);
    let mut text = Vec::new();
    let mut default = None;
    let mut secret = false;
    for line in body
        .lines()
        .map(|line| line.trim().trim_start_matches('*').trim())
        .filter(|line| !line.is_empty())
    {
        if line == "@secret" || line.starts_with("@secret ") {
            secret = true;
        } else if let Some(value) = line.strip_prefix("@default") {
            let value = value.trim();
            default = Some(
                serde_json::from_str(value)
                    .unwrap_or_else(|_| serde_json::Value::from(value.to_string())),
            );
        } else if !line.starts_with('@') {
            text.push(line);
        }
    }
    let text = text.join(" ");
    ((!text.is_empty()).then_some(text), default, secret)
}

/// The names of the parameters a workflow file marks as secret: `@secret`
/// in a `workflow.ts` parameter's doc comment, `secret: true` on a
/// workflow.yaml string parameter. None when the file cannot be read.
pub fn secret_params(workflow: &std::path::Path) -> Vec<String> {
    workflow_params(workflow)
        .into_iter()
        .filter(|param| param.secret)
        .map(|param| param.name)
        .collect()
}

/// Like [`secret_params`], but fails when the workflow file has a doc
/// comment tagged `@secret` that is not a parameter's codemod can tell
/// (on a type it cannot find: one from a package, an interface's
/// `extends`, JSDoc in a `.js` file): the run would store that value as
/// given.
pub fn checked_secret_params(workflow: &Path) -> Result<Vec<String>, String> {
    let names = secret_params(workflow);
    if !crate::engine::is_typescript(workflow) {
        return Ok(names);
    }
    let Ok(source) = std::fs::read_to_string(workflow) else {
        return Ok(names);
    };
    let (_, read) = declared(&source, workflow.parent(), None, 0);
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &source, SourceType::ts()).parse();
    let untold = parsed.program.comments.iter().find(|comment| {
        let text = &source[comment.span.start as usize..comment.span.end as usize];
        doc(text).2 && !read.contains(&comment.span.start)
    });
    match untold {
        None => Ok(names),
        Some(comment) => {
            let line = source[..comment.span.start as usize].matches('\n').count() + 1;
            Err(format!(
                "{}:{line} marks a parameter @secret, but codemod cannot tell which parameter it is, so its value would be stored as given. Declare the parameter in the type the workflow's context names (`WorkflowContext<Params>` or `{{ params: {{ ... }} }}`), written in the workflow file or imported from a relative path, or remove the tag",
                workflow.display()
            ))
        }
    }
}

/// The names of the parameters `source` (a `workflow.ts`) marks `@secret`.
pub fn secret_params_in(source: &str) -> Vec<String> {
    declared_params(source)
        .into_iter()
        .filter(|param| param.secret)
        .map(|param| param.name)
        .collect()
}

/// The modules `source` imports, as written, in source order without
/// repeats: `codemod/workflow`, `./scripts/migrate.ts`, ... Static imports
/// and re-exports only.
pub fn imported_modules(source: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    let mut modules: Vec<String> = Vec::new();
    for statement in &parsed.program.body {
        let module = match statement {
            Statement::ImportDeclaration(import) => import.source.value.to_string(),
            Statement::ExportAllDeclaration(export) => export.source.value.to_string(),
            Statement::ExportNamedDeclaration(export) => match &export.source {
                Some(source) => source.value.to_string(),
                None => continue,
            },
            _ => continue,
        };
        if !modules.contains(&module) {
            modules.push(module);
        }
    }
    modules
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_interface_the_context_names() {
        let source = r#"
import type { WorkflowContext } from "codemod/workflow";
interface Options {
  /** Only migrate this package, e.g. "api". */
  package?: string;
  /**
   * Hand leftovers to an agent.
   * @default false
   */
  agent?: boolean | string;
  // A required one.
  level: number;
}
interface Params { ignored: string }
export default async function main({ params }: WorkflowContext<Options>) {}
"#;
        assert_eq!(
            declared_params(source),
            vec![
                DeclaredParam {
                    name: "package".into(),
                    type_text: "string".into(),
                    optional: true,
                    description: Some("Only migrate this package, e.g. \"api\".".into()),
                    default: None,
                    secret: false,
                },
                DeclaredParam {
                    name: "agent".into(),
                    type_text: "boolean | string".into(),
                    optional: true,
                    description: Some("Hand leftovers to an agent.".into()),
                    default: Some(serde_json::json!(false)),
                    secret: false,
                },
                DeclaredParam {
                    name: "level".into(),
                    type_text: "number".into(),
                    optional: false,
                    description: Some("A required one.".into()),
                    default: None,
                    secret: false,
                },
            ]
        );
    }

    #[test]
    fn reads_an_exported_type_alias_named_params() {
        let source =
            "export type Params = { name: string };\nexport default async function main() {}";
        let params = declared_params(source);
        assert_eq!(params.len(), 1);
        assert_eq!(params[0].name, "name");
        assert_eq!(params[0].description, None);
    }

    #[test]
    fn a_default_that_is_not_json_is_text() {
        let source = "interface Params {\n  /** Where. @see x\n   * @default src/app */\n  dir?: string;\n}\nexport default async function main() {}";
        let params = declared_params(source);
        assert_eq!(params[0].description.as_deref(), Some("Where. @see x"));
        assert_eq!(params[0].default, Some(serde_json::json!("src/app")));
    }

    #[test]
    fn imports_are_listed_once_in_source_order() {
        let source = r#"
import { step } from "codemod/workflow";
import type { WorkflowContext } from "codemod/workflow";
import replace from "./scripts/replace.ts";
export { x } from "codemod/git";
"#;
        assert_eq!(
            imported_modules(source),
            ["codemod/workflow", "./scripts/replace.ts", "codemod/git"]
        );
    }

    #[test]
    fn string_types_are_text_only() {
        for text in ["string", "\"a\" | \"b\"", "| 'x' | string", "`v${number}`"] {
            assert!(is_string_type(text), "{text}");
        }
        for text in ["", "number", "boolean | string", "string[]", "any"] {
            assert!(!is_string_type(text), "{text}");
        }
        let source = "interface Params {\n  version: string;\n  count?: number;\n  mode?: \"a\" | \"b\";\n  flag: boolean | string;\n}\nexport default async function main() {}";
        assert_eq!(string_params(source), ["version", "mode"]);
    }

    #[test]
    fn a_secret_tag_marks_a_param_secret() {
        let source = "interface Params {\n  /**\n   * The registry token.\n   * @secret\n   */\n  token: string;\n  /** Not one. */\n  name?: string;\n}\nexport default async function main() {}";
        let params = declared_params(source);
        assert!(params[0].secret);
        assert_eq!(
            params[0].description.as_deref(),
            Some("The registry token.")
        );
        assert!(!params[1].secret);
        assert_eq!(secret_params_in(source), ["token"]);
    }

    #[test]
    fn a_yaml_string_param_with_secret_true_is_secret() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workflow.yaml");
        std::fs::write(
            &path,
            "version: \"1\"\nparams:\n  schema:\n    token:\n      type: string\n      secret: true\n    name:\n      type: string\nnodes: []\n",
        )
        .unwrap();
        assert_eq!(secret_params(&path), ["token"]);
    }

    #[test]
    fn secret_params_written_where_the_context_is_are_found() {
        for source in [
            // The shape the docs use.
            "export default async function main({ params }: { params: { /** @secret */ token: string; team?: string } }) {}",
            "import type { WorkflowContext } from \"codemod/workflow\";\nexport default async function main({ params }: WorkflowContext<{\n  /** @secret */\n  token: string;\n}>) {}",
            "type Options = { /** @secret */ token: string };\nexport default async ({ params }: { params: Options }) => {};",
            "interface Options { /** @secret */ token: string }\nconst main = async ({ params }: WorkflowContext<Options>) => {};\nexport default main;",
        ] {
            assert_eq!(secret_params_in(source), ["token"], "{source}");
        }
    }

    #[test]
    fn a_params_type_imported_from_a_relative_file_is_read_there() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("lib")).unwrap();
        std::fs::write(
            dir.path().join("lib/params.ts"),
            "export interface Params {\n  /** @secret */\n  token: string;\n  name?: string;\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("lib/index.ts"),
            "export type { Params as Options } from \"./params\";\n",
        )
        .unwrap();
        let path = dir.path().join("workflow.ts");
        for import in [
            "import type { Params } from \"./lib/params.ts\";\nexport default async function main({ params }: WorkflowContext<Params>) {}",
            "import { type Params as P } from \"./lib/params.js\";\nexport default async function main({ params }: { params: P }) {}",
            "import type { Options } from \"./lib\";\nexport default async function main({ params }: WorkflowContext<Options>) {}",
        ] {
            std::fs::write(&path, import).unwrap();
            assert_eq!(secret_params(&path), ["token"], "{import}");
            assert_eq!(checked_secret_params(&path).unwrap(), ["token"]);
        }
    }

    #[test]
    fn a_secret_tag_that_cannot_be_told_fails_rather_than_storing_the_value() {
        let dir = tempfile::tempdir().unwrap();
        for (file, source) in [
            (
                "workflow.js",
                "/**\n * @typedef {object} Params\n * @property {string} token\n * @secret\n */\nexport default async function main({ params }) {}",
            ),
            (
                "workflow.ts",
                "import type { Base } from \"@acme/params\";\ninterface Params extends Base {}\ninterface Other {\n  /** @secret */\n  token: string;\n}\nexport default async function main({ params }: WorkflowContext<Params>) {}",
            ),
        ] {
            let path = dir.path().join(file);
            std::fs::write(&path, source).unwrap();
            let error = checked_secret_params(&path).unwrap_err();
            assert!(error.contains("@secret") && error.contains(file), "{error}");
        }
        // Tags codemod can tell, and none at all, are fine.
        let path = dir.path().join("workflow.ts");
        std::fs::write(&path, "interface Params {\n  /** @secret */\n  token: string;\n}\nexport default async function main({ params }: WorkflowContext<Params>) {}").unwrap();
        assert_eq!(checked_secret_params(&path).unwrap(), ["token"]);
        std::fs::write(&path, "export default async function main() {}").unwrap();
        assert!(checked_secret_params(&path).unwrap().is_empty());
    }

    #[test]
    fn nothing_declared_is_no_params() {
        assert!(declared_params("export default async function main() {}").is_empty());
        assert!(declared_params("this is not code {").is_empty());
    }
}
