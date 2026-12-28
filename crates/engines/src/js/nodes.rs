//! ast-grep's trees and nodes in JavaScript: moving around a tree, matching,
//! and reading text. What codemods do with them beyond that is the program's.

use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::sync::{Arc, OnceLock, Weak};

use ast_grep_core::{AstGrep, Node, NodeMatch};
use rquickjs::class::Trace;
use rquickjs::{Ctx, Exception, IntoJs, JsLifetime, Object, Result, Value};
use rustc_hash::FxHashMap;

use super::matcher::matcher;
pub(super) use crate::language::Doc;
use crate::language::{source, Lang};
use crate::matcher::Matcher;

/// A parsed text, with the file it is of.
pub(crate) struct Tree {
    grep: AstGrep<Doc>,
    /// The file, or nothing for a text by itself.
    path: Option<String>,
    /// The file as messages name it, from the target.
    relative: Option<String>,
    canonical: OnceLock<String>,
    text_id: OnceLock<u64>,
    number: Cell<Option<u32>>,
}

// SAFETY: an isolate and its trees stay on the thread that made them; `Arc`
// is only what `Weak` and rquickjs's classes want.
unsafe impl Send for Tree {}
unsafe impl Sync for Tree {}

impl Tree {
    pub(super) fn of(
        grep: AstGrep<Doc>,
        path: Option<String>,
        relative: Option<String>,
    ) -> Arc<Self> {
        Arc::new(Self {
            grep,
            path,
            relative,
            canonical: OnceLock::new(),
            text_id: OnceLock::new(),
            number: Cell::new(None),
        })
    }

    pub(crate) fn text(&self) -> &str {
        source(&self.grep)
    }

    pub(crate) fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub(crate) fn relative(&self) -> Option<&str> {
        self.relative.as_deref()
    }

    pub(crate) fn language(&self) -> Lang {
        *self.grep.lang()
    }

    /// A number that trees of the same text share, so that an edit made on one
    /// is known to be valid on another. It fits a JavaScript number.
    pub(super) fn text_id(&self) -> u64 {
        *self.text_id.get_or_init(|| {
            let mut hasher = DefaultHasher::new();
            self.text().hash(&mut hasher);
            hasher.finish() & ((1 << 53) - 1)
        })
    }

    /// The file's real path, so that two trees of one file agree; "" for a
    /// text by itself.
    fn canonical(&self) -> &str {
        self.canonical.get_or_init(|| match &self.path {
            Some(path) => std::fs::canonicalize(path)
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_else(|_| path.clone()),
            None => String::new(),
        })
    }
}

/// The trees that the program and JavaScript both name, by number. JavaScript
/// keeps a tree by holding it; the program keeps those it made until it has
/// answered the call it made them for.
#[derive(Default)]
pub(crate) struct Roots {
    known: RefCell<FxHashMap<u32, Weak<Tree>>>,
    held: RefCell<Vec<Arc<Tree>>>,
    /// Those the program answers with again and again.
    kept: RefCell<Vec<Arc<Tree>>>,
    next: Cell<u32>,
}

impl Roots {
    pub(super) fn number_of(&self, tree: &Arc<Tree>) -> u32 {
        if let Some(number) = tree.number.get() {
            return number;
        }
        let number = self.next.get();
        self.next.set(number + 1);
        tree.number.set(Some(number));
        let mut known = self.known.borrow_mut();
        // Forget what is gone now and then, not on every tree.
        if known.len() >= 64 && known.len().is_power_of_two() {
            known.retain(|_, tree| tree.strong_count() > 0);
        }
        known.insert(number, Arc::downgrade(tree));
        number
    }

    pub(crate) fn get(&self, number: u32) -> Option<Arc<Tree>> {
        self.known.borrow().get(&number)?.upgrade()
    }

    /// Keep a tree of the program's until [`Self::release`].
    pub(crate) fn hold(&self, tree: Arc<Tree>) -> u32 {
        let number = self.number_of(&tree);
        self.held.borrow_mut().push(tree);
        number
    }

    /// Keep a tree until [`Self::let_go`].
    pub(crate) fn keep(&self, number: u32) {
        if let Some(tree) = self.get(number) {
            self.kept.borrow_mut().push(tree);
        }
    }

    /// Hold those that were kept only until the next answer.
    pub(crate) fn let_go(&self) {
        let mut kept = self.kept.borrow_mut();
        self.held.borrow_mut().append(&mut kept);
    }

    pub(crate) fn release(&self) {
        self.held.borrow_mut().clear();
    }
}

