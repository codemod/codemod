//! Lets local tools (`grep`, `rg`, `ast-grep`, `cat`, `ls`, ...) work on repositories that are
//! indexed by Codemod Grep and not cloned.
//!
//! Before the real tool runs, [`prepare`] writes the files it needs below a mirror directory
//! (`<mirror>/<owner>/<repository>/<path>`). For a search, the index picks the files that can
//! match and the tool then matches them itself, so its output, flags and exit code are its own.

pub mod backend;
pub mod grepkon_local;
pub mod grepkon_public;
pub mod hook;
mod mirror;
mod pattern;
mod shell;
mod stream;
mod tools;

pub use backend::{Backend, Query};
pub use mirror::{prepare, prepare_streaming, Limits, Mirror, Outcome, Sink};
pub use stream::Streamer;
pub use tools::{parse, stream, Filter, Invocation, Need, Stream};
