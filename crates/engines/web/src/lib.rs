//! What the Blood port of the playground (`blood/playground`) still needs
//! from Rust, as a C library for WebAssembly: ast-grep, QuickJS and oxc.
//!
//! A message is a line of JSON, and after its line break whatever bytes the
//! call is about. A call takes one and gives back the handle of another: the
//! caller asks for its size, then takes it into memory of its own.
//!
//! The parsers are web-tree-sitter's, which is JavaScript: this library asks
//! the page for syntax trees (`page`).

mod answers;
mod data;
mod js;
mod language;
// The same as in the library of the CLI.
#[path = "../../src/matcher.rs"]
mod matcher;
mod page;
mod rules;
mod script;
mod tree;

use answers::{answer, bytes};

/// Give the library the languages that there are: `[[name, expando], ...]`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_languages(data: *const u8, len: usize) {
    language::set_languages(bytes(data, len));
}

/// The page has another parser, whose names are these: `language::Names`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_parser(data: *const u8, len: usize) {
    language::set_parser(bytes(data, len));
}

/// 0 before there is a parser.
#[no_mangle]
pub extern "C" fn codemod_web_has_parser() -> u64 {
    language::has_parser().into()
}

/// The syntax tree of a text; see `tree::describe`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_tree(data: *const u8, len: usize) -> u64 {
    answer(tree::describe(bytes(data, len)))
}

/// A pattern as ast-grep reads it, and the node of a text that it matches;
/// see `rules::Pattern`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_pattern(data: *const u8, len: usize) -> u64 {
    answer(rules::pattern(bytes(data, len)))
}

/// What ast-grep rules match in a text; see `rules::Scan`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_scan(data: *const u8, len: usize) -> u64 {
    answer(rules::scan(bytes(data, len)))
}

/// TypeScript as oxc reads it; see `script::tree`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_script(data: *const u8, len: usize) -> u64 {
    answer(script::tree(bytes(data, len)))
}

/// The JavaScript of one of the program's modules, with its types; nothing
/// for a name that is none.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_module(data: *const u8, len: usize) -> u64 {
    let name = std::str::from_utf8(bytes(data, len)).unwrap_or_default();
    let text = data::script(name).unwrap_or_default();
    answer(answers::message(&serde_json::json!({}), text.as_bytes()))
}
