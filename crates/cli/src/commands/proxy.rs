use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::Command as Process;

use anyhow::{anyhow, Context, Result};
use clap::{Args, ValueEnum};
use codemod_grep_proxy::grepkon_local::GrepkonLocal;
use codemod_grep_proxy::grepkon_public::{Caller, GrepkonPublic};
use codemod_grep_proxy::hook::{decide, expand_globs, Fill, Verdict};
use codemod_grep_proxy::{
    parse, prepare, prepare_streaming, stream, Backend, Limits, Mirror, Need, Stream, Streamer,
};
use serde_json::{json, Value};

const MIRROR_ENV: &str = "CODEMOD_REPOS_DIR";
/// Below the home directory, repositories are at `cgcode/<host>/<owner>/<repository>`.
const DEFAULT_MIRROR: &str = "cgcode";
/// grep and ripgrep exit with 1 for "no match", so trouble must not.
const EXIT_TROUBLE: i32 = 2;
const EXIT_NOT_FOUND: i32 = 127;
/// A streamed search asks for pages this long, so that its first files show soon even when the
/// index takes many seconds to find them all.
const STREAM_PAGE: std::time::Duration = std::time::Duration::from_secs(2);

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

/// `opt_out` is the CLI's telemetry opt-out for this invocation; the saved one is read here.
pub fn handler(args: &Command, opt_out: bool) -> Result<()> {
    let id = client_id(opt_out);
    if let Some(harness) = args.hook {
        return hook(harness, id);
    }
    let (tool, tool_args) = args.command.split_first().context("no tool to run")?;
    let request = Fill {
        cwd: std::env::current_dir()?,
        tool: tool.rsplit('/').next().unwrap_or(tool).into(),
        invocation: parse(tool, tool_args),
        globs: Vec::new(),
    };
    // Claude Code marks the shells it runs.
    let agent = (std::env::var("CLAUDECODE").as_deref() == Ok("1")).then_some("claude-code");
    if let Some(stream) = matches!(request.invocation.need, Need::Search(_))
        .then(|| stream(tool, tool_args))
        .flatten()
    {
        let (mirror, _) = mirror()?;
        if mirror.covers(&request.cwd, &request.invocation) {
            let code = off_runtime(|| {
                streamed(
                    &mirror,
                    &request,
                    tool,
                    tool_args,
                    stream,
                    id.as_deref(),
                    agent,
                )
            });
            std::process::exit(code.unwrap_or_else(|error| {
                eprintln!("codemod proxy: {error:#}");
                EXIT_TROUBLE
            }));
        }
    }
    let filled = off_runtime(|| fill(vec![request], id.as_deref(), agent));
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
        Some(root) => normalize(&std::env::current_dir()?.join(root)),
        None => home()?.join(DEFAULT_MIRROR),
    };
    Ok((Mirror::new(root.clone(), state_directory(&root)?), root))
}

/// The path without `.` and `..`, as the paths the mirror compares it with are.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// A random identifier that only the proxy sends, so that the server can tell how many people use
/// it without learning who they are. None when telemetry is off.
fn client_id(opt_out: bool) -> Option<String> {
    let config = dirs::config_dir()?.join("codemod");
    if opt_out || config.join("telemetry_disabled").exists() {
        return None;
    }
    let path = config.join("proxy_id");
    if let Ok(id) = std::fs::read_to_string(&path) {
        return Some(id.trim().to_string()).filter(|id| !id.is_empty());
    }
    let id = uuid::Uuid::new_v4().to_string();
    std::fs::create_dir_all(&config).ok()?;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(mut file) => {
            use std::io::Write;
            file.write_all(id.as_bytes()).ok()?;
            Some(id)
        }
        // Another invocation wrote it first.
        Err(_) => std::fs::read_to_string(&path)
            .ok()
            .map(|id| id.trim().to_string()),
    }
}

fn home() -> Result<PathBuf> {
    dirs::home_dir().context("cannot find the home directory")
}