#[derive(Trace, JsLifetime, Clone)]
#[rquickjs::class(rename = "SgRootRjs")]
pub(super) struct SgRoot {
    #[qjs(skip_trace)]
    tree: Arc<Tree>,
}

impl SgRoot {
    pub(super) fn new(tree: Arc<Tree>) -> Self {
        Self { tree }
    }

    pub(super) fn tree(&self) -> &Arc<Tree> {
        &self.tree
    }
}

#[rquickjs::methods(rename_all = "camelCase")]
impl SgRoot {
    #[qjs(constructor)]
    pub(super) fn construct(ctx: Ctx<'_>) -> Result<Self> {
        Err(Exception::throw_type(
            &ctx,
            "'SgRoot' is not constructible. Use 'parse(lang, src)'.",
        ))
    }

    fn root(&self) -> SgNode {
        SgNode::new(&self.tree, self.tree.grep.root())
    }

    fn filename(&self) -> String {
        self.tree.path.clone().unwrap_or_default()
    }

    fn relative_filename(&self) -> String {
        let path = self.tree.relative.as_ref().or(self.tree.path.as_ref());
        path.cloned().unwrap_or_default()
    }

    fn source(&self) -> String {
        self.tree.text().to_string()
    }

    #[qjs(rename = "_jssgHasSyntaxErrors")]
    fn has_syntax_errors(&self) -> bool {
        self.tree.grep.root().get_inner_node().has_error()
    }

    /// The node a `node.key()` names, in this tree: null when the key names
    /// another file, or no node here has that range and kind.
    fn node_by_key<'js>(&self, ctx: Ctx<'js>, key: String) -> Result<Value<'js>> {
        let Some((file, start, end, kind)) = read_key(&key) else {
            return Err(Exception::throw_type(
                &ctx,
                &format!("nodeByKey(key): `{key}` is not a node.key() (file:start-end:kind)"),
            ));
        };
        let node = (file == self.tree.canonical())
            .then(|| SgNode::exactly(&self.tree, start, end, kind))
            .flatten();
        or_null(&ctx, node)
    }
}

/// `file:start-end:kind`; a file may have colons of its own.
fn read_key(key: &str) -> Option<(&str, usize, usize, &str)> {
    let (rest, kind) = key.rsplit_once(':')?;
    let (file, range) = rest.rsplit_once(':')?;
    let (start, end) = range.split_once('-')?;
    Some((file, start.parse().ok()?, end.parse().ok()?, kind))
}

fn or_null<'js>(ctx: &Ctx<'js>, value: Option<impl IntoJs<'js>>) -> Result<Value<'js>> {
    match value {
        Some(value) => value.into_js(ctx),
        None => Ok(Value::new_null(ctx.clone())),
    }
}

#[derive(Trace, JsLifetime, Clone)]
#[rquickjs::class(rename = "SgNodeRjs")]
pub(super) struct SgNode {
    // Before the tree it borrows from, so that it is dropped first.
    #[qjs(skip_trace)]
    found: NodeMatch<'static, Doc>,
    #[qjs(skip_trace)]
    tree: Arc<Tree>,
}

