#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
use crate::ast_grep::wasm_lang::WasmDoc;
#[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
use ast_grep_core::tree_sitter::StrDoc as TSStrDoc;
use ast_grep_core::{AstGrep, Node, NodeMatch};

#[cfg(all(
    not(all(feature = "wasm", target_arch = "wasm32")),
    not(feature = "native")
))]
use ast_grep_language::SupportLang;

#[cfg(feature = "native")]
use language_core::SemanticProvider;

use rquickjs::{
    class,
    class::Trace,
    methods,
    prelude::{Opt, This},
    Ctx, Exception, IntoJs, JsLifetime, Result, Value,
};
use std::marker::PhantomData;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use crate::ast_grep::types::JsEdit;
use crate::ast_grep::types::JsNodeRange;
use crate::ast_grep::utils::{convert_matcher, JsMatcherRjs};

#[cfg(all(
    not(all(feature = "wasm", target_arch = "wasm32")),
    not(feature = "native")
))]
use ast_grep_language::SupportLang as Lang;

#[cfg(feature = "native")]
use crate::sandbox::engine::codemod_lang::CodemodLang;
#[cfg(feature = "native")]
use CodemodLang as Lang;

#[cfg(all(
    not(all(feature = "wasm", target_arch = "wasm32")),
    not(feature = "native")
))]
type TSDoc = TSStrDoc<SupportLang>;
#[cfg(feature = "native")]
type TSDoc = TSStrDoc<CodemodLang>;
/// A parsed native document, as `commitEdits` primes the syntax check with it.
#[cfg(feature = "native")]
pub(crate) type NativeRoot = AstGrep<TSDoc>;
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
type TSDoc = WasmDoc;

/// Full source text of the parsed document, including any leading whitespace or BOM.
///
/// Prefer this over `grep.root().text()`: tree-sitter's root node range starts at the first
/// token, so its text drops leading padding.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
pub(crate) fn document_source(grep: &AstGrep<TSDoc>) -> std::borrow::Cow<'_, str> {
    std::borrow::Cow::Borrowed(grep.source())
}

/// Full source text of the parsed document, including any leading whitespace or BOM.
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
pub(crate) fn document_source(grep: &AstGrep<TSDoc>) -> std::borrow::Cow<'_, str> {
    std::borrow::Cow::Owned(grep.root().get_doc().source_text())
}

impl SgRootInner {
    /// Which text the tree was parsed from. Parses of the same text share
    /// it, so an edit made on one is valid on the others; the result of
    /// `root.edited()` gets another. It fits a JS number.
    /// The file's path as the step names it, for messages.
    pub(crate) fn display_path(&self) -> &str {
        self.relative_filename
            .as_deref()
            .or(self.filename.as_deref())
            .unwrap_or("<text>")
    }

    /// This root's file and semantic provider, when it has both.
    #[cfg(feature = "native")]
    pub(crate) fn file_and_provider(
        &self,
    ) -> Option<(std::path::PathBuf, Arc<dyn SemanticProvider>)> {
        Some((
            std::path::PathBuf::from(self.filename.as_ref()?),
            self.semantic_provider.clone()?,
        ))
    }

    /// The file this root was parsed from, as given.
    pub(crate) fn filename(&self) -> Option<&str> {
        self.filename.as_deref()
    }

    /// The file's path inside the target, when it has one.
    pub(crate) fn relative_filename(&self) -> Option<&str> {
        self.relative_filename.as_deref()
    }

    pub(crate) fn text_id(&self) -> usize {
        *self
            .text_id
            .get_or_init(|| text_id_of(&document_source(&self.grep)) as u64) as usize
    }
}

/// Texts at least this long are kept as JS strings by [`large_text`].
const LARGE_TEXT: usize = 64 * 1024;
/// How many of them a runtime keeps, most recently used first.
const LARGE_TEXTS_KEPT: usize = 8;

/// JS strings this runtime made for large texts (a whole bundle's
/// `root.source()` or `program.text()`). Code that reads one again and
/// again, such as a memo checked against `program.text()` on every lookup,
/// gets the same string back instead of the file converted afresh each
/// call, which on a large file costs more than the lookup itself.
#[derive(Default)]
pub(crate) struct LargeTexts<'js>(std::cell::RefCell<Vec<LargeText<'js>>>);

struct LargeText<'js> {
    /// Held weakly so the address can't be reused by another root while
    /// the entry exists; the tree itself is not kept alive.
    root: std::sync::Weak<SgRootInner>,
    /// Byte range, and whether it is `root.source()` rather than a node.
    key: (usize, usize, bool),
    text: rquickjs::String<'js>,
}

unsafe impl<'js> JsLifetime<'js> for LargeTexts<'js> {
    type Changed<'to> = LargeTexts<'to>;
}

/// `text` (the text of `key` in `root`, which never changes) as a JS string,
/// shared by every call while it stays among the last few large ones.
fn large_text<'js>(
    ctx: &Ctx<'js>,
    root: &Arc<SgRootInner>,
    key: (usize, usize, bool),
    text: &str,
) -> Result<rquickjs::String<'js>> {
    if text.len() < LARGE_TEXT {
        return rquickjs::String::from_str(ctx.clone(), text);
    }
    if let Some(cache) = ctx.userdata::<LargeTexts<'js>>() {
        let mut entries = cache.0.borrow_mut();
        if let Some(at) = entries
            .iter()
            .position(|entry| entry.key == key && entry.root.as_ptr() == Arc::as_ptr(root))
        {
            let entry = entries.remove(at);
            let found = entry.text.clone();
            entries.insert(0, entry);
            return Ok(found);
        }
    }
    let made = rquickjs::String::from_str(ctx.clone(), text)?;
    if ctx.userdata::<LargeTexts<'js>>().is_none() {
        // Fails only while the cache is borrowed, which it is not here.
        let _ = ctx.store_userdata(LargeTexts::default());
    }
    if let Some(cache) = ctx.userdata::<LargeTexts<'js>>() {
        let mut entries = cache.0.borrow_mut();
        entries.insert(
            0,
            LargeText {
                root: Arc::downgrade(root),
                key,
                text: made.clone(),
            },
        );
        entries.truncate(LARGE_TEXTS_KEPT);
    }
    Ok(made)
}

/// Where node kinds occur in a tree: for each kind a search has asked for,
/// its nodes in pre-order with their positions in that order (tree-sitter's
/// descendant indices). A search whose rule can only match a few kinds
/// visits just those nodes, instead of walking every node under the one it
/// starts from.
#[cfg(feature = "native")]
#[derive(Default)]
pub(crate) struct KindIndex(Mutex<std::collections::HashMap<u16, Arc<[KindNode]>>>);

/// A node of the tree its [`SgRootInner`] owns, which outlives the index.
/// One import of a file: the range that names the module, and the module's
/// file parsed once (`None` when a file imports itself).
#[cfg(feature = "native")]
pub(crate) struct ImportEdge {
    pub(crate) target: Option<Arc<SgRootInner>>,
    pub(crate) range: language_core::ByteRange,
    pub(crate) kind: language_core::ImportKind,
    pub(crate) specifier: String,
}

#[cfg(feature = "native")]
#[derive(Clone, Copy)]
struct KindNode(u32, tree_sitter::Node<'static>);

// The tree is never changed after parsing, so its nodes may be read from
// any thread, as `tree_sitter::Tree` itself is.
#[cfg(feature = "native")]
unsafe impl Send for KindNode {}
#[cfg(feature = "native")]
unsafe impl Sync for KindNode {}

#[cfg(feature = "native")]
impl SgRootInner {
    /// The nodes under `node`, itself included, of the kinds `matcher` can
    /// match, in the order a pre-order walk meets them: the only nodes that
    /// walk would find a match at. `None` when the matcher can match any kind.
    fn candidates<'a>(
        &'a self,
        node: &Node<'_, TSDoc>,
        matcher: &impl ast_grep_core::Matcher,
    ) -> Option<impl Iterator<Item = Node<'a, TSDoc>> + 'a> {
        let kinds = matcher.potential_kinds()?;
        let target = node.get_inner_node();
        // Descending by byte offset can't single out an empty node.
        if target.start_byte() == target.end_byte() {
            return None;
        }
        let mut cursor = self.grep.root().get_inner_node().walk();
        while cursor.node() != target {
            cursor.goto_first_child_for_byte(target.start_byte())?;
        }
        let first = cursor.descendant_index();
        let end = first + target.descendant_count();
        let mut found = Vec::new();
        let lists = self.nodes_of_kinds(kinds.iter().filter_map(|k| u16::try_from(k).ok()));
        for list in &lists {
            let from = list.partition_point(|n| (n.0 as usize) < first);
            let to = list.partition_point(|n| (n.0 as usize) < end);
            found.extend_from_slice(&list[from..to]);
        }
        if lists.len() > 1 {
            found.sort_unstable_by_key(|n| n.0);
        }
        Some(found.into_iter().map(|n| self.grep.adopt(n.1)))
    }

    /// Each kind's nodes, listing the kinds not yet listed in one walk.
    fn nodes_of_kinds(&self, kinds: impl Iterator<Item = u16>) -> Vec<Arc<[KindNode]>> {
        let kinds: Vec<u16> = kinds.collect();
        let mut index = self.kinds.0.lock().unwrap_or_else(|e| e.into_inner());
        let mut missing: std::collections::HashMap<u16, Vec<KindNode>> = kinds
            .iter()
            .filter(|kind| !index.contains_key(kind))
            .map(|&kind| (kind, Vec::new()))
            .collect();
        if !missing.is_empty() {
            let mut cursor = self.grep.root().get_inner_node().walk();
            'walk: loop {
                let node = cursor.node();
                if let Some(nodes) = missing.get_mut(&node.kind_id()) {
                    // SAFETY: the tree lives as long as `self`, which owns the index.
                    let node = unsafe { std::mem::transmute::<_, tree_sitter::Node<'static>>(node) };
                    nodes.push(KindNode(cursor.descendant_index() as u32, node));
                }
                if !cursor.goto_first_child() {
                    while !cursor.goto_next_sibling() {
                        if !cursor.goto_parent() {
                            break 'walk;
                        }
                    }
                }
            }
            index.extend(missing.into_iter().map(|(kind, nodes)| (kind, nodes.into())));
        }
        kinds.iter().filter_map(|kind| index.get(kind).cloned()).collect()
    }
}

/// [`SgRootInner::text_id`] of a tree parsed from `text`.
pub(crate) fn text_id_of(text: &str) -> usize {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    (hasher.finish() & ((1 << 53) - 1)) as usize
}

pub(crate) struct SgRootInner {
    pub(crate) grep: AstGrep<TSDoc>,
    filename: Option<String>,
    relative_filename: Option<String>,
    target_directory: Option<std::path::PathBuf>,
    /// Optional rename target path set by root.rename()
    pub(crate) rename_to: Mutex<Option<String>>,
    /// `filename`, canonicalized once, for `SgNode.key()`.
    canonical_filename: std::sync::OnceLock<String>,
    /// See [`SgRootInner::text_id`].
    text_id: std::sync::OnceLock<u64>,
    /// The last provider snapshot found equal to this root's text, held so
    /// its address can't be reused: a query on a large file then compares
    /// one pointer instead of the whole text (see
    /// [`SgRootInner::snapshot_mismatch`]).
    #[cfg(feature = "native")]
    matched_snapshot: Mutex<Option<Arc<str>>>,
    /// Built by the first `find` or `findAll` that can use it.
    #[cfg(feature = "native")]
    kinds: KindIndex,
    /// What `imports.get` found for this file the first time it was asked.
    #[cfg(feature = "native")]
    pub(crate) imports: Mutex<Option<Arc<[ImportEdge]>>>,
    /// Optional semantic provider for symbol indexing (native only)
    #[cfg(feature = "native")]
    pub(crate) semantic_provider: Option<Arc<dyn SemanticProvider>>,
    /// The current file being processed (for write() validation)
    #[cfg(feature = "native")]
    pub(crate) current_file_path: Option<String>,
    /// Made by `jssgTransform` for a file it changes: `rename()` is part of
    /// that change, which the step commits, so callbacks may call it.
    #[cfg(feature = "native")]
    pub(crate) transformed_file: bool,
}

#[derive(Trace, Clone)]
#[class(rename_all = "camelCase")]
pub struct SgRootRjs<'js> {
    #[qjs(skip_trace)]
    pub(crate) inner: Arc<SgRootInner>,
    #[qjs(skip_trace)]
    _phantom: PhantomData<&'js ()>,
}

unsafe impl<'js> JsLifetime<'js> for SgRootRjs<'js> {
    type Changed<'to> = SgRootRjs<'to>;
}

#[methods]
impl<'js> SgRootRjs<'js> {
    #[qjs(constructor)]
    pub fn new_constructor_js(_ctx: Ctx<'_>) -> Result<Self> {
        Err(Exception::throw_type(
            &_ctx,
            "'SgRoot' is not constructible. Use 'parse(lang, src)'.",
        ))
    }

