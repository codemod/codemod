//! A long-lived JSSG runtime for hosts that call into JavaScript many times,
//! such as a workflow's `forEachFile` step running its callback per file.
//!
//! [`execute_codemod_with_quickjs`](super::execute_codemod_with_quickjs)
//! builds a fresh runtime for every file. A [`Worker`] builds one async
//! QuickJS context with the same modules (`codemod:ast-grep`,
//! `codemod:workflow`, `codemod:runtime`, `codemod:llm` when fetch is
//! granted, and the LLRT modules the capabilities allow), plus
//! in-memory modules and relative or package imports, and keeps it for as
//! many calls as the host makes.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use codemod_llrt_capabilities::module_builder::LlrtModuleBuilder;
use codemod_llrt_capabilities::types::LlrtSupportedModules;
use rquickjs::loader::{BuiltinLoader, BuiltinResolver};
use rquickjs::{async_with, AsyncContext, AsyncRuntime};

use super::execution_engine::{
    install_console_bridge, CallbackIsolate, DryRunExecutionFlag, ExecutionModeFlag, FileChange,
    JssgExecutionContext, JssgFileChanges, TargetDirectory,
};
use super::heap::{BudgetedAllocator, HeapBudget};
use super::pending_files::PendingFiles;
use super::quickjs_adapters::{
    CompatGraphLoader, CompatGraphResolver, QuickJSLoader, QuickJSResolver,
};
use super::target_files::{CompatFsHost, TargetFiles, WorkflowFsResolver};
use crate::ast_grep::{
    sg_node::FlowHopCache, DefaultParseLanguage, ParseSemanticProvider, SyntaxErrorFiles,
};
use crate::llm::{LlmRequestHandler, LlmRuntimeContext};
use crate::sandbox::errors::{ExecutionError, RuntimeError};
use crate::sandbox::resolvers::ModuleResolver;
use crate::sandbox::runtime_module::{RuntimeEventCallback, RuntimeFailure, RuntimeHooksContext};

/// Keeps the ids of the timers the code has running, so
/// [`Worker::shutdown`] can clear them: llrt holds their callbacks in a
/// table outside the runtime, which freeing the runtime does not empty.
const TRACK_TIMERS: &str = r#"(() => {
  const g = globalThis;
  if (typeof g.setTimeout !== "function") return;
  const live = new Set();
  const { setTimeout, setInterval, setImmediate, clearTimeout, clearInterval } = g;
  const once = (start) => function (callback, ...rest) {
    if (typeof callback !== "function") return start(callback, ...rest);
    let id;
    id = start(function (...args) {
      live.delete(id);
      return callback.apply(this, args);
    }, ...rest);
    live.add(id);
    return id;
  };
  g.setTimeout = once(setTimeout);
  g.setImmediate = once(setImmediate);
  g.setInterval = function (callback, ...rest) {
    const id = setInterval(callback, ...rest);
    live.add(id);
    return id;
  };
  g.clearTimeout = (id) => { live.delete(id); return clearTimeout(id); };
  g.clearInterval = (id) => { live.delete(id); return clearInterval(id); };
  Object.defineProperty(g, Symbol.for("codemod.clearTimers"), {
    value: () => {
      for (const id of live) clearTimeout(id);
      live.clear();
    },
  });
})();"#;

