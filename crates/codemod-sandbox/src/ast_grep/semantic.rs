//! The `codemod/semantic` runtime module (experimental): the analyses over
//! the target (`symbols`, `dataflow`, `callGraph`, `types`, `entryPoints`,
//! `lookup`, `join`, `crawl`, from `analysis.rs`) and the queries on one node
//! or file (`mutations`, `resolveExport`, `publicSpecifiers`,
//! `hasTopLevelEffects`), which take the node or root as their first argument.
//!
//! Native only: the analyses need the semantic provider, which the
//! WebAssembly build has none of.

use rquickjs::module::{Declarations, Exports, ModuleDef};
use rquickjs::prelude::Opt;
use rquickjs::{Class, Ctx, Exception, Function, Object, Result, Value};

use super::analysis;
use super::sg_node::{SgNodeRjs, SgRootRjs};

/// What `codemod/semantic` exports, beside `default`.
pub(crate) const SEMANTIC_EXPORTS: &[&str] = &[
    "callGraph",
    "dataflow",
    "symbols",
    "types",
    "entryPoints",
    "lookup",
    "join",
    "crawl",
    "mutations",
    "resolveExport",
    "publicSpecifiers",
    "hasTopLevelEffects",
];

/// The `codemod/semantic` runtime module.
pub struct SemanticModule;

impl ModuleDef for SemanticModule {
    fn declare(declare: &Declarations) -> Result<()> {
        for name in SEMANTIC_EXPORTS {
            declare.declare(*name)?;
        }
        declare.declare("default")?;
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        let default = module_object(ctx)?;
        for name in SEMANTIC_EXPORTS {
            exports.export(*name, default.get::<_, Function>(*name)?)?;
        }
        exports.export("default", default)?;
        Ok(())
    }
}

/// The module's functions on one object, as its `default` export has them;
/// also what the semantic bridge (`bridge.rs`) calls.
pub(crate) fn module_object<'js>(ctx: &Ctx<'js>) -> Result<Object<'js>> {
    let default = Object::new(ctx.clone())?;
    Class::<analysis::Lookup>::define(&default)?;
    let functions: [(&str, Function); 12] = [
        (
            "callGraph",
            Function::new(ctx.clone(), analysis::call_graph_rjs)?,
        ),
        (
            "dataflow",
            Function::new(ctx.clone(), analysis::dataflow_rjs)?,
        ),
        (
            "symbols",
            Function::new(ctx.clone(), analysis::symbols_rjs)?,
        ),
        ("types", Function::new(ctx.clone(), analysis::types_rjs)?),
        (
            "entryPoints",
            Function::new(ctx.clone(), analysis::entry_points_rjs)?,
        ),
        ("lookup", Function::new(ctx.clone(), analysis::lookup_rjs)?),
        ("join", Function::new(ctx.clone(), analysis::join_rjs)?),
        ("crawl", Function::new(ctx.clone(), analysis::crawl_rjs)?),
        ("mutations", Function::new(ctx.clone(), mutations)?),
        ("resolveExport", Function::new(ctx.clone(), resolve_export)?),
        (
            "publicSpecifiers",
            Function::new(ctx.clone(), public_specifiers)?,
        ),
        (
            "hasTopLevelEffects",
            Function::new(ctx.clone(), has_top_level_effects)?,
        ),
    ];
    for (name, function) in functions {
        default.set(name, function.with_name(name)?)?;
    }
    Ok(default)
}

/// The node a node query was given, or a TypeError saying what it takes.
fn node_argument<'js>(ctx: &Ctx<'js>, value: &Value<'js>, call: &str) -> Result<SgNodeRjs<'js>> {
    match Class::<SgNodeRjs>::from_value(value) {
        Ok(node) => Ok(node.borrow().clone()),
        Err(_) => Err(Exception::throw_type(
            ctx,
            &format!("{call} expects an SgNode first (for a flow step or a lookup edge, pass its `.node`)"),
        )),
    }
}

/// The root a file query was given: an SgRoot, or the root of an SgNode.
fn root_argument<'js>(ctx: &Ctx<'js>, value: &Value<'js>, call: &str) -> Result<SgRootRjs<'js>> {
    if let Ok(root) = Class::<SgRootRjs>::from_value(value) {
        return Ok(root.borrow().clone());
    }
    if let Ok(node) = Class::<SgNodeRjs>::from_value(value) {
        return node.borrow().get_root(ctx.clone());
    }
    Err(Exception::throw_type(
        ctx,
        &format!("{call} expects an SgRoot (from parse()) or a node in one first"),
    ))
}

/// `mutations(node, options)`: places that change the variable at `node`.
fn mutations<'js>(ctx: Ctx<'js>, node: Value<'js>, options: Opt<Value<'js>>) -> Result<Value<'js>> {
    node_argument(&ctx, &node, "mutations(node, options)")?.mutations(ctx, options)
}

/// `resolveExport(root, module, name)`: what export `name` of `module` lands on.
fn resolve_export<'js>(
    ctx: Ctx<'js>,
    root: Value<'js>,
    module: String,
    name: String,
) -> Result<Value<'js>> {
    root_argument(&ctx, &root, "resolveExport(root, module, name)")?
        .resolve_export(ctx, module, name)
}

/// `publicSpecifiers(root)`: the specifiers other packages import the file with.
fn public_specifiers<'js>(ctx: Ctx<'js>, root: Value<'js>) -> Result<Vec<String>> {
    root_argument(&ctx, &root, "publicSpecifiers(root)")?.public_specifiers(ctx)
}

/// `hasTopLevelEffects(root)`: whether importing the file runs code.
fn has_top_level_effects<'js>(ctx: Ctx<'js>, root: Value<'js>) -> Result<bool> {
    root_argument(&ctx, &root, "hasTopLevelEffects(root)")?.has_top_level_effects(ctx)
}
