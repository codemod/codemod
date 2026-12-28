//! Per-file value-flow facts.
//!
//! One pass over a module's OXC AST and symbol table produces an owned
//! [`FileFlow`]: a graph of value-flow edges between bindings and expressions,
//! the functions and calls in the module, and the places that mutate a
//! binding or its value. It borrows nothing from the AST, so it is cached
//! per file next to the symbols and queried without re-parsing.
//!
//! The graph is flow-insensitive: a binding with several assignments has an
//! edge from each of them. Queries therefore answer "may", not "must".
//! Nodes are keyed by byte range, which is also how the sandbox finds the
//! matching syntax node.

use crate::cache::EXPORT_EQUALS;
use crate::error::JsSemanticError;
use language_core::{ByteRange, FlowEdgeKind, FlowNodeKind, MutationConfidence, MutationKind};
use oxc::allocator::Allocator;
use oxc::ast::ast::*;
use oxc::ast::AstKind;
use oxc::parser::Parser;
use oxc::semantic::{AstNode, NodeId, Semantic, SemanticBuilder, SymbolFlags, SymbolId};
use oxc::span::{GetSpan, Span};
use parking_lot::RwLock;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

mod property_descriptors;

/// Array, Map and Set methods that change their receiver.
const MUTATING_METHODS: &[&str] = &[
    "push",
    "pop",
    "shift",
    "unshift",
    "splice",
    "sort",
    "reverse",
    "fill",
    "copyWithin",
    "set",
    "add",
    "delete",
    "clear",
    "append",
];

/// Builtin methods that leave their receiver alone.
const PURE_METHODS: &[&str] = &[
    "map",
    "filter",
    "slice",
    "concat",
    "includes",
    "indexOf",
    "lastIndexOf",
    "join",
    "toString",
    "get",
    "has",
    "keys",
    "values",
    "entries",
    "find",
    "findIndex",
    "findLast",
    "some",
    "every",
    "reduce",
    "reduceRight",
    "at",
    "flat",
    "flatMap",
    "startsWith",
    "endsWith",
    "trim",
    "split",
    "toSorted",
    "toReversed",
    "toSpliced",
    "with",
    "hasOwnProperty",
    "forEach",
    "then",
    "catch",
    "finally",
];

pub use language_flow::facts::*;

mod containers;
mod declared_types;

/// How much memory, by [`FileFlow::bytes`], the facts cache keeps by default.
/// At 13 MB of source the facts take ~100 MB, so most repositories never
/// reach it; past it, memory stays flat and dropped facts cost a re-parse.
/// `CODEMOD_FLOW_CACHE_MB` overrides it.
const DEFAULT_FLOW_CACHE_BYTES: usize = 256 << 20;

struct CachedFlow {
    hash: u64,
    flow: Arc<FileFlow>,
    /// Value of the cache's clock when last handed out.
    used: AtomicU64,
}

/// Facts per file, rebuilt when the file's content changes.
///
/// Holds up to a byte budget; past it, the facts used longest ago are
/// dropped. Facts are a pure function of the file's content, so dropped facts
/// come back identical when asked for again: only the parse is repeated.
pub struct FlowCache {
    files: RwLock<HashMap<PathBuf, CachedFlow>>,
    budget: usize,
    bytes: AtomicUsize,
    clock: AtomicU64,
    legacy_syntax: bool,
}

impl Default for FlowCache {
    fn default() -> Self {
        let budget = std::env::var("CODEMOD_FLOW_CACHE_MB")
            .ok()
            .and_then(|mb| mb.parse::<usize>().ok())
            .map_or(DEFAULT_FLOW_CACHE_BYTES, |mb| mb << 20);
        FlowCache::with_budget(budget)
    }
}

impl std::fmt::Debug for FlowCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FlowCache")
            .field("files", &self.files.read().len())
            .field("bytes", &self.bytes.load(Ordering::Relaxed))
            .field("budget", &self.budget)
            .finish()
    }
}

impl FlowCache {
    /// A cache that keeps facts up to `budget` bytes.
    pub fn with_budget(budget: usize) -> Self {
        FlowCache {
            files: RwLock::default(),
            budget,
            bytes: AtomicUsize::new(0),
            clock: AtomicU64::new(0),
            legacy_syntax: false,
        }
    }

    pub fn use_2_1_syntax(&mut self) {
        self.legacy_syntax = true;
        self.clear();
    }

    /// Mark facts as used now. The clock moves only when facts are stored,
    /// so a hit is a load and, at most, one store to the entry.
    fn touch(&self, cached: &CachedFlow) {
        let now = self.clock.load(Ordering::Relaxed);
        if cached.used.load(Ordering::Relaxed) != now {
            cached.used.store(now, Ordering::Relaxed);
        }
    }

    /// Facts for `path` at `content_hash`, building them from `content` when
    /// they are missing or stale. `None` when the file does not parse.
    pub fn get_or_build(
        &self,
        path: &Path,
        content_hash: u64,
        content: impl FnOnce() -> Option<Arc<str>>,
    ) -> Option<Arc<FileFlow>> {
        if let Some(cached) = self.files.read().get(path) {
            if cached.hash == content_hash {
                self.touch(cached);
                return Some(Arc::clone(&cached.flow));
            }
        }
        let content = content()?;
        let flow = Arc::new(if self.legacy_syntax {
            build_file_flow_with_mode(path, &content, true).ok()?
        } else {
            build_file_flow(path, &content).ok()?
        });
        Some(self.keep(path.to_path_buf(), content_hash, flow))
    }

    /// Whether facts for `path` at `content_hash` are cached.
    pub fn has(&self, path: &Path, content_hash: u64) -> bool {
        self.files
            .read()
            .get(path)
            .is_some_and(|cached| cached.hash == content_hash)
    }

    /// Keep facts built elsewhere (in the symbol pass's parse).
    pub fn insert(&self, path: PathBuf, content_hash: u64, flow: FileFlow) {
        self.keep(path, content_hash, Arc::new(flow));
    }

    /// Store `flow` unless another thread stored facts for the same content
    /// meanwhile (then hand those out, so every caller holds the same copy),
    /// and keep the cache within its budget.
    fn keep(&self, path: PathBuf, content_hash: u64, flow: Arc<FileFlow>) -> Arc<FileFlow> {
        let mut files = self.files.write();
        if let Some(cached) = files.get(&path) {
            if cached.hash == content_hash {
                self.touch(cached);
                return Arc::clone(&cached.flow);
            }
        }
        self.bytes.fetch_add(flow.bytes, Ordering::Relaxed);
        let replaced = files.insert(
            path.clone(),
            CachedFlow {
                hash: content_hash,
                flow: Arc::clone(&flow),
                used: AtomicU64::new(self.clock.fetch_add(1, Ordering::Relaxed) + 1),
            },
        );
        if let Some(replaced) = replaced {
            self.bytes.fetch_sub(replaced.flow.bytes, Ordering::Relaxed);
        }
        if self.bytes.load(Ordering::Relaxed) > self.budget {
            // Drop the least recently used down to 90% of the budget, so
            // evictions come in batches. The facts just stored stay.
            let target = self.budget / 10 * 9;
            let mut by_age: Vec<(u64, PathBuf)> = files
                .iter()
                .filter(|(other, _)| **other != path)
                .map(|(other, cached)| (cached.used.load(Ordering::Relaxed), other.clone()))
                .collect();
            by_age.sort_unstable();
            for (_, old) in by_age {
                if self.bytes.load(Ordering::Relaxed) <= target {
                    break;
                }
                if let Some(evicted) = files.remove(&old) {
                    self.bytes.fetch_sub(evicted.flow.bytes, Ordering::Relaxed);
                }
            }
        }
        flow
    }

    pub fn clear(&self) {
        self.files.write().clear();
        self.bytes.store(0, Ordering::Relaxed);
    }
}

/// Parse a module and collect its value-flow facts.
pub fn build_file_flow(file_path: &Path, content: &str) -> Result<FileFlow, JsSemanticError> {
    build_file_flow_with_mode(file_path, content, false)
}

fn build_file_flow_with_mode(
    file_path: &Path,
    content: &str,
    legacy_syntax: bool,
) -> Result<FileFlow, JsSemanticError> {
    let allocator = Allocator::default();
    let source_type = crate::oxc_adapter::source_type_for(file_path);
    let parsed = Parser::new(&allocator, content, source_type).parse();
    if !parsed.errors.is_empty() {
        let messages: Vec<String> = parsed.errors.iter().map(|e| e.to_string()).collect();
        return Err(JsSemanticError::ParseError {
            path: file_path.to_path_buf(),
            message: messages.join("; "),
        });
    }
    let program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program).semantic;
    Ok(facts_from_semantic(&semantic, content, legacy_syntax))
}

/// Value-flow facts from a module's semantic model. The symbol pass and the
/// facts share one parse through this.
pub(crate) fn facts_from_semantic(
    semantic: &Semantic<'_>,
    content: &str,
    legacy_syntax: bool,
) -> FileFlow {
    let node_count = semantic.nodes().len();
    let mut builder = Builder {
        semantic,
        source: content,
        legacy_syntax,
        flow: FileFlow::default(),
        fn_by_ast: vec![NONE; node_count],
        fn_ast: Vec::new(),
        enclosing: Vec::new(),
        binding_by_symbol: vec![NONE; semantic.scoping().symbols_len()],
        modelling: false,
        callback_returns: Vec::new(),
        out_edges: Vec::new(),
        in_edges: Vec::new(),
        by_span: FxHashMap::default(),
        names: FxHashSet::default(),
        type_symbols: FxHashMap::default(),
    };
    builder.collect_functions();
    builder.collect_bindings();
    builder.collect_types();
    builder.collect_expressions();
    builder.collect_property_descriptors();
    builder.collect_containers();
    builder.link_callback_returns();
    builder.finish()
}

/// What a builtin method does with the callbacks it is given, as data.
/// Matched by method name on any receiver, like [`MUTATING_METHODS`]: the
/// analysis has no types.
struct MethodModel {
    name: &'static str,
    /// (argument, parameter, edge): the receiver's value reaches parameter
    /// `parameter` of the callback passed at `argument`.
    receiver_to_callback: &'static [(usize, usize, FlowEdgeKind)],
    /// (argument, edge): the return values of the callback at `argument`
    /// make the call's result.
    callback_to_result: &'static [(usize, FlowEdgeKind)],
    /// `reduce`: the callback's return values and the initial value (the
    /// argument after the callback) reach the callback's parameter 0.
    accumulator: bool,
}

const fn model(
    name: &'static str,
    receiver_to_callback: &'static [(usize, usize, FlowEdgeKind)],
    callback_to_result: &'static [(usize, FlowEdgeKind)],
) -> MethodModel {
    MethodModel {
        name,
        receiver_to_callback,
        callback_to_result,
        accumulator: false,
    }
}

const EACH: &[(usize, usize, FlowEdgeKind)] = &[(0, 0, FlowEdgeKind::Element)];

const METHOD_MODELS: &[MethodModel] = &[
    // Promise.prototype: the resolved value is the callback's parameter;
    // what the callbacks return is what the new promise resolves to.
    model(
        "then",
        &[(0, 0, FlowEdgeKind::Derive)],
        &[(0, FlowEdgeKind::Derive), (1, FlowEdgeKind::Derive)],
    ),
    model("catch", &[], &[(0, FlowEdgeKind::Derive)]),
    // Array.prototype (and Map/Set forEach): elements are parameter 0.
    model("map", EACH, &[(0, FlowEdgeKind::Capture)]),
    model("flatMap", EACH, &[(0, FlowEdgeKind::Capture)]),
    model("forEach", EACH, &[]),
    model("filter", EACH, &[]),
    model("find", EACH, &[]),
    model("findLast", EACH, &[]),
    model("findIndex", EACH, &[]),
    model("findLastIndex", EACH, &[]),
    model("some", EACH, &[]),
    model("every", EACH, &[]),
    model(
        "sort",
        &[(0, 0, FlowEdgeKind::Element), (0, 1, FlowEdgeKind::Element)],
        &[],
    ),
    model(
        "toSorted",
        &[(0, 0, FlowEdgeKind::Element), (0, 1, FlowEdgeKind::Element)],
        &[],
    ),
    MethodModel {
        name: "reduce",
        receiver_to_callback: &[(0, 1, FlowEdgeKind::Element)],
        callback_to_result: &[(0, FlowEdgeKind::Alias)],
        accumulator: true,
    },
    MethodModel {
        name: "reduceRight",
        receiver_to_callback: &[(0, 1, FlowEdgeKind::Element)],
        callback_to_result: &[(0, FlowEdgeKind::Alias)],
        accumulator: true,
    },
];

/// No entry, in the builder's id-indexed tables.
const NONE: u32 = u32::MAX;

fn some(value: u32) -> Option<u32> {
    (value != NONE).then_some(value)
}

enum EntryMapSource {
    Namespace(String),
    Object(Span),
}

