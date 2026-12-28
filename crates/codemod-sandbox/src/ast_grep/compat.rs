//! Codemod 2.1 compatibility mode: what a package written before 2.2 gets
//! (one without `engine: "2.2"` in its codemod.yaml, a workflow.yaml
//! package, a transform `jssg run` finds no codemod.yaml for). The host
//! decides and switches a context to it with [`install`] before any code
//! runs. In it, as in 2.1:
//!
//! - of two `commitEdits` edits that overlap the first wins (2.2 throws);
//! - `commitEdits` takes edits made on any tree;
//! - writes and returned text aren't checked for new syntax errors;
//! - nodes have `definition()` and `references()`, with 2.1's results,
//!   answered by the provider calls `symbols(lang)` makes. `references()`
//!   stays in the node's file unless the step asked for workspace analysis;
//! - `root.write()` hands the provider the new text, so later lookups in the
//!   step see it (2.2 answers about the step's start instead);
//! - modules resolve as in 2.1, without `./a.js` → `a.ts` (the host builds
//!   the provider with `SemanticConfig::with_2_1_resolution`).

use rquickjs::{Ctx, Result};

/// A context in 2.1 compatibility mode. `workspace`: the step asked for
/// semantic analysis of the workspace; otherwise `references()` answers
/// for the node's own file, as 2.1's file scope did. `root`: the step's
/// `semanticAnalysis.root`, as an absolute directory: 2.1 analyzed only the
/// files under it, so a definition outside it was not followed.
///
/// `metrics`: where codemod 1.x's `codemod:metrics` (which compatibility
/// mode gives transforms again, see `crate::v1_metrics`) counts, shared by
/// the files the host groups; `None`: a context of the run's own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApiCompat {
    pub workspace: bool,
    pub root: Option<std::path::PathBuf>,
    #[cfg(feature = "native")]
    pub metrics: Option<crate::v1_metrics::MetricsContext>,
}

unsafe impl<'js> rquickjs::JsLifetime<'js> for ApiCompat {
    type Changed<'to> = ApiCompat;
}

/// The context's compatibility mode, if it is in one.
pub fn of(ctx: &Ctx<'_>) -> Option<ApiCompat> {
    ctx.userdata::<ApiCompat>().map(|compat| compat.clone())
}

/// Keep 2.1 symbol answers even when a provider is shared by different contexts.
#[cfg(feature = "native")]
pub(crate) fn symbol_query<T>(ctx: &Ctx<'_>, query: impl FnOnce() -> T) -> T {
    if of(ctx).is_some() {
        language_python::with_2_1_symbols(query)
    } else {
        query()
    }
}

/// Switch `ctx` to 2.1 compatibility mode. Call it before the codemod's
/// code runs.
pub fn install(ctx: &Ctx<'_>, compat: ApiCompat) -> Result<()> {
    ctx.store_userdata(compat).map_err(|e| {
        rquickjs::Error::new_from_js_message("userdata", "ApiCompat", format!("{e:?}"))
    })?;
    #[cfg(feature = "native")]
    node_methods(ctx)?;
    Ok(())
}

/// 2.1's `node.definition(options)` and `node.references()`, on the SgNode
/// prototype of this context only: 2.2's API doesn't have them.
#[cfg(feature = "native")]
fn node_methods(ctx: &Ctx<'_>) -> Result<()> {
    use super::sg_node::SgNodeRjs;
    use rquickjs::class::Class;
    use rquickjs::Function;

    let Some(prototype) = Class::<SgNodeRjs>::prototype(ctx)? else {
        return Ok(());
    };
    let definition = Function::new(ctx.clone(), definition)?.with_name("definition")?;
    let references = Function::new(ctx.clone(), references)?.with_name("references")?;
    prototype.set("definition", definition)?;
    prototype.set("references", references)?;
    Ok(())
}

/// `node.definition(options)`: 2.1's `{ node, root, kind }`, or null.
#[cfg(feature = "native")]
fn definition<'js>(
    ctx: Ctx<'js>,
    this: rquickjs::function::This<rquickjs::Class<'js, super::sg_node::SgNodeRjs<'js>>>,
    options: rquickjs::function::Opt<rquickjs::Object<'js>>,
) -> Result<rquickjs::Value<'js>> {
    let node = this.0.borrow();
    let root = of(&ctx).and_then(|compat| compat.root);
    let found = node.find_definition(
        ctx.clone(),
        rquickjs::function::Opt(options.0.clone()),
        false,
    )?;
    let found = match root {
        // Outside `semanticAnalysis.root`, 2.1 had not analyzed the file: it
        // answered as for an import it could not follow.
        Some(root) if lands_outside(&found, &root)? => {
            let local = rquickjs::Object::new(ctx.clone())?;
            if let Some(options) = &options.0 {
                for key in options.keys::<String>() {
                    let key = key?;
                    local.set(&key, options.get::<_, rquickjs::Value>(&key)?)?;
                }
            }
            local.set("resolveExternal", false)?;
            local.set("follow", false)?;
            let fallback =
                node.find_definition(ctx.clone(), rquickjs::function::Opt(Some(local)), false)?;
            if lands_outside(&fallback, &root)? {
                rquickjs::Value::new_null(ctx.clone())
            } else {
                fallback
            }
        }
        _ => found,
    };
    node.python_2_1_definition(&ctx, found)
}

/// Whether a `{ node, root, kind }` definition is in a file outside `dir`.
#[cfg(feature = "native")]
fn lands_outside(found: &rquickjs::Value<'_>, dir: &std::path::Path) -> Result<bool> {
    use rquickjs::Class;
    let Some(found) = found.as_object() else {
        return Ok(false);
    };
    let Some(root) = found.get::<_, Option<Class<super::sg_node::SgRootRjs>>>("root")? else {
        return Ok(false);
    };
    let file = std::path::PathBuf::from(root.borrow().inner.canonical_filename());
    Ok(!file.starts_with(dir))
}

/// `node.references()`: 2.1's `[{ root, nodes }]`, one entry per file.
#[cfg(feature = "native")]
fn references<'js>(
    ctx: Ctx<'js>,
    this: rquickjs::function::This<rquickjs::Class<'js, super::sg_node::SgNodeRjs<'js>>>,
) -> Result<rquickjs::Value<'js>> {
    use rquickjs::{Class, Object};
    let node = this.0.borrow();
    let found = node.find_references(ctx.clone(), false)?;
    let compat = of(&ctx).unwrap_or_default();
    if compat.workspace && compat.root.is_none() {
        return Ok(found);
    }
    // File scope: the node's own file only. Under `semanticAnalysis.root`:
    // the files under it, as 2.1 analyzed only those. The node's own file's
    // entry has the node's own root, and is always kept.
    let Some(files) = found.as_array() else {
        return Ok(found);
    };
    let kept = rquickjs::Array::new(ctx.clone())?;
    for file in files.iter::<Object>() {
        let file = file?;
        let root: Class<'js, super::sg_node::SgRootRjs<'js>> = file.get("root")?;
        let same = std::sync::Arc::ptr_eq(&root.borrow().inner, &node.root);
        let under_root = compat.workspace
            && compat.root.as_ref().is_some_and(|dir| {
                std::path::Path::new(&root.borrow().inner.canonical_filename()).starts_with(dir)
            });
        if same || under_root {
            kept.set(kept.len(), file)?;
        }
    }
    Ok(kept.into_value())
}