    pub fn root(&self, _ctx: Ctx<'js>) -> Result<SgNodeRjs<'js>> {
        let node = self.inner.grep.root();
        let node_match: NodeMatch<_> = node.into();
        let static_node_match: NodeMatch<'static, TSDoc> =
            unsafe { std::mem::transmute(node_match) };
        Ok(SgNodeRjs {
            root: Arc::clone(&self.inner),
            inner_node: static_node_match,
            _phantom: PhantomData,
        })
    }

    pub fn filename(&self) -> Result<String> {
        Ok(self.inner.filename.clone().unwrap_or_default())
    }

    #[qjs(rename = "relativeFilename")]
    pub fn relative_filename(&self) -> Result<String> {
        Ok(self
            .inner
            .relative_filename
            .clone()
            .unwrap_or_else(|| self.inner.filename.clone().unwrap_or_default()))
    }

    pub fn source(&self, ctx: Ctx<'js>) -> Result<rquickjs::String<'js>> {
        let source = document_source(&self.inner.grep);
        large_text(&ctx, &self.inner, (0, source.len(), true), &source)
    }

    /// Node builders for this root's language, printing in its file's style:
    /// `root.builder.functionDeclaration({ name: "f" })`. Made once per root.
    #[qjs(get)]
    pub fn builder(&self, this: This<Value<'js>>, ctx: Ctx<'js>) -> Result<Value<'js>> {
        crate::ast_grep::builders::builder_for(&ctx, this.0, language_name(&self.inner.grep))
    }

    /// Internal JSSG compatibility diagnostic for a recovered target tree.
    #[cfg(feature = "native")]
    #[qjs(rename = "_jssgHasSyntaxErrors")]
    pub fn jssg_has_syntax_errors(&self) -> bool {
        self.inner.grep.root().get_inner_node().has_error()
    }

    /// Write content to this file.
    ///
    /// This method is only valid for files obtained via `definition()` or `references()`.
    /// It cannot be called on the current file being processed - for that, return the
    /// modified content from the `transform()` function instead.
    ///
    /// After writing, the semantic provider's cache is updated with the new content.
    /// Rename the current file to a new path.
    ///
    /// If the path is relative, it is resolved against the current file's parent directory.
    /// If absolute, it is used as-is.
    pub fn rename(&self, new_path: String, ctx: Ctx<'js>) -> Result<()> {
        #[cfg(feature = "native")]
        if in_callback_isolate(&ctx) && !self.inner.transformed_file {
            return Err(Exception::throw_message(
                &ctx,
                "root.rename() is for jssg transforms; in a forEachFile callback, call file.rename(path)",
            ));
        }
        if new_path.is_empty() {
            return Err(Exception::throw_message(
                &ctx,
                "rename() requires a non-empty path",
            ));
        }

        let resolved_path = if std::path::Path::new(&new_path).is_absolute() {
            #[cfg(feature = "native")]
            let new_path = crate::sandbox::engine::execution_engine::native_path(&new_path)
                .to_string_lossy()
                .into_owned();
            new_path
        } else {
            // Resolve relative to current file's parent directory, part by
            // part so the separators are the platform's.
            match &self.inner.filename {
                Some(filename) => {
                    let parent = std::path::Path::new(filename)
                        .parent()
                        .unwrap_or(std::path::Path::new("."));
                    std::path::Path::new(&new_path)
                        .components()
                        .fold(parent.to_path_buf(), |path, part| path.join(part))
                        .to_string_lossy()
                        .to_string()
                }
                None => new_path,
            }
        };

        // Validate: resolved path must stay within the target directory
        #[cfg(feature = "native")]
        {
            use crate::sandbox::engine::execution_engine::validate_path_within_target;
            validate_path_within_target(&ctx, std::path::Path::new(&resolved_path), "rename()")?;
        }

        let mut rename_to = self.inner.rename_to.lock().map_err(|e| {
            Exception::throw_message(&ctx, &format!("Failed to lock rename_to mutex: {e}"))
        })?;
        if rename_to.is_some() {
            return Err(Exception::throw_message(
                &ctx,
                "rename() has already been called for this file. It can only be called once.",
            ));
        }
        *rename_to = Some(resolved_path);
        Ok(())
    }

    pub fn write(&self, content: String, options: Opt<Value<'js>>, ctx: Ctx<'js>) -> Result<()> {
        #[cfg(not(feature = "native"))]
        {
            let _ = content;
            return Err(Exception::throw_message(
                &ctx,
                "write() is only available in native mode",
            ));
        }
        #[cfg(feature = "native")]
        {
            let file_path = match &self.inner.filename {
                Some(f) => f,
                None => {
                    return Err(Exception::throw_message(
                        &ctx,
                        "Cannot write: file has no path",
                    ))
                }
            };

            if self.inner.current_file_path.is_none() && in_callback_isolate(&ctx) {
                return Err(Exception::throw_message(
                    &ctx,
                    "root.write() is for files found through symbols(lang).definition or .references, which roots parsed in a forEachFile callback have none of; call file.write(text) for the callback's file",
                ));
            }

            if let Some(current_file) = &self.inner.current_file_path {
                let file_path_normalized = std::path::Path::new(file_path)
                    .canonicalize()
                    .unwrap_or_else(|_| std::path::PathBuf::from(file_path));
                let current_file_normalized = std::path::Path::new(current_file)
                    .canonicalize()
                    .unwrap_or_else(|_| std::path::PathBuf::from(current_file));

                if file_path_normalized == current_file_normalized {
                    return Err(Exception::throw_message(
                        &ctx,
                        "Cannot call write() on the current file. Return the modified content from transform() instead.",
                    ));
                }
            }

            let dry_run = ctx
                .userdata::<crate::sandbox::engine::execution_engine::DryRunExecutionFlag>()
                .map(|flag| flag.0)
                .unwrap_or(false);
            let path = std::path::Path::new(file_path);
            // The run reports this write with its other changes.
            let observe = |before: Option<String>, dry_run: bool| {
                if let Some(files) =
                    ctx.userdata::<crate::sandbox::engine::target_files::TargetFiles>()
                {
                    files.note_direct_write(path, before, &content, dry_run);
                }
            };
            if dry_run {
                observe(std::fs::read_to_string(path).ok(), true);
                return Ok(());
            }

            if check_option(&ctx, options.0)? {
                let before = document_source(&self.inner.grep);
                let language = get_language(&self.inner.grep).to_string();
                if let Some(problem) = crate::ast_grep::check::new_syntax_error(
                    Some(&language),
                    file_path,
                    &before,
                    &content,
                ) {
                    return Err(Exception::throw_message(
                        &ctx,
                        &format!("{file_path}: {problem}"),
                    ));
                }
            }

            // 2.1 compatibility mode: as in 2.1, the provider takes the new
            // text, so later `definition()`/`references()` in this step see
            // the write (a codemod that writes one file twice builds on its
            // first write rather than over it).
            let compat = crate::ast_grep::compat::of(&ctx).is_some();
            // Answers describe the step's start: pin the old text before it
            // goes, so the rest of the step doesn't see this write.
            if !compat {
                if let Some(ref provider) = self.inner.semantic_provider {
                    let _ = provider.snapshot_content(path);
                }
            }
            let before = std::fs::read_to_string(path).ok();
            std::fs::write(path, &content).map_err(|e| {
                Exception::throw_message(
                    &ctx,
                    &format!("Failed to write file '{}': {}", file_path, e),
                )
            })?;
            observe(before, false);
            if compat {
                if let Some(ref provider) = self.inner.semantic_provider {
                    let _ = provider.notify_file_processed(path, &content);
                }
            }

            Ok(())
        }
    }

    /// What `name` (`"default"` for the default export) of `module` lands
    /// on, following re-exports: a `definition()`-shaped object, or null.
    /// `module` is a specifier resolved from this root's file, or a path.
    #[qjs(skip)]
    pub fn resolve_export(
        &self,
        ctx: Ctx<'js>,
        module: String,
        name: String,
    ) -> Result<Value<'js>> {
        #[cfg(not(feature = "native"))]
        {
            let _ = (module, name);
            return Err(Exception::throw_message(
                &ctx,
                &not_in_wasm("resolveExport"),
            ));
        }
        #[cfg(feature = "native")]
        {
            let (provider, file) = self.module_query(&ctx, "resolveExport")?;
            let Some(module_path) = module_path(&*provider, &file, &module)
                .map_err(|e| Exception::throw_message(&ctx, &e.to_string()))?
            else {
                return Ok(Value::new_null(ctx));
            };
            match provider
                .resolve_export(&module_path, &name)
                .map_err(|e| Exception::throw_message(&ctx, &e.to_string()))?
            {
                Some(def) => definition_value(&ctx, &self.inner, &file, &def),
                None => Ok(Value::new_null(ctx)),
            }
        }
    }

    /// The node a `node.key()` names, in this root: null when the key names
    /// another file, or this file has no node of that range and kind (its
    /// text changed). Keys are plain strings, so they can be passed between
    /// workflow steps and turned back into nodes here.
    #[qjs(rename = "nodeByKey")]
    pub fn node_by_key(&self, ctx: Ctx<'js>, key: String) -> Result<Value<'js>> {
        let Some((file, start, end, kind)) = parse_node_key(&key) else {
            return Err(Exception::throw_type(
                &ctx,
                &format!("nodeByKey(key): `{key}` is not a node.key() (file:start-end:kind)"),
            ));
        };
        if file != self.inner.canonical_filename() {
            return Ok(Value::new_null(ctx));
        }
        match SgNodeRjs::node_with(&self.inner, start, end, kind) {
            Some(node) => node.into_js(&ctx),
            None => Ok(Value::new_null(ctx)),
        }
    }

    /// The specifiers other packages can import this file with (its
    /// package's name and `exports` subpaths that resolve to it); empty when
    /// it is not part of its package's public API.
    #[qjs(skip)]
    pub fn public_specifiers(&self, ctx: Ctx<'js>) -> Result<Vec<String>> {
        #[cfg(not(feature = "native"))]
        {
            return Err(Exception::throw_message(
                &ctx,
                &not_in_wasm("publicSpecifiers"),
            ));
        }
        #[cfg(feature = "native")]
        {
            let (provider, file) = self.module_query(&ctx, "publicSpecifiers")?;
            provider
                .public_specifiers(&file)
                .map_err(|e| Exception::throw_message(&ctx, &e.to_string()))
        }
    }

    /// Whether importing this module runs code: a call made at module top
    /// level (`program.callees()`), an `import "./x"` side-effect import, or
    /// a top-level write to an object's member (`registry.x = …`,
    /// `window.y++`). Declarations alone (functions, classes, constants
    /// from literals) are not effects. A "may" answer: an unresolved call
    /// counts, even if it is pure.
    #[qjs(skip)]
    pub fn has_top_level_effects(&self, ctx: Ctx<'js>) -> Result<bool> {
        #[cfg(not(feature = "native"))]
        {
            return Err(Exception::throw_message(
                &ctx,
                &not_in_wasm("hasTopLevelEffects"),
            ));
        }
        #[cfg(feature = "native")]
        {
            let program = self.inner.grep.root();
            for statement in program.children() {
                if statement.kind() == "import_statement"
                    && !statement.children().any(|c| c.kind() == "import_clause")
                {
                    return Ok(true);
                }
            }
            // A write to a member anywhere the module runs on import:
            // top-level statements and the blocks of top-level `if`, loops and
            // `try`, but not function bodies, which run when called.
            let deferred = |kind: &str| {
                matches!(
                    kind,
                    "function_declaration"
                        | "generator_function_declaration"
                        | "function_expression"
                        | "function"
                        | "generator_function"
                        | "arrow_function"
                        | "method_definition"
                )
            };
            let writes_member = |n: &ast_grep_core::Node<'_, TSDoc>| {
                matches!(
                    n.kind().as_ref(),
                    "assignment_expression"
                        | "augmented_assignment_expression"
                        | "update_expression"
                ) && n.children().next().is_some_and(|target| {
                    matches!(
                        target.kind().as_ref(),
                        "member_expression" | "subscript_expression"
                    )
                })
            };
            let mut stack: Vec<_> = program.children().collect();
            while let Some(node) = stack.pop() {
                if deferred(node.kind().as_ref()) {
                    continue;
                }
                if writes_member(&node) {
                    return Ok(true);
                }
                stack.extend(node.children());
            }
            // The program node's own range: it starts at its first token, after
            // leading blank lines or a byte order mark.
            let range = program.range();
            let Some(node) = SgNodeRjs::node_in(
                &self.inner,
                language_core::ByteRange::new(range.start as u32, range.end as u32),
            ) else {
                return Ok(false);
            };
            let calls = node.call_graph(ctx.clone(), Opt(None), true)?;
            Ok(calls.as_array().is_some_and(|calls| !calls.is_empty()))
        }
    }
}

#[cfg(feature = "native")]
impl SgRootRjs<'_> {
    /// The provider and this root's file, or why a module query cannot run.
    fn module_query(
        &self,
        ctx: &Ctx<'_>,
        method: &str,
    ) -> Result<(Arc<dyn SemanticProvider>, std::path::PathBuf)> {
        let Some(filename) = self.inner.filename.as_ref() else {
            return Err(Exception::throw_message(
                ctx,
                &format!("{method}() needs this root's file, and it was parsed from a string."),
            ));
        };
        let Some(provider) = self.inner.semantic_provider.clone() else {
            return Err(Exception::throw_message(
                ctx,
                &format!(
                    "{method}() needs semantic analysis in workspace scope, and it is off for this \
                     code. Pass `--semantic-workspace <dir>` to `codemod jssg run` (workflows \
                     always have it)."
                ),
            ));
        };
        Ok((provider, std::path::PathBuf::from(filename)))
    }
}

/// The file `value` names, for `symbols(lang).resolveModule` and
/// `.specifierFor`: a path (absolute, or relative to the target directory),
/// a workflow file (`{ path }`), an SgRoot, or a node in one.
#[cfg(feature = "native")]
pub(crate) fn file_of_value<'js>(
    ctx: &Ctx<'js>,
    value: &Value<'js>,
    target_directory: Option<&std::path::Path>,
    what: &str,
) -> Result<std::path::PathBuf> {
    let from_root = |root: &SgRootInner| {
        root.filename
            .clone()
            .map(std::path::PathBuf::from)
            .ok_or_else(|| {
                Exception::throw_type(
                    ctx,
                    &format!("{what}: this root was parsed from a string and has no file"),
                )
            })
    };
    let path = if let Some(path) = value.as_string() {
        std::path::PathBuf::from(path.to_string()?)
    } else if let Ok(root) = rquickjs::Class::<SgRootRjs>::from_value(value) {
        return from_root(&root.borrow().inner);
    } else if let Ok(node) = rquickjs::Class::<SgNodeRjs>::from_value(value) {
        return from_root(&node.borrow().root);
    } else if let Some(path) = value
        .as_object()
        .and_then(|o| o.get::<_, Option<String>>("path").ok().flatten())
    {
        std::path::PathBuf::from(path)
    } else {
        return Err(Exception::throw_type(
            ctx,
            &format!("{what}: expected a path, a workflow file, an SgRoot or an SgNode"),
        ));
    };
    if path.is_absolute() {
        return Ok(path);
    }
    match target_directory {
        Some(dir) => Ok(dir.join(path)),
        None => Err(Exception::throw_type(
            ctx,
            &format!(
                "{what}: `{}` is relative, and there is no target directory here to resolve it \
                 against. Pass an absolute path, an SgRoot or an SgNode.",
                path.display()
            ),
        )),
    }
}

/// `symbols(lang).resolveModule(file, specifier)`: the file `specifier`
/// resolves to from `file`, or null.
#[cfg(feature = "native")]
pub(crate) fn resolve_module_from<'js>(
    ctx: &Ctx<'js>,
    provider: &dyn SemanticProvider,
    file: &std::path::Path,
    specifier: &str,
) -> Result<Value<'js>> {
    let path = provider
        .resolve_module(file, specifier)
        .map_err(|e| Exception::throw_message(ctx, &format!("resolveModule(): {e}")))?;
    or_null(ctx, path.map(|p| p.to_string_lossy().to_string()))
}

/// `symbols(lang).specifierFor(file, target, options)`: a specifier `file`
/// can import `target` with, checked by resolving it; null when none
/// reaches it. `options.like` keeps the style of the specifier being
/// replaced; `options.prefer` is "relative" or "alias".
#[cfg(feature = "native")]
pub(crate) fn specifier_from<'js>(
    ctx: &Ctx<'js>,
    provider: &dyn SemanticProvider,
    file: &std::path::Path,
    target: &std::path::Path,
    options: Opt<Value<'js>>,
) -> Result<Value<'js>> {
    let mut spec_options = language_core::SpecifierOptions::default();
    if let Some(opts) = query_options(ctx, options, "specifierFor", &["prefer", "like"])? {
        spec_options.like = opts.get::<_, Option<String>>("like")?;
        spec_options.prefer = match opts.get::<_, Option<String>>("prefer")?.as_deref() {
            None => None,
            Some("relative") => Some(language_core::SpecifierStyle::Relative),
            Some("alias") => Some(language_core::SpecifierStyle::Alias),
            Some(other) => {
                return Err(Exception::throw_range(
                    ctx,
                    &format!(
                        "specifierFor(options): prefer must be \"relative\" or \"alias\", not \"{other}\""
                    ),
                ))
            }
        };
    }
    let specifier = provider
        .specifier_for(file, target, &spec_options)
        .map_err(|e| Exception::throw_message(ctx, &format!("specifierFor(): {e}")))?;
    or_null(ctx, specifier)
}

/// `module` as a path: absolute paths as they are, anything else resolved
/// as a specifier from `from_file`.
#[cfg(feature = "native")]
fn module_path(
    provider: &dyn SemanticProvider,
    from_file: &std::path::Path,
    module: &str,
) -> language_core::SemanticResult<Option<std::path::PathBuf>> {
    let path = std::path::Path::new(module);
    if path.is_absolute() {
        return Ok(Some(path.to_path_buf()));
    }
    provider.resolve_module(from_file, module)
}

/// Whether this context runs workflow callbacks, whose file changes go
/// through the step's commit.
#[cfg(feature = "native")]
fn in_callback_isolate(ctx: &Ctx<'_>) -> bool {
    ctx.userdata::<crate::sandbox::engine::execution_engine::CallbackIsolate>()
        .is_some()
}

impl SgRootInner {
    /// Why a semantic query on this root can't run: its text is not the text
    /// the provider answers about, because the step produced it. Answers
    /// describe the file as it was when the step started; mapping their
    /// offsets into this text would silently point at the wrong code.
    #[cfg(feature = "native")]
    fn edited_in_this_step(
        &self,
        provider: &dyn SemanticProvider,
        file_path: &std::path::Path,
        method: &str,
    ) -> Option<String> {
        let snapshot = provider.snapshot_content(file_path)?;
        self.snapshot_mismatch(&snapshot, method)
    }

    #[cfg(feature = "native")]
    fn snapshot_mismatch(&self, snapshot: &Arc<str>, method: &str) -> Option<String> {
        let mut matched = self
            .matched_snapshot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A provider hands back the same pinned text for the whole step:
        // compare the text once, not on every query.
        if matched
            .as_ref()
            .is_some_and(|known| Arc::ptr_eq(known, snapshot))
        {
            return None;
        }
        if **snapshot == *document_source(&self.grep) {
            *matched = Some(Arc::clone(snapshot));
            return None;
        }
        drop(matched);
        let name = self
            .relative_filename
            .as_deref()
            .or(self.filename.as_deref())
            .unwrap_or_default();
        Some(format!(
            "{method}(): {name} changed in this step; semantic answers describe the file as it \
             was when the step started. Query it in the next step."
        ))
    }

