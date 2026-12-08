use std::path::{Component, Path, PathBuf};
use std::process::Command as Process;

use anyhow::{anyhow, Context, Result};
use clap::Args;
use codemod_grep_proxy::grepkon_local::GrepkonLocal;
use codemod_grep_proxy::grepkon_public::GrepkonPublic;
use codemod_grep_proxy::{parse, prepare, Backend, Limits, Mirror};

const MIRROR_ENV: &str = "CODEMOD_REPOS_DIR";
/// Below the home directory, repositories are at `cgcode/<host>/<owner>/<repository>`.
const DEFAULT_MIRROR: &str = "cgcode";
/// grep and ripgrep exit with 1 for "no match", so trouble must not.
const EXIT_TROUBLE: i32 = 2;
const EXIT_NOT_FOUND: i32 = 127;

#[derive(Args, Debug)]
pub struct Command {
    /// The tool to run with its own arguments, e.g. `rg -n TODO ~/cgcode/github.com/acme/web`
    #[arg(
        value_name = "COMMAND",
        required = true,
        num_args = 1..,
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    command: Vec<String>,
}

/// Fetches what the tool is about to read below the mirror, then becomes the tool.
pub fn handler(args: &Command) -> Result<()> {
    let (tool, tool_args) = args.command.split_first().context("no tool to run")?;
    // Off the async runtime's thread, where the blocking HTTP client may run.
    let filled = std::thread::scope(|scope| {
        scope
            .spawn(|| fill_mirror(tool, tool_args))
            .join()
            .unwrap_or_else(|_| Err(anyhow!("filling the mirror failed")))
    });
    if let Err(error) = filled {
        eprintln!("codemod proxy: {error:#}");
        std::process::exit(EXIT_TROUBLE);
    }
    run(tool, tool_args)
}

fn fill_mirror(tool: &str, tool_args: &[String]) -> Result<()> {
    let root = match std::env::var_os(MIRROR_ENV).filter(|value| !value.is_empty()) {
        Some(root) => PathBuf::from(root),
        None => dirs::home_dir()
            .context("cannot find the home directory")?
            .join(DEFAULT_MIRROR),
    };
    let mirror = Mirror::new(root.clone(), state_directory(&root)?);
    let invocation = parse(tool, tool_args);
    let cwd = std::env::current_dir()?;
    if !mirror.covers(&cwd, &invocation) {
        return Ok(());
    }
    std::fs::create_dir_all(&root).with_context(|| {
        format!(
            "cannot create {}; set {MIRROR_ENV} to a directory you can write to",
            root.display()
        )
    })?;
    // A local Grepkon, when one is named, for development; otherwise the public index.
    let backend: Box<dyn Backend> = match GrepkonLocal::from_env() {
        Some(local) => Box::new(local),
        None => Box::new(GrepkonPublic::from_env()?),
    };
    let outcome = prepare(
        &mirror,
        backend.as_ref(),
        &invocation,
        &cwd,
        &Limits::default(),
    )?;
    for note in outcome.notes {
        eprintln!("codemod proxy: {note}");
    }
    Ok(())
}

/// Where the proxy records what the mirror at `root` holds: in the user's cache, one directory
/// per mirror.
fn state_directory(root: &Path) -> Result<PathBuf> {
    let mut state = dirs::cache_dir()
        .context("cannot find the cache directory")?
        .join("codemod/proxy");
    state.extend(root.components().filter_map(|component| match component {
        Component::Normal(part) => Some(part),
        _ => None,
    }));
    Ok(state)
}

#[cfg(unix)]
fn run(tool: &str, args: &[String]) -> Result<()> {
    use std::os::unix::process::CommandExt;

    let error = Process::new(tool).args(args).exec();
    eprintln!("codemod proxy: cannot run {tool}: {error}");
    std::process::exit(EXIT_NOT_FOUND);
}

#[cfg(not(unix))]
fn run(tool: &str, args: &[String]) -> Result<()> {
    match Process::new(tool).args(args).status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => {
            eprintln!("codemod proxy: cannot run {tool}: {error}");
            std::process::exit(EXIT_NOT_FOUND);
        }
    }
}
