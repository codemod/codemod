//! Questions about the syntax of one text.

use std::collections::HashMap;

use crate::language::Lang;
use ast_grep_core::tree_sitter::LanguageExt;
use serde::Deserialize;
use serde_json::{json, Value};
use tree_sitter::{Language, Node, Parser};

use crate::{failure, message, read};

/// The body of the message is the text.
#[derive(Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
enum Request {
    /// The nodes of these kinds that have an `identifier` right below them.
    Declarations {
        language: String,
        kinds: Vec<String>,
    },
    /// The whole tree.
    Tree { language: String },
    /// The syntax errors of a text; `null` without a parser for the language.
    Faults { language: String },
    /// The kind of each node, unnamed ones too: a line for each, below its
    /// parent and one space further in.
    Kinds { language: String },
}

pub(crate) fn run(input: &[u8]) -> Vec<u8> {
    let answered = read(input).and_then(|(request, body)| {
        let text = |bytes| std::str::from_utf8(bytes).map_err(|e| e.to_string());
        match request {
            Request::Declarations { language, kinds } => {
                declarations(&language, &kinds, text(body)?)
            }
            Request::Tree { language } => tree(&language, text(body)?),
            Request::Faults { language } => Ok(faults(&language, text(body)?)),
            Request::Kinds { language } => Ok(json!(kinds(language.parse()?, text(body)?))),
        }
    });
    match answered {
        Ok(value) => message(&json!({ "value": value }), &[]),
        Err(why) => failure(why),
    }
}

fn grammar(name: &str) -> Option<Language> {
    Some(match name.to_ascii_lowercase().as_str() {
        "c" => tree_sitter_c::LANGUAGE.into(),
        "cpp" => tree_sitter_cpp::LANGUAGE.into(),
        "go" => tree_sitter_go::LANGUAGE.into(),
        "java" => tree_sitter_java::LANGUAGE.into(),
        "javascript" => tree_sitter_javascript::LANGUAGE.into(),
        "json" => tree_sitter_json::LANGUAGE.into(),
        "python" => tree_sitter_python::LANGUAGE.into(),
        "rust" => tree_sitter_rust::LANGUAGE.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        _ => return None,
    })
}

/// `[kind, first line, last line, start, end, name]` of each, in the order of
/// the text. Lines count from 1.
fn declarations(language: &str, kinds: &[String], text: &str) -> Result<Value, String> {
    let grammar = grammar(language).ok_or_else(|| format!("there is no grammar of {language}"))?;
    let mut parser = Parser::new();
    parser.set_language(&grammar).map_err(|e| e.to_string())?;
    let tree = parser
        .parse(text, None)
        .ok_or("the text cannot be parsed")?;
    let mut found = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if kinds.iter().any(|kind| kind == node.kind()) {
            if let Some(name) = name_of(node) {
                found.push(json!([
                    node.kind(),
                    node.start_position().row + 1,
                    node.end_position().row + 1,
                    node.start_byte(),
                    node.end_byte(),
                    &text[name.byte_range()],
                ]));
            }
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok(Value::Array(found));
            }
        }
    }
}

/// The kinds that occur in the tree of `text`, and five numbers for each node,
/// parents before their children: the kind's place in `kinds`, 1 when it is
/// named, the first byte, the byte after the last, and how many children it
/// has, unnamed ones counted.
fn tree(language: &str, text: &str) -> Result<Value, String> {
    let mut parser = Parser::new();
    let ready = grammar(language).is_some_and(|grammar| parser.set_language(&grammar).is_ok());
    if !ready {
        return Err("parser".into());
    }
    let tree = parser.parse(text, None).ok_or("parse")?;
    let mut kinds: Vec<&'static str> = Vec::new();
    let mut places: HashMap<&str, usize> = HashMap::new();
    let mut nodes: Vec<usize> = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        let kind = *places.entry(node.kind()).or_insert_with(|| {
            kinds.push(node.kind());
            kinds.len() - 1
        });
        nodes.extend([
            kind,
            usize::from(node.is_named()),
            node.start_byte(),
            node.end_byte(),
            node.child_count(),
        ]);
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok(json!({ "kinds": kinds, "nodes": nodes }));
            }
        }
    }
}

/// `[start, end]` of what makes no sense, and `[start, kind]` of what is
/// missing, in the order of the text. What is inside of an error is noise.
fn faults(language: &str, text: &str) -> Value {
    let Ok(language) = language.parse::<Lang>() else {
        return Value::Null;
    };
    let root = language.ast_grep(text);
    let mut faults = Vec::new();
    let top = root.root();
    let top = top.get_inner_node();
    if !top.has_error() {
        return json!(faults);
    }
    let mut cursor = top.walk();
    loop {
        let node = cursor.node();
        if node.is_missing() {
            faults.push(json!([node.start_byte(), node.kind()]));
        } else if node.is_error() {
            faults.push(json!([node.start_byte(), node.end_byte()]));
        }
        if node.is_error() || node.is_missing() || !cursor.goto_first_child() {
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    return json!(faults);
                }
            }
        }
    }
}

fn name_of(node: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = node.walk();
    let named = node
        .children(&mut cursor)
        .find(|child| child.kind() == "identifier");
    named
}

fn kinds(language: Lang, text: &str) -> String {
    let parsed = language.ast_grep(text);
    let mut out = String::new();
    // Not recursive: a tree can be as deep as its text is long.
    let mut open = vec![(parsed.root(), 0)];
    while let Some((node, depth)) = open.pop() {
        out.extend(std::iter::repeat_n(' ', depth));
        out.push_str(&node.kind());
        out.push('\n');
        let from = open.len();
        open.extend(node.children().map(|child| (child, depth + 1)));
        open[from..].reverse();
    }
    out
}
