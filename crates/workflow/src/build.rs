//! Build step.
//!
//! Finds every `forEachFile(selector?, callback)` call and every function
//! step (`step(() => ...)`, `step(label, () => ...)`) in a workflow module,
//! extracts the function into its own module, which runs in an isolate, and
//! rewrites the call site so the function's outside variables travel as
//! captures:
//!
//! - module-level declarations and imports the function uses are copied into
//!   its module;
//! - locals of an enclosing function become captures, evaluated when the step
//!   starts and sent by value;
//! - anything else (assignment to an outside variable, a captured local that
//!   is reassigned, a captured function) is a build error.
//!
//! The rest of the module, the workflow body, must stay deterministic: it
//! runs again on every resume. So imports are sorted into classes
//! ([`ModuleClass`]). Pure modules (`path`, `url`, `codemod/ast-grep`, ...)
//! work anywhere; modules that touch files, the network, processes or the
//! clock only inside a step or callback. Package and relative imports the
//! body uses are listed in [`Built::body_imports`] for [`check_imports`],
//! which walks their import graphs.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use codemod_sandbox::codemod_modules::{codemod_module, CODEMOD_MODULES};
use oxc::allocator::Allocator;
use oxc::ast::ast::{
    Argument, Declaration, Expression, ImportDeclarationSpecifier, Statement, VariableDeclaration,
};
use oxc::ast::AstKind;
use oxc::codegen::{Codegen, CodegenOptions, CommentOptions};
use oxc::parser::Parser;
use oxc::semantic::{Scoping, SemanticBuilder, SymbolFlags, SymbolId};
use oxc::span::{GetSpan, SourceType, Span};
use oxc::transformer::{TransformOptions, Transformer};
use sha2::{Digest, Sha256};

/// Specifier of the authoring module. `codemod:workflow`, the older
/// spelling, names it too; see [`is_flow_module`].
pub const FLOW_MODULE: &str = "codemod/workflow";

/// Whether a specifier names the authoring module (`codemod/workflow`, or
/// the older `codemod:workflow`).
pub fn is_flow_module(specifier: &str) -> bool {
    codemod_module(specifier) == Some("workflow")
}

/// Specifier of the dependency module: `dependencyGraph`, `registry` and
/// `semver`.
pub const DEPS_MODULE: &str = "codemod/deps";

/// Whether a specifier names the dependency module (`codemod/deps`, or
/// `codemod:deps`).
pub fn is_deps_module(specifier: &str) -> bool {
    codemod_module(specifier) == Some("deps")
}

/// Specifier of the git module: `branch`, `commit` and `pullRequest`.
pub const GIT_MODULE: &str = "codemod/git";

/// Whether a specifier names the git module (`codemod/git`, or
/// `codemod:git`).
pub fn is_git_module(specifier: &str) -> bool {
    codemod_module(specifier) == Some("git")
}

/// Specifier of the ast-grep module: `parse`, and `astGrep`, the rule
/// handler `forEachFile` runs on each file.
pub const AST_GREP_MODULE: &str = "codemod/ast-grep";

/// Whether a specifier names the ast-grep module (`codemod/ast-grep`, or
/// `codemod:ast-grep`).
pub fn is_ast_grep_module(specifier: &str) -> bool {
    codemod_module(specifier) == Some("ast-grep")
}

/// Whether an import is `astGrep`, the rule handler factory of
/// `codemod/ast-grep`, by its imported name (a renamed import counts).
pub fn is_ast_grep_handler(source: &str, imported: Option<&str>) -> bool {
    is_ast_grep_module(source) && imported == Some("astGrep")
}

/// Specifier of the semantic module: the analyses (`symbols`, `dataflow`,
/// `callGraph`, ...) and the node and file queries (`mutations`, ...).
pub const SEMANTIC_MODULE: &str = "codemod/semantic";

/// Exports that moved from `codemod/ast-grep` to `codemod/semantic` (in
/// 2.1, before either was released there).
const MOVED_TO_SEMANTIC: &[&str] = &[
    "callGraph",
    "dataflow",
    "symbols",
    "types",
    "entryPoints",
    "lookup",
    "join",
    "crawl",
];

/// Why `name` cannot be imported from `codemod/ast-grep`, when it moved or
/// was removed.
fn ast_grep_import_hint(name: &str) -> Option<String> {
    if name == "jssgTransform" {
        return Some(JSSG_TRANSFORM_REMOVED.to_string());
    }
    if name == "createFile" {
        return Some(CREATE_FILE_MOVED.to_string());
    }
    MOVED_TO_SEMANTIC
        .contains(&name)
        .then(|| moved_message(name, SEMANTIC_MODULE))
}

/// Specifier of the files module: `files`, and the whole-file changes
/// `commitChanges()` takes.
pub const FILES_MODULE: &str = "codemod/files";

/// Exports that moved from `codemod/ast-edit` to `codemod/files` (in 2.1,
/// before either was released there).
const MOVED_TO_FILES: &[&str] = &["createFile", "moveFile", "deleteFile", "FileChange"];

/// The build error for importing the void `createFile(path, text)` of
/// `codemod/ast-grep` or `codemod/workflow`, which 2.1 replaced.
const CREATE_FILE_MOVED: &str = "'createFile' moved to \"codemod/files\", where it makes a change for commitChanges(): import { createFile } from \"codemod/files\" and call commitChanges([createFile(path, text)]) (`codemod workflow upgrade` rewrites it)";

/// Why `name` cannot be imported from `codemod/ast-edit`, when it moved.
fn ast_edit_import_hint(name: &str) -> Option<String> {
    MOVED_TO_FILES
        .contains(&name)
        .then(|| moved_message(name, FILES_MODULE))
}

/// Specifier of the AI module: `agent`, the coding-agent step, and `ask`
/// with its question builders (`yesNo`, `choice`, `number`, `list`).
pub const AI_MODULE: &str = "codemod/ai";

/// Whether a specifier names the AI module (`codemod/ai`, or `codemod:ai`).
pub fn is_ai_module(specifier: &str) -> bool {
    codemod_module(specifier) == Some("ai")
}

/// Whether a specifier is the module `codemod/ai` replaced (`codemod/assess`,
/// or `codemod:assess`).
fn is_assess_module(specifier: &str) -> bool {
    matches!(specifier, "codemod/assess" | "codemod:assess")
}

/// The build error for importing `codemod/assess`.
const ASSESS_MOVED: &str = "'codemod/assess' moved to \"codemod/ai\", where assess is called ask: import { ask, yesNo, choice, number, list } from \"codemod/ai\"";

/// The build error for importing `codemod/llm` in a workflow. 1.x jssg
/// transforms may still import `codemod:llm` (the CLI keeps it for them).
const LLM_MOVED: &str =
    "'codemod/llm' moved to \"codemod/ai\": import { generate } from \"codemod/ai\"";

/// The build error for importing `assess` from `codemod/ai`.
const ASSESS_RENAMED: &str =
    "'assess' is called ask in \"codemod/ai\": import { ask } from \"codemod/ai\"";

/// The build error for importing `installSkill` from `codemod/workflow`.
const INSTALL_SKILL_REMOVED: &str = "'installSkill' was removed from workflow.ts: a package installs its agent skill with an install-skill step in a workflow.yaml (what `codemod init --skill` writes), which keeps working";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{file}:{line}:{column}: {message}")]
pub struct BuildError {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

/// Output of the build: the rewritten workflow module and one module per
/// callback or function step, keyed by a content hash.
#[derive(Debug, Clone)]
pub struct Built {
    pub main: String,
    pub callbacks: BTreeMap<String, String>,
    /// Package and relative imports the workflow body uses; see [`check_imports`].
    pub body_imports: Vec<BodyImport>,
    /// What the Node.js host changes in the workflow file before loading it
    /// (see [`rewrite_for_node`]): functions the engine runs in isolates
    /// (`shard`'s) become references to their extracted modules, and
    /// imported `forEachFile` callbacks get the ids given to them here.
    pub node_splices: Vec<(Span, String)>,
    /// Deprecated modules the workflow file imports, types included
    /// (`codemod/main`, `codemod/langs/*`): the run notes each once.
    pub deprecated: Vec<&'static str>,
}

/// The deprecated codemod modules a file imports or re-exports from, type-only
/// imports included: `"codemod/main"` and `"codemod/langs/*"`, as named in
/// `codemod_sandbox::sandbox::runtime_module::DEPRECATED`.
pub fn deprecated_imports(source: &str) -> Vec<&'static str> {
    use oxc::ast::ast::ModuleDeclaration;

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    let mut found = Vec::new();
    for statement in &parsed.program.body {
        let specifier = match statement.as_module_declaration() {
            Some(ModuleDeclaration::ImportDeclaration(import)) => import.source.value.as_str(),
            Some(ModuleDeclaration::ExportNamedDeclaration(export)) => match &export.source {
                Some(source) => source.value.as_str(),
                None => continue,
            },
            Some(ModuleDeclaration::ExportAllDeclaration(export)) => export.source.value.as_str(),
            _ => continue,
        };
        let api = match specifier {
            "codemod/main" => "codemod/main",
            s if s.starts_with("codemod/langs/") => "codemod/langs/*",
            _ => continue,
        };
        if !found.contains(&api) {
            found.push(api);
        }
    }
    found
}

/// A package or relative import used by the workflow body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyImport {
    pub source: String,
    /// Where the import is, for error positions.
    pub offset: u32,
}

/// Where code from a module may run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleClass {
    /// `codemod/workflow` itself.
    Workflow,
    /// Deterministic: usable in the workflow body.
    Pure,
    /// Touches files, the network, processes, the clock or randomness: only
    /// inside a step or `forEachFile` callback.
    StepsOnly,
    /// A package or relative file, classified by [`check_imports`].
    Package,
}

/// Builtin modules the workflow body may use.
const PURE_BUILTINS: &[&str] = &[
    "path",
    "url",
    "util",
    "buffer",
    "string_decoder",
    "assert",
    "events",
    "zlib",
    "stream/web",
];

/// Globals no workflow code may use: the body runs again on every resume,
/// and callbacks are pure. See [`unavailable`].
const FORBIDDEN_GLOBALS: &[&str] = &[
    "fetch",
    "XMLHttpRequest",
    "WebSocket",
    "setTimeout",
    "setInterval",
    "setImmediate",
];

/// Where workflow code runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeSite {
    /// The workflow body.
    Body,
    /// A function step, `forEachFile` callback or reducer.
    Callback,
}

/// Why workflow code cannot use `name`, and the step to use instead: the
/// words of `unavailable` in `js/orchestrator.ts`, which both hosts throw
/// when such code runs.
pub fn unavailable(name: &str, site: CodeSite) -> String {
    let place = match site {
        CodeSite::Body => "the workflow body, which runs again on every resume",
        CodeSite::Callback => {
            "workflow callbacks (function steps, forEachFile callbacks and reducers)"
        }
    };
    match name {
        "fetch" | "XMLHttpRequest" | "WebSocket" => format!(
            "{name} is not available in {place}: declare the request as a step, await step(\"label\", http(url, options)), so it is recorded and not sent again on resume"
        ),
        "setTimeout" | "setInterval" | "setImmediate" => format!(
            "{name} is not available in {place}: wait between steps with await sleep(\"10s\")"
        ),
        _ => format!("{name} is not available in {place}"),
    }
}

