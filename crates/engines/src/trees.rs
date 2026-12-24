//! ast-grep's trees and nodes for a JavaScript engine that is not this
//! library's (`blood/node_addon`): Node.js holds the nodes, and frees them.
//!
//! A node is a pointer to a [`Held`], which keeps its tree. Texts are given as
//! where they are, for as long as the node is held.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::null_mut;
use std::sync::{Arc, OnceLock};

use ast_grep_core::tree_sitter::{LanguageExt, StrDoc};
use ast_grep_core::{AstGrep, Node, NodeMatch};

use crate::bytes;
use crate::language::Lang;
use crate::matcher::Matcher;

type Doc = StrDoc<Lang>;

struct Parsed {
    grep: AstGrep<Doc>,
    language: String,
    /// What the caller calls the tree.
    names: String,
    /// What the caller found out about it, once.
    noted: OnceLock<String>,
}

pub struct Held {
    // Before the tree it borrows from, so that it is dropped first.
    found: NodeMatch<'static, Doc>,
    tree: Arc<Parsed>,
}

impl Held {
    /// `found` is a node of `tree`.
    fn pointer<'t>(tree: &Arc<Parsed>, found: impl Into<NodeMatch<'t, Doc>>) -> *mut Self {
        let found: NodeMatch<'t, Doc> = found.into();
        // SAFETY: the node borrows from the tree, which is kept with it, and
        // which does not move or change.
        let found =
            unsafe { std::mem::transmute::<NodeMatch<'t, Doc>, NodeMatch<'static, Doc>>(found) };
        Box::into_raw(Box::new(Self {
            found,
            tree: Arc::clone(tree),
        }))
    }

    fn optional<'t>(&self, found: Option<impl Into<NodeMatch<'t, Doc>>>) -> *mut Self {
        found.map_or(null_mut(), |found| Self::pointer(&self.tree, found))
    }
}

/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
unsafe fn text(data: *const u8, len: usize) -> String {
    String::from_utf8_lossy(bytes(data, len)).into_owned()
}

/// The root node of a text; nothing when ast-grep does not know the language.
///
/// # Safety
/// Each pointer has the bytes that the length after it says.
#[no_mangle]
pub unsafe extern "C" fn codemod_tree(
    language: *const u8,
    language_len: usize,
    source: *const u8,
    source_len: usize,
    names: *const u8,
    names_len: usize,
) -> *mut Held {
    let Ok(parser) = text(language, language_len).parse::<Lang>() else {
        return null_mut();
    };
    let source = text(source, source_len);
    let names = text(names, names_len);
    let made = catch_unwind(AssertUnwindSafe(|| {
        let tree = Arc::new(Parsed {
            grep: AstGrep::new(source, parser),
            language: parser.to_string(),
            names,
            noted: OnceLock::new(),
        });
        Held::pointer(&tree, tree.grep.root())
    }));
    made.unwrap_or(null_mut())
}

/// The number of a kind of named node; 65536 when ast-grep does not know the
/// language.
///
/// # Safety
/// Each pointer has the bytes that the length after it says.
#[no_mangle]
pub unsafe extern "C" fn codemod_tree_kind(
    language: *const u8,
    language_len: usize,
    kind: *const u8,
    kind_len: usize,
) -> u64 {
    match text(language, language_len).parse::<Lang>() {
        Ok(language) => language
            .get_ts_language()
            .id_for_node_kind(&text(kind, kind_len), true)
            .into(),
        Err(_) => 1 << 16,
    }
}

/// # Safety
/// `node` came from this library, and is used no more.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_free(node: *mut Held) {
    drop(Box::from_raw(node));
}

/// Where a node is and what it is like: its first byte and the one after its
/// last, the line and column of each, its number, and as bits whether it is a
/// leaf (1), named (2), a named leaf (4), the root (8) and has an error (16).
///
/// # Safety
/// `node` came from this library, and `out` has room for 8 numbers.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_look(node: *const Held, out: *mut u64) {
    let node = &(*node).found;
    let (range, start, end) = (node.range(), node.start_pos(), node.end_pos());
    let bits = [
        node.is_leaf(),
        node.is_named(),
        node.is_named_leaf(),
        node.parent().is_none(),
        node.get_inner_node().has_error(),
    ];
    let bits = (0..).zip(bits).map(|(at, set)| u64::from(set) << at).sum();
    let all = [
        range.start as u64,
        range.end as u64,
        start.line() as u64,
        start.column(node) as u64,
        end.line() as u64,
        end.column(node) as u64,
        node.node_id() as u64,
        bits,
    ];
    std::ptr::copy_nonoverlapping(all.as_ptr(), out, all.len());
}

