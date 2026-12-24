//! JavaScript and TypeScript as oxc reads and prints it, for
//! `blood/workflow_build`: the syntax tree of a text with what its names
//! mean, and a text without its types. What any of it means to a workflow is
//! decided there.

use std::path::{Path, PathBuf};

use oxc::allocator::Allocator;
use oxc::ast::AstKind;
use oxc::codegen::{Codegen, CodegenOptions, CommentOptions};
use oxc::parser::Parser;
use oxc::semantic::{Scoping, SemanticBuilder, SymbolFlags};
use oxc::span::{GetSpan, SourceType};
use oxc::transformer::{TransformOptions, Transformer};
use serde::Deserialize;
use serde_json::json;

use crate::facts::Encoder;
use crate::{answer, bytes, failure, message, read};

mod detail;

/// The text follows the message's line.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Syntax {
    #[serde(rename = "typescript")]
    TypeScript,
    /// What the extension of this path says, or else of `otherwise`.
    Path {
        path: String,
        otherwise: String,
        #[serde(default)]
        detail: Detail,
    },
}

/// How much to say of a text.
#[derive(Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Detail {
    /// The tree with what its names mean.
    #[default]
    Tree,
    /// Everything there is: see [`detail::whole`].
    Whole,
    /// The symbols and where they are used, and of the nodes only what
    /// statements that import or export have outside of the bodies of
    /// functions and classes.
    Module,
}

impl Syntax {
    fn source_type(&self) -> SourceType {
        match self {
            Syntax::TypeScript => SourceType::ts(),
            Syntax::Path {
                path, otherwise, ..
            } => SourceType::from_path(path)
                .or_else(|_| SourceType::from_extension(otherwise))
                .unwrap_or_else(|_| SourceType::mjs()),
        }
    }

    fn detail(&self) -> Detail {
        match self {
            Syntax::TypeScript => Detail::Tree,
            Syntax::Path { detail, .. } => *detail,
        }
    }
}

/// Parse a text. The answer has what the parser says is wrong first, or
/// null, as `broken`; its body is the tree, as far as the parser got. With
/// more detail than the tree, it has all that is wrong: what the parser says
/// as `unparsed`, and what is wrong with the names as `misused`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_script_tree(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| {
        let parsed = read::<Syntax>(input).and_then(|(syntax, text)| {
            let text = std::str::from_utf8(text).map_err(|error| error.to_string())?;
            Ok(match syntax.detail() {
                Detail::Tree => tree(syntax.source_type(), text),
                detail => detail::whole(syntax.source_type(), text, detail),
            })
        });
        parsed.unwrap_or_else(failure)
    })
}

/// What a node is, besides its kind. Each kind has only some of them.
mod flag {
    /// An import or export of types only.
    pub const TYPE: u32 = 1;
    /// A key in brackets.
    pub const COMPUTED: u32 = 1 << 1;
    pub const STATIC: u32 = 1 << 2;
    /// `{ name }`.
    pub const SHORTHAND: u32 = 1 << 3;
    /// `?.` stands before it.
    pub const OPTIONAL: u32 = 1 << 4;
    pub const ASYNC: u32 = 1 << 5;
    /// An import with a clause (`import {} from`), if only an empty one.
    pub const CLAUSE: u32 = 1 << 6;
    /// A reference to a value, not a type.
    pub const VALUE: u32 = 1 << 7;
    /// A reference that assigns.
    pub const WRITE: u32 = 1 << 8;
}

/// The tree in the form that `facts` describes. First the symbols, in the
/// order they are declared: name, where the name stands, the number of the
/// scope (0 is the module's), and 1 for a function, 2 for a class. Then the
/// nodes, each before its children, in the order oxc visits them: the name
/// of the kind, start, end, parent, text (a name, the value of a string),
/// flags, and the symbol that it declares or refers to.
fn tree(source_type: SourceType, text: &str) -> Vec<u8> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let broken = match parsed.errors.first() {
        Some(error) => Some(error.to_string()),
        None => parsed.panicked.then(String::new),
    };
    let semantic = SemanticBuilder::new().build(&parsed.program).semantic;
    let scoping = semantic.scoping();
    let mut out = Encoder::default();
    out.count(scoping.symbols_len());
    for symbol in scoping.symbol_ids() {
        out.text(scoping.symbol_name(symbol));
        let span = scoping.symbol_span(symbol);
        let flags = scoping.symbol_flags(symbol);
        out.word(span.start);
        out.word(span.end);
        out.word(scoping.symbol_scope_id(symbol).index() as u32);
        out.word(
            u32::from(flags.intersects(SymbolFlags::Function))
                | u32::from(flags.intersects(SymbolFlags::Class)) << 1,
        );
    }
    let mut kinds = Kinds::new();
    out.count(semantic.nodes().len());
    for node in semantic.nodes().iter() {
        let kind = node.kind();
        let parent = semantic.nodes().parent_id(node.id());
        let parent = (parent != node.id()).then_some(parent.index() as u32);
        kinds.write(&mut out, &allocator, kind);
        write_place(&mut out, kind, parent);
        out.option_text(text_of(&kind));
        out.word(flags(&kind, scoping));
        out.option(symbol(&kind, scoping));
    }
    message(&json!({ "broken": broken }), &out.finish())
}

/// The texts of the names of kinds.
struct Kinds([Option<u32>; 256]);

impl Kinds {
    fn new() -> Self {
        Kinds([None; 256])
    }

    fn write<'a>(&mut self, out: &mut Encoder<'a>, allocator: &'a Allocator, kind: AstKind) {
        let id = *self.0[kind.ty() as usize]
            .get_or_insert_with(|| out.text_id(allocator.alloc_str(&format!("{:?}", kind.ty()))));
        out.word(id);
    }
}

