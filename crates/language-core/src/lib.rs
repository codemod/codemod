//! Core traits and types for semantic analysis providers.
//!
//! This crate provides the foundational abstractions for symbol indexing
//! and semantic analysis across different programming languages.

mod dataflow;
mod entry_points;
mod error;
pub mod filesystem;
mod modules;
mod noop;
mod provider;
mod snapshot;
mod types;

pub use dataflow::{
    CallEdgeKind, CallGraphDirection, CallGraphEntry, CallGraphFile, CallGraphOptions,
    CallGraphResult, Crossing, FileFlowSteps, FlowDirection, FlowEdgeKind, FlowNodeKind,
    FlowOptions, FlowResult, FlowStep, FunctionRef, KindSet, Mutation, MutationConfidence,
    MutationKind, MutationOptions, MutationsResult, UnparsedFile,
};
pub use entry_points::{
    declared_entry_points, glob_matches, EntryPoint, EntryPointRule, FunctionEntry,
    FunctionEntryPoints,
};
pub use error::{SemanticError, SemanticResult};
pub use modules::{
    Import, ImportKind, Importer, ImportersFile, ImportersResult, SpecifierOptions, SpecifierStyle,
};
pub use noop::NoopSemanticProvider;
pub use provider::{ProviderMode, SemanticProvider};
pub use snapshot::FileSnapshot;
pub use types::{
    ByteRange, DefinitionKind, DefinitionOptions, DefinitionResult, FileReferences, Position,
    ReferencesResult, SymbolKind, SymbolLocation,
};

static STOPPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The process is stopping (Ctrl-C) and its run with it: providers stop
/// asking slow backends (a type checker) and answer with what they have,
/// so a step blocked in an analysis reaches its interrupt check. The
/// stopped run does not keep those answers.
pub fn stop_analyses() {
    STOPPING.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Whether [`stop_analyses`] was called.
pub fn analyses_stopping() -> bool {
    STOPPING.load(std::sync::atomic::Ordering::Relaxed)
}