struct Builder<'s, 'a> {
    semantic: &'s Semantic<'a>,
    source: &'s str,
    legacy_syntax: bool,
    flow: FileFlow,
    /// Function index by syntax node id.
    fn_by_ast: Vec<u32>,
    /// Syntax node of each function, in function order.
    fn_ast: Vec<NodeId>,
    /// Innermost enclosing function by syntax node id, not counting the node.
    enclosing: Vec<u32>,
    binding_by_symbol: Vec<u32>,
    /// Edges made now come from a builtin model (see [`FileFlow::model_edges`]).
    modelling: bool,
    /// (callback function node, target, edge): link the callback's return
    /// values to target once every return is known.
    callback_returns: Vec<(u32, u32, FlowEdgeKind)>,
    /// Edges while building; frozen into [`Adjacency`] at the end.
    out_edges: Vec<Vec<(u32, FlowEdgeKind)>>,
    in_edges: Vec<Vec<(u32, FlowEdgeKind)>>,
    /// Node by range while building.
    by_span: FxHashMap<(u32, u32), u32>,
    /// Names seen so far, so each distinct name is stored once.
    names: FxHashSet<Name>,
    /// Interface, alias and class symbols -> (declaration start, entry in
    /// `type_decls`), one per declaration (interfaces merge).
    type_symbols: FxHashMap<SymbolId, Vec<(u32, u32)>>,
}

/// A class member's name: `m`, or `#m` for a private member.
fn private_name(name: &str) -> String {
    format!("#{name}")
}

fn class_key(key: &PropertyKey<'_>) -> Option<String> {
    match key {
        PropertyKey::PrivateIdentifier(private) => Some(format!("#{}", private.name)),
        other => other.static_name().map(|name| name.to_string()),
    }
}

fn range_of(span: Span) -> ByteRange {
    ByteRange::new(span.start, span.end)
}

/// Literal truthiness only. Unknown values keep both conditional branches.
fn argument_truthiness(expr: &Expression<'_>) -> Option<bool> {
    Some(match expr.get_inner_expression() {
        Expression::NullLiteral(_) => false,
        Expression::BooleanLiteral(literal) => literal.value,
        Expression::NumericLiteral(literal) => literal.value != 0.0,
        Expression::StringLiteral(literal) => !literal.value.is_empty(),
        Expression::ArrayExpression(_)
        | Expression::ObjectExpression(_)
        | Expression::ArrowFunctionExpression(_)
        | Expression::FunctionExpression(_)
        | Expression::ClassExpression(_)
        | Expression::RegExpLiteral(_) => true,
        _ => return None,
    })
}

/// The module a type-position `import("m")` names, when the argument is a
/// string literal. A template or a computed argument is not a module.
fn string_type_specifier(argument: &TSType<'_>) -> Option<String> {
    let TSType::TSLiteralType(literal) = argument else {
        return None;
    };
    let TSLiteral::StringLiteral(string) = &literal.literal else {
        return None;
    };
    let module = string.value.to_string();
    (!module.is_empty()).then_some(module)
}

impl<'s, 'a> Builder<'s, 'a> {
    /// The facts, in their compact form: edges in one array per direction,
    /// the range index as a sorted array, no spare capacity.
    fn finish(mut self) -> FileFlow {
        let mut flow = self.flow;
        flow.out_edges = Adjacency::from_lists(std::mem::take(&mut self.out_edges));
        flow.in_edges = Adjacency::from_lists(std::mem::take(&mut self.in_edges));
        language_flow::aggregates::index(&mut flow);
        flow.index_spans();
        flow.nodes.shrink_to_fit();
        flow.functions.shrink_to_fit();
        flow.calls.shrink_to_fit();
        flow.mutations.shrink_to_fit();
        flow.loops.shrink_to_fit();
        flow.type_imports.shrink_to_fit();
        flow.fn_by_node.shrink_to_fit();
        flow.call_by_node.shrink_to_fit();
        flow.bytes = flow.estimate_bytes(&self.names);
        flow
    }

    /// The shared copy of a name.
    fn intern(&mut self, name: &str) -> Name {
        if let Some(found) = self.names.get(name) {
            return Arc::clone(found);
        }
        let name: Name = name.into();
        self.names.insert(Arc::clone(&name));
        name
    }

    fn node(&mut self, span: Span) -> u32 {
        if let Some(found) = self.by_span.get(&(span.start, span.end)) {
            return *found;
        }
        let index = self.flow.nodes.len() as u32;
        self.flow.nodes.push(FlowNode {
            range: range_of(span),
            kind: FlowNodeKind::Expression,
            name: None,
            index: None,
            function: None,
            binding: false,
        });
        self.out_edges.push(Vec::new());
        self.in_edges.push(Vec::new());
        self.by_span.insert((span.start, span.end), index);
        index
    }

    /// Describe a node. Two syntax nodes can share a range (`{ x }`, `a?.b`);
    /// the more specific description wins.
    fn describe(
        &mut self,
        span: Span,
        kind: FlowNodeKind,
        name: Option<String>,
        function: Option<u32>,
    ) -> u32 {
        let index = self.node(span);
        if self.flow.nodes[index as usize].name.is_none() {
            let name = name.map(|name| self.intern(&name));
            self.flow.nodes[index as usize].name = name;
        }
        let node = &mut self.flow.nodes[index as usize];
        if node.kind == FlowNodeKind::Expression {
            node.kind = kind;
        }
        if node.function.is_none() {
            node.function = function;
        }
        index
    }

    fn skip(&mut self, what: impl Into<String>) {
        *self.flow.skipped.entry(what.into()).or_default() += 1;
    }

    /// True when `expr` is the free name `name` (no local binding).
    fn is_global(&self, expr: &Expression<'a>, name: &str) -> bool {
        matches!(expr.get_inner_expression(), Expression::Identifier(ident)
            if ident.name == name && self.binding_of(ident).is_none())
    }

    fn edge(&mut self, from: u32, to: u32, kind: FlowEdgeKind) {
        if from == to || self.out_edges[from as usize].contains(&(to, kind)) {
            return;
        }
        self.out_edges[from as usize].push((to, kind));
        self.in_edges[to as usize].push((from, kind));
        if self.modelling {
            self.flow.model_edges.insert((from, to));
        }
    }

