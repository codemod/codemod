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

use codemod_bind::quickjs::QuickJs;
use codemod_bind::{Call, Engine, Env, Error as BindError, FromJs, Kind, Result as BindResult};
#[cfg(feature = "native")]
use rquickjs::Ctx;
use rquickjs::Value;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

use crate::ast_grep::types::{JsEdit, JsNodeRange, JsPosition};
use crate::ast_grep::utils::{json_matcher, JsMatcherRjs};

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

pub(crate) struct SgRootInner {
    pub(crate) grep: AstGrep<TSDoc>,
    filename: Option<String>,
    relative_filename: Option<String>,
    target_directory: Option<std::path::PathBuf>,
    /// Optional rename target path set by root.rename()
    pub(crate) rename_to: Mutex<Option<String>>,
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

/// A parsed file: `SgRoot` in JavaScript, in QuickJS and in Node.js alike.
#[codemod_bind::class(name = "SgRoot")]
#[derive(Clone)]
pub struct SgRoot {
    pub(crate) inner: Arc<SgRootInner>,
}

#[codemod_bind::methods]
impl SgRoot {
    #[bind(constructor)]
    fn construct() -> BindResult<Self> {
        Err(BindError::type_error(
            "'SgRoot' is not constructible. Use 'parse(lang, src)'.",
        ))
    }

    pub fn root(&self) -> SgNode {
        SgNode::new(&self.inner, self.inner.grep.root())
    }

    pub fn filename(&self) -> String {
        self.inner.filename.clone().unwrap_or_default()
    }

    pub fn relative_filename(&self) -> String {
        self.inner
            .relative_filename
            .clone()
            .unwrap_or_else(|| self.inner.filename.clone().unwrap_or_default())
    }

    /// The full source text, including leading whitespace that the root
    /// node's own text leaves out.
    pub fn source(&self) -> String {
        document_source(&self.inner.grep).into_owned()
    }

    /// The root's language as the builders name it; Node.js's `root.builder`
    /// (`crates/cli/npm/src/runtime/ast-grep.mts`) reads it.
    #[bind(name = "_language")]
    pub fn language(&self) -> String {
        language_name(&self.inner.grep)
    }

    /// Node builders for this root's language, printing in its file's style:
    /// `root.builder.functionDeclaration({ name: "f" })`. Made once per root.
    /// Node.js defines its own, in JavaScript.
    #[bind(getter, raw = "quickjs")]
    fn builder<'e>(&self, call: Call<'_, 'e, QuickJs>) -> BindResult<Value<'e>> {
        Ok(crate::ast_grep::builders::builder_for(
            call.cx,
            call.this.clone(),
            language_name(&self.inner.grep),
        )?)
    }

    /// Internal JSSG compatibility diagnostic for a recovered target tree.
    #[cfg(feature = "native")]
    #[bind(name = "_jssgHasSyntaxErrors")]
    pub fn jssg_has_syntax_errors(&self) -> bool {
        self.inner.grep.root().get_inner_node().has_error()
    }

