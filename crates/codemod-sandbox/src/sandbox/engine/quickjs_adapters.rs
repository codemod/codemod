use crate::codemod_modules::{codemod_module, codemod_module_specifier};
use crate::sandbox::errors::ResolverError;
use crate::sandbox::resolvers::ModuleResolver;
use crate::utils::transpiler;
use rquickjs::{
    loader::{Loader, Resolver},
    module, Ctx, Error, Module, Result,
};
use std::sync::Arc;

/// QuickJS-compatible resolver adapter that uses any ModuleResolver
pub struct QuickJSResolver<R: ModuleResolver> {
    resolver: Arc<R>,
}

impl<R: ModuleResolver> QuickJSResolver<R> {
    pub fn new(resolver: Arc<R>) -> Self {
        Self { resolver }
    }
}

impl<R: ModuleResolver> Resolver for QuickJSResolver<R> {
    fn resolve(&mut self, _ctx: &Ctx<'_>, base: &str, name: &str) -> Result<String> {
        // Use the configured ModuleResolver to resolve the module
        match self.resolver.resolve(base, name) {
            Ok(resolved_path) => Ok(resolved_path),
            // Say why: the file may well exist, and the broken manifest is
            // what to fix.
            Err(error @ ResolverError::InvalidJson { .. }) => {
                Err(Error::new_resolving_message(base, name, error.to_string()))
            }
            Err(_) => Err(Error::new_resolving(base, name)),
        }
    }
}

