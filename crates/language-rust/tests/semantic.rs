//! One integration-test binary so reusable fixtures share a single
//! rust-analyzer workspace (and one standard-library load) for the process.
//!
//! Integration-test submodule paths are resolved from `tests/`, so each child
//! module is pointed at `semantic/` explicitly.

#[path = "semantic/support/mod.rs"]
mod support;

#[path = "semantic/call_graph.rs"]
mod call_graph;
#[path = "semantic/dataflow.rs"]
mod dataflow;
#[path = "semantic/entry_points.rs"]
mod entry_points;
#[path = "semantic/file_scope.rs"]
mod file_scope;
#[path = "semantic/modules.rs"]
mod modules;
#[path = "semantic/symbols.rs"]
mod symbols;
