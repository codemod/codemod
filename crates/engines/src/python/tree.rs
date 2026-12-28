//! The syntax tree of a Python text as ruff's parser makes it, for
//! `blood/engines/python_tree.blood`. What any of it means is decided there
//! and above.

use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor, TraversalSignal};
use ruff_python_ast::{self as ast, AnyNodeRef, Expr, ModModule, NodeKind, Stmt};
use ruff_text_size::{Ranged, TextRange};
use rustc_hash::FxHashMap;

use crate::facts::Encoder;

/// What the parser says is wrong with a text first, and the text as far as
/// the parser got.
pub fn parse(text: &str) -> (Option<String>, ModModule) {
    let options = ruff_python_parser::Mode::Module.into();
    let parsed = ruff_python_parser::parse_unchecked(text, options);
    let broken = parsed.errors().first().map(ToString::to_string);
    let module = parsed.try_into_module().expect("a module was asked for");
    (broken, module.into_syntax())
}

/// The tree in the form that `facts` describes. First the names of the kinds
/// that it has. Then its nodes, each before its children and those in the
/// order they are written: the place of its kind among those names, start,
/// end, the number after the last node inside, and its text; see
/// [`text_of`].
pub fn encode(module: &ModModule) -> Vec<u8> {
    let nodes = Nodes::of(module);
    let mut kinds = Kinds::default();
    let places: Vec<u32> = nodes.iter().map(|node| kinds.place(node.kind)).collect();
    let mut out = Encoder::default();
    out.count(kinds.names.len());
    for name in &kinds.names {
        out.text(name);
    }
    out.count(nodes.len());
    for (node, kind) in nodes.iter().zip(places) {
        out.word(kind);
        out.word(node.range.start().to_u32());
        out.word(node.range.end().to_u32());
        out.word(node.after);
        out.option_text(node.text);
    }
    out.finish()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    /// A block, also an empty one: it tells the blocks of a statement apart.
    /// Its range is that of its statements.
    Suite,
    /// A key and its value, or only a value: `**value`.
    DictItem,
    /// A node of ruff's.
    Of(NodeKind),
}

#[derive(Default)]
struct Kinds {
    names: Vec<String>,
    places: FxHashMap<Kind, u32>,
}

impl Kinds {
    fn place(&mut self, kind: Kind) -> u32 {
        *self.places.entry(kind).or_insert_with(|| {
            self.names.push(match kind {
                Kind::Suite => "Suite".into(),
                Kind::DictItem => "DictItem".into(),
                Kind::Of(kind) => format!("{kind:?}"),
            });
            self.names.len() as u32 - 1
        })
    }
}

struct Node<'a> {
    kind: Kind,
    range: TextRange,
    after: u32,
    text: Option<&'a str>,
}

/// The nodes of a tree while it is walked.
#[derive(Default)]
struct Nodes<'a> {
    all: Vec<Node<'a>>,
    /// Those that the walk is inside of.
    open: Vec<usize>,
    /// The text of the parameter that comes next.
    sort: Option<&'static str>,
}

impl<'a> Nodes<'a> {
    fn of(module: &'a ModModule) -> Vec<Node<'a>> {
        let mut nodes = Nodes::default();
        nodes.enter_node(module.into());
        nodes.visit_body(&module.body);
        nodes.leave();
        nodes.all
    }

    fn enter(&mut self, kind: Kind, range: TextRange, text: Option<&'a str>) {
        self.open.push(self.all.len());
        self.all.push(Node {
            kind,
            range,
            after: 0,
            text,
        });
    }

    fn leave(&mut self) {
        let after = self.all.len() as u32;
        if let Some(node) = self.open.pop() {
            self.all[node].after = after;
        }
    }

    fn dict(&mut self, dict: &'a ast::ExprDict) {
        self.enter_node(dict.into());
        for item in &dict.items {
            let start = item.key.as_ref().map_or(item.value.start(), Ranged::start);
            let range = TextRange::new(start, item.value.end());
            self.enter(Kind::DictItem, range, None);
            if let Some(key) = &item.key {
                self.visit_expr(key);
            }
            self.visit_expr(&item.value);
            self.leave();
        }
        self.leave();
    }
}

impl<'a> SourceOrderVisitor<'a> for Nodes<'a> {
    fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
        let text = self.sort.take().or_else(|| text_of(node));
        self.enter(Kind::Of(node.kind()), node.range(), text);
        TraversalSignal::Traverse
    }

    fn leave_node(&mut self, _: AnyNodeRef<'a>) {
        self.leave();
    }

    fn visit_body(&mut self, body: &'a [Stmt]) {
        let range = match body {
            [] => TextRange::default(),
            [first, ..] => TextRange::new(first.start(), body[body.len() - 1].end()),
        };
        self.enter(Kind::Suite, range, None);
        source_order::walk_body(self, body);
        self.leave();
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Dict(dict) => self.dict(dict),
            _ => source_order::walk_expr(self, expr),
        }
    }

    fn visit_parameters(&mut self, parameters: &'a ast::Parameters) {
        self.enter_node(parameters.into());
        for parameter in &parameters.posonlyargs {
            self.sort = Some("/");
            self.visit_parameter_with_default(parameter);
        }
        for parameter in &parameters.args {
            self.visit_parameter_with_default(parameter);
        }
        if let Some(parameter) = &parameters.vararg {
            self.sort = Some("*");
            self.visit_parameter(parameter);
        }
        for parameter in &parameters.kwonlyargs {
            self.sort = Some("*");
            self.visit_parameter_with_default(parameter);
        }
        if let Some(parameter) = &parameters.kwarg {
            self.sort = Some("**");
            self.visit_parameter(parameter);
        }
        self.leave();
    }
}