    /// The file this root was parsed from, canonicalized (so two roots for
    /// one file agree), or "" for a root parsed from a string.
    pub(crate) fn canonical_filename(&self) -> &str {
        self.canonical_filename
            .get_or_init(|| match &self.filename {
                #[cfg(feature = "native")]
                Some(name) => std::fs::canonicalize(name)
                    .map(|path| path.to_string_lossy().to_string())
                    .unwrap_or_else(|_| name.clone()),
                #[cfg(not(feature = "native"))]
                Some(name) => name.clone(),
                None => String::new(),
            })
    }
}

impl<'js> SgRootRjs<'js> {
    /// Mark a root `jssgTransform` made for the file it changes.
    #[cfg(feature = "native")]
    pub(crate) fn into_transformed_file(mut self) -> Self {
        if let Some(inner) = Arc::get_mut(&mut self.inner) {
            inner.transformed_file = true;
        }
        self
    }

    /// Get the rename target path, if rename() was called.
    pub fn get_rename_to(&self) -> Option<String> {
        self.inner
            .rename_to
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn try_new(
        lang_str: String,
        src: String,
        filename: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> std::result::Result<Self, String> {
        #[cfg(all(feature = "wasm", target_arch = "wasm32"))]
        {
            if !crate::ast_grep::wasm_lang::WasmLang::is_parser_initialized() {
                return Err(
                    "Tree-sitter parser not initialized. Call setupParser() first before parsing."
                        .to_string(),
                );
            }

            let lang = crate::ast_grep::wasm_lang::WasmLang::from_str(&lang_str)
                .map_err(|e| e.to_string())?;
            let doc = crate::ast_grep::wasm_lang::WasmDoc::try_new(src, lang)
                .map_err(|e| e.to_string())?;

            Ok(SgRootRjs {
                inner: Arc::new(SgRootInner {
                    grep: unsafe { std::mem::transmute(doc) },
                    relative_filename: compute_relative_filename(
                        filename.as_deref(),
                        target_directory,
                    ),
                    target_directory: target_directory.map(|path| path.to_path_buf()),
                    filename,
                    rename_to: Mutex::new(None),
                    canonical_filename: std::sync::OnceLock::new(),
                    text_id: std::sync::OnceLock::new(),
                    #[cfg(feature = "native")]
                    kinds: KindIndex::default(),
                    imports: Mutex::new(None),
                }),
                _phantom: PhantomData,
            })
        }

        #[cfg(all(
            not(all(feature = "wasm", target_arch = "wasm32")),
            not(feature = "native")
        ))]
        {
            let lang = SupportLang::from_str(&lang_str)
                .map_err(|e| format!("Unsupported language: {lang_str}. Error: {e}"))?;
            let grep = AstGrep::new(src, lang);
            Ok(SgRootRjs {
                inner: Arc::new(SgRootInner {
                    grep,
                    relative_filename: compute_relative_filename(
                        filename.as_deref(),
                        target_directory,
                    ),
                    target_directory: target_directory.map(|path| path.to_path_buf()),
                    filename,
                    rename_to: Mutex::new(None),
                    canonical_filename: std::sync::OnceLock::new(),
                    text_id: std::sync::OnceLock::new(),
                    #[cfg(feature = "native")]
                    matched_snapshot: Mutex::new(None),
                    #[cfg(feature = "native")]
                    kinds: KindIndex::default(),
                    imports: Mutex::new(None),
                    #[cfg(feature = "native")]
                    semantic_provider: None,
                    #[cfg(feature = "native")]
                    current_file_path: None,
                    #[cfg(feature = "native")]
                    transformed_file: false,
                }),
                _phantom: PhantomData,
            })
        }

        #[cfg(feature = "native")]
        {
            let lang = CodemodLang::from_str(&lang_str)
                .map_err(|e| format!("Unsupported language: {lang_str}. Error: {e}"))?;
            let grep = AstGrep::new(src, lang);
            Ok(SgRootRjs {
                inner: Arc::new(SgRootInner {
                    grep,
                    relative_filename: compute_relative_filename(
                        filename.as_deref(),
                        target_directory,
                    ),
                    target_directory: target_directory.map(|path| path.to_path_buf()),
                    filename,
                    rename_to: Mutex::new(None),
                    canonical_filename: std::sync::OnceLock::new(),
                    text_id: std::sync::OnceLock::new(),
                    #[cfg(feature = "native")]
                    matched_snapshot: Mutex::new(None),
                    #[cfg(feature = "native")]
                    kinds: KindIndex::default(),
                    imports: Mutex::new(None),
                    #[cfg(feature = "native")]
                    semantic_provider: None,
                    #[cfg(feature = "native")]
                    current_file_path: None,
                    #[cfg(feature = "native")]
                    transformed_file: false,
                }),
                _phantom: PhantomData,
            })
        }
    }

    pub fn try_new_from_ast_grep(
        grep: AstGrep<TSDoc>,
        filename: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> std::result::Result<Self, String> {
        Ok(SgRootRjs {
            inner: Arc::new(SgRootInner {
                grep,
                relative_filename: compute_relative_filename(filename.as_deref(), target_directory),
                target_directory: target_directory.map(|path| path.to_path_buf()),
                filename,
                rename_to: Mutex::new(None),
                canonical_filename: std::sync::OnceLock::new(),
                text_id: std::sync::OnceLock::new(),
                #[cfg(feature = "native")]
                matched_snapshot: Mutex::new(None),
                #[cfg(feature = "native")]
                kinds: KindIndex::default(),
                imports: Mutex::new(None),
                #[cfg(feature = "native")]
                semantic_provider: None,
                #[cfg(feature = "native")]
                current_file_path: None,
                #[cfg(feature = "native")]
                transformed_file: false,
            }),
            _phantom: PhantomData,
        })
    }

    /// Create a new SgRootRjs with a semantic provider for symbol indexing.
    #[cfg(feature = "native")]
    pub fn try_new_with_semantic(
        grep: AstGrep<TSDoc>,
        filename: Option<String>,
        semantic_provider: Option<Arc<dyn SemanticProvider>>,
        current_file_path: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> std::result::Result<Self, String> {
        Ok(SgRootRjs {
            inner: Arc::new(SgRootInner {
                grep,
                relative_filename: compute_relative_filename(filename.as_deref(), target_directory),
                target_directory: target_directory.map(|path| path.to_path_buf()),
                filename,
                rename_to: Mutex::new(None),
                canonical_filename: std::sync::OnceLock::new(),
                text_id: std::sync::OnceLock::new(),
                matched_snapshot: Mutex::new(None),
                #[cfg(feature = "native")]
                kinds: KindIndex::default(),
                imports: Mutex::new(None),
                semantic_provider,
                current_file_path,
                transformed_file: false,
            }),
            _phantom: PhantomData,
        })
    }
}

fn compute_relative_filename(
    filename: Option<&str>,
    target_directory: Option<&std::path::Path>,
) -> Option<String> {
    let filename = filename?;
    let target_directory = target_directory?;

    let file_path = std::path::Path::new(filename);
    if let Ok(relative) = file_path.strip_prefix(target_directory) {
        return Some(relative.to_string_lossy().replace('\\', "/"));
    }

    let canonical_target = target_directory.canonicalize().ok()?;
    let canonical_file = file_path.canonicalize().ok().or_else(|| {
        file_path.parent().and_then(|parent| {
            let file_name = file_path.file_name()?;
            parent
                .canonicalize()
                .ok()
                .map(|canonical_parent| canonical_parent.join(file_name))
        })
    })?;

    canonical_file
        .strip_prefix(&canonical_target)
        .ok()
        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
}

#[derive(Trace, Clone)]
#[class(rename_all = "camelCase")]
pub struct SgNodeRjs<'js> {
    #[qjs(skip_trace)] // Strong reference to keep root alive
    pub(crate) root: Arc<SgRootInner>,
    #[qjs(skip_trace)] // NodeMatch is not Trace
    pub(crate) inner_node: NodeMatch<'static, TSDoc>,
    #[qjs(skip_trace)]
    pub(crate) _phantom: PhantomData<&'js ()>,
}

/// 2.1 compatibility mode (`compat.rs`), Python: 2.1 did not resolve a
/// module itself (`from . import security`), so the module's name stopped
/// at its import in this file and `security.ALGORITHM` had no definition.
/// 2.2 lands on the module and the name in it: give `found` 2.1's answer.
#[cfg(feature = "native")]
impl<'js> SgNodeRjs<'js> {
    pub(crate) fn python_2_1_definition(
        &self,
        ctx: &Ctx<'js>,
        found: Value<'js>,
    ) -> Result<Value<'js>> {
        if !self.language_name().eq_ignore_ascii_case("python") {
            return Ok(found);
        }
        let Some(definition) = found.as_object() else {
            return Ok(found);
        };
        // An import here of a module outside the workspace: 2.1 called it
        // `local`, 2.2 `import`.
        let root: rquickjs::Class<'js, SgRootRjs<'js>> = definition.get("root")?;
        let kind: Option<String> = definition.get("kind")?;
        if Arc::ptr_eq(&root.borrow().inner, &self.root) && kind.as_deref() == Some("import") {
            definition.set("kind", "local")?;
            return Ok(found);
        }
        if !self.is_2_1_module(definition)? {
            // A name in another module (`from .settings import KEY`):
            // 2.1 landed there too. `module.attr` is handled below.
            let range = self.inner_node.range();
            let attr_of = self.inner_node.parent().filter(|parent| {
                parent.kind() == "attribute"
                    && parent
                        .field("attribute")
                        .is_some_and(|attr| attr.range() == range)
            });
            let Some(object) = attr_of.and_then(|parent| parent.field("object")) else {
                return Ok(found);
            };
            // `module.attr`: 2.1 did not resolve the module, so not the
            // name in it either.
            if object.kind() != "identifier" || self.imported_name(&object.text()).is_none() {
                return Ok(found);
            }
            let node_match: NodeMatch<_> = object.into();
            let object = SgNodeRjs {
                root: Arc::clone(&self.root),
                inner_node: unsafe {
                    std::mem::transmute::<NodeMatch<'_, TSDoc>, NodeMatch<'static, TSDoc>>(
                        node_match,
                    )
                },
                _phantom: PhantomData,
            };
            let of_object = object.find_definition(ctx.clone(), Opt(None), false)?;
            let of_module = match of_object.as_object() {
                Some(definition) => self.is_2_1_module(definition)?,
                None => false,
            };
            return Ok(if of_module {
                Value::new_null(ctx.clone())
            } else {
                found
            });
        }
        // A module: 2.1 stopped at the import that names it here.
        let name = self.inner_node.text().to_string();
        let Some(binding) = self.imported_name(&name) else {
            return Ok(found);
        };
        let node_match: NodeMatch<_> = binding.into();
        let static_node_match: NodeMatch<'static, TSDoc> =
            unsafe { std::mem::transmute(node_match) };
        let result = rquickjs::Object::new(ctx.clone())?;
        result.set(
            "node",
            SgNodeRjs {
                root: Arc::clone(&self.root),
                inner_node: static_node_match,
                _phantom: PhantomData,
            },
        )?;
        result.set(
            "root",
            SgRootRjs {
                inner: Arc::clone(&self.root),
                _phantom: PhantomData,
            },
        )?;
        result.set("kind", "local")?;
        result.into_js(ctx)
    }

    /// Whether `definition` (2.2's) is one 2.1 did not resolve: in another
    /// file, and a module itself, or an import there (a module re-exported,
    /// as `from .barrel import rsa` where the barrel imports `rsa`).
    fn is_2_1_module(&self, definition: &rquickjs::Object<'js>) -> Result<bool> {
        let root: rquickjs::Class<'js, SgRootRjs<'js>> = definition.get("root")?;
        if Arc::ptr_eq(&root.borrow().inner, &self.root) {
            return Ok(false);
        }
        let node: rquickjs::Class<'js, SgNodeRjs<'js>> = definition.get("node")?;
        let whole_module = node.borrow().inner_node.parent().is_none();
        let kind: Option<String> = definition.get("kind")?;
        Ok(whole_module || kind.as_deref() == Some("import"))
    }

    /// The identifier an import in this file binds `name` with (not the
    /// module part of `from x import y`).
    fn imported_name(&self, name: &str) -> Option<ast_grep_core::Node<'_, TSDoc>> {
        self.root.grep.root().dfs().find(|candidate| {
            if candidate.kind() != "identifier" || candidate.text() != name {
                return false;
            }
            candidate
                .ancestors()
                .any(|statement| match statement.kind().as_ref() {
                    "import_statement" => true,
                    "import_from_statement" => {
                        !statement.field("module_name").is_some_and(|module| {
                            let (m, c) = (module.range(), candidate.range());
                            m.start <= c.start && c.end <= m.end
                        })
                    }
                    _ => false,
                })
        })
    }
}

unsafe impl<'js> JsLifetime<'js> for SgNodeRjs<'js> {
    type Changed<'to> = SgNodeRjs<'to>;
}

/// Helper to find the tightest node containing a byte range: from `root`,
/// go into the first child containing it until a node matches it exactly or
/// no child contains it.
#[cfg(feature = "native")]
fn find_node_at_range<'a>(
    root: &'a Node<'a, TSDoc>,
    start: usize,
    end: usize,
) -> Option<Node<'a, TSDoc>> {
    let mut current = root.get_inner_node();
    loop {
        match first_child_containing(current, start, end) {
            Some(child) => {
                if child.start_byte() == start && child.end_byte() == end {
                    return Some(root.root().adopt(child));
                }
                current = child;
            }
            None => {
                // no child contains the range, current is the tightest
                if current.start_byte() <= start && current.end_byte() >= end {
                    return Some(root.root().adopt(current));
                }
                return None;
            }
        }
    }
}

/// The first child of `node` whose range contains `start..end`.
///
/// Children are in order and do not overlap, so their ends never decrease:
/// the ones ending before `start` come first, and tree-sitter skips them
/// without making a node for each. That matters in a bundle, where one
/// function body can hold thousands of statements and every semantic answer
/// is turned back into a node this way.
#[cfg(feature = "native")]
fn first_child_containing(
    node: tree_sitter::Node<'_>,
    start: usize,
    end: usize,
) -> Option<tree_sitter::Node<'_>> {
    let mut cursor = node.walk();
    // Lands on the first child ending after `start - 1`, that is at or
    // after `start`. With `start` 0 every child is a candidate.
    let landed = if start == 0 {
        cursor.goto_first_child()
    } else {
        cursor.goto_first_child_for_byte(start - 1).is_some()
    };
    if !landed {
        return None;
    }
    loop {
        let child = cursor.node();
        if child.start_byte() > start {
            return None;
        }
        if child.end_byte() >= end {
            return Some(child);
        }
        if !cursor.goto_next_sibling() {
            return None;
        }
    }
}

impl<'js> SgNodeRjs<'js> {
    /// Up to `limit` matches under this node, in pre-order.
    fn search(&self, matcher: &JsMatcherRjs, limit: usize) -> Vec<SgNodeRjs<'js>> {
        let adopt = |node_match: NodeMatch<'_, TSDoc>| {
            let static_node_match: NodeMatch<'static, TSDoc> =
                unsafe { std::mem::transmute(node_match) };
            SgNodeRjs {
                root: self.root.clone(),
                inner_node: static_node_match,
                _phantom: PhantomData,
            }
        };
        #[cfg(feature = "native")]
        if let Some(candidates) = self.root.candidates(self.inner_node.get_node(), matcher) {
            use ast_grep_core::matcher::MatcherExt;
            return candidates
                .filter_map(|node| matcher.match_node(node))
                .take(limit)
                .map(adopt)
                .collect();
        }
        self.inner_node
            .find_all(matcher)
            .take(limit)
            .map(adopt)
            .collect()
    }
}