/// The class of an import specifier, without looking at the file system.
pub fn module_class(specifier: &str) -> Result<ModuleClass, String> {
    use codemod_sandbox::sandbox::engine::target_files::{is_fs, FS_REPLACEMENT};
    if is_fs(specifier) {
        return Err(FS_REPLACEMENT.into());
    }
    if specifier == crate::run::YAML_STEPS_MODULE {
        // Only the workflow.yaml translation imports it, in the body.
        return Ok(ModuleClass::Pure);
    }
    if is_assess_module(specifier) {
        return Err(ASSESS_MOVED.into());
    }
    if codemod_module(specifier) == Some("llm") {
        return Err(LLM_MOVED.into());
    }
    match codemod_module(specifier) {
        Some("workflow") => return Ok(ModuleClass::Workflow),
        // `codemod/git` only describes steps, as `codemod/workflow` does,
        // and so does `agent` of `codemod/ai`, whose question builders work
        // anywhere; `ask()` itself rejects outside a step, as `registry` does.
        // The analyses of `codemod/semantic` only make lookups, which read
        // files when asked (inside steps), as `codemod/ast-grep`'s `parse`.
        Some("ast-grep" | "semantic" | "deps" | "git" | "ai") => return Ok(ModuleClass::Pure),
        Some(_) => return Ok(ModuleClass::StepsOnly),
        None => {}
    }
    if let Some(name) = specifier
        .strip_prefix("codemod/")
        .or_else(|| specifier.strip_prefix("codemod:"))
    {
        // The language maps (`codemod/ast-grep/langs/java`) are types only:
        // an import of one is gone once the types are stripped.
        if name.starts_with("ast-grep/langs/") || name.starts_with("langs/") {
            return Ok(ModuleClass::Pure);
        }
        // `jssgFile` and `jssgWouldChange` run 1.x transforms on a
        // callback's file.
        if name == "compat" {
            return Ok(ModuleClass::StepsOnly);
        }
        if name == "metrics" {
            return Err(format!(
                "'{specifier}' was removed: a transform reports counts by returning `{{ edit, data }}`, and a callback returns them as its output"
            ));
        }
        let modules: Vec<String> = CODEMOD_MODULES
            .iter()
            .filter(|module| **module != "llm")
            .map(|module| format!("codemod/{module}"))
            .collect();
        return Err(format!(
            "'{specifier}' is not a module workflows can import: those are {}. The codemod package's other exports are for Node.js",
            modules.join(", ")
        ));
    }
    let bare = specifier.strip_prefix("node:").unwrap_or(specifier);
    if PURE_BUILTINS.contains(&bare) {
        return Ok(ModuleClass::Pure);
    }
    if CALLBACK_BUILTINS.contains(&bare) {
        return Ok(ModuleClass::StepsOnly);
    }
    if specifier.starts_with("node:") || NODE_BUILTINS.contains(&bare) {
        return Err(unavailable_module(specifier));
    }
    Ok(ModuleClass::Package)
}

/// Built-in modules steps and callbacks may import besides
/// [`PURE_BUILTINS`]: what their isolates have (`child_process` there only
/// says to use `shell()`). `MODULES_IN_CALLBACKS` in the Node.js host's
/// `runtime/guards.mts` lists the same.
const CALLBACK_BUILTINS: &[&str] = &[
    "crypto",
    "os",
    "perf_hooks",
    "tty",
    "module",
    "child_process",
    "console",
];

/// Node.js's other built-in modules: no workflow code has them, in the CLI
/// or in the Node.js host. Any other `node:` module is refused too.
const NODE_BUILTINS: &[&str] = &[
    "async_hooks",
    "cluster",
    "constants",
    "dgram",
    "diagnostics_channel",
    "dns",
    "dns/promises",
    "domain",
    "http",
    "http2",
    "https",
    "inspector",
    "inspector/promises",
    "net",
    "path/posix",
    "path/win32",
    "assert/strict",
    "process",
    "punycode",
    "querystring",
    "readline",
    "readline/promises",
    "repl",
    "stream",
    "stream/consumers",
    "stream/promises",
    "sys",
    "timers",
    "timers/promises",
    "tls",
    "trace_events",
    "util/types",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
];

/// Why workflow code cannot import the built-in module `specifier`, and
/// what to use instead: the words of `unavailableModule` in the Node.js
/// host's `runtime/guards.mts`, which refuses the same modules.
pub fn unavailable_module(specifier: &str) -> String {
    let bare = specifier.strip_prefix("node:").unwrap_or(specifier);
    let instead = match bare {
        "net" | "http" | "https" | "http2" | "dns" | "dns/promises" | "dgram" | "tls" => {
            "declare the request as a step, await step(\"label\", http(url, options)), so it is recorded and not sent again on resume".to_string()
        }
        "timers" | "timers/promises" => "wait between steps with await sleep(\"10s\")".to_string(),
        "worker_threads" | "cluster" => {
            "run commands with await step(\"label\", shell(command))".to_string()
        }
        _ => {
            let names = |list: &[&str]| {
                list.iter()
                    .map(|name| format!("node:{name}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            format!(
                "the built-in modules it may import are {}, and in steps and callbacks also {}",
                names(PURE_BUILTINS),
                names(CALLBACK_BUILTINS)
            )
        }
    };
    format!("'{specifier}' is not available to workflow code: {instead}")
}

#[derive(Debug, Clone)]
struct ImportBinding {
    source: String,
    /// `None` for default and namespace imports.
    imported: Option<String>,
    /// The import rewritten for a single binding.
    line: String,
    /// Start of the import declaration.
    at: u32,
}

#[derive(Debug, Clone)]
struct ModuleDecl {
    /// Span whose text is copied, and whose references are followed.
    span: Span,
    emit: String,
}

struct Analysis<'a> {
    file: &'a str,
    source: &'a str,
    scoping: &'a Scoping,
    imports: HashMap<SymbolId, ImportBinding>,
    decls: HashMap<SymbolId, ModuleDecl>,
    /// Every identifier reference in the module: its span and resolved symbol
    /// (`None` for globals).
    references: Vec<IdentRef>,
    /// Variables initialised with a function or class expression.
    function_valued: HashSet<SymbolId>,
}

#[derive(Debug, Clone, Copy)]
struct IdentRef {
    span: Span,
    symbol: Option<SymbolId>,
    write: bool,
    value: bool,
}

#[derive(Default)]
struct CallbackParts {
    /// Import lines, by source position: imports run in the order written.
    imports: BTreeSet<(u32, String)>,
    /// Hoisted declarations, keyed by source position.
    hoisted: BTreeMap<u32, (Span, String)>,
    captures: BTreeSet<String>,
}

/// What kind of function is being extracted, for messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Isolated {
    Callback,
    GraphCallback,
    FunctionStep,
    ShardFunction,
    ShardFilter,
    Reducer,
}

impl Isolated {
    fn noun(self) -> &'static str {
        match self {
            Isolated::Callback => "forEachFile callback",
            Isolated::GraphCallback => "dependencyGraph callback",
            Isolated::FunctionStep => "function step",
            Isolated::ShardFunction => "shard function",
            Isolated::ShardFilter => "shard filter",
            Isolated::Reducer => "forEachFile reducer",
        }
    }
}

/// `codemod/workflow` exports that were removed with workflow state.
const REMOVED_STATE_API: &[&str] = &[
    "getState",
    "setState",
    "unsetState",
    "acquireLock",
    "setStepOutput",
    "getStepOutput",
    "getOrSetStepOutput",
];

/// Exports that moved from `codemod/workflow` to `codemod/deps`.
const MOVED_TO_DEPS: &[&str] = &["dependencyGraph", "registry", "semver"];

/// Exports that moved from `codemod/workflow` to `codemod/git`.
const MOVED_TO_GIT: &[&str] = &["branch", "commit", "pullRequest"];

/// Exports that moved from `codemod/workflow` to `codemod/ast-grep`.
const MOVED_TO_AST_GREP: &[&str] = &["astGrep"];

/// Exports that moved from `codemod/workflow` to `codemod/ai`.
const MOVED_TO_AI: &[&str] = &["agent"];

/// The build error for importing `jssgTransform` in a workflow file. Files
/// it imports may still: a 1.x transform that calls it runs through
/// `jssgFile`, and only there does it run (js/ast_grep.ts).
const JSSG_TRANSFORM_REMOVED: &str = "'jssgTransform' was removed in codemod 2.0: change each file from its own forEachFile callback (file.write(), file.rename()), or create files with codemod/files. A 1.x transform that calls it runs through jssgFile from \"codemod/compat\"";

/// Whether a specifier names `codemod/compat`, whose `jssgFile` and
/// `jssgWouldChange` run 1.x transforms: also `codemod:compat`, and
/// `codemod-internal:jssg-compat`, which workflows `codemod workflow upgrade`
/// wrote before `codemod/compat` existed import.
fn is_compat_module(specifier: &str) -> bool {
    matches!(
        specifier,
        "codemod/compat" | "codemod:compat" | "codemod-internal:jssg-compat"
    )
}

/// What a callback module's imports of the 1.x transforms `jssgFile` and
/// `jssgWouldChange` run end with (`./scripts/codemod.ts?codemod-compat=…`):
/// such a transform, and the files it imports, load apart from the rest of
/// the code, and there `codemod/ast-grep` has `jssgTransform`
/// ([`codemod_sandbox::sandbox::engine::quickjs_adapters::CompatGraphResolver`]).
/// The secret, new in every process, keeps any other code from loading a
/// module that way: the workers of this process's steps accept it
/// (tasks/isolate.rs). It is not part of callback ids.
pub(crate) fn compat_entry() -> &'static str {
    use codemod_sandbox::sandbox::engine::quickjs_adapters::COMPAT_GRAPH_MARK;
    static ENTRY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ENTRY.get_or_init(|| format!("{COMPAT_GRAPH_MARK}={}", uuid::Uuid::new_v4().simple()))
}

/// The name a callback module gives the transform module `jssgFile` and
/// `jssgWouldChange` get, imported for them, in place of `local`.
fn compat_binding(local: &str) -> String {
    format!("__codemodCompat_{local}")
}

/// `text`, the source at `span`, with the given parts of it replaced.
fn spliced(source: &str, span: Span, splices: &[(Span, String)]) -> String {
    let mut text = source[span.start as usize..span.end as usize].to_string();
    let mut inside: Vec<&(Span, String)> = splices
        .iter()
        .filter(|(at, _)| span.start <= at.start && at.end <= span.end)
        .collect();
    inside.sort_by_key(|(at, _)| std::cmp::Reverse(at.start));
    for (at, replacement) in inside {
        text.replace_range(
            (at.start - span.start) as usize..(at.end - span.start) as usize,
            replacement,
        );
    }
    text
}

/// Where an export that moved out of `codemod/workflow` went.
fn moved_from_workflow(name: &str) -> Option<&'static str> {
    if MOVED_TO_GIT.contains(&name) {
        Some(GIT_MODULE)
    } else if MOVED_TO_DEPS.contains(&name) {
        Some(DEPS_MODULE)
    } else if MOVED_TO_AST_GREP.contains(&name) {
        Some(AST_GREP_MODULE)
    } else if MOVED_TO_AI.contains(&name) {
        Some(AI_MODULE)
    } else {
        None
    }
}

/// The build error for importing a name that moved out of `codemod/workflow`.
fn moved_message(name: &str, moved_to: &str) -> String {
    format!("'{name}' moved to \"{moved_to}\": import {{ {name} }} from \"{moved_to}\"")
}

/// Why `name` cannot be imported from `codemod/workflow` any more, when it
/// moved or was removed.
fn workflow_import_hint(name: &str) -> Option<String> {
    if name == "installSkill" {
        return Some(INSTALL_SKILL_REMOVED.to_string());
    }
    if name == "createFile" {
        return Some(CREATE_FILE_MOVED.to_string());
    }
    moved_from_workflow(name).map(|moved_to| moved_message(name, moved_to))
}

