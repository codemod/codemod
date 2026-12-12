//! JavaScript/TypeScript semantic analysis provider using OXC.
//!
//! This crate provides semantic analysis capabilities for JavaScript and TypeScript
//! using the OXC toolchain (parser, semantic analyzer, and module resolver).
//!
//! # Features
//!
//! - Symbol definition lookup (go-to-definition)
//! - Reference finding (find-all-references)
//! - Type information extraction
//! - Two analysis modes: FileScope (single-file) and WorkspaceScope (workspace-wide)
//!
//! # Example
//!
//! ```no_run
//! use language_javascript::OxcSemanticProvider;
//! use language_core::{SemanticProvider, ByteRange, ProviderMode, DefinitionOptions};
//! use std::path::Path;
//!
//! // Create a file-scope provider for single-file analysis
//! let provider = OxcSemanticProvider::file_scope();
//!
//! // Or create a workspace-scope provider for workspace-wide analysis
//! // let provider = OxcSemanticProvider::workspace_scope(workspace_root);
//!
//! // Notify the provider about processed files to build the symbol cache
//! provider.notify_file_processed(
//!     Path::new("src/utils.ts"),
//!     "export function add(a: number, b: number): number { return a + b; }"
//! ).unwrap();
//!
//! // Query for definitions, references, etc.
//! let definition = provider.get_definition(
//!     Path::new("src/main.ts"),
//!     ByteRange::new(10, 13), // byte range of "add" reference
//!     DefinitionOptions::default()
//! ).unwrap();
//! ```

mod accurate;
#[cfg(test)]
mod bench;
mod cache;
#[cfg(test)]
mod corpus_metric;
mod dataflow;
mod error;
mod flow_query;
mod kept;
mod lightweight;
mod members;
mod oxc_adapter;
#[cfg(test)]
mod property_flow_tests;
mod provider;
mod ts_api;
mod vfs_fs;
mod workspace_packages;
#[cfg(test)]
mod wrapper_flow;

pub use accurate::WorkspaceWalker;
/// Drop the workspace analysis a provider kept for the next one (see
/// [`OxcSemanticProvider::keep_between_providers`]).
pub use kept::clear as clear_workspace_cache;

/// (providers that took a kept workspace analysis, files workspace analyses
/// parsed), counted over the process, for tests.
#[doc(hidden)]
pub fn kept_workspace_counters() -> (u64, u64) {
    use std::sync::atomic::Ordering;
    (
        kept::TAKEN.load(Ordering::SeqCst),
        accurate::PARSES.load(Ordering::SeqCst),
    )
}
pub use error::JsSemanticError;
pub use language_flow::query::at_call_site;
pub use provider::OxcSemanticProvider;

// Re-export core types for convenience
pub use language_core::{ByteRange, ProviderMode, SemanticProvider, SymbolKind, SymbolLocation};