    /// Apply a builtin method model to `receiver.name(arguments)`.
    fn apply_model(&mut self, name: &str, receiver: u32, arguments: &[Argument<'a>], call: u32) {
        let Some(model) = METHOD_MODELS.iter().find(|m| m.name == name) else {
            return;
        };
        // Only callbacks written inline: a named function's parameters
        // belong to all its callers (interprocedural, not modelled here).
        let callback = |index: usize| -> Option<(&FormalParameters<'a>, Span)> {
            match arguments
                .get(index)?
                .as_expression()?
                .get_inner_expression()
            {
                Expression::ArrowFunctionExpression(arrow) => Some((&arrow.params, arrow.span)),
                Expression::FunctionExpression(function) => Some((&function.params, function.span)),
                _ => None,
            }
        };
        self.modelling = true;
        for &(argument, parameter, kind) in model.receiver_to_callback {
            if let Some(param) = callback(argument).and_then(|(p, _)| p.items.get(parameter)) {
                self.bind_pattern(&param.pattern, receiver, kind);
            }
        }
        for &(argument, kind) in model.callback_to_result {
            if let Some((_, span)) = callback(argument) {
                let function = self.node(span);
                self.callback_returns.push((function, call, kind));
            }
        }
        if model.accumulator {
            if let Some((params, span)) = callback(0) {
                if let Some(first) = params.items.first() {
                    let function = self.node(span);
                    // The accumulator's binding: link returns to it later.
                    if let BindingPatternKind::BindingIdentifier(ident) = &first.pattern.kind {
                        if let Some(binding) = self.binding_for_symbol(ident.symbol_id()) {
                            self.callback_returns
                                .push((function, binding, FlowEdgeKind::Assign));
                        }
                    }
                    if let Some(initial) = arguments.get(1).and_then(|a| a.as_expression()) {
                        let initial = self.node(initial.span());
                        self.bind_pattern(&first.pattern, initial, FlowEdgeKind::Assign);
                    }
                }
            }
        }
        self.modelling = false;
    }

    /// Link the return values of modelled callbacks (after every return
    /// edge exists).
    fn link_callback_returns(&mut self) {
        self.modelling = true;
        for (function, target, kind) in std::mem::take(&mut self.callback_returns) {
            let returns: Vec<u32> = self.in_edges[function as usize]
                .iter()
                .filter(|(_, edge)| *edge == FlowEdgeKind::Return)
                .map(|(value, _)| *value)
                .collect();
            for value in returns {
                self.edge(value, target, kind);
            }
        }
        self.modelling = false;
    }

    fn text(&self, span: Span) -> String {
        let text = self
            .source
            .get(span.start as usize..span.end as usize)
            .unwrap_or("");
        let mut short: String = text.chars().take(80).collect();
        if short.len() < text.len() {
            short.push('…');
        }
        short
    }

    /// Innermost function around a syntax node, not counting the node itself.
    fn enclosing_fn(&self, id: NodeId) -> Option<u32> {
        some(self.enclosing[id.index()])
    }

    /// Fill [`Self::enclosing`] in one pass: a node's enclosing function is
    /// its parent when the parent is a function, else the parent's.
    fn compute_enclosing(&mut self) {
        let nodes = self.semantic.nodes();
        let mut enclosing = vec![NONE; nodes.len()];
        for node in nodes.iter() {
            let id = node.id();
            let parent = nodes.parent_node(id).id();
            if parent == id {
                continue;
            }
            enclosing[id.index()] = if parent.index() < id.index() {
                match self.fn_by_ast[parent.index()] {
                    NONE => enclosing[parent.index()],
                    function => function,
                }
            } else {
                // Parents come before children in OXC's node order; if not,
                // walk up.
                nodes
                    .ancestors(id)
                    .filter(|ancestor| ancestor.id() != id)
                    .find_map(|ancestor| some(self.fn_by_ast[ancestor.id().index()]))
                    .unwrap_or(NONE)
            };
        }
        self.enclosing = enclosing;
    }

    fn binding_for_symbol(&self, symbol: SymbolId) -> Option<u32> {
        self.binding_by_symbol
            .get(symbol.index())
            .copied()
            .and_then(some)
    }

    fn binding_of(&self, ident: &IdentifierReference<'a>) -> Option<u32> {
        let reference = self.semantic.scoping().get_reference(ident.reference_id());
        reference
            .symbol_id()
            .and_then(|symbol| self.binding_for_symbol(symbol))
    }

    /// The binding at the root of `x`, `x.a.b`, `x[i]`, `(x)`.
    fn root_binding(&self, expr: &Expression<'a>) -> Option<u32> {
        match expr {
            Expression::Identifier(ident) => self.binding_of(ident),
            Expression::StaticMemberExpression(member) => self.root_binding(&member.object),
            Expression::ComputedMemberExpression(member) => self.root_binding(&member.object),
            Expression::PrivateFieldExpression(member) => self.root_binding(&member.object),
            Expression::ParenthesizedExpression(inner) => self.root_binding(&inner.expression),
            Expression::TSNonNullExpression(inner) => self.root_binding(&inner.expression),
            Expression::TSAsExpression(inner) => self.root_binding(&inner.expression),
            _ => None,
        }
    }

    fn mutation(
        &mut self,
        binding: Option<u32>,
        span: Span,
        kind: MutationKind,
        confidence: MutationConfidence,
        name: Option<String>,
        at: NodeId,
    ) {
        let Some(binding) = binding else {
            return;
        };
        let function = self.enclosing_fn(at);
        let name = name.map(|name| self.intern(&name));
        self.flow.mutations.push(MutationFact {
            binding,
            range: range_of(span),
            kind,
            confidence,
            name,
            function,
        });
    }

    fn collect_functions(&mut self) {
        let nodes = self.semantic.nodes();
        let functions_using_arguments = OnceCell::new();
        for node in nodes.iter() {
            let (span, own_name) = match node.kind() {
                // An overload signature or `declare function` has no body:
                // nothing runs there, the implementation is the function.
                AstKind::Function(function) if function.body.is_none() => continue,
                AstKind::Function(function) => (
                    function.span,
                    function
                        .id
                        .as_ref()
                        .map(|id| (id.name.to_string(), range_of(id.span))),
                ),
                AstKind::ArrowFunctionExpression(arrow) => (arrow.span, None),
                _ => continue,
            };
            // An anonymous function takes the name of what it is assigned to.
            let named = own_name.or_else(|| match nodes.parent_kind(node.id()) {
                AstKind::VariableDeclarator(declarator) => declarator
                    .id
                    .get_binding_identifier()
                    .map(|id| (id.name.to_string(), range_of(id.span))),
                AstKind::ObjectProperty(property) => property
                    .key
                    .static_name()
                    .map(|name| (name.to_string(), range_of(property.key.span()))),
                AstKind::MethodDefinition(method) => {
                    class_key(&method.key).map(|name| (name, range_of(method.key.span())))
                }
                AstKind::PropertyDefinition(property) => {
                    class_key(&property.key).map(|name| (name, range_of(property.key.span())))
                }
                AstKind::AssignmentExpression(assignment) => assignment
                    .left
                    .get_identifier_name()
                    .map(|name| (name.to_string(), range_of(assignment.left.span()))),
                _ => None,
            });
            let index = self.flow.functions.len() as u32;
            let flow_node = self.node(span);
            let body = match node.kind() {
                AstKind::Function(f) if !f.generator => f.body.as_deref(),
                AstKind::ArrowFunctionExpression(f) => Some(&*f.body),
                _ => None,
            };
            if let Some(body) = body {
                let returned = match body.statements.as_slice() {
                    [prefix @ .., Statement::ReturnStatement(ret)]
                        if prefix.iter().all(|stmt| {
                            matches!(stmt, Statement::VariableDeclaration(decl)
                                if matches!(decl.kind, VariableDeclarationKind::Var |
                                    VariableDeclarationKind::Let | VariableDeclarationKind::Const))
                        }) =>
                    {
                        ret.argument.as_ref()
                    }
                    [Statement::ExpressionStatement(stmt)] if matches!(node.kind(), AstKind::ArrowFunctionExpression(f) if f.expression) => {
                        Some(&stmt.expression)
                    }
                    _ => None,
                };
                if let Some(returned) = returned {
                    let value = self.node(returned.span());
                    let r#async = match node.kind() {
                        AstKind::Function(f) => f.r#async,
                        AstKind::ArrowFunctionExpression(f) => f.r#async,
                        _ => false,
                    };
                    self.flow.simple_returns.insert(flow_node, (value, r#async));
                    let params = match node.kind() {
                        AstKind::Function(f) => &*f.params,
                        AstKind::ArrowFunctionExpression(f) => &*f.params,
                        _ => unreachable!("only functions have a simple return"),
                    };
                    if !r#async {
                        self.record_guarded_return(
                            flow_node,
                            node.id(),
                            value,
                            params,
                            returned,
                            &functions_using_arguments,
                        );
                    }
                }
            }
            let name = named.as_ref().map(|(name, _)| self.intern(name));
            self.flow.functions.push(FunctionFact {
                range: range_of(span),
                node: flow_node,
                name,
                name_range: named.map(|(_, range)| range),
                parent: None,
                class_node: None,
                accessor: match nodes.parent_kind(node.id()) {
                    AstKind::MethodDefinition(method) => match method.kind {
                        MethodDefinitionKind::Get => Some(Accessor::Get),
                        MethodDefinitionKind::Set => Some(Accessor::Set),
                        _ => None,
                    },
                    AstKind::ObjectProperty(property) => match property.kind {
                        PropertyKind::Get => Some(Accessor::Get),
                        PropertyKind::Set => Some(Accessor::Set),
                        PropertyKind::Init => None,
                    },
                    _ => None,
                },
            });
            self.flow.fn_by_node.insert(flow_node, index);
            self.fn_by_ast[node.id().index()] = index;
            self.fn_ast.push(node.id());
        }
        self.compute_enclosing();

        // Parents and classes need every function to be known first.
        for (index, id) in self.fn_ast.clone().into_iter().enumerate() {
            let index = index as u32;
            let node = nodes.get_node(id);
            let parent = self.enclosing_fn(node.id());
            self.flow.functions[index as usize].parent = parent;
            let flow_node = self.flow.functions[index as usize].node;
            self.flow.nodes[flow_node as usize].kind = FlowNodeKind::Function;
            self.flow.nodes[flow_node as usize].name =
                self.flow.functions[index as usize].name.clone();
            self.flow.nodes[flow_node as usize].function = parent;

            let member_name = match nodes.parent_kind(node.id()) {
                AstKind::MethodDefinition(method) => Some(class_key(&method.key)),
                // `handle = () => {}`: an arrow-function field is a method
                // whose `this` is the instance.
                AstKind::PropertyDefinition(property) => Some(class_key(&property.key)),
                _ => None,
            };
            if let Some(member_name) = member_name {
                let class_span = nodes.ancestors(node.id()).find_map(|a| match a.kind() {
                    AstKind::Class(class) => Some(class.span),
                    _ => None,
                });
                if let (Some(class_span), Some(name)) = (class_span, member_name) {
                    let class_node = self.node(class_span);
                    self.flow.functions[index as usize].class_node = Some(class_node);
                    let name = self.intern(&name);
                    self.flow
                        .class_methods
                        .entry(class_node)
                        .or_default()
                        .push((name, index));
                }
            }
        }
    }

    fn record_guarded_return(
        &mut self,
        function: u32,
        function_ast: NodeId,
        expression: u32,
        params: &FormalParameters<'a>,
        returned: &Expression<'a>,
        functions_using_arguments: &OnceCell<FxHashSet<NodeId>>,
    ) {
        let Expression::ConditionalExpression(conditional) = returned.get_inner_expression() else {
            return;
        };
        let Expression::Identifier(test) = conditional.test.get_inner_expression() else {
            return;
        };
        let scoping = self.semantic.scoping();
        let Some(symbol) = scoping.get_reference(test.reference_id()).symbol_id() else {
            return;
        };
        if scoping
            .get_resolved_reference_ids(symbol)
            .iter()
            .any(|id| scoping.get_reference(*id).is_write())
        {
            return;
        }
        let Some(parameter) = params.items.iter().position(|param| {
            matches!(&param.pattern.kind, BindingPatternKind::BindingIdentifier(ident) if ident.symbol_id() == symbol)
        }) else {
            return;
        };
        // In a sloppy-mode function with simple parameters, `arguments[i]`
        // aliases parameter `i`: a write through `arguments` can change the
        // parameter after the call. The call's literal argument then no
        // longer decides which branch of the conditional return is taken.
        // Arrows have no `arguments` of their own, so their references
        // belong to the enclosing function.
        // Include resolved references too: a bare `var arguments;` in the
        // function leaves the mapped arguments object in that binding.
        let functions_using_arguments = functions_using_arguments.get_or_init(|| {
            let nodes = self.semantic.nodes();
            nodes
                .iter()
                .filter(|node| {
                    matches!(node.kind(), AstKind::IdentifierReference(id) if id.name == "arguments")
                })
                .filter_map(|node| {
                    nodes
                        .ancestors(node.id())
                        .find(|parent| matches!(parent.kind(), AstKind::Function(_)))
                        .map(AstNode::id)
                })
                .collect()
        });
        if functions_using_arguments.contains(&function_ast) {
            return;
        }
        let yes = self.node(conditional.consequent.span());
        let no = self.node(conditional.alternate.span());
        self.flow.guarded_returns.insert(
            function,
            GuardedReturn {
                expression,
                parameter,
                yes,
                no,
            },
        );
    }

    fn collect_bindings(&mut self) {
        let nodes = self.semantic.nodes();
        let scoping = self.semantic.scoping();
        for symbol in scoping.symbol_ids() {
            let flags = scoping.symbol_flags(symbol);
            // A type alias and a variable can share one OXC symbol. The alias
            // doesn't erase the initializer from that symbol's value space.
            let merged_value = !self.legacy_syntax && flags.is_type_alias() && flags.is_variable();
            if !merged_value
                && flags.intersects(
                    SymbolFlags::TypeAlias | SymbolFlags::Interface | SymbolFlags::TypeParameter,
                )
            {
                continue;
            }
            let declaration = scoping.symbol_declaration(symbol);
            let mut kind = FlowNodeKind::Variable;
            let mut index = None;
            let mut import = None;
            let mut import_equals = None;
            let mut value_span = None;
            let mut rest = false;
            match nodes.kind(declaration) {
                AstKind::FormalParameter(parameter) => {
                    kind = FlowNodeKind::Parameter;
                    if let AstKind::FormalParameters(parameters) = nodes.parent_kind(declaration) {
                        index = parameters
                            .items
                            .iter()
                            .position(|item| item.span == parameter.span)
                            .map(|position| position as u32);
                    }
                }
                AstKind::BindingRestElement(_) => {
                    if let AstKind::FormalParameters(parameters) = nodes.parent_kind(declaration) {
                        kind = FlowNodeKind::Parameter;
                        index = Some(parameters.items.len() as u32);
                        rest = true;
                    }
                }
                AstKind::ImportSpecifier(specifier) => {
                    kind = FlowNodeKind::Import;
                    import = Some((specifier.imported.name().to_string(), false));
                }
                AstKind::ImportDefaultSpecifier(_) => {
                    kind = FlowNodeKind::Import;
                    import = Some(("default".to_string(), false));
                }
                AstKind::ImportNamespaceSpecifier(_) => {
                    kind = FlowNodeKind::Import;
                    import = Some(("*".to_string(), true));
                }
                // `import x = require("m")`: m's `export =`.
                AstKind::TSImportEqualsDeclaration(declaration) => {
                    if let TSModuleReference::ExternalModuleReference(external) =
                        &declaration.module_reference
                    {
                        kind = FlowNodeKind::Import;
                        import_equals = Some(external.expression.value.to_string());
                    }
                }
                AstKind::Function(function) => {
                    // `function f(a: string): void;` overloads declare the
                    // symbol first; its value is the declaration with a body.
                    value_span = if function.body.is_some() {
                        Some(function.span)
                    } else {
                        scoping
                            .symbol_redeclarations(symbol)
                            .iter()
                            .find_map(
                                |redeclaration| match nodes.kind(redeclaration.declaration) {
                                    AstKind::Function(f) if f.body.is_some() => Some(f.span),
                                    _ => None,
                                },
                            )
                    };
                }
                AstKind::Class(class) => value_span = Some(class.span),
                _ => {}
            }

            let function = self.enclosing_fn(declaration);
            let name = scoping.symbol_name(symbol).to_string();
            // A binding's span can take in its type annotation (`x: string`):
            // keep only the name, so the node lands on the identifier and a
            // query on it finds a value.
            let mut span = scoping.symbol_span(symbol);
            let text = self
                .semantic
                .source_text()
                .get(span.start as usize..span.end as usize)
                .unwrap_or("");
            if text.len() > name.len() && text.starts_with(name.as_str()) {
                span = Span::new(span.start, span.start + name.len() as u32);
            }
            let binding = self.describe(span, kind, Some(name), function);
            self.flow.nodes[binding as usize].kind = kind;
            self.flow.nodes[binding as usize].index = index;
            self.flow.nodes[binding as usize].binding = true;
            self.binding_by_symbol[symbol.index()] = binding;
            if scoping
                .get_resolved_reference_ids(symbol)
                .iter()
                .any(|id| scoping.get_reference(*id).is_write())
            {
                self.flow.rebound_bindings.insert(binding);
            }
            if rest {
                self.flow.variadic.insert(binding, Variadic::Positional);
            }

            if let Some((name, namespace)) = import {
                if let AstKind::ImportDeclaration(import_declaration) =
                    nodes.parent_kind(declaration)
                {
                    self.flow.imports.insert(
                        binding,
                        ImportFact {
                            module: import_declaration.source.value.to_string(),
                            name,
                            namespace,
                        },
                    );
                }
            }
            if let Some(module) = import_equals {
                self.flow.imports.insert(
                    binding,
                    ImportFact {
                        module,
                        name: EXPORT_EQUALS.to_string(),
                        namespace: false,
                    },
                );
            }
            if let Some(span) = value_span {
                let value = self.node(span);
                self.edge(value, binding, FlowEdgeKind::Assign);
            }
        }
    }

    /// Edges from a value into the bindings of a pattern.
    fn bind_pattern(&mut self, pattern: &BindingPattern<'a>, from: u32, kind: FlowEdgeKind) {
        match &pattern.kind {
            BindingPatternKind::BindingIdentifier(ident) => {
                if let Some(binding) = self.binding_for_symbol(ident.symbol_id()) {
                    self.edge(from, binding, kind);
                }
            }
            BindingPatternKind::ObjectPattern(object) => {
                for property in &object.properties {
                    self.bind_pattern(&property.value, from, FlowEdgeKind::Property);
                    // `{ f: g }`, `{ f = d }`: remember that g is from.f.
                    let leaf = match &property.value.kind {
                        BindingPatternKind::AssignmentPattern(assignment) => &assignment.left.kind,
                        other => other,
                    };
                    if let (BindingPatternKind::BindingIdentifier(ident), Some(key)) =
                        (leaf, property.key.static_name())
                    {
                        if !property.computed {
                            if let Some(binding) = self.binding_for_symbol(ident.symbol_id()) {
                                self.flow
                                    .property_keys
                                    .insert((from, binding), key.to_string());
                            }
                        }
                    }
                }
                if let Some(rest) = &object.rest {
                    self.bind_pattern(&rest.argument, from, FlowEdgeKind::Capture);
                }
            }
            BindingPatternKind::ArrayPattern(array) => {
                for (position, element) in array.elements.iter().enumerate() {
                    let Some(element) = element else {
                        continue;
                    };
                    self.bind_pattern(element, from, FlowEdgeKind::Element);
                    // `const [a, b] = v`: remember that b is v[1].
                    let leaf = match &element.kind {
                        BindingPatternKind::AssignmentPattern(assignment) => &assignment.left.kind,
                        other => other,
                    };
                    if let BindingPatternKind::BindingIdentifier(ident) = leaf {
                        if let Some(binding) = self.binding_for_symbol(ident.symbol_id()) {
                            self.flow
                                .element_index
                                .insert((from, binding), position as u32);
                        }
                    }
                }
                if let Some(rest) = &array.rest {
                    self.bind_pattern(&rest.argument, from, FlowEdgeKind::Capture);
                }
            }
            // The default value is linked when it is visited.
            BindingPatternKind::AssignmentPattern(assignment) => {
                self.bind_pattern(&assignment.left, from, kind);
            }
        }
    }

    fn parameter_projection(
        &mut self,
        pattern: &BindingPattern<'a>,
        keys: Option<&[Name]>,
        position: u32,
        function: Option<u32>,
    ) {
        match &pattern.kind {
            BindingPatternKind::BindingIdentifier(ident) => {
                if let Some(binding) = self.binding_for_symbol(ident.symbol_id()) {
                    let fact = &mut self.flow.nodes[binding as usize];
                    fact.kind = FlowNodeKind::Parameter;
                    fact.index = Some(position);
                    fact.function = function;
                    self.flow
                        .parameter_properties
                        .insert(binding, keys.map(Box::from));
                }
            }
            BindingPatternKind::ObjectPattern(object) => {
                for property in &object.properties {
                    let projected = keys.and_then(|keys| {
                        let name = property.key.static_name()?;
                        if property.computed {
                            return None;
                        }
                        let mut next = keys.to_vec();
                        next.push(self.intern(&name));
                        Some(next)
                    });
                    self.parameter_projection(
                        &property.value,
                        projected.as_deref(),
                        position,
                        function,
                    );
                }
                if let Some(rest) = &object.rest {
                    self.parameter_projection(&rest.argument, None, position, function);
                }
            }
            BindingPatternKind::ArrayPattern(array) => {
                for pattern in array.elements.iter().flatten() {
                    self.parameter_projection(pattern, None, position, function);
                }
                if let Some(rest) = &array.rest {
                    self.parameter_projection(&rest.argument, None, position, function);
                }
            }
            BindingPatternKind::AssignmentPattern(assignment) => {
                self.parameter_projection(&assignment.left, keys, position, function);
            }
        }
    }

    /// `obj.name = value` (the object is an identifier, not `a.b.name`):
    /// remember the value on `obj`'s binding so `obj.name()` can find it.
    /// A member of a member (`a.b.name = value`) is not `a.name`.
    fn note_binding_store(&mut self, object: &Expression<'a>, name: &str, value: u32) {
        let Expression::Identifier(ident) = object.get_inner_expression() else {
            return;
        };
        let Some(binding) = self.binding_of(ident) else {
            return;
        };
        let name = self.intern(name);
        self.flow
            .binding_stores
            .entry(binding)
            .or_default()
            .push((name, value));
    }

    /// Edges from a value into the targets of an assignment pattern:
    /// `[a, b] = v`, `({ p, q: r = 1, ...rest } = v)`, `[o.p] = v`.
    fn bind_target(&mut self, target: &AssignmentTarget<'a>, from: u32, kind: FlowEdgeKind) {
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                if let Some(binding) = self.binding_of(ident) {
                    self.edge(from, binding, kind);
                }
            }
            AssignmentTarget::StaticMemberExpression(member) => {
                let node = self.node(target.span());
                self.edge(from, node, FlowEdgeKind::Store);
                self.note_binding_store(&member.object, &member.property.name, from);
            }
            AssignmentTarget::ComputedMemberExpression(member) => {
                let node = self.node(target.span());
                self.edge(from, node, FlowEdgeKind::Store);
                if let Some(name) = member.static_property_name() {
                    self.note_binding_store(&member.object, &name, from);
                }
            }
            AssignmentTarget::PrivateFieldExpression(_) => {
                let node = self.node(target.span());
                self.edge(from, node, FlowEdgeKind::Store);
            }
            AssignmentTarget::ArrayAssignmentTarget(array) => {
                for (position, element) in array.elements.iter().enumerate() {
                    let Some(element) = element else {
                        continue;
                    };
                    self.bind_target_default(element, from, FlowEdgeKind::Element);
                    let leaf = match element {
                        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
                            Some(&d.binding)
                        }
                        other => other.as_assignment_target(),
                    };
                    if let Some(AssignmentTarget::AssignmentTargetIdentifier(ident)) = leaf {
                        if let Some(binding) = self.binding_of(ident) {
                            self.flow
                                .element_index
                                .insert((from, binding), position as u32);
                        }
                    }
                }
                if let Some(rest) = &array.rest {
                    self.bind_target(&rest.target, from, FlowEdgeKind::Capture);
                }
            }
            AssignmentTarget::ObjectAssignmentTarget(object) => {
                for property in &object.properties {
                    match property {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(short) => {
                            if let Some(binding) = self.binding_of(&short.binding) {
                                self.edge(from, binding, FlowEdgeKind::Property);
                                self.flow
                                    .property_keys
                                    .insert((from, binding), short.binding.name.to_string());
                                if let Some(init) = &short.init {
                                    let value = self.node(init.span());
                                    self.edge(value, binding, FlowEdgeKind::Assign);
                                }
                            }
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(long) => {
                            self.bind_target_default(&long.binding, from, FlowEdgeKind::Property);
                            let leaf = match &long.binding {
                                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
                                    Some(&d.binding)
                                }
                                other => other.as_assignment_target(),
                            };
                            if let (
                                Some(AssignmentTarget::AssignmentTargetIdentifier(ident)),
                                Some(key),
                                false,
                            ) = (leaf, long.name.static_name(), long.computed)
                            {
                                if let Some(binding) = self.binding_of(ident) {
                                    self.flow
                                        .property_keys
                                        .insert((from, binding), key.to_string());
                                }
                            }
                        }
                    }
                }
                if let Some(rest) = &object.rest {
                    self.bind_target(&rest.target, from, FlowEdgeKind::Capture);
                }
            }
            // `(x as T) = v` and other TypeScript wrappers.
            _ => self.skip("assignment-target"),
        }
    }

    fn bind_target_default(
        &mut self,
        target: &AssignmentTargetMaybeDefault<'a>,
        from: u32,
        kind: FlowEdgeKind,
    ) {
        match target {
            AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(with_default) => {
                self.bind_target(&with_default.binding, from, kind);
                let value = self.node(with_default.init.span());
                self.bind_target(&with_default.binding, value, FlowEdgeKind::Assign);
            }
            other => {
                if let Some(target) = other.as_assignment_target() {
                    self.bind_target(target, from, kind);
                }
            }
        }
    }

    /// Mutations made by an assignment pattern: each identifier is rebound,
    /// each member target is a property write.
    fn target_mutations(&mut self, target: &AssignmentTarget<'a>, span: Span, at: NodeId) {
        match target {
            AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                let binding = self.binding_of(ident);
                self.mutation(
                    binding,
                    span,
                    MutationKind::Reassign,
                    MutationConfidence::Definite,
                    None,
                    at,
                );
            }
            AssignmentTarget::StaticMemberExpression(member) => {
                let binding = self.root_binding(&member.object);
                let name = Some(member.property.name.to_string());
                self.mutation(
                    binding,
                    span,
                    MutationKind::PropertyWrite,
                    MutationConfidence::Definite,
                    name,
                    at,
                );
            }
            AssignmentTarget::ComputedMemberExpression(member) => {
                let binding = self.root_binding(&member.object);
                let name = member.static_property_name().map(|name| name.to_string());
                self.mutation(
                    binding,
                    span,
                    MutationKind::PropertyWrite,
                    MutationConfidence::Definite,
                    name,
                    at,
                );
            }
            AssignmentTarget::PrivateFieldExpression(member) => {
                let binding = self.root_binding(&member.object);
                let name = Some(private_name(member.field.name.as_str()));
                self.mutation(
                    binding,
                    span,
                    MutationKind::PropertyWrite,
                    MutationConfidence::Definite,
                    name,
                    at,
                );
            }
            AssignmentTarget::ArrayAssignmentTarget(array) => {
                for element in array.elements.iter().flatten() {
                    let inner = match element {
                        AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
                            Some(&d.binding)
                        }
                        other => other.as_assignment_target(),
                    };
                    if let Some(inner) = inner {
                        self.target_mutations(inner, span, at);
                    }
                }
                if let Some(rest) = &array.rest {
                    self.target_mutations(&rest.target, span, at);
                }
            }
            AssignmentTarget::ObjectAssignmentTarget(object) => {
                for property in &object.properties {
                    match property {
                        AssignmentTargetProperty::AssignmentTargetPropertyIdentifier(short) => {
                            let binding = self.binding_of(&short.binding);
                            self.mutation(
                                binding,
                                span,
                                MutationKind::Reassign,
                                MutationConfidence::Definite,
                                None,
                                at,
                            );
                        }
                        AssignmentTargetProperty::AssignmentTargetPropertyProperty(long) => {
                            let inner = match &long.binding {
                                AssignmentTargetMaybeDefault::AssignmentTargetWithDefault(d) => {
                                    Some(&d.binding)
                                }
                                other => other.as_assignment_target(),
                            };
                            if let Some(inner) = inner {
                                self.target_mutations(inner, span, at);
                            }
                        }
                    }
                }
                if let Some(rest) = &object.rest {
                    self.target_mutations(&rest.target, span, at);
                }
            }
            _ => {}
        }
    }

    fn collect_expressions(&mut self) {
        let nodes = self.semantic.nodes();
        for node in nodes.iter() {
            self.collect_members(node);
            let kind = node.kind();
            // `type X = import("m").Foo` is a type, so it is not a value
            // and `classify` drops it. It is still a module reference.
            if let AstKind::TSImportType(import) = kind {
                if let Some(module) = string_type_specifier(&import.argument) {
                    self.flow.type_imports.push((range_of(import.span), module));
                }
            }
            if let AstKind::ExportAllDeclaration(export) = kind {
                if export.exported.is_some() && !export.export_kind.is_type() {
                    self.flow
                        .namespace_reexports
                        .insert(range_of(export.span), export.source.value.to_string());
                }
            }
            match kind {
                AstKind::ForStatement(_)
                | AstKind::ForInStatement(_)
                | AstKind::ForOfStatement(_)
                | AstKind::WhileStatement(_)
                | AstKind::DoWhileStatement(_) => {
                    self.flow.loops.push(range_of(kind.span()));
                    // `for (x of xs)`, `for ([k, v] of entries)`: the loop rebinds x.
                    let left = match kind {
                        AstKind::ForOfStatement(for_of) => Some(&for_of.left),
                        AstKind::ForInStatement(for_in) => Some(&for_in.left),
                        _ => None,
                    };
                    if let Some(target) = left.and_then(|left| left.as_assignment_target()) {
                        self.target_mutations(target, target.span(), node.id());
                    }
                    continue;
                }
                _ => {}
            }
            let Some((flow_kind, name)) = self.classify(node) else {
                continue;
            };
            let function = self.enclosing_fn(node.id());
            let index = self.describe(kind.span(), flow_kind, name, function);
            self.link_to_parent(node, index);
        }
    }

    fn collect_members(&mut self, node: &AstNode<'a>) {
        use language_core::SymbolKind::{Method, Property};
        let nodes = self.semantic.nodes();
        let (owner, name, key, kind, is_static) = match node.kind() {
            AstKind::StaticMemberExpression(member) => {
                self.record_member_access(
                    &member.object,
                    member.property.name.as_str(),
                    member.property.span,
                    member.span,
                );
                return;
            }
            // `this.#x`: private members are named `#x`, like their keys.
            AstKind::PrivateFieldExpression(member) => {
                let name = format!("#{}", member.field.name);
                self.record_member_access(&member.object, &name, member.field.span, member.span);
                return;
            }
            // `x["m"]`: the same member as `x.m`. A computed name that is
            // not a literal is not known.
            AstKind::ComputedMemberExpression(member) => {
                let Expression::StringLiteral(key) = member.expression.get_inner_expression()
                else {
                    return;
                };
                let object = member.object.get_inner_expression();
                let receiver = self.node(object.span());
                let name = self.intern(key.value.as_str());
                self.flow.member_accesses.push(MemberAccess {
                    name,
                    name_range: range_of(key.span),
                    range: range_of(member.span),
                    receiver,
                });
                return;
            }
            AstKind::MethodDefinition(method)
                if method.kind != MethodDefinitionKind::Constructor =>
            {
                (
                    self.member_class(node.id()),
                    class_key(&method.key),
                    &method.key,
                    Method,
                    method.r#static,
                )
            }
            AstKind::PropertyDefinition(property) => {
                let field = self.class_field(node.id(), property);
                self.record_instance_type(field, property.type_annotation.as_deref());
                (
                    self.member_class(node.id()),
                    class_key(&property.key),
                    &property.key,
                    Property,
                    property.r#static,
                )
            }
            AstKind::AccessorProperty(property) => (
                self.member_class(node.id()),
                class_key(&property.key),
                &property.key,
                Property,
                property.r#static,
            ),
            AstKind::ObjectProperty(property) => {
                let AstKind::ObjectExpression(object) = nodes.parent_kind(node.id()) else {
                    return;
                };
                let kind = if property.method { Method } else { Property };
                let name = property.key.static_name().map(|name| name.to_string());
                (
                    Some(self.node(object.span)),
                    name,
                    &property.key,
                    kind,
                    false,
                )
            }
            AstKind::FormalParameter(parameter) => {
                self.record_binding_type(&parameter.pattern);
                self.record_parameter_property(node.id(), parameter);
                let mut pattern = &parameter.pattern;
                while let BindingPatternKind::AssignmentPattern(assignment) = &pattern.kind {
                    pattern = &assignment.left;
                }
                if !matches!(pattern.kind, BindingPatternKind::BindingIdentifier(_)) {
                    if let AstKind::FormalParameters(parameters) = nodes.parent_kind(node.id()) {
                        if let Some(position) = parameters
                            .items
                            .iter()
                            .position(|p| p.span == parameter.span)
                        {
                            self.parameter_projection(
                                pattern,
                                Some(&[]),
                                position as u32,
                                self.enclosing_fn(node.id()),
                            );
                        }
                    }
                }
                return;
            }
            AstKind::VariableDeclarator(variable) => {
                self.record_binding_type(&variable.id);
                return;
            }
            AstKind::Function(function) => {
                let value = self.node(function.span);
                self.record_instance_type(value, function.return_type.as_deref());
                return;
            }
            AstKind::ArrowFunctionExpression(function) => {
                let value = self.node(function.span);
                self.record_instance_type(value, function.return_type.as_deref());
                return;
            }
            _ => return,
        };
        if let (Some(owner), Some(name)) = (owner, name) {
            let name = self.intern(&name);
            self.flow
                .member_declarations
                .entry(owner)
                .or_default()
                .push(MemberDecl {
                    name,
                    range: range_of(key.span()),
                    kind,
                    is_static,
                });
        }
    }

    fn record_member_access(
        &mut self,
        object: &Expression<'a>,
        name: &str,
        name_span: Span,
        span: Span,
    ) {
        let object = object.get_inner_expression();
        let receiver = self.node(object.span());
        let name = self.intern(name);
        self.flow.member_accesses.push(MemberAccess {
            name,
            name_range: range_of(name_span),
            range: range_of(span),
            receiver,
        });
    }

    /// `constructor(private p: T)` declares the instance member `p`, at the
    /// parameter's name (the same range as its binding node).
    fn record_parameter_property(&mut self, id: NodeId, parameter: &FormalParameter<'a>) {
        if !parameter.has_modifier() {
            return;
        }
        let nodes = self.semantic.nodes();
        let params = nodes.parent_node(id);
        let function = nodes.parent_node(params.id());
        let method = nodes.parent_node(function.id());
        let is_constructor = matches!(
            method.kind(),
            AstKind::MethodDefinition(m) if m.kind == MethodDefinitionKind::Constructor
        );
        if !is_constructor {
            return;
        }
        let Some(ident) = parameter.pattern.get_binding_identifier() else {
            return;
        };
        let Some(binding) = self.binding_for_symbol(ident.symbol_id()) else {
            return;
        };
        let Some(class) = self.member_class(method.id()) else {
            return;
        };
        let range = self.flow.nodes[binding as usize].range;
        let name = self.intern(ident.name.as_str());
        self.flow
            .member_declarations
            .entry(class)
            .or_default()
            .push(MemberDecl {
                name,
                range,
                kind: language_core::SymbolKind::Property,
                is_static: false,
            });
    }

    fn member_class(&mut self, member: NodeId) -> Option<u32> {
        let span = self.semantic.nodes().ancestors(member).find_map(|node| {
            if let AstKind::Class(class) = node.kind() {
                Some(class.span)
            } else {
                None
            }
        })?;
        Some(self.node(span))
    }

    /// Arrows inherit `this`; ordinary functions and object methods don't.
    fn class_this(&mut self, site: NodeId, object: Span) -> Option<(u32, bool)> {
        let nodes = self.semantic.nodes();
        for ancestor in nodes.ancestors(site) {
            let (member, is_static) = match ancestor.kind() {
                AstKind::Function(_) => {
                    let member = nodes.parent_node(ancestor.id());
                    let AstKind::MethodDefinition(method) = member.kind() else {
                        return None;
                    };
                    (member.id(), method.r#static)
                }
                AstKind::PropertyDefinition(field)
                    if field.value.as_ref().is_some_and(|v| {
                        v.span().start <= object.start && object.end <= v.span().end
                    }) =>
                {
                    (ancestor.id(), field.r#static)
                }
                AstKind::StaticBlock(_) => (ancestor.id(), true),
                AstKind::Class(_) => return None,
                _ => continue,
            };
            return Some((self.member_class(member)?, is_static));
        }
        None
    }

    fn record_binding_type(&mut self, pattern: &BindingPattern<'a>) {
        if let Some(binding) = pattern
            .get_binding_identifier()
            .and_then(|id| self.binding_for_symbol(id.symbol_id()))
        {
            self.record_instance_type(binding, pattern.type_annotation.as_deref());
        }
    }

    /// A simple `x: C` names C's instances, not its constructor value.
    fn record_instance_type(&mut self, value: u32, annotation: Option<&TSTypeAnnotation<'a>>) {
        let Some(TSType::TSTypeReference(ty)) = annotation.map(|a| &a.type_annotation) else {
            return;
        };
        let TSTypeName::IdentifierReference(ident) = &ty.type_name else {
            return;
        };
        let scoping = self.semantic.scoping();
        let Some(symbol) = scoping.get_reference(ident.reference_id()).symbol_id() else {
            return;
        };
        if let Some(binding) = self.binding_for_symbol(symbol) {
            if scoping.symbol_flags(symbol).contains(SymbolFlags::Class)
                || self.flow.imports.contains_key(&binding)
            {
                self.flow.instance_types.insert(value, binding);
            }
        }
    }

    /// What a syntax node is in the value-flow graph, recording its calls
    /// and mutations on the way. `None` for nodes that are not values.
    fn classify(&mut self, node: &AstNode<'a>) -> Option<(FlowNodeKind, Option<String>)> {
        let id = node.id();
        Some(match node.kind() {
            AstKind::IdentifierReference(ident) => {
                let reference = self.semantic.scoping().get_reference(ident.reference_id());
                if reference.is_type() && !reference.is_value() {
                    return None;
                }
                let index = self.node(ident.span);
                match self.binding_of(ident) {
                    Some(binding) => {
                        if reference.is_read() {
                            self.edge(binding, index, FlowEdgeKind::Read);
                        }
                        (FlowNodeKind::Reference, Some(ident.name.to_string()))
                    }
                    None => (FlowNodeKind::Global, Some(ident.name.to_string())),
                }
            }
            AstKind::BooleanLiteral(_)
            | AstKind::NullLiteral(_)
            | AstKind::NumericLiteral(_)
            | AstKind::StringLiteral(_)
            | AstKind::BigIntLiteral(_)
            | AstKind::RegExpLiteral(_) => (FlowNodeKind::Literal, None),
            AstKind::TemplateLiteral(template) if template.expressions.is_empty() => {
                (FlowNodeKind::Literal, None)
            }
            AstKind::ThisExpression(this) => {
                if let Some(class) = self.class_this(id, this.span) {
                    let receiver = self.node(this.span);
                    self.flow.class_receivers.insert(receiver, class);
                }
                let nodes = self.semantic.nodes();
                for ancestor in nodes.ancestors(id) {
                    match ancestor.kind() {
                        AstKind::Function(_) => {
                            let function = some(self.fn_by_ast[ancestor.id().index()]);
                            if let Some(function) = function.filter(|_| {
                                !matches!(
                                    nodes.parent_kind(ancestor.id()),
                                    AstKind::MethodDefinition(_)
                                )
                            }) {
                                let node = self.node(this.span);
                                self.flow.explicit_this.insert(node, function);
                            }
                            break;
                        }
                        AstKind::Class(_)
                        | AstKind::StaticBlock(_)
                        | AstKind::PropertyDefinition(_) => break,
                        _ => {}
                    }
                }
                (FlowNodeKind::This, None)
            }
            AstKind::ArrayExpression(_) => (FlowNodeKind::Array, None),
            AstKind::AwaitExpression(awaited) => {
                if let Expression::CallExpression(call) = awaited.argument.get_inner_expression() {
                    if let (
                        Expression::StaticMemberExpression(callee),
                        [Argument::ArrayExpression(array)],
                    ) = (
                        call.callee.get_inner_expression(),
                        call.arguments.as_slice(),
                    ) {
                        if callee.property.name == "all"
                            && self.is_global(callee.object.get_inner_expression(), "Promise")
                            && !call.optional
                        {
                            let tuple = self.node(awaited.span);
                            let mut elements = Vec::new();
                            for element in &array.elements {
                                if matches!(element, ArrayExpressionElement::SpreadElement(_)) {
                                    // Known prefix, but not a complete tuple.
                                    elements.push(None);
                                    break;
                                }
                                elements.push(element.as_expression().map(|e| self.node(e.span())));
                            }
                            self.flow.array_elements.insert(tuple, elements);
                        }
                    }
                }
                (FlowNodeKind::Expression, None)
            }
            AstKind::ObjectExpression(object) => {
                if object
                    .properties
                    .iter()
                    .any(|p| matches!(p, ObjectPropertyKind::SpreadProperty(_)))
                {
                    let parts = object
                        .properties
                        .iter()
                        .map(|property| match property {
                            ObjectPropertyKind::SpreadProperty(part) => {
                                ObjectPart::Spread(self.node(part.argument.span()))
                            }
                            ObjectPropertyKind::ObjectProperty(part) => self.copy_property(part),
                        })
                        .collect();
                    let object = self.node(object.span);
                    self.flow.object_copies.insert(object, parts);
                }
                (FlowNodeKind::Object, None)
            }
            AstKind::ObjectProperty(property) => (
                FlowNodeKind::Expression,
                property.key.static_name().map(|name| name.to_string()),
            ),
            AstKind::StaticMemberExpression(member) => {
                (FlowNodeKind::Member, Some(member.property.name.to_string()))
            }
            AstKind::ComputedMemberExpression(member) => {
                (FlowNodeKind::Member, self.computed_key(member))
            }
            AstKind::PrivateFieldExpression(member) => (
                FlowNodeKind::Member,
                Some(private_name(member.field.name.as_str())),
            ),
            AstKind::CallExpression(call) => {
                let callee = self.record_call(id, call.span, &call.callee, &call.arguments, false);
                (FlowNodeKind::Call, Some(callee))
            }
            AstKind::NewExpression(call) => {
                let callee = self.record_call(id, call.span, &call.callee, &call.arguments, true);
                (FlowNodeKind::Call, Some(callee))
            }
            AstKind::Function(function) => (
                FlowNodeKind::Function,
                function.id.as_ref().map(|id| id.name.to_string()),
            ),
            AstKind::ArrowFunctionExpression(_) => (FlowNodeKind::Function, None),
            AstKind::Class(class) => (
                FlowNodeKind::Class,
                class.id.as_ref().map(|id| id.name.to_string()),
            ),
            AstKind::JSXElement(element) => {
                self.record_jsx(id, element);
                (FlowNodeKind::Jsx, None)
            }
            AstKind::JSXFragment(_) => (FlowNodeKind::Jsx, None),
            AstKind::JSXAttribute(attribute) => {
                let name = match &attribute.name {
                    JSXAttributeName::Identifier(ident) => ident.name.to_string(),
                    JSXAttributeName::NamespacedName(name) => self.text(name.span),
                };
                (FlowNodeKind::JsxAttribute, Some(name))
            }
            AstKind::AssignmentExpression(assignment) => {
                self.record_assignment(id, assignment);
                (FlowNodeKind::Expression, None)
            }
            AstKind::UpdateExpression(update) => {
                let (binding, name) = match &update.argument {
                    SimpleAssignmentTarget::AssignmentTargetIdentifier(ident) => {
                        (self.binding_of(ident), None)
                    }
                    SimpleAssignmentTarget::StaticMemberExpression(member) => (
                        self.root_binding(&member.object),
                        Some(member.property.name.to_string()),
                    ),
                    SimpleAssignmentTarget::ComputedMemberExpression(member) => {
                        (self.root_binding(&member.object), Some("[]".to_string()))
                    }
                    _ => (None, None),
                };
                self.mutation(
                    binding,
                    update.span,
                    MutationKind::Update,
                    MutationConfidence::Definite,
                    name,
                    id,
                );
                (FlowNodeKind::Expression, None)
            }
            AstKind::UnaryExpression(unary) => {
                if unary.operator == UnaryOperator::Delete {
                    let (binding, name) = match unary.argument.get_inner_expression() {
                        Expression::StaticMemberExpression(member) => (
                            self.root_binding(&member.object),
                            Some(member.property.name.to_string()),
                        ),
                        Expression::ComputedMemberExpression(member) => {
                            (self.root_binding(&member.object), None)
                        }
                        _ => (None, None),
                    };
                    self.mutation(
                        binding,
                        unary.span,
                        MutationKind::Delete,
                        MutationConfidence::Definite,
                        name,
                        id,
                    );
                }
                (FlowNodeKind::Expression, None)
            }
            AstKind::SpreadElement(_)
            | AstKind::TaggedTemplateExpression(_)
            | AstKind::TemplateLiteral(_)
            | AstKind::BinaryExpression(_)
            | AstKind::LogicalExpression(_)
            | AstKind::ConditionalExpression(_)
            | AstKind::SequenceExpression(_)
            | AstKind::YieldExpression(_)
            | AstKind::ChainExpression(_)
            | AstKind::ParenthesizedExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::JSXExpressionContainer(_)
            | AstKind::JSXSpreadAttribute(_) => (FlowNodeKind::Expression, None),
            // import("m"): the module's namespace, once it resolves.
            AstKind::ImportExpression(import) => {
                if let Expression::StringLiteral(source) = &import.source {
                    let node = self.node(import.span);
                    self.flow
                        .dynamic_imports
                        .insert(node, source.value.to_string());
                }
                (
                    FlowNodeKind::Expression,
                    Some(self.text(import.source.span())),
                )
            }
            _ => return None,
        })
    }

    fn copy_property(&mut self, property: &ObjectProperty<'a>) -> ObjectPart {
        match property.key.static_name() {
            Some(name) if name != "__proto__" && property.kind == PropertyKind::Init => {
                ObjectPart::Member(self.intern(&name), self.node(property.value.span()))
            }
            _ => ObjectPart::Unknown,
        }
    }

    fn record_call(
        &mut self,
        id: NodeId,
        span: Span,
        callee: &Expression<'a>,
        arguments: &[Argument<'a>],
        is_new: bool,
    ) -> String {
        let call_node = self.node(span);
        if !is_new {
            if let Expression::StaticMemberExpression(member) = callee.get_inner_expression() {
                if member.property.name == "assign"
                    && self.is_global(member.object.get_inner_expression(), "Object")
                    && matches!(arguments.first().and_then(Argument::as_expression).map(Expression::get_inner_expression),
                        Some(Expression::ObjectExpression(target)) if target.properties.is_empty())
                {
                    let parts = arguments[1..]
                        .iter()
                        .map(|arg| match arg {
                            Argument::SpreadElement(spread) => {
                                ObjectPart::Arguments(self.node(spread.argument.span()))
                            }
                            value => value.as_expression().map_or(ObjectPart::Unknown, |value| {
                                ObjectPart::Spread(self.node(value.span()))
                            }),
                        })
                        .collect();
                    self.flow.object_copies.insert(call_node, parts);
                }
            }
            if let Some((source, bind)) = self.bound_entry_map(callee, arguments) {
                let source = match source {
                    EntryMapSource::Namespace(module) => BoundEntriesSource::Namespace(module),
                    EntryMapSource::Object(span) => BoundEntriesSource::Object(self.node(span)),
                };
                let bind = self.node(bind);
                self.flow
                    .bound_entries
                    .insert(call_node, BoundEntries { source, bind });
            }
        }
        if self.is_global(callee, "require") && !is_new {
            let specifier = match arguments.first() {
                Some(Argument::StringLiteral(literal)) => Some(literal.value.to_string()),
                Some(Argument::TemplateLiteral(template)) if template.expressions.is_empty() => {
                    template.quasis.first().map(|q| q.value.raw.to_string())
                }
                _ => None,
            };
            match specifier {
                Some(specifier) => {
                    self.flow.requires.insert(call_node, specifier);
                }
                None => self.skip("commonjs-require-dynamic"),
            }
        }
        // super(...) and super.m(...): resolved against the class's parent.
        match callee.get_inner_expression() {
            Expression::Super(sup) => {
                let node = self.node(sup.span);
                self.flow.super_nodes.insert(node);
            }
            Expression::StaticMemberExpression(member) => {
                if let Expression::Super(sup) = &member.object {
                    let node = self.node(sup.span);
                    self.flow.super_nodes.insert(node);
                }
            }
            _ => {}
        }
        let callee_fact = match callee.get_inner_expression() {
            Expression::StaticMemberExpression(member) if !is_new => {
                let object = self.node(member.object.span());
                self.edge(object, call_node, FlowEdgeKind::Receiver);

                let name = member.property.name.as_str();
                self.apply_model(name, object, arguments, call_node);
                if !PURE_METHODS.contains(&name) {
                    let confidence = if MUTATING_METHODS.contains(&name) {
                        MutationConfidence::Likely
                    } else {
                        MutationConfidence::Maybe
                    };
                    let binding = self.root_binding(&member.object);
                    self.mutation(
                        binding,
                        span,
                        MutationKind::MethodCall,
                        confidence,
                        Some(name.to_string()),
                        id,
                    );
                }
                CalleeFact::Member {
                    object,
                    property: self.intern(name),
                }
            }
            // `this.#method()`.
            Expression::PrivateFieldExpression(member) if !is_new => {
                let object = self.node(member.object.span());
                self.edge(object, call_node, FlowEdgeKind::Receiver);
                CalleeFact::Member {
                    object,
                    property: self.intern(&private_name(member.field.name.as_str())),
                }
            }
            // `o["m"]()`: a method call with a known name.
            Expression::ComputedMemberExpression(member) if !is_new => {
                if let Some(name) = self.computed_key(member) {
                    let object = self.node(member.object.span());
                    self.edge(object, call_node, FlowEdgeKind::Receiver);
                    CalleeFact::Member {
                        object,
                        property: self.intern(&name),
                    }
                } else {
                    CalleeFact::Node(self.node(member.span))
                }
            }
            other => CalleeFact::Node(self.node(other.span())),
        };

        let mut args = Vec::with_capacity(arguments.len());
        let spread = arguments
            .iter()
            .any(|argument| matches!(argument, Argument::SpreadElement(_)));
        let arg_names: Box<[Option<Name>]> = if spread {
            arguments
                .iter()
                .map(|argument| {
                    matches!(argument, Argument::SpreadElement(_)).then(|| self.intern("..."))
                })
                .collect()
        } else {
            Box::default()
        };
        if !spread && !is_new {
            self.inline_callback_parameters(arguments);
        }
        for argument in arguments {
            let arg_node = self.node(argument.span());
            args.push(arg_node);
            if let Some(truthy) = argument.as_expression().and_then(argument_truthiness) {
                self.flow.argument_truthiness.insert(arg_node, truthy);
            }
            let expression = match argument {
                Argument::SpreadElement(spread) => Some(&spread.argument),
                other => other.as_expression(),
            };
            // A callee with no summary may change any object it is handed.
            if let Some(Expression::Identifier(ident)) =
                expression.map(|e| e.get_inner_expression())
            {
                let binding = self.binding_of(ident);
                self.mutation(
                    binding,
                    span,
                    MutationKind::Escape,
                    MutationConfidence::Maybe,
                    None,
                    id,
                );
            }
        }

        if !spread
            && matches!(&callee_fact, CalleeFact::Member { property, .. } if &**property == "apply")
        {
            let array = arguments.get(1).and_then(Argument::as_expression);
            let elements = match array.map(Expression::get_inner_expression) {
                Some(Expression::ArrayExpression(array)) => array
                    .elements
                    .iter()
                    .map(|element| element.as_expression().map(|e| self.node(e.span())))
                    .collect::<Option<Vec<_>>>(),
                // A missing or nullish list supplies no positional arguments.
                None | Some(Expression::NullLiteral(_)) => Some(Vec::new()),
                _ => None,
            };
            if let Some(elements) = elements {
                for &element in &elements {
                    self.edge(element, call_node, FlowEdgeKind::Argument);
                }
                self.flow
                    .apply_arguments
                    .insert(range_of(span), elements.into_boxed_slice());
            }
        }

        let function = self.enclosing_fn(id);
        let callee_text = self.text(callee.span());
        let callee_name = self.intern(&callee_text);
        self.flow
            .call_by_node
            .insert(call_node, self.flow.calls.len() as u32);
        self.flow.calls.push(CallFact {
            range: range_of(span),
            function,
            callee: callee_fact,
            callee_text: callee_name,
            args: args.into_boxed_slice(),
            arg_names,
            is_new,
            is_jsx: false,
        });
        callee_text
    }

    fn inline_callback_parameters(&mut self, arguments: &[Argument<'a>]) {
        let call = self.flow.calls.len() as u32;
        for (position, arg) in arguments.iter().enumerate() {
            // Peel only parentheses, not assertions that provide their own
            // contextual type for the function.
            let Some(mut expr) = arg.as_expression() else {
                continue;
            };
            while let Expression::ParenthesizedExpression(paren) = expr {
                expr = &paren.expression;
            }
            let params = match expr {
                Expression::ArrowFunctionExpression(arrow) => &arrow.params,
                Expression::FunctionExpression(function) => &function.params,
                _ => continue,
            };
            for param in &params.items {
                let BindingPatternKind::BindingIdentifier(id) = &param.pattern.kind else {
                    continue;
                };
                if param.pattern.type_annotation.is_none() {
                    if let Some(binding) = self.binding_for_symbol(id.symbol_id()) {
                        self.flow
                            .callback_parameters
                            .insert(binding, (call, position));
                    }
                }
            }
        }
    }

    /// Recognize a key-preserving transformation of a namespace or object.
    /// Check bindings, not spelling: shadowed Object or substituted keys
    /// and values are not the builtins and pair we model.
    fn bound_entry_map(
        &self,
        callee: &Expression<'a>,
        arguments: &[Argument<'a>],
    ) -> Option<(EntryMapSource, Span)> {
        fn member<'b, 'a>(expr: &'b Expression<'a>, property: &str) -> Option<&'b Expression<'a>> {
            let Expression::StaticMemberExpression(member) = expr.get_inner_expression() else {
                return None;
            };
            (!member.optional && member.property.name == property).then_some(&member.object)
        }
        fn only<'b, 'a>(args: &'b [Argument<'a>]) -> Option<&'b Expression<'a>> {
            let [arg] = args else { return None };
            Some(arg.as_expression()?.get_inner_expression())
        }
        if !self.is_global(member(callee, "fromEntries")?, "Object") {
            return None;
        }
        let Expression::CallExpression(map) = only(arguments)? else {
            return None;
        };
        let Expression::CallExpression(entries) =
            member(&map.callee, "map")?.get_inner_expression()
        else {
            return None;
        };
        if map.optional
            || entries.optional
            || !self.is_global(member(&entries.callee, "entries")?, "Object")
        {
            return None;
        }
        let source = self.entry_map_source(only(&entries.arguments)?)?;
        let Expression::ArrowFunctionExpression(arrow) = only(&map.arguments)? else {
            return None;
        };
        let [param] = &arrow.params.items[..] else {
            return None;
        };
        let BindingPatternKind::ArrayPattern(pair) = &param.pattern.kind else {
            return None;
        };
        let [Some(key), Some(value)] = &pair.elements[..] else {
            return None;
        };
        let (
            BindingPatternKind::BindingIdentifier(key),
            BindingPatternKind::BindingIdentifier(value),
        ) = (&key.kind, &value.kind)
        else {
            return None;
        };
        let [Statement::ExpressionStatement(body)] = &arrow.body.statements[..] else {
            return None;
        };
        let Expression::ArrayExpression(tuple) = body.expression.get_inner_expression() else {
            return None;
        };
        let [key_expr, value_expr] = &tuple.elements[..] else {
            return None;
        };
        let Expression::Identifier(key_expr) = key_expr.as_expression()?.get_inner_expression()
        else {
            return None;
        };
        let Expression::CallExpression(bind) = value_expr.as_expression()?.get_inner_expression()
        else {
            return None;
        };
        let Expression::Identifier(value_expr) =
            member(&bind.callee, "bind")?.get_inner_expression()
        else {
            return None;
        };
        if !arrow.expression
            || arrow.r#async
            || bind.optional
            || pair.rest.is_some()
            || arrow.params.rest.is_some()
            || self.binding_of(key_expr)? != self.binding_for_symbol(key.symbol_id())?
            || self.binding_of(value_expr)? != self.binding_for_symbol(value.symbol_id())?
        {
            return None;
        }
        Some((source, bind.span))
    }

    fn entry_map_source(&self, expr: &Expression<'a>) -> Option<EntryMapSource> {
        let object = match expr {
            Expression::Identifier(ident) => {
                let binding = self.binding_of(ident)?;
                if let Some(import) = self.flow.imports.get(&binding) {
                    return import
                        .namespace
                        .then(|| EntryMapSource::Namespace(import.module.clone()));
                }
                let scoping = self.semantic.scoping();
                let reference = ident.reference_id();
                let symbol = scoping.get_reference(reference).symbol_id()?;
                // A whole-object escape or property store could change which
                // entries the builtin sees. Model a one-use local allocation,
                // not a general object snapshot.
                if scoping.get_resolved_reference_ids(symbol) != [reference] {
                    return None;
                }
                let nodes = self.semantic.nodes();
                let decl = scoping.symbol_declaration(symbol);
                let AstKind::VariableDeclarator(var) = nodes.kind(decl) else {
                    return None;
                };
                if !var
                    .id
                    .get_binding_identifier()
                    .is_some_and(|id| id.symbol_id() == symbol)
                    || nodes.ancestors(decl).any(|node| {
                        matches!(
                            node.kind(),
                            AstKind::ExportNamedDeclaration(_)
                                | AstKind::ExportDefaultDeclaration(_)
                        )
                    })
                {
                    return None;
                }
                var.init.as_ref()?.get_inner_expression()
            }
            other => other,
        };
        let Expression::ObjectExpression(object) = object else {
            return None;
        };
        // Entries are own enumerable data properties. Do not guess through
        // accessors, spreads, computed keys or a prototype initializer.
        object
            .properties
            .iter()
            .all(|property| {
                let ObjectPropertyKind::ObjectProperty(property) = property else {
                    return false;
                };
                !property.computed
                    && property.kind == PropertyKind::Init
                    && property
                        .key
                        .static_name()
                        .is_some_and(|key| key != "__proto__")
            })
            .then_some(EntryMapSource::Object(object.span))
    }

    fn iterated_object_values(&self, expr: &Expression<'a>) -> Option<Span> {
        let Expression::CallExpression(call) = expr.get_inner_expression() else {
            return None;
        };
        let Expression::StaticMemberExpression(method) = call.callee.get_inner_expression() else {
            return None;
        };
        let [arg] = &call.arguments[..] else {
            return None;
        };
        let source = arg.as_expression()?.get_inner_expression();
        if call.optional
            || method.optional
            || method.property.name != "values"
            || !self.is_global(&method.object, "Object")
        {
            return None;
        }
        // Start with closed sources; an object handed to arbitrary code
        // need not have the same own enumerable properties at iteration.
        self.entry_map_source(source)?;
        Some(source.span())
    }

    /// `<Component />` calls `Component`.
    fn record_jsx(&mut self, id: NodeId, element: &JSXElement<'a>) {
        let (callee, callee_text) = match &element.opening_element.name {
            JSXElementName::IdentifierReference(ident) => (
                CalleeFact::Node(self.node(ident.span)),
                ident.name.to_string(),
            ),
            // `<Tabs.Trigger>`: a method-style lookup on the object.
            JSXElementName::MemberExpression(member) => {
                let text = self.text(member.span);
                match &member.object {
                    JSXMemberExpressionObject::IdentifierReference(object) => (
                        CalleeFact::Member {
                            object: self.node(object.span),
                            property: self.intern(&member.property.name),
                        },
                        text,
                    ),
                    // `<A.B.C>`: reported, not resolved.
                    _ => (CalleeFact::Node(self.node(member.span)), text),
                }
            }
            // `<div>`, `<svg:path>`, `<this.X>`: not a component call.
            _ => return,
        };
        let call_node = self.node(element.span);
        let function = self.enclosing_fn(id);
        self.flow
            .call_by_node
            .insert(call_node, self.flow.calls.len() as u32);
        let callee_text = self.intern(&callee_text);
        self.flow.calls.push(CallFact {
            range: range_of(element.span),
            function,
            callee,
            callee_text,
            args: Box::default(),
            arg_names: Box::default(),
            is_new: false,
            is_jsx: true,
        });
    }

    fn record_assignment(&mut self, id: NodeId, assignment: &AssignmentExpression<'a>) {
        let (binding, kind, name) = match &assignment.left {
            AssignmentTarget::AssignmentTargetIdentifier(ident) => {
                (self.binding_of(ident), MutationKind::Reassign, None)
            }
            AssignmentTarget::StaticMemberExpression(member) => (
                self.root_binding(&member.object),
                MutationKind::PropertyWrite,
                Some(member.property.name.to_string()),
            ),
            AssignmentTarget::ComputedMemberExpression(member) => (
                self.root_binding(&member.object),
                MutationKind::PropertyWrite,
                member.static_property_name().map(|name| name.to_string()),
            ),
            AssignmentTarget::PrivateFieldExpression(member) => (
                self.root_binding(&member.object),
                MutationKind::PropertyWrite,
                Some(private_name(member.field.name.as_str())),
            ),
            AssignmentTarget::ArrayAssignmentTarget(_)
            | AssignmentTarget::ObjectAssignmentTarget(_) => {
                self.target_mutations(&assignment.left, assignment.span, id);
                return;
            }
            _ => (None, MutationKind::Reassign, None),
        };
        self.mutation(
            binding,
            assignment.span,
            kind,
            MutationConfidence::Definite,
            name,
            id,
        );
    }

    /// The edge from a value to the expression, binding or sink that takes it.
    fn link_to_parent(&mut self, node: &AstNode<'a>, index: u32) {
        let nodes = self.semantic.nodes();
        let id = node.id();
        let span = node.kind().span();
        let parent = nodes.parent_node(id);
        if parent.id() == id {
            return;
        }
        match parent.kind() {
            AstKind::VariableDeclarator(declarator) => {
                if declarator.init.as_ref().is_some_and(|i| i.span() == span) {
                    self.bind_pattern(&declarator.id, index, FlowEdgeKind::Assign);
                }
            }
            AstKind::AssignmentPattern(pattern) => {
                if pattern.right.span() == span {
                    self.bind_pattern(&pattern.left, index, FlowEdgeKind::Assign);
                }
            }
            AstKind::AssignmentExpression(assignment) => {
                if assignment.right.span() != span {
                    return;
                }
                let whole = self.node(assignment.span);
                self.edge(index, whole, FlowEdgeKind::Alias);
                self.bind_target(&assignment.left, index, FlowEdgeKind::Assign);
                if assignment.operator == AssignmentOperator::Assign {
                    if let Some(export) = self.commonjs_export(&assignment.left) {
                        self.flow.commonjs_exports.push((export, index));
                    }
                }
            }
            AstKind::CallExpression(call) => {
                if call.callee.span() != span {
                    let whole = self.node(call.span);
                    self.edge(index, whole, FlowEdgeKind::Argument);
                }
            }
            AstKind::NewExpression(call) => {
                if call.callee.span() != span {
                    let whole = self.node(call.span);
                    self.edge(index, whole, FlowEdgeKind::Argument);
                }
            }
            AstKind::TaggedTemplateExpression(tagged) => {
                if tagged.quasi.span == span {
                    let whole = self.node(tagged.span);
                    self.edge(index, whole, FlowEdgeKind::Argument);
                }
            }
            AstKind::StaticMemberExpression(member) => {
                if member.object.span() == span {
                    let whole = self.node(member.span);
                    self.edge(index, whole, FlowEdgeKind::Property);
                }
            }
            AstKind::PrivateFieldExpression(member) => {
                if member.object.span() == span {
                    let whole = self.node(member.span);
                    self.edge(index, whole, FlowEdgeKind::Property);
                }
            }
            AstKind::ComputedMemberExpression(member) => {
                if member.object.span() == span {
                    let whole = self.node(member.span);
                    let via = if self.computed_key(member)
                        .is_some_and(|name| name.parse::<u32>().is_err())
                    {
                        FlowEdgeKind::Property
                    } else {
                        FlowEdgeKind::Element
                    };
                    self.edge(index, whole, via);
                }
            }
            AstKind::SpreadElement(_)
            | AstKind::ParenthesizedExpression(_)
            | AstKind::ChainExpression(_)
            | AstKind::TSAsExpression(_)
            | AstKind::TSSatisfiesExpression(_)
            | AstKind::TSNonNullExpression(_)
            | AstKind::TSTypeAssertion(_)
            | AstKind::LogicalExpression(_)
            | AstKind::JSXExpressionContainer(_)
            | AstKind::JSXSpreadAttribute(_) => {
                let whole = self.node(parent.kind().span());
                self.edge(index, whole, FlowEdgeKind::Alias);
            }
            AstKind::ConditionalExpression(conditional) => {
                if conditional.test.span() != span {
                    let whole = self.node(conditional.span);
                    self.edge(index, whole, FlowEdgeKind::Alias);
                }
            }
            AstKind::SequenceExpression(sequence) => {
                if sequence
                    .expressions
                    .last()
                    .is_some_and(|e| e.span() == span)
                {
                    let whole = self.node(sequence.span);
                    self.edge(index, whole, FlowEdgeKind::Alias);
                }
            }
            AstKind::BinaryExpression(_)
            | AstKind::UnaryExpression(_)
            | AstKind::TemplateLiteral(_)
            | AstKind::AwaitExpression(_) => {
                let whole = self.node(parent.kind().span());
                self.edge(index, whole, FlowEdgeKind::Derive);
            }
            AstKind::YieldExpression(_) => {
                let whole = self.node(parent.kind().span());
                self.edge(index, whole, FlowEdgeKind::Derive);
                // A generator's yielded values come out through its result.
                self.link_return(parent.id(), index);
            }
            AstKind::ArrayExpression(array) => {
                let whole = self.node(array.span);
                self.edge(index, whole, FlowEdgeKind::Capture);
                // `[read, write]`: element positions, up to the first spread.
                let position = array
                    .elements
                    .iter()
                    .take_while(|e| !matches!(e, ArrayExpressionElement::SpreadElement(_)))
                    .position(|e| e.span() == span);
                if let Some(position) = position {
                    let elements = self.flow.array_elements.entry(whole).or_default();
                    if elements.len() <= position {
                        elements.resize(position + 1, None);
                    }
                    elements[position] = Some(index);
                }
            }
            AstKind::ObjectProperty(property) => {
                if property.value.span() == span {
                    let whole = self.node(property.span);
                    self.edge(index, whole, FlowEdgeKind::Alias);
                }
            }
            AstKind::ObjectExpression(object) => {
                let whole = self.node(object.span);
                self.edge(index, whole, FlowEdgeKind::Capture);
                if let AstKind::ObjectProperty(property) = node.kind() {
                    if let Some(name) = property.key.static_name() {
                        let value = self.node(property.value.span());
                        let name = self.intern(&name);
                        self.flow
                            .object_members
                            .entry(whole)
                            .or_default()
                            .push((name, value));
                    } else {
                        self.flow.open_objects.insert(whole);
                    }
                } else if matches!(node.kind(), AstKind::SpreadElement(_)) {
                    self.flow.open_objects.insert(whole);
                }
            }
            AstKind::ReturnStatement(_) => self.link_return(id, index),
            AstKind::ExpressionStatement(_) => {
                // `(x) => x + 1`: the body expression is the return value.
                let statement = parent.id();
                let body = nodes.parent_node(statement);
                if let (AstKind::FunctionBody(_), AstKind::ArrowFunctionExpression(arrow)) =
                    (body.kind(), nodes.parent_kind(body.id()))
                {
                    if arrow.expression {
                        self.link_return(statement, index);
                    }
                }
            }
            AstKind::JSXAttribute(attribute) => {
                let whole = self.node(attribute.span);
                self.edge(index, whole, FlowEdgeKind::JsxAttribute);
            }
            // `class C { items = []; }`: the value is stored in the field.
            AstKind::PropertyDefinition(property)
                if property.value.as_ref().is_some_and(|v| v.span() == span) =>
            {
                let field = self.class_field(parent.id(), property);
                self.edge(index, field, FlowEdgeKind::Store);
            }
            AstKind::JSXOpeningElement(_) => {
                if matches!(
                    node.kind(),
                    AstKind::JSXAttribute(_) | AstKind::JSXSpreadAttribute(_)
                ) {
                    let element = nodes.parent_kind(parent.id()).span();
                    let whole = self.node(element);
                    self.edge(index, whole, FlowEdgeKind::JsxAttribute);
                }
            }
            AstKind::JSXElement(_) | AstKind::JSXFragment(_) => {
                let whole = self.node(parent.kind().span());
                self.edge(index, whole, FlowEdgeKind::JsxChild);
            }
            AstKind::ForOfStatement(for_of) if for_of.right.span() == span => {
                if let Some(source) = self.iterated_object_values(&for_of.right) {
                    let source = self.node(source);
                    // Key this by the expression that supplies the bindings,
                    // not the underlying call when the right is parenthesized.
                    self.flow.iterated_object_values.insert(index, source);
                }
                if let ForStatementLeft::VariableDeclaration(declaration) = &for_of.left {
                    for declarator in &declaration.declarations {
                        self.bind_pattern(&declarator.id, index, FlowEdgeKind::Element);
                    }
                } else if let Some(target) = for_of.left.as_assignment_target() {
                    self.bind_target(target, index, FlowEdgeKind::Element);
                }
            }
            // Positions where a value is used for control, or that are a
            // name rather than a value: nothing flows on.
            AstKind::IfStatement(_)
            | AstKind::WhileStatement(_)
            | AstKind::DoWhileStatement(_)
            | AstKind::ForStatement(_)
            | AstKind::ForInStatement(_)
            | AstKind::ForOfStatement(_)
            | AstKind::SwitchStatement(_)
            | AstKind::SwitchCase(_)
            | AstKind::ThrowStatement(_)
            | AstKind::FormalParameters(_)
            | AstKind::FormalParameter(_)
            | AstKind::Decorator(_)
            | AstKind::ImportExpression(_)
            | AstKind::Program(_)
            | AstKind::FunctionBody(_)
            | AstKind::BlockStatement(_)
            | AstKind::UpdateExpression(_)
            | AstKind::MethodDefinition(_)
            | AstKind::ImportDeclaration(_)
            | AstKind::ImportAttribute(_)
            | AstKind::ExportNamedDeclaration(_)
            | AstKind::ExportAllDeclaration(_)
            | AstKind::ExportSpecifier(_)
            | AstKind::ExportDefaultDeclaration(_)
            | AstKind::Directive(_)
            | AstKind::JSXMemberExpression(_)
            | AstKind::JSXClosingElement(_)
            // Assignment patterns are linked from the assignment.
            | AstKind::ArrayAssignmentTarget(_)
            | AstKind::ObjectAssignmentTarget(_)
            | AstKind::AssignmentTargetWithDefault(_)
            | AstKind::AssignmentTargetPropertyIdentifier(_)
            | AstKind::AssignmentTargetPropertyProperty(_)
            | AstKind::AssignmentTargetRest(_) => {}
            AstKind::Class(class)
                if class.super_class.as_ref().is_some_and(|s| s.span() == span) =>
            {
                let class_node = self.node(class.span);
                self.flow.class_extends.insert(class_node, index);
            }
            other => {
                let what = format!("{:?}", other.ty());
                // Type-level positions carry no values.
                if !what.starts_with("TS") {
                    self.skip(format!("value-in:{what}"));
                }
            }
        }
    }

    /// What an assignment target exports, for CommonJS: `module.exports`
    /// (Some(None)), `exports.f` or `module.exports.f` (Some(Some("f"))).
    fn commonjs_export(&self, target: &AssignmentTarget<'a>) -> Option<Option<String>> {
        let AssignmentTarget::StaticMemberExpression(member) = target else {
            return None;
        };
        let is_module_exports = |expr: &Expression<'a>| {
            matches!(expr.get_inner_expression(), Expression::StaticMemberExpression(inner)
                if inner.property.name == "exports" && self.is_global(&inner.object, "module"))
        };
        if member.property.name == "exports" && self.is_global(&member.object, "module") {
            return Some(None);
        }
        if self.is_global(&member.object, "exports") || is_module_exports(&member.object) {
            return Some(Some(member.property.name.to_string()));
        }
        None
    }

    /// The node for a class field, registered on its class.
    fn class_field(&mut self, id: NodeId, property: &PropertyDefinition<'a>) -> u32 {
        let name = class_key(&property.key);
        let function = self.enclosing_fn(id);
        let field = self.describe(property.span, FlowNodeKind::Member, name.clone(), function);
        let class_span = self
            .semantic
            .nodes()
            .ancestors(id)
            .find_map(|a| match a.kind() {
                AstKind::Class(class) => Some(class.span),
                _ => None,
            });
        if let (Some(class_span), Some(name)) = (class_span, name) {
            let class_node = self.node(class_span);
            let name = self.intern(&name);
            let fields = self.flow.class_fields.entry(class_node).or_default();
            if !fields.iter().any(|(_, node)| *node == field) {
                fields.push((name, field));
            }
        }
        field
    }

    fn link_return(&mut self, from: NodeId, index: u32) {
        if let Some(function) = self.enclosing_fn(from) {
            let function_node = self.flow.functions[function as usize].node;
            self.edge(index, function_node, FlowEdgeKind::Return);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow(source: &str) -> FileFlow {
        build_file_flow(Path::new("test.jsx"), source).unwrap()
    }

    fn node_at(flow: &FileFlow, source: &str, needle: &str) -> u32 {
        let start = source.find(needle).unwrap() as u32;
        flow.exact(ByteRange::new(start, start + needle.len() as u32))
            .unwrap_or_else(|| panic!("no flow node for {needle}"))
    }

    #[test]
    fn initializer_flows_into_binding_and_reads() {
        let source = "const a = input.value;\nsend(a);";
        let flow = flow(source);
        let member = node_at(&flow, source, "input.value");
        let binding = flow.out_edges[member as usize][0];
        assert_eq!(binding.1, FlowEdgeKind::Assign);
        assert!(flow.nodes[binding.0 as usize].binding);
        let read = flow.out_edges[binding.0 as usize][0];
        assert_eq!(read.1, FlowEdgeKind::Read);
        let call = flow.out_edges[read.0 as usize][0];
        assert_eq!(call.1, FlowEdgeKind::Argument);
        assert_eq!(flow.nodes[call.0 as usize].kind, FlowNodeKind::Call);
    }

    #[test]
    fn parameters_and_returns_are_recorded() {
        let source = "function pick(first, second) { return second; }";
        let flow = flow(source);
        let second = flow
            .nodes
            .iter()
            .find(|n| n.binding && n.name.as_deref() == Some("second"))
            .unwrap();
        assert_eq!(second.kind, FlowNodeKind::Parameter);
        assert_eq!(second.index, Some(1));
        let function = &flow.functions[0];
        assert_eq!(function.name.as_deref(), Some("pick"));
        assert!(flow.in_edges[function.node as usize]
            .iter()
            .any(|(_, kind)| *kind == FlowEdgeKind::Return));
    }

    #[test]
    fn guarded_returns_ignore_functions_with_an_arguments_alias() {
        let plain = "function pick(enabled) { return enabled ? yes : no; }";
        let plain_flow = flow(plain);
        assert!(plain_flow
            .guarded_returns
            .contains_key(&plain_flow.functions[0].node));

        for aliased in [
            "function pick(enabled) { const write = (arguments[0] = true); return enabled ? yes : no; }",
            "function pick(enabled) { var arguments; const write = (arguments[0] = true); return enabled ? yes : no; }",
            "function pick(enabled) { const write = (() => { arguments[0] = true; })(); return enabled ? yes : no; }",
        ] {
            let aliased_flow = flow(aliased);
            assert!(aliased_flow.guarded_returns.is_empty(), "{aliased}");
            assert!(
                aliased_flow.in_edges[aliased_flow.functions[0].node as usize]
                    .iter()
                    .any(|(_, kind)| *kind == FlowEdgeKind::Return)
            );
        }

        // Another function's `arguments` doesn't disable this one's guard.
        let mixed = "function pick(enabled) { return enabled ? yes : no; }\nfunction other(x) { const write = (arguments[0] = true); return x ? yes : no; }";
        let mixed_flow = flow(mixed);
        assert!(mixed_flow
            .guarded_returns
            .contains_key(&mixed_flow.functions[0].node));
        assert_eq!(mixed_flow.guarded_returns.len(), 1);
    }

    #[test]
    fn dropped_facts_come_back_the_same() {
        let first = "const a = input.value;\nsend(a);\nfunction f(x) { return x + 1; }";
        let second = "export const g = (y) => y.map((z) => z * 2);";
        let cache = FlowCache::with_budget(1);
        let content = |text: &str| -> Arc<str> { text.into() };
        let a = cache
            .get_or_build(Path::new("a.js"), 1, || Some(content(first)))
            .unwrap();
        // Over budget: storing b drops a, never the facts just stored.
        cache
            .get_or_build(Path::new("b.js"), 2, || Some(content(second)))
            .unwrap();
        assert!(!cache.has(Path::new("a.js"), 1));
        assert!(cache.has(Path::new("b.js"), 2));
        let again = cache
            .get_or_build(Path::new("a.js"), 1, || Some(content(first)))
            .unwrap();
        assert!(!Arc::ptr_eq(&a, &again));
        assert_eq!(format!("{:?}", a.nodes), format!("{:?}", again.nodes));
        assert_eq!(format!("{:?}", a.calls), format!("{:?}", again.calls));
        assert_eq!(a.in_edges.edge_count(), again.in_edges.edge_count());
        for node in 0..a.nodes.len() {
            assert_eq!(a.in_edges[node], again.in_edges[node]);
            assert_eq!(a.out_edges[node], again.out_edges[node]);
        }
    }

    #[test]
    fn mutations_are_classified() {
        let source = "let list = [];\nlist.push(1);\nlist = [];\nlist.length = 0;\nlist.map(x => x);\nsave(list);";
        let flow = flow(source);
        let kinds: Vec<_> = flow
            .mutations
            .iter()
            .map(|m| (m.kind, m.confidence))
            .collect();
        assert_eq!(
            kinds,
            vec![
                (MutationKind::MethodCall, MutationConfidence::Likely),
                (MutationKind::Reassign, MutationConfidence::Definite),
                (MutationKind::PropertyWrite, MutationConfidence::Definite),
                (MutationKind::Escape, MutationConfidence::Maybe),
            ]
        );
    }

    /// Cost of the facts on a real tree. Run with
    /// `DATAFLOW_BENCH_DIR=/path/to/repo cargo test --release -p language-javascript bench_flow_facts -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn bench_flow_facts() {
        let Ok(dir) = std::env::var("DATAFLOW_BENCH_DIR") else {
            return;
        };
        let mut files = Vec::new();
        for entry in ignore::WalkBuilder::new(&dir).build().flatten() {
            let path = entry.path();
            let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if path.is_file() && matches!(extension, "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs") {
                if let Ok(content) = std::fs::read_to_string(path) {
                    files.push((path.to_path_buf(), content));
                }
            }
        }
        let bytes: usize = files.iter().map(|(_, content)| content.len()).sum();

        let started = std::time::Instant::now();
        let symbols = files
            .iter()
            .filter(|(path, content)| crate::oxc_adapter::parse_and_analyze(path, content).is_ok())
            .count();
        let symbols_time = started.elapsed();

        let started = std::time::Instant::now();
        let (mut parsed, mut nodes, mut edges, mut functions, mut calls) = (0, 0, 0, 0, 0);
        for (path, content) in &files {
            if let Ok(flow) = build_file_flow(path, content) {
                parsed += 1;
                nodes += flow.nodes.len();
                edges += flow.out_edges.edge_count();
                functions += flow.functions.len();
                calls += flow.calls.len();
            }
        }
        let flow_time = started.elapsed();

        println!(
            "{} files, {:.1} MB: symbols {symbols} files in {symbols_time:?}; flow facts {parsed} files in {flow_time:?}; {nodes} nodes, {edges} edges, {functions} functions, {calls} calls",
            files.len(),
            bytes as f64 / 1e6,
        );
    }

    fn sources(flow: &FileFlow, node: u32) -> Vec<(FlowEdgeKind, String)> {
        flow.in_edges[node as usize]
            .iter()
            .map(|(from, kind)| {
                let n = &flow.nodes[*from as usize];
                (
                    *kind,
                    n.name
                        .as_deref()
                        .map_or_else(|| n.kind.as_str().to_string(), str::to_string),
                )
            })
            .collect()
    }

    fn binding(flow: &FileFlow, name: &str) -> u32 {
        flow.nodes
            .iter()
            .position(|n| n.binding && n.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no binding {name}")) as u32
    }

    #[test]
    fn overloads_resolve_to_the_implementation() {
        let source = "export function pick(a: string): string;\nexport function pick(a: number): number;\nexport function pick(a: any) { return a; }\ndeclare function ambient(): void;";
        let flow = build_file_flow(Path::new("test.ts"), source).unwrap();
        let names: Vec<_> = flow.functions.iter().map(|f| f.name.as_deref()).collect();
        assert_eq!(
            names,
            [Some("pick")],
            "only the implementation is a function"
        );
        let implementation = flow.functions[0].node;
        let pick = binding(&flow, "pick");
        assert_eq!(
            flow.in_edges[pick as usize].to_vec(),
            [(implementation, FlowEdgeKind::Assign)]
        );
    }

    #[test]
    fn destructuring_assignment_targets() {
        let source = "let a, b, c, d, rest;\n[a, [b] = fallback] = pair();\n({ c, x: d = 5, ...rest } = obj);\n[o.p, this.q] = vals;\nfor ([a] of entries) {}";
        let flow = flow(source);
        let a = sources(&flow, binding(&flow, "a"));
        assert!(
            a.contains(&(FlowEdgeKind::Element, "pair".to_string())),
            "{a:?}"
        );
        assert!(
            a.contains(&(FlowEdgeKind::Element, "entries".to_string())),
            "{a:?}"
        );
        let b = sources(&flow, binding(&flow, "b"));
        assert!(
            b.contains(&(FlowEdgeKind::Element, "pair".to_string())),
            "{b:?}"
        );
        assert!(
            b.contains(&(FlowEdgeKind::Element, "fallback".to_string())),
            "{b:?}"
        );
        let c = sources(&flow, binding(&flow, "c"));
        assert_eq!(c, [(FlowEdgeKind::Property, "obj".to_string())]);
        let d = sources(&flow, binding(&flow, "d"));
        assert!(
            d.contains(&(FlowEdgeKind::Property, "obj".to_string())),
            "{d:?}"
        );
        assert!(
            d.contains(&(FlowEdgeKind::Assign, "literal".to_string())),
            "{d:?}"
        );
        let rest = sources(&flow, binding(&flow, "rest"));
        assert_eq!(rest, [(FlowEdgeKind::Capture, "obj".to_string())]);
        let vals = node_at(&flow, source, "vals");
        let stores: Vec<_> = flow.out_edges[vals as usize]
            .iter()
            .filter(|(_, kind)| *kind == FlowEdgeKind::Store)
            .map(|(to, _)| flow.nodes[*to as usize].name.as_deref().unwrap())
            .collect();
        assert_eq!(stores, ["p", "q"]);
        let rebinds = flow
            .mutations
            .iter()
            .filter(|m| m.kind == MutationKind::Reassign)
            .count();
        // a, b, c, d, rest, and a again in the loop.
        assert_eq!(rebinds, 6);
        assert!(flow.skipped.is_empty(), "{:?}", flow.skipped);
    }

    #[test]
    fn property_assignment_is_remembered_on_the_binding() {
        let source = "const JWT = {};\nconst a = { b: {} };\nJWT.sign = function (payload, key) { return key; };\nJWT[\"verify\"] = verify;\na.b.sign = other;\n";
        let flow = flow(source);
        let jwt = binding(&flow, "JWT");
        let names: Vec<&str> = flow.binding_stores[&jwt]
            .iter()
            .map(|(name, _)| &**name)
            .collect();
        assert_eq!(names, ["sign", "verify"]);
        // `a.b.sign` is a store into b, not a method of a.
        assert!(!flow.binding_stores.contains_key(&binding(&flow, "a")));
    }

    #[test]
    fn class_fields_store_their_initializer() {
        let source = "class Store {\n  items = [];\n  #count = start;\n  static shared = make();\n  onClick = () => this.items.push(1);\n}";
        let flow = flow(source);
        let class = node_at(&flow, source, source);
        let fields: Vec<&str> = flow.class_fields[&class]
            .iter()
            .map(|(name, _)| &**name)
            .collect();
        assert_eq!(fields, ["items", "#count", "shared", "onClick"]);
        let items = flow.class_fields[&class][0].1;
        assert_eq!(
            sources(&flow, items),
            [(FlowEdgeKind::Store, "array".to_string())]
        );
        // An arrow-function field is a method.
        let methods: Vec<&str> = flow.class_methods[&class]
            .iter()
            .map(|(name, _)| &**name)
            .collect();
        assert_eq!(methods, ["onClick"]);
        assert!(flow.skipped.is_empty(), "{:?}", flow.skipped);
    }

    #[test]
    fn jsx_attributes_and_component_calls() {
        let source = "const App = ({ user }) => <Card title={user.name} />;";
        let flow = flow(source);
        let member = node_at(&flow, source, "user.name");
        let container = flow.out_edges[member as usize][0].0;
        let attribute = flow.out_edges[container as usize][0];
        assert_eq!(attribute.1, FlowEdgeKind::JsxAttribute);
        assert_eq!(
            flow.nodes[attribute.0 as usize].name.as_deref(),
            Some("title")
        );
        assert!(flow
            .calls
            .iter()
            .any(|c| c.is_jsx && &*c.callee_text == "Card"));
    }
}
