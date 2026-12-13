//! Language-neutral value-flow facts and the queries over them: data flow,
//! mutations and the call graph. A language provider builds [`FileFlow`]s
//! from its own parser and implements [`FlowHost`]; the queries here have no
//! parser in them.

pub mod aggregates;
pub mod facts;
mod fields;
mod inputs;
pub mod once;
mod properties;
pub mod query;
pub mod summary;

pub use facts::*;
pub use fields::FieldIndexSlot;
pub use properties::PropertyIndexSlot;
pub use query::{CallerIndex, CallerIndexSlot, FlowHost, KeptCallerTables, QueryKind};
