#[cfg(feature = "native")]
mod ast_edit;
mod ast_grep;
pub mod capabilities;
/// The codemod runtime modules and how code names them.
pub use codemod_llrt_capabilities::codemod_modules;
pub mod llm;
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
mod plugins;
pub mod sandbox;
pub mod utils;
/// Codemod 1.x's `codemod:metrics`, in 2.1 compatibility mode only.
#[cfg(feature = "native")]
pub mod v1_metrics;

#[cfg(feature = "native")]
pub use ast_edit::AstEditModule;
#[cfg(feature = "native")]
pub use ast_grep::check::new_syntax_error;
pub use ast_grep::compat::ApiCompat;
/// Codemod 2.1 compatibility mode (see `ast_grep/compat.rs`).
pub mod api_compat {
    pub use crate::ast_grep::compat::{install, of, ApiCompat};
}
/// `codemod/semantic` for hosts that bind the ast-grep API themselves.
#[cfg(feature = "native")]
pub use ast_grep::bridge::SemanticBridge;
#[cfg(feature = "native")]
pub use ast_grep::semantic::SemanticModule;
/// `commitChanges()` from `codemod/workflow` and what it keeps for the host.
#[cfg(feature = "native")]
pub mod commit {
    pub use crate::ast_grep::commit::{install, CommitSink, Committed};
    pub use crate::ast_grep::splice::{apply_resolved, Resolved};
}
#[cfg(feature = "native")]
pub use ast_grep::{
    scan_file_with_combined_scan, scan_pass, scan_pass_as, scan_rules_as,
    scan_text_with_combined_scan, with_combined_scan, with_combined_scan_of, AstGrepModule,
    DefaultParseLanguage, LanguageScan, MatchOutcome, ParseSemanticProvider, RuleMatch, RulePass,
    ScanPass, SyntaxErrorFiles,
};
/// What hosts that bind the ast-grep API themselves (the Node.js addon)
/// share with this one.
#[cfg(feature = "native")]
pub mod matchers {
    pub use crate::ast_grep::sg_node::{splice_edits, splice_edits_with};
    pub use crate::ast_grep::utils::{json_matcher, JsMatcherRjs as Matcher};
}
#[cfg(feature = "native")]
pub use language_core::SemanticProvider;
#[cfg(feature = "native")]
pub use sandbox::engine::codemod_lang::CodemodLang;
#[cfg(feature = "jssg-in-memory")]
pub use sandbox::engine::curated_fs::FileFetcher;
#[cfg(feature = "native")]
pub use sandbox::engine::heap::HeapBudget;
#[cfg(feature = "native")]
pub use sandbox::engine::worker::{Worker, WorkerOptions};
#[cfg(feature = "jssg-in-memory")]
pub use sandbox::engine::{
    execute_codemod_sync, CodemodOutput, ExecutionResult, FsSandbox, InMemoryExecutionOptions,
    ProcessSandbox,
};
#[cfg(feature = "jssg-in-memory")]
pub use sandbox::resolvers::{InMemoryLoader, InMemoryResolver};