/// Resolves the codemod runtime modules a runtime offers. `codemod/ast-grep`
/// and the older `codemod:ast-grep` resolve to the same module, which loaders
/// register under `codemod/ast-grep`.
///
/// Every `codemod/...` and `codemod:...` specifier is answered here: one this
/// runtime does not offer is an error, never looked up in `node_modules`,
/// where the `codemod` package's files for Node.js would be found.
pub struct CodemodModuleResolver {
    modules: Vec<&'static str>,
    /// Codemod modules that resolve to an in-memory module the runtime's
    /// loaders provide, by name: `codemod/workflow` in workflow steps.
    provided: Vec<(&'static str, String)>,
}

impl CodemodModuleResolver {
    /// Offer these modules (names from [`crate::codemod_modules::CODEMOD_MODULES`]).
    pub fn new(modules: &[&'static str]) -> Self {
        Self {
            modules: modules.to_vec(),
            provided: Vec::new(),
        }
    }

    /// The modules every transform gets, and `generate` when `llm` is set
    /// (it makes network requests, so it needs the fetch capability): as
    /// `codemod/ai`, where 2.1 has it, and as codemod 1.x's `codemod/llm`.
    /// Workflow steps provide their own `codemod/ai` ([`Self::providing`]).
    pub fn offering(llm: bool) -> Self {
        let mut modules = vec!["ast-grep", "ast-edit", "semantic", "runtime", "files"];
        if llm {
            modules.push("llm");
            modules.push("ai");
        }
        Self {
            modules,
            provided: Vec::new(),
        }
    }

    /// Resolve each named codemod module (`workflow` for `codemod/workflow`
    /// and `codemod:workflow`) to the module the runtime's loaders provide.
    /// A provided module that imports its own name gets the runtime's module
    /// of that name, so it can wrap it: `codemod/ast-grep` in workflows.
    pub fn providing(mut self, provided: Vec<(&'static str, String)>) -> Self {
        self.provided = provided;
        self
    }
}

impl Resolver for CodemodModuleResolver {
    fn resolve(&mut self, _ctx: &Ctx<'_>, base: &str, name: &str) -> Result<String> {
        let Some(rest) = name
            .strip_prefix("codemod/")
            .or_else(|| name.strip_prefix("codemod:"))
        else {
            return Err(Error::new_resolving(base, name));
        };
        let unavailable = |why: String| Err(Error::new_loading_message(name, why));
        // By name, so a runtime may also provide a module that is not one of
        // the codemod modules (`metrics`, for codemod 1.x packages).
        let provided = self
            .provided
            .iter()
            .find(|(named, target)| *named == rest && target != base);
        if let Some((_, target)) = provided {
            return Ok(target.clone());
        }
        match codemod_module(name) {
            Some(module) if self.modules.contains(&module) => Ok(codemod_module_specifier(module)),
            Some("llm" | "ai") => unavailable(
                "it needs the fetch capability: add `fetch` to `capabilities` in codemod.yaml, or pass --allow-fetch".to_string(),
            ),
            Some("workflow") => unavailable(
                "its state functions were removed: a transform reads values from `options.params` and returns what it found as `{ edit, data }`".to_string(),
            ),
            Some(_) => unavailable("it is not available in this part of a workflow".to_string()),
            None if rest == "assess" => unavailable(
                "it moved to codemod/ai, where assess is called ask: import { ask, yesNo } from \"codemod/ai\"".to_string(),
            ),
            None if rest == "metrics" => unavailable(
                "it was removed: a transform reports counts by returning `{ edit, data }`".to_string(),
            ),
            None if rest.starts_with("ast-grep/langs/") || rest.starts_with("langs/") => unavailable(
                "it has types only: import it with `import type`".to_string(),
            ),
            None => unavailable(
                "it is part of the codemod package for Node.js, not of the runtime the codemod CLI runs code in".to_string(),
            ),
        }
    }
}

/// Add the codemod modules of transforms and workflow callbacks to an LLRT
/// module loader. Gives the resolver that names them and the loader, so the
/// two cannot disagree about `codemod/llm`.
#[cfg(feature = "native")]
#[macro_export]
macro_rules! with_codemod_modules {
    ($loader:expr, llm: $llm:expr) => {{
        let llm: bool = $llm;
        let mut loader = $loader
            .with_module(
                "codemod/files",
                $crate::sandbox::engine::target_files::FilesModule,
            )
            .with_module("codemod/ast-grep", $crate::AstGrepModule)
            .with_module("codemod/ast-edit", $crate::AstEditModule)
            .with_module("codemod/semantic", $crate::SemanticModule)
            .with_module(
                "codemod/runtime",
                $crate::sandbox::runtime_module::RuntimeModule,
            );
        if llm {
            loader = loader
                .with_module("codemod/llm", $crate::llm::LlmModule)
                .with_module("codemod/ai", $crate::llm::LlmModule);
        }
        (
            $crate::sandbox::engine::quickjs_adapters::CodemodModuleResolver::offering(llm),
            loader,
        )
    }};
}

/// Ends the names of the modules loaded for codemod 1.x transforms, and
/// starts what the specifiers that load them end with: see
/// [`CompatGraphResolver`].
pub const COMPAT_GRAPH_MARK: &str = "?codemod-compat";

/// Codemod 1.x transforms a host runs (`jssgFile` from `codemod/compat` in
/// workflows) get their own copy of the files they import, apart from the
/// modules the rest of the code loads, and in it `codemod/ast-grep` (and
/// `codemod:ast-grep`) is the runtime's own module, with `jssgTransform`.
///
/// A file enters this graph only through a specifier that ends with
/// `entry`: [`COMPAT_GRAPH_MARK`], `=`, and a secret the host writes in the
/// imports of its own modules, which no other code can read. The files a
/// module in the graph imports, relatively or from packages, are loaded
/// again under names that end with the mark; other modules (the runtime's,
/// in-memory ones) are the same as everywhere. Anything else that names the
/// mark is refused, so code outside the graph cannot load a module into it,
/// nor import one of its modules.
pub struct CompatGraphResolver<R> {
    inner: R,
    entry: Option<String>,
}

impl<R> CompatGraphResolver<R> {
    pub fn new(inner: R, entry: Option<String>) -> Self {
        Self { inner, entry }
    }
}

impl<R: Resolver> Resolver for CompatGraphResolver<R> {
    fn resolve(&mut self, ctx: &Ctx<'_>, base: &str, name: &str) -> Result<String> {
        if !name.contains(COMPAT_GRAPH_MARK) && !base.contains(COMPAT_GRAPH_MARK) {
            return self.inner.resolve(ctx, base, name);
        }
        let refused = || {
            Err(Error::new_loading_message(
                name,
                "it is not a module code can import".to_string(),
            ))
        };
        let entry = !base.contains(COMPAT_GRAPH_MARK);
        let (base, name) = if entry {
            // One of the host's modules imports a transform into the graph.
            let rest = self
                .entry
                .as_deref()
                .and_then(|entry| name.strip_suffix(entry))
                .filter(|rest| !rest.contains(COMPAT_GRAPH_MARK));
            match rest {
                Some(rest) => (base, rest),
                None => return refused(),
            }
        } else {
            // A module in the graph imports another.
            let file = base
                .strip_suffix(COMPAT_GRAPH_MARK)
                .filter(|file| !file.contains(COMPAT_GRAPH_MARK));
            match file {
                Some(file) if !name.contains(COMPAT_GRAPH_MARK) => {
                    if codemod_module(name) == Some("ast-grep") {
                        return Ok(codemod_module_specifier("ast-grep"));
                    }
                    (file, name)
                }
                _ => return refused(),
            }
        };
        let resolved = self.inner.resolve(ctx, base, name)?;
        let file = std::path::Path::new(&resolved);
        if file.is_absolute() && file.is_file() {
            Ok(format!("{resolved}{COMPAT_GRAPH_MARK}"))
        } else if entry {
            // What enters the graph is a transform's file.
            refused()
        } else {
            Ok(resolved)
        }
    }
}

/// Loads the modules [`CompatGraphResolver`] names: a file's module, under
/// its name in the graph. Every other name goes to `inner`.
pub struct CompatGraphLoader<L> {
    inner: L,
}

impl<L> CompatGraphLoader<L> {
    pub fn new(inner: L) -> Self {
        Self { inner }
    }
}

impl<L: Loader> Loader for CompatGraphLoader<L> {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str) -> Result<Module<'js, module::Declared>> {
        match name.strip_suffix(COMPAT_GRAPH_MARK) {
            Some(path) => QuickJSLoader::load_file(ctx, path, name),
            None => self.inner.load(ctx, name),
        }
    }
}

/// QuickJS-compatible loader adapter
pub struct QuickJSLoader;

impl Loader for QuickJSLoader {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str) -> Result<Module<'js, module::Declared>> {
        Self::load_file(ctx, name, name)
    }
}

