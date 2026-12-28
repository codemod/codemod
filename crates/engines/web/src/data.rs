//! Files that are part of the program, which Blood cannot put into one
//! itself: what tree-sitter's grammars say about the languages that the page
//! has, for the node builders (`root.builder`), and the JavaScript of the
//! program's own modules, with its types.

type Files = &'static [(&'static str, &'static str)];

macro_rules! tables {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!(
            "../../../codemod-sandbox/src/ast_grep/builders/tables/", $name, ".json"
        )))),*]
    };
}

const TABLES: Files = tables![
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
];

macro_rules! scripts {
    ($($directory:literal { $($file:literal),* $(,)? })*) => {
        &[$($(($file, include_str!(concat!("../../../", $directory, "/", $file, ".ts")))),*),*]
    };
}

const SCRIPTS: Files = scripts! {
    "../blood/playground/js" { "ast_grep", "capabilities", "console", "engine", "setup" }
    "../blood/sandbox/js" { "arguments", "later", "nodes" }
    "codemod-sandbox/src/ast_grep/builders" { "builders" }
};

fn find(files: Files, name: &str) -> Option<&'static str> {
    let (_, text) = files.iter().find(|(of, _)| *of == name)?;
    Some(text)
}

/// What the builders of a language are made from, as JSON.
pub(crate) fn table(language: &str) -> Option<&'static str> {
    find(TABLES, language)
}

pub(crate) fn script(name: &str) -> Option<&'static str> {
    find(SCRIPTS, name)
}
