//! What a package exports: every public module (an entry file by its
//! specifier, or a `declare module "name"` block), and for each export its
//! kind, declared signature, and members.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use oxc::allocator::Allocator;
use oxc::ast::ast::{
    BindingPattern, BindingPatternKind, Class, ClassElement, Declaration,
    ExportDefaultDeclarationKind, FormalParameters, Function, ImportDeclarationSpecifier,
    MethodDefinitionKind, PropertyKey, Statement, TSInterfaceDeclaration, TSModuleDeclaration,
    TSModuleDeclarationBody, TSModuleDeclarationName, TSSignature, TSType, TSTypeAnnotation,
    TSTypeParameterDeclaration,
};
use oxc::parser::Parser;
use oxc::span::{GetSpan, SourceType, Span};
use serde::Serialize;

use super::normalize::normalize;
use super::source::SourceFile;

/// What an exported name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EntryKind {
    Function,
    Class,
    Interface,
    Type,
    Enum,
    Variable,
    Namespace,
    Method,
    Property,
    Constructor,
    CallSignature,
    ConstructSignature,
    IndexSignature,
    EnumMember,
    /// A re-export of a module outside the analyzed files.
    External,
}

impl EntryKind {
    /// Whether this kind has members of its own in the surface.
    pub fn is_container(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Interface | Self::Namespace | Self::Enum
        )
    }

    /// Whether this kind is called (its signatures are [`Callable`]s).
    pub fn is_callable(self) -> bool {
        matches!(
            self,
            Self::Function
                | Self::Method
                | Self::Constructor
                | Self::CallSignature
                | Self::ConstructSignature
        )
    }
}

/// A type as written, normalized, and its top-level union members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ty {
    pub text: String,
    /// The members of a top-level union (sorted), else just `text`.
    pub union: Vec<String>,
    /// The members of a top-level intersection (sorted), else just `text`.
    #[serde(skip)]
    pub intersection: Vec<String>,
    /// The named types it refers to, each with its polarity: `true` where
    /// a value of this type holds one, `false` where it takes one (a
    /// parameter of a function type).
    #[serde(skip)]
    pub refs: Vec<(String, bool)>,
}

/// A type parameter: `T extends C = D`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypeParam {
    pub name: String,
    pub constraint: Option<String>,
    pub default: Option<String>,
}

/// A parameter of a callable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Param {
    pub name: String,
    pub ty: Option<Ty>,
    pub optional: bool,
    pub rest: bool,
}

/// One signature (overload) of a callable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Callable {
    pub type_params: Vec<TypeParam>,
    pub params: Vec<Param>,
    pub ret: Option<Ty>,
}

impl Callable {
    /// The signature without parameter names, to compare overloads.
    pub fn shape(&self) -> String {
        let params: Vec<String> = self
            .params
            .iter()
            .map(|param| {
                format!(
                    "{}{}{}",
                    if param.rest { "..." } else { "" },
                    if param.optional { "?" } else { "" },
                    param.ty.as_ref().map_or("any", |ty| ty.text.as_str())
                )
            })
            .collect();
        format!(
            "{}({}){}",
            type_params_text(&self.type_params),
            params.join(", "),
            self.ret
                .as_ref()
                .map(|ret| format!(": {}", ret.text))
                .unwrap_or_default()
        )
    }

    fn display(&self, name: &str) -> String {
        let params: Vec<String> = self.params.iter().map(param_text).collect();
        format!(
            "{name}{}({}){}",
            type_params_text(&self.type_params),
            params.join(", "),
            self.ret
                .as_ref()
                .map(|ret| format!(": {}", ret.text))
                .unwrap_or_default()
        )
    }
}

pub(crate) fn param_text(param: &Param) -> String {
    format!(
        "{}{}{}{}",
        if param.rest { "..." } else { "" },
        param.name,
        if param.optional { "?" } else { "" },
        param
            .ty
            .as_ref()
            .map(|ty| format!(": {}", ty.text))
            .unwrap_or_default()
    )
}

pub(crate) fn type_params_text(params: &[TypeParam]) -> String {
    if params.is_empty() {
        return String::new();
    }
    let params: Vec<String> = params
        .iter()
        .map(|param| {
            let mut text = param.name.clone();
            if let Some(constraint) = &param.constraint {
                text.push_str(&format!(" extends {constraint}"));
            }
            if let Some(default) = &param.default {
                text.push_str(&format!(" = {default}"));
            }
            text
        })
        .collect();
    format!("<{}>", params.join(", "))
}

/// One thing another package can use: an export of a public module, or a
/// member of one.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiEntry {
    /// The public module: a specifier (`codemod/ai`), the name of a
    /// `declare module` block (`codemod:ai`), `global`, or a file path.
    pub module: String,
    /// The qualified name in the module: `SgNode.definition`, `symbols().definition`.
    pub path: String,
    pub name: String,
    pub kind: EntryKind,
    /// The qualified name of the entry this one is a member of.
    pub container: Option<String>,
    pub file: String,
    pub line: u32,
    /// The declaration, normalized, on one line.
    pub signature: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub callables: Vec<Callable>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ty: Option<Ty>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub readonly: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub type_params: Vec<TypeParam>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub heritage: Vec<String>,
    /// Names of the members, for containers.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
    /// The normalized body of a function with one (source files), so a
    /// renamed function with the same body is recognized.
    #[serde(skip)]
    pub body: Option<String>,
    /// Exported only because declarations in an ambient context are
    /// (a declaration file without `export {}`), not with `export`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub implicit: bool,
    /// The `@deprecated` note of its doc comment, if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<String>,
    /// Marked `@experimental`: its doc comment, its container's, or its
    /// `declare module` block's.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub experimental: bool,
}

/// The public API: its modules and their entries.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ApiSurface {
    pub modules: BTreeSet<String>,
    pub entries: Vec<ApiEntry>,
}

/// The parts of a `package.json` that say what is public.
#[derive(Debug, Clone, Default)]
pub struct PackageJson {
    /// Its directory, relative to the repository root ("" at the root).
    pub dir: String,
    pub name: String,
    /// Subpath (`.`, `./ai`, `./langs/*`) to the types file it maps to,
    /// relative to the package directory (`./types/ai.d.ts`).
    pub exports: Vec<(String, String)>,
}

