//! All that oxc knows of a script, for `blood/javascript_facts` and
//! `blood/params`.

use oxc::allocator::Allocator;
use oxc::ast::ast::{MethodDefinitionKind, PropertyKind, TSMethodSignatureKind};
use oxc::ast::AstKind;
use oxc::diagnostics::OxcDiagnostic;
use oxc::parser::Parser;
use oxc::semantic::{NodeId, Scoping, Semantic, SemanticBuilder, SymbolFlags, SymbolId};
use oxc::span::{SourceType, Span};
use serde_json::json;

use super::{flag, flags, symbol, text_of, write_place, Detail, Kinds};
use crate::facts::Encoder;
use crate::message;

/// Flags of nodes that only this says. The others are those of the tree.
mod more {
    /// A reference that reads.
    pub const READ: u32 = 1 << 9;
    pub const GENERATOR: u32 = 1 << 10;
    /// An arrow function without braces.
    pub const EXPRESSION: u32 = 1 << 11;
    /// `{ name() {} }`.
    pub const METHOD: u32 = 1 << 12;
    pub const GET: u32 = 1 << 13;
    pub const SET: u32 = 1 << 14;
    pub const CONSTRUCTOR: u32 = 1 << 15;
    /// A parameter that declares a property: `private name`.
    pub const MODIFIER: u32 = 1 << 16;
}

/// What a symbol is, bit by bit. The first two are those of the tree.
const SYMBOL_FLAGS: [SymbolFlags; 14] = [
    SymbolFlags::Function,
    SymbolFlags::Class,
    SymbolFlags::Interface,
    SymbolFlags::TypeAlias,
    SymbolFlags::RegularEnum,
    SymbolFlags::ConstEnum,
    SymbolFlags::EnumMember,
    SymbolFlags::ConstVariable,
    SymbolFlags::FunctionScopedVariable,
    SymbolFlags::BlockScopedVariable,
    SymbolFlags::Import,
    SymbolFlags::TypeImport,
    SymbolFlags::TypeParameter,
    SymbolFlags::CatchVariable,
];

/// The answer begins as the tree does, with more flags and texts. Of the
/// whole, each symbol also has the node that declares it, those that declare
/// it again, and its references as nodes, in oxc's order. After the nodes
/// come the holes of patterns (`[, a]`: the pattern and the position) and the
/// comments. Of a module, each symbol only has its references, as spans.
pub(super) fn whole(source_type: SourceType, text: &str, detail: Detail) -> Vec<u8> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let built = SemanticBuilder::new().build(&parsed.program);
    let semantic = built.semantic;
    let mut out = Encoder::default();
    out.count(semantic.scoping().symbols_len());
    for symbol in semantic.scoping().symbol_ids() {
        write_symbol(&mut out, semantic.scoping(), symbol);
        if detail == Detail::Whole {
            write_nodes_of(&mut out, semantic.scoping(), symbol);
        } else {
            write_references(&mut out, &semantic, symbol);
        }
    }
    let kept = if detail == Detail::Whole {
        None
    } else {
        Some(module_nodes(&semantic))
    };
    write_nodes(&mut out, &semantic, &allocator, kept.as_deref());
    if detail == Detail::Whole {
        write_holes(&mut out, &semantic);
        out.count(parsed.program.comments.len());
        for comment in &parsed.program.comments {
            write_span(&mut out, comment.span);
        }
    }
    let head = json!({
        "broken": parsed.errors.first().map(ToString::to_string),
        "unparsed": messages(&parsed.errors),
        "misused": messages(&built.errors),
    });
    message(&head, &out.finish())
}

fn messages(errors: &[OxcDiagnostic]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

fn write_span(out: &mut Encoder, span: Span) {
    out.word(span.start);
    out.word(span.end);
}

fn write_symbol<'a>(out: &mut Encoder<'a>, scoping: &'a Scoping, symbol: SymbolId) {
    let flags = scoping.symbol_flags(symbol);
    let bits = SYMBOL_FLAGS.iter().enumerate();
    let bits = bits.filter(|(_, flag)| flags.intersects(**flag));
    out.text(scoping.symbol_name(symbol));
    write_span(out, scoping.symbol_span(symbol));
    out.word(scoping.symbol_scope_id(symbol).index() as u32);
    out.word(bits.fold(0, |all, (bit, _)| all | 1 << bit));
}

fn write_nodes_of(out: &mut Encoder, scoping: &Scoping, symbol: SymbolId) {
    let again = scoping.symbol_redeclarations(symbol);
    let references = scoping.get_resolved_references(symbol);
    out.word(scoping.symbol_declaration(symbol).index() as u32);
    out.count(again.len());
    for declared in again {
        out.word(declared.declaration.index() as u32);
    }
    out.count(scoping.get_resolved_reference_ids(symbol).len());
    for reference in references {
        out.word(reference.node_id().index() as u32);
    }
}

fn write_references(out: &mut Encoder, semantic: &Semantic, symbol: SymbolId) {
    let scoping = semantic.scoping();
    out.count(scoping.get_resolved_reference_ids(symbol).len());
    for reference in scoping.get_resolved_references(symbol) {
        write_span(out, semantic.reference_span(reference));
    }
}

/// The nodes of [`Detail::Module`].
fn module_nodes(semantic: &Semantic) -> Vec<NodeId> {
    let nodes = semantic.nodes();
    let mut kept = Vec::new();
    let mut is_open = vec![false; nodes.len()];
    for node in nodes.iter() {
        let id = node.id();
        let parent = nodes.parent_id(id);
        let is_kept = match nodes.kind(parent) {
            AstKind::Program(_) => parent == id || is_import_or_export(&node.kind()),
            _ => is_open[parent.index()],
        };
        if is_kept {
            is_open[id.index()] = !matches!(
                node.kind(),
                AstKind::FunctionBody(_) | AstKind::ClassBody(_)
            );
            kept.push(id);
        }
    }
    kept
}

