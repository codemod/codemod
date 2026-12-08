use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::Command as Process;

use anyhow::{anyhow, Context, Result};
use clap::{Args, ValueEnum};
use codemod_grep_proxy::grepkon_local::GrepkonLocal;
use codemod_grep_proxy::grepkon_public::GrepkonPublic;
use codemod_grep_proxy::hook::{decide, Verdict};
use codemod_grep_proxy::{parse, prepare, Backend, Invocation, Limits, Mirror};
use serde_json::{json, Value};

const MIRROR_ENV: &str = "CODEMOD_REPOS_DIR";
/// Below the home directory, repositories are at `cgcode/<host>/<owner>/<repository>`.
const DEFAULT_MIRROR: &str = "cgcode";
/// grep and ripgrep exit with 1 for "no match", so trouble must not.
const EXIT_TROUBLE: i32 = 2;
const EXIT_NOT_FOUND: i32 = 127;

#[derive(Args, Debug)]
pub struct Command {
    /// Answer a coding agent's tool hook instead of running a tool: read the tool call on stdin,
    /// fetch what it reads below the mirror, and refuse writes to the mirror
    #[arg(long, value_enum, value_name = "HARNESS")]
    hook: Option<Harness>,

    /// The tool to run with its own arguments, e.g. `rg -n TODO ~/cgcode/github.com/acme/web`
    #[arg(
        value_name = "COMMAND",
        required_unless_present = "hook",
        num_args = 1..,
        trailing_var_arg = true,
        allow_hyphen_values = true
    )]
    command: Vec<String>,
}

/// How a coding agent hands a tool call to its hook and reads the answer.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum Harness {
    /// Claude Code and Codex `PreToolUse`, which share one format
    #[value(alias = "codex")]
    Claude,
    /// Cursor `beforeShellExecution`, `beforeReadFile` and `preToolUse`
    Cursor,
    /// Gemini CLI `BeforeTool`
    Gemini,
    /// The Codemod OpenCode plugin's `tool.execute.before`
    Opencode,
}

pub fn handler(args: &Command) -> Result<()> {
    if let Some(harness) = args.hook {
        return hook(harness);
    }
    let (tool, tool_args) = args.command.split_first().context("no tool to run")?;
    let invocation = parse(tool, tool_args);
    let filled = off_runtime(|| fill(&[(std::env::current_dir()?, invocation)]));
    match filled {
        Ok(notes) => notes
            .iter()
            .for_each(|note| eprintln!("codemod proxy: {note}")),
        Err(error) => {
            eprintln!("codemod proxy: {error:#}");
            std::process::exit(EXIT_TROUBLE);
        }
    }
    run(tool, tool_args)
}

/// Runs `work` off the async runtime's thread, where the blocking HTTP client may run.
fn off_runtime<T: Send>(work: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    std::thread::scope(|scope| {
        scope
            .spawn(work)
            .join()
            .unwrap_or_else(|_| Err(anyhow!("filling the mirror failed")))
    })
}

fn mirror() -> Result<(Mirror, PathBuf)> {
    let root = match std::env::var_os(MIRROR_ENV).filter(|value| !value.is_empty()) {
        Some(root) => PathBuf::from(root),
        None => home()?.join(DEFAULT_MIRROR),
    };
    Ok((Mirror::new(root.clone(), state_directory(&root)?), root))
}

fn home() -> Result<PathBuf> {
    dirs::home_dir().context("cannot find the home directory")
}

/// Fills the mirror for each invocation that reads below it, and returns the notes for the user.
fn fill(invocations: &[(PathBuf, Invocation)]) -> Result<Vec<String>> {
    let (mirror, root) = mirror()?;
    let invocations: Vec<_> = invocations
        .iter()
        .filter(|(cwd, invocation)| mirror.covers(cwd, invocation))
        .collect();
    if invocations.is_empty() {
        return Ok(Vec::new());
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
    let mut notes = Vec::new();
    for (cwd, invocation) in invocations {
        let outcome = prepare(
            &mirror,
            backend.as_ref(),
            invocation,
            cwd,
            &Limits::default(),
        )?;
        notes.extend(outcome.notes);
    }
    Ok(notes)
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

/// A hook must never stop the agent's own work: whatever goes wrong here, the tool call goes on
/// as if there were no hook, and the reason is reported where the harness shows it.
fn hook(harness: Harness) -> Result<()> {
    let mut stdin = String::new();
    std::io::stdin().read_to_string(&mut stdin)?;
    let event: Value = match serde_json::from_str(&stdin) {
        Ok(event) => event,
        Err(error) => {
            eprintln!("codemod proxy: the hook input is not JSON: {error}");
            return Ok(());
        }
    };
    let (tool, input) = tool_call(harness, &event);
    let cwd = event
        .get("cwd")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .or_else(|| {
            let roots = event.get("workspace_roots")?.as_array()?;
            roots.first()?.as_str().map(PathBuf::from)
        })
        .map_or_else(std::env::current_dir, Ok)?;
    let (mirror, _) = mirror()?;
    let verdict = decide(&mirror, &home()?, &tool, &input, &cwd);
    let answer = match verdict {
        Verdict::Pass => allow(harness, &[]),
        Verdict::Deny(reason) => deny(harness, &reason),
        Verdict::Fill(fills) => {
            let invocations: Vec<_> = fills
                .into_iter()
                .map(|fill| (fill.cwd, fill.invocation))
                .collect();
            let notes = off_runtime(|| fill(&invocations)).unwrap_or_else(|error| {
                vec![format!(
                    "could not fetch the files this reads from Codemod Grep: {error:#}"
                )]
            });
            allow(harness, &notes)
        }
    };
    if let Some(answer) = answer {
        println!("{answer}");
    }
    Ok(())
}

/// The tool's name and input, in the names that [`decide`] reads.
fn tool_call(harness: Harness, event: &Value) -> (String, Value) {
    let text = |field: &str| event.get(field).and_then(Value::as_str).unwrap_or_default();
    if let Harness::Cursor = harness {
        match text("hook_event_name") {
            "beforeShellExecution" => {
                return ("bash".into(), json!({ "command": text("command") }));
            }
            "beforeReadFile" => {
                return ("read".into(), json!({ "file_path": text("file_path") }));
            }
            _ => {}
        }
    }
    let tool = event
        .get("tool_name")
        .or_else(|| event.get("tool"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let input = event
        .get("tool_input")
        .or_else(|| event.get("args"))
        .cloned()
        .unwrap_or(Value::Null);
    (tool.into(), input)
}

fn allow(harness: Harness, notes: &[String]) -> Option<Value> {
    let message = notes
        .iter()
        .map(|note| format!("codemod proxy: {note}"))
        .collect::<Vec<_>>()
        .join("\n");
    match harness {
        Harness::Claude if !notes.is_empty() => Some(json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "additionalContext": message,
            }
        })),
        Harness::Cursor => Some(if notes.is_empty() {
            json!({ "permission": "allow" })
        } else {
            json!({ "permission": "allow", "agent_message": message })
        }),
        Harness::Gemini if !notes.is_empty() => Some(json!({ "systemMessage": message })),
        Harness::Opencode if !notes.is_empty() => Some(json!({ "notes": notes })),
        _ => None,
    }
}

fn deny(harness: Harness, reason: &str) -> Option<Value> {
    Some(match harness {
        Harness::Claude => json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            }
        }),
        Harness::Cursor => json!({
            "permission": "deny",
            "agent_message": reason,
            "user_message": reason,
        }),
        Harness::Gemini => json!({ "decision": "deny", "reason": reason }),
        Harness::Opencode => json!({ "deny": reason }),
    })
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