/// How to build a [`Worker`].
pub struct WorkerOptions<R> {
    /// `fs`, `fetch` and `child_process` are only available when granted.
    /// `fs` is not installed in a dry run.
    pub capabilities: HashSet<LlrtSupportedModules>,
    /// Resolves relative and package imports. Imports from in-memory modules
    /// resolve against the resolver's base directory.
    pub resolver: Arc<R>,
    /// In-memory modules, by name, as JavaScript source.
    pub modules: Vec<(String, String)>,
    /// The in-memory modules codemod modules resolve to, by codemod module
    /// name (`workflow` for `codemod/workflow`); importing a codemod module
    /// that is not here, and not offered to every transform, is an error.
    pub codemod_modules: Vec<(&'static str, String)>,
    /// Handles `codemod:llm` requests; the module exists only when fetch is granted.
    pub llm_request_handler: Option<LlmRequestHandler>,
    /// Receives `codemod:runtime` events and `console` output.
    pub runtime_event_callback: Option<RuntimeEventCallback>,
    /// Interrupts running JavaScript when set.
    pub cancel: Arc<AtomicBool>,
    pub dry_run: bool,
    pub target_directory: PathBuf,
    /// The language `parse(text)` uses when the call names none.
    pub default_language: Option<String>,
    /// Semantic analysis for roots `parse(file)` makes, so `definition()`
    /// and `references()` find something; none without it.
    pub semantic_provider: Option<Arc<dyn language_core::SemanticProvider>>,
    /// The step's unwritten files, when several workers share them;
    /// `jssgTransform` reads and changes files through it. Each worker has
    /// its own without it.
    pub pending_files: Option<PendingFiles>,
    /// A 1.x package's imports of `fs` use the target file API.
    pub legacy_fs: bool,
    /// How the host's own modules import codemod 1.x transforms into their
    /// own module graph, where `codemod/ast-grep` has `jssgTransform`: what
    /// such a specifier ends with, [`COMPAT_GRAPH_MARK`] and a secret only
    /// the host knows (see [`CompatGraphResolver`]). `None`: no graph.
    ///
    /// [`COMPAT_GRAPH_MARK`]: super::quickjs_adapters::COMPAT_GRAPH_MARK
    pub compat_entry: Option<String>,
    /// Run callbacks in 2.1 compatibility mode (see
    /// [`crate::ast_grep::compat`]).
    pub compat: Option<crate::ast_grep::compat::ApiCompat>,
    /// The memory budget the JavaScript heap allocates from, shared with
    /// the step's other workers; unbounded without one (see [`HeapBudget`]).
    pub heap_budget: Option<Arc<HeapBudget>>,
}

/// A JSSG runtime kept alive across calls. Run code in it with
/// `async_with!(worker.context => |ctx| { ... })`.
pub struct Worker {
    /// Keeps the runtime alive for as long as the context is used.
    pub runtime: AsyncRuntime,
    pub context: AsyncContext,
    hooks: RuntimeHooksContext,
    file_changes: JssgFileChanges,
    syntax_errors: SyntaxErrorFiles,
}

fn init_error(message: String) -> ExecutionError {
    ExecutionError::Runtime {
        source: RuntimeError::InitializationFailed { message },
    }
}

/// See [`Worker::take_side_effects`].
pub struct SideEffects {
    /// A failure reported with `codemod/runtime`'s `failFile` or `failStep`.
    pub failure: Option<RuntimeFailure>,
    /// Files changed with `jssgTransform`.
    pub other_files: Vec<FileChange>,
    /// What `commitChanges()` from `codemod/workflow` kept.
    pub committed: Vec<crate::ast_grep::commit::Committed>,
}

impl Worker {
    pub async fn new<R: ModuleResolver + 'static>(
        options: WorkerOptions<R>,
    ) -> Result<Self, ExecutionError> {
        Self::new_inner(options, false).await
    }

