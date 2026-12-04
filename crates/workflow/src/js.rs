//! The engine's own JavaScript.
//!
//! It is written in TypeScript (`js/*.ts`) that only needs its types
//! removed, which happens here the first time each file is used, so building
//! the engine needs nothing but cargo. The types are checked by
//! `pnpm --filter codemod typecheck`; the npm package builds its copy of the
//! orchestrator from the same source with `tsc`.

use std::sync::OnceLock;

use sha2::{Digest, Sha256};

const ORCHESTRATOR_TS: &str = include_str!("js/orchestrator.ts");

/// Appended by the build to every extracted callback, which then strips the
/// types of the whole module.
pub(crate) const CALLBACK_PRELUDE_TS: &str = include_str!("js/callback_prelude.ts");

/// These files are part of the engine: one that cannot be stripped is a bug
/// in the engine, which every test that runs a workflow would show.
fn stripped(file: &str, source: &str) -> String {
    crate::build::strip_types(file, source, true)
        .unwrap_or_else(|error| panic!("the engine's {file} is not valid: {error}"))
}

macro_rules! javascript {
    ($(#[$doc:meta])* $visibility:vis fn $name:ident = $source:expr, $file:literal) => {
        $(#[$doc])*
        $visibility fn $name() -> &'static str {
            static JS: OnceLock<String> = OnceLock::new();
            JS.get_or_init(|| stripped($file, $source))
        }
    };
}

javascript! {
    /// The orchestrator shared with the Node.js host: `step()`, replay and
    /// the task builders.
    pub fn orchestrator = ORCHESTRATOR_TS, "orchestrator.ts"
}
javascript! {
    /// `codemod/workflow` in the workflow body: the orchestrator bound to
    /// the host the engine installs.
    pub(crate) fn workflow_module = include_str!("js/workflow.ts"), "workflow.ts"
}
javascript! {
    /// `codemod/deps` in the workflow body: `dependencyGraph`, and `dependencies`,
    /// `registry` and `semver` outside steps (as errors).
    pub(crate) fn deps_module = include_str!("js/deps.ts"), "deps.ts"
}
javascript! {
    /// `codemod/ast-grep` in the workflow body and TypeScript workflows'
    /// isolates: the native module, and `astGrep` from the orchestrator.
    pub(crate) fn ast_grep_module = include_str!("js/ast_grep.ts"), "ast_grep.ts"
}
javascript! {
    /// `codemod/semantic` in the workflow body: the native module, and
    /// `languageServer` from the orchestrator.
    pub(crate) fn semantic_module = include_str!("js/semantic.ts"), "semantic.ts"
}
javascript! {
    /// `codemod/semantic` in TypeScript workflows' isolates: the native
    /// module, and `languageServer` as an error (it starts steps).
    pub(crate) fn isolate_semantic_module = include_str!("js/isolate_semantic.ts"), "isolate_semantic.ts"
}
javascript! {
    /// `codemod/git` in the workflow body: `branch`, `commit` and
    /// `pullRequest`.
    pub(crate) fn git_module = include_str!("js/git.ts"), "git.ts"
}
javascript! {
    /// `codemod/git` in isolates, for files steps and callbacks import: its
    /// functions as errors.
    pub(crate) fn isolate_git_module = include_str!("js/isolate_git.ts"), "isolate_git.ts"
}
javascript! {
    /// `codemod-internal:ask` in the workflow body and isolates: the question
    /// builders, and `ask()`, which asks through `__assessHost` where the
    /// step installed one. Both forms of `codemod/ai` re-export it.
    pub(crate) fn ask_module = include_str!("js/ask.ts"), "ask.ts"
}
javascript! {
    /// `codemod/ai` in the workflow body: `agent` from the orchestrator, and
    /// `ask` with its question builders.
    pub(crate) fn ai_module = include_str!("js/ai.ts"), "ai.ts"
}
javascript! {
    /// `codemod/ai` in isolates: `ask` and its question builders, and `agent`
    /// as an error.
    pub(crate) fn isolate_ai_module = include_str!("js/isolate_ai.ts"), "isolate_ai.ts"
}
javascript! {
    /// `codemod-internal:yaml-steps` in the body of a workflow.yaml run:
    /// `installSkill`, for the translation of `install-skill` steps.
    pub(crate) fn yaml_steps_module = include_str!("js/yaml_steps.ts"), "yaml_steps.ts"
}
javascript! {
    /// `codemod-internal:semver`: `semver` for the body and isolates.
    pub(crate) fn semver_module = include_str!("js/semver.ts"), "semver.ts"
}
javascript! {
    /// `codemod/deps` in isolates, also as `codemod-internal:dependencies`:
    /// `dependencies()`, `registry`, `semver` and the graph.
    pub(crate) fn dependencies_module = include_str!("js/dependencies.ts"), "dependencies.ts"
}
javascript! {
    /// `codemod/workflow` in isolates, for files steps and callbacks import:
    /// the body-only functions as errors.
    pub(crate) fn isolate_workflow_module = include_str!("js/isolate_workflow.ts"), "isolate_workflow.ts"
}
javascript! {
    /// `codemod/compat` (also `codemod-internal:jssg-compat`) in isolates: a
    /// 1.x jssg transform module run from a `forEachFile` callback, for the
    /// YAML translation.
    pub(crate) fn jssg_compat_module = include_str!("js/jssg_compat.ts"), "jssg_compat.ts"
}
javascript! {
    /// Globals of steps' and callbacks' isolates: the network, timers and
    /// environment changes as errors naming the step to use instead.
    pub(crate) fn callback_globals_module = include_str!("js/callback_globals.ts"), "callback_globals.ts"
}
javascript! {
    /// `child_process` in isolates: its functions as errors naming `shell()`.
    pub(crate) fn child_process_module = include_str!("js/child_process.ts"), "child_process.ts"
}
javascript! {
    /// `codemod-internal:v1` in isolates of workflow.yaml runs: the codemod
    /// 1.x transform APIs 2.0 removed (`codemod:metrics`, and
    /// `codemod:workflow`'s state functions).
    pub(crate) fn v1_module = include_str!("js/v1.ts"), "v1.ts"
}
javascript! {
    /// Replay-safe globals of the workflow body; a script, not a module.
    pub(crate) fn body_globals = include_str!("js/body_globals.ts"), "body_globals.ts"
}

/// Identifies the orchestrator's source. The npm package records the same
/// value when it is built, so it can tell an addon built from another
/// version of the orchestrator. Line endings do not count: the two may be
/// built from checkouts that differ in them.
pub fn orchestrator_version() -> String {
    let digest = Sha256::digest(ORCHESTRATOR_TS.replace('\r', "").as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_file_strips_to_javascript_without_types() {
        for js in [
            super::orchestrator(),
            super::workflow_module(),
            super::deps_module(),
            super::ast_grep_module(),
            super::body_globals(),
            super::semver_module(),
            super::dependencies_module(),
            super::isolate_workflow_module(),
            super::jssg_compat_module(),
            super::ask_module(),
            super::ai_module(),
            super::isolate_ai_module(),
            super::yaml_steps_module(),
            super::callback_globals_module(),
            super::child_process_module(),
            super::v1_module(),
        ] {
            assert!(!js.is_empty());
            assert!(!js.contains("interface "), "types are left in:\n{js}");
            assert!(!js.contains(": string"), "types are left in:\n{js}");
        }
        assert_eq!(super::orchestrator_version().len(), 64);
    }
}