#[methods]
impl<'js> SgNodeRjs<'js> {
    pub fn text(&self, ctx: Ctx<'js>) -> Result<rquickjs::String<'js>> {
        let text = self.inner_node.text();
        let range = self.inner_node.range();
        large_text(&ctx, &self.root, (range.start, range.end, false), &text)
    }

    pub fn is(&self, kind: String) -> Result<bool> {
        Ok(self.inner_node.kind() == kind)
    }

    pub fn kind(&self) -> Result<String> {
        Ok(self.inner_node.kind().to_string())
    }

    pub fn range(&self, _ctx: Ctx<'js>) -> Result<JsNodeRange> {
        let start_pos_obj = self.inner_node.start_pos();
        let end_pos_obj = self.inner_node.end_pos();
        let byte_range = self.inner_node.range();

        let result = JsNodeRange {
            start: crate::ast_grep::types::JsPosition {
                line: start_pos_obj.line(),
                column: start_pos_obj.column(&self.inner_node),
                index: byte_range.start,
            },
            end: crate::ast_grep::types::JsPosition {
                line: end_pos_obj.line(),
                column: end_pos_obj.column(&self.inner_node),
                index: byte_range.end,
            },
        };
        Ok(result)
    }

    pub fn id(&self) -> Result<usize> {
        Ok(self.inner_node.node_id())
    }

    #[qjs(rename = "isLeaf")]
    pub fn is_leaf(&self) -> Result<bool> {
        Ok(self.inner_node.is_leaf())
    }

    #[qjs(rename = "isNamed")]
    pub fn is_named(&self) -> Result<bool> {
        Ok(self.inner_node.is_named())
    }

    #[qjs(rename = "isNamedLeaf")]
    pub fn is_named_leaf(&self) -> Result<bool> {
        Ok(self.inner_node.is_named_leaf())
    }

    pub fn parent(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.parent() {
            Some(node) => {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                let sg_node = SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                };
                sg_node.into_js(&ctx)
            }
            None => Ok(Value::new_null(ctx)),
        }
    }

    pub fn child(&self, nth: usize, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.child(nth) {
            Some(node) => {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                let sg_node = SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                };
                sg_node.into_js(&ctx)
            }
            None => Ok(Value::new_null(ctx)),
        }
    }

    pub fn children(&self) -> Result<Vec<SgNodeRjs<'js>>> {
        Ok(self
            .inner_node
            .children()
            .map(|node: Node<TSDoc>| {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                }
            })
            .collect())
    }

    pub fn ancestors(&self) -> Result<Vec<SgNodeRjs<'js>>> {
        Ok(self
            .inner_node
            .ancestors()
            .map(|node: Node<TSDoc>| {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                }
            })
            .collect())
    }

    pub fn next(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.next() {
            Some(node) => {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                let sg_node = SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                };
                sg_node.into_js(&ctx)
            }
            None => Ok(Value::new_null(ctx)),
        }
    }

    #[qjs(rename = "nextAll")]
    pub fn next_all(&self) -> Result<Vec<SgNodeRjs<'js>>> {
        Ok(self
            .inner_node
            .next_all()
            .map(|node: Node<TSDoc>| {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                }
            })
            .collect())
    }

    pub fn prev(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.prev() {
            Some(node) => {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                let sg_node = SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                };
                sg_node.into_js(&ctx)
            }
            None => Ok(Value::new_null(ctx)),
        }
    }

    #[qjs(rename = "prevAll")]
    pub fn prev_all(&self) -> Result<Vec<SgNodeRjs<'js>>> {
        Ok(self
            .inner_node
            .prev_all()
            .map(|node: Node<TSDoc>| {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                }
            })
            .collect())
    }

    pub fn field(&self, name: String, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.field(&name) {
            Some(node) => {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                let sg_node = SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                };
                sg_node.into_js(&ctx)
            }
            None => Ok(Value::new_null(ctx)),
        }
    }

    #[qjs(rename = "fieldChildren")]
    pub fn field_children(&self, name: String) -> Result<Vec<SgNodeRjs<'js>>> {
        Ok(self
            .inner_node
            .field_children(&name)
            .map(|node: Node<TSDoc>| {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                }
            })
            .collect())
    }

    pub fn matches(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        Ok(self.inner_node.matches(&matcher))
    }

    pub fn inside(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        Ok(self.inner_node.inside(&matcher))
    }

    pub fn has(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        Ok(self.inner_node.has(&matcher))
    }

    pub fn precedes(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        Ok(self.inner_node.precedes(&matcher))
    }

    pub fn follows(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<bool> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        Ok(self.inner_node.follows(&matcher))
    }

    #[qjs(rename = "getMatch")]
    pub fn get_match(&self, meta_var: String, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.get_env().get_match(&meta_var) {
            Some(node) => {
                let node_match: NodeMatch<_> = node.clone().into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                let sg_node = SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                };
                sg_node.into_js(&ctx)
            }
            None => Ok(Value::new_null(ctx)),
        }
    }

    #[qjs(rename = "getMultipleMatches")]
    pub fn get_multiple_matches(&self, meta_var: String) -> Result<Vec<SgNodeRjs<'js>>> {
        let matches = self.inner_node.get_env().get_multiple_matches(&meta_var);
        Ok(matches
            .into_iter()
            .map(|node| {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                SgNodeRjs {
                    root: self.root.clone(),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                }
            })
            .collect())
    }

    #[qjs(rename = "getTransformed")]
    pub fn get_transformed(&self, meta_var: String, ctx: Ctx<'js>) -> Result<Value<'js>> {
        match self.inner_node.get_env().get_transformed(&meta_var) {
            // The transformed text, not its bytes.
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned().into_js(&ctx),
            None => Ok(Value::new_null(ctx)),
        }
    }

    pub fn find(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<Value<'js>> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        match self.search(&matcher, 1).pop() {
            Some(sg_node) => sg_node.into_js(&ctx),
            None => Ok(Value::new_null(ctx)),
        }
    }

    #[qjs(rename = "findAll")]
    pub fn find_all(&self, matcher: Value<'js>, ctx: Ctx<'js>) -> Result<Vec<SgNodeRjs<'js>>> {
        let lang = get_language(&self.root.grep);
        let matcher = convert_matcher(matcher, lang, &ctx)?;
        Ok(self.search(&matcher, usize::MAX))
    }

    /// An edit that replaces this node with `text`: a string, or a node made
    /// by `root.builder` (anything whose `text()` returns a string).
    pub fn replace(&self, text: Value<'js>, ctx: Ctx<'js>) -> Result<JsEdit> {
        let byte_range = self.inner_node.range();
        Ok(JsEdit {
            start_pos: byte_range.start as u32,
            end_pos: byte_range.end as u32,
            inserted_text: replacement_text(&ctx, text)?,
            ast_edit: None,
            tree: Some(self.root.text_id()),
            file: self.root.filename.clone(),
        })
    }

    /// The file with `edits` applied, parsed again; this tree stays as it
    /// was. Edits made from the result's nodes are made on other text, and
    /// `commitEdits` here refuses them.
    pub fn edited(
        &self,
        edits: Vec<JsEdit>,
        options: Opt<Value<'js>>,
        ctx: Ctx<'js>,
    ) -> Result<SgNodeRjs<'js>> {
        if self.inner_node.parent().is_some() {
            return Err(Exception::throw_message(
                &ctx,
                "edited() is a method of the root node: root.edited(edits)",
            ));
        }
        let text = self.commit_edits(edits, options, ctx.clone())?;
        let root = SgRootRjs::try_new(
            self.language_name(),
            text,
            self.root.filename.clone(),
            self.root.target_directory.as_deref(),
        )
        .map_err(|message| Exception::throw_message(&ctx, &message))?;
        Ok(Self::root_node(&root.inner))
    }

    #[qjs(rename = "commitEdits")]
    pub fn commit_edits(
        &self,
        edits: Vec<JsEdit>,
        options: Opt<Value<'js>>,
        ctx: Ctx<'js>,
    ) -> Result<String> {
        // tree-sitter starts the root node at its first token, so the root node's text omits
        // leading blank lines, whitespace, and a BOM. Committing against that text silently
        // dropped those bytes from every file, even when `edits` was empty. When committing on
        // the root node, splice into the full document source instead so untouched bytes are
        // preserved exactly.
        let is_root = self.inner_node.parent().is_none();
        let (old_content, offset) = if is_root {
            (document_source(&self.root.grep), 0)
        } else {
            (self.inner_node.text(), self.inner_node.range().start)
        };

        let overlaps = overlaps_option(&ctx, options.0)?;
        let tree = self.root.text_id();
        let compat = crate::ast_grep::compat::of(&ctx).is_some();
        if !compat
            && edits
                .iter()
                .any(|edit| edit.tree().is_some_and(|other| other != tree))
        {
            return Err(Exception::throw_message(
                &ctx,
                "commitEdits: an edit was made on other text than this, such as the result of root.edited(); \
                 commit edits on the tree whose nodes made them",
            ));
        }
        let edits: Vec<_> = edits.into_iter().map(JsEdit::into_splice).collect();
        // The check of a root's output reparses only what these edits changed.
        #[cfg(feature = "native")]
        let primed = is_root.then(|| edits.clone());
        let spliced = crate::ast_grep::splice::splice(&old_content, offset, edits, overlaps)
            .map_err(|message| Exception::throw_message(&ctx, &message))?;
        #[cfg(feature = "native")]
        if let Some(edits) = primed {
            crate::ast_grep::check::prime(&spliced.text, &self.root.grep, edits, overlaps);
        }
        if is_root {
            crate::ast_grep::check::remember(&spliced.text, spliced.origins);
        }
        Ok(spliced.text)
    }

    pub fn debug(&self) -> Result<String> {
        fn format_node<D: ast_grep_core::Doc>(
            node: &ast_grep_core::Node<D>,
            indent: usize,
        ) -> String {
            let indent_str = "  ".repeat(indent);
            let kind = node.kind();
            let is_named = node.is_named();

            let mut result = String::new();

            if is_named {
                let text = node.text();
                let has_children = node.children().next().is_some();

                if has_children {
                    result.push_str(&format!("{indent_str}{kind}:\n"));
                    for child in node.children() {
                        result.push_str(&format_node(&child, indent + 1));
                    }
                } else {
                    // Leaf named node — show text inline
                    let display_text = if text.len() > 40 {
                        match text.char_indices().nth(40) {
                            Some((idx, _)) => format!("{}...", &text[..idx]),
                            None => text.to_string(),
                        }
                    } else {
                        text.to_string()
                    };
                    result.push_str(&format!("{indent_str}{kind}: {display_text:?}\n"));
                }
            } else {
                // Anonymous node (punctuation, keywords)
                let text = node.text();
                result.push_str(&format!("{indent_str}[{text:?}]\n"));
            }

            result
        }

        let node: ast_grep_core::Node<TSDoc> = self.inner_node.clone().into();
        Ok(format_node(&node, 0))
    }

    #[qjs(rename = "getRoot")]
    pub fn get_root(&self, _ctx: Ctx<'js>) -> Result<SgRootRjs<'js>> {
        Ok(SgRootRjs {
            inner: Arc::clone(&self.root),
            _phantom: PhantomData,
        })
    }

    /// Get the definition of the symbol at this node's position.
    ///
    /// Returns an object with:
    /// - `node`: The SgNode at the definition location
    /// - `root`: The SgRoot for the file containing the definition
    ///
    /// Returns null if:
    /// - No semantic provider is configured
    /// - No symbol is found at this position
    /// - The definition cannot be resolved (e.g., external symbol)
    /// Hidden from JavaScript: `symbols(lang).definition` answers through
    /// it, and 2.1 compatibility mode's `node.definition()` (`compat.rs`).
    #[qjs(skip)]
    pub fn definition(
        &self,
        ctx: Ctx<'js>,
        options: Opt<rquickjs::Object<'js>>,
    ) -> Result<Value<'js>> {
        crate::sandbox::runtime_module::experimental(&ctx, "symbols(lang).definition");
        self.find_definition(ctx, options, true)
    }

    /// `node.definition()` was removed in 2.2: say what to use instead of
    /// "not a function". 2.1 compatibility mode puts 2.1's in its place
    /// (`compat.rs`).
    #[qjs(rename = "definition")]
    pub fn definition_removed(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        Err(Exception::throw_type(
            &ctx,
            "node.definition() was removed in 2.2: use symbols(lang).definition.get(node) from codemod/semantic (`codemod workflow upgrade` rewrites it)",
        ))
    }

    /// `node.references()` was removed in 2.2, as [`Self::definition_removed`].
    #[qjs(rename = "references")]
    pub fn references_removed(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        Err(Exception::throw_type(
            &ctx,
            "node.references() was removed in 2.2: use symbols(lang).references.get(node) from codemod/semantic (`codemod workflow upgrade` rewrites it)",
        ))
    }

    /// [`Self::definition`] without the notice. `checked`: refuse a file
    /// the step already edited, whose analysis is out of date (2.1 answered
    /// from it anyway).
    #[qjs(skip)]
    pub(crate) fn find_definition(
        &self,
        ctx: Ctx<'js>,
        options: Opt<rquickjs::Object<'js>>,
        checked: bool,
    ) -> Result<Value<'js>> {
        #[cfg(not(feature = "native"))]
        {
            let _ = (options, checked);
            return Ok(Value::new_null(ctx));
        }
        #[cfg(feature = "native")]
        {
            let provider = match &self.root.semantic_provider {
                Some(p) => p,
                None => return Ok(Value::new_null(ctx)),
            };

            let file_path = match &self.root.filename {
                Some(f) => std::path::PathBuf::from(f),
                None => return Ok(Value::new_null(ctx)),
            };
            if let Some(message) = checked
                .then(|| {
                    self.root
                        .edited_in_this_step(&**provider, &file_path, "definition")
                })
                .flatten()
            {
                return Err(Exception::throw_message(&ctx, &message));
            }

            // Parse options
            let (resolve_external, follow) = match options.0 {
                Some(opts) => (
                    opts.get::<_, Option<bool>>("resolveExternal")?
                        .unwrap_or(true),
                    opts.get::<_, Option<bool>>("follow")?.unwrap_or(false),
                ),
                None => (true, false),
            };

            let def_options = language_core::DefinitionOptions { resolve_external };

            let byte_range = self.inner_node.range();
            let range =
                language_core::ByteRange::new(byte_range.start as u32, byte_range.end as u32);

            let get = |path: &std::path::Path, range| {
                super::compat::symbol_query(&ctx, || {
                    provider.get_definition(path, range, def_options)
                })
                .map_err(|e| {
                    Exception::throw_message(&ctx, &format!("Failed to get definition: {}", e))
                })
            };
            let mut found = get(&file_path, range)?;
            // `follow`: a use of an imported name lands on its import binding
            // in this file; ask again from there to reach the declaration.
            if follow {
                for _ in 0..8 {
                    let Some(def) = &found else { break };
                    if def.kind != language_core::DefinitionKind::Local
                        || def.location.kind != language_core::SymbolKind::Import
                    {
                        break;
                    }
                    match get(&def.location.file_path, def.location.range)? {
                        Some(next) if next.location != def.location => found = Some(next),
                        Some(_) => break,
                        // The import names something its module does not
                        // export: no definition, not the import binding.
                        None => {
                            found = None;
                            break;
                        }
                    }
                }
            }
            match found {
                Some(def_result) => self.definition_object(&ctx, &file_path, &def_result),
                None => Ok(Value::new_null(ctx)),
            }
        }
    }

    /// Find all references to the symbol at this node's position.
    ///
    /// Returns an array of objects, one per file, each containing:
    /// - `root`: The SgRoot for the file
    /// - `nodes`: Array of SgNode objects for each reference in that file
    ///
    /// Returns an empty array if:
    /// - No semantic provider is configured
    /// - No symbol is found at this position
    ///
    /// In lightweight mode, this only searches files that have been processed.
    /// In accurate mode, this searches the entire workspace.
    /// Hidden from JavaScript: `symbols(lang).references` answers through
    /// it, and 2.1 compatibility mode's `node.references()` (`compat.rs`).
    #[qjs(skip)]
    pub fn references(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        crate::sandbox::runtime_module::experimental(&ctx, "symbols(lang).references");
        self.find_references(ctx, true)
    }

    /// [`Self::references`] without the notice; `checked` as for
    /// [`Self::find_definition`].
    #[qjs(skip)]
    pub(crate) fn find_references(&self, ctx: Ctx<'js>, checked: bool) -> Result<Value<'js>> {
        #[cfg(not(feature = "native"))]
        {
            let _ = checked;
            return rquickjs::Array::new(ctx.clone())?.into_js(&ctx);
        }
        #[cfg(feature = "native")]
        {
            let provider = match &self.root.semantic_provider {
                Some(p) => p,
                None => return rquickjs::Array::new(ctx.clone())?.into_js(&ctx),
            };

            let file_path = match &self.root.filename {
                Some(f) => std::path::PathBuf::from(f),
                None => return rquickjs::Array::new(ctx.clone())?.into_js(&ctx),
            };
            if let Some(message) = checked
                .then(|| {
                    self.root
                        .edited_in_this_step(&**provider, &file_path, "references")
                })
                .flatten()
            {
                return Err(Exception::throw_message(&ctx, &message));
            }

            let byte_range = self.inner_node.range();
            let range =
                language_core::ByteRange::new(byte_range.start as u32, byte_range.end as u32);

            match super::compat::symbol_query(&ctx, || provider.find_references(&file_path, range))
            {
                Ok(refs_result) => {
                    let result_array = rquickjs::Array::new(ctx.clone())?;

                    for (idx, file_refs) in refs_result.files.iter().enumerate() {
                        let is_same_file = file_refs.file_path == file_path;

                        let file_obj = rquickjs::Object::new(ctx.clone())?;

                        if is_same_file {
                            // Use existing root for same file
                            let sg_root = SgRootRjs {
                                inner: Arc::clone(&self.root),
                                _phantom: PhantomData,
                            };
                            file_obj.set("root", sg_root)?;

                            // Find nodes for each location
                            let nodes_array = rquickjs::Array::new(ctx.clone())?;
                            let root_node = self.root.grep.root();

                            for (node_idx, loc) in file_refs.locations.iter().enumerate() {
                                if let Some(node) = find_node_at_range(
                                    &root_node,
                                    loc.range.start as usize,
                                    loc.range.end as usize,
                                ) {
                                    let node_match: NodeMatch<_> = node.into();
                                    let static_node_match: NodeMatch<'static, TSDoc> =
                                        unsafe { std::mem::transmute(node_match) };

                                    let sg_node = SgNodeRjs {
                                        root: Arc::clone(&self.root),
                                        inner_node: static_node_match,
                                        _phantom: PhantomData,
                                    };
                                    nodes_array.set(node_idx, sg_node)?;
                                }
                            }
                            file_obj.set("nodes", nodes_array)?;
                        } else {
                            // Create new root for different file
                            let lang_str = detect_language_from_path(&file_refs.file_path);
                            let lang = match Lang::from_str(&lang_str) {
                                Ok(l) => l,
                                Err(_) => continue, // Skip files with unsupported languages
                            };
                            let ranges: Vec<(usize, usize)> = file_refs
                                .locations
                                .iter()
                                .map(|loc| (loc.range.start as usize, loc.range.end as usize))
                                .collect();
                            let (text, ranges) = text_as_the_run_has_it(
                                &ctx,
                                &file_refs.file_path,
                                &file_refs.content,
                                &ranges,
                            );
                            let grep = parses::parse(&file_refs.file_path, &text, lang);

                            if let Ok(new_root) = SgRootRjs::try_new_with_semantic(
                                grep,
                                Some(file_refs.file_path.to_string_lossy().to_string()),
                                self.root.semantic_provider.clone(),
                                self.root.current_file_path.clone(),
                                self.root.target_directory.as_deref(),
                            ) {
                                file_obj.set("root", new_root.clone())?;

                                // Find nodes for each location
                                let nodes_array = rquickjs::Array::new(ctx.clone())?;
                                let root_node = new_root.inner.grep.root();

                                for (node_idx, (start, end)) in ranges.iter().enumerate() {
                                    if let Some(node) = find_node_at_range(&root_node, *start, *end)
                                    {
                                        let node_match: NodeMatch<_> = node.into();
                                        let static_node_match: NodeMatch<'static, TSDoc> =
                                            unsafe { std::mem::transmute(node_match) };

                                        let sg_node = SgNodeRjs {
                                            root: Arc::clone(&new_root.inner),
                                            inner_node: static_node_match,
                                            _phantom: PhantomData,
                                        };
                                        nodes_array.set(node_idx, sg_node)?;
                                    }
                                }
                                file_obj.set("nodes", nodes_array)?;
                            } else {
                                // Skip files we can't parse
                                continue;
                            }
                        }

                        result_array.set(idx, file_obj)?;
                    }

                    result_array.into_js(&ctx)
                }
                Err(e) => Err(Exception::throw_message(
                    &ctx,
                    &format!("Failed to find references: {}", e),
                )),
            }
        }
    }

    /// A string naming this node across answers and roots: its file, range
    /// and kind. Two nodes with the same key are the same syntax node, even
    /// when they come from different queries (which wrap nodes in new
    /// objects, and other files in new roots). Use it in a Set or Map.
    #[qjs(rename = "key")]
    pub fn key(&self) -> String {
        let range = self.inner_node.range();
        format!(
            "{}:{}-{}:{}",
            self.root.canonical_filename(),
            range.start,
            range.end,
            self.inner_node.kind()
        )
    }

    /// The node in JSON, as in a step's result: its key. A later step makes
    /// it a node again with `root.nodeByKey(key)`, or passes the key where
    /// an analysis takes a node.
    #[qjs(rename = "toJSON")]
    pub fn to_json(&self) -> String {
        self.key()
    }

    /// Whether `other` is this node or inside it (same file, its range within
    /// this one's), even when it comes from another query or root. False for
    /// anything but an SgNode.
    #[qjs(rename = "contains")]
    pub fn contains(&self, other: Value<'js>) -> bool {
        rquickjs::Class::<SgNodeRjs>::from_value(&other).is_ok_and(|other| {
            let other = other.borrow();
            let (outer, inner) = (self.inner_node.range(), other.inner_node.range());
            self.root.canonical_filename() == other.root.canonical_filename()
                && outer.start <= inner.start
                && inner.end <= outer.end
        })
    }

    /// Whether `other` is the same syntax node (same file, range and kind),
    /// even from another query or root. False for anything but an SgNode.
    #[qjs(rename = "equals")]
    pub fn equals(&self, other: Value<'js>) -> bool {
        rquickjs::Class::<SgNodeRjs>::from_value(&other)
            .is_ok_and(|other| other.borrow().key() == self.key())
    }

    /// Functions called from the function (or by the call) at this node.
    ///
    /// Returns an array of `{ node, root, name, resolved, via, depth, callSite }`.
    /// A call whose callee is not a function in the workspace comes back with
    /// `resolved: false` and the call as its `node`.
    #[qjs(skip)]
    pub fn callees(&self, ctx: Ctx<'js>, options: Opt<Value<'js>>) -> Result<Value<'js>> {
        self.call_graph(ctx, options, true)
    }

    /// Functions that call the function at this node. Needs workspace scope
    /// to see callers in other files.
    #[qjs(skip)]
    pub fn callers(&self, ctx: Ctx<'js>, options: Opt<Value<'js>>) -> Result<Value<'js>> {
        self.call_graph(ctx, options, false)
    }

    /// Places that change the variable at this node, or the object it holds.
    ///
    /// `options.after` (an SgNode in the same file) keeps only the mutations
    /// that can run after that node. Returns an array of
    /// `{ node, root, kind, confidence, name, deferred, viaAlias }`.
    #[qjs(skip)]
    pub fn mutations(&self, ctx: Ctx<'js>, options: Opt<Value<'js>>) -> Result<Value<'js>> {
        #[cfg(not(feature = "native"))]
        {
            let _ = options;
            return Err(Exception::throw_message(&ctx, &not_in_wasm("mutations")));
        }
        #[cfg(feature = "native")]
        {
            let result = rquickjs::Array::new(ctx.clone())?;
            let SemanticQuery {
                provider,
                file_path,
                range,
                ..
            } = self
                .semantic_query("mutations")
                .map_err(|message| Exception::throw_message(&ctx, &message))?;

            let mut after = None;
            if let Some(opts) = query_options(&ctx, options, "mutations", &["after"])? {
                let value: Value = opts.get("after")?;
                if !value.is_undefined() && !value.is_null() {
                    let Ok(node) = rquickjs::Class::<SgNodeRjs>::from_value(&value) else {
                        return Err(Exception::throw_type(
                            &ctx,
                            "mutations({ after }): `after` must be an SgNode. For a flow step or \
                             a call-graph entry, pass its `.node`.",
                        ));
                    };
                    let node = node.borrow();
                    let same_file = Arc::ptr_eq(&node.root, &self.root)
                        || (node.root.filename.is_some()
                            && node.root.filename == self.root.filename
                            && node.root.grep.root().text() == self.root.grep.root().text());
                    if !same_file {
                        return Err(Exception::throw_range(
                            &ctx,
                            &format!(
                                "mutations({{ after }}): `after` is in {}, not in this node's \
                                 file ({}). Mutations are found within one file.",
                                node.root.filename.as_deref().unwrap_or("a string"),
                                self.root.filename.as_deref().unwrap_or("?"),
                            ),
                        ));
                    }
                    let node_range = node.inner_node.range();
                    after = Some(language_core::ByteRange::new(
                        node_range.start as u32,
                        node_range.end as u32,
                    ));
                }
            }

            let found = provider
                .get_mutations(&file_path, range, language_core::MutationOptions { after })
                .map_err(|e| self.query_error(&ctx, "mutations", "Failed to find mutations", e))?;
            let mut count = 0;
            for mutation in &found.mutations {
                let Some(node) = Self::node_in(&self.root, mutation.range) else {
                    continue;
                };
                let object = rquickjs::Object::new(ctx.clone())?;
                object.set("node", node)?;
                object.set(
                    "root",
                    SgRootRjs {
                        inner: Arc::clone(&self.root),
                        _phantom: PhantomData,
                    },
                )?;
                object.set("kind", mutation.kind.as_str())?;
                object.set("confidence", mutation.confidence.as_str())?;
                object.set("name", or_null(&ctx, mutation.name.clone())?)?;
                object.set("deferred", mutation.deferred)?;
                object.set("viaAlias", mutation.via_alias)?;
                result.set(count, object)?;
                count += 1;
            }
            result.into_js(&ctx)
        }
    }

    /// The type of the expression at this node's range, printed by the
    /// TypeScript 7 checker. Experimental; JavaScript/TypeScript in workspace
    /// scope with types on (`types: "ts7"`).
    ///
    /// Returns null if:
    /// - No semantic provider is configured
    /// - Types are off, or no expression has exactly this range
    #[qjs(skip)]
    pub fn type_info(&self, ctx: Ctx<'js>) -> Result<Value<'js>> {
        #[cfg(not(feature = "native"))]
        {
            return Ok(Value::new_null(ctx));
        }
        #[cfg(feature = "native")]
        {
            let provider = match &self.root.semantic_provider {
                Some(p) => p,
                None => return Ok(Value::new_null(ctx)),
            };

            let file_path = match &self.root.filename {
                Some(f) => std::path::PathBuf::from(f),
                None => return Ok(Value::new_null(ctx)),
            };
            if let Some(message) =
                self.root
                    .edited_in_this_step(&**provider, &file_path, "typeInfo")
            {
                return Err(Exception::throw_message(&ctx, &message));
            }

            let byte_range = self.inner_node.range();
            let range =
                language_core::ByteRange::new(byte_range.start as u32, byte_range.end as u32);

            match provider.get_type(&file_path, range) {
                Ok(Some(type_str)) => type_str.into_js(&ctx),
                Ok(None) => Ok(Value::new_null(ctx)),
                // Says itself what to change.
                Err(e @ language_core::SemanticError::Unsupported { .. }) => {
                    Err(Exception::throw_message(&ctx, &e.to_string()))
                }
                Err(e) => Err(Exception::throw_message(
                    &ctx,
                    &format!("Failed to get type: {}", e),
                )),
            }
        }
    }
}