/// Fills the mirror for each request that reads below it, in order, and returns the notes for the
/// user.
fn fill(requests: Vec<Fill>, id: Option<&str>, agent: Option<&str>) -> Result<Vec<String>> {
    let (mirror, root) = mirror()?;
    if !requests
        .iter()
        .any(|request| mirror.covers(&request.cwd, &request.invocation))
    {
        return Ok(Vec::new());
    }
    std::fs::create_dir_all(&root).with_context(|| {
        format!(
            "cannot create {}; set {MIRROR_ENV} to a directory you can write to",
            root.display()
        )
    })?;
    let mut notes = Vec::new();
    for mut request in requests {
        // A wildcard's directory was listed by an earlier request, so its matches are on disk.
        expand_globs(&mut request);
        if !mirror.covers(&request.cwd, &request.invocation) {
            continue;
        }
        let backend = backend(&request.tool, id, agent, None)?;
        let outcome = prepare(
            &mirror,
            backend.as_ref(),
            &request.invocation,
            &request.cwd,
            &Limits::default(),
        )?;
        notes.extend(outcome.notes);
    }
    Ok(notes)
}

/// A local Grepkon, when one is named, for development; otherwise the public index.
fn backend(
    tool: &str,
    id: Option<&str>,
    agent: Option<&str>,
    page_budget: Option<std::time::Duration>,
) -> Result<Box<dyn Backend>> {
    if let Some(local) = GrepkonLocal::from_env() {
        return Ok(Box::new(local));
    }
    let public = GrepkonPublic::from_env(&Caller {
        id: id.map(String::from),
        // With telemetry off, `id` is None and only the user agent is sent.
        tool: id.map(|_| tool.to_owned()),
        agent: id.and(agent).map(String::from),
    })?;
    Ok(Box::new(match page_budget {
        Some(budget) => public.with_page_budget(budget),
        None => public,
    }))
}

/// Runs a search tool on each page of matching files as it arrives, as the tool prints matches
/// while it walks a directory, and returns its exit code. Stops fetching once nobody reads the
/// output.
fn streamed(
    mirror: &Mirror,
    request: &Fill,
    tool: &str,
    args: &[String],
    stream: Stream,
    id: Option<&str>,
    agent: Option<&str>,
) -> Result<i32> {
    let mut streamer = Streamer::new(tool, args, stream, &request.cwd);
    let outside: Vec<String> = request
        .invocation
        .operands
        .iter()
        .filter(|operand| !mirror.contains(&request.cwd, operand))
        .cloned()
        .collect();
    let filled = streamer.run(outside).and_then(|more| {
        if !more {
            return Ok(Vec::new());
        }
        let backend = backend(&request.tool, id, agent, Some(STREAM_PAGE))?;
        let outcome = prepare_streaming(
            mirror,
            backend.as_ref(),
            &request.invocation,
            &request.cwd,
            &Limits::default(),
            &mut streamer,
        )?;
        Ok(outcome.notes)
    });
    let code = streamer.finish()?;
    match filled {
        Ok(notes) => {
            for note in notes {
                eprintln!("codemod proxy: {note}");
            }
            Ok(code)
        }
        Err(error) => {
            eprintln!("codemod proxy: {error:#}");
            Ok(EXIT_TROUBLE)
        }
    }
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
fn hook(harness: Harness, id: Option<String>) -> Result<()> {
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
            let agent = agent(harness, &event);
            let notes =
                off_runtime(|| fill(fills, id.as_deref(), Some(agent))).unwrap_or_else(|error| {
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

/// The coding agent that sent the call. Codex sends Claude Code's format, with a turn id.
fn agent(harness: Harness, event: &Value) -> &'static str {
    match harness {
        Harness::Claude if event.get("turn_id").is_some() => "codex",
        Harness::Claude => "claude-code",
        Harness::Cursor => "cursor",
        Harness::Gemini => "gemini-cli",
        Harness::Opencode => "opencode",
    }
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
