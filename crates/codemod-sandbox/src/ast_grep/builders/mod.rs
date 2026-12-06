//! `root.builder`: node builders for the root's language that print in the
//! style of its file.
//!
//! The builders are JavaScript (`builders.ts`, shared with the npm
//! package's Node.js host). Its types are stripped the first time a process
//! needs it, and it is loaded once per context, the first time a root's
//! `builder` is read there: the function it makes is kept on that context's
//! `SgRoot` prototype. The grammar tables (`tables/<lang>.json`, written by
//! `scripts/generate-builders.mts`) are handed over as text when a language
//! is first used.

use std::sync::OnceLock;

use rquickjs::{
    class::Class, object::Property, Ctx, Exception, Function, Module, Object, Result, Value,
};

use super::sg_node::SgRootRjs;

const BUILDERS_TS: &str = include_str!("builders.ts");

/// Where the function `createRootBuilder` makes is kept, on the prototype.
const ROOT_BUILDER_KEY: &str = "__codemodRootBuilder";

/// The table of a language with builders, as JSON text, by the language's
/// lowercased name (`csharp`). The WASM build parses fewer languages and
/// leaves out the tables it cannot use.
fn table(language: String) -> Option<&'static str> {
    macro_rules! tables {
        ($($name:literal),* $(,)?) => {
            match language.as_str() {
                $($name => Some(include_str!(concat!("tables/", $name, ".json"))),)*
                #[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
                "dart" => Some(include_str!("tables/dart.json")),
                #[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
                "hcl" => Some(include_str!("tables/hcl.json")),
                #[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
                "markdown" => Some(include_str!("tables/markdown.json")),
                #[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
                "nix" => Some(include_str!("tables/nix.json")),
                #[cfg(not(all(feature = "wasm", target_arch = "wasm32")))]
                "solidity" => Some(include_str!("tables/solidity.json")),
                _ => None,
            }
        };
    }
    tables!(
        "bash",
        "c",
        "cpp",
        "csharp",
        "css",
        "elixir",
        "go",
        "haskell",
        "html",
        "java",
        "javascript",
        "json",
        "kotlin",
        "lua",
        "php",
        "python",
        "ruby",
        "rust",
        "scala",
        "swift",
        "tsx",
        "typescript",
        "yaml",
    )
}

/// `builders.ts` without its types. It is part of the runtime: a file that
/// cannot be stripped is a bug that every builder test shows.
fn builders_js() -> &'static str {
    static JS: OnceLock<String> = OnceLock::new();
    JS.get_or_init(|| {
        let code =
            crate::utils::transpiler::transpile(BUILDERS_TS.to_string(), "builders.ts".to_string())
                .unwrap_or_else(|error| panic!("the runtime's builders.ts is not valid: {error}"));
        String::from_utf8(code).expect("stripped builders.ts is UTF-8")
    })
}

/// `parse(language, text)` for the builders' own checks: a plain root, with
/// no file, target or semantic provider.
fn parse_text<'js>(ctx: Ctx<'js>, language: String, text: String) -> Result<SgRootRjs<'js>> {
    SgRootRjs::try_new(language, text, None, None)
        .map_err(|e| Exception::throw_message(&ctx, &format!("Failed to parse: {e}")))
}

/// The function behind `root.builder` in this context, loading the
/// builders the first time.
fn root_builder<'js>(ctx: &Ctx<'js>) -> Result<Function<'js>> {
    let prototype: Object<'js> = Class::<SgRootRjs>::prototype(ctx)?
        .ok_or_else(|| Exception::throw_message(ctx, "SgRoot has no prototype"))?;
    if let Some(existing) = prototype.get::<_, Option<Function>>(ROOT_BUILDER_KEY)? {
        return Ok(existing);
    }
    let (module, done) =
        Module::declare(ctx.clone(), "codemod-internal:builders", builders_js())?.eval()?;
    done.finish::<Value>()?;
    let create: Function = module.get("createRootBuilder")?;
    let made: Function = create.call((
        Function::new(ctx.clone(), parse_text)?,
        Function::new(ctx.clone(), table)?,
    ))?;
    // Not enumerable, writable or configurable: kept out of sight.
    prototype.prop(ROOT_BUILDER_KEY, Property::from(made.clone()))?;
    Ok(made)
}

/// `root.builder`: `this_root` is the root object itself, so each root's
/// builders are made once.
pub(crate) fn builder_for<'js>(
    ctx: &Ctx<'js>,
    this_root: Value<'js>,
    language: String,
) -> Result<Value<'js>> {
    root_builder(ctx)?.call((this_root, language))
}

#[cfg(all(test, feature = "native"))]
mod tests {
    use rquickjs::loader::{BuiltinResolver, ModuleLoader};
    use rquickjs::{CatchResultExt, Context, Module, Object, Runtime};

    /// `builders.test.ts`, in a runtime that has only `codemod:ast-grep`.
    #[test]
    fn builders_test_file_passes() {
        let runtime = Runtime::new().unwrap();
        runtime.set_loader(
            BuiltinResolver::default().with_module("codemod:ast-grep"),
            ModuleLoader::default().with_module("codemod:ast-grep", crate::AstGrepModule),
        );
        let context = Context::full(&runtime).unwrap();
        let code = crate::utils::transpiler::transpile(
            include_str!("builders.test.ts").to_string(),
            "builders.test.ts".to_string(),
        )
        .unwrap();
        context.with(|ctx| {
            let tables = Object::new(ctx.clone()).unwrap();
            for language in [
                "javascript",
                "typescript",
                "tsx",
                "python",
                "go",
                "rust",
                "java",
                "ruby",
            ] {
                tables
                    .set(language, super::table(language.to_string()).unwrap())
                    .unwrap();
            }
            ctx.globals().set("__builderTables", tables).unwrap();
            let result = Module::evaluate(ctx.clone(), "builders.test.ts", code)
                .and_then(|done| done.finish::<()>())
                .catch(&ctx);
            if let Err(error) = result {
                panic!("{error}");
            }
        });
    }
}