impl SgNode {
    /// `found` is a node of `tree`.
    fn new<'t>(tree: &Arc<Tree>, found: impl Into<NodeMatch<'t, Doc>>) -> Self {
        let found: NodeMatch<'t, Doc> = found.into();
        // SAFETY: the node borrows from the tree, which `self` keeps, and
        // which does not move or change.
        let found =
            unsafe { std::mem::transmute::<NodeMatch<'t, Doc>, NodeMatch<'static, Doc>>(found) };
        Self {
            found,
            tree: Arc::clone(tree),
        }
    }

    /// The node, for no longer than `self` keeps its tree.
    fn node(&self) -> &NodeMatch<'_, Doc> {
        // SAFETY: a shorter lifetime than the one it is stored with.
        unsafe { std::mem::transmute::<&NodeMatch<'static, Doc>, &NodeMatch<'_, Doc>>(&self.found) }
    }

    fn all<'t>(tree: &Arc<Tree>, nodes: impl Iterator<Item = Node<'t, Doc>>) -> Vec<Self> {
        nodes.map(|node| Self::new(tree, node)).collect()
    }

    pub(super) fn root(&self) -> &Arc<Tree> {
        &self.tree
    }

    /// The tightest node that covers a range.
    pub(super) fn covering(tree: &Arc<Tree>, start: usize, end: usize) -> Option<Self> {
        let covers = |node: &Node<Doc>| node.range().start <= start && node.range().end >= end;
        let mut current = tree.grep.root();
        loop {
            let inner = current.children().find(|child| covers(child));
            match inner {
                Some(child) if child.range() == (start..end) => {
                    return Some(Self::new(tree, child))
                }
                Some(child) => current = child,
                None => return covers(&current).then(|| Self::new(tree, current.clone())),
            }
        }
    }

    /// The deepest node that covers a range: of `f()` and its expression
    /// statement, which have the same range, `f()`.
    pub(super) fn innermost(tree: &Arc<Tree>, start: usize, end: usize) -> Option<Self> {
        let covers = |node: &Node<Doc>| node.range().start <= start && node.range().end >= end;
        let found = deepest(tree, start, end);
        covers(&found).then(|| Self::new(tree, found.clone()))
    }

    /// The node with this range and kind: the innermost node with the range,
    /// then outward through nodes with the same range to the kind.
    pub(super) fn exactly(tree: &Arc<Tree>, start: usize, end: usize, kind: &str) -> Option<Self> {
        let mut candidate = Some(deepest(tree, start, end));
        while let Some(node) = candidate.filter(|node| node.range() == (start..end)) {
            if node.kind() == kind {
                return Some(Self::new(tree, node));
            }
            candidate = node.parent();
        }
        None
    }

    fn matcher<'js>(&self, ctx: &Ctx<'js>, value: Value<'js>) -> Result<Matcher> {
        matcher(ctx, value, self.tree.language())
    }

    pub(super) fn range(&self) -> Range<usize> {
        self.node().range()
    }

    pub(super) fn kind(&self) -> std::borrow::Cow<'_, str> {
        self.node().kind()
    }

    fn identity(&self) -> String {
        let range = self.node().range();
        let (file, kind) = (self.tree.canonical(), self.node().kind());
        format!("{file}:{}-{}:{kind}", range.start, range.end)
    }
}

/// The last node on the way down to a range; the root when it covers none.
fn deepest(tree: &Tree, start: usize, end: usize) -> Node<'_, Doc> {
    let mut current = tree.grep.root();
    loop {
        let inner = current
            .children()
            .find(|child| child.range().start <= start && child.range().end >= end);
        match inner {
            Some(child) => current = child,
            None => return current,
        }
    }
}

#[rquickjs::methods(rename_all = "camelCase")]
impl SgNode {
    fn text(&self) -> String {
        self.node().text().into_owned()
    }

    fn is(&self, kind: String) -> bool {
        self.node().kind() == kind
    }

    #[qjs(rename = "kind")]
    fn kind_js(&self) -> String {
        self.node().kind().into_owned()
    }

