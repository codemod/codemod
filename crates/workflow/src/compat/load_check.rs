//! Before `codemod workflow upgrade` writes a package, every module its new
//! workflow.ts imports is loaded once, as a step of the upgraded workflow
//! loads it: in a 2.0 callback isolate, with the read-only `fs` upgraded
//! workflows get. A module that does not load would fail every run, so the
//! package stays on workflow.yaml. The modules load as the upgrade would
//! leave them: what it creates or rewrites comes from the plan.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use codemod_sandbox::sandbox::errors::ResolverError;
use codemod_sandbox::sandbox::resolvers::{ModuleResolver, OxcResolver};
use codemod_sandbox::WorkerOptions;
use rquickjs::{async_with, CatchResultExt, Module};

use super::plan::UpgradePlan;
use super::reader::lexical;
use crate::tasks::isolate;

/// What loading the plan's modules found.
#[derive(Debug, Default)]
pub(crate) struct LoadCheck {
    /// Modules that do not load: the module, from the target, and why.
    pub problems: Vec<String>,
    /// Modules that could not be checked: a package they import is not
    /// installed, which is not for the upgrade to judge.
    pub notes: Vec<String>,
}

/// Load each module the plan's workflows import.
pub(crate) fn check(root: &Path, plan: &UpgradePlan) -> LoadCheck {
    let planned: BTreeMap<PathBuf, String> = plan
        .create
        .iter()
        .chain(&plan.rewrite)
        .map(|file| (lexical(&root.join(&file.path)), file.text.clone()))
        .collect();
    let mut modules: Vec<(PathBuf, PathBuf)> = Vec::new();
    for converted in &plan.converted {
        let workflow = lexical(&root.join(&converted.to));
        let Some(source) = planned.get(&workflow) else {
            continue;
        };
        let dir = workflow.parent().unwrap_or(root).to_path_buf();
        for specifier in crate::build::module_specifiers(&workflow, source) {
            if specifier.starts_with('.') && is_script(&specifier) {
                let module = lexical(&dir.join(&specifier));
                if !modules.iter().any(|(known, _)| known == &module) {
                    modules.push((module, dir.clone()));
                }
            }
        }
    }
    let package = lexical(&root.join(&plan.package));
    let root = root.to_path_buf();
    // Its own thread and runtime: the plan is made inside a running step.
    std::thread::spawn(move || {
        let mut found = LoadCheck::default();
        for (module, dir) in modules {
            let Err(error) = crate::tasks::block_on(load(&root, &package, &dir, &module, &planned))
            else {
                continue;
            };
            let name = slash(module.strip_prefix(&root).unwrap_or(&module));
            let error = error.replace(&format!("{}/", root.display()), "");
            match blocking_import(&error) {
                Some(Blocked::NotInstalled(import)) => found.notes.push(format!(
                    "{name} was not checked: it imports '{import}', which is not installed; install the package's dependencies and upgrade again to check it"
                )),
                Some(Blocked::Missing(import)) => found.problems.push(format!(
                    "{name} does not load: it imports '{import}', which is not there"
                )),
                Some(Blocked::Unavailable(import)) => found.problems.push(format!(
                    "{name} does not load in 2.0: it imports '{import}', which 2.0 workflows don't provide"
                )),
                Some(Blocked::Refused(import, why)) => found.problems.push(format!(
                    "{name} does not load in 2.0: it imports '{import}': {why}"
                )),
                None => found.problems.push(format!(
                    "{name} does not load in 2.0: {}",
                    error.trim().trim_start_matches("Error: ")
                )),
            }
        }
        found
    })
    .join()
    .unwrap_or_else(|_| LoadCheck {
        problems: vec!["the upgrade's load check stopped unexpectedly".into()],
        notes: Vec::new(),
    })
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn is_script(specifier: &str) -> bool {
    [".ts", ".mts", ".cts", ".js", ".mjs", ".cjs", ".tsx", ".jsx"]
        .iter()
        .any(|extension| specifier.ends_with(extension))
}

/// The import a module failed to load on.
#[derive(Debug, PartialEq)]
enum Blocked<'a> {
    /// A package that is not in `node_modules`.
    NotInstalled(&'a str),
    /// A file of the package that is not there.
    Missing(&'a str),
    /// A Node.js module 2.0 workflows do not have.
    Unavailable(&'a str),
    /// A module 2.0 refuses, and why.
    Refused(&'a str, &'a str),
}

/// Read QuickJS's "Error resolving module 'x' from ..." and "Error loading
/// module 'x': why".
fn blocking_import(error: &str) -> Option<Blocked<'_>> {
    let (resolving, rest) = if let Some(rest) = error.split_once("Error resolving module '") {
        (true, rest.1)
    } else {
        (false, error.split_once("Error loading module '")?.1)
    };
    let (import, after) = rest.split_once('\'')?;
    if !resolving {
        let why = after.trim_start_matches(':').trim();
        return Some(Blocked::Refused(import, why));
    }
    let builtin = import.strip_prefix("node:").unwrap_or(import);
    let builtin = builtin.split('/').next().unwrap_or(builtin);
    Some(if import.starts_with('.') || import.starts_with('/') {
        Blocked::Missing(import)
    } else if import.starts_with("node:") || NODE_BUILTINS.contains(&builtin) {
        Blocked::Unavailable(import)
    } else {
        Blocked::NotInstalled(import)
    })
}

/// Node.js's own modules, as `require('module').builtinModules` lists them.
#[rustfmt::skip]
const NODE_BUILTINS: &[&str] = &[
    "assert", "async_hooks", "buffer", "child_process", "cluster", "console", "constants",
    "crypto", "dgram", "diagnostics_channel", "dns", "domain", "events", "fs", "http", "http2",
    "https", "inspector", "module", "net", "os", "path", "perf_hooks", "process", "punycode",
    "querystring", "readline", "repl", "stream", "string_decoder", "sys", "timers", "tls",
    "trace_events", "tty", "url", "util", "v8", "vm", "wasi", "worker_threads", "zlib",
];

async fn load(
    root: &Path,
    package: &Path,
    dir: &Path,
    module: &Path,
    planned: &BTreeMap<PathBuf, String>,
) -> Result<(), String> {
    let inner = OxcResolver::new(dir.to_path_buf(), None)
        .and_then(|resolver| resolver.data_within(package))
        .map_err(|e| format!("cannot resolve imports from {}: {e}", dir.display()))?;
    let mut modules = isolate::isolate_modules();
    for (path, text) in planned {
        if !is_script(&path.to_string_lossy()) {
            continue;
        }
        let file = path.to_string_lossy().into_owned();
        let source = if file.ends_with(".js") || file.ends_with(".mjs") {
            text.clone()
        } else {
            crate::build::strip_types(&file, text, false)?
        };
        modules.push((file, source));
    }
    let options = WorkerOptions {
        capabilities: HashSet::new(),
        resolver: Arc::new(Planned {
            inner,
            planned: planned.keys().cloned().collect(),
        }),
        modules,
        codemod_modules: isolate::isolate_codemod_modules(false),
        llm_request_handler: None,
        runtime_event_callback: None,
        cancel: Arc::new(AtomicBool::new(false)),
        dry_run: true,
        target_directory: root.to_path_buf(),
        default_language: None,
        semantic_provider: None,
        pending_files: None,
        legacy_fs: true,
        compat_entry: Some(crate::build::compat_entry().to_string()),
        compat: None,
        heap_budget: None,
    };
    let worker = isolate::start(options, None, None).await?;
    let sandbox = &worker;
    let name = module.to_string_lossy().into_owned();
    let loaded = async_with!(sandbox.context => |ctx| {
        let load = async {
            Module::import(&ctx, name.as_str())?
                .into_future::<rquickjs::Value>()
                .await
                .map(|_| ())
        };
        load.await.catch(&ctx).map_err(|e| e.to_string())
    })
    .await;
    worker.shutdown(isolate::SHUTDOWN_GRACE).await;
    loaded
}

/// Resolves a relative import to a file the upgrade will create, then as
/// the workflow's step would.
struct Planned {
    inner: OxcResolver,
    planned: HashSet<PathBuf>,
}

impl ModuleResolver for Planned {
    fn resolve(&self, base: &str, name: &str) -> Result<String, ResolverError> {
        if name.starts_with('.') {
            let dir = Path::new(base).parent().unwrap_or(Path::new("/"));
            let path = lexical(&dir.join(name));
            if self.planned.contains(&path) {
                return Ok(path.to_string_lossy().into_owned());
            }
        }
        self.inner.resolve(base, name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_module_is_named_with_the_reason() {
        assert_eq!(
            blocking_import("Error: Error loading module 'node:fs': fs is not available"),
            Some(Blocked::Refused("node:fs", "fs is not available"))
        );
    }

    #[test]
    fn a_node_module_2_0_lacks_is_unavailable() {
        assert_eq!(
            blocking_import("Error: Error resolving module 'net' from 'src/t.ts'"),
            Some(Blocked::Unavailable("net"))
        );
    }

    #[test]
    fn a_package_not_in_node_modules_is_not_installed() {
        assert_eq!(
            blocking_import("Error: Error resolving module '@scope/utils/x' from 'src/t.ts'"),
            Some(Blocked::NotInstalled("@scope/utils/x"))
        );
    }

    #[test]
    fn a_relative_import_that_is_not_there_is_missing() {
        assert_eq!(
            blocking_import("Error: Error resolving module './gone.ts' from 'src/t.ts'"),
            Some(Blocked::Missing("./gone.ts"))
        );
    }
}