/// Per-worker memo for one-hop flow in a workflow's read-only semantic
/// snapshot. Keep native results, not JS objects that a caller can mutate.
#[cfg(feature = "native")]
#[derive(Default)]
pub(crate) struct FlowHopCache(std::cell::RefCell<FlowHopCacheState>);

#[cfg(feature = "native")]
// SAFETY: The cache only owns native provider and result data, never JS values.
unsafe impl<'js> JsLifetime<'js> for FlowHopCache {
    type Changed<'to> = FlowHopCache;
}

#[cfg(feature = "native")]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct FlowHopKey {
    path: std::path::PathBuf,
    range: language_core::ByteRange,
    backward: bool,
    call_steps: bool,
    skip_caller_steps: bool,
}

#[cfg(feature = "native")]
struct SemanticQuery {
    provider: Arc<dyn SemanticProvider>,
    file_path: std::path::PathBuf,
    range: language_core::ByteRange,
    pinned: bool,
}

#[cfg(feature = "native")]
#[derive(Default)]
struct FlowHopCacheState {
    provider: Option<Arc<dyn SemanticProvider>>,
    entries: std::collections::HashMap<FlowHopKey, Arc<language_core::FlowResult>>,
    weight: usize,
}

#[cfg(feature = "native")]
impl FlowHopCache {
    fn get(
        &self,
        key: &FlowHopKey,
        provider: &Arc<dyn SemanticProvider>,
    ) -> Option<Arc<language_core::FlowResult>> {
        let state = self.0.borrow();
        if state
            .provider
            .as_ref()
            .is_some_and(|p| Arc::ptr_eq(p, provider))
        {
            state.entries.get(key).cloned()
        } else {
            None
        }
    }

    fn insert(
        &self,
        key: FlowHopKey,
        provider: &Arc<dyn SemanticProvider>,
        flow: &Arc<language_core::FlowResult>,
    ) {
        // Bound both empty and high-fan-out answers. Source texts are
        // shared with the provider and do not need to be copied per hop.
        const MAX_WEIGHT: usize = 64_000;
        let weight = 1 + flow.files.iter().map(|f| 1 + f.steps.len()).sum::<usize>();
        if weight > MAX_WEIGHT / 16 {
            return;
        }
        let mut state = self.0.borrow_mut();
        if state.weight + weight > MAX_WEIGHT
            || !state
                .provider
                .as_ref()
                .is_some_and(|p| Arc::ptr_eq(p, provider))
        {
            state.entries.clear();
            state.weight = 0;
            state.provider = Some(Arc::clone(provider));
        }
        state.entries.insert(key, Arc::clone(flow));
        state.weight += weight;
    }
}

#[cfg(all(test, feature = "native"))]
mod flow_hop_cache_tests {
    use super::{FlowHopCache, SemanticProvider};
    use language_core::{ByteRange, FlowResult, NoopSemanticProvider};
    use std::sync::Arc;

    #[test]
    fn cached_hops_are_specific_to_the_provider_and_crossing_context() {
        let cache = FlowHopCache::default();
        let provider: Arc<dyn SemanticProvider> = Arc::new(NoopSemanticProvider::default());
        let other: Arc<dyn SemanticProvider> = Arc::new(NoopSemanticProvider::default());
        let flow = Arc::new(FlowResult::default());
        let range = ByteRange::new(2, 8);
        let key = super::FlowHopKey {
            path: "a.js".into(),
            range,
            backward: true,
            call_steps: true,
            skip_caller_steps: false,
        };
        cache.insert(key.clone(), &provider, &flow);
        assert!(Arc::ptr_eq(&cache.get(&key, &provider).unwrap(), &flow));
        assert!(cache.get(&key, &other).is_none());
        assert!(cache
            .get(
                &super::FlowHopKey {
                    skip_caller_steps: true,
                    ..key
                },
                &provider
            )
            .is_none());
    }
}

/// The roots one semantic answer's nodes share, by file; `None` for a file
/// that could not be parsed.
#[cfg(feature = "native")]
type AnswerRoots = std::collections::HashMap<std::path::PathBuf, Option<Arc<SgRootInner>>>;

/// The queries behind `dataflow`, `callees` and `callers`.
impl<'js> SgNodeRjs<'js> {
    #[cfg(feature = "native")]
    pub(crate) fn flow_hop(
        &self,
        ctx: Ctx<'js>,
        backward: bool,
        call_steps: bool,
        skip_caller_steps: bool,
        contextual: bool,
    ) -> Result<Value<'js>> {
        let result = rquickjs::Array::new(ctx.clone())?;
        let SemanticQuery {
            provider,
            file_path,
            range,
            pinned,
        } = self
            .semantic_query(if backward { "flowsFrom" } else { "flowsTo" })
            .map_err(|message| Exception::throw_message(&ctx, &message))?;