/// A text of a node: its own (0), its kind (1), the whole source (2), the
/// language (3), what the caller calls the tree (4), or noted about it (5). No
/// pointer when nothing was noted.
///
/// # Safety
/// `node` came from this library, and `len` can be written.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_text(
    node: *const Held,
    what: u32,
    len: *mut u64,
) -> *const u8 {
    let held = &*node;
    let source = held.tree.grep.source();
    let found = match what {
        0 => source.get(held.found.range()).unwrap_or_default(),
        1 => match held.found.kind() {
            std::borrow::Cow::Borrowed(kind) => kind,
            // Tree-sitter's names are never made up.
            std::borrow::Cow::Owned(_) => "",
        },
        2 => source,
        3 => &held.tree.language,
        4 => &held.tree.names,
        _ => match held.tree.noted.get() {
            Some(noted) => noted,
            None => return std::ptr::null(),
        },
    };
    *len = found.len() as u64;
    found.as_ptr()
}

/// Note something about the tree of a node. Only the first note is kept.
///
/// # Safety
/// `node` came from this library, and `data` points to `data_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn codemod_tree_note(node: *const Held, data: *const u8, data_len: usize) {
    let held = &*node;
    held.tree
        .noted
        .get_or_init(|| String::from_utf8_lossy(bytes(data, data_len)).into_owned());
}

/// What the rule's `transform` made of a variable; no pointer without it.
///
/// # Safety
/// `node` came from this library, `name` points to `name_len` bytes, and `len`
/// can be written.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_transformed(
    node: *const Held,
    name: *const u8,
    name_len: usize,
    len: *mut u64,
) -> *const u8 {
    let held = &*node;
    match held.found.get_env().get_transformed(&text(name, name_len)) {
        Some(text) => {
            *len = text.len() as u64;
            text.as_ptr()
        }
        None => std::ptr::null(),
    }
}

/// The node next to this one: its root (0), its parent (1), the child `nth`
/// (2), the one after it (3) or before it (4), the child in the field `name`
/// (5), or what the variable `name` matched (6).
///
/// # Safety
/// `node` came from this library, and `name` points to `name_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_go(
    node: *const Held,
    step: u32,
    nth: u64,
    name: *const u8,
    name_len: usize,
) -> *mut Held {
    let held = &*node;
    let found = &held.found;
    match step {
        0 => Held::pointer(&held.tree, held.tree.grep.root()),
        1 => held.optional(found.parent()),
        2 => held.optional(found.child(nth as usize)),
        3 => held.optional(found.next()),
        4 => held.optional(found.prev()),
        5 => held.optional(found.field(&text(name, name_len))),
        _ => held.optional(found.get_env().get_match(&text(name, name_len)).cloned()),
    }
}

/// Several nodes, given one by one.
pub struct Nodes(std::vec::IntoIter<*mut Held>);

impl Drop for Nodes {
    fn drop(&mut self) {
        for node in self.0.by_ref() {
            // SAFETY: nobody was given it.
            unsafe { drop(Box::from_raw(node)) };
        }
    }
}

fn nodes<'t>(
    tree: &Arc<Parsed>,
    found: impl Iterator<Item = impl Into<NodeMatch<'t, Doc>>>,
) -> *mut Nodes {
    let all: Vec<_> = found.map(|node| Held::pointer(tree, node)).collect();
    Box::into_raw(Box::new(Nodes(all.into_iter())))
}