/// The last node of a kind with exactly this range.
pub fn find<'a>(module: &'a ModModule, kind: &str, range: TextRange) -> Option<AnyNodeRef<'a>> {
    struct Finder<'a, 'k> {
        kind: &'k str,
        range: TextRange,
        found: Option<AnyNodeRef<'a>>,
    }
    impl<'a> SourceOrderVisitor<'a> for Finder<'a, '_> {
        fn enter_node(&mut self, node: AnyNodeRef<'a>) -> TraversalSignal {
            if !node.range().contains_range(self.range) {
                return TraversalSignal::Skip;
            }
            if node.range() == self.range && format!("{:?}", node.kind()) == self.kind {
                self.found = Some(node);
            }
            TraversalSignal::Traverse
        }
    }
    let mut finder = Finder {
        kind,
        range,
        found: None,
    };
    finder.visit_body(&module.body);
    finder.found
}

/// What a node is besides its kind and children: a name, the value of a
/// string, an operator (of a comparison with only one). For a parameter: `/`
/// when it is only passed by position (`ParameterWithDefault`), `*` when only
/// by name, `*` and `**` for those that take the rest (`Parameter`).
fn text_of(node: AnyNodeRef<'_>) -> Option<&str> {
    Some(match node {
        AnyNodeRef::Identifier(it) => it.as_str(),
        AnyNodeRef::ExprName(it) => it.id.as_str(),
        AnyNodeRef::ExprStringLiteral(it) => it.value.to_str(),
        AnyNodeRef::ExprBoolOp(it) => it.op.as_str(),
        AnyNodeRef::ExprBinOp(it) => it.op.as_str(),
        AnyNodeRef::ExprUnaryOp(it) => it.op.as_str(),
        AnyNodeRef::StmtAugAssign(it) => it.op.as_str(),
        AnyNodeRef::ExprCompare(it) => match it.ops.as_ref() {
            [op] => op.as_str(),
            _ => return None,
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nodes of a text as `kind text`, indented by their depth.
    fn shown(text: &str) -> Vec<String> {
        let (_, module) = parse(text);
        let nodes = Nodes::of(&module);
        let mut kinds = Kinds::default();
        let mut ends: Vec<u32> = Vec::new();
        let mut lines = Vec::new();
        for (at, node) in nodes.iter().enumerate() {
            while ends.last().is_some_and(|end| *end <= at as u32) {
                ends.pop();
            }
            let place = kinds.place(node.kind) as usize;
            let text = node.text.map_or(String::new(), |text| format!(" {text}"));
            lines.push(format!(
                "{}{}{text}",
                " ".repeat(ends.len()),
                kinds.names[place]
            ));
            ends.push(node.after);
        }
        lines
    }

    #[test]
    fn blocks_and_dict_items_are_nodes_of_their_own() {
        let expected = [
            "ModModule",
            " Suite",
            "  StmtFor",
            "   ExprName a",
            "   ExprDict",
            "    DictItem",
            "     ExprStringLiteral k",
            "      StringLiteral",
            "     ExprName v",
            "    DictItem",
            "     ExprName w",
            "   Suite",
            "    StmtPass",
            "   Suite",
        ];
        assert_eq!(shown("for a in {'k': v, **w}:\n  pass\n"), expected);
    }

    #[test]
    fn parameters_say_how_they_are_passed() {
        let lines = shown("def f(a, /, b, *c, d, **e): pass\n");
        let parameters: Vec<&str> = lines
            .iter()
            .map(|line| line.trim())
            .filter(|line| line.starts_with("Parameter") || line.starts_with("Identifier"))
            .collect();
        let expected = [
            "Identifier f",
            "Parameters",
            "ParameterWithDefault /",
            "Parameter",
            "Identifier a",
            "ParameterWithDefault",
            "Parameter",
            "Identifier b",
            "Parameter *",
            "Identifier c",
            "ParameterWithDefault *",
            "Parameter",
            "Identifier d",
            "Parameter **",
            "Identifier e",
        ];
        assert_eq!(parameters, expected);
    }

    #[test]
    fn a_node_is_found_by_its_kind_and_range() {
        let (_, module) = parse("x.y\n");
        let range = TextRange::new(0.into(), 3.into());
        let found = |kind| find(&module, kind, range).map(|node| node.kind());
        assert_eq!(found("ExprAttribute"), Some(NodeKind::ExprAttribute));
        assert_eq!(found("StmtExpr"), Some(NodeKind::StmtExpr));
        assert_eq!(found("ExprName"), None);
    }
}