fn is_import_or_export(kind: &AstKind) -> bool {
    matches!(
        kind,
        AstKind::ImportDeclaration(_)
            | AstKind::ExportNamedDeclaration(_)
            | AstKind::ExportDefaultDeclaration(_)
            | AstKind::ExportAllDeclaration(_)
            | AstKind::TSImportEqualsDeclaration(_)
            | AstKind::TSExportAssignment(_)
            | AstKind::TSNamespaceExportDeclaration(_)
    )
}

/// All nodes, or those of `kept`, which then count from 0.
fn write_nodes<'a>(
    out: &mut Encoder<'a>,
    semantic: &Semantic<'a>,
    allocator: &'a Allocator,
    kept: Option<&[NodeId]>,
) {
    let nodes = semantic.nodes();
    let scoping = semantic.scoping();
    let mut kinds = Kinds::new();
    out.count(kept.map_or(nodes.len(), <[_]>::len));
    let mut write = |id: NodeId, parent: Option<u32>| {
        let kind = nodes.kind(id);
        let text = text_of(&kind).or_else(|| more_text(&kind, allocator));
        kinds.write(out, allocator, kind);
        write_place(out, kind, parent);
        out.option_text(text);
        out.word(flags(&kind, scoping) | more_flags(&kind, scoping));
        out.option(symbol(&kind, scoping));
    };
    let place = |parent: NodeId| match kept {
        Some(kept) => kept.binary_search(&parent).ok(),
        None => Some(parent.index()),
    };
    let mut write = |id: NodeId| {
        let parent = nodes.parent_id(id);
        let parent = if parent == id { None } else { place(parent) };
        write(id, parent.map(|place| place as u32));
    };
    match kept {
        Some(kept) => kept.iter().for_each(|id| write(*id)),
        None => nodes.iter().for_each(|node| write(node.id())),
    }
}

/// The operator of an expression, and the value of a literal. A number is
/// written out in full.
fn more_text<'a>(kind: &AstKind<'a>, allocator: &'a Allocator) -> Option<&'a str> {
    Some(match kind {
        AstKind::AssignmentExpression(it) => it.operator.as_str(),
        AstKind::BinaryExpression(it) => it.operator.as_str(),
        AstKind::UnaryExpression(it) => it.operator.as_str(),
        AstKind::JSXIdentifier(it) => it.name.as_str(),
        AstKind::BooleanLiteral(it) => it.as_str(),
        AstKind::NullLiteral(_) => "null",
        AstKind::NumericLiteral(it) => allocator.alloc_str(&it.value.to_string()),
        AstKind::BigIntLiteral(it) => it.value.as_str(),
        AstKind::RegExpLiteral(it) => allocator.alloc_str(&it.regex.to_string()),
        _ => return None,
    })
}

fn more_flags(kind: &AstKind, scoping: &Scoping) -> u32 {
    let when = |is: bool, flag: u32| if is { flag } else { 0 };
    match kind {
        AstKind::IdentifierReference(it) => it.reference_id.get().map_or(0, |id| {
            let reference = scoping.get_reference(id);
            when(reference.is_read(), more::READ) | when(reference.is_type(), flag::TYPE)
        }),
        AstKind::Function(it) => when(it.generator, more::GENERATOR),
        AstKind::ArrowFunctionExpression(it) => when(it.expression, more::EXPRESSION),
        AstKind::MethodDefinition(it) => match it.kind {
            MethodDefinitionKind::Constructor => more::CONSTRUCTOR,
            MethodDefinitionKind::Method => 0,
            MethodDefinitionKind::Get => more::GET,
            MethodDefinitionKind::Set => more::SET,
        },
        AstKind::ObjectProperty(it) => {
            when(it.method, more::METHOD)
                | match it.kind {
                    PropertyKind::Init => 0,
                    PropertyKind::Get => more::GET,
                    PropertyKind::Set => more::SET,
                }
        }
        AstKind::BindingProperty(it) => when(it.computed, flag::COMPUTED),
        AstKind::AssignmentTargetPropertyProperty(it) => when(it.computed, flag::COMPUTED),
        AstKind::FormalParameter(it) => when(it.has_modifier(), more::MODIFIER),
        AstKind::TSPropertySignature(it) => {
            when(it.computed, flag::COMPUTED) | when(it.optional, flag::OPTIONAL)
        }
        AstKind::TSMethodSignature(it) => {
            when(it.computed, flag::COMPUTED)
                | match it.kind {
                    TSMethodSignatureKind::Method => 0,
                    TSMethodSignatureKind::Get => more::GET,
                    TSMethodSignatureKind::Set => more::SET,
                }
        }
        _ => 0,
    }
}

/// `[, a]` as a pattern has no node for what it leaves out.
fn write_holes(out: &mut Encoder, semantic: &Semantic) {
    let mut holes = Vec::new();
    for node in semantic.nodes().iter() {
        let mut look = |position: usize, is_hole: bool| {
            if is_hole {
                holes.push([node.id().index() as u32, position as u32]);
            }
        };
        match node.kind() {
            AstKind::ArrayPattern(it) => {
                let elements = it.elements.iter().enumerate();
                elements.for_each(|(at, element)| look(at, element.is_none()));
            }
            AstKind::ArrayAssignmentTarget(it) => {
                let elements = it.elements.iter().enumerate();
                elements.for_each(|(at, element)| look(at, element.is_none()));
            }
            _ => {}
        }
    }
    out.count(holes.len());
    for [pattern, position] in holes {
        out.word(pattern);
        out.word(position);
    }
}
