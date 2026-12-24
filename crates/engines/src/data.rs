//! Files that are part of the program, which Blood cannot put into one itself:
//!
//! - what tree-sitter's grammars say about their languages, for the node
//!   builders (`root.builder`) and `codemod/ast-edit`; `cargo xtask grammars`
//!   and `scripts/generate-builders.mts` write these;
//! - the JavaScript of the program's own modules, which Blood's package
//!   `sandbox` puts together.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use crate::language::Lang;
use ast_grep_core::Language;

use crate::lock;

macro_rules! files {
    ($directory:literal, $($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../../codemod-sandbox/src/", $directory, "/", $name, ".json")))),*]
    };
}

const BUILDERS: Files = files![
    "ast_grep/builders/tables",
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
    "markdown",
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

const GRAMMARS: Files = files![
    "ast_edit/grammars",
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

macro_rules! scripts {
    ($($directory:literal { $($file:literal),* $(,)? })*) => {
        &[$($(($file, include_str!(concat!($directory, "/", $file)))),*),*]
    };
}

const SCRIPTS: &[(&str, &str)] = scripts! {
    "../../../blood/sandbox/js" {
        "arguments.ts", "ast_edit.ts", "ast_grep.ts", "body.ts", "compat_nodes.ts", "console.ts",
        "crawl.ts", "curated_fs.ts", "curated_fs_promises.ts", "files.ts", "fs_compat.js",
        "fs_compat_host.ts", "fs_promises.js", "join.ts", "keys.ts", "later.ts", "llm.ts",
        "lookup.ts", "nodes.ts", "returned.ts", "runtime.ts", "script.ts", "selector.ts",
        "semantic.ts", "step.ts", "step_globals.ts", "transform.ts",
    }
};

/// Those that the Rust CLI and the npm package have too.
const SHARED: &[(&str, &str)] = scripts! {
    "../../codemod-sandbox/src/ast_grep/builders" { "builders.ts" }
    "../../codemod-sandbox/src/ast_edit" { "ast_edit.ts" }
    "../../workflow/src/js" {
        "ai.ts", "ask.ts", "ast_grep.ts", "body_globals.ts", "callback_globals.ts",
        "callback_prelude.ts", "child_process.ts", "dependencies.ts", "deps.ts", "git.ts", "isolate_ai.ts",
        "isolate_git.ts", "isolate_workflow.ts", "jssg_compat.ts", "orchestrator.ts",
        "path.js", "semver.ts", "v1.ts", "workflow.ts", "yaml_steps.ts",
    }
};

/// A file by its name: of a kind of JSON the one of a language, and of
/// scripts what they are without types. Besides, the language of a path.
pub(crate) fn find(kind: &str, name: &str) -> Option<Cow<'static, str>> {
    let json = |files: Files| {
        let (_, text) = files.iter().find(|(of, _)| *of == name)?;
        Some(Cow::Borrowed(*text))
    };
    match kind {
        "builders" => json(BUILDERS),
        "grammar" => json(GRAMMARS),
        "build" if name == "architecture" => Some(Cow::Borrowed(std::env::consts::ARCH)),
        "process" if name == "secret" => Some(Cow::Borrowed(&SECRET)),
        "process" if name == "arguments" => {
            let all = std::env::args_os().map(|arg| arg.to_string_lossy().into_owned());
            serde_json::to_string(&all.collect::<Vec<_>>())
                .ok()
                .map(Cow::Owned)
        }
        // Blood has the environment for its main task only.
        "variable" => std::env::var(name).ok().map(Cow::Owned),
        "language" => Lang::from_path(name).map(|found| Cow::Owned(found.to_string())),
        "script" => script(SCRIPTS, name).map(Cow::Borrowed),
        "shared" => script(SHARED, name).map(Cow::Borrowed),
        // With its types and comments.
        "shared-source" => json(SHARED),
        _ => None,
    }
}

/// New in every process, for what no other program may be able to guess.
static SECRET: LazyLock<String> = LazyLock::new(|| uuid::Uuid::new_v4().simple().to_string());

type Files = &'static [(&'static str, &'static str)];

/// Types are taken off once in a process. A file that cannot be read is an
/// error in this library, which every test that runs it shows.
fn script(files: Files, name: &str) -> Option<&'static str> {
    static STRIPPED: LazyLock<Mutex<HashMap<usize, &'static str>>> = LazyLock::new(Mutex::default);
    let (_, text) = files.iter().find(|(file, _)| *file == name)?;
    if !name.ends_with(".ts") {
        return Some(text);
    }
    let mut stripped = lock(&STRIPPED);
    let made = stripped.entry(text.as_ptr() as usize).or_insert_with(|| {
        let (code, _) = crate::script::strip(name, text, true)
            .unwrap_or_else(|error| panic!("{name} is not valid: {error:?}"));
        code.leak()
    });
    Some(made)
}