        let flow_options = language_core::FlowOptions {
            one_hop: true,
            across_calls: !call_steps,
            call_steps,
            skip_caller_steps: call_steps && skip_caller_steps,
            direction: if backward {
                language_core::FlowDirection::Backward
            } else {
                language_core::FlowDirection::Forward
            },
            ..Default::default()
        };
        let method = if backward { "flowsFrom" } else { "flowsTo" };
        // Opt-in, including for JSONL runs: the CLI logger owns routing.
        const TIMING_TARGET: &str = "codemod::data_flow_timing";
        let started = log::log_enabled!(target: TIMING_TARGET, log::Level::Trace)
            .then(std::time::Instant::now);
        // Only memoize after the provider verifies this root against
        // its pinned text. In particular, an edited or out-of-scope
        // root cannot use a previous answer for the same path.
        let cache = if pinned && !contextual {
            ctx.userdata::<FlowHopCache>()
        } else {
            None
        };
        let key = cache.as_ref().map(|_| FlowHopKey {
            path: file_path.clone(),
            range,
            backward,
            call_steps,
            skip_caller_steps: flow_options.skip_caller_steps,
        });
        let cached = cache
            .as_deref()
            .zip(key.as_ref())
            .and_then(|(cache, key)| cache.get(key, &provider));
        let cache_hit = cached.is_some();
        let flow = if let Some(flow) = cached {
            flow
        } else {
            match provider.get_data_flow(&file_path, range, flow_options) {
                Ok(flow) => {
                    let flow = Arc::new(flow);
                    if let Some((cache, key)) = cache.as_deref().zip(key) {
                        cache.insert(key, &provider, &flow);
                    }
                    flow
                }
                // An expression the analysis does not track (in a type
                // position: `typeof import("./x")`, `x as T`'s type) has no
                // flow: `[]`, not an error. Statements and declarations throw.
                Err(language_core::SemanticError::NotApplicable { .. })
                    if is_expression_kind(&self.inner_node.kind()) =>
                {
                    Arc::new(language_core::FlowResult::default())
                }
                Err(e) => {
                    return Err(self.query_error(&ctx, method, "Failed to follow data flow", e))
                }
            }
        };

        drop(cache);
        let engine_us = started.map(|start| start.elapsed().as_micros());
        let mut roots = AnswerRoots::new();
        let mut steps = Vec::new();
        for (file_index, file) in flow.files.iter().enumerate() {
            if file.steps.is_empty() {
                continue;
            }
            let Some(root) = self.root_for(&mut roots, &file.file_path, || {
                Some(file.content.to_string())
            }) else {
                continue;
            };
            for (step_index, step) in file.steps.iter().enumerate() {
                if let Some(node) = Self::node_in(&root, step.range) {
                    steps.push(((file_index, step_index), step, node, Arc::clone(&root)));
                }
            }
        }
        steps.sort_by_key(|(_, step, _, _)| step.depth);

        // `from` points at another step object: make them all first.
        let mut objects = std::collections::HashMap::new();
        let mut links = Vec::new();
        for (index, (at, step, node, root)) in steps.into_iter().enumerate() {
            let object = rquickjs::Object::new(ctx.clone())?;
            objects.insert(at, object.clone());
            links.push((
                object.clone(),
                step.from.map(|from| {
                    let file = step.from_file.map_or(at.0, |file| file as usize);
                    (file, from as usize)
                }),
            ));
            object.set("node", node)?;
            object.set(
                "root",
                SgRootRjs {
                    inner: root,
                    _phantom: PhantomData,
                },
            )?;
            object.set("kind", step.kind.as_str())?;
            object.set("via", step.via.as_str())?;
            object.set("name", or_null(&ctx, step.name.clone())?)?;
            object.set("index", or_null(&ctx, step.index)?)?;
            object.set("depth", step.depth)?;
            object.set("boundary", step.boundary)?;
            if step.stop {
                object.set("stop", true)?;
            }
            match step.crossing {
                Some(language_core::Crossing::Into) => object.set("crossing", "into")?,
                Some(language_core::Crossing::Out) => object.set("crossing", "out")?,
                None => {}
            }
            result.set(index, object)?;
        }
        for (object, from) in links {
            match from.and_then(|at| objects.get(&at)) {
                Some(previous) => object.set("from", previous.clone())?,
                None => object.set("from", Value::new_null(ctx.clone()))?,
            }
        }
        result.as_object().set("truncated", flow.truncated)?;
        if let (Some(start), Some(engine_us)) = (started, engine_us) {
            log::trace!(
                target: TIMING_TARGET,
                "method={method} path={file_path:?} start={} end={} files={} steps={} engine_us={engine_us} total_us={} caller_steps={} call_steps={call_steps} origin={:?} cache_hit={cache_hit}",
                range.start,
                range.end,
                flow.files.len(),
                result.len(),
                start.elapsed().as_micros(),
                call_steps && !skip_caller_steps,
                self.root.current_file_path,
            );
        }
        result.into_js(&ctx)
    }

    fn call_graph(
        &self,
        ctx: Ctx<'js>,
        options: Opt<Value<'js>>,
        callees: bool,
    ) -> Result<Value<'js>> {
        #[cfg(not(feature = "native"))]
        {
            let _ = options;
            let method = if callees { "callees" } else { "callers" };
            return Err(Exception::throw_message(&ctx, &not_in_wasm(method)));
        }
        #[cfg(feature = "native")]
        {
            let result = rquickjs::Array::new(ctx.clone())?;
            let SemanticQuery {
                provider,
                file_path,
                range,
                ..
            } = self
                .semantic_query(if callees { "callees" } else { "callers" })
                .map_err(|message| Exception::throw_message(&ctx, &message))?;

            let mut graph_options = language_core::CallGraphOptions {
                direction: if callees {
                    language_core::CallGraphDirection::Callees
                } else {
                    language_core::CallGraphDirection::Callers
                },
                ..Default::default()
            };
            let method = if callees { "callees" } else { "callers" };
            if let Some(opts) =
                query_options(&ctx, options, method, &["transitive", "maxDepth", "stopAt"])?
            {
                graph_options.transitive =
                    opts.get::<_, Option<bool>>("transitive")?.unwrap_or(false);
                graph_options.max_depth = max_depth(&ctx, &opts, method)?;
                graph_options.stop_at = stop_at(
                    &ctx,
                    &opts,
                    method,
                    language_core::CallEdgeKind::ALL,
                    language_core::CallEdgeKind::as_str,
                )?;
            }

            let graph = provider
                .get_call_graph(&file_path, range, graph_options)
                .map_err(|e| self.query_error(&ctx, method, "Failed to walk the call graph", e))?;

            // Call sites can sit in files that have no entry of their own.
            let contents: std::collections::HashMap<&std::path::Path, &str> = graph
                .files
                .iter()
                .map(|file| (file.file_path.as_path(), file.content.as_str()))
                .collect();
            let mut roots = AnswerRoots::new();
            let mut entries = Vec::new();
            for file in &graph.files {
                let Some(root) =
                    self.root_for(&mut roots, &file.file_path, || Some(file.content.clone()))
                else {
                    continue;
                };
                for entry in &file.entries {
                    if let Some(node) = Self::node_in(&root, entry.range) {
                        entries.push((entry, node, Arc::clone(&root)));
                    }
                }
            }
            entries.sort_by_key(|(entry, _, _)| entry.depth);

            for (index, (entry, node, root)) in entries.into_iter().enumerate() {
                let object = rquickjs::Object::new(ctx.clone())?;
                object.set("node", node)?;
                object.set(
                    "root",
                    SgRootRjs {
                        inner: root,
                        _phantom: PhantomData,
                    },
                )?;
                object.set("name", or_null(&ctx, entry.name.clone())?)?;
                object.set("resolved", entry.resolved)?;
                object.set("via", entry.via.as_str())?;
                object.set("depth", entry.depth)?;
                // Types on: where the checker says an unresolved call's
                // member is declared (a library `.d.ts`, an interface).
                if let Some(declaration) = &entry.declaration {
                    let found = (|| {
                        let root = self.root_for(&mut roots, &declaration.file_path, || {
                            text_of(&contents, &declaration.file_path)
                        })?;
                        let node = Self::node_in(&root, declaration.range)?;
                        Some((node, root))
                    })();
                    if let Some((node, root)) = found {
                        let target = rquickjs::Object::new(ctx.clone())?;
                        target.set("node", node)?;
                        target.set(
                            "root",
                            SgRootRjs {
                                inner: root,
                                _phantom: PhantomData,
                            },
                        )?;
                        target.set("name", or_null(&ctx, declaration.name.clone())?)?;
                        object.set("declaration", target)?;
                    }
                }

                let call_site = entry.call_site.as_ref().and_then(|(path, call_range)| {
                    let root = self.root_for(&mut roots, path, || text_of(&contents, path))?;
                    let node = Self::node_in(&root, *call_range)?;
                    Some((node, root))
                });
                if !callees {
                    let callee = entry.callee.as_ref().and_then(|callee| {
                        let root = self.root_for(&mut roots, &callee.file_path, || {
                            text_of(&contents, &callee.file_path)
                        })?;
                        let node = Self::node_in(&root, callee.range)?;
                        Some((node, root, callee.name.clone()))
                    });
                    match callee {
                        Some((node, root, name)) => {
                            let callee = rquickjs::Object::new(ctx.clone())?;
                            callee.set("node", node)?;
                            callee.set(
                                "root",
                                SgRootRjs {
                                    inner: root,
                                    _phantom: PhantomData,
                                },
                            )?;
                            callee.set("name", or_null(&ctx, name)?)?;
                            object.set("callee", callee)?;
                        }
                        None => object.set("callee", Value::new_null(ctx.clone()))?,
                    }
                }
                match call_site {
                    Some((node, root)) => {
                        let site = rquickjs::Object::new(ctx.clone())?;
                        site.set("node", node)?;
                        site.set(
                            "root",
                            SgRootRjs {
                                inner: root,
                                _phantom: PhantomData,
                            },
                        )?;
                        object.set("callSite", site)?;
                    }
                    None => {
                        // The call graph always records the call; only an
                        // unreadable file can lose it.
                        let path = entry
                            .call_site
                            .as_ref()
                            .map(|(path, _)| path.display().to_string())
                            .unwrap_or_default();
                        return Err(Exception::throw_message(
                            &ctx,
                            &format!(
                                "{}(): could not read {} to find the call for `{}`",
                                if callees { "callees" } else { "callers" },
                                path,
                                entry.name.as_deref().unwrap_or("?"),
                            ),
                        ));
                    }
                }
                result.set(index, object)?;
            }
            result.as_object().set("truncated", graph.truncated)?;
            let unparsed = rquickjs::Array::new(ctx.clone())?;
            for (index, file) in graph.unparsed.iter().enumerate() {
                let object = rquickjs::Object::new(ctx.clone())?;
                object.set("path", file.file_path.to_string_lossy().to_string())?;
                object.set("message", file.message.clone())?;
                unparsed.set(index, object)?;
            }
            result.as_object().set("unparsed", unparsed)?;
            result.into_js(&ctx)
        }
    }
}

#[cfg(feature = "native")]
impl<'js> SgNodeRjs<'js> {
    pub(crate) fn with_call_site<T>(
        &self,
        ctx: &Ctx<'js>,
        site: &Self,
        query: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let queried = self
            .semantic_query("get(node, { from })")
            .map_err(|err| Exception::throw_type(ctx, &err))?;
        let site = site
            .semantic_query("get(node, { from })")
            .map_err(|err| Exception::throw_type(ctx, &err))?;
        if !Arc::ptr_eq(&queried.provider, &site.provider) {
            return Err(Exception::throw_type(
                ctx,
                "get(node, { from }): the node and call must share one semantic workspace",
            ));
        }
        language_javascript::at_call_site(site.file_path, site.range, query)
    }

    /// The object `definition()` returns. See [`definition_value`].
    fn definition_object(
        &self,
        ctx: &Ctx<'js>,
        file_path: &std::path::Path,
        def_result: &language_core::DefinitionResult,
    ) -> Result<Value<'js>> {
        definition_value(ctx, &self.root, file_path, def_result)
    }

    /// The provider, file and byte range a data-flow or call-graph query
    /// about this node needs, or why the query cannot run here and what to do.
    ///
    /// These queries throw rather than answer `[]`: an empty answer reads as
    /// "no callers" or "no sources", which a codemod may act on.
    fn semantic_query(&self, method: &str) -> std::result::Result<SemanticQuery, String> {
        let lang = get_language(&self.root.grep);
        let supported = matches!(
            lang,
            Lang::Static(
                ast_grep_language::SupportLang::JavaScript
                    | ast_grep_language::SupportLang::TypeScript
                    | ast_grep_language::SupportLang::Tsx
                    | ast_grep_language::SupportLang::Python
                    | ast_grep_language::SupportLang::Rust
            )
        );
        if !supported {
            return Err(format!(
                "{method}() supports JavaScript, TypeScript, Python and Rust only, and this file is parsed as {lang}."
            ));
        }
        let Some(filename) = self.root.filename.as_ref() else {
            return Err(format!(
                "{method}() needs the file this node is in, and its root has no path: it was \
                 parsed from a string. Query a root the step parsed from a file (in forEachFile, \
                 `parse(file)`)."
            ));
        };
        let Some(provider) = self.root.semantic_provider.clone() else {
            return Err(format!(
                "{method}() needs semantic analysis, and it is off for this code. Pass \
                 `--semantic-workspace <dir>` to `codemod jssg run` (workflows always have it)."
            ));
        };
        let file_path = std::path::PathBuf::from(filename);
        let snapshot = provider.snapshot_content(&file_path);
        if let Some(message) = snapshot
            .as_ref()
            .and_then(|text| self.root.snapshot_mismatch(text, method))
        {
            return Err(message);
        }
        let range = self.inner_node.range();
        Ok(SemanticQuery {
            provider,
            file_path,
            range: language_core::ByteRange::new(range.start as u32, range.end as u32),
            pinned: snapshot.is_some(),
        })
    }

    /// The root for a file a semantic answer points into: this node's root
    /// for its own file, otherwise one parsed from `content` and kept in
    /// `roots`, so every node of the answer in that file shares it.
    /// `content` is read only for a file `roots` does not have yet: an
    /// answer can name the same large file thousands of times.
    fn root_for(
        &self,
        roots: &mut AnswerRoots,
        file_path: &std::path::Path,
        content: impl FnOnce() -> Option<String>,
    ) -> Option<Arc<SgRootInner>> {
        let own = self.root.filename.as_ref().is_some_and(|name| {
            std::path::Path::new(name) == file_path
                || std::path::Path::new(self.root.canonical_filename()) == file_path
        });
        if own {
            return Some(Arc::clone(&self.root));
        }
        if let Some(root) = roots.get(file_path) {
            return root.clone();
        }
        let root = (|| {
            let lang = Lang::from_str(&detect_language_from_path(file_path)).ok()?;
            let root = SgRootRjs::try_new_with_semantic(
                parses::parse(file_path, &content()?, lang),
                Some(file_path.to_string_lossy().to_string()),
                self.root.semantic_provider.clone(),
                self.root.current_file_path.clone(),
                self.root.target_directory.as_deref(),
            )
            .ok()?;
            Some(root.inner)
        })();
        roots.insert(file_path.to_path_buf(), root.clone());
        root
    }

    /// The exception for a failed query: a query that does not apply to this
    /// node names the node's kind and what to ask instead (a TypeError);
    /// anything else keeps the provider's message.
    fn query_error(
        &self,
        ctx: &Ctx<'js>,
        method: &str,
        failed: &str,
        error: language_core::SemanticError,
    ) -> rquickjs::Error {
        match error {
            language_core::SemanticError::NotApplicable { reason } => Exception::throw_type(
                ctx,
                &format!("{method}() on `{}`: {reason}.", self.inner_node.kind()),
            ),
            other => Exception::throw_message(ctx, &format!("{failed}: {other}")),
        }
    }

    /// The nearest ancestor of this kind.
    pub(crate) fn ancestor_of_kind(&self, kind: &str) -> Option<Self> {
        let mut current = self.inner_node.get_node().parent();
        while let Some(node) = current {
            if node.kind() == kind {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                return Some(SgNodeRjs {
                    root: Arc::clone(&self.root),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                });
            }
            current = node.parent();
        }
        None
    }

    /// The innermost syntax node with this byte range, or the tightest one around it.
    fn node_in(root: &Arc<SgRootInner>, range: language_core::ByteRange) -> Option<Self> {
        let (start, end) = (range.start as usize, range.end as usize);
        let top = root.grep.root();
        if top.range().start > start || top.range().end < end {
            return None;
        }
        let inner = top.get_inner_node().descendant_for_byte_range(start, end)?;
        let node_match: NodeMatch<_> = root.grep.adopt(inner).into();
        let static_node_match: NodeMatch<'static, TSDoc> =
            unsafe { std::mem::transmute(node_match) };
        Some(SgNodeRjs {
            root: Arc::clone(root),
            inner_node: static_node_match,
            _phantom: PhantomData,
        })
    }
}

