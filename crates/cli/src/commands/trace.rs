//! `codemod trace`: read a trace written with `CODEMOD_TRACE=path.jsonl`.

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct Command {
    #[command(subcommand)]
    action: TraceAction,
}

#[derive(Subcommand, Debug)]
enum TraceAction {
    /// Print the top phases of a trace by wall time and by memory
    Summarize {
        /// The JSONL file a run wrote with CODEMOD_TRACE=<file>
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// How many phases to list
        #[arg(long, default_value = "15")]
        top: usize,
        /// Every run appended to the file, not only the last
        #[arg(long)]
        all: bool,
    },
}

pub fn handler(args: &Command) -> Result<()> {
    match &args.action {
        TraceAction::Summarize { file, top, all } => {
            let summary = codemod_trace::summarize(file, *top, *all)
                .with_context(|| format!("could not read {}", file.display()))?;
            print!("{summary}");
            Ok(())
        }
    }
}