fn write_place(out: &mut Encoder, kind: AstKind, parent: Option<u32>) {
    let span = kind.span();
    out.word(span.start);
    out.word(span.end);
    out.option(parent);
}

fn text_of<'a>(kind: &AstKind<'a>) -> Option<&'a str> {
    Some(match kind {
        AstKind::IdentifierName(it) => it.name.as_str(),
        AstKind::IdentifierReference(it) => it.name.as_str(),
        AstKind::BindingIdentifier(it) => it.name.as_str(),
        AstKind::PrivateIdentifier(it) => it.name.as_str(),
        AstKind::StringLiteral(it) => it.value.as_str(),
        // None when an escape in it means nothing.
        AstKind::TemplateElement(it) => it.value.cooked?.as_str(),
        AstKind::VariableDeclaration(it) => it.kind.as_str(),
        _ => return None,
    })
}

fn flags(kind: &AstKind, scoping: &Scoping) -> u32 {
    let when = |is: bool, flag: u32| if is { flag } else { 0 };
    match kind {
        AstKind::IdentifierReference(it) => it.reference_id.get().map_or(0, |id| {
            let reference = scoping.get_reference(id);
            when(reference.is_value(), flag::VALUE) | when(reference.is_write(), flag::WRITE)
        }),
        AstKind::ImportDeclaration(it) => {
            when(it.import_kind.is_type(), flag::TYPE) | when(it.specifiers.is_some(), flag::CLAUSE)
        }
        AstKind::ImportSpecifier(it) => when(it.import_kind.is_type(), flag::TYPE),
        AstKind::ExportNamedDeclaration(it) => when(it.export_kind.is_type(), flag::TYPE),
        AstKind::ExportAllDeclaration(it) => when(it.export_kind.is_type(), flag::TYPE),
        AstKind::ExportSpecifier(it) => when(it.export_kind.is_type(), flag::TYPE),
        AstKind::ObjectProperty(it) => {
            when(it.computed, flag::COMPUTED) | when(it.shorthand, flag::SHORTHAND)
        }
        AstKind::MethodDefinition(it) => {
            when(it.computed, flag::COMPUTED) | when(it.r#static, flag::STATIC)
        }
        AstKind::PropertyDefinition(it) => {
            when(it.computed, flag::COMPUTED) | when(it.r#static, flag::STATIC)
        }
        AstKind::AccessorProperty(it) => {
            when(it.computed, flag::COMPUTED) | when(it.r#static, flag::STATIC)
        }
        AstKind::CallExpression(it) => when(it.optional, flag::OPTIONAL),
        AstKind::StaticMemberExpression(it) => when(it.optional, flag::OPTIONAL),
        AstKind::Function(it) => when(it.r#async, flag::ASYNC),
        AstKind::ArrowFunctionExpression(it) => when(it.r#async, flag::ASYNC),
        _ => 0,
    }
}

fn symbol(kind: &AstKind, scoping: &Scoping) -> Option<u32> {
    let symbol = match kind {
        AstKind::BindingIdentifier(it) => it.symbol_id.get(),
        AstKind::IdentifierReference(it) => {
            scoping.get_reference(it.reference_id.get()?).symbol_id()
        }
        _ => None,
    };
    symbol.map(|symbol| symbol.index() as u32)
}

#[derive(Deserialize)]
struct Printing {
    /// What the text is called.
    file: String,
    comments: bool,
}

/// TypeScript as the JavaScript that oxc prints for it. The answer has the
/// size of the code, which is its body, and `lines`: for each line of the
/// code the one of the text that it came from, from 0, or null. Or it is
/// what is wrong with the text (`unparsed`) or with its types (`untyped`).
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_script_strip(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| {
        let stripped = read::<Printing>(input).and_then(|(asked, text)| {
            let text = std::str::from_utf8(text).map_err(|error| error.to_string())?;
            Ok(strip(&asked.file, text, asked.comments))
        });
        match stripped {
            Ok(Ok((code, lines))) => message(&json!({ "lines": lines }), code.as_bytes()),
            Ok(Err(Unstripped::Syntax(why))) => message(&json!({ "unparsed": why }), &[]),
            Ok(Err(Unstripped::Types(why))) => message(&json!({ "untyped": why }), &[]),
            Err(why) => failure(why),
        }
    })
}

#[derive(Debug)]
pub(crate) enum Unstripped {
    Syntax(String),
    Types(String),
}

pub(crate) fn strip(
    file: &str,
    text: &str,
    comments: bool,
) -> Result<(String, Vec<Option<u32>>), Unstripped> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, SourceType::ts()).parse();
    if let Some(error) = parsed.errors.first() {
        return Err(Unstripped::Syntax(error.to_string()));
    }
    let mut program = parsed.program;
    let scoping = SemanticBuilder::new()
        .build(&program)
        .semantic
        .into_scoping();
    let transformed = Transformer::new(&allocator, Path::new(file), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
    if let Some(error) = transformed.errors.first() {
        return Err(Unstripped::Types(error.to_string()));
    }
    let options = CodegenOptions {
        comments: if comments {
            CommentOptions::default()
        } else {
            CommentOptions::disabled()
        },
        source_map_path: Some(PathBuf::from(file)),
        ..CodegenOptions::default()
    };
    let generated = Codegen::new().with_options(options).build(&program);
    let mut lines = vec![None; generated.code.lines().count() + 1];
    for token in generated.map.iter().flat_map(|map| map.get_tokens()) {
        if let Some(line) = lines.get_mut(token.get_dst_line() as usize) {
            line.get_or_insert(token.get_src_line());
        }
    }
    Ok((generated.code, lines))
}
