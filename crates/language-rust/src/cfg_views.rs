//! Source-only views for call resolution. Cargo's graph is useful for names,
//! but one build configuration is not enough to audit the checkout.

use ra_ap_syntax::{
    ast::{self, HasName},
    AstNode, Edition, SourceFile, TextRange,
};
use std::collections::BTreeMap;

pub(crate) struct ConditionalFile {
    text: String,
    gates: Vec<TextRange>,
    /// Same-name siblings (such as two feature-selected type aliases) have to
    /// be presented separately: a single HIR scope can only resolve one.
    conflicts: Vec<Vec<TextRange>>,
}

impl ConditionalFile {
    pub fn parse(text: &str) -> Option<Self> {
        if !text.contains("cfg") {
            return None;
        }
        let source = SourceFile::parse(text, Edition::CURRENT).tree();
        let gates: Vec<_> = source
            .syntax()
            .descendants()
            .filter_map(ast::Attr::cast)
            .filter(|attr| attr.simple_name().is_some_and(|name| name == "cfg"))
            .map(|attr| attr.syntax().text_range())
            .collect();
        if gates.is_empty() {
            return None;
        }

        let mut siblings = BTreeMap::new();
        for node in source.syntax().descendants() {
            let Some(item) = ast::Item::cast(node.clone()) else {
                continue;
            };
            let name = match item {
                ast::Item::Const(item) => item.name(),
                ast::Item::Enum(item) => item.name(),
                ast::Item::Fn(item) => item.name(),
                ast::Item::Module(item) => item.name(),
                ast::Item::Static(item) => item.name(),
                ast::Item::Struct(item) => item.name(),
                ast::Item::Trait(item) => item.name(),
                ast::Item::TypeAlias(item) => item.name(),
                ast::Item::Union(item) => item.name(),
                _ => None,
            };
            let Some((name, parent)) = name.zip(node.parent()) else {
                continue;
            };
            let conditional = node
                .children()
                .filter_map(ast::Attr::cast)
                .any(|attr| attr.simple_name().is_some_and(|name| name == "cfg"));
            siblings
                .entry((
                    parent.text_range().start(),
                    parent.text_range().end(),
                    node.kind(),
                    name.text().to_string(),
                ))
                .or_insert_with(Vec::new)
                .push((node.text_range(), conditional));
        }
        let conflicts = siblings
            .into_values()
            .filter(|items| items.len() > 1 && items.iter().any(|(_, conditional)| *conditional))
            .map(|items| items.into_iter().map(|(range, _)| range).collect())
            .collect();
        Some(Self {
            text: text.to_owned(),
            gates,
            conflicts,
        })
    }

    pub fn view_count(&self) -> usize {
        self.conflicts.iter().map(Vec::len).max().unwrap_or(1)
    }

    pub fn differs(&self, previous: usize, next: usize) -> bool {
        self.conflicts
            .iter()
            .any(|ranges| previous % ranges.len() != next % ranges.len())
    }

    pub fn view(&self, variant: usize) -> String {
        let mut bytes = self.text.as_bytes().to_vec();
        let disabled = self.conflicts.iter().flat_map(|ranges| {
            let active = variant % ranges.len();
            ranges
                .iter()
                .enumerate()
                .filter_map(move |(index, range)| (index != active).then_some(range))
        });
        for range in self.gates.iter().chain(disabled) {
            // Preserve line breaks and byte offsets, even in non-ASCII attrs.
            for byte in &mut bytes[usize::from(range.start())..usize::from(range.end())] {
                if *byte != b'\r' && *byte != b'\n' {
                    *byte = b' ';
                }
            }
        }
        String::from_utf8(bytes).expect("whole syntax ranges were replaced with ASCII")
    }
}