/// What `codemod/ast-grep`'s analyses (`analysis.rs`) need from nodes and roots.
#[cfg(feature = "native")]
impl<'js> SgNodeRjs<'js> {
    /// The language this node's file is parsed as, as `parse` names it.
    pub(crate) fn language_name(&self) -> String {
        get_language(&self.root.grep).to_string()
    }

    /// The root node of `root`: its whole file.
    pub(crate) fn root_node(root: &Arc<SgRootInner>) -> Self {
        let node_match: NodeMatch<_> = root.grep.root().into();
        let static_node_match: NodeMatch<'static, TSDoc> =
            unsafe { std::mem::transmute(node_match) };
        SgNodeRjs {
            root: Arc::clone(root),
            inner_node: static_node_match,
            _phantom: PhantomData,
        }
    }

    /// Whether this is its file's root node.
    pub(crate) fn is_root(&self) -> bool {
        self.inner_node.get_node().parent().is_none()
    }

    /// The innermost node with this byte range in `root`.
    pub(crate) fn node_at(
        root: &Arc<SgRootInner>,
        range: language_core::ByteRange,
    ) -> Option<Self> {
        Self::node_in(root, range)
    }

    /// A node for a match in `root`.
    pub(crate) fn from_match(root: &Arc<SgRootInner>, node_match: NodeMatch<'_, TSDoc>) -> Self {
        let static_node_match: NodeMatch<'static, TSDoc> =
            unsafe { std::mem::transmute(node_match) };
        SgNodeRjs {
            root: Arc::clone(root),
            inner_node: static_node_match,
            _phantom: PhantomData,
        }
    }

    /// The text a metavariable (`P` for `$P`) captured in this match.
    pub(crate) fn captured_text(&self, name: &str) -> Option<String> {
        self.inner_node
            .get_env()
            .get_match(name)
            .map(|node| node.text().to_string())
    }

    /// The node a metavariable (`P` for `$P`) captured in this match.
    pub(crate) fn captured_node(&self, name: &str) -> Option<Self> {
        let node = self.inner_node.get_env().get_match(name)?.clone();
        Some(Self::from_match(&self.root, node.into()))
    }

    /// Python: the name of the attribute this node is (`run` of `s.run`) or
    /// calls (`run` of `s.run()`).
    pub(crate) fn python_attribute(&self) -> Option<Self> {
        let node = self.inner_node.get_node();
        let node = if node.kind() == "call" {
            node.field("function")?
        } else {
            node.clone()
        };
        if node.kind() != "attribute" {
            return None;
        }
        let name = node.field("attribute")?;
        Some(Self::from_match(&self.root, name.into()))
    }

    /// The Python static method declared by this function or its name.
    pub(crate) fn python_static_method(&self) -> Option<Self> {
        let node = self.inner_node.get_node();
        let function = if node.kind() == "identifier" {
            let parent = node.parent()?;
            if parent.field("name")?.range() != node.range() {
                return None;
            }
            parent
        } else {
            node.clone()
        };
        if function.kind() != "function_definition" {
            return None;
        }
        let decorated = function.parent()?;
        (decorated.kind() == "decorated_definition"
            && decorated
                .children()
                .any(|child| child.kind() == "decorator" && child.text().trim() == "@staticmethod"))
        .then(|| Self::from_match(&self.root, function.into()))
    }

    /// The nearest function around this node, or the node itself when it is one.
    pub(crate) fn enclosing_function(&self) -> Option<Self> {
        const FUNCTIONS: &[&str] = &[
            "function_declaration",
            "generator_function_declaration",
            "function_expression",
            "function",
            "generator_function",
            "arrow_function",
            "method_definition",
            "function_definition",
            "lambda",
            // Rust
            "function_item",
            "closure_expression",
        ];
        if FUNCTIONS.contains(&&*self.inner_node.kind()) {
            return Some(self.clone());
        }
        let mut current = self.inner_node.get_node().parent();
        while let Some(node) = current {
            if FUNCTIONS.contains(&&*node.kind()) {
                return Some(Self::from_match(&self.root, node.into()));
            }
            current = node.parent();
        }
        None
    }

    /// Every match of `pattern` in this root's file.
    pub(crate) fn matches_in(
        root: &Arc<SgRootInner>,
        pattern: &crate::ast_grep::utils::JsMatcherRjs,
    ) -> Vec<Self> {
        root.grep
            .root()
            .find_all(pattern)
            .map(|node_match| Self::from_match(root, node_match))
            .collect()
    }
}

/// The parts of a `node.key()`: file, start, end and kind.
pub(crate) fn parse_node_key(key: &str) -> Option<(&str, usize, usize, &str)> {
    let (rest, kind) = key.rsplit_once(':')?;
    let (file, range) = rest.rsplit_once(':')?;
    let (start, end) = range.split_once('-')?;
    Some((file, start.parse().ok()?, end.parse().ok()?, kind))
}

impl SgNodeRjs<'_> {
    /// The node in `root` with this range and kind: the innermost node with
    /// the range, then outward through nodes with the same range (`f()` and
    /// its expression statement) to the kind.
    pub(crate) fn node_with(
        root: &Arc<SgRootInner>,
        start: usize,
        end: usize,
        kind: &str,
    ) -> Option<Self> {
        let mut current = root.grep.root();
        loop {
            let inner = current.children().find(|child| {
                let r = child.range();
                r.start <= start && r.end >= end
            });
            match inner {
                Some(child) => current = child,
                None => break,
            }
        }
        let mut candidate = Some(current);
        while let Some(node) = candidate {
            let r = node.range();
            if r.start != start || r.end != end {
                return None;
            }
            if node.kind() == kind {
                let node_match: NodeMatch<_> = node.into();
                let static_node_match: NodeMatch<'static, TSDoc> =
                    unsafe { std::mem::transmute(node_match) };
                return Some(SgNodeRjs {
                    root: Arc::clone(root),
                    inner_node: static_node_match,
                    _phantom: PhantomData,
                });
            }
            candidate = node.parent();
        }
        None
    }
}

/// A root for a file the analyses answer about, with the step's semantic
/// analysis, so its nodes answer `callers()`, `callees()` and the rest:
/// `content` is the file's text as the caller has it (in a dry run, as
/// earlier steps left it).
#[cfg(feature = "native")]
pub(crate) fn root_for_text(
    provider: Option<Arc<dyn SemanticProvider>>,
    file_path: &std::path::Path,
    content: String,
    target_directory: Option<&std::path::Path>,
) -> Option<Arc<SgRootInner>> {
    let lang = Lang::from_str(&detect_language_from_path(file_path)).ok()?;
    let root = SgRootRjs::try_new_with_semantic(
        parses::parse(file_path, &content, lang),
        Some(file_path.to_string_lossy().to_string()),
        provider,
        None,
        target_directory,
    )
    .ok()?;
    Some(root.inner)
}

/// A file's text as a call graph answer gave it, or else as it is on disk.
#[cfg(feature = "native")]
fn text_of(
    contents: &std::collections::HashMap<&std::path::Path, &str>,
    path: &std::path::Path,
) -> Option<String> {
    match contents.get(path) {
        Some(content) => Some((*content).to_string()),
        None => std::fs::read_to_string(path).ok(),
    }
}

/// The text of another file for a root the transform may edit and write,
/// with `ranges` (into `snapshot`, the text answers describe) moved onto it.
/// Answers describe the step's start, but a root built from that text would
/// write back over what the run already changed in the file. When every
/// range lies outside the changed span, the root gets the run's text;
/// otherwise it keeps the snapshot so its nodes stay where answers point.
#[cfg(feature = "native")]
fn text_as_the_run_has_it(
    ctx: &Ctx<'_>,
    path: &std::path::Path,
    snapshot: &str,
    ranges: &[(usize, usize)],
) -> (String, Vec<(usize, usize)>) {
    let pending = ctx
        .userdata::<crate::sandbox::engine::execution_engine::JssgFileChanges>()
        .and_then(|changes| changes.pending.clone());
    let current = match pending {
        Some(pending) => pending.read(path).ok(),
        None => std::fs::read_to_string(path).ok(),
    };
    match current.and_then(|text| Some((moved_ranges(snapshot, &text, ranges)?, text))) {
        Some((moved, text)) => (text, moved),
        None => (snapshot.to_string(), ranges.to_vec()),
    }
}

/// `ranges` in `old` moved onto `new`: kept before the changed span,
/// shifted after it, none when one overlaps it.
#[cfg(feature = "native")]
fn moved_ranges(old: &str, new: &str, ranges: &[(usize, usize)]) -> Option<Vec<(usize, usize)>> {
    let (old, new) = (old.as_bytes(), new.as_bytes());
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(old.len().min(new.len()) - prefix)
        .take_while(|(a, b)| a == b)
        .count();
    let (old_end, new_end) = (old.len() - suffix, new.len() - suffix);
    ranges
        .iter()
        .map(|&(start, end)| {
            if end <= prefix {
                Some((start, end))
            } else if start >= old_end {
                Some((start - old_end + new_end, end - old_end + new_end))
            } else {
                None
            }
        })
        .collect()
}

/// The object `definition()` returns: `node`, `root`, `kind`, `exportName`
/// and `nameNode`. `own_root` answers for its own file; other files get a
/// new root. Null when the range has no node.
#[cfg(feature = "native")]
fn definition_value<'js>(
    ctx: &Ctx<'js>,
    own_root: &Arc<SgRootInner>,
    file_path: &std::path::Path,
    def_result: &language_core::DefinitionResult,
) -> Result<Value<'js>> {
    let loc = &def_result.location;
    let mut range = (loc.range.start as usize, loc.range.end as usize);
    let root = if loc.file_path == file_path {
        Arc::clone(own_root)
    } else {
        let lang_str = detect_language_from_path(&loc.file_path);
        let lang = Lang::from_str(&lang_str)
            .map_err(|e| Exception::throw_message(ctx, &format!("Unsupported language: {}", e)))?;
        let (text, ranges) = text_as_the_run_has_it(
            ctx,
            &loc.file_path,
            &def_result.content,
            std::slice::from_ref(&range),
        );
        range = ranges[0];
        let grep = parses::parse(&loc.file_path, &text, lang);
        match SgRootRjs::try_new_with_semantic(
            grep,
            Some(loc.file_path.to_string_lossy().to_string()),
            own_root.semantic_provider.clone(),
            own_root.current_file_path.clone(),
            own_root.target_directory.as_deref(),
        ) {
            Ok(new_root) => new_root.inner,
            Err(_) => return Ok(Value::new_null(ctx.clone())),
        }
    };
    let wrap = |node: Node<'_, TSDoc>| {
        let node_match: NodeMatch<_> = node.into();
        let static_node_match: NodeMatch<'static, TSDoc> =
            unsafe { std::mem::transmute(node_match) };
        SgNodeRjs {
            root: Arc::clone(&root),
            inner_node: static_node_match,
            _phantom: PhantomData,
        }
    };
    let root_node = root.grep.root();
    let Some(node) = find_node_at_range(&root_node, range.0, range.1) else {
        return Ok(Value::new_null(ctx.clone()));
    };
    // The declared name: the node itself for a binding, the identifier
    // inside it for a declaration or `export default function f`.
    // A default export's symbol is named "default": fall back to the
    // `name` field of the declaration inside.
    let name_node = node
        .dfs()
        .find(|n| n.kind().ends_with("identifier") && n.text() == loc.name.as_str())
        .or_else(|| {
            node.dfs()
                .find_map(|n| n.field("name"))
                .filter(|n| n.kind().ends_with("identifier"))
        });

    let result_obj = rquickjs::Object::new(ctx.clone())?;
    result_obj.set("node", wrap(node))?;
    result_obj.set("nameNode", or_null(ctx, name_node.map(wrap))?)?;
    result_obj.set(
        "root",
        SgRootRjs {
            inner: Arc::clone(&root),
            _phantom: PhantomData,
        },
    )?;
    result_obj.set("kind", def_result.kind.as_str())?;
    result_obj.set("exportName", or_null(ctx, def_result.export_name.clone())?)?;
    result_obj.into_js(ctx)
}

/// Whether a node kind is an expression in JS/TS or Python syntax: a query
/// on one the analysis does not track answers `[]` rather than throwing.
#[cfg(feature = "native")]
fn is_expression_kind(kind: &str) -> bool {
    kind.ends_with("_expression")
        || matches!(
            kind,
            "identifier"
                | "property_identifier"
                | "shorthand_property_identifier"
                | "this"
                | "super"
                | "string"
                | "template_string"
                | "number"
                | "true"
                | "false"
                | "null"
                | "undefined"
                | "regex"
                | "array"
                | "object"
                // Python
                | "call"
                | "attribute"
                | "subscript"
                | "integer"
                | "float"
                | "none"
                | "list"
                | "dictionary"
                | "tuple"
                | "set"
                | "concatenated_string"
                | "lambda"
        )
}

/// `null`, not `undefined`, for a missing value: the public types say
/// `string | null`, and `=== null` checks must work.
#[cfg(feature = "native")]
fn or_null<'js, T: IntoJs<'js>>(ctx: &Ctx<'js>, value: Option<T>) -> Result<Value<'js>> {
    match value {
        Some(value) => value.into_js(ctx),
        None => Ok(Value::new_null(ctx.clone())),
    }
}

/// The options object of a data-flow, call-graph or mutation query. Throws on
/// something that is not an object, and on a key the query does not know
/// (a typo there would otherwise silently change the answer).
#[cfg(feature = "native")]
fn query_options<'js>(
    ctx: &Ctx<'js>,
    options: Opt<Value<'js>>,
    method: &str,
    known: &[&str],
) -> Result<Option<rquickjs::Object<'js>>> {
    let Some(value) = options.0 else {
        return Ok(None);
    };
    if value.is_undefined() || value.is_null() {
        return Ok(None);
    }
    let Some(object) = value.into_object() else {
        return Err(Exception::throw_type(
            ctx,
            &format!("{method}(options): options must be an object"),
        ));
    };
    for key in object.keys::<String>() {
        let key = key?;
        if !known.contains(&key.as_str()) {
            return Err(Exception::throw_type(
                ctx,
                &format!(
                    "{method}(options): unknown option `{key}`; expected {}",
                    known
                        .iter()
                        .map(|k| format!("`{k}`"))
                        .collect::<Vec<_>>()
                        .join(" or ")
                ),
            ));
        }
    }
    Ok(Some(object))
}

/// `maxDepth`: a positive whole number, or absent.
#[cfg(feature = "native")]
fn max_depth<'js>(
    ctx: &Ctx<'js>,
    options: &rquickjs::Object<'js>,
    method: &str,
) -> Result<Option<u32>> {
    let value: Value = options.get("maxDepth")?;
    if value.is_undefined() || value.is_null() {
        return Ok(None);
    }
    match value.as_number() {
        Some(n) if n >= 1.0 && n.fract() == 0.0 && n <= u32::MAX as f64 => Ok(Some(n as u32)),
        _ => Err(Exception::throw_range(
            ctx,
            &format!("{method}(options): maxDepth must be a whole number of at least 1"),
        )),
    }
}