    /// Rename the current file to a new path.
    ///
    /// If the path is relative, it is resolved against the current file's parent directory.
    /// If absolute, it is used as-is.
    pub fn rename<E: Engine>(&self, env: Env<'_, '_, E>, new_path: String) -> BindResult<()> {
        // Outside QuickJS (Node.js), roots are always a callback's.
        #[cfg(feature = "native")]
        if env.quickjs().is_none_or(in_callback_isolate) && !self.inner.transformed_file {
            return Err(BindError::new(
                "root.rename() is for jssg transforms; in a forEachFile callback, call file.rename(path)",
            ));
        }
        #[cfg(not(feature = "native"))]
        let _ = env;
        if new_path.is_empty() {
            return Err(BindError::new("rename() requires a non-empty path"));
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
        if let Some(ctx) = env.quickjs() {
            use crate::sandbox::engine::execution_engine::validate_path_within_target;
            validate_path_within_target(ctx, std::path::Path::new(&resolved_path), "rename()")?;
        }

        let mut rename_to = self
            .inner
            .rename_to
            .lock()
            .map_err(|e| BindError::new(format!("Failed to lock rename_to mutex: {e}")))?;
        if rename_to.is_some() {
            return Err(BindError::new(
                "rename() has already been called for this file. It can only be called once.",
            ));
        }
        *rename_to = Some(resolved_path);
        Ok(())
    }

    /// Write content to this file.
    ///
    /// This method is only valid for files obtained via `definition()` or `references()`.
    /// It cannot be called on the current file being processed - for that, return the
    /// modified content from the `transform()` function instead.
    ///
    /// After writing, the semantic provider's cache is updated with the new content.
    pub fn write<E: Engine>(&self, env: Env<'_, '_, E>, content: String) -> BindResult<()> {
        #[cfg(not(feature = "native"))]
        {
            let _ = (env, content);
            Err(BindError::new("write() is only available in native mode"))
        }
        #[cfg(feature = "native")]
        {
            let file_path = self
                .inner
                .filename
                .as_ref()
                .ok_or_else(|| BindError::new("Cannot write: file has no path"))?;

            let ctx = env.quickjs();
            if self.inner.current_file_path.is_none() && ctx.is_none_or(in_callback_isolate) {
                return Err(BindError::new(
                    "root.write() is for files found through definition() or references(), which roots parsed in a forEachFile callback have none of; call file.write(text) for the callback's file",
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
                    return Err(BindError::new(
                        "Cannot call write() on the current file. Return the modified content from transform() instead.",
                    ));
                }
            }

            let dry_run = ctx
                .and_then(|ctx| {
                    ctx.userdata::<crate::sandbox::engine::execution_engine::DryRunExecutionFlag>()
                        .map(|flag| flag.0)
                })
                .unwrap_or(false);
            if dry_run {
                return Ok(());
            }

            let path = std::path::Path::new(file_path);
            std::fs::write(path, &content).map_err(|e| {
                BindError::new(format!("Failed to write file '{}': {}", file_path, e))
            })?;

            if let Some(ref provider) = self.inner.semantic_provider {
                let _ = provider.notify_file_processed(path, &content);
            }

            Ok(())
        }
    }
}

/// Whether this context runs workflow callbacks, whose file changes go
/// through the step's commit.
#[cfg(feature = "native")]
fn in_callback_isolate(ctx: &Ctx<'_>) -> bool {
    ctx.userdata::<crate::sandbox::engine::execution_engine::CallbackIsolate>()
        .is_some()
}

impl SgRoot {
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

    fn from_grep(
        grep: AstGrep<TSDoc>,
        filename: Option<String>,
        relative_filename: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> Self {
        SgRoot {
            inner: Arc::new(SgRootInner {
                grep,
                relative_filename,
                target_directory: target_directory.map(|path| path.to_path_buf()),
                filename,
                rename_to: Mutex::new(None),
                #[cfg(feature = "native")]
                semantic_provider: None,
                #[cfg(feature = "native")]
                current_file_path: None,
                #[cfg(feature = "native")]
                transformed_file: false,
            }),
        }
    }

    pub fn try_new(
        lang_str: String,
        src: String,
        filename: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> std::result::Result<Self, String> {
        #[cfg(all(feature = "wasm", target_arch = "wasm32"))]
        let grep = {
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
            unsafe { std::mem::transmute::<_, AstGrep<TSDoc>>(doc) }
        };

        #[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
        let grep = {
            let lang = Lang::from_str(&lang_str)
                .map_err(|e| format!("Unsupported language: {lang_str}. Error: {e}"))?;
            AstGrep::new(src, lang)
        };

        let relative_filename = compute_relative_filename(filename.as_deref(), target_directory);
        Ok(Self::from_grep(
            grep,
            filename,
            relative_filename,
            target_directory,
        ))
    }

    pub fn try_new_from_ast_grep(
        grep: AstGrep<TSDoc>,
        filename: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> std::result::Result<Self, String> {
        let relative_filename = compute_relative_filename(filename.as_deref(), target_directory);
        Ok(Self::from_grep(
            grep,
            filename,
            relative_filename,
            target_directory,
        ))
    }

    /// A root whose `filename()` and `relativeFilename()` are given, as
    /// hosts that resolve paths themselves (the Node.js addon) parse.
    #[cfg(feature = "native")]
    pub fn with_filenames(
        lang_str: &str,
        src: String,
        filename: Option<String>,
        relative_filename: Option<String>,
    ) -> std::result::Result<Self, String> {
        let lang = Lang::from_str(lang_str)
            .map_err(|e| format!("Unsupported language: {lang_str}. Error: {e}"))?;
        Ok(Self::from_grep(
            AstGrep::new(src, lang),
            filename,
            relative_filename,
            None,
        ))
    }

    /// Create a new SgRoot with a semantic provider for symbol indexing.
    #[cfg(feature = "native")]
    pub fn try_new_with_semantic(
        grep: AstGrep<TSDoc>,
        filename: Option<String>,
        semantic_provider: Option<Arc<dyn SemanticProvider>>,
        current_file_path: Option<String>,
        target_directory: Option<&std::path::Path>,
    ) -> std::result::Result<Self, String> {
        Ok(SgRoot {
            inner: Arc::new(SgRootInner {
                grep,
                relative_filename: compute_relative_filename(filename.as_deref(), target_directory),
                target_directory: target_directory.map(|path| path.to_path_buf()),
                filename,
                rename_to: Mutex::new(None),
                semantic_provider,
                current_file_path,
                transformed_file: false,
            }),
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

/// A node of a parsed file: `SgNode` in JavaScript, in QuickJS and in
/// Node.js alike.
#[codemod_bind::class(name = "SgNode")]
#[derive(Clone)]
pub struct SgNode {
    /// Keeps the tree `inner_node` borrows from alive.
    pub(crate) root: Arc<SgRootInner>,
    pub(crate) inner_node: NodeMatch<'static, TSDoc>,
}

/// Helper to find the tightest node containing a byte range.
#[cfg(feature = "native")]
fn find_node_at_range<'a>(
    root: &'a Node<'a, TSDoc>,
    start: usize,
    end: usize,
) -> Option<Node<'a, TSDoc>> {
    let mut current = root.clone();

    // traverse down to find the tightest node containing the range
    loop {
        let mut found_child = None;
        for child in current.children() {
            let child_range = child.range();
            if child_range.start <= start && child_range.end >= end {
                // This child contains our range, go deeper
                found_child = Some(child);
                break;
            }
        }

        match found_child {
            Some(child) => {
                // check if this child exactly matches or is tighter
                let child_range = child.range();
                if child_range.start == start && child_range.end == end {
                    return Some(child);
                }
                current = child;
            }
            None => {
                // no child contains the range, current is the tightest
                let current_range = current.range();
                if current_range.start <= start && current_range.end >= end {
                    return Some(current);
                }
                return None;
            }
        }
    }
}

impl SgNode {
    /// A node of `root`'s tree.
    pub(crate) fn new<'t>(root: &Arc<SgRootInner>, node: impl Into<NodeMatch<'t, TSDoc>>) -> Self {
        let node: NodeMatch<'t, TSDoc> = node.into();
        // SAFETY: the node borrows from `root.grep`, which this SgNode keeps
        // alive through its `Arc`, and whose tree is never changed.
        let node: NodeMatch<'static, TSDoc> = unsafe { std::mem::transmute(node) };
        SgNode {
            root: Arc::clone(root),
            inner_node: node,
        }
    }

    fn wrap<'t>(&self, node: impl Into<NodeMatch<'t, TSDoc>>) -> SgNode {
        SgNode::new(&self.root, node)
    }

    fn wrap_all<'t>(&self, nodes: impl IntoIterator<Item = Node<'t, TSDoc>>) -> Vec<SgNode> {
        nodes.into_iter().map(|node| self.wrap(node)).collect()
    }

    fn matcher(&self, matcher: serde_json::Value) -> BindResult<JsMatcherRjs> {
        json_matcher(matcher, get_language(&self.root.grep)).map_err(BindError::type_error)
    }

    /// The tightest node of `root` at `start..end`, as an SgNode of `root`.
    #[cfg(feature = "native")]
    fn at_range(root: &Arc<SgRootInner>, start: u32, end: u32) -> Option<SgNode> {
        let root_node = root.grep.root();
        find_node_at_range(&root_node, start as usize, end as usize)
            .map(|node| SgNode::new(root, node))
    }

    /// The root of `path`, holding `content`: this file's own root, or a new
    /// one sharing its semantic provider.
    #[cfg(feature = "native")]
    fn root_of(&self, path: &std::path::Path, content: &str) -> Option<Arc<SgRootInner>> {
        let same_file = self
            .root
            .filename
            .as_deref()
            .is_some_and(|filename| std::path::Path::new(filename) == path);
        if same_file {
            return Some(Arc::clone(&self.root));
        }
        let lang = Lang::from_str(&detect_language_from_path(path)).ok()?;
        SgRoot::try_new_with_semantic(
            AstGrep::new(content, lang),
            Some(path.to_string_lossy().to_string()),
            self.root.semantic_provider.clone(),
            self.root.current_file_path.clone(),
            self.root.target_directory.as_deref(),
        )
        .ok()
        .map(|root| root.inner)
    }
}

/// What `replace()` puts in: a string, or the `text()` of a node made by
/// `root.builder` (anything whose `text()` returns a string).
pub struct Replacement(String);

impl<'e, E: Engine> FromJs<'e, E> for Replacement {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> BindResult<Self> {
        let kind = E::kind(cx, &value);
        let not_built = || {
            BindError::type_error(format!(
                "replace() expects a string or a node from root.builder, got {}",
                kind.name()
            ))
        };
        match kind {
            Kind::String => Ok(Replacement(E::to_string(cx, &value)?)),
            kind if kind.is_object() => match E::call_method(cx, &value, "text", &[]) {
                Ok(text) if E::kind(cx, &text) == Kind::String => {
                    Ok(Replacement(E::to_string(cx, &text)?))
                }
                Err(BindError::Pending) => Err(BindError::Pending),
                _ => Err(not_built()),
            },
            _ => Err(not_built()),
        }
    }
}

/// `definition()`'s options.
#[derive(codemod_bind::Object)]
pub struct DefinitionOptions {
    /// Follow definitions into dependencies; default `true`.
    resolve_external: Option<bool>,
}

/// Where `definition()` found the symbol.
#[derive(codemod_bind::Object)]
pub struct Definition {
    node: SgNode,
    root: SgRoot,
    kind: String,
}

/// The references `references()` found in one file.
#[derive(codemod_bind::Object)]
pub struct FileReferences {
    root: SgRoot,
    nodes: Vec<SgNode>,
}

#[codemod_bind::methods]
impl SgNode {
    #[bind(constructor)]
    fn construct() -> BindResult<Self> {
        Err(BindError::type_error(
            "'SgNode' is not constructible. Use 'parse(lang, src).root()'.",
        ))
    }

    pub fn text(&self) -> String {
        self.inner_node.text().to_string()
    }

    pub fn is(&self, kind: String) -> bool {
        self.inner_node.kind() == kind
    }

    pub fn kind(&self) -> String {
        self.inner_node.kind().to_string()
    }

    pub fn range(&self) -> JsNodeRange {
        let start_pos_obj = self.inner_node.start_pos();
        let end_pos_obj = self.inner_node.end_pos();
        let byte_range = self.inner_node.range();
        JsNodeRange {
            start: JsPosition {
                line: start_pos_obj.line(),
                column: start_pos_obj.column(&self.inner_node),
                index: byte_range.start,
            },
            end: JsPosition {
                line: end_pos_obj.line(),
                column: end_pos_obj.column(&self.inner_node),
                index: byte_range.end,
            },
        }
    }

    pub fn id(&self) -> usize {
        self.inner_node.node_id()
    }

    pub fn is_leaf(&self) -> bool {
        self.inner_node.is_leaf()
    }

    pub fn is_named(&self) -> bool {
        self.inner_node.is_named()
    }

    pub fn is_named_leaf(&self) -> bool {
        self.inner_node.is_named_leaf()
    }

    pub fn parent(&self) -> Option<SgNode> {
        self.inner_node.parent().map(|node| self.wrap(node))
    }

    pub fn child(&self, nth: usize) -> Option<SgNode> {
        self.inner_node.child(nth).map(|node| self.wrap(node))
    }

    pub fn children(&self) -> Vec<SgNode> {
        self.wrap_all(self.inner_node.children())
    }

    pub fn ancestors(&self) -> Vec<SgNode> {
        self.wrap_all(self.inner_node.ancestors())
    }

    pub fn next(&self) -> Option<SgNode> {
        self.inner_node.next().map(|node| self.wrap(node))
    }

    pub fn next_all(&self) -> Vec<SgNode> {
        self.wrap_all(self.inner_node.next_all())
    }

    pub fn prev(&self) -> Option<SgNode> {
        self.inner_node.prev().map(|node| self.wrap(node))
    }

    pub fn prev_all(&self) -> Vec<SgNode> {
        self.wrap_all(self.inner_node.prev_all())
    }

    pub fn field(&self, name: String) -> Option<SgNode> {
        self.inner_node.field(&name).map(|node| self.wrap(node))
    }

    pub fn field_children(&self, name: String) -> Vec<SgNode> {
        self.wrap_all(self.inner_node.field_children(&name))
    }

    pub fn matches(&self, matcher: serde_json::Value) -> BindResult<bool> {
        Ok(self.inner_node.matches(&self.matcher(matcher)?))
    }

    pub fn inside(&self, matcher: serde_json::Value) -> BindResult<bool> {
        Ok(self.inner_node.inside(&self.matcher(matcher)?))
    }

    pub fn has(&self, matcher: serde_json::Value) -> BindResult<bool> {
        Ok(self.inner_node.has(&self.matcher(matcher)?))
    }

    pub fn precedes(&self, matcher: serde_json::Value) -> BindResult<bool> {
        Ok(self.inner_node.precedes(&self.matcher(matcher)?))
    }

    pub fn follows(&self, matcher: serde_json::Value) -> BindResult<bool> {
        Ok(self.inner_node.follows(&self.matcher(matcher)?))
    }

    pub fn get_match(&self, meta_var: String) -> Option<SgNode> {
        self.inner_node
            .get_env()
            .get_match(&meta_var)
            .map(|node| self.wrap(node.clone()))
    }

    pub fn get_multiple_matches(&self, meta_var: String) -> Vec<SgNode> {
        self.wrap_all(self.inner_node.get_env().get_multiple_matches(&meta_var))
    }

    pub fn get_transformed(&self, meta_var: String) -> Option<String> {
        self.inner_node
            .get_env()
            .get_transformed(&meta_var)
            // The transformed text, not its bytes.
            .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }

    pub fn find(&self, matcher: serde_json::Value) -> BindResult<Option<SgNode>> {
        let matcher = self.matcher(matcher)?;
        Ok(self.inner_node.find(&matcher).map(|found| self.wrap(found)))
    }

    pub fn find_all(&self, matcher: serde_json::Value) -> BindResult<Vec<SgNode>> {
        let matcher = self.matcher(matcher)?;
        Ok(self
            .inner_node
            .find_all(&matcher)
            .map(|found| self.wrap(found))
            .collect())
    }

    /// An edit that replaces this node with `text`: a string, or a node made
    /// by `root.builder` (anything whose `text()` returns a string).
    pub fn replace(&self, text: Replacement) -> JsEdit {
        let byte_range = self.inner_node.range();
        JsEdit {
            start_pos: byte_range.start as u32,
            end_pos: byte_range.end as u32,
            inserted_text: text.0,
        }
    }

    pub fn commit_edits(&self, edits: Vec<JsEdit>) -> BindResult<String> {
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

        let edits = edits
            .into_iter()
            .map(|edit| {
                (
                    edit.start_pos as usize,
                    edit.end_pos as usize,
                    edit.inserted_text,
                )
            })
            .collect();
        splice_edits(&old_content, offset, edits).map_err(BindError::new)
    }

    pub fn debug(&self) -> String {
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
        format_node(&node, 0)
    }

    pub fn get_root(&self) -> SgRoot {
        SgRoot {
            inner: Arc::clone(&self.root),
        }
    }

    /// Get the definition of the symbol at this node's position: the node
    /// at the definition, the root of its file and the definition's kind.
    ///
    /// Returns null if:
    /// - No semantic provider is configured
    /// - No symbol is found at this position
    /// - The definition cannot be resolved (e.g., external symbol)
    pub fn definition<E: Engine>(
        &self,
        env: Env<'_, '_, E>,
        options: Option<DefinitionOptions>,
    ) -> BindResult<Option<Definition>> {
        if let Some(ctx) = env.quickjs() {
            crate::sandbox::runtime_module::experimental(ctx, "SgNode.definition()");
        }
        #[cfg(not(feature = "native"))]
        {
            let _ = options;
            Ok(None)
        }
        #[cfg(feature = "native")]
        {
            let Some(provider) = &self.root.semantic_provider else {
                return Ok(None);
            };
            let Some(file_path) = self.root.filename.as_ref().map(std::path::PathBuf::from) else {
                return Ok(None);
            };

            let resolve_external = options
                .and_then(|options| options.resolve_external)
                .unwrap_or(true);
            let def_options = language_core::DefinitionOptions { resolve_external };

            let byte_range = self.inner_node.range();
            let range =
                language_core::ByteRange::new(byte_range.start as u32, byte_range.end as u32);

            let found = provider
                .get_definition(&file_path, range, def_options)
                .map_err(|e| BindError::new(format!("Failed to get definition: {}", e)))?;
            let Some(def_result) = found else {
                return Ok(None);
            };
            let location = &def_result.location;
            if location.file_path != file_path {
                // A file we have no root for yet: its language must parse.
                let lang_str = detect_language_from_path(&location.file_path);
                Lang::from_str(&lang_str)
                    .map_err(|e| BindError::new(format!("Unsupported language: {}", e)))?;
            }
            let Some(root) = self.root_of(&location.file_path, &def_result.content) else {
                return Ok(None);
            };
            Ok(
                SgNode::at_range(&root, location.range.start, location.range.end).map(|node| {
                    Definition {
                        node,
                        root: SgRoot { inner: root },
                        kind: def_result.kind.as_str().to_string(),
                    }
                }),
            )
        }
    }

    /// Find all references to the symbol at this node's position, one entry
    /// per file: its root and the nodes of the references in it.
    ///
    /// Returns an empty array if:
    /// - No semantic provider is configured
    /// - No symbol is found at this position
    ///
    /// In lightweight mode, this only searches files that have been processed.
    /// In accurate mode, this searches the entire workspace.
    pub fn references<E: Engine>(&self, env: Env<'_, '_, E>) -> BindResult<Vec<FileReferences>> {
        if let Some(ctx) = env.quickjs() {
            crate::sandbox::runtime_module::experimental(ctx, "SgNode.references()");
        }
        #[cfg(not(feature = "native"))]
        {
            Ok(Vec::new())
        }
        #[cfg(feature = "native")]
        {
            let Some(provider) = &self.root.semantic_provider else {
                return Ok(Vec::new());
            };
            let Some(file_path) = self.root.filename.as_ref().map(std::path::PathBuf::from) else {
                return Ok(Vec::new());
            };

            let byte_range = self.inner_node.range();
            let range =
                language_core::ByteRange::new(byte_range.start as u32, byte_range.end as u32);

            let refs_result = provider
                .find_references(&file_path, range)
                .map_err(|e| BindError::new(format!("Failed to find references: {}", e)))?;
            Ok(refs_result
                .files
                .iter()
                // Files with unsupported languages, or that do not parse, are left out.
                .filter_map(|file_refs| {
                    let root = self.root_of(&file_refs.file_path, &file_refs.content)?;
                    let nodes = file_refs
                        .locations
                        .iter()
                        .filter_map(|loc| SgNode::at_range(&root, loc.range.start, loc.range.end))
                        .collect();
                    Some(FileReferences {
                        root: SgRoot { inner: root },
                        nodes,
                    })
                })
                .collect())
        }
    }

    /// Get type information for the symbol at this node's position.
    ///
    /// TODO: Currently, this is not implemented by any of the semantic providers. So it's not publicly available.
    ///
    /// Returns null if:
    /// - No semantic provider is configured
    /// - Type information is not available
    pub fn type_info(&self) -> BindResult<Option<String>> {
        #[cfg(not(feature = "native"))]
        {
            Ok(None)
        }
        #[cfg(feature = "native")]
        {
            let Some(provider) = &self.root.semantic_provider else {
                return Ok(None);
            };
            let Some(file_path) = self.root.filename.as_ref().map(std::path::PathBuf::from) else {
                return Ok(None);
            };

            let byte_range = self.inner_node.range();
            let range =
                language_core::ByteRange::new(byte_range.start as u32, byte_range.end as u32);

            provider
                .get_type(&file_path, range)
                .map_err(|e| BindError::new(format!("Failed to get type: {}", e)))
        }
    }
}

/// Detect language from file path extension.
#[cfg(feature = "native")]
fn detect_language_from_path(path: &std::path::Path) -> String {
    match path.extension().and_then(|e| e.to_str()) {
        Some("ts") | Some("mts") | Some("cts") => "typescript".to_string(),
        Some("tsx") => "tsx".to_string(),
        Some("js") | Some("mjs") | Some("cjs") => "javascript".to_string(),
        Some("jsx") => "jsx".to_string(),
        Some("py") | Some("pyi") => "python".to_string(),
        _ => "typescript".to_string(), // Default to typescript
    }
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
pub fn splice_edits(
    old: &str,
    offset: usize,
    mut edits: Vec<(usize, usize, String)>,
) -> std::result::Result<String, String> {
    edits.sort_by_key(|(start, _, _)| *start);
    let mut text = String::with_capacity(old.len());
    let mut done = 0;
    for (start, end, inserted) in edits {
        let inside = start >= offset && end >= start && end - offset <= old.len();
        let (from, to) = (start.wrapping_sub(offset), end.wrapping_sub(offset));
        if !inside || !old.is_char_boundary(from) || !old.is_char_boundary(to) {
            return Err(format!(
                "commitEdits: the edit at {start}..{end} is outside this node ({offset}..{}); commit edits on a node that contains them, such as the root",
                offset + old.len()
            ));
        }
        if done > from {
            continue;
        }
        text.push_str(&old[done..from]);
        text.push_str(&inserted);
        done = to;
    }
    text.push_str(&old[done..]);
    Ok(text)
}

#[cfg(test)]
mod splice_tests {
    use super::splice_edits;

    #[test]
    fn edits_are_applied_in_order_and_overlaps_dropped() {
        let edits = vec![
            (14, 15, "2".to_string()),
            (10, 11, "b".to_string()),
            (10, 12, "x".to_string()),
        ];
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
