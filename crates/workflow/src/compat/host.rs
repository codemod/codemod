//! `__codemodUpgradeHost` in step and callback isolates, for the internal
//! upgrade helpers in `codemod/compat` (js/jssg_compat.ts). It reads
//! through the same files `codemod/files` does, so it sees what earlier
//! steps changed and nothing outside the target.

use std::rc::Rc;

use codemod_sandbox::sandbox::engine::target_files::TargetFiles;
use codemod_sandbox::sandbox::engine::PendingFiles;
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
    ctx.globals().set("__codemodUpgradeHost", host)
}
