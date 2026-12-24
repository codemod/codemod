//! Syntax trees of the page's parser, copied here whole: ast-grep looks at
//! nodes far too often to ask the page about each.

use std::borrow::Cow;
use std::ops::Range;
use std::rc::Rc;

use ast_grep_core::source::{Content, Edit, SgNode};
use ast_grep_core::Position;
use serde_json::json;

use crate::answers::{failure, message};
use crate::language::{field, names, Lang, Names};
use crate::page;

/// How many numbers the page gives for a node.
const FIELDS: usize = 10;
const NAMED: u32 = 1 << 16;
const MISSING: u32 = 1 << 17;
/// The kind of the nodes that stand for what cannot be parsed.
const ERROR: u16 = u16::MAX;
/// The parent of the root.
const NONE: u32 = u32::MAX;

struct Node {
    /// The kind, and what else it is.
    kind: u32,
    /// The field of its parent that it is, or 0.
    field: u32,
    id: u32,
    parent: u32,
    range: Range<usize>,
    /// Line and column, in UTF-16 code units.
    start: (u32, u32),
    end: (u32, u32),
    /// Where its children are in `Tree::children`.
    children: Range<usize>,
}

pub(crate) struct Tree {
    text: Units,
    names: Rc<Names>,
    /// Each before its children, in the order of the text.
    nodes: Vec<Node>,
    children: Vec<u32>,
}

#[derive(Clone)]
pub(crate) struct Doc {
    language: Lang,
    tree: Rc<Tree>,
}

/// The bytes at which the UTF-16 code units of a text start, and its size.
/// None when they are the same.
fn offsets(text: &str) -> Option<Vec<usize>> {
    if text.is_ascii() {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() + 1);
    for (at, c) in text.char_indices() {
        out.push(at);
        if c.len_utf16() == 2 {
            // The middle of a character counts as its end.
            out.push(at + c.len_utf8());
        }
    }
    out.push(text.len());
    Some(out)
}

/// What the page says of a text: `FIELDS` numbers for each node. They are the
/// kind with its flags, the field, the id, the number of the parent, the
/// first and the last code unit, then the line and column of both.
fn parse(text: &str) -> Result<Vec<u8>, String> {
    let words = page::ask("parse", text.as_bytes())?;
    if words.is_empty() {
        return Err("Failed to parse".to_string());
    }
    Ok(words)
}

impl Tree {
    fn new(text: &str, words: &[u8]) -> Self {
        let offsets = offsets(text);
        let byte = |unit: u32| match &offsets {
            Some(offsets) => offsets.get(unit as usize).copied().unwrap_or(text.len()),
            None => (unit as usize).min(text.len()),
        };
        let mut nodes: Vec<Node> = words
            .as_chunks::<{ FIELDS * 4 }>()
            .0
            .iter()
            .map(|node| {
                let word = |at: usize| u32::from_le_bytes(node.as_chunks().0[at]);
                Node {
                    kind: word(0),
                    field: word(1),
                    id: word(2),
                    parent: word(3),
                    range: byte(word(4))..byte(word(5)),
                    start: (word(6), word(7)),
                    end: (word(8), word(9)),
                    children: 0..0,
                }
            })
            .collect();
        let mut counts = vec![0; nodes.len()];
        for node in &nodes {
            if node.parent != NONE {
                counts[node.parent as usize] += 1;
            }
        }
        let mut start = 0;
        for (node, count) in nodes.iter_mut().zip(counts) {
            node.children = start..start;
            start += count;
        }
        let mut children = vec![0; start];
        for at in 1..nodes.len() {
            let parent = nodes[at].parent as usize;
            let place = &mut nodes[parent].children.end;
            children[*place] = at as u32;
            *place += 1;
        }
        Self {
            text: Units(text.to_string()),
            names: names(),
            nodes,
            children,
        }
    }
}

impl Doc {
    pub(crate) fn parse(text: &str, language: Lang) -> Result<Self, String> {
        let words = parse(text)?;
        Ok(Self {
            language,
            tree: Rc::new(Tree::new(text, &words)),
        })
    }

    pub(crate) fn text(&self) -> &str {
        &self.tree.text.0
    }
}

impl ast_grep_core::Doc for Doc {
    type Source = Units;
    type Lang = Lang;
    type Node<'r> = Place<'r>;

    fn get_lang(&self) -> &Lang {
        &self.language
    }

    fn get_source(&self) -> &Units {
        &self.tree.text
    }

    fn root_node(&self) -> Place<'_> {
        Place {
            tree: &self.tree,
            at: 0,
        }
    }

    fn do_edit(&mut self, edit: &Edit<Units>) -> Result<(), String> {
        let mut text = self.tree.text.0.clone().into_bytes();
        let end = edit.position + edit.deleted_length;
        text.splice(edit.position..end, edit.inserted_text.iter().copied());
        let text = String::from_utf8(text).map_err(|e| e.to_string())?;
        *self = Self::parse(&text, self.language)?;
        Ok(())
    }

    fn get_node_text<'a>(&'a self, node: &Place<'a>) -> Cow<'a, str> {
        Cow::Borrowed(&self.tree.text.0[node.node().range.clone()])
    }
}

/// A text whose columns are what the page said, and need no counting.
pub(crate) struct Units(String);

impl Content for Units {
    type Underlying = u8;

    fn get_range(&self, range: Range<usize>) -> &[u8] {
        &self.0.as_bytes()[range]
    }