pub fn build(file: &str, source: &str) -> Result<Built, BuildError> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if let Some(error) = parsed.errors.first() {
        return Err(error_at(file, source, 0, error.to_string()));
    }
    let program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program).semantic;
    let scoping = semantic.scoping();

    let mut analysis = Analysis {
        file,
        source,
        scoping,
        imports: HashMap::new(),
        decls: HashMap::new(),
        references: Vec::new(),
        function_valued: HashSet::new(),
    };

    // Value imports are re-emitted (or dropped) below, so their declarations
    // are cut from the body.
    let mut import_spans: Vec<Span> = Vec::new();
    let mut side_effect_imports: Vec<(String, u32)> = Vec::new();
    for statement in &program.body {
        match statement {
            Statement::ImportDeclaration(import) => {
                if import.import_kind.is_type() {
                    continue;
                }
                let module = import.source.value.to_string();
                let class = module_class(&module)
                    .map_err(|message| analysis.error(import.source.span.start, message))?;
                // One spelling in what the build emits, so `codemod:workflow`
                // and `codemod/workflow` give the same callback ids.
                let module = match codemod_module(&module) {
                    Some(name) => format!("codemod/{name}"),
                    None => module,
                };
                import_spans.push(import.span);
                let Some(specifiers) = &import.specifiers else {
                    side_effect_imports.push((module, import.span.start));
                    continue;
                };
                if specifiers.is_empty() {
                    side_effect_imports.push((module, import.span.start));
                    continue;
                }
                for specifier in specifiers {
                    let (local, imported, line) = match specifier {
                        ImportDeclarationSpecifier::ImportSpecifier(s) => {
                            if s.import_kind.is_type() {
                                continue;
                            }
                            let imported = s.imported.name().to_string();
                            if module == "codemod/workflow"
                                && REMOVED_STATE_API.contains(&imported.as_str())
                            {
                                return Err(analysis.error(
                                    s.span.start,
                                    format!(
                                        "'{imported}' was removed: workflows have no state. Give a step what it needs (a function step's variables, jssg `params`, shell `env`) and read what it found from its result"
                                    ),
                                ));
                            }
                            if module == FLOW_MODULE {
                                if let Some(hint) = workflow_import_hint(&imported) {
                                    return Err(analysis.error(s.span.start, hint));
                                }
                            }
                            if module == AI_MODULE && imported == "assess" {
                                return Err(
                                    analysis.error(s.span.start, ASSESS_RENAMED.to_string())
                                );
                            }
                            if is_ast_grep_module(&module) {
                                if let Some(hint) = ast_grep_import_hint(&imported) {
                                    return Err(analysis.error(s.span.start, hint));
                                }
                            }
                            if codemod_module(&module) == Some("ast-edit") {
                                if let Some(hint) = ast_edit_import_hint(&imported) {
                                    return Err(analysis.error(s.span.start, hint));
                                }
                            }
                            let line = format!(
                                "import {{ {imported} as {} }} from {:?};",
                                s.local.name, module
                            );
                            (&s.local, Some(imported), line)
                        }
                        ImportDeclarationSpecifier::ImportDefaultSpecifier(s) => {
                            let line = format!("import {} from {:?};", s.local.name, module);
                            (&s.local, None, line)
                        }
                        ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                            if class == ModuleClass::Workflow {
                                return Err(analysis.error(
                                    s.span.start,
                                    format!(
                                        "import what you use from \"{module}\" by name (import {{ step, forEachFile }} from \"{module}\"): the build finds callbacks by those names"
                                    ),
                                ));
                            }
                            let line = format!("import * as {} from {:?};", s.local.name, module);
                            (&s.local, None, line)
                        }
                    };
                    if class == ModuleClass::Workflow && imported.as_deref() == Some("parse") {
                        return Err(analysis.error(
                            specifier.span().start,
                            "parse comes from \"codemod/ast-grep\" now: import { parse } from \"codemod/ast-grep\"".to_string(),
                        ));
                    }
                    analysis.imports.insert(
                        local.symbol_id(),
                        ImportBinding {
                            source: module.clone(),
                            imported,
                            line,
                            at: import.span.start,
                        },
                    );
                }
            }
            Statement::VariableDeclaration(declaration) => {
                analysis.collect_variables(declaration);
            }
            Statement::FunctionDeclaration(function) => {
                if let Some(id) = &function.id {
                    analysis.collect_whole(id.symbol_id(), function.span);
                }
            }
            Statement::ClassDeclaration(class) => {
                if let Some(id) = &class.id {
                    analysis.collect_whole(id.symbol_id(), class.span);
                }
            }
            Statement::ExportNamedDeclaration(export)
                if !export.export_kind.is_type()
                    && export.source.as_ref().is_some_and(|source| {
                        codemod_module(&source.value) == Some("workflow")
                    }) =>
            {
                // `export { branch } from "codemod/workflow"`: the same
                // migration hints as an import.
                for specifier in &export.specifiers {
                    if specifier.export_kind.is_type() {
                        continue;
                    }
                    let name = specifier.local.name().to_string();
                    let Some(hint) = workflow_import_hint(&name) else {
                        continue;
                    };
                    return Err(analysis.error(specifier.span.start, hint));
                }
            }
            Statement::ExportNamedDeclaration(export) => match &export.declaration {
                Some(Declaration::VariableDeclaration(declaration)) => {
                    analysis.collect_variables(declaration);
                }
                Some(Declaration::FunctionDeclaration(function)) => {
                    if let Some(id) = &function.id {
                        analysis.collect_whole(id.symbol_id(), function.span);
                    }
                }
                Some(Declaration::ClassDeclaration(class)) => {
                    if let Some(id) = &class.id {
                        analysis.collect_whole(id.symbol_id(), class.span);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    // Callbacks imported from files are extracted, not loaded: their
    // imports leave the body, and their modules import the files.
    let imported = crate::imported::analyze(file, source, &program, &semantic)?;
    for callback in &imported.callbacks {
        analysis.imports.remove(&callback.symbol);
    }

    // Functions to extract, in source order: forEachFile callbacks and
    // inline function steps.
    let mut sites: Vec<(Span, Isolated)> = Vec::new();
    // The transforms `jssgFile` and `jssgWouldChange` are given: where, and
    // the namespace import named there.
    let mut compat_arguments: Vec<(Span, SymbolId)> = Vec::new();
    for node in semantic.nodes().iter() {
        match node.kind() {
            AstKind::IdentifierReference(ident) => {
                let reference = scoping.get_reference(ident.reference_id());
                analysis.references.push(IdentRef {
                    span: ident.span,
                    symbol: reference.symbol_id(),
                    write: reference.is_write(),
                    value: reference.is_value(),
                });
            }
            AstKind::VariableDeclarator(declarator) => {
                if matches!(
                    declarator
                        .init
                        .as_ref()
                        .map(Expression::get_inner_expression),
                    Some(
                        Expression::ArrowFunctionExpression(_)
                            | Expression::FunctionExpression(_)
                            | Expression::ClassExpression(_)
                    )
                ) {
                    for binding in declarator.id.get_binding_identifiers() {
                        analysis.function_valued.insert(binding.symbol_id());
                    }
                }
            }
            // `deps.dependencyGraph` through a namespace import: the build
            // finds graph callbacks by the imported name only.
            AstKind::StaticMemberExpression(member)
                if member.property.name == "dependencyGraph" =>
            {
                let Expression::Identifier(object) = &member.object else {
                    continue;
                };
                let namespace = scoping
                    .get_reference(object.reference_id())
                    .symbol_id()
                    .and_then(|symbol| analysis.imports.get(&symbol))
                    .filter(|import| {
                        is_deps_module(&import.source) && import.line.starts_with("import * as ")
                    });
                if let Some(import) = namespace {
                    return Err(analysis.error(
                        member.span.start,
                        format!(
                            "import dependencyGraph by name (import {{ dependencyGraph }} from \"{}\"): the build finds its callbacks by that name",
                            import.source
                        ),
                    ));
                }
            }
            AstKind::CallExpression(call) => {
                let Expression::Identifier(callee) = &call.callee else {
                    continue;
                };
                let Some(symbol) = scoping.get_reference(callee.reference_id()).symbol_id() else {
                    continue;
                };
                // `jssgFile(transform, file)`, where `transform` is a file's
                // namespace import: the transform it gets loads apart.
                let runs_transform = analysis.imports.get(&symbol).is_some_and(|import| {
                    is_compat_module(&import.source)
                        && matches!(
                            import.imported.as_deref(),
                            Some("jssgFile" | "jssgWouldChange")
                        )
                });
                if runs_transform {
                    if let Some(Expression::Identifier(argument)) = call
                        .arguments
                        .first()
                        .and_then(Argument::as_expression)
                        .map(Expression::get_inner_expression)
                    {
                        let namespace = scoping
                            .get_reference(argument.reference_id())
                            .symbol_id()
                            .filter(|namespace| {
                                analysis.imports.get(namespace).is_some_and(|import| {
                                    import.line.starts_with("import * as ")
                                        && module_class(&import.source) == Ok(ModuleClass::Package)
                                })
                            });
                        if let Some(namespace) = namespace {
                            compat_arguments.push((argument.span, namespace));
                        }
                    }
                }
                let workflow_function = analysis.imports.get(&symbol).and_then(|import| {
                    let imported = import.imported.as_deref()?;
                    (is_flow_module(&import.source)
                        || is_deps_module(&import.source) && imported == "dependencyGraph")
                        .then(|| imported.to_string())
                });
                match workflow_function.as_deref() {
                    Some(task @ ("forEachFile" | "dependencyGraph")) => {
                        let kind = if task == "forEachFile" {
                            Isolated::Callback
                        } else {
                            Isolated::GraphCallback
                        };
                        // `forEachFile(selector, callback, reducer, initial)`.
                        let reducing = task == "forEachFile" && call.arguments.len() > 2;
                        if reducing {
                            sites.extend(
                                reducer_site(&imported, call)
                                    .map_err(|(at, message)| analysis.error(at, message))?,
                            );
                        }
                        let callback = if reducing {
                            call.arguments.get(1)
                        } else {
                            call.arguments.last()
                        };
                        // `satisfies`, `as`, `!` and parentheses are only types.
                        let inner = callback
                            .and_then(Argument::as_expression)
                            .map(Expression::get_inner_expression);
                        match (callback, inner) {
                            (_, Some(Expression::ArrowFunctionExpression(f))) => {
                                sites.push((f.span, kind))
                            }
                            (_, Some(Expression::FunctionExpression(f))) => {
                                sites.push((f.span, kind))
                            }
                            // `astGrep(...)`, a variable holding it, or an imported callback.
                            (_, Some(Expression::CallExpression(_))) if task == "forEachFile" => {}
                            (_, Some(Expression::Identifier(id)))
                                if task == "forEachFile"
                                    && !scoping
                                        .get_reference(id.reference_id())
                                        .symbol_id()
                                        .is_some_and(|symbol| {
                                            scoping.symbol_flags(symbol).intersects(
                                                SymbolFlags::Function | SymbolFlags::Class,
                                            ) || analysis.function_valued.contains(&symbol)
                                        }) => {}
                            (Some(other), _) => {
                                return Err(analysis.error(
                                    other.span().start,
                                    format!("{task}'s callback must be written inline as a function, so the build can extract it"),
                                ));
                            }
                            (None, _) => {
                                return Err(analysis.error(
                                    call.span.start,
                                    if task == "forEachFile" {
                                        "forEachFile takes a callback, written inline or imported from its file, or astGrep(...), optionally after a selector"
                                    } else {
                                        "dependencyGraph takes a callback, optionally after options"
                                    }
                                    .to_string(),
                                ));
                            }
                        }
                    }
                    Some("shard") => sites.extend(shard_functions(call)),
                    Some("step") => {
                        for argument in call.arguments.iter().take(2) {
                            match argument
                                .as_expression()
                                .map(Expression::get_inner_expression)
                            {
                                Some(Expression::ArrowFunctionExpression(f)) => {
                                    sites.push((f.span, Isolated::FunctionStep))
                                }
                                Some(Expression::FunctionExpression(f)) => {
                                    sites.push((f.span, Isolated::FunctionStep))
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    // Only the outermost function of a nest is extracted; using step() or
    // forEachFile inside it is reported by callback_parts.
    sites.sort_by_key(|(span, _)| span.start);
    let mut outermost: Vec<(Span, Isolated)> = Vec::new();
    for (span, kind) in sites {
        let nested = outermost
            .iter()
            .any(|(outer, _)| outer.start <= span.start && span.end <= outer.end);
        if !nested {
            outermost.push((span, kind));
        }
    }

    let mut callbacks = BTreeMap::new();
    let mut splices: Vec<(Span, String)> = Vec::new();
    let mut node_splices: Vec<(Span, String)> = Vec::new();
    for &(span, kind) in &outermost {
        let parts = analysis.callback_parts(span, kind)?;
        let callback_source = &source[span.start as usize..span.end as usize];
        let destructure = parts
            .captures
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");

        let compose = |imports: &BTreeSet<(u32, String)>,
                       hoisted: &mut dyn Iterator<Item = String>,
                       callback: &str| {
            let mut module = String::new();
            for (_, line) in imports {
                module.push_str(line);
                module.push('\n');
            }
            for text in hoisted {
                module.push_str(&text);
                module.push('\n');
            }
            module.push_str(&format!(
                "const __make = ({{ {destructure} }}) => ({callback});\n"
            ));
            module
        };
        let module = compose(
            &parts.imports,
            &mut parts.hoisted.values().map(|(_, text)| text.clone()),
            callback_source,
        );
        // The id covers what the author wrote, without comments: not the
        // prelude, which changes with the CLI, nor how the module imports
        // the transforms `jssgFile` runs. A recorded step must not look
        // changed after an update, or after a comment was edited.
        let id = content_id(
            &strip_types(file, &module, false)
                .map_err(|message| analysis.error(span.start, message))?,
        );
        let mut module = match analysis.compat_imports(span, &parts, &compat_arguments) {
            None => module,
            Some((imports, splices)) => compose(
                &imports,
                &mut parts.hoisted.values().map(|(at, text)| {
                    text.replacen(analysis.text(*at), &spliced(source, *at, &splices), 1)
                }),
                &spliced(source, span, &splices),
            ),
        };
        let helpers = helper_analyses(
            Path::new(file).parent().unwrap_or(Path::new(".")),
            &module,
            None,
        );
        // Where the callback starts, in the module and in the workflow file,
        // so an error inside it can name the workflow's line.
        let callback_at = module[..module.rfind("const __make = ").unwrap_or(0)]
            .matches('\n')
            .count();
        module.push_str(crate::js::CALLBACK_PRELUDE_TS);
        // After stripping types, which drops an import nothing uses.
        let (stripped, module_lines) = strip_types_mapped(file, &module, true)
            .map_err(|message| analysis.error(span.start, message))?;
        let module = stripped
            + helpers.as_str()
            + workflow_lines(file, source, span, callback_at, &module_lines, &id).as_str();
        let reference = format!("__flowCallback({id:?}, () => ({{ {destructure} }}))");
        if matches!(kind, Isolated::ShardFunction | Isolated::ShardFilter) {
            node_splices.push((span, reference.clone()));
        }
        splices.push((span, reference));
        callbacks.insert(id, module);
    }

    // Imported callbacks: their modules import the files. The id covers the
    // files too, so a step runs again when they change.
    let base = Path::new(file).parent().unwrap_or(Path::new("."));
    let mut node_cuts: BTreeSet<(u32, u32)> = BTreeSet::new();
    let mut kept_for_node: HashSet<SymbolId> = HashSet::new();
    let mut needs_imported = false;
    for callback in &imported.callbacks {
        let module = format!(
            "import __imported from {:?};\nconst __make = ({{  }}) => (__imported);\n",
            callback.specifier
        );
        let files = crate::imported::imported_text(base, &callback.specifier)
            .map_err(|message| analysis.error(callback.argument.start, message))?;
        let stripped = strip_types(file, &module, false)
            .map_err(|message| analysis.error(callback.argument.start, message))?;
        let id = content_id(&format!("{stripped}\0{files}"));
        let helpers = helper_analyses(base, &module, Some(&files));
        let module = strip_types(
            file,
            &format!("{module}{}", crate::js::CALLBACK_PRELUDE_TS),
            true,
        )
        .map_err(|message| analysis.error(callback.argument.start, message))?
            + helpers.as_str();
        callbacks.insert(id.clone(), module);
        let keyed = |text: String| match callback.shorthand {
            Some(key) => format!("{key}: {text}"),
            None => text,
        };
        let reference = keyed(format!("__flowCallback({id:?}, () => ({{  }}))"));
        splices.push((callback.argument, reference.clone()));
        if callback.role.isolated() {
            node_splices.push((callback.argument, reference));
            node_cuts.insert((callback.cut.start, callback.cut.end));
        } else {
            needs_imported = true;
            kept_for_node.insert(callback.symbol);
            node_splices.push((
                callback.argument,
                keyed(format!(
                    "{}({id:?}, {})",
                    crate::imported::IMPORTED_REFERENCE,
                    callback.name
                )),
            ));
        }
    }
    // A Node.js host loads a callback that runs in place; one that runs in
    // an isolate it does not.
    for callback in &imported.callbacks {
        if kept_for_node.contains(&callback.symbol) {
            node_cuts.remove(&(callback.cut.start, callback.cut.end));
        }
    }
    node_splices.extend(
        node_cuts
            .into_iter()
            .map(|(start, end)| (Span::new(start, end), String::new())),
    );
    if !node_splices.is_empty() {
        let mut names = vec!["__callback as __flowCallback".to_string()];
        if needs_imported {
            names.push(format!(
                "__importedCallback as {}",
                crate::imported::IMPORTED_REFERENCE
            ));
        }
        // At the end, so every line stays where it was: imports are hoisted.
        // `codemod:workflow` resolves to the codemod package's own module
        // wherever the workflow is.
        let end = source.len() as u32;
        node_splices.push((
            Span::new(end, end),
            format!(
                "\nimport {{ {} }} from \"codemod:workflow\";\n",
                names.join(", ")
            ),
        ));
    }

    // Imports the body keeps: codemod/workflow, and others the body itself
    // uses. Those that only extracted code uses are left to its modules.
    let in_extracted = |at: Span| {
        outermost
            .iter()
            .any(|(span, _)| span.start <= at.start && at.end <= span.end)
    };
    // Workflow code reaches the network and waits only through declared
    // steps: `fetch` and timers, as globals, are errors here rather than
    // when the run gets to them.
    for reference in analysis.references.iter().filter(|r| r.symbol.is_none()) {
        let name = &source[reference.span.start as usize..reference.span.end as usize];
        if FORBIDDEN_GLOBALS.contains(&name) {
            let site = if in_extracted(reference.span) {
                CodeSite::Callback
            } else {
                CodeSite::Body
            };
            return Err(analysis.error(reference.span.start, unavailable(name, site)));
        }
    }

    // The code the body can run: what runs when the module loads (top-level
    // statements other than function and class declarations and
    // function-valued variables), the default export, and every
    // module-level declaration such code refers to, outside the extracted
    // callbacks. A module-level function only steps call never runs in the
    // body, so the modules it uses need not be the body's.
    let runs_in_body = body_code(&program, &analysis, &in_extracted);
    let in_body = |at: Span| {
        !in_extracted(at)
            && runs_in_body
                .iter()
                .any(|span| span.start <= at.start && at.end <= span.end)
    };

    // The body's imports, by source position: modules are evaluated in the
    // order they are imported, which a side-effect import may rely on.
    let mut body_lines: Vec<(u32, String)> = Vec::new();
    let mut body_imports: Vec<BodyImport> = Vec::new();
    let mut bindings: Vec<(&SymbolId, &ImportBinding)> = analysis.imports.iter().collect();
    bindings.sort_by_key(|(_, binding)| (binding.at, binding.line.clone()));
    for (symbol, binding) in bindings {
        let class = module_class(&binding.source).unwrap_or(ModuleClass::Package);
        if class == ModuleClass::Workflow {
            body_lines.push((binding.at, binding.line.clone()));
            continue;
        }
        let body_use = analysis
            .references
            .iter()
            .find(|r| r.value && r.symbol == Some(*symbol) && in_body(r.span));
        let Some(body_use) = body_use else {
            continue;
        };
        if class == ModuleClass::StepsOnly {
            return Err(analysis.error(
                body_use.span.start,
                format!(
                    "uses '{}' from '{}' outside a step; it can change between runs, so use it inside step(() => ...) or a forEachFile callback",
                    analysis.name(*symbol),
                    binding.source
                ),
            ));
        }
        if class == ModuleClass::Package
            && !body_imports
                .iter()
                .any(|import| import.source == binding.source)
        {
            body_imports.push(BodyImport {
                source: binding.source.clone(),
                offset: binding.at,
            });
        }
        body_lines.push((binding.at, binding.line.clone()));
    }
    for (module, at) in side_effect_imports {
        match module_class(&module).unwrap_or(ModuleClass::Package) {
            ModuleClass::StepsOnly => {
                return Err(analysis.error(
                    at,
                    format!("imports '{module}' for its side effects in the workflow body; import it where a step uses it"),
                ))
            }
            ModuleClass::Package => body_imports.push(BodyImport {
                source: module.clone(),
                offset: at,
            }),
            _ => {}
        }
        body_lines.push((at, format!("import {module:?};")));
    }
    body_lines.sort();
    let body_lines: Vec<String> = std::iter::once(format!(
        "import {{ __callback as __flowCallback }} from {FLOW_MODULE:?};"
    ))
    .chain(body_lines.into_iter().map(|(_, line)| line))
    .collect();
    for span in import_spans {
        splices.push((span, String::new()));
    }

    let mut main = source.to_string();
    splices.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
    for (span, replacement) in splices {
        main.replace_range(span.start as usize..span.end as usize, &replacement);
    }
    let main = format!("{}\n{main}", body_lines.join("\n"));
    let main =
        strip_types(file, &main, true).map_err(|message| error_at(file, source, 0, message))?;

    Ok(Built {
        deprecated: deprecated_imports(source),
        main,
        callbacks,
        body_imports,
        node_splices,
    })
}

/// The spans of the workflow file that can run in the body: the top-level
/// code that runs when the module loads (the default export included), and,
/// transitively, the module-level declarations it refers to outside the
/// extracted callbacks (`in_extracted`). A function, or a class nothing of
/// which runs when it is declared, that only extracted code reaches is not
/// part of it.
fn body_code(
    program: &oxc::ast::ast::Program<'_>,
    analysis: &Analysis<'_>,
    in_extracted: &dyn Fn(Span) -> bool,
) -> Vec<Span> {
    use oxc::ast::ast::{Class, ClassElement, ExportDefaultDeclarationKind};

    // Whether declaring the class runs none of its code: no `extends`, no
    // computed keys, no static fields or blocks (decorators aside).
    fn inert(class: &Class<'_>) -> bool {
        class.super_class.is_none()
            && class.body.body.iter().all(|element| match element {
                ClassElement::StaticBlock(_) => false,
                ClassElement::MethodDefinition(method) => !method.computed,
                ClassElement::PropertyDefinition(property) => {
                    !property.computed && !(property.r#static && property.value.is_some())
                }
                ClassElement::AccessorProperty(property) => {
                    !property.computed && !(property.r#static && property.value.is_some())
                }
                ClassElement::TSIndexSignature(_) => true,
            })
    }
    let lazy_init = |init: Option<&Expression<'_>>| match init.map(Expression::get_inner_expression)
    {
        Some(Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)) => true,
        Some(Expression::ClassExpression(class)) => inert(class),
        _ => false,
    };
    // Module-level functions that only keep a function argument for later:
    // for each, which parameters are used only inside a function expression
    // it returns (`perFile(compute)` returning `(node) => … compute(…) …`).
    // Calling such a function runs none of that argument.
    let symbol_at = |span: Span| {
        analysis
            .references
            .iter()
            .find(|r| r.span == span)
            .and_then(|r| r.symbol)
    };
    let mut deferring: HashMap<SymbolId, Vec<bool>> = HashMap::new();
    let mut note_function = |function: &oxc::ast::ast::Function<'_>| {
        let (Some(id), Some(body)) = (&function.id, &function.body) else {
            return;
        };
        let returned: Vec<Span> = body
            .statements
            .iter()
            .filter_map(|statement| match statement {
                Statement::ReturnStatement(ret) => ret.argument.as_ref(),
                _ => None,
            })
            .map(Expression::get_inner_expression)
            .filter(|e| {
                matches!(
                    e,
                    Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
                )
            })
            .map(GetSpan::span)
            .collect();
        let params: Vec<bool> = function
            .params
            .items
            .iter()
            .map(|param| {
                let Some(binding) = param.pattern.get_binding_identifier() else {
                    return false;
                };
                let symbol = binding.symbol_id();
                analysis
                    .references
                    .iter()
                    .filter(|r| r.symbol == Some(symbol))
                    .all(|r| {
                        !r.write
                            && returned
                                .iter()
                                .any(|f| f.start <= r.span.start && r.span.end <= f.end)
                    })
            })
            .collect();
        if params.iter().any(|deferred| *deferred) {
            deferring.insert(id.symbol_id(), params);
        }
    };
    for statement in &program.body {
        match statement {
            Statement::FunctionDeclaration(function) => note_function(function),
            Statement::ExportNamedDeclaration(export) => {
                if let Some(Declaration::FunctionDeclaration(function)) = &export.declaration {
                    note_function(function)
                }
            }
            _ => {}
        }
    }
    // `const x = f(fn, …)` where `f` keeps every function argument for
    // later: the call and its other arguments run when the module loads;
    // the functions it is given run when `x` is called, so they are body
    // code only if the body reaches `x` (and then the whole declarator is).
    let deferred_call = |init: Option<&Expression<'_>>| -> Option<Vec<Span>> {
        let Some(Expression::CallExpression(call)) = init.map(Expression::get_inner_expression)
        else {
            return None;
        };
        let Expression::Identifier(callee) = call.callee.get_inner_expression() else {
            return None;
        };
        let params = deferring.get(&symbol_at(callee.span)?)?;
        let mut runs = vec![callee.span];
        let mut defers = false;
        for (index, argument) in call.arguments.iter().enumerate() {
            match argument
                .as_expression()
                .map(Expression::get_inner_expression)
            {
                Some(
                    Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_),
                ) => {
                    if !params.get(index).copied().unwrap_or(false) {
                        return None;
                    }
                    defers = true;
                }
                _ => runs.push(argument.span()),
            }
        }
        defers.then_some(runs)
    };
    let variables = |declaration: &VariableDeclaration<'_>, spans: &mut Vec<Span>| {
        for declarator in &declaration.declarations {
            if lazy_init(declarator.init.as_ref()) {
                continue;
            }
            // A destructuring pattern's defaults run at load: keep those whole.
            let plain = declarator.id.get_binding_identifier().is_some();
            match deferred_call(declarator.init.as_ref()).filter(|_| plain) {
                Some(runs) => spans.extend(runs),
                None => spans.push(declarator.span),
            }
        }
    };

    let mut spans: Vec<Span> = Vec::new();
    for statement in &program.body {
        match statement {
            Statement::ImportDeclaration(_) | Statement::FunctionDeclaration(_) => {}
            Statement::ClassDeclaration(class) if inert(class) => {}
            Statement::VariableDeclaration(declaration) => variables(declaration, &mut spans),
            Statement::ExportNamedDeclaration(export) => match &export.declaration {
                Some(Declaration::VariableDeclaration(declaration)) => {
                    variables(declaration, &mut spans)
                }
                Some(Declaration::FunctionDeclaration(_)) => {}
                Some(Declaration::ClassDeclaration(class)) if inert(class) => {}
                _ => spans.push(export.span),
            },
            Statement::ExportDefaultDeclaration(export) => match &export.declaration {
                // The workflow's main function: the body.
                ExportDefaultDeclarationKind::FunctionDeclaration(f) => spans.push(f.span),
                _ => spans.push(export.span),
            },
            other => spans.push(other.span()),
        }
    }

    // What that code refers to, transitively.
    let mut reached: HashSet<SymbolId> = HashSet::new();
    let mut next = 0;
    while next < spans.len() {
        let span = spans[next];
        next += 1;
        let found: Vec<SymbolId> = analysis
            .references_in(span)
            .filter(|reference| !in_extracted(reference.span))
            .filter_map(|reference| reference.symbol)
            .filter(|symbol| analysis.decls.contains_key(symbol))
            .collect();
        for symbol in found {
            if reached.insert(symbol) {
                spans.push(analysis.decls[&symbol].span);
            }
        }
    }
    spans
}

/// The reducer of `forEachFile(selector, callback, reducer, initial)` (or of
/// `forEachFile(selector, astGrep(rules), reducer, initial)`, which folds
/// each file's counts) to extract: `None` when it is imported from a file
/// (the imported analysis has it), or where and why it cannot be.
fn reducer_site(
    imported: &crate::imported::Imports,
    call: &oxc::ast::ast::CallExpression<'_>,
) -> Result<Option<(Span, Isolated)>, (u32, String)> {
    let Some(reducer) = call.arguments.get(2) else {
        return Ok(None);
    };
    match reducer.as_expression().map(Expression::get_inner_expression) {
        Some(Expression::ArrowFunctionExpression(f)) => Ok(Some((f.span, Isolated::Reducer))),
        Some(Expression::FunctionExpression(f)) => Ok(Some((f.span, Isolated::Reducer))),
        _ if imported
            .callbacks
            .iter()
            .any(|callback| callback.argument == reducer.span()) =>
        {
            Ok(None)
        }
        _ => Err((
            reducer.span().start,
            "forEachFile's reducer must be written inline, as (result, output, path) => ..., or imported from its file (import count from \"./scripts/count.ts\"), so the build can extract it".to_string(),
        )),
    }
}

/// The inline functions `shard` runs in isolates: `method.function` and
/// `filter`, written in its options.
fn shard_functions(call: &oxc::ast::ast::CallExpression<'_>) -> Vec<(Span, Isolated)> {
    use oxc::ast::ast::{ObjectExpression, ObjectPropertyKind, PropertyKey};
    fn function_in(object: &ObjectExpression<'_>, name: &str) -> Option<Span> {
        object.properties.iter().find_map(|property| {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                return None;
            };
            let named = match &property.key {
                PropertyKey::StaticIdentifier(id) => id.name == name,
                PropertyKey::StringLiteral(s) => s.value == name,
                _ => false,
            };
            if !named || property.computed {
                return None;
            }
            match property.value.get_inner_expression() {
                Expression::ArrowFunctionExpression(f) => Some(f.span),
                Expression::FunctionExpression(f) => Some(f.span),
                _ => None,
            }
        })
    }
    let mut found = Vec::new();
    let Some(Expression::ObjectExpression(options)) = call
        .arguments
        .first()
        .and_then(Argument::as_expression)
        .map(Expression::get_inner_expression)
    else {
        return found;
    };
    for property in &options.properties {
        let ObjectPropertyKind::ObjectProperty(property) = property else {
            continue;
        };
        let is_method = !property.computed
            && match &property.key {
                PropertyKey::StaticIdentifier(id) => id.name == "method",
                PropertyKey::StringLiteral(s) => s.value == "method",
                _ => false,
            };
        if let (true, Expression::ObjectExpression(method)) =
            (is_method, property.value.get_inner_expression())
        {
            if let Some(span) = function_in(method, "function") {
                found.push((span, Isolated::ShardFunction));
            }
        }
    }
    if let Some(span) = function_in(options, "filter") {
        found.push((span, Isolated::ShardFilter));
    }
    found
}

/// The workflow file as the Node.js host loads it, or `None` when the build
/// changes nothing it runs: `shard`'s functions become references to the
/// modules the build extracted (the engine runs them in isolates, on this
/// host too), and imported `forEachFile` callbacks carry the ids the build
/// gave them. Lines and TypeScript are kept. Fails with the build's error.
pub fn rewrite_for_node(file: &str, source: &str) -> Result<Option<String>, BuildError> {
    let built = build(file, source)?;
    if built.node_splices.is_empty() {
        return Ok(None);
    }
    let mut splices = built.node_splices;
    splices.sort_by_key(|(span, _)| std::cmp::Reverse((span.start, span.end)));
    let mut rewritten = source.to_string();
    for (span, mut text) in splices {
        // Keep the lines the replaced code had, so later lines stay where
        // they are in stack traces: a cut import or a function written over
        // several lines leaves its line breaks.
        let range = span.start as usize..span.end as usize;
        let lines = source[range.clone()].matches('\n').count();
        let kept = text.matches('\n').count();
        text.push_str(&"\n".repeat(lines.saturating_sub(kept)));
        rewritten.replace_range(range, &text);
    }
    Ok(Some(rewritten))
}

impl Analysis<'_> {
    fn error(&self, offset: u32, message: String) -> BuildError {
        error_at(self.file, self.source, offset, message)
    }

    fn text(&self, span: Span) -> &str {
        &self.source[span.start as usize..span.end as usize]
    }

    fn collect_variables(&mut self, declaration: &VariableDeclaration) {
        for declarator in &declaration.declarations {
            let emit = format!(
                "{} {};",
                declaration.kind.as_str(),
                self.text(declarator.span)
            );
            for binding in declarator.id.get_binding_identifiers() {
                self.decls.insert(
                    binding.symbol_id(),
                    ModuleDecl {
                        span: declarator.span,
                        emit: emit.clone(),
                    },
                );
            }
        }
    }

    fn collect_whole(&mut self, symbol: SymbolId, span: Span) {
        let emit = self.text(span).to_string();
        self.decls.insert(symbol, ModuleDecl { span, emit });
    }

    fn name(&self, symbol: SymbolId) -> &str {
        self.scoping.symbol_name(symbol)
    }

    fn is_reassigned(&self, symbol: SymbolId) -> bool {
        self.scoping
            .get_resolved_references(symbol)
            .any(|reference| reference.is_write())
    }

    fn references_in(&self, span: Span) -> impl Iterator<Item = &IdentRef> {
        self.references
            .iter()
            .filter(move |r| r.value && span.start <= r.span.start && r.span.end <= span.end)
    }

    /// How the module of the callback at `callback` imports the 1.x
    /// transforms `jssgFile` and `jssgWouldChange` run in it (`arguments`,
    /// from the whole file): its imports, with each such namespace imported
    /// again with [`compat_entry`] (and no longer as written when nothing
    /// else uses it), and the splices that give the calls those modules.
    /// `None` when it runs none.
    #[allow(clippy::type_complexity)]
    fn compat_imports(
        &self,
        callback: Span,
        parts: &CallbackParts,
        arguments: &[(Span, SymbolId)],
    ) -> Option<(BTreeSet<(u32, String)>, Vec<(Span, String)>)> {
        let emitted: Vec<Span> = std::iter::once(callback)
            .chain(parts.hoisted.values().map(|(span, _)| *span))
            .collect();
        let within = |at: Span| {
            emitted
                .iter()
                .any(|span| span.start <= at.start && at.end <= span.end)
        };
        let given: Vec<(Span, SymbolId)> = arguments
            .iter()
            .copied()
            .filter(|(at, _)| within(*at))
            .collect();
        if given.is_empty() {
            return None;
        }
        let mut imports = parts.imports.clone();
        let splices = given
            .iter()
            .map(|(at, namespace)| (*at, compat_binding(self.name(*namespace))))
            .collect();
        let namespaces: BTreeSet<SymbolId> =
            given.iter().map(|(_, namespace)| *namespace).collect();
        for namespace in namespaces {
            let import = &self.imports[&namespace];
            imports.insert((
                import.at,
                format!(
                    "import * as {} from {:?};",
                    compat_binding(self.name(namespace)),
                    format!("{}{}", import.source, compat_entry())
                ),
            ));
            let used_otherwise = self.references.iter().any(|r| {
                r.value
                    && r.symbol == Some(namespace)
                    && within(r.span)
                    && !given.iter().any(|(at, _)| *at == r.span)
            });
            if !used_otherwise {
                imports.remove(&(import.at, import.line.clone()));
            }
        }
        Some((imports, splices))
    }

    fn callback_parts(&self, callback: Span, kind: Isolated) -> Result<CallbackParts, BuildError> {
        let root = self.scoping.root_scope_id();
        let mut parts = CallbackParts::default();
        let mut hoist_queue: Vec<SymbolId> = Vec::new();

        for reference in self.references_in(callback) {
            let Some(symbol) = reference.symbol else {
                continue; // a global
            };
            let declared = self.scoping.symbol_span(symbol);
            if callback.start <= declared.start && declared.end <= callback.end {
                continue; // the callback's own binding
            }
            let name = self.name(symbol);
            if reference.write {
                return Err(self.error(
                    reference.span.start,
                    format!(
                        "assigns to '{name}', which is declared outside the {noun}; it runs in its own isolate, so return a value instead",
                        noun = kind.noun()
                    ),
                ));
            }
            if self.scoping.symbol_scope_id(symbol) == root {
                self.module_level(symbol, reference.span, kind, &mut parts, &mut hoist_queue)?;
                continue;
            }
            let flags = self.scoping.symbol_flags(symbol);
            if flags.intersects(SymbolFlags::Function | SymbolFlags::Class)
                || self.function_valued.contains(&symbol)
            {
                return Err(self.error(
                    reference.span.start,
                    format!(
                        "captures '{name}', a function or class declared inside a function; move it to module level so it can be copied into the {noun}",
                        noun = kind.noun()
                    ),
                ));
            }
            if self.is_reassigned(symbol) {
                return Err(self.error(
                    reference.span.start,
                    format!(
                        "captures '{name}', which is reassigned; captured variables must not change after they are declared"
                    ),
                ));
            }
            parts.captures.insert(name.to_string());
        }

        let mut seen: HashSet<SymbolId> = HashSet::new();
        while let Some(symbol) = hoist_queue.pop() {
            if !seen.insert(symbol) {
                continue;
            }
            let decl = &self.decls[&symbol];
            parts
                .hoisted
                .insert(decl.span.start, (decl.span, decl.emit.clone()));
            for reference in self.references_in(decl.span) {
                let Some(inner) = reference.symbol else {
                    continue;
                };
                let declared = self.scoping.symbol_span(inner);
                if decl.span.start <= declared.start && declared.end <= decl.span.end {
                    continue;
                }
                if self.scoping.symbol_scope_id(inner) == root {
                    self.module_level(inner, reference.span, kind, &mut parts, &mut hoist_queue)?;
                }
            }
        }
        Ok(parts)
    }

    fn module_level(
        &self,
        symbol: SymbolId,
        at: Span,
        kind: Isolated,
        parts: &mut CallbackParts,
        hoist_queue: &mut Vec<SymbolId>,
    ) -> Result<(), BuildError> {
        let name = self.name(symbol);
        if let Some(import) = self.imports.get(&symbol) {
            let imported = import.imported.as_deref().unwrap_or_default();
            // Other imports are copied as written: in an isolate,
            // `codemod/deps` gives `registry` and `semver` that run there.
            // `commitChanges` is the exception: it only works inside steps.
            if is_flow_module(&import.source) && imported == "commitChanges" {
                parts.imports.insert((import.at, import.line.clone()));
                return Ok(());
            }
            if is_flow_module(&import.source)
                || is_git_module(&import.source)
                || is_deps_module(&import.source) && imported == "dependencyGraph"
                || is_ast_grep_handler(&import.source, Some(imported))
            {
                return Err(self.error(
                    at.start,
                    format!(
                        "uses '{name}' inside a {noun}; steps cannot start from inside one",
                        noun = kind.noun()
                    ),
                ));
            }
            parts.imports.insert((import.at, import.line.clone()));
            return Ok(());
        }
        if self.decls.contains_key(&symbol) {
            if self.is_reassigned(symbol) {
                return Err(self.error(
                    at.start,
                    format!(
                        "uses '{name}', a module-level binding that is reassigned; only bindings that never change can be copied into a callback"
                    ),
                ));
            }
            hoist_queue.push(symbol);
            return Ok(());
        }
        Err(self.error(
            at.start,
            format!(
                "uses '{name}', which cannot be copied into the {noun}; only const, let, var, function and class declarations can",
                noun = kind.noun()
            ),
        ))
    }
}

/// Check the packages and relative files the workflow body imports
/// ([`Built::body_imports`]): following their imports must only reach
/// modules the body may use. A package that reaches `fs`, `child_process`,
/// the clock and so on can still be used inside steps and callbacks.
///
/// `file` is the workflow's path (imports resolve from its directory) and
/// `source` its TypeScript, for error positions.
pub fn check_imports(file: &Path, source: &str, built: &Built) -> Result<(), BuildError> {
    use codemod_sandbox::sandbox::resolvers::{ModuleResolver, OxcResolver};

    if built.body_imports.is_empty() {
        return Ok(());
    }
    let name = file.display().to_string();
    // The resolver joins a relative importer onto its base directory, which
    // would repeat the workflow's directory: resolve from the absolute path.
    let file = std::path::absolute(file)
        .map_err(|e| error_at(&name, source, 0, format!("cannot resolve imports: {e}")))?;
    let importer = file.to_string_lossy().to_string();
    let base_dir = file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let resolver = OxcResolver::new(base_dir.clone(), None)
        .map_err(|e| error_at(&name, source, 0, format!("cannot resolve imports: {e}")))?;
    let mut walk = ImportWalk {
        resolver: &resolver,
        base_dir: &base_dir,
        visited: HashSet::new(),
    };
    for import in &built.body_imports {
        let at = |message: String| error_at(&name, source, import.offset, message);
        let resolved = resolver
            .resolve(&importer, &import.source)
            .map_err(|e| at(format!("cannot resolve '{}': {e}", import.source)))?;
        let chain = walk.effectful(Path::new(&resolved)).map_err(at)?;
        if let Some(chain) = chain {
            let reached = chain.last().cloned().unwrap_or_default();
            return Err(at(format!(
                "the workflow body uses '{}', which imports '{reached}' ({}); the body runs again on every resume, so use '{}' inside a step or forEachFile callback",
                import.source,
                chain.join(" → "),
                import.source
            )));
        }
    }
    Ok(())
}

/// Whether the workflow at `file`, or a local file it imports (directly or
/// not), may call `ask` of `codemod/ai` (see [`may_ask`]): the run then
/// sends files to a decision model, which the CLI checks it may, and has a
/// key for, before any step runs. Importing only `agent` or the question
/// builders does not count. Packages in `node_modules` are not followed.
///
/// A run this says does not ask has no decision model, so an `ask()` it
/// missed fails instead of sending anything.
pub fn uses_ask(file: &Path) -> bool {
    use codemod_sandbox::sandbox::resolvers::{ModuleResolver, OxcResolver};

    let Ok(file) = std::path::absolute(file) else {
        return false;
    };
    let base_dir = file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let Ok(resolver) = OxcResolver::new(base_dir, None) else {
        return false;
    };
    let mut pending = vec![file];
    let mut visited = HashSet::new();
    while let Some(path) = pending.pop() {
        if !visited.insert(path.clone()) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if may_ask(&path, &text) {
            return true;
        }
        for specifier in module_specifiers(&path, &text) {
            if !(specifier.starts_with("./") || specifier.starts_with("../")) {
                continue;
            }
            if let Ok(resolved) = resolver.resolve(&path.to_string_lossy(), &specifier) {
                let resolved = PathBuf::from(resolved);
                let script = resolved.extension().is_some_and(|e| {
                    matches!(
                        e.to_str(),
                        Some("ts" | "mts" | "cts" | "tsx" | "js" | "mjs" | "cjs" | "jsx")
                    )
                });
                if script
                    && !resolved
                        .components()
                        .any(|c| c.as_os_str() == "node_modules")
                {
                    pending.push(resolved);
                }
            }
        }
    }
    false
}

/// Whether a JavaScript or TypeScript file may call `ask` of `codemod/ai`:
///
/// - it imports `ask` by name (renamed too), or re-exports it;
/// - it imports the module as a namespace and uses it other than to read a
///   named member that is not `ask` (`ai.agent(...)`, `ai.yesNo(...)`):
///   `ai.ask`, `ai["ask"]`, or passing `ai` on count;
/// - it imports the module's default, re-exports all of it
///   (`export * from "codemod/ai"`), or imports it with `import()` or
///   `require`, which this does not follow, so they count too;
/// - it imports `codemod/assess`, which `codemod/ai` replaced (the build
///   rejects it).
///
/// Type-only imports do not count.
pub(crate) fn may_ask(path: &Path, text: &str) -> bool {
    use oxc::ast::ast::{ExportNamedDeclaration, ModuleDeclaration};

    let named_ai = |specifier: &str| is_ai_module(specifier) || is_assess_module(specifier);
    // Cheap check first: most files never name the module.
    if !module_specifiers(path, text).iter().any(|s| named_ai(s)) {
        return false;
    }
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let parsed = Parser::new(&allocator, text, source_type).parse();
    if !parsed.errors.is_empty() {
        // It names the module and cannot be read: assume it asks.
        return true;
    }
    let program = &parsed.program;
    // Built first: it gives the bindings their symbols.
    let semantic = SemanticBuilder::new().build(program).semantic;
    let scoping = semantic.scoping();
    let mut namespaces: Vec<SymbolId> = Vec::new();
    let re_exports_ask = |export: &ExportNamedDeclaration| {
        !export.export_kind.is_type()
            && export.specifiers.iter().any(|specifier| {
                !specifier.export_kind.is_type() && specifier.local.name() == "ask"
            })
    };
    for statement in &program.body {
        match statement.as_module_declaration() {
            Some(ModuleDeclaration::ImportDeclaration(import)) => {
                let source = import.source.value.as_str();
                if import.import_kind.is_type() || !named_ai(source) {
                    continue;
                }
                if is_assess_module(source) {
                    return true;
                }
                for specifier in import.specifiers.iter().flatten() {
                    match specifier {
                        ImportDeclarationSpecifier::ImportSpecifier(s) => {
                            if !s.import_kind.is_type() && s.imported.name() == "ask" {
                                return true;
                            }
                        }
                        ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => return true,
                        ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                            namespaces.push(s.local.symbol_id());
                        }
                    }
                }
            }
            Some(ModuleDeclaration::ExportNamedDeclaration(export))
                if export
                    .source
                    .as_ref()
                    .is_some_and(|source| named_ai(&source.value))
                    && re_exports_ask(export) =>
            {
                return true;
            }
            Some(ModuleDeclaration::ExportAllDeclaration(export))
                if !export.export_kind.is_type() && named_ai(&export.source.value) =>
            {
                return true;
            }
            _ => {}
        }
    }
    // References to a namespace that only read one of its other members.
    let mut harmless = HashSet::new();
    for node in semantic.nodes().iter() {
        match node.kind() {
            AstKind::ImportExpression(import) => {
                if matches!(&import.source, Expression::StringLiteral(s) if named_ai(&s.value)) {
                    return true;
                }
            }
            AstKind::CallExpression(call) => {
                let required = matches!(&call.callee, Expression::Identifier(id) if id.name == "require")
                    && matches!(call.arguments.first(), Some(Argument::StringLiteral(s)) if named_ai(&s.value));
                if required {
                    return true;
                }
            }
            AstKind::StaticMemberExpression(member) => {
                let Expression::Identifier(object) = &member.object else {
                    continue;
                };
                let on_namespace = scoping
                    .get_reference(object.reference_id())
                    .symbol_id()
                    .is_some_and(|symbol| namespaces.contains(&symbol));
                if on_namespace && member.property.name != "ask" {
                    harmless.insert(object.reference_id());
                }
            }
            _ => {}
        }
    }
    namespaces.iter().any(|&symbol| {
        scoping
            .get_resolved_reference_ids(symbol)
            .iter()
            .any(|&id| scoping.get_reference(id).is_value() && !harmless.contains(&id))
    })
}

struct ImportWalk<'a, R> {
    resolver: &'a R,
    base_dir: &'a Path,
    visited: HashSet<PathBuf>,
}

impl<R: codemod_sandbox::sandbox::resolvers::ModuleResolver> ImportWalk<'_, R> {
    /// A file as the error shows it: inside a package as `package/file`,
    /// otherwise relative to the workflow's directory.
    fn shown(&self, path: &Path) -> String {
        let text = path.to_string_lossy().replace('\\', "/");
        if let Some((_, inside)) = text.rsplit_once("/node_modules/") {
            return inside.to_string();
        }
        let base = self
            .base_dir
            .canonicalize()
            .unwrap_or_else(|_| self.base_dir.to_path_buf());
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        canonical
            .strip_prefix(&base)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// `None` when everything `path` imports may run in the body; otherwise
    /// the chain of files that leads to a module that may not.
    fn effectful(&mut self, path: &Path) -> Result<Option<Vec<String>>, String> {
        if !self.visited.insert(path.to_path_buf()) {
            return Ok(None);
        }
        let shown = self.shown(path);
        if path
            .extension()
            .is_some_and(|e| e == "json" || e == "yaml" || e == "yml")
        {
            return Ok(None);
        }
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("cannot read {shown}: {e}"))?;
        if let Some(call) = callback_call(path, &text) {
            return Err(format!(
                "{shown} calls {call} with a callback, but callbacks are only extracted from the workflow file: call it there, and keep the files it imports to plain helpers"
            ));
        }
        if let Some(hint) = moved_import(path, &text) {
            return Err(format!("{shown}: {hint}"));
        }
        for specifier in module_specifiers(path, &text) {
            if codemod_sandbox::sandbox::engine::target_files::is_fs(&specifier) {
                return Err(format!(
                    "{shown} imports '{specifier}': {}",
                    codemod_sandbox::sandbox::engine::target_files::FS_REPLACEMENT
                ));
            }
            match module_class(&specifier) {
                Ok(ModuleClass::StepsOnly) => return Ok(Some(vec![shown, specifier])),
                Ok(ModuleClass::Pure | ModuleClass::Workflow) | Err(_) => continue,
                Ok(ModuleClass::Package) => {
                    let base = path.to_string_lossy();
                    let resolved = self
                        .resolver
                        .resolve(&base, &specifier)
                        .map_err(|e| format!("{shown}: cannot resolve '{specifier}': {e}"))?;
                    if let Some(mut chain) = self.effectful(Path::new(&resolved))? {
                        chain.insert(0, shown);
                        return Ok(Some(chain));
                    }
                }
            }
        }
        Ok(None)
    }
}

/// The migration hint for a helper's import (or re-export) of a name that
/// moved out of `codemod/workflow` or was removed, of `codemod/assess`, or
/// of `assess` from `codemod/ai`.
fn moved_import(path: &Path, text: &str) -> Option<String> {
    use oxc::ast::ast::ModuleDeclaration;

    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::mjs());
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let hint = |module: &str, name: &str| {
        if is_ai_module(module) && name == "assess" {
            return Some(ASSESS_RENAMED.to_string());
        }
        if codemod_module(module) == Some("workflow") {
            return workflow_import_hint(name);
        }
        if codemod_module(module) == Some("ast-grep") && name != "jssgTransform" {
            // A helper may import `jssgTransform`: a 1.x transform `jssgFile` runs.
            return ast_grep_import_hint(name);
        }
        if codemod_module(module) == Some("ast-edit") {
            return ast_edit_import_hint(name);
        }
        None
    };
    for statement in &parsed.program.body {
        match statement.as_module_declaration() {
            Some(ModuleDeclaration::ImportDeclaration(import))
                if is_assess_module(&import.source.value) =>
            {
                return Some(ASSESS_MOVED.to_string());
            }
            Some(ModuleDeclaration::ExportNamedDeclaration(export))
                if export
                    .source
                    .as_ref()
                    .is_some_and(|source| is_assess_module(&source.value)) =>
            {
                return Some(ASSESS_MOVED.to_string());
            }
            Some(ModuleDeclaration::ImportDeclaration(import)) if !import.import_kind.is_type() => {
                for specifier in import.specifiers.iter().flatten() {
                    if let ImportDeclarationSpecifier::ImportSpecifier(s) = specifier {
                        if !s.import_kind.is_type() {
                            if let Some(hint) = hint(&import.source.value, &s.imported.name()) {
                                return Some(hint);
                            }
                        }
                    }
                }
            }
            Some(ModuleDeclaration::ExportNamedDeclaration(export))
                if !export.export_kind.is_type() =>
            {
                let Some(source) = &export.source else {
                    continue;
                };
                for specifier in &export.specifiers {
                    if !specifier.export_kind.is_type() {
                        if let Some(hint) = hint(&source.value, &specifier.local.name()) {
                            return Some(hint);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    None
}

/// A call in a file the workflow imports that needs the build to extract a
/// callback: `forEachFile(...)`, or `step(...)` given a function. The build
/// only extracts callbacks from the workflow file, so such a call would fail
/// when the step starts.
fn callback_call(path: &Path, text: &str) -> Option<&'static str> {
    use oxc::ast::ast::ModuleDeclaration;

    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::mjs());
    let parsed = Parser::new(&allocator, text, source_type).parse();
    // Local names of `step` and `forEachFile`, and of the module as a whole.
    let (mut steps, mut for_each, mut namespaces) = (Vec::new(), Vec::new(), Vec::new());
    for statement in &parsed.program.body {
        let Some(ModuleDeclaration::ImportDeclaration(import)) = statement.as_module_declaration()
        else {
            continue;
        };
        if import.import_kind.is_type() || !is_flow_module(&import.source.value) {
            continue;
        }
        for specifier in import.specifiers.iter().flatten() {
            match specifier {
                ImportDeclarationSpecifier::ImportSpecifier(s) => {
                    match s.imported.name().as_str() {
                        "step" => steps.push(s.local.name.to_string()),
                        "forEachFile" => for_each.push(s.local.name.to_string()),
                        _ => {}
                    }
                }
                ImportDeclarationSpecifier::ImportNamespaceSpecifier(s) => {
                    namespaces.push(s.local.name.to_string())
                }
                ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {}
            }
        }
    }
    if steps.is_empty() && for_each.is_empty() && namespaces.is_empty() {
        return None;
    }
    let semantic = SemanticBuilder::new().build(&parsed.program).semantic;
    for node in semantic.nodes().iter() {
        let AstKind::CallExpression(call) = node.kind() else {
            continue;
        };
        let called = match &call.callee {
            Expression::Identifier(id) if for_each.iter().any(|name| name == id.name.as_str()) => {
                "forEachFile"
            }
            Expression::Identifier(id) if steps.iter().any(|name| name == id.name.as_str()) => {
                "step"
            }
            Expression::StaticMemberExpression(member) => {
                let on_namespace = matches!(
                    &member.object,
                    Expression::Identifier(id) if namespaces.iter().any(|name| name == id.name.as_str())
                );
                match (on_namespace, member.property.name.as_str()) {
                    (true, "forEachFile") => "forEachFile",
                    (true, "step") => "step",
                    _ => continue,
                }
            }
            _ => continue,
        };
        let given_function = call.arguments.iter().any(|argument| {
            matches!(
                argument
                    .as_expression()
                    .map(Expression::get_inner_expression),
                Some(Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_))
            )
        });
        // A transform (`forEachFile(jssg(...))`) has no callback to extract.
        let callback = if call.arguments.len() > 2 {
            call.arguments.get(1)
        } else {
            call.arguments.last()
        };
        let given_call = matches!(callback, Some(Argument::CallExpression(_)));
        if (called == "forEachFile" && !given_call) || given_function {
            return Some(if called == "step" {
                "step()"
            } else {
                "forEachFile()"
            });
        }
    }
    None
}

/// Every module a JavaScript or TypeScript file imports, re-exports,
/// imports dynamically (with a string) or `require`s.
/// The analyses a callback reaches only through the relative files it
/// imports (`files`, or read here from the module's relative imports), as
/// an import line for the module. The step's scope and the TypeScript
/// checker follow the analyses a callback's module imports, so a helper
/// file that imports `types` turns types on for the step that calls it.
/// Added after the callback's id is taken: the id already covers what the
/// author wrote.
fn helper_analyses(base: &Path, module: &str, files: Option<&str>) -> String {
    let text = match files {
        Some(files) => files.to_string(),
        None => module_specifiers(Path::new("callback.ts"), module)
            .into_iter()
            .filter(|specifier| specifier.starts_with("./") || specifier.starts_with("../"))
            // A transform `jssgFile` runs is imported with the compat mark.
            .map(|specifier| match specifier.split_once(compat_entry()) {
                Some((path, _)) => path.to_string(),
                None => specifier,
            })
            .filter_map(|specifier| crate::imported::imported_text(base, &specifier).ok())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    let own = crate::tasks::isolate::imported_analyses(module);
    let names: Vec<String> = crate::tasks::isolate::imported_analyses(&text)
        .into_iter()
        .filter(|analysis| !own.contains(analysis))
        .map(|analysis| format!("{analysis} as __helper_{analysis}"))
        .collect();
    if names.is_empty() {
        String::new()
    } else {
        format!(
            "import {{ {} }} from \"codemod/semantic\";\n",
            names.join(", ")
        )
    }
}

pub(crate) fn module_specifiers(path: &Path, text: &str) -> Vec<String> {
    use oxc::ast::ast::ModuleDeclaration;

    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::mjs());
    let parsed = Parser::new(&allocator, text, source_type).parse();
    let mut specifiers = Vec::new();
    for statement in &parsed.program.body {
        let Some(declaration) = statement.as_module_declaration() else {
            continue;
        };
        match declaration {
            ModuleDeclaration::ImportDeclaration(import) if !import.import_kind.is_type() => {
                specifiers.push(import.source.value.to_string())
            }
            ModuleDeclaration::ExportNamedDeclaration(export) if !export.export_kind.is_type() => {
                if let Some(source) = &export.source {
                    specifiers.push(source.value.to_string());
                }
            }
            ModuleDeclaration::ExportAllDeclaration(export) if !export.export_kind.is_type() => {
                specifiers.push(export.source.value.to_string())
            }
            _ => {}
        }
    }
    let semantic = SemanticBuilder::new().build(&parsed.program).semantic;
    for node in semantic.nodes().iter() {
        match node.kind() {
            AstKind::ImportExpression(import) => {
                if let Expression::StringLiteral(literal) = &import.source {
                    specifiers.push(literal.value.to_string());
                }
            }
            AstKind::CallExpression(call) => {
                let is_require =
                    matches!(&call.callee, Expression::Identifier(id) if id.name == "require");
                if let (true, Some(Argument::StringLiteral(literal))) =
                    (is_require, call.arguments.first())
                {
                    specifiers.push(literal.value.to_string());
                }
            }
            _ => {}
        }
    }
    specifiers
}

/// Strip TypeScript syntax, keeping comments or not.
pub(crate) fn strip_types(file: &str, source: &str, comments: bool) -> Result<String, String> {
    strip_types_mapped(file, source, comments).map(|(code, _)| code)
}

/// [`strip_types`], with the line of `source` each output line came from
/// (0-based; `None` for a line with nothing from `source`).
fn strip_types_mapped(
    file: &str,
    source: &str,
    comments: bool,
) -> Result<(String, Vec<Option<u32>>), String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if let Some(error) = parsed.errors.first() {
        return Err(format!("generated module does not parse: {error}"));
    }
    let mut program = parsed.program;
    let scoping = SemanticBuilder::new()
        .build(&program)
        .semantic
        .into_scoping();
    let options = TransformOptions::default();
    let transformed = Transformer::new(&allocator, Path::new(file), &options)
        .build_with_scoping(scoping, &mut program);
    if let Some(error) = transformed.errors.first() {
        return Err(format!("could not strip types: {error}"));
    }
    let options = CodegenOptions {
        comments: if comments {
            CommentOptions::default()
        } else {
            CommentOptions::disabled()
        },
        source_map_path: Some(PathBuf::from(file)),
        ..CodegenOptions::default()
    };
    let generated = Codegen::new().with_options(options).build(&program);
    let mut lines = vec![None; generated.code.lines().count() + 1];
    for token in generated.map.iter().flat_map(|map| map.get_tokens()) {
        if let Some(line) = lines.get_mut(token.get_dst_line() as usize) {
            line.get_or_insert(token.get_src_line());
        }
    }
    Ok((generated.code, lines))
}

/// Registers which workflow line each line of a callback module came from,
/// as `__codemodLines[id] = [file, lines]` (0-based, -1 for none):
/// `codemod/ast-edit` names the workflow line in its errors with it.
fn workflow_lines(
    file: &str,
    source: &str,
    span: Span,
    callback_at: usize,
    module_lines: &[Option<u32>],
    id: &str,
) -> String {
    let start = source[..span.start as usize].matches('\n').count();
    let length = source[span.start as usize..span.end as usize]
        .matches('\n')
        .count();
    let lines: Vec<i64> = module_lines
        .iter()
        .map(|line| match line.map(|line| line as usize) {
            Some(line) if line >= callback_at && line - callback_at <= length => {
                (start + line - callback_at) as i64
            }
            _ => -1,
        })
        .collect();
    format!(
        "\n(globalThis.__codemodLines ??= {{}})[{}] = [{}, {}];\n",
        serde_json::to_string(id).unwrap_or_default(),
        serde_json::to_string(file).unwrap_or_default(),
        serde_json::to_string(&lines).unwrap_or_default(),
    )
}

fn content_id(source: &str) -> String {
    let digest = Sha256::digest(source.as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("cb_{hex}")
}

pub(crate) fn error_at(file: &str, source: &str, offset: u32, message: String) -> BuildError {
    let before = &source[..(offset as usize).min(source.len())];
    let line = before.matches('\n').count() + 1;
    let column = before.len() - before.rfind('\n').map(|i| i + 1).unwrap_or(0) + 1;
    BuildError {
        file: file.to_string(),
        line,
        column,
        message,
    }
}

/// What a workflow module does, read without running it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inspection {
    /// Task functions the module calls (those of `codemod/workflow` and
    /// `codemod/git`, `astGrep` of `codemod/ast-grep`, `agent` of `codemod/ai`, and
    /// `installSkill` in a translated workflow.yaml), by imported name, in
    /// source order (`step`, `forEachFile`, `astGrep`, `agent`, ...).
    pub calls: Vec<String>,
    /// `installSkill({ package, path })` calls whose options are literals
    /// (in the translation of a workflow.yaml's `install-skill` steps).
    pub install_skills: Vec<InstalledSkill>,
    /// Files the workflow imports for the build, relative to it, in source
    /// order: imported callbacks (`forEachFile`'s, `shard`'s) and YAML.
    pub files: Vec<String>,
    /// Imports to keep when the workflow is bundled, as written: imported
    /// callbacks (`./scripts/migrate.ts`), which the modules the build
    /// extracts import, and YAML files (`./rules.yaml`), which are data.
    pub external_imports: Vec<String>,
    /// The `step(...)` calls in the source, in source order. A step in a
    /// loop is listed once; one built at run time may be missing.
    pub steps: Vec<StaticStep>,
    /// The [`Self::calls`] sure to run: written in a `step(...)`, not under a
    /// branch, loop or handler or after an early return, in the default
    /// export or a function it is sure to call. Others may run too.
    pub unconditional_calls: Vec<String>,
}

/// A `step(...)` call as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StaticStep {
    /// Its label, when it is a string literal.
    pub label: Option<String>,
    /// Its task: the `codemod/workflow` function called for it
    /// (`forEachFile`, `approval`, ...), `function` for an inline function,
    /// `None` when it is not written in place.
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstalledSkill {
    pub package: String,
    pub path: Option<String>,
}

impl Inspection {
    pub fn calls(&self, name: &str) -> bool {
        self.calls.iter().any(|call| call == name)
    }
}

/// Tells which tasks a workflow is sure to run. Making a task
/// (`const install = shell(...)`) or a function that runs one does not run
/// it: only what is reached from the default export, on no condition, counts.
struct AlwaysRuns<'s, 'a> {
    semantic: &'s oxc::semantic::Semantic<'a>,
    is_step: &'s dyn Fn(&Expression) -> bool,
    /// Functions sure to be called. Those around them, up to the module.
    functions: std::collections::HashSet<oxc::semantic::NodeId>,
}

/// Where a node is, up to the function around it.
struct Place {
    /// `None` at the top of the module.
    function: Option<oxc::semantic::NodeId>,
    conditional: bool,
    in_step: bool,
}

impl<'s, 'a> AlwaysRuns<'s, 'a> {
    fn new(
        semantic: &'s oxc::semantic::Semantic<'a>,
        is_step: &'s dyn Fn(&Expression) -> bool,
    ) -> Self {
        use oxc::ast::ast::{BindingPatternKind, ExportDefaultDeclarationKind};

        let nodes = semantic.nodes();
        let symbol_of = |expression: &Expression| match expression {
            Expression::Identifier(id) => semantic
                .scoping()
                .get_reference(id.reference_id())
                .symbol_id(),
            _ => None,
        };
        let mut always = Self {
            semantic,
            is_step,
            functions: Default::default(),
        };
        // Functions by the name they are called by.
        let mut named: HashMap<SymbolId, oxc::semantic::NodeId> = HashMap::new();
        let mut entry = None;
        for node in nodes.iter() {
            let parent = nodes.parent_kind(node.id());
            match node.kind() {
                AstKind::Function(function) => {
                    if let Some(id) = &function.id {
                        named.insert(id.symbol_id(), node.id());
                    }
                }
                AstKind::ArrowFunctionExpression(_) => {}
                AstKind::ExportDefaultDeclaration(export) => {
                    if let ExportDefaultDeclarationKind::Identifier(id) = &export.declaration {
                        entry = semantic
                            .scoping()
                            .get_reference(id.reference_id())
                            .symbol_id();
                    }
                    continue;
                }
                _ => continue,
            }
            match parent {
                AstKind::ExportDefaultDeclaration(_) => {
                    always.functions.insert(node.id());
                }
                AstKind::VariableDeclarator(declarator) => {
                    if let BindingPatternKind::BindingIdentifier(id) = &declarator.id.kind {
                        named.insert(id.symbol_id(), node.id());
                    }
                }
                _ => {}
            }
        }
        if let Some(function) = entry.and_then(|symbol| named.get(&symbol)) {
            always.functions.insert(*function);
        }

        // Who calls which function, on no condition.
        let mut calls = Vec::new();
        for node in nodes.iter() {
            let called = match node.kind() {
                AstKind::CallExpression(call) => {
                    symbol_of(&call.callee).and_then(|symbol| named.get(&symbol).copied())
                }
                // `after([...], () => node())`: how a translated
                // workflow.yaml runs a node once those it needs are done.
                AstKind::ArrowFunctionExpression(_) => match nodes.parent_kind(node.id()) {
                    AstKind::CallExpression(call)
                        if matches!(&call.callee, Expression::Identifier(id) if id.name == "after")
                            && symbol_of(&call.callee)
                                .is_some_and(|symbol| named.contains_key(&symbol)) =>
                    {
                        Some(node.id())
                    }
                    _ => None,
                },
                _ => None,
            };
            let Some(called) = called else { continue };
            let place = always.place(node.id());
            if !place.conditional {
                calls.push((place.function, called));
            }
        }
        loop {
            let before = always.functions.len();
            for (caller, called) in &calls {
                if caller.is_none_or(|caller| always.functions.contains(&caller)) {
                    always.functions.insert(*called);
                }
            }
            if always.functions.len() == before {
                return always;
            }
        }
    }

    /// Whether the task made at `node` is sure to run.
    fn runs(&self, node: oxc::semantic::NodeId) -> bool {
        let place = self.place(node);
        place.in_step
            && !place.conditional
            && place
                .function
                .is_none_or(|function| self.functions.contains(&function))
    }

    fn place(&self, node: oxc::semantic::NodeId) -> Place {
        let nodes = self.semantic.nodes();
        let mut place = Place {
            function: None,
            conditional: false,
            in_step: false,
        };
        for ancestor in nodes.ancestors(node) {
            match ancestor.kind() {
                AstKind::Function(_) | AstKind::ArrowFunctionExpression(_) => {
                    place.function = Some(ancestor.id());
                    break;
                }
                AstKind::CallExpression(call) if (self.is_step)(&call.callee) => {
                    place.in_step = true;
                }
                kind => place.conditional |= may_not_run(&kind),
            }
        }
        place.conditional = place.conditional || self.after_early_exit(node, place.function);
        place
    }

    /// Whether the function may have returned or thrown before `node`.
    fn after_early_exit(
        &self,
        node: oxc::semantic::NodeId,
        function: Option<oxc::semantic::NodeId>,
    ) -> bool {
        let nodes = self.semantic.nodes();
        let start = nodes.get_node(node).kind().span().start;
        nodes.iter().any(|exit| {
            matches!(
                exit.kind(),
                AstKind::ReturnStatement(_) | AstKind::ThrowStatement(_)
            ) && exit.kind().span().end <= start
                && nodes
                    .ancestors(exit.id())
                    .find(|ancestor| {
                        matches!(
                            ancestor.kind(),
                            AstKind::Function(_) | AstKind::ArrowFunctionExpression(_)
                        )
                    })
                    .map(|ancestor| ancestor.id())
                    == function
        })
    }
}

/// Under one of these, code may not run: a branch, a loop that may not
/// iterate, a handler.
fn may_not_run(kind: &AstKind) -> bool {
    matches!(
        kind,
        AstKind::IfStatement(_)
            | AstKind::ConditionalExpression(_)
            | AstKind::LogicalExpression(_)
            | AstKind::SwitchCase(_)
            | AstKind::CatchClause(_)
            | AstKind::ForStatement(_)
            | AstKind::ForInStatement(_)
            | AstKind::ForOfStatement(_)
            | AstKind::WhileStatement(_)
    )
}

/// Read a workflow module's task calls without running it.
pub fn inspect(file: &str, source: &str) -> Result<Inspection, BuildError> {
    use oxc::ast::ast::{ObjectPropertyKind, PropertyKey};

    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, SourceType::ts()).parse();
    if let Some(error) = parsed.errors.first() {
        return Err(error_at(file, source, 0, error.to_string()));
    }
    let program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program).semantic;
    let scoping = semantic.scoping();

    let mut imported: HashMap<SymbolId, String> = HashMap::new();
    for statement in &program.body {
        if let Statement::ImportDeclaration(import) = statement {
            let source = &import.source.value;
            let yaml_steps = source == crate::run::YAML_STEPS_MODULE;
            if !is_flow_module(source)
                && !is_ast_grep_module(source)
                && !is_ai_module(source)
                && !is_git_module(source)
                && !yaml_steps
            {
                continue;
            }
            for specifier in import.specifiers.iter().flatten() {
                if let ImportDeclarationSpecifier::ImportSpecifier(s) = specifier {
                    let name = s.imported.name().to_string();
                    // Of `codemod/ast-grep`, only `astGrep` describes a task,
                    // of `codemod/ai`, only `agent`, and of `codemod/git`,
                    // its tasks. `installSkill` comes from the translation of
                    // a workflow.yaml.
                    if is_flow_module(source)
                        || yaml_steps
                        || is_ast_grep_handler(source, Some(&name))
                        || (is_ai_module(source) && name == "agent")
                        || (is_git_module(source) && MOVED_TO_GIT.contains(&name.as_str()))
                    {
                        imported.insert(s.local.symbol_id(), name);
                    }
                }
            }
        }
    }

    let string_of = |expression: &Expression| match expression {
        Expression::StringLiteral(literal) => Some(literal.value.to_string()),
        Expression::TemplateLiteral(template) if template.expressions.is_empty() => template
            .quasis
            .first()
            .and_then(|q| q.value.cooked.as_ref().map(|c| c.to_string())),
        _ => None,
    };

    let found = crate::imported::analyze(file, source, &program, &semantic)?;
    let mut inspection = Inspection {
        files: found.files,
        external_imports: found.externals,
        ..Inspection::default()
    };
    let imported_name = |callee: &Expression| match callee {
        Expression::Identifier(callee) => scoping
            .get_reference(callee.reference_id())
            .symbol_id()
            .and_then(|symbol| imported.get(&symbol)),
        _ => None,
    };
    let is_step = |callee: &Expression| imported_name(callee).is_some_and(|name| name == "step");
    let always = AlwaysRuns::new(&semantic, &is_step);
    for node in semantic.nodes().iter() {
        let call = match node.kind() {
            AstKind::CallExpression(call) => call,
            // shell`command`: a task without parentheses.
            AstKind::TaggedTemplateExpression(tagged) => {
                if let Some(name) = imported_name(&tagged.tag) {
                    inspection.calls.push(name.clone());
                    if always.runs(node.id()) {
                        inspection.unconditional_calls.push(name.clone());
                    }
                }
                continue;
            }
            _ => continue,
        };
        let Some(name) = imported_name(&call.callee) else {
            continue;
        };
        inspection.calls.push(name.clone());
        if always.runs(node.id()) {
            inspection.unconditional_calls.push(name.clone());
        }
        if name == "step" {
            let mut arguments = call.arguments.iter().filter_map(|a| a.as_expression());
            let first = arguments.next();
            let (label, task) = match first.and_then(string_of) {
                Some(label) => (Some(label), arguments.next()),
                None => (None, first),
            };
            let kind = match task {
                Some(Expression::CallExpression(task)) => match &task.callee {
                    Expression::Identifier(callee) => scoping
                        .get_reference(callee.reference_id())
                        .symbol_id()
                        .and_then(|symbol| imported.get(&symbol))
                        .cloned(),
                    _ => None,
                },
                Some(
                    Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_),
                ) => Some("function".to_string()),
                _ => None,
            };
            inspection.steps.push(StaticStep { label, kind });
            continue;
        }
        if name != "installSkill" {
            continue;
        }
        let Some(Expression::ObjectExpression(object)) =
            call.arguments.first().and_then(|a| a.as_expression())
        else {
            continue;
        };
        let mut package = None;
        let mut path = None;
        for property in &object.properties {
            let ObjectPropertyKind::ObjectProperty(property) = property else {
                continue;
            };
            let key = match &property.key {
                PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                PropertyKey::StringLiteral(s) => s.value.to_string(),
                _ => continue,
            };
            match key.as_str() {
                "package" => package = string_of(&property.value),
                "path" => path = string_of(&property.value),
                _ => {}
            }
        }
        if let Some(package) = package {
            inspection
                .install_skills
                .push(InstalledSkill { package, path });
        }
    }
    Ok(inspection)
}