impl PackageJson {
    /// Reads `name`, the `types` conditions of `exports`, and `types` /
    /// `typings` for the root when `exports` has no `.`.
    pub fn parse(path: &str, text: &str) -> Result<Self, String> {
        let json: serde_json::Value =
            serde_json::from_str(text).map_err(|error| format!("{path}: {error}"))?;
        let dir = path
            .rsplit_once('/')
            .map(|(dir, _)| dir.to_string())
            .unwrap_or_default();
        let name = json
            .get("name")
            .and_then(|name| name.as_str())
            .unwrap_or_default()
            .to_string();
        fn types_of(value: &serde_json::Value) -> Option<String> {
            match value {
                serde_json::Value::String(path) if is_typescript(path) => Some(path.clone()),
                serde_json::Value::Object(map) => map
                    .get("types")
                    .and_then(types_of)
                    .or_else(|| map.get("import").and_then(types_of))
                    .or_else(|| map.get("default").and_then(types_of)),
                _ => None,
            }
        }
        let mut exports = Vec::new();
        match json.get("exports") {
            Some(serde_json::Value::Object(map)) if map.keys().all(|key| key.starts_with('.')) => {
                for (subpath, target) in map {
                    if let Some(types) = types_of(target) {
                        exports.push((subpath.clone(), types));
                    }
                }
            }
            Some(value) => {
                if let Some(types) = types_of(value) {
                    exports.push((".".to_string(), types));
                }
            }
            None => {}
        }
        if !exports.iter().any(|(subpath, _)| subpath == ".") {
            if let Some(types) = json
                .get("types")
                .or_else(|| json.get("typings"))
                .and_then(|types| types.as_str())
            {
                exports.push((".".to_string(), types.to_string()));
            }
        }
        Ok(Self { dir, name, exports })
    }
}

pub(super) fn is_typescript(path: &str) -> bool {
    [".ts", ".tsx", ".mts", ".cts"]
        .iter()
        .any(|extension| path.ends_with(extension))
}

/// How a module exports a name.
#[derive(Debug, Clone)]
enum Target {
    /// A declaration of the module, by its local name.
    Local(String),
    /// A name another module exports (`"*"`: its namespace).
    From { source: String, name: String },
}

/// A declaration with the entries it makes: its own first, then its
/// members, with paths relative to its local name.
type Decl = Vec<ApiEntry>;

#[derive(Debug, Default)]
struct Module {
    /// Its `declare module` block is marked `@experimental`.
    experimental: bool,
    file: String,
    decls: HashMap<String, Vec<Decl>>,
    imports: HashMap<String, (String, String)>,
    exports: Vec<(String, Target)>,
    stars: Vec<String>,
    /// Declarations are exported without `export`: an ambient context
    /// (a declaration file or `declare module`) without `export {}`.
    implicit: bool,
}

struct Lines(Vec<u32>);

impl Lines {
    fn new(text: &str) -> Self {
        Self(
            text.char_indices()
                .filter(|(_, c)| *c == '\n')
                .map(|(at, _)| at as u32)
                .collect(),
        )
    }
    fn line(&self, offset: u32) -> u32 {
        self.0.partition_point(|newline| *newline < offset) as u32 + 1
    }
}

struct Extractor<'s> {
    file: &'s str,
    source: &'s str,
    lines: Lines,
    history: bool,
    /// Spans of the block comments, in order.
    comments: Vec<Span>,
}

impl<'s> Extractor<'s> {
    fn text(&self, span: Span) -> String {
        normalize(&self.source[span.start as usize..span.end as usize])
    }

    fn ty(&self, ty: &TSType) -> Ty {
        let text = self.text(ty.span());
        let mut union: Vec<String> = match ty {
            TSType::TSUnionType(union) => {
                union.types.iter().map(|ty| self.text(ty.span())).collect()
            }
            _ => vec![text.clone()],
        };
        union.sort();
        union.dedup();
        let mut intersection: Vec<String> = match ty {
            TSType::TSIntersectionType(both) => {
                both.types.iter().map(|ty| self.text(ty.span())).collect()
            }
            _ => vec![text.clone()],
        };
        intersection.sort();
        intersection.dedup();
        let mut refs = Vec::new();
        type_refs(ty, true, &mut refs);
        refs.sort();
        refs.dedup();
        Ty {
            text,
            union,
            intersection,
            refs,
        }
    }

    fn annotation(
        &self,
        annotation: Option<&oxc::allocator::Box<'_, TSTypeAnnotation>>,
    ) -> Option<Ty> {
        annotation.map(|annotation| self.ty(&annotation.type_annotation))
    }

