//! `codemod/ast-edit` (experimental): edits written as templates or built
//! from a grammar, which compose and keep their file's layout. The module is
//! TypeScript (`ast_edit.ts`) on top of `codemod/ast-grep`; this file loads it
//! and gives it the grammar data `cargo xtask grammars` writes.

use rquickjs::module::{Declarations, Exports, ModuleDef};
use rquickjs::{Ctx, Exception, Function, Module, Object, Result, Value};
use std::sync::OnceLock;

use crate::ast_grep::sg_node::SgNodeRjs;

/// What the module exports; `ast_edit.ts` must export each of them.
const EXPORTS: &[&str] = &[
    "code",
    "builders",
    "replace",
    "remove",
    "insertBefore",
    "insertAfter",
    "ensureImport",
    "freshName",
    "createFile",
    "moveFile",
    "deleteFile",
];

pub struct AstEditModule;

impl ModuleDef for AstEditModule {
    fn declare(declare: &Declarations) -> Result<()> {
        for name in EXPORTS {
            declare.declare(*name)?;
        }
        declare.declare("default")?;
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        let module = Module::declare(ctx.clone(), "codemod/ast-edit:impl", source())?;
        let (module, promise) = module.eval()?;
        promise.finish::<()>()?;
        let install: Function = module.get("install")?;
        let native = Object::new(ctx.clone())?;
        native.set("grammar", Function::new(ctx.clone(), grammar)?)?;
        native.set(
            "debug",
            Function::new(
                ctx.clone(),
                |message: String| log::debug!(target: "codemod/ast-edit", "{message}"),
            )?,
        )?;
        native.set(
            "language",
            Function::new(ctx.clone(), |node: SgNodeRjs| node.language_name())?,
        )?;
        // Which text a node was parsed from: edits must target that text,
        // and `root.edited()` is another.
        native.set(
            "rootId",
            Function::new(ctx.clone(), |node: SgNodeRjs| node.root.text_id() as f64)?,
        )?;
        let api: Object = install.call((native,))?;
        let default = Object::new(ctx.clone())?;
        for name in EXPORTS {
            let value: Value = api.get(*name)?;
            if value.is_undefined() {
                return Err(Exception::throw_message(
                    ctx,
                    &format!("codemod/ast-edit does not define {name}"),
                ));
            }
            default.set(*name, value.clone())?;
            exports.export(*name, value)?;
        }
        exports.export("default", default)?;
        Ok(())
    }
}

/// `ast_edit.ts` without its types, made the first time it's needed.
fn source() -> &'static str {
    static JS: OnceLock<String> = OnceLock::new();
    JS.get_or_init(|| {
        let bytes = crate::utils::transpiler::transpile(
            include_str!("ast_edit.ts").to_string(),
            "ast_edit.ts".to_string(),
        )
        .unwrap_or_else(|error| panic!("codemod/ast-edit's ast_edit.ts is not valid: {error}"));
        String::from_utf8(bytes).expect("stripping types keeps UTF-8")
    })
}

/// The grammar data of a built-in language, as JSON, or null for a language
/// loaded at runtime: those get templates without the kind check, and no
/// builders.
fn grammar(language: String) -> Option<&'static str> {
    let name = match language.to_ascii_lowercase().as_str() {
        "bash" | "sh" => "bash",
        "c" => "c",
        "cpp" | "c++" => "cpp",
        "csharp" | "c_sharp" | "c#" | "cs" => "csharp",
        "css" => "css",
        "dart" => "dart",
        "elixir" | "ex" => "elixir",
        "go" | "golang" => "go",
        "haskell" | "hs" => "haskell",
        "hcl" | "terraform" => "hcl",
        "html" => "html",
        "java" => "java",
        "javascript" | "js" | "jsx" => "javascript",
        "json" => "json",
        "kotlin" | "kt" => "kotlin",
        "lua" => "lua",
        "nix" => "nix",
        "php" => "php",
        "python" | "py" => "python",
        "ruby" | "rb" => "ruby",
        "rust" | "rs" => "rust",
        "scala" => "scala",
        "solidity" | "sol" => "solidity",
        "swift" => "swift",
        "tsx" => "tsx",
        "typescript" | "ts" => "typescript",
        "yaml" | "yml" => "yaml",
        _ => return None,
    };
    GRAMMARS
        .iter()
        .find(|(lang, _)| *lang == name)
        .map(|(_, json)| *json)
}

macro_rules! grammars {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("grammars/", $name, ".json")))),*]
    };
}

const GRAMMARS: &[(&str, &str)] = grammars![
    "bash",
    "c",
    "cpp",
    "csharp",
    "css",
    "dart",
    "elixir",
    "go",
    "haskell",
    "hcl",
    "html",
    "java",
    "javascript",
    "json",
    "kotlin",
    "lua",
    "nix",
    "php",
    "python",
    "ruby",
    "rust",
    "scala",
    "solidity",
    "swift",
    "tsx",
    "typescript",
    "yaml",
];

#[cfg(test)]
mod tests {
    #[test]
    fn the_module_source_strips() {
        assert!(super::source().contains("function install"));
    }
}
