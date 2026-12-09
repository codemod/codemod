//! The `codemod/ast-grep` API for Node: the engine's own `SgRoot` and
//! `SgNode` (`codemod-sandbox`'s `sg_node.rs`, written once with
//! `codemod-bind` and bound here for Node-API), and the functions only this
//! host has.
//!
//! Like `parse()` in a QuickJS `forEachFile` callback, roots parsed here have
//! no semantic provider: `definition()` returns `null` and `references()` an
//! empty array.

use ast_grep_core::Language;
use codemod_bind::napi::{export_class, export_function};
use codemod_bind::{Error, Result};
use codemod_sandbox::{CodemodLang, SgNode, SgRoot};
use napi::sys;

/// Parse `source` as `language`. `filename` is what `root.filename()`
/// returns; `relativeFilename` what `root.relativeFilename()` returns.
#[codemod_bind::function(name = "parse")]
pub fn parse(
    language: String,
    source: String,
    filename: Option<String>,
    relative_filename: Option<String>,
) -> Result<SgRoot> {
    SgRoot::with_filenames(&language, source, filename, relative_filename).map_err(Error::new)
}

/// The language of a file, from its extension.
#[codemod_bind::function(name = "languageFromPath")]
pub fn language_from_path(path: String) -> Option<String> {
    CodemodLang::from_path(path).map(|lang| lang.to_string())
}

/// Put the ast-grep API on the addon's exports.
///
/// # Safety
/// `env` is the module's environment, on this thread, and `exports` its
/// exports object.
pub(crate) unsafe fn export(env: sys::napi_env, exports: sys::napi_value) -> Result<()> {
    export_class::<SgRoot>(env, exports)?;
    export_class::<SgNode>(env, exports)?;
    export_function::<parse>(env, exports)?;
    export_function::<language_from_path>(env, exports)?;
    export_function::<codemod_sandbox::kind>(env, exports)?;
    Ok(())
}