/// The nodes around this one: its children (0), its ancestors (1), all after
/// it (2) or before it (3), the children in the field `name` (4), or what the
/// variable `name` matched (5).
///
/// # Safety
/// `node` came from this library, and `name` points to `name_len` bytes.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_list(
    node: *const Held,
    which: u32,
    name: *const u8,
    name_len: usize,
) -> *mut Nodes {
    let held = &*node;
    let (found, tree) = (&held.found, &held.tree);
    let name = text(name, name_len);
    match which {
        0 => nodes(tree, found.children()),
        1 => nodes(tree, found.ancestors()),
        2 => nodes(tree, found.next_all()),
        3 => nodes(tree, found.prev_all()),
        4 => nodes(tree, found.field_children(&name)),
        _ => nodes(
            tree,
            found.get_env().get_multiple_matches(&name).into_iter(),
        ),
    }
}

/// How many of them are left.
///
/// # Safety
/// `nodes` came from this library.
#[no_mangle]
pub unsafe extern "C" fn codemod_nodes_left(nodes: *const Nodes) -> u64 {
    (*nodes).0.len() as u64
}

/// The next of them, or nothing.
///
/// # Safety
/// `nodes` came from this library.
#[no_mangle]
pub unsafe extern "C" fn codemod_nodes_next(nodes: *mut Nodes) -> *mut Held {
    (*nodes).0.next().unwrap_or(null_mut())
}

/// # Safety
/// `nodes` came from this library, and is used no more.
#[no_mangle]
pub unsafe extern "C" fn codemod_nodes_free(nodes: *mut Nodes) {
    drop(Box::from_raw(nodes));
}

/// What to look for in the tree of a node, given as JSON: a pattern, the
/// number of a kind, or a rule.
///
/// # Safety
/// `node` came from this library, and `data` points to `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn codemod_matcher(
    node: *const Held,
    data: *const u8,
    len: usize,
) -> *mut Result<Matcher, String> {
    let held = &*node;
    let language = *held.tree.grep.lang();
    let given = bytes(data, len);
    // ast-grep panics on a pattern that is no code.
    let made = catch_unwind(AssertUnwindSafe(|| {
        let given = serde_json::from_slice(given).unwrap_or_default();
        Matcher::from_json(given, language)
    }));
    let made = made.unwrap_or_else(|panic| Err(crate::panicked(&*panic)));
    Box::into_raw(Box::new(made))
}

/// Why it cannot be looked for; no pointer when it can.
///
/// # Safety
/// `matcher` came from this library, and `len` can be written.
#[no_mangle]
pub unsafe extern "C" fn codemod_matcher_error(
    matcher: *const Result<Matcher, String>,
    len: *mut u64,
) -> *const u8 {
    match &*matcher {
        Ok(_) => std::ptr::null(),
        Err(why) => {
            *len = why.len() as u64;
            why.as_ptr()
        }
    }
}

/// # Safety
/// `matcher` came from this library, and is used no more.
#[no_mangle]
pub unsafe extern "C" fn codemod_matcher_free(matcher: *mut Result<Matcher, String>) {
    drop(Box::from_raw(matcher));
}

/// Whether the node matches (0), is inside of a node that does (1), has one
/// (2), or is before (3) or after (4) one.
///
/// # Safety
/// Both came from this library.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_is(
    node: *const Held,
    matcher: *const Result<Matcher, String>,
    how: u32,
) -> u32 {
    let (Ok(matcher), node) = (&*matcher, &(*node).found) else {
        return 0;
    };
    let answer = match how {
        0 => node.matches(matcher),
        1 => node.inside(matcher),
        2 => node.has(matcher),
        3 => node.precedes(matcher),
        _ => node.follows(matcher),
    };
    answer.into()
}

/// The first node in this one that matches.
///
/// # Safety
/// Both came from this library.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_find(
    node: *const Held,
    matcher: *const Result<Matcher, String>,
) -> *mut Held {
    let held = &*node;
    match &*matcher {
        Ok(matcher) => held.optional(held.found.find(matcher)),
        Err(_) => null_mut(),
    }
}

/// All nodes in this one that match.
///
/// # Safety
/// Both came from this library.
#[no_mangle]
pub unsafe extern "C" fn codemod_node_find_all(
    node: *const Held,
    matcher: *const Result<Matcher, String>,
) -> *mut Nodes {
    let held = &*node;
    match &*matcher {
        Ok(matcher) => nodes(&held.tree, held.found.find_all(matcher)),
        Err(_) => nodes(&held.tree, std::iter::empty::<Node<Doc>>()),
    }
}