impl QuickJSLoader {
    /// The module of the file at `name`, declared as `module_name`.
    fn load_file<'js>(
        ctx: &Ctx<'js>,
        name: &str,
        module_name: &str,
    ) -> Result<Module<'js, module::Declared>> {
        let path = std::path::Path::new(name);
        if path.exists() && path.is_file() {
            let source = std::fs::read_to_string(path)
                .map_err(|error| Error::new_loading_message(name, error.to_string()))?;

            // Check if the file is a TypeScript file that needs transpilation
            let extension = path.extension().and_then(|ext| ext.to_str());
            let needs_transpilation = matches!(extension, Some("ts") | Some("mts") | Some("cts"));
            let file_name = path
                .file_name()
                .unwrap_or_else(|| std::ffi::OsStr::new("anon.ts"))
                .to_string_lossy();

            #[cfg(feature = "native")]
            if crate::utils::yaml::is_yaml(name) {
                let module = crate::utils::yaml::yaml_module(&source).map_err(|err| {
                    Error::new_loading_message(name, format!("invalid YAML: {err}"))
                })?;
                return Module::declare(ctx.clone(), module_name, module.as_bytes());
            }
            let bytes = if needs_transpilation {
                transpiler::transpile(source, file_name.to_string()).map_err(|err| {
                    Error::new_loading_message(name, format!("Transpilation failed: {err}"))
                })?
            } else {
                source.into_bytes()
            };
            let declared = Module::declare(ctx.clone(), module_name, bytes.as_slice());
            match declared {
                Err(Error::Exception) => {
                    let thrown = ctx.catch();
                    if let Some(exception) = thrown.as_object() {
                        let kind = exception.get::<_, String>("name").ok();
                        let message = exception.get::<_, String>("message").ok();
                        if let (Some("SyntaxError"), Some(message)) = (kind.as_deref(), message) {
                            return Err(Error::new_loading_message(
                                name,
                                format!("Parse error: {message}"),
                            ));
                        }
                    }
                    Err(ctx.throw(thrown))
                }
                result => result,
            }
        } else {
            Err(Error::new_loading(name))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve(resolver: &mut CodemodModuleResolver, name: &str) -> Result<String> {
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| resolver.resolve(&ctx, "/package/scripts/codemod.ts", name))
    }

    #[test]
    fn both_spellings_resolve_to_one_module() {
        let mut resolver = CodemodModuleResolver::offering(false);
        assert_eq!(
            resolve(&mut resolver, "codemod/ast-grep").unwrap(),
            "codemod/ast-grep"
        );
        assert_eq!(
            resolve(&mut resolver, "codemod:ast-grep").unwrap(),
            "codemod/ast-grep"
        );
    }

    #[test]
    fn other_resolvers_are_asked_only_about_names_outside_the_namespace() {
        let mut resolver = CodemodModuleResolver::offering(false);
        // A resolving error lets the next resolver try: a package, a file.
        for name in ["lodash", "./codemod/local.ts", "codemodx/thing"] {
            assert!(
                matches!(resolve(&mut resolver, name), Err(Error::Resolving { .. })),
                "{name}"
            );
        }
        // Anything else would find the codemod package's Node.js files in
        // node_modules.
        for (name, reason) in [
            ("codemod/llm", "fetch capability"),
            ("codemod:llm", "fetch capability"),
            ("codemod/ai", "fetch capability"),
            ("codemod/testing", "for Node.js"),
            ("codemod/main", "for Node.js"),
            ("codemod/ast-grep/langs/tsx", "import type"),
        ] {
            match resolve(&mut resolver, name) {
                Err(Error::Loading { message, .. }) => {
                    assert!(message.unwrap_or_default().contains(reason), "{name}")
                }
                other => panic!("{name}: {other:?}"),
            }
        }
        assert!(resolve(&mut CodemodModuleResolver::offering(true), "codemod/llm").is_ok());
        // `generate` is in `codemod/ai` too, for transforms with fetch.
        assert_eq!(
            resolve(&mut CodemodModuleResolver::offering(true), "codemod/ai").unwrap(),
            "codemod/ai"
        );
        // `codemod/semantic` is every transform's.
        assert_eq!(
            resolve(
                &mut CodemodModuleResolver::offering(false),
                "codemod:semantic"
            )
            .unwrap(),
            "codemod/semantic"
        );
    }

    /// Resolves names relative to the importer's directory, to files that
    /// exist; anything else is an in-memory module of that name.
    struct Files;

    impl Resolver for Files {
        fn resolve(&mut self, _ctx: &Ctx<'_>, base: &str, name: &str) -> Result<String> {
            if let Some(relative) = name.strip_prefix("./") {
                let dir = std::path::Path::new(base).parent().unwrap();
                let path = dir.join(relative);
                return if path.is_file() {
                    Ok(path.to_string_lossy().into_owned())
                } else {
                    Err(Error::new_resolving(base, name))
                };
            }
            Ok(name.to_string())
        }
    }

    #[test]
    fn only_the_hosts_secret_loads_a_file_into_the_compat_graph() {
        let dir = tempfile::tempdir().unwrap();
        for file in ["t.ts", "helper.ts"] {
            std::fs::write(dir.path().join(file), "").unwrap();
        }
        let host = dir
            .path()
            .join("__callback.js")
            .to_string_lossy()
            .into_owned();
        let t = dir.path().join("t.ts").to_string_lossy().into_owned();
        let helper = dir.path().join("helper.ts").to_string_lossy().into_owned();
        let entry = format!("{COMPAT_GRAPH_MARK}=secret");
        let mut resolver = CompatGraphResolver::new(Files, Some(entry.clone()));
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let mut resolve = |base: &str, name: &str| resolver.resolve(&ctx, base, name);
            let in_graph = format!("{t}{COMPAT_GRAPH_MARK}");
            // The host's specifier.
            assert_eq!(resolve(&host, &format!("./t.ts{entry}")).unwrap(), in_graph);
            // Files the transform imports join it; `codemod/ast-grep` is the
            // runtime's own; other modules are the same as anywhere.
            assert_eq!(
                resolve(&in_graph, "./helper.ts").unwrap(),
                format!("{helper}{COMPAT_GRAPH_MARK}")
            );
            for name in ["codemod/ast-grep", "codemod:ast-grep"] {
                assert_eq!(resolve(&in_graph, name).unwrap(), "codemod/ast-grep");
            }
            assert_eq!(
                resolve(&in_graph, "codemod/files").unwrap(),
                "codemod/files"
            );
            // Outside the graph, nothing changes.
            assert_eq!(resolve(&host, "./helper.ts").unwrap(), helper);
            assert_eq!(
                resolve(&host, "codemod/ast-grep").unwrap(),
                "codemod/ast-grep"
            );
            // Anything else that names the mark is refused: no secret, a wrong
            // one, the graph's own names, marks inside the graph, and an
            // in-memory module as the entry.
            for (base, name) in [
                (host.as_str(), "./t.ts?codemod-compat".to_string()),
                (host.as_str(), "./t.ts?codemod-compat=guess".to_string()),
                (host.as_str(), in_graph.clone()),
                (helper.as_str(), format!("./t.ts{entry}?x")),
                (in_graph.as_str(), format!("./helper.ts{entry}")),
                (in_graph.as_str(), "./helper.ts?codemod-compat".to_string()),
                (host.as_str(), format!("codemod-internal:thing{entry}")),
            ] {
                match resolve(base, &name) {
                    Err(Error::Loading { message, .. }) => assert!(
                        message
                            .unwrap_or_default()
                            .contains("not a module code can import"),
                        "{name}"
                    ),
                    other => panic!("{base} imports {name}: {other:?}"),
                }
            }
        });
        // Without a secret there is no graph.
        let mut closed = CompatGraphResolver::new(Files, None);
        context.with(|ctx| {
            assert!(closed
                .resolve(&ctx, &host, &format!("./t.ts{entry}"))
                .is_err());
        });
    }
}