/// `stopAt`: an array of edge kinds (by their JavaScript names), or absent.
#[cfg(feature = "native")]
fn stop_at<'js, T: Copy + Into<u32>>(
    ctx: &Ctx<'js>,
    options: &rquickjs::Object<'js>,
    method: &str,
    all: &[T],
    name: fn(&T) -> &'static str,
) -> Result<language_core::KindSet<T>> {
    let value: Value = options.get("stopAt")?;
    if value.is_undefined() || value.is_null() {
        return Ok(language_core::KindSet::default());
    }
    let expected = || {
        all.iter()
            .map(|kind| format!("\"{}\"", name(kind)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let Some(array) = value.into_array() else {
        return Err(Exception::throw_type(
            ctx,
            &format!(
                "{method}(options): stopAt must be an array of edge kinds: {}",
                expected()
            ),
        ));
    };
    let mut set = language_core::KindSet::default();
    for item in array.iter::<Value>() {
        let item = item?;
        let text = item.as_string().map(|s| s.to_string()).transpose()?;
        match text.and_then(|text| all.iter().copied().find(|kind| name(kind) == text)) {
            Some(kind) => set.insert(kind),
            None => {
                return Err(Exception::throw_type(
                    ctx,
                    &format!(
                        "{method}(options): unknown edge kind in stopAt; expected {}",
                        expected()
                    ),
                ))
            }
        }
    }
    Ok(set)
}

/// Why a data-flow or call-graph query cannot run in the WebAssembly build.
#[cfg(not(feature = "native"))]
fn not_in_wasm(method: &str) -> String {
    format!(
        "{method}() is not available in the WebAssembly build of JSSG: it needs the native \
         semantic provider. Run the codemod with the codemod CLI."
    )
}

/// Detect language from file path extension.
#[cfg(feature = "native")]
pub(crate) fn detect_language_from_path(path: &std::path::Path) -> String {
    match path.extension().and_then(|e| e.to_str()) {
        Some("ts") | Some("mts") | Some("cts") => "typescript".to_string(),
        Some("tsx") => "tsx".to_string(),
        Some("js") | Some("mjs") | Some("cjs") => "javascript".to_string(),
        Some("jsx") => "jsx".to_string(),
        Some("py") | Some("pyi") => "python".to_string(),
        Some("rs") => "rust".to_string(),
        _ => "typescript".to_string(), // Default to typescript
    }
}

/// The text `replace()` puts in: a string, or the `text()` of a built node.
fn replacement_text<'js>(ctx: &Ctx<'js>, value: Value<'js>) -> Result<String> {
    if let Some(text) = value.as_string() {
        return text.to_string();
    }
    if let Some(object) = value.as_object() {
        let method: Value<'js> = object.get("text")?;
        if let Some(method) = method.as_function() {
            let text: Value<'js> = method.call((This(object.clone()),))?;
            if let Some(text) = text.as_string() {
                return text.to_string();
            }
        }
    }
    Err(Exception::throw_type(
        ctx,
        &format!(
            "replace() expects a string or a node from root.builder, got {}",
            value.type_name()
        ),
    ))
}

/// The root's language as the builders name it (`typescript`, `tsx`); a
/// host may capitalize it.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
fn language_name(grep: &AstGrep<TSDoc>) -> String {
    get_language(grep).to_string()
}

#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
fn language_name(grep: &AstGrep<TSDoc>) -> String {
    use crate::ast_grep::wasm_lang::WasmLang;
    match get_language(grep) {
        WasmLang::JavaScript => "javascript",
        WasmLang::TypeScript => "typescript",
        WasmLang::Tsx => "tsx",
        WasmLang::Bash => "bash",
        WasmLang::C => "c",
        WasmLang::CSharp => "csharp",
        WasmLang::Css => "css",
        WasmLang::Less => "less",
        WasmLang::Cpp => "cpp",
        WasmLang::Elixir => "elixir",
        WasmLang::Go => "go",
        WasmLang::Haskell => "haskell",
        WasmLang::Html => "html",
        WasmLang::Xml => "xml",
        WasmLang::Java => "java",
        WasmLang::Json => "json",
        WasmLang::Kotlin => "kotlin",
        WasmLang::Lua => "lua",
        WasmLang::Php => "php",
        WasmLang::Python => "python",
        WasmLang::Ruby => "ruby",
        WasmLang::Rust => "rust",
        WasmLang::Scala => "scala",
        WasmLang::Swift => "swift",
        WasmLang::Yaml => "yaml",
        WasmLang::Angular => "angular",
    }
    .to_string()
}

/// Get the language from an AstGrep instance.
#[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
fn get_language(grep: &AstGrep<TSDoc>) -> Lang {
    *grep.lang()
}

#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
fn get_language(grep: &AstGrep<TSDoc>) -> crate::ast_grep::wasm_lang::WasmLang {
    grep.lang().clone()
}

/// Apply `(start, end, text)` edits, positions in document bytes, to `old`,
/// the text that starts at document byte `offset`. Of two edits that overlap
/// the first stands. An edit outside `old` is an error: it belongs to another
/// node.
/// `write(text, { check })`: whether to refuse text with new syntax errors,
/// true unless the codemod says otherwise (for a grammar that lags behind
/// the language). 2.1 compatibility mode doesn't check, as 2.1 didn't.
#[cfg(feature = "native")]
fn check_option<'js>(ctx: &Ctx<'js>, options: Option<Value<'js>>) -> Result<bool> {
    let Some(options) = options.filter(|value| !value.is_undefined() && !value.is_null()) else {
        return Ok(crate::ast_grep::compat::of(ctx).is_none());
    };
    let options = options.as_object().ok_or_else(|| {
        Exception::throw_type(ctx, "write(text, options): options must be an object")
    })?;
    Ok(options.get::<_, Option<bool>>("check")?.unwrap_or(true))
}

/// `commitEdits(edits, { overlaps })`: `"error"` (the default) or
/// `"first-wins"`, the default in 2.1 compatibility mode.
fn overlaps_option<'js>(
    ctx: &Ctx<'js>,
    options: Option<Value<'js>>,
) -> Result<crate::ast_grep::splice::Overlaps> {
    use crate::ast_grep::splice::Overlaps;
    let default = match crate::ast_grep::compat::of(ctx) {
        Some(_) => Overlaps::FirstWins,
        None => Overlaps::Error,
    };
    let Some(options) = options.filter(|value| !value.is_undefined() && !value.is_null()) else {
        return Ok(default);
    };
    let overlaps: Option<String> = options
        .as_object()
        .ok_or_else(|| {
            Exception::throw_type(
                ctx,
                "commitEdits(edits, options): options must be an object",
            )
        })?
        .get("overlaps")?;
    match overlaps.as_deref() {
        None => Ok(default),
        Some("error") => Ok(Overlaps::Error),
        Some("first-wins") => Ok(Overlaps::FirstWins),
        Some(other) => Err(Exception::throw_type(
            ctx,
            &format!("commitEdits: overlaps is \"error\" or \"first-wins\", not {other:?}"),
        )),
    }
}

/// Apply plain edits, `(start, end, text)` in document bytes, to `old`, the
/// text at document byte `offset`. Two edits that overlap are an error.
pub fn splice_edits(
    old: &str,
    offset: usize,
    edits: Vec<(usize, usize, String)>,
) -> std::result::Result<String, String> {
    splice_edits_with(old, offset, edits, None)
}

/// [`splice_edits`] with `commitEdits`'s `overlaps` option: `"error"` (the
/// default) or `"first-wins"`, which keeps the first of two edits that
/// overlap and drops the other.
pub fn splice_edits_with(
    old: &str,
    offset: usize,
    edits: Vec<(usize, usize, String)>,
    overlaps: Option<&str>,
) -> std::result::Result<String, String> {
    let overlaps = match overlaps {
        None | Some("error") => crate::ast_grep::splice::Overlaps::Error,
        Some("first-wins") => crate::ast_grep::splice::Overlaps::FirstWins,
        Some(other) => {
            return Err(format!(
                "commitEdits: overlaps is \"error\" or \"first-wins\", not {other:?}"
            ))
        }
    };
    let edits = edits
        .into_iter()
        .map(|(start, end, text)| crate::ast_grep::splice::SpliceEdit {
            start,
            end,
            text,
            holes: vec![],
            origin: None,
        })
        .collect();
    crate::ast_grep::splice::splice(old, offset, edits, overlaps).map(|spliced| spliced.text)
}

#[cfg(test)]
mod splice_tests {
    use super::splice_edits;

    #[test]
    fn edits_are_applied_in_position_order() {
        let edits = vec![(14, 15, "2".to_string()), (10, 11, "b".to_string())];
        assert_eq!(splice_edits("a = 1;", 10, edits).unwrap(), "b = 2;");
        assert_eq!(splice_edits("same", 3, Vec::new()).unwrap(), "same");
    }

    #[test]
    fn an_edit_outside_the_node_is_an_error() {
        for edit in [(2, 4, String::new()), (12, 30, String::new())] {
            let error = splice_edits("a = 1;", 10, vec![edit]).unwrap_err();
            assert!(error.contains("outside this node"), "{error}");
        }
    }
}

#[cfg(all(test, feature = "native"))]
mod large_text_tests {
    use super::SgRootRjs;

    /// Large texts are handed back from a cache: each root still gets its
    /// own text, the same one on every call, for nodes and `source()`.
    #[test]
    fn each_root_gets_its_own_large_text() {
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        // Same length, different text: only the root tells them apart.
        let text = |name: &str| {
            (0..20_000)
                .map(|i| format!("{name}{i};\n"))
                .collect::<String>()
        };
        let (a, b) = (text("a"), text("b"));
        assert!(a.len() > super::LARGE_TEXT);
        context.with(|ctx| {
            for (name, source) in [("a", &a), ("b", &b)] {
                let root =
                    SgRootRjs::try_new("javascript".into(), source.clone(), None, None).unwrap();
                ctx.globals().set(name, root).unwrap();
            }
            ctx.globals().set("A", a.clone()).unwrap();
            ctx.globals().set("B", b.clone()).unwrap();
            let checks: Vec<bool> = ctx
                .eval(
                    r#"[
                        a.root().text() === A,
                        b.root().text() === B,
                        a.root().text() === A,
                        a.source() === A,
                        b.source() === B,
                        a.root().child(0).text() === A.slice(0, A.indexOf(";") + 1),
                        a.root().text() !== b.root().text(),
                    ]"#,
                )
                .unwrap();
            assert_eq!(checks, vec![true; 7]);
        });
    }
}

#[cfg(all(test, feature = "native"))]
mod find_node_at_range_tests {
    use super::{find_node_at_range, AstGrep, Lang, Node, TSDoc};
    use std::str::FromStr;

    /// The scan `find_node_at_range` replaced: every child of every level.
    fn by_scanning<'a>(
        root: &'a Node<'a, TSDoc>,
        start: usize,
        end: usize,
    ) -> Option<Node<'a, TSDoc>> {
        let mut current = root.clone();
        loop {
            let found = current.children().find(|child| {
                let range = child.range();
                range.start <= start && range.end >= end
            });
            match found {
                Some(child) => {
                    let range = child.range();
                    if range.start == start && range.end == end {
                        return Some(child);
                    }
                    current = child;
                }
                None => {
                    let range = current.range();
                    return (range.start <= start && range.end >= end).then_some(current);
                }
            }
        }
    }

    /// Same node as the scan for every node's range, empty ranges at every
    /// node boundary and a few ranges no node has, on a bundle-shaped file
    /// (one function with thousands of statements, minified lines).
    #[test]
    fn finds_the_node_the_scan_found() {
        let mut source = String::from("(function(){\n");
        for i in 0..400 {
            source.push_str(&format!(
                "var a{i}=function(x){{return x+{i}}};a{i}(/*c*/{i});"
            ));
            if i % 150 == 0 {
                source.push('\n');
            }
        }
        source.push_str("})();\n");
        let grep = AstGrep::new(source.as_str(), Lang::from_str("javascript").unwrap());
        let root = grep.root();
        let mut ranges = Vec::new();
        // Every fifth node keeps the slow scan's run short.
        for node in root.dfs().step_by(5) {
            let range = node.range();
            ranges.push((range.start, range.end));
            ranges.push((range.start, range.start));
            ranges.push((range.end, range.end));
            ranges.push((range.start + 1, range.end));
        }
        ranges.push((0, 0));
        ranges.push((source.len(), source.len()));
        ranges.push((0, source.len() + 1));
        for (start, end) in ranges {
            if start > end {
                continue;
            }
            let fast = find_node_at_range(&root, start, end);
            let slow = by_scanning(&root, start, end);
            assert_eq!(
                fast.map(|node| node.get_inner_node().id()),
                slow.map(|node| node.get_inner_node().id()),
                "{start}..{end}"
            );
        }
    }
}

#[cfg(all(test, feature = "native"))]
mod moved_ranges_tests {
    use super::moved_ranges;

    const OLD: &str = "export const x = 'OLD';\nexport const y = 1;\n";
    const NEW: &str = "export const x = 'NEWER';\nexport const y = 1;\n";

    #[test]
    fn a_range_before_the_change_stays() {
        assert_eq!(moved_ranges(OLD, NEW, &[(13, 14)]), Some(vec![(13, 14)]));
    }

    #[test]
    fn a_range_after_the_change_moves_by_its_length() {
        let y = OLD.find('y').unwrap();
        let moved = moved_ranges(OLD, NEW, &[(y, y + 1)]).unwrap();
        assert_eq!(&NEW[moved[0].0..moved[0].1], "y");
    }

    #[test]
    fn a_range_over_the_change_has_no_place() {
        assert_eq!(moved_ranges(OLD, NEW, &[(0, 24)]), None);
    }
}

/// Parses of the files semantic answers point into, kept for later answers
/// and callbacks: a crawl's `callees()` calls name the same files again and
/// again, large library `.d.ts` files among them. A copy shares the parsed
/// tree, so every answer still gets roots of its own. A hit must have the
/// same text, so a file that changed is parsed again.
#[cfg(feature = "native")]
mod parses {
    use super::{AstGrep, Lang, TSDoc};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{LazyLock, Mutex};

    /// Source bytes kept; least recently used files go first.
    const BUDGET: usize = 32 << 20;

    #[derive(Default)]
    struct Parses {
        files: HashMap<PathBuf, (AstGrep<TSDoc>, u64)>,
        bytes: usize,
        clock: u64,
    }

    static PARSES: LazyLock<Mutex<Parses>> = LazyLock::new(Default::default);

    pub(super) fn parse(path: &Path, content: &str, lang: Lang) -> AstGrep<TSDoc> {
        let lock = || PARSES.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut parses = lock();
            parses.clock += 1;
            let now = parses.clock;
            if let Some((grep, used)) = parses.files.get_mut(path) {
                if grep.get_text() == content {
                    *used = now;
                    return grep.clone();
                }
            }
        }
        let grep = AstGrep::new(content, lang);
        if content.len() > BUDGET / 4 {
            return grep;
        }
        let mut parses = lock();
        let now = parses.clock;
        if let Some((old, _)) = parses.files.insert(path.to_path_buf(), (grep.clone(), now)) {
            parses.bytes -= old.get_text().len();
        }
        parses.bytes += content.len();
        while parses.bytes > BUDGET {
            let Some(oldest) = parses
                .files
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(path, _)| path.clone())
            else {
                break;
            };
            if let Some((old, _)) = parses.files.remove(&oldest) {
                parses.bytes -= old.get_text().len();
            }
        }
        grep
    }
}

#[cfg(all(test, feature = "native"))]
mod kind_index_tests {
    use super::{root_for_text, Node, TSDoc};
    use crate::ast_grep::utils::rule_matcher;
    use ast_grep_core::matcher::MatcherExt;

    const CODE: &str = "let a;\nfunction f(x) { a = g()(x); if (x) { a = (b = h(), 1); } }\nf(a)(b);\n";

    #[test]
    fn a_search_from_any_node_finds_what_a_walk_finds() {
        let root = root_for_text(None, std::path::Path::new("/a.ts"), CODE.into(), None).unwrap();
        let lang = super::get_language(&root.grep);
        let rules = [
            serde_json::json!({ "rule": { "kind": "call_expression" } }),
            serde_json::json!({ "rule": { "pattern": "$A = $B" } }),
            serde_json::json!({ "rule": { "any": [{ "kind": "identifier" }, { "kind": "call_expression" }] } }),
            serde_json::json!({ "rule": { "kind": "assignment_expression", "has": { "field": "left", "regex": "^a$" } } }),
        ];
        let text = |nodes: Vec<Node<'_, TSDoc>>| -> Vec<(usize, String)> {
            nodes.iter().map(|n| (n.range().start, n.text().to_string())).collect()
        };
        for rule in rules {
            let matcher = rule_matcher(rule, lang).unwrap();
            for node in root.grep.root().dfs() {
                let walked = node.find_all(&matcher).map(|m| m.get_node().clone()).collect();
                let Some(candidates) = root.candidates(&node, &matcher) else {
                    continue;
                };
                let indexed = candidates.filter_map(|n| matcher.match_node(n)).map(|m| m.get_node().clone()).collect();
                assert_eq!(text(indexed), text(walked), "from {}", node.text());
            }
        }
    }
}