    async fn new_inner<R: ModuleResolver + 'static>(
        options: WorkerOptions<R>,
        enable_test_timers: bool,
    ) -> Result<Self, ExecutionError> {
        let runtime = match &options.heap_budget {
            Some(budget) => AsyncRuntime::new_with_alloc(BudgetedAllocator(Arc::clone(budget))),
            None => AsyncRuntime::new(),
        }
        .map_err(|e| init_error(format!("Failed to create AsyncRuntime: {e}")))?;
        let interrupt = Arc::clone(&options.cancel);
        runtime
            .set_interrupt_handler(Some(Box::new(move || interrupt.load(Ordering::SeqCst))))
            .await;

        let fetch = options.capabilities.contains(&LlrtSupportedModules::Fetch);
        // Workers run workflow callbacks. Withhold the native bindings instead of
        // trying to revoke them after the loader has exposed their exports.
        let mut excluded = vec![LlrtSupportedModules::Process];
        if !enable_test_timers {
            excluded.push(LlrtSupportedModules::Timers);
        }
        let mut module_builder = LlrtModuleBuilder::build_with_exclusions(&excluded);
        for capability in &options.capabilities {
            match capability {
                LlrtSupportedModules::Fetch => {
                    module_builder.enable_fetch();
                }
                LlrtSupportedModules::ChildProcess if !options.dry_run => {
                    module_builder.enable_child_process();
                }
                _ => {}
            }
        }

        let (mut resolver, loader, globals) = module_builder.builder.build();
        let (codemod_resolver, mut loader) = crate::with_codemod_modules!(loader, llm: fetch);
        if options.legacy_fs {
            resolver = resolver.add_name("codemod-internal:fs-compat-host");
            loader = loader.with_module("codemod-internal:fs-compat-host", CompatFsHost);
        }
        let codemod_resolver = codemod_resolver.providing(options.codemod_modules.clone());

        let mut memory_resolver = BuiltinResolver::default();
        let mut memory_loader = BuiltinLoader::default();
        for (name, source) in &options.modules {
            memory_resolver = memory_resolver.with_module(name.as_str());
            memory_loader = memory_loader.with_module(name.as_str(), source.as_str());
        }
        if options.legacy_fs {
            for (name, source) in [
                (
                    "codemod-internal:fs-compat",
                    include_str!("scripts/fs_compat.js"),
                ),
                (
                    "codemod-internal:fs-promises",
                    include_str!("scripts/fs_promises.js"),
                ),
            ] {
                memory_resolver = memory_resolver.with_module(name);
                memory_loader = memory_loader.with_module(name, source);
            }
        }

        runtime
            .set_loader(
                CompatGraphResolver::new(
                    (
                        WorkflowFsResolver(options.legacy_fs),
                        codemod_resolver,
                        resolver,
                        memory_resolver,
                        QuickJSResolver::new(options.resolver),
                    ),
                    options.compat_entry.clone(),
                ),
                CompatGraphLoader::new((loader, memory_loader, QuickJSLoader)),
            )
            .await;

        let context = AsyncContext::full(&runtime)
            .await
            .map_err(|e| init_error(format!("Failed to create AsyncContext: {e}")))?;

        let hooks = RuntimeHooksContext::new(
            options.runtime_event_callback.clone(),
            Some(Arc::clone(&options.cancel)),
        );
        // `jssgTransform` calls in one step build on each other's results.
        let file_changes = JssgFileChanges {
            pending: Some(options.pending_files.clone().unwrap_or_default()),
            commits: Some(Default::default()),
            ..JssgFileChanges::default()
        };
        // Not `\\?\C:\...` on Windows: code builds paths from this one by
        // appending `/` and relative paths, which such paths do not take.
        let target = dunce::canonicalize(&options.target_directory)
            .unwrap_or_else(|_| options.target_directory.clone());
        let llm = LlmRuntimeContext::new(fetch.then_some(options.llm_request_handler).flatten());

        let hooks_for_ctx = hooks.clone();
        let file_changes_for_ctx = file_changes.clone();
        let syntax_errors = SyntaxErrorFiles::default();
        let syntax_errors_for_ctx = syntax_errors.clone();
        let files = TargetFiles::new(
            options.target_directory,
            file_changes.pending.clone().unwrap_or_default(),
        );
        let installed: Result<(), String> = async_with!(context => |ctx| {
            let store = || -> rquickjs::Result<()> {
                let fail = |e: String| rquickjs::Error::new_from_js_message("userdata", "worker", e);
                ctx.store_userdata(ExecutionModeFlag { test_mode: false })
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(DryRunExecutionFlag(options.dry_run))
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(CallbackIsolate)
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(file_changes_for_ctx.clone())
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(JssgExecutionContext {
                    params: Default::default(),
                    matrix_values: None,
                })
                .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(TargetDirectory(target.clone()))
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(files)
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(llm.clone())
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(hooks_for_ctx.clone())
                    .map_err(|e| fail(format!("{e:?}")))?;
                ctx.store_userdata(syntax_errors_for_ctx.clone())
                    .map_err(|e| fail(format!("{e:?}")))?;
                if let Some(language) = &options.default_language {
                    ctx.store_userdata(DefaultParseLanguage(language.clone()))
                        .map_err(|e| fail(format!("{e:?}")))?;
                }
                if let Some(provider) = &options.semantic_provider {
                    ctx.store_userdata(ParseSemanticProvider(Arc::clone(provider)))
                        .map_err(|e| fail(format!("{e:?}")))?;
                    ctx.store_userdata(FlowHopCache::default())
                        .map_err(|e| fail(format!("{e:?}")))?;
                }
                globals.attach(&ctx)?;
                // The native process module is withheld: what transforms
                // read from it that is no secret (not the environment)
                // is handed over for the callback globals to build an
                // inert `process` from.
                let host = serde_json::json!({
                    "cwd": std::env::current_dir()
                        .map(|dir| dir.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    "argv": std::env::args().collect::<Vec<_>>(),
                    "platform": match std::env::consts::OS {
                        "windows" => "win32",
                        "macos" => "darwin",
                        os => os,
                    },
                    "arch": match std::env::consts::ARCH {
                        "x86_64" => "x64",
                        "aarch64" => "arm64",
                        arch => arch,
                    },
                });
                let host = ctx.json_parse(host.to_string())?;
                ctx.globals().set("__codemodHostProcess", host)?;
                ctx.eval::<(), _>(TRACK_TIMERS)?;
                if let Some(compat) = options.compat.clone() {
                    crate::ast_grep::compat::install(&ctx, compat)?;
                }
                install_console_bridge(&ctx)
            };
            store().map_err(|e| e.to_string())
        })
        .await;
        installed.map_err(init_error)?;

        Ok(Self {
            runtime,
            context,
            hooks,
            file_changes,
            syntax_errors,
        })
    }

    /// The files `parse(file)` and `parseFile()` gave a syntax tree with
    /// errors since this was last asked, by the paths the code gave, sorted.
    pub fn take_syntax_errors(&self) -> Vec<String> {
        self.syntax_errors.take()
    }

    /// Free the worker. Timers the code left (a pending `setTimeout`, an
    /// interval) are cleared: llrt keeps their callbacks outside the
    /// runtime, and QuickJS aborts the process when a runtime is freed
    /// while something outside it still holds its values. Other leftover
    /// work (an unawaited promise) gets up to `grace` to finish; whatever
    /// is still pending then is freed with the runtime, which drops pending
    /// jobs and futures before it frees itself.
    pub async fn shutdown(self, grace: std::time::Duration) {
        // Leftover work may start timers while it finishes: clear them as
        // it goes.
        let deadline = tokio::time::Instant::now() + grace;
        loop {
            self.clear_timers().await;
            let left = deadline.saturating_duration_since(tokio::time::Instant::now());
            let slice = left.min(std::time::Duration::from_millis(50));
            if tokio::time::timeout(slice, self.runtime.idle())
                .await
                .is_ok()
                || left <= slice
            {
                break;
            }
        }
        self.clear_timers().await;
    }

    async fn clear_timers(&self) {
        async_with!(self.context => |ctx| {
            let clear: rquickjs::Result<()> = (|| {
                let symbol: rquickjs::Symbol = ctx.eval(r#"Symbol.for("codemod.clearTimers")"#)?;
                match ctx.globals().get::<_, Option<rquickjs::Function>>(symbol)? {
                    Some(clear) => clear.call(()),
                    None => Ok(()),
                }
            })();
            if clear.is_err() {
                let _ = ctx.catch();
            }
        })
        .await;
    }

    /// What the code did since the last call besides returning a value.
    /// Callers take both together after each call into the worker, so
    /// neither is left to be blamed on the next call.
    pub fn take_side_effects(&self) -> SideEffects {
        SideEffects {
            failure: self.hooks.take_pending_failure(),
            other_files: std::mem::take(&mut *self.file_changes.changes.lock().unwrap()),
            committed: self.take_committed(),
        }
    }

    /// What `commitChanges()` kept since this was last asked, taken.
    pub fn take_committed(&self) -> Vec<crate::ast_grep::commit::Committed> {
        self.file_changes
            .commits
            .as_ref()
            .map(|sink| sink.take())
            .unwrap_or_default()
    }

    /// The files `jssgTransform` reads and changes through.
    pub fn pending_files(&self) -> Option<&PendingFiles> {
        self.file_changes.pending.as_ref()
    }

    /// What `jssgTransform` calls have made of the files they changed, so
    /// far: `(path, at the start of the step, now)`.
    pub fn changed_files(&self) -> Vec<(PathBuf, String, String)> {
        self.file_changes
            .pending
            .as_ref()
            .map(PendingFiles::changed)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::sandbox::resolvers::InMemoryResolver;

    async fn worker() -> Worker {
        let options = WorkerOptions {
            capabilities: HashSet::new(),
            resolver: Arc::new(InMemoryResolver::new()),
            modules: Vec::new(),
            codemod_modules: Vec::new(),
            llm_request_handler: None,
            runtime_event_callback: None,
            cancel: Arc::new(AtomicBool::new(false)),
            dry_run: true,
            target_directory: std::env::temp_dir(),
            default_language: None,
            semantic_provider: None,
            pending_files: None,
            legacy_fs: false,
            compat_entry: None,
            compat: None,
            heap_budget: None,
        };
        // Only this test harness installs LLRT timers to exercise shutdown.
        Worker::new_inner(options, true).await.unwrap()
    }

    async fn eval<T>(worker: &Worker, code: &'static str) -> T
    where
        T: for<'js> rquickjs::FromJs<'js> + Send + 'static,
    {
        async_with!(worker.context => |ctx| {
            ctx.eval::<T, _>(code).map_err(|e| format!("{e}: {:?}", ctx.catch()))
        })
        .await
        .unwrap()
    }

    /// Timers left running (llrt keeps their callbacks outside the
    /// runtime) are cleared, so the runtime is freed without waiting out
    /// the grace period.
    #[tokio::test]
    async fn a_worker_with_timers_left_running_is_freed() {
        let worker = worker().await;
        eval::<()>(
            &worker,
            "setInterval(() => {}, 5); setTimeout(() => {}, 1e7); setImmediate(() => {});\
             new Promise((resolve) => setTimeout(resolve, 1e7)).then(() => setInterval(() => {}, 5));",
        )
        .await;
        let runtime = worker.runtime.weak();
        let started = Instant::now();
        worker.shutdown(Duration::from_secs(10)).await;
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{:?}",
            started.elapsed()
        );
        assert!(runtime.try_ref().is_none(), "the runtime was kept");
    }

    /// Timers started while leftover work finishes are cleared too.
    #[tokio::test]
    async fn timers_started_by_leftover_work_are_cleared() {
        let worker = worker().await;
        eval::<()>(
            &worker,
            "Promise.resolve().then(() => setInterval(() => {}, 5)); setTimeout(() => setInterval(() => {}, 5), 1);",
        )
        .await;
        let runtime = worker.runtime.weak();
        let started = Instant::now();
        worker.shutdown(Duration::from_secs(10)).await;
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{:?}",
            started.elapsed()
        );
        assert!(runtime.try_ref().is_none(), "the runtime was kept");
    }

    /// A worker over its heap budget fails the allocation, and the budget
    /// remembers it even when the code catches the error.
    #[tokio::test]
    async fn running_out_of_the_heap_budget_sticks_when_caught() {
        let budget = HeapBudget::new(64 * 1024 * 1024);
        let options = WorkerOptions {
            capabilities: HashSet::new(),
            resolver: Arc::new(InMemoryResolver::new()),
            modules: Vec::new(),
            codemod_modules: Vec::new(),
            llm_request_handler: None,
            runtime_event_callback: None,
            cancel: Arc::new(AtomicBool::new(false)),
            dry_run: true,
            target_directory: std::env::temp_dir(),
            default_language: None,
            semantic_provider: None,
            pending_files: None,
            legacy_fs: false,
            compat_entry: None,
            compat: None,
            heap_budget: Some(Arc::clone(&budget)),
        };
        let worker = Worker::new(options).await.unwrap();
        let small: i32 = eval(&worker, "[1, 2, 3].reduce((a, b) => a + b)").await;
        assert_eq!(small, 6);
        assert!(!budget.exceeded());
        assert!(budget.used() > 0);
        let caught: String = eval(
            &worker,
            "(() => { try { const parts = []; for (;;) parts.push('x'.repeat(1 << 20) + parts.length); } catch (e) { return String(e); } })()",
        )
        .await;
        assert!(caught.contains("out of memory"), "{caught}");
        assert!(budget.exceeded());
        worker.shutdown(Duration::from_secs(1)).await;
    }

    /// The tracking keeps timers working as before.
    #[tokio::test]
    async fn timers_still_fire_and_clear() {
        let worker = worker().await;
        eval::<()>(
            &worker,
            "globalThis.fired = [];\
             setTimeout(() => fired.push('timeout'), 1);\
             clearTimeout(setTimeout(() => fired.push('cleared'), 1));\
             const every = setInterval(() => { fired.push('interval'); clearInterval(every); }, 1);\
             setImmediate(() => fired.push('immediate'));",
        )
        .await;
        worker.runtime.idle().await;
        let fired: Vec<String> = eval(&worker, "fired").await;
        assert_eq!(fired, ["immediate", "timeout", "interval"]);
        let thrown: String = eval(
            &worker,
            "(() => { try { setTimeout('not a function', 1); return 'no error'; } catch (e) { return 'threw'; } })()",
        )
        .await;
        assert_eq!(thrown, "threw");
        worker.shutdown(Duration::from_secs(1)).await;
    }
}