    fn type_params(
        &self,
        params: Option<&oxc::allocator::Box<'_, TSTypeParameterDeclaration>>,
    ) -> Vec<TypeParam> {
        params
            .map(|params| {
                params
                    .params
                    .iter()
                    .map(|param| TypeParam {
                        name: param.name.name.to_string(),
                        constraint: param.constraint.as_ref().map(|ty| self.text(ty.span())),
                        default: param.default.as_ref().map(|ty| self.text(ty.span())),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn pattern_name(&self, pattern: &BindingPattern) -> String {
        match &pattern.kind {
            BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
            BindingPatternKind::AssignmentPattern(assign) => self.pattern_name(&assign.left),
            BindingPatternKind::ObjectPattern(_) => "{}".to_string(),
            BindingPatternKind::ArrayPattern(_) => "[]".to_string(),
        }
    }

    fn params(&self, params: &FormalParameters) -> Vec<Param> {
        let mut out: Vec<Param> = params
            .items
            .iter()
            .map(|param| Param {
                name: self.pattern_name(&param.pattern),
                ty: self.annotation(param.pattern.type_annotation.as_ref()),
                optional: param.pattern.optional
                    || matches!(param.pattern.kind, BindingPatternKind::AssignmentPattern(_)),
                rest: false,
            })
            .collect();
        if let Some(rest) = &params.rest {
            out.push(Param {
                name: self.pattern_name(&rest.argument),
                ty: self.annotation(rest.argument.type_annotation.as_ref()),
                optional: true,
                rest: true,
            });
        }
        out
    }

    fn function(&self, function: &Function) -> Callable {
        Callable {
            type_params: self.type_params(function.type_parameters.as_ref()),
            params: self.params(&function.params),
            ret: self.annotation(function.return_type.as_ref()),
        }
    }

    /// The doc comment right before `span` (with only modifiers like
    /// `export` between them).
    fn doc(&self, span: Span) -> Option<&str> {
        let at = self
            .comments
            .partition_point(|comment| comment.end <= span.start);
        let comment = self.comments.get(at.checked_sub(1)?)?;
        let between = &self.source[comment.end as usize..span.start as usize];
        let only_modifiers = between.split_whitespace().all(|word| {
            matches!(
                word,
                "export"
                    | "declare"
                    | "default"
                    | "static"
                    | "readonly"
                    | "public"
                    | "abstract"
                    | "async"
            )
        });
        if !only_modifiers {
            return None;
        }
        Some(&self.source[comment.start as usize..comment.end as usize])
    }

    /// Whether the doc comment before `span` says `@experimental`.
    fn experimental(&self, span: Span) -> bool {
        self.doc(span)
            .is_some_and(|doc| doc.contains("@experimental"))
    }

    /// The `@deprecated` note of the doc comment before `span`.
    fn deprecated(&self, span: Span) -> Option<String> {
        let text = self.doc(span)?;
        let (_, after) = text.split_once("@deprecated")?;
        let note: Vec<&str> = after
            .lines()
            .map(|line| {
                line.trim()
                    .trim_end_matches("*/")
                    .trim()
                    .trim_start_matches('*')
                    .trim()
            })
            .take_while(|line| !line.starts_with('@'))
            .filter(|line| !line.is_empty())
            .collect();
        Some(note.join(" "))
    }

    fn entry(&self, name: &str, kind: EntryKind, span: Span) -> ApiEntry {
        let deprecated = self.deprecated(span);
        let experimental = self.experimental(span);
        ApiEntry {
            module: String::new(),
            path: name.to_string(),
            name: name.to_string(),
            kind,
            container: None,
            file: self.file.to_string(),
            line: self.lines.line(span.start),
            signature: String::new(),
            callables: Vec::new(),
            ty: None,
            optional: false,
            readonly: false,
            type_params: Vec::new(),
            heritage: Vec::new(),
            members: Vec::new(),
            body: None,
            implicit: false,
            deprecated,
            experimental,
        }
    }

    fn key_name(&self, key: &PropertyKey, computed: bool) -> String {
        match key.static_name() {
            Some(name) if !computed => name.to_string(),
            _ => format!("[{}]", self.text(key.span())),
        }
    }

    /// Entries for the members of a type literal or interface body, under
    /// `container`.
    fn signatures(&self, container: &str, members: &[TSSignature]) -> Vec<ApiEntry> {
        let mut out: Vec<ApiEntry> = Vec::new();
        for member in members {
            let entry = match member {
                TSSignature::TSPropertySignature(property) => {
                    let name = self.key_name(&property.key, property.computed);
                    let mut entry = self.entry(&name, EntryKind::Property, property.span);
                    entry.ty = self.annotation(property.type_annotation.as_ref());
                    entry.optional = property.optional;
                    entry.readonly = property.readonly;
                    entry
                }
                TSSignature::TSMethodSignature(method) => {
                    let name = self.key_name(&method.key, method.computed);
                    let mut entry = self.entry(&name, EntryKind::Method, method.span);
                    entry.optional = method.optional;
                    entry.callables.push(Callable {
                        type_params: self.type_params(method.type_parameters.as_ref()),
                        params: self.params(&method.params),
                        ret: self.annotation(method.return_type.as_ref()),
                    });
                    entry
                }
                TSSignature::TSCallSignatureDeclaration(call) => {
                    let mut entry = self.entry("()", EntryKind::CallSignature, call.span);
                    entry.callables.push(Callable {
                        type_params: self.type_params(call.type_parameters.as_ref()),
                        params: self.params(&call.params),
                        ret: self.annotation(call.return_type.as_ref()),
                    });
                    entry
                }
                TSSignature::TSConstructSignatureDeclaration(construct) => {
                    let mut entry =
                        self.entry("new()", EntryKind::ConstructSignature, construct.span);
                    entry.callables.push(Callable {
                        type_params: self.type_params(construct.type_parameters.as_ref()),
                        params: self.params(&construct.params),
                        ret: self.annotation(construct.return_type.as_ref()),
                    });
                    entry
                }
                TSSignature::TSIndexSignature(index) => {
                    let mut entry = self.entry("[index]", EntryKind::IndexSignature, index.span);
                    entry.ty = Some(self.ty(&index.type_annotation.type_annotation));
                    entry.signature = self.text(index.span);
                    entry.readonly = index.readonly;
                    entry
                }
            };
            push_member(&mut out, container, entry);
        }
        out
    }

    fn class(&self, name: &str, class: &Class) -> Decl {
        let mut top = self.entry(name, EntryKind::Class, class.span);
        top.type_params = self.type_params(class.type_parameters.as_ref());
        if let Some(superclass) = &class.super_class {
            let mut text = format!("extends {}", self.text(superclass.span()));
            if let Some(args) = &class.super_type_arguments {
                text.push_str(&self.text(args.span));
            }
            top.heritage.push(text);
        }
        for implemented in &class.implements {
            top.heritage
                .push(format!("implements {}", self.text(implemented.span)));
        }
        let mut members = Vec::new();
        for element in &class.body.body {
            let entry = match element {
                ClassElement::MethodDefinition(method) => {
                    if method.key.is_private_identifier()
                        || method
                            .accessibility
                            .is_some_and(|access| access.is_private())
                    {
                        continue;
                    }
                    let (name, kind) = match method.kind {
                        MethodDefinitionKind::Constructor => {
                            ("constructor".to_string(), EntryKind::Constructor)
                        }
                        MethodDefinitionKind::Get | MethodDefinitionKind::Set => (
                            self.key_name(&method.key, method.computed),
                            EntryKind::Property,
                        ),
                        MethodDefinitionKind::Method => (
                            self.key_name(&method.key, method.computed),
                            EntryKind::Method,
                        ),
                    };
                    let mut entry = self.entry(&name, kind, method.span);
                    entry.optional = method.optional;
                    if kind == EntryKind::Property {
                        // An accessor reads (get) or writes (set) the property's type.
                        let callable = self.function(&method.value);
                        entry.ty = callable
                            .ret
                            .clone()
                            .or_else(|| callable.params.first().and_then(|param| param.ty.clone()));
                        entry.readonly = method.kind == MethodDefinitionKind::Get;
                    } else {
                        entry.callables.push(self.function(&method.value));
                        entry.body = method.value.body.as_ref().map(|body| self.text(body.span));
                    }
                    if method.r#static {
                        entry.name = format!("static {}", entry.name);
                        entry.path = entry.name.clone();
                    }
                    entry
                }
                ClassElement::PropertyDefinition(property) => {
                    if property.key.is_private_identifier()
                        || property
                            .accessibility
                            .is_some_and(|access| access.is_private())
                    {
                        continue;
                    }
                    let name = self.key_name(&property.key, property.computed);
                    let mut entry = self.entry(&name, EntryKind::Property, property.span);
                    entry.ty = self.annotation(property.type_annotation.as_ref());
                    entry.optional = property.optional;
                    entry.readonly = property.readonly;
                    if property.r#static {
                        entry.name = format!("static {}", entry.name);
                        entry.path = entry.name.clone();
                    }
                    entry
                }
                ClassElement::AccessorProperty(property) => {
                    let name = self.key_name(&property.key, property.computed);
                    let mut entry = self.entry(&name, EntryKind::Property, property.span);
                    entry.ty = self.annotation(property.type_annotation.as_ref());
                    entry
                }
                ClassElement::TSIndexSignature(index) => {
                    let mut entry = self.entry("[index]", EntryKind::IndexSignature, index.span);
                    entry.ty = Some(self.ty(&index.type_annotation.type_annotation));
                    entry.signature = self.text(index.span);
                    entry
                }
                ClassElement::StaticBlock(_) => continue,
            };
            push_member(&mut members, name, entry);
        }
        finish(top, members)
    }

    /// Members of an inline object type (`: { a(): void }`), under
    /// `container`; none for any other type.
    fn literal_members(&self, container: &str, ty: Option<&TSType>) -> Vec<ApiEntry> {
        match ty {
            Some(TSType::TSTypeLiteral(literal)) => self.signatures(container, &literal.members),
            _ => Vec::new(),
        }
    }

    /// The declarations a statement makes, by local name.
    fn declaration(&self, declaration: &Declaration, out: &mut Vec<(String, Decl)>) {
        match declaration {
            Declaration::VariableDeclaration(variables) => {
                for declarator in &variables.declarations {
                    let Some(name) = declarator.id.get_identifier_name() else {
                        continue;
                    };
                    let mut top = self.entry(&name, EntryKind::Variable, declarator.span);
                    top.ty = self.annotation(declarator.id.type_annotation.as_ref());
                    top.readonly = variables.kind.is_const();
                    if self.history {
                        use oxc::ast::ast::Expression;
                        let callable = match declarator.init.as_ref() {
                            Some(Expression::ArrowFunctionExpression(arrow)) => {
                                top.body = Some(self.text(arrow.body.span));
                                Some(Callable {
                                    type_params: self.type_params(arrow.type_parameters.as_ref()),
                                    params: self.params(&arrow.params),
                                    ret: self.annotation(arrow.return_type.as_ref()),
                                })
                            }
                            Some(Expression::FunctionExpression(function)) => {
                                top.body = function.body.as_ref().map(|body| self.text(body.span));
                                Some(self.function(function))
                            }
                            Some(expression) => {
                                top.body = Some(self.text(expression.span()));
                                None
                            }
                            None => None,
                        };
                        top.callables.extend(callable);
                    }
                    let members = self.literal_members(
                        &name,
                        declarator
                            .id
                            .type_annotation
                            .as_ref()
                            .map(|annotation| &annotation.type_annotation),
                    );
                    out.push((name.to_string(), finish(top, members)));
                }
            }
            Declaration::FunctionDeclaration(function) => {
                let Some(id) = &function.id else { return };
                let mut top = self.entry(&id.name, EntryKind::Function, function.span);
                top.callables.push(self.function(function));
                top.body = function.body.as_ref().map(|body| self.text(body.span));
                let members = self.literal_members(
                    &format!("{}()", id.name),
                    function
                        .return_type
                        .as_ref()
                        .map(|annotation| &annotation.type_annotation),
                );
                out.push((id.name.to_string(), finish(top, members)));
            }
            Declaration::ClassDeclaration(class) => {
                let Some(id) = &class.id else { return };
                out.push((id.name.to_string(), self.class(&id.name, class)));
            }
            Declaration::TSTypeAliasDeclaration(alias) => {
                let name = alias.id.name.as_str();
                let mut top = self.entry(name, EntryKind::Type, alias.span);
                top.type_params = self.type_params(alias.type_parameters.as_ref());
                let members = match &alias.type_annotation {
                    TSType::TSTypeLiteral(literal) => self.signatures(name, &literal.members),
                    ty => {
                        top.ty = Some(self.ty(ty));
                        Vec::new()
                    }
                };
                out.push((name.to_string(), finish(top, members)));
            }
            Declaration::TSInterfaceDeclaration(interface) => out.push(self.interface(interface)),
            Declaration::TSEnumDeclaration(declaration) => {
                let name = declaration.id.name.as_str();
                let top = self.entry(name, EntryKind::Enum, declaration.span);
                let mut members = Vec::new();
                for member in &declaration.body.members {
                    let member_name = self.text(member.id.span());
                    let mut entry = self.entry(&member_name, EntryKind::EnumMember, member.span);
                    entry.signature = self.text(member.span);
                    push_member(&mut members, name, entry);
                }
                out.push((name.to_string(), finish(top, members)));
            }
            Declaration::TSModuleDeclaration(module) => {
                if let TSModuleDeclarationName::Identifier(id) = &module.id {
                    out.push((id.name.to_string(), self.namespace(&id.name, module)));
                }
            }
            _ => {}
        }
    }

    fn interface(&self, interface: &TSInterfaceDeclaration) -> (String, Decl) {
        let name = interface.id.name.as_str();
        let mut top = self.entry(name, EntryKind::Interface, interface.span);
        top.type_params = self.type_params(interface.type_parameters.as_ref());
        for heritage in &interface.extends {
            top.heritage
                .push(format!("extends {}", self.text(heritage.span)));
        }
        let members = self.signatures(name, &interface.body.body);
        (name.to_string(), finish(top, members))
    }

    /// A `namespace N { ... }`: its exported declarations become members.
    fn namespace(&self, name: &str, module: &TSModuleDeclaration) -> Decl {
        let top = self.entry(name, EntryKind::Namespace, module.span);
        let mut members = Vec::new();
        let mut body = module.body.as_ref();
        // `namespace A.B { }` nests a declaration per dot.
        while let Some(TSModuleDeclarationBody::TSModuleDeclaration(inner)) = body {
            body = inner.body.as_ref();
        }
        if let Some(TSModuleDeclarationBody::TSModuleBlock(block)) = body {
            let implicit = module.declare || is_declaration_file(self.file);
            for statement in &block.body {
                let mut decls = Vec::new();
                match statement {
                    Statement::ExportNamedDeclaration(export) => {
                        if let Some(declaration) = &export.declaration {
                            self.declaration(declaration, &mut decls);
                        }
                    }
                    other if implicit => {
                        if let Some(declaration) = other.as_declaration() {
                            self.declaration(declaration, &mut decls);
                        }
                    }
                    _ => {}
                }
                for (_, decl) in decls {
                    for (index, mut entry) in decl.into_iter().enumerate() {
                        entry.path = format!("{name}.{}", entry.path);
                        entry.container = Some(match entry.container {
                            Some(container) => format!("{name}.{container}"),
                            None => name.to_string(),
                        });
                        if index == 0 {
                            push_member(&mut members, name, entry);
                        } else {
                            members.push(entry);
                        }
                    }
                }
            }
        }
        finish(top, members)
    }
}

/// Adds `entry` as a member of `container`, merging overloads of a method.
fn push_member(out: &mut Vec<ApiEntry>, container: &str, mut entry: ApiEntry) {
    entry.path = format!("{container}.{}", entry.name);
    entry.container = Some(container.to_string());
    if let Some(existing) = out
        .iter_mut()
        .find(|existing| existing.path == entry.path && existing.kind == entry.kind)
    {
        existing.callables.extend(entry.callables);
        return;
    }
    out.push(entry);
}

/// A declaration's entries: `top`, with its signature and member names,
/// then the members with their signatures.
fn finish(mut top: ApiEntry, mut members: Vec<ApiEntry>) -> Decl {
    if top.experimental {
        for member in &mut members {
            member.experimental = true;
        }
    }
    top.members = members
        .iter()
        .filter(|member| member.container.as_deref() == Some(top.path.as_str()))
        .map(|member| member.name.clone())
        .collect();
    for member in &mut members {
        sign(member);
    }
    sign(&mut top);
    let mut decl = vec![top];
    decl.extend(members);
    decl
}

/// Fills in the display signature of an entry.
fn sign(entry: &mut ApiEntry) {
    if !entry.signature.is_empty() {
        return;
    }
    let optional = if entry.optional { "?" } else { "" };
    let ty = entry
        .ty
        .as_ref()
        .map(|ty| format!(": {}", ty.text))
        .unwrap_or_default();
    let heritage = if entry.heritage.is_empty() {
        String::new()
    } else {
        format!(" {}", entry.heritage.join(" "))
    };
    let type_params = type_params_text(&entry.type_params);
    entry.signature = match entry.kind {
        EntryKind::Function => entry
            .callables
            .iter()
            .map(|callable| format!("function {}", callable.display(&entry.name)))
            .collect::<Vec<_>>()
            .join("; "),
        EntryKind::Method
        | EntryKind::Constructor
        | EntryKind::CallSignature
        | EntryKind::ConstructSignature => {
            let name = match entry.kind {
                EntryKind::CallSignature => "",
                EntryKind::ConstructSignature => "new ",
                _ => entry.name.as_str(),
            };
            entry
                .callables
                .iter()
                .map(|callable| {
                    let mut text = callable.display(name);
                    if entry.optional {
                        text = text.replacen('(', "?(", 1);
                    }
                    text
                })
                .collect::<Vec<_>>()
                .join("; ")
        }
        EntryKind::Property => format!(
            "{}{}{optional}{ty}",
            if entry.readonly { "readonly " } else { "" },
            entry.name
        ),
        EntryKind::Variable => {
            let mut text = format!(
                "{} {}{ty}",
                if entry.readonly { "const" } else { "let" },
                entry.name
            );
            if let Some(callable) = entry.callables.first() {
                text.push_str(&format!(" = {}", callable.display("")));
            }
            text
        }
        EntryKind::Class => format!("class {}{type_params}{heritage}", entry.name),
        EntryKind::Interface => format!("interface {}{type_params}{heritage}", entry.name),
        EntryKind::Type => match &entry.ty {
            Some(ty) => format!("type {}{type_params} = {}", entry.name, ty.text),
            None => format!("type {}{type_params} = {{ ... }}", entry.name),
        },
        EntryKind::Enum => format!("enum {}", entry.name),
        EntryKind::Namespace => format!("namespace {}", entry.name),
        EntryKind::IndexSignature | EntryKind::EnumMember | EntryKind::External => {
            entry.name.clone()
        }
    };
}

fn is_declaration_file(path: &str) -> bool {
    path.ends_with(".d.ts") || path.ends_with(".d.mts") || path.ends_with(".d.cts")
}

/// Collects a module body (a file, or a `declare module` block) into
/// `module`, and the `declare module "name"` blocks inside it into `ambient`.
fn collect(
    extractor: &Extractor,
    body: &[Statement],
    module: &mut Module,
    ambient: &mut Vec<(String, Module)>,
    global: &mut Module,
) {
    let add = |module: &mut Module, decls: Vec<(String, Decl)>| {
        for (name, decl) in decls {
            let existing = module.decls.entry(name).or_default();
            // Overloads of a function are one declaration.
            if let Some(first) = existing.iter_mut().find(|first| {
                first[0].kind == EntryKind::Function && decl[0].kind == EntryKind::Function
            }) {
                first[0].callables.extend(decl[0].callables.iter().cloned());
                if first[0].body.is_none() {
                    first[0].body.clone_from(&decl[0].body);
                }
                first[0].signature.clear();
                sign(&mut first[0]);
                continue;
            }
            existing.push(decl);
        }
    };
    for statement in body {
        match statement {
            Statement::ImportDeclaration(import) => {
                for specifier in import.specifiers.iter().flatten() {
                    let (local, imported) = match specifier {
                        ImportDeclarationSpecifier::ImportSpecifier(specifier) => (
                            specifier.local.name.to_string(),
                            specifier.imported.name().to_string(),
                        ),
                        ImportDeclarationSpecifier::ImportDefaultSpecifier(specifier) => {
                            (specifier.local.name.to_string(), "default".to_string())
                        }
                        ImportDeclarationSpecifier::ImportNamespaceSpecifier(specifier) => {
                            (specifier.local.name.to_string(), "*".to_string())
                        }
                    };
                    module
                        .imports
                        .insert(local, (import.source.value.to_string(), imported));
                }
            }
            Statement::ExportAllDeclaration(export) => match &export.exported {
                Some(exported) => module.exports.push((
                    exported.name().to_string(),
                    Target::From {
                        source: export.source.value.to_string(),
                        name: "*".to_string(),
                    },
                )),
                None => module.stars.push(export.source.value.to_string()),
            },
            Statement::ExportNamedDeclaration(export) => {
                if let Some(declaration) = &export.declaration {
                    let mut decls = Vec::new();
                    extractor.declaration(declaration, &mut decls);
                    for (name, _) in &decls {
                        module
                            .exports
                            .push((name.clone(), Target::Local(name.clone())));
                    }
                    add(module, decls);
                    if let Declaration::TSModuleDeclaration(inner) = declaration {
                        ambient_block(extractor, inner, ambient, global);
                    }
                }
                if export.declaration.is_none()
                    && export.specifiers.is_empty()
                    && export.source.is_none()
                {
                    // `export {}`: only what is exported explicitly is.
                    module.implicit = false;
                }
                for specifier in &export.specifiers {
                    let exported = specifier.exported.name().to_string();
                    let local = specifier.local.name().to_string();
                    let target = match &export.source {
                        Some(source) => Target::From {
                            source: source.value.to_string(),
                            name: local,
                        },
                        None => Target::Local(local),
                    };
                    module.exports.push((exported, target));
                }
            }
            Statement::ExportDefaultDeclaration(export) => {
                let mut decls = Vec::new();
                match &export.declaration {
                    ExportDefaultDeclarationKind::FunctionDeclaration(function) => {
                        let name = function
                            .id
                            .as_ref()
                            .map_or("default", |id| id.name.as_str());
                        let mut top = extractor.entry(name, EntryKind::Function, function.span);
                        top.callables.push(extractor.function(function));
                        top.body = function.body.as_ref().map(|body| extractor.text(body.span));
                        decls.push((name.to_string(), finish(top, Vec::new())));
                    }
                    ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                        let name = class.id.as_ref().map_or("default", |id| id.name.as_str());
                        decls.push((name.to_string(), extractor.class(name, class)));
                    }
                    ExportDefaultDeclarationKind::TSInterfaceDeclaration(interface) => {
                        decls.push(extractor.interface(interface));
                    }
                    other => {
                        if let Some(expression) = other.as_expression() {
                            if let oxc::ast::ast::Expression::Identifier(id) = expression {
                                module.exports.push((
                                    "default".to_string(),
                                    Target::Local(id.name.to_string()),
                                ));
                                continue;
                            }
                            let mut top =
                                extractor.entry("default", EntryKind::Variable, expression.span());
                            top.signature =
                                format!("default: {}", extractor.text(expression.span()));
                            decls.push(("default".to_string(), finish(top, Vec::new())));
                        }
                    }
                }
                for (name, _) in &decls {
                    module
                        .exports
                        .push(("default".to_string(), Target::Local(name.clone())));
                }
                add(module, decls);
            }
            Statement::TSGlobalDeclaration(declaration) => {
                // `declare global { }`: globals.
                let mut nested = Vec::new();
                collect(
                    extractor,
                    &declaration.body.body,
                    global,
                    &mut nested,
                    &mut Module::default(),
                );
                ambient.extend(nested);
            }
            Statement::TSExportAssignment(assignment) => {
                if let oxc::ast::ast::Expression::Identifier(id) = &assignment.expression {
                    module
                        .exports
                        .push(("default".to_string(), Target::Local(id.name.to_string())));
                }
            }
            Statement::TSModuleDeclaration(declaration) => {
                if matches!(declaration.id, TSModuleDeclarationName::StringLiteral(_)) {
                    ambient_block(extractor, declaration, ambient, global);
                } else {
                    if let TSModuleDeclarationName::Identifier(id) = &declaration.id {
                        let decl = extractor.namespace(&id.name, declaration);
                        add(module, vec![(id.name.to_string(), decl)]);
                    }
                }
            }
            other => {
                if let Some(declaration) = other.as_declaration() {
                    let mut decls = Vec::new();
                    extractor.declaration(declaration, &mut decls);
                    add(module, decls);
                }
            }
        }
    }
}

/// A `declare module "name" { }`: a module of its own.
fn ambient_block(
    extractor: &Extractor,
    declaration: &TSModuleDeclaration,
    ambient: &mut Vec<(String, Module)>,
    global: &mut Module,
) {
    let Some(TSModuleDeclarationBody::TSModuleBlock(block)) = &declaration.body else {
        return;
    };
    let TSModuleDeclarationName::StringLiteral(name) = &declaration.id else {
        return;
    };
    let mut module = Module {
        file: extractor.file.to_string(),
        implicit: true,
        experimental: extractor.experimental(declaration.span),
        ..Module::default()
    };
    let mut nested = Vec::new();
    collect(extractor, &block.body, &mut module, &mut nested, global);
    ambient.push((name.value.to_string(), module));
    ambient.extend(nested);
}

fn collect_file(
    file: &SourceFile,
    ambient: &mut Vec<(String, Module)>,
    global: &mut Module,
    scripts_as_globals: bool,
) -> Option<Module> {
    let source_type = SourceType::from_path(&file.path).ok()?;
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, &file.text, source_type).parse();
    if parsed.panicked {
        return None;
    }
    let extractor = Extractor {
        file: &file.path,
        source: &file.text,
        lines: Lines::new(&file.text),
        history: !scripts_as_globals,
        comments: parsed
            .program
            .comments
            .iter()
            .filter(|comment| comment.is_block())
            .map(|comment| comment.span)
            .collect(),
    };
    let is_module = parsed.program.body.iter().any(|statement| {
        matches!(
            statement,
            Statement::ImportDeclaration(_)
                | Statement::ExportAllDeclaration(_)
                | Statement::ExportDefaultDeclaration(_)
                | Statement::ExportNamedDeclaration(_)
                | Statement::TSExportAssignment(_)
        )
    });
    if is_module || !scripts_as_globals {
        let mut module = Module {
            file: file.path.clone(),
            implicit: is_declaration_file(&file.path),
            ..Module::default()
        };
        collect(
            &extractor,
            &parsed.program.body,
            &mut module,
            ambient,
            global,
        );
        Some(module)
    } else {
        // A script: its declarations are globals.
        collect(
            &extractor,
            &parsed.program.body,
            global,
            ambient,
            &mut Module::default(),
        );
        None
    }
}

/// A local declaration and the names under which this file exports it,
/// including ambient exports but not exports in other files.
#[derive(Debug)]
pub(super) struct LocalEntry {
    pub(super) entry: ApiEntry,
    pub(super) exports: BTreeSet<String>,
}

/// Extracts declarations even when private, preserving local names and
/// separating export membership from declaration identity.
pub(super) fn local_entries(file: &SourceFile) -> Vec<LocalEntry> {
    let mut ambient = Vec::new();
    let mut global = Module {
        implicit: true,
        ..Module::default()
    };
    let local = collect_file(file, &mut ambient, &mut global, false);
    let mut entries = Vec::new();
    for (scope, module) in local
        .into_iter()
        .map(|module| (String::new(), module))
        .chain(ambient)
        .chain([("global".to_string(), global)])
    {
        for (name, decls) in module.decls {
            let mut exports: BTreeSet<String> = module
                .exports
                .iter()
                .filter(|(_, target)| matches!(target, Target::Local(local) if local == &name))
                .map(|(exported, _)| exported.clone())
                .collect();
            if module.implicit {
                exports.insert(name);
            }
            for mut entry in decls.into_iter().flatten() {
                entry.module.clone_from(&scope);
                entry.experimental |= module.experimental;
                entries.push(LocalEntry {
                    entry,
                    exports: exports.clone(),
                });
            }
        }
    }
    entries.sort_by(|a, b| {
        let (a, b) = (&a.entry, &b.entry);
        (&a.module, &a.path, a.kind, a.line).cmp(&(&b.module, &b.path, b.kind, b.line))
    });
    entries
}

/// Parses `files` and lists the public API: the exports of the entry files
/// `package` names (all files by path without one), of every
/// `declare module "name"` block, and the globals of script files.
pub fn api_surface(files: &[&SourceFile], package: Option<&PackageJson>) -> ApiSurface {
    let mut modules: BTreeMap<String, Module> = BTreeMap::new();
    let mut ambient: Vec<(String, Module)> = Vec::new();
    let mut global = Module {
        implicit: true,
        ..Module::default()
    };
    for file in files {
        if let Some(module) = collect_file(file, &mut ambient, &mut global, true) {
            modules.insert(file.path.clone(), module);
        }
    }
    let ambient_names: HashSet<String> = ambient.iter().map(|(name, _)| name.clone()).collect();
    for (name, module) in ambient {
        // Blocks of the same name merge (declaration merging).
        let merged = modules.entry(name).or_default();
        if merged.file.is_empty() {
            merged.file = module.file;
            merged.implicit = module.implicit;
        }
        merged.implicit &= module.implicit;
        merged.experimental |= module.experimental;
        for (local, decls) in module.decls {
            merged.decls.entry(local).or_default().extend(decls);
        }
        merged.imports.extend(module.imports);
        merged.exports.extend(module.exports);
        merged.stars.extend(module.stars);
    }
    let has_globals = !global.decls.is_empty();
    modules.insert("global".to_string(), global);

    let mut public: Vec<(String, String)> = Vec::new();
    match package {
        Some(package) => {
            for (subpath, target) in &package.exports {
                let target = join(&package.dir, target);
                let specifier = format!("{}{}", package.name, subpath.trim_start_matches('.'));
                if let Some((before, after)) = target.split_once('*') {
                    for path in modules.keys() {
                        if let Some(star) = path
                            .strip_prefix(before)
                            .and_then(|rest| rest.strip_suffix(after))
                        {
                            public.push((specifier.replacen('*', star, 1), path.clone()));
                        }
                    }
                } else if modules.contains_key(&target) {
                    public.push((specifier, target));
                }
            }
        }
        None => {
            for path in modules.keys() {
                if !ambient_names.contains(path) && path != "global" {
                    public.push((path.clone(), path.clone()));
                }
            }
        }
    }
    for name in &ambient_names {
        public.push((name.clone(), name.clone()));
    }
    if has_globals {
        public.push(("global".to_string(), "global".to_string()));
    }

    let resolver = Resolver {
        modules: &modules,
        ambient: &ambient_names,
        public: public.iter().cloned().collect(),
    };
    let mut surface = ApiSurface::default();
    for (specifier, id) in public {
        let exports = resolver.exports(&id, &mut Vec::new());
        surface.modules.insert(specifier.clone());
        for (exported, decls) in exports {
            for decl in decls {
                for mut entry in decl {
                    entry.module = specifier.clone();
                    rename_root(&mut entry, &exported);
                    surface.entries.push(entry);
                }
            }
        }
    }
    surface
        .entries
        .sort_by(|a, b| (&a.module, &a.path, a.kind).cmp(&(&b.module, &b.path, b.kind)));
    surface
}

/// Gives the entries of a declaration exported as `exported` that name.
fn rename_root(entry: &mut ApiEntry, exported: &str) {
    let replace = |path: &str| -> String {
        let (root, rest) = split_root(path);
        if root.ends_with("()") {
            format!("{exported}(){rest}")
        } else {
            format!("{exported}{rest}")
        }
    };
    if entry.container.is_none() {
        if entry.name != exported {
            entry.signature = entry.signature.replacen(&entry.name, exported, 1);
            entry.name = exported.to_string();
        }
        entry.path = exported.to_string();
        return;
    }
    entry.path = replace(&entry.path);
    entry.container = entry.container.as_deref().map(replace);
}

/// The first segment of a qualified path (`symbols()` of
/// `symbols().definition`), and the rest.
fn split_root(path: &str) -> (&str, &str) {
    match path.find('.') {
        Some(at) => path.split_at(at),
        None => (path, ""),
    }
}

/// `dir` joined with a `./`-relative path, normalized.
fn join(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = if dir.is_empty() {
        Vec::new()
    } else {
        dir.split('/').collect()
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

struct Resolver<'m> {
    modules: &'m BTreeMap<String, Module>,
    ambient: &'m HashSet<String>,
    /// The package's own specifiers (`codemod/ai`) to their modules: a
    /// package can import itself by name.
    public: HashMap<String, String>,
}

impl Resolver<'_> {
    /// The module `specifier` names from `from` (a module id).
    fn resolve(&self, from: &str, specifier: &str) -> Option<String> {
        if self.ambient.contains(specifier) {
            return Some(specifier.to_string());
        }
        if let Some(id) = self.public.get(specifier) {
            return Some(id.clone());
        }
        if !specifier.starts_with('.') {
            return None;
        }
        let file = &self.modules.get(from)?.file;
        let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
        let base = join(dir, specifier);
        let stem = [".js", ".mjs", ".cjs", ".jsx"]
            .iter()
            .find_map(|extension| base.strip_suffix(extension))
            .unwrap_or(&base);
        let candidates = [
            base.clone(),
            format!("{stem}.d.ts"),
            format!("{stem}.ts"),
            format!("{stem}.tsx"),
            format!("{stem}.d.mts"),
            format!("{stem}.mts"),
            format!("{base}/index.d.ts"),
            format!("{base}/index.ts"),
            format!("{base}/index.tsx"),
        ];
        candidates.into_iter().find(|candidate| {
            self.modules.contains_key(candidate) && !self.ambient.contains(candidate)
        })
    }

    /// Exported name to the declarations it lands on, following re-exports.
    fn exports(&self, id: &str, seen: &mut Vec<String>) -> BTreeMap<String, Vec<Decl>> {
        let mut out: BTreeMap<String, Vec<Decl>> = BTreeMap::new();
        if seen.iter().any(|seen| seen == id) {
            return out;
        }
        let Some(module) = self.modules.get(id) else {
            return out;
        };
        seen.push(id.to_string());
        if module.implicit {
            for (name, decls) in &module.decls {
                let mut decls = self.through_alias(id, decls.clone(), seen);
                for decl in &mut decls {
                    for entry in decl.iter_mut() {
                        entry.implicit = true;
                    }
                }
                out.insert(name.clone(), decls);
            }
        }
        for (exported, target) in &module.exports {
            let decls = match target {
                Target::Local(local) => match module.decls.get(local) {
                    Some(decls) => self.through_alias(id, decls.clone(), seen),
                    None => match module.imports.get(local) {
                        Some((source, name)) => self.imported(id, source, name, exported, seen),
                        None => Vec::new(),
                    },
                },
                Target::From { source, name } => self.imported(id, source, name, exported, seen),
            };
            if !decls.is_empty() {
                out.insert(exported.clone(), decls);
            }
        }
        for star in &module.stars {
            let Some(target) = self.resolve(id, star) else {
                continue;
            };
            for (name, decls) in self.exports(&target, seen) {
                if name != "default" {
                    out.entry(name).or_insert(decls);
                }
            }
        }
        seen.pop();
        if module.experimental {
            for decl in out.values_mut().flatten() {
                for entry in decl {
                    entry.experimental = true;
                }
            }
        }
        out
    }

    /// A type alias that only renames another type of the module
    /// (`type Deprecated = Types`, `Types` imported or declared there) is
    /// that type: its declaration and members.
    fn through_alias(&self, id: &str, decls: Vec<Decl>, seen: &mut Vec<String>) -> Vec<Decl> {
        let Some(module) = self.modules.get(id) else {
            return decls;
        };
        let target = match decls.as_slice() {
            [decl] => match decl.first() {
                Some(top)
                    if top.kind == EntryKind::Type
                        && top.type_params.is_empty()
                        && top.ty.as_ref().is_some_and(|ty| {
                            !ty.text.is_empty()
                                && ty
                                    .text
                                    .chars()
                                    .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
                        }) =>
                {
                    top.ty.as_ref().map(|ty| ty.text.clone())
                }
                _ => None,
            },
            _ => None,
        };
        let Some(target) = target else {
            return decls;
        };
        let resolved = match module.decls.get(&target) {
            Some(local) if decls[0][0].name != target => local.clone(),
            Some(_) => return decls,
            None => match module.imports.get(&target) {
                Some((source, name)) => self.imported(id, source, name, &target, seen),
                None => return decls,
            },
        };
        if resolved.is_empty()
            || resolved
                .iter()
                .any(|decl| decl[0].kind == EntryKind::External)
        {
            return decls;
        }
        resolved
    }

    /// What `name` of `source` (`*`: the namespace) is, exported as
    /// `exported` from `from`.
    fn imported(
        &self,
        from: &str,
        source: &str,
        name: &str,
        exported: &str,
        seen: &mut Vec<String>,
    ) -> Vec<Decl> {
        let file = self
            .modules
            .get(from)
            .map(|module| module.file.clone())
            .unwrap_or_default();
        let Some(target) = self.resolve(from, source) else {
            let mut entry = ApiEntry {
                module: String::new(),
                path: exported.to_string(),
                name: exported.to_string(),
                kind: EntryKind::External,
                container: None,
                file,
                line: 0,
                signature: format!("export {{ {name} }} from \"{source}\""),
                callables: Vec::new(),
                ty: None,
                optional: false,
                readonly: false,
                type_params: Vec::new(),
                heritage: Vec::new(),
                members: Vec::new(),
                body: None,
                implicit: false,
                deprecated: None,
                experimental: false,
            };
            sign(&mut entry);
            return vec![vec![entry]];
        };
        let exports = self.exports(&target, seen);
        if name != "*" {
            return exports.get(name).cloned().unwrap_or_default();
        }
        // `export * as ns from`: a namespace of the module's exports.
        let mut top = ApiEntry {
            module: String::new(),
            path: exported.to_string(),
            name: exported.to_string(),
            kind: EntryKind::Namespace,
            container: None,
            file,
            line: 0,
            signature: String::new(),
            callables: Vec::new(),
            ty: None,
            optional: false,
            readonly: false,
            type_params: Vec::new(),
            heritage: Vec::new(),
            members: exports.keys().cloned().collect(),
            body: None,
            implicit: false,
            deprecated: None,
            experimental: false,
        };
        sign(&mut top);
        let mut decl = vec![top];
        for (member, decls) in exports {
            for inner in decls {
                for mut entry in inner {
                    rename_root(&mut entry, &member);
                    entry.path = format!("{exported}.{}", entry.path);
                    entry.container = Some(match entry.container {
                        Some(container) => format!("{exported}.{container}"),
                        None => exported.to_string(),
                    });
                    decl.push(entry);
                }
            }
        }
        vec![decl]
    }
}

/// The named types `ty` refers to, with their polarity (see [`Ty::refs`]).
fn type_refs(ty: &TSType, positive: bool, out: &mut Vec<(String, bool)>) {
    let each_signature = |members: &[TSSignature], out: &mut Vec<(String, bool)>| {
        for member in members {
            match member {
                TSSignature::TSPropertySignature(property) => {
                    if let Some(annotation) = &property.type_annotation {
                        type_refs(&annotation.type_annotation, positive, out);
                    }
                }
                TSSignature::TSMethodSignature(method) => {
                    params_refs(&method.params, !positive, out);
                    if let Some(ret) = &method.return_type {
                        type_refs(&ret.type_annotation, positive, out);
                    }
                }
                TSSignature::TSCallSignatureDeclaration(call) => {
                    params_refs(&call.params, !positive, out);
                    if let Some(ret) = &call.return_type {
                        type_refs(&ret.type_annotation, positive, out);
                    }
                }
                TSSignature::TSConstructSignatureDeclaration(call) => {
                    params_refs(&call.params, !positive, out);
                    if let Some(ret) = &call.return_type {
                        type_refs(&ret.type_annotation, positive, out);
                    }
                }
                TSSignature::TSIndexSignature(index) => {
                    type_refs(&index.type_annotation.type_annotation, positive, out);
                }
            }
        }
    };
    match ty {
        TSType::TSTypeReference(reference) => {
            let name = reference.type_name.to_string();
            let name = name.rsplit('.').next().unwrap_or(&name).to_string();
            out.push((name, positive));
            if let Some(args) = &reference.type_arguments {
                for arg in &args.params {
                    type_refs(arg, positive, out);
                }
            }
        }
        TSType::TSUnionType(union) => union
            .types
            .iter()
            .for_each(|ty| type_refs(ty, positive, out)),
        TSType::TSIntersectionType(both) => both
            .types
            .iter()
            .for_each(|ty| type_refs(ty, positive, out)),
        TSType::TSArrayType(array) => type_refs(&array.element_type, positive, out),
        TSType::TSParenthesizedType(inner) => type_refs(&inner.type_annotation, positive, out),
        TSType::TSTypeOperatorType(operator) => type_refs(&operator.type_annotation, positive, out),
        TSType::TSTupleType(tuple) => {
            for element in &tuple.element_types {
                if let Some(ty) = element.as_ts_type() {
                    type_refs(ty, positive, out);
                }
            }
        }
        TSType::TSFunctionType(function) => {
            params_refs(&function.params, !positive, out);
            type_refs(&function.return_type.type_annotation, positive, out);
        }
        TSType::TSConstructorType(function) => {
            params_refs(&function.params, !positive, out);
            type_refs(&function.return_type.type_annotation, positive, out);
        }
        TSType::TSTypeLiteral(literal) => each_signature(&literal.members, out),
        TSType::TSImportType(import) => {
            if let Some(qualifier) = &import.qualifier {
                let name = match qualifier {
                    oxc::ast::ast::TSImportTypeQualifier::Identifier(id) => id.name.to_string(),
                    oxc::ast::ast::TSImportTypeQualifier::QualifiedName(name) => {
                        name.right.name.to_string()
                    }
                };
                out.push((name, positive));
            }
            if let Some(args) = &import.type_arguments {
                for arg in &args.params {
                    type_refs(arg, positive, out);
                }
            }
        }
        _ => {}
    }
}

fn params_refs(params: &FormalParameters, positive: bool, out: &mut Vec<(String, bool)>) {
    for param in &params.items {
        if let Some(annotation) = &param.pattern.type_annotation {
            type_refs(&annotation.type_annotation, positive, out);
        }
    }
    if let Some(rest) = &params.rest {
        if let Some(annotation) = &rest.argument.type_annotation {
            type_refs(&annotation.type_annotation, positive, out);
        }
    }
}