    #[qjs(rename = "range")]
    fn range_js<'js>(&self, ctx: Ctx<'js>) -> Result<Object<'js>> {
        let position = |at: ast_grep_core::Position, index: usize| {
            let position = Object::new(ctx.clone())?;
            position.set("line", at.line())?;
            position.set("column", at.column(self.node()))?;
            position.set("index", index)?;
            Ok::<_, rquickjs::Error>(position)
        };
        let bytes = self.node().range();
        let range = Object::new(ctx.clone())?;
        range.set("start", position(self.node().start_pos(), bytes.start)?)?;
        range.set("end", position(self.node().end_pos(), bytes.end)?)?;
        Ok(range)
    }

    fn id(&self) -> usize {
        self.node().node_id()
    }

    fn is_leaf(&self) -> bool {
        self.node().is_leaf()
    }

    fn is_named(&self) -> bool {
        self.node().is_named()
    }

    fn is_named_leaf(&self) -> bool {
        self.node().is_named_leaf()
    }

    fn parent<'js>(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        or_null(
            &ctx,
            self.node().parent().map(|node| Self::new(&self.tree, node)),
        )
    }

    fn child<'js>(&self, nth: usize, ctx: Ctx<'js>) -> Result<Value<'js>> {
        or_null(
            &ctx,
            self.node()
                .child(nth)
                .map(|node| Self::new(&self.tree, node)),
        )
    }

    fn children(&self) -> Vec<SgNode> {
        Self::all(&self.tree, self.node().children())
    }

    fn ancestors(&self) -> Vec<SgNode> {
        Self::all(&self.tree, self.node().ancestors())
    }

    fn next<'js>(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        or_null(
            &ctx,
            self.node().next().map(|node| Self::new(&self.tree, node)),
        )
    }

    fn next_all(&self) -> Vec<SgNode> {
        Self::all(&self.tree, self.node().next_all())
    }

    fn prev<'js>(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        or_null(
            &ctx,
            self.node().prev().map(|node| Self::new(&self.tree, node)),
        )
    }

    fn prev_all(&self) -> Vec<SgNode> {
        Self::all(&self.tree, self.node().prev_all())
    }

    fn field<'js>(&self, name: String, ctx: Ctx<'js>) -> Result<Value<'js>> {
        or_null(
            &ctx,
            self.node()
                .field(&name)
                .map(|node| Self::new(&self.tree, node)),
        )
    }

    fn field_children(&self, name: String) -> Vec<SgNode> {
        Self::all(&self.tree, self.node().field_children(&name))
    }

    fn matches<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        Ok(self.node().matches(&self.matcher(&ctx, matcher)?))
    }

    fn inside<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        Ok(self.node().inside(&self.matcher(&ctx, matcher)?))
    }

    fn has<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        Ok(self.node().has(&self.matcher(&ctx, matcher)?))
    }

    fn precedes<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        Ok(self.node().precedes(&self.matcher(&ctx, matcher)?))
    }

    fn follows<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        Ok(self.node().follows(&self.matcher(&ctx, matcher)?))
    }

    fn get_match<'js>(&self, name: String, ctx: Ctx<'js>) -> Result<Value<'js>> {
        let node = self.node().get_env().get_match(&name);
        or_null(&ctx, node.map(|node| Self::new(&self.tree, node.clone())))
    }

    fn get_multiple_matches(&self, name: String) -> Vec<SgNode> {
        let nodes = self.node().get_env().get_multiple_matches(&name);
        Self::all(&self.tree, nodes.into_iter())
    }

    fn get_transformed<'js>(&self, name: String, ctx: Ctx<'js>) -> Result<Value<'js>> {
        let text = self.node().get_env().get_transformed(&name);
        or_null(
            &ctx,
            text.map(|bytes| String::from_utf8_lossy(bytes).into_owned()),
        )
    }

    fn find<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<Value<'js>> {
        let matcher = self.matcher(&ctx, matcher)?;
        or_null(
            &ctx,
            self.node()
                .find(&matcher)
                .map(|node| Self::new(&self.tree, node)),
        )
    }

    fn find_all<'js>(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<Vec<SgNode>> {
        let matcher = self.matcher(&ctx, matcher)?;
        let nodes = self.node().find_all(&matcher);
        Ok(nodes.map(|node| Self::new(&self.tree, node)).collect())
    }

    fn debug(&self) -> String {
        let mut out = String::new();
        describe(self.node(), 0, &mut out);
        out
    }

    fn get_root(&self) -> SgRoot {
        SgRoot::new(Arc::clone(&self.tree))
    }

    /// Names this node across answers and trees: two nodes with the same key
    /// are the same syntax node, whichever queries they come from.
    fn key(&self) -> String {
        self.identity()
    }

    #[qjs(rename = "toJSON")]
    fn to_json(&self) -> String {
        self.identity()
    }

    /// Whether `other` is this node or inside it, by file and range.
    fn contains(&self, other: Value<'_>) -> bool {
        rquickjs::Class::<SgNode>::from_value(&other).is_ok_and(|other| {
            let other = other.borrow();
            let (outer, inner) = (self.node().range(), other.node().range());
            self.tree.canonical() == other.tree.canonical()
                && outer.start <= inner.start
                && inner.end <= outer.end
        })
    }

    fn equals(&self, other: Value<'_>) -> bool {
        rquickjs::Class::<SgNode>::from_value(&other)
            .is_ok_and(|other| other.borrow().identity() == self.identity())
    }
}

/// How much of a leaf's text `debug()` shows.
const SHOWN: usize = 40;

fn describe(node: &Node<Doc>, indent: usize, out: &mut String) {
    let (margin, text) = ("  ".repeat(indent), node.text());
    if !node.is_named() {
        out.push_str(&format!("{margin}[{text:?}]\n"));
    } else if node.children().next().is_some() {
        out.push_str(&format!("{margin}{}:\n", node.kind()));
        for child in node.children() {
            describe(&child, indent + 1, out);
        }
    } else {
        let shown = match text.char_indices().nth(SHOWN) {
            Some((end, _)) => format!("{}...", &text[..end]),
            None => text.into_owned(),
        };
        out.push_str(&format!("{margin}{}: {shown:?}\n", node.kind()));
    }
}
