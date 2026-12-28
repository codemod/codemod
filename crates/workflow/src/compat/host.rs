//! `__codemodUpgradeHost` in step and callback isolates, for the internal
//! upgrade helpers in `codemod/compat` (js/jssg_compat.ts). It reads
//! through the same files `codemod/files` does, so it sees what earlier
//! steps changed and nothing outside the target.

use std::path::Path;
use std::rc::Rc;

use codemod_sandbox::sandbox::engine::target_files::TargetFiles;
use codemod_sandbox::sandbox::engine::PendingFiles;
use oxc::allocator::Allocator;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::{GetSpan, SourceType};
use rquickjs::prelude::List;
use rquickjs::{Ctx, Exception, Function, Object};

use super::plan::plan_upgrade;
use super::reader::Target;

pub(crate) fn install(
    ctx: &Ctx<'_>,
    target: std::path::PathBuf,
    pending: Option<PendingFiles>,
) -> rquickjs::Result<()> {
    let files = TargetFiles::new(target, pending.unwrap_or_default());
    let host = Object::new(ctx.clone())?;
    host.set(
        "plan",
        Function::new(ctx.clone(), move |ctx: Ctx<'_>, path: String| {
            let root = files.root().to_path_buf();
            let reader = Rc::new(Target(files.clone()));
            plan_upgrade(reader, &root, &path)
                .map(|mut plan| {
                    if plan.problems.is_empty() {
                        let checked = super::load_check::check(&root, &plan);
                        plan.notes.extend(checked.notes);
                        plan.problems = checked.problems;
                        if !plan.problems.is_empty() {
                            plan.blocked();
                        }
                    }
                    plan
                })
                .and_then(|plan| serde_json::to_string(&plan).map_err(|e| e.to_string()))
                .map_err(|e| Exception::throw_message(&ctx, &e))
        })?,
    )?;
    host.set(
        "manifestUsesCurrentEngine",
        Function::new(ctx.clone(), |text: String| {
            crate::api_compat::manifest_uses_current_engine(&text)
        })?,
    )?;
    host.set(
        "bindingOffsets",
        Function::new(ctx.clone(), |path: String, text: String| {
            binding_offsets(Path::new(&path), &text)
        })?,
    )?;
    ctx.globals().set("__codemodUpgradeHost", host)
}

/// Each JS/TS local binding's declaration byte offset and the byte offsets
/// of its references. Names cannot identify a binding across lexical scopes.
type BindingOffsets = List<(Vec<u32>, Vec<u32>)>;

fn binding_offsets(path: &Path, text: &str) -> Vec<BindingOffsets> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let parsed = Parser::new(&allocator, text, source_type).parse();
    if !parsed.errors.is_empty() {
        return Vec::new();
    }
    let built = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .build(&parsed.program);
    if !built.errors.is_empty() {
        return Vec::new();
    }
    let semantic = built.semantic;
    let scoping = semantic.scoping();
    scoping
        .symbol_ids()
        // Multiple declarations (for example repeated `var` declarations)
        // cannot be traced from a single initializer.
        .filter(|symbol| scoping.symbol_redeclarations(*symbol).is_empty())
        .map(|symbol| {
            let mut offsets = vec![scoping.symbol_span(symbol).start];
            let mut writes = Vec::new();
            for reference in scoping.get_resolved_references(symbol) {
                let offset = semantic.nodes().get_node(reference.node_id()).span().start;
                offsets.push(offset);
                if reference.is_write() {
                    writes.push(offset);
                }
            }
            List((offsets, writes))
        })
        .collect()
}
