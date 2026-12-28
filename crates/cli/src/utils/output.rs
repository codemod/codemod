//! Lines written while a run goes on or ends. Once a terminal has gone away a
//! failed write must not turn stopping into a panic. Anywhere else (a file, a
//! pipe) it must: output that is silently lost would look like success.

use std::fmt::Arguments;
use std::io::{IsTerminal as _, Write as _};
use std::sync::OnceLock;

/// Whether stdout and stderr were terminals when the CLI started. One that
/// has hung up no longer says it is a terminal.
static TERMINALS: OnceLock<(bool, bool)> = OnceLock::new();

fn terminals() -> (bool, bool) {
    *TERMINALS.get_or_init(|| {
        (
            std::io::stdout().is_terminal(),
            std::io::stderr().is_terminal(),
        )
    })
}

/// Call before anything can close the terminal.
pub(crate) fn init() {
    terminals();
}

/// `println!`, except that a terminal may be gone.
pub(crate) fn out(line: Arguments<'_>) {
    if terminals().0 || super::prompt::lost() {
        let _ = writeln!(std::io::stdout(), "{line}");
    } else {
        println!("{line}");
    }
}

/// `eprintln!`, except that a terminal may be gone.
pub(crate) fn err(line: Arguments<'_>) {
    if terminals().1 || super::prompt::lost() {
        let _ = writeln!(std::io::stderr(), "{line}");
    } else {
        eprintln!("{line}");
    }
}
