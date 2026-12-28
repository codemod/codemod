//! A syntax tree of rust-analyzer in the form that `facts` describes;
//! `blood/engines/ra_tree.blood` reads it back.

use ra_ap_syntax::{SyntaxElement, SyntaxKind, WalkEvent};
use rustc_hash::FxHashMap;

use crate::facts::Encoder;

pub struct Tree {
    text: String,
    /// Where the text begins in its file.
    start: u32,
    /// The kinds that there are, by their number in `elements`.
    kinds: Vec<String>,
    /// Nodes and tokens but for white space, each before what is in it: kind,
    /// start, end, the number after the last one in it, and what it means.
    elements: Vec<[u32; 5]>,
}

impl Tree {
    /// `meaning` is a word about an element that whoever reads the tree
    /// understands.
    pub fn new(root: &SyntaxElement, mut meaning: impl FnMut(&SyntaxElement) -> u32) -> Self {
        let mut tree = Tree {
            text: root.to_string(),
            start: root.text_range().start().into(),
            kinds: Vec::new(),
            elements: Vec::new(),
        };
        let mut numbers = FxHashMap::default();
        let mut open = Vec::new();
        for event in walk(root) {
            match event {
                WalkEvent::Enter(element) if element.kind() == SyntaxKind::WHITESPACE => {}
                WalkEvent::Enter(element) => {
                    let kind = *numbers.entry(element.kind()).or_insert_with(|| {
                        tree.kinds.push(kind_name(element.kind()));
                        tree.kinds.len() as u32 - 1
                    });
                    let range = element.text_range();
                    let at = tree.elements.len();
                    let after = at as u32 + 1;
                    let means = meaning(&element);
                    let (start, end) = (range.start().into(), range.end().into());
                    tree.elements.push([kind, start, end, after, means]);
                    if element.as_node().is_some() {
                        open.push(at);
                    }
                }
                WalkEvent::Leave(element) => {
                    if element.as_node().is_some() {
                        let after = tree.elements.len() as u32;
                        tree.elements[open.pop().expect("it was entered")][3] = after;
                    }
                }
            }
        }
        tree
    }

    pub fn encode<'a>(&'a self, out: &mut Encoder<'a>) {
        out.text(&self.text);
        out.word(self.start);
        out.count(self.kinds.len());
        for kind in &self.kinds {
            out.text(kind);
        }
        out.count(self.elements.len());
        for word in self.elements.iter().flatten() {
            out.word(*word);
        }
    }
}

fn walk(root: &SyntaxElement) -> Box<dyn Iterator<Item = WalkEvent<SyntaxElement>>> {
    match root {
        SyntaxElement::Node(node) => Box::new(node.preorder_with_tokens()),
        token => Box::new(std::iter::once(WalkEvent::Enter(token.clone()))),
    }
}

/// rust-analyzer's name for a kind: `PATH_EXPR`.
pub fn kind_name(kind: SyntaxKind) -> String {
    format!("{kind:?}")
}