    fn decode_str(text: &str) -> Cow<'_, [u8]> {
        Cow::Borrowed(text.as_bytes())
    }

    fn encode_bytes(bytes: &[u8]) -> Cow<'_, str> {
        String::from_utf8_lossy(bytes)
    }

    fn get_char_column(&self, column: usize, _offset: usize) -> usize {
        column
    }
}

/// A node, by its number in its tree.
#[derive(Clone)]
pub(crate) struct Place<'r> {
    tree: &'r Tree,
    at: u32,
}

impl<'r> Place<'r> {
    fn node(&self) -> &'r Node {
        &self.tree.nodes[self.at as usize]
    }

    fn other(&self, at: u32) -> Self {
        Self {
            tree: self.tree,
            at,
        }
    }

    fn numbers(&self) -> &'r [u32] {
        &self.tree.children[self.node().children.clone()]
    }

    /// The numbers of its parent's children, and where it is among them.
    fn siblings(&self) -> Option<(&'r [u32], usize)> {
        let siblings = self.parent()?.numbers();
        // They are in the order of the text, as numbers are.
        Some((siblings, siblings.binary_search(&self.at).ok()?))
    }

    /// Its place in what [`describe`] says of the same text.
    pub(crate) fn number(&self) -> u32 {
        self.at
    }

    pub(crate) fn has_error(&self) -> bool {
        let wrong = |node: &Node| node.kind & MISSING != 0 || node.kind as u16 == ERROR;
        let after = &self.tree.nodes[self.at as usize + 1..];
        // Every node inside comes after its parent, so not before this one.
        let mut inside = after.iter().take_while(|node| node.parent >= self.at);
        wrong(self.node()) || inside.any(wrong)
    }
}

impl<'r> SgNode<'r> for Place<'r> {
    fn parent(&self) -> Option<Self> {
        let parent = self.node().parent;
        (parent != NONE).then(|| self.other(parent))
    }

    /// The nearest first.
    fn ancestors(&self, _root: Self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.parent(), Self::parent)
    }

    fn children(&self) -> impl ExactSizeIterator<Item = Self> {
        self.numbers().iter().map(|at| self.other(*at))
    }

    fn child(&self, nth: usize) -> Option<Self> {
        self.numbers().get(nth).map(|at| self.other(*at))
    }

    /// Without what a parser put in without a text, as `nextSibling` is in
    /// tree-sitter.
    fn next(&self) -> Option<Self> {
        let (siblings, at) = self.siblings()?;
        let end = self.node().range.end;
        let mut after = siblings[at + 1..].iter().map(|at| self.other(*at));
        after.find(|sibling| sibling.node().range.end > end)
    }

    fn prev(&self) -> Option<Self> {
        let (siblings, at) = self.siblings()?;
        Some(self.other(siblings[at.checked_sub(1)?]))
    }

    fn is_named(&self) -> bool {
        self.node().kind & NAMED != 0
    }

    fn is_named_leaf(&self) -> bool {
        !self.children().any(|child| child.is_named())
    }

    fn is_leaf(&self) -> bool {
        self.numbers().is_empty()
    }

    fn kind(&self) -> Cow<'_, str> {
        // The parser gives errors no name.
        let known = self.tree.names.kinds.get(usize::from(self.kind_id()));
        Cow::Borrowed(known.map_or("ERROR", String::as_str))
    }

    fn kind_id(&self) -> u16 {
        self.node().kind as u16
    }

    fn node_id(&self) -> usize {
        self.node().id as usize
    }

    fn range(&self) -> Range<usize> {
        self.node().range.clone()
    }

    fn start_pos(&self) -> Position {
        let (line, column) = self.node().start;
        Position::new(line as usize, column as usize, self.node().range.start)
    }

    fn end_pos(&self) -> Position {
        let (line, column) = self.node().end;
        Position::new(line as usize, column as usize, self.node().range.end)
    }

    fn is_missing(&self) -> bool {
        self.node().kind & MISSING != 0
    }

    fn is_error(&self) -> bool {
        self.kind_id() == ERROR
    }

    fn field(&self, name: &str) -> Option<Self> {
        self.child_by_field_id(field(name)?)
    }

    fn field_children(&self, field: Option<u16>) -> impl Iterator<Item = Self> {
        let field = field.map(u32::from);
        self.children()
            .filter(move |child| Some(child.node().field) == field)
    }

    fn child_by_field_id(&self, field: u16) -> Option<Self> {
        self.field_children(Some(field)).next()
    }
}

/// The nodes of a text, for the program: the body has the numbers that the
/// page gave, with bytes for code units, and `kinds` and `fields` are the
/// names of those, by number.
pub(crate) fn describe(text: &[u8]) -> Vec<u8> {
    let text = match std::str::from_utf8(text) {
        Ok(text) => text,
        Err(why) => return failure(why),
    };
    let mut words = match parse(text) {
        Ok(words) => words,
        Err(why) => return failure(why),
    };
    let nodes = Tree::new(text, &words).nodes;
    let (all, _) = words.as_chunks_mut::<{ FIELDS * 4 }>();
    for (node, words) in nodes.iter().zip(all) {
        words[16..20].copy_from_slice(&(node.range.start as u32).to_le_bytes());
        words[20..24].copy_from_slice(&(node.range.end as u32).to_le_bytes());
    }
    let names = names();
    message(
        &json!({ "kinds": names.kinds, "fields": names.fields }),
        &words,
    )
}
