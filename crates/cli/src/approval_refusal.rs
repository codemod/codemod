//! What an unattended run says when a registry package needs a permission
//! nobody gave: what it needs, why it was not asked, what ran, and the
//! command that gives it. People read it; so do coding agents, which run the
//! command it prints.

use console::style;

/// Where the trust model is explained.
pub(crate) const TRUST_DOCS_URL: &str = "https://docs.codemod.com/community/workflows/trust";

pub(crate) struct Refusal<'a> {
    /// What needs the permission: the package, or for a refusal mid-run,
    /// the step.
    pub subject: Subject<'a>,
    /// The `--approve=<scope>` kinds it needs that were not given.
    pub scopes: Vec<&'a str>,
    /// The package's registry page, to read what it runs.
    pub review_url: Option<&'a str>,
    /// The command to run next.
    pub next: String,
}

pub(crate) enum Subject<'a> {
    /// Refused before the run started.
    Package(&'a str),
    /// Refused when a step asked.
    Step(&'a str),
}

impl Refusal<'_> {
    pub(crate) fn render(&self) -> String {
        let action = actions(&self.scopes);
        let (headline, next_label) = match self.subject {
            Subject::Package(package) => (
                format!("{package} wants to {action}. Nothing was run."),
                "run",
            ),
            Subject::Step(step) => (
                format!(
                    "Step '{step}' wants to {action}. The steps before it ran, and their changes were kept."
                ),
                "continue with",
            ),
        };
        let mut text = format!(
            "{} {headline}\n\n  Registry packages need your permission to {action}.\n  There is no terminal to ask you in (CI, an agent, or --no-interactive),\n  so give the permission in the command.\n\n",
            style("✖").red().bold(),
        );
        match self.review_url {
            Some(url) => text.push_str(&format!(
                "  Review the package: {url}\n  Then {next_label}:\n"
            )),
            None => text.push_str(&format!("  Review the package, then {next_label}:\n")),
        }
        text.push_str(&format!(
            "\n    {}\n\n  Learn more: {TRUST_DOCS_URL}",
            style(&self.next).bold()
        ));
        text
    }
}

/// The kinds in words: `run shell commands and send HTTP requests`.
fn actions(scopes: &[&str]) -> String {
    let words: Vec<&str> = scopes
        .iter()
        .map(|scope| match *scope {
            "shell" => "run shell commands",
            "http" => "send HTTP requests",
            "agent" => "start an AI agent",
            "pull-request" => "open a pull request",
            _ => "go on",
        })
        .collect();
    match words.as_slice() {
        // codemod 1.x, which cannot be given some kinds only.
        [] => "run its steps, shell commands included".to_string(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// How to start this CLI again: `npx codemod@<this version>` when npm
/// started it (`npm_command=exec`), pinned as other hints are, else `codemod`.
pub(crate) fn launcher(npm_command: Option<&str>) -> String {
    match npm_command {
        Some("exec") => format!("npx {}", crate::utils::cli_command::codemod_package()),
        _ => "codemod".to_string(),
    }
}

/// [`launcher`] for this process.
pub(crate) fn this_launcher() -> String {
    launcher(std::env::var("npm_command").ok().as_deref())
}

/// The command the person ran (`args`, without the program), with
/// `--approve=<kinds>` giving `scopes` too: kinds they gave are kept, once.
/// The value of a `--param` in `secrets` is left out (see [`rebuild`]).
pub(crate) fn rerun_command(
    launcher: &str,
    args: &[String],
    scopes: &[&str],
    secrets: &[String],
) -> String {
    let mut kinds: Vec<String> = args
        .iter()
        .take_while(|arg| *arg != "--")
        .filter_map(|arg| arg.strip_prefix("--approve="))
        .flat_map(|given| given.split(',').map(str::to_string))
        .collect();
    for scope in scopes {
        if !kinds.iter().any(|kind| kind == scope) {
            kinds.push(scope.to_string());
        }
    }
    rebuild(
        launcher,
        args,
        &format!("--approve={}", kinds.join(",")),
        secrets,
    )
}

/// The command the person ran, with `--approve` alone, for every kind.
pub(crate) fn approve_all_command(launcher: &str, args: &[String], secrets: &[String]) -> String {
    rebuild(launcher, args, "--approve", secrets)
}

/// The command the person ran, with `params` (`key=value`) added.
pub(crate) fn with_params_command(
    launcher: &str,
    args: &[String],
    params: &[String],
    secrets: &[String],
) -> String {
    let added: Vec<String> = params
        .iter()
        .map(|param| format!("--param {}", quote(param)))
        .collect();
    rebuild_with(launcher, args, false, &added.join(" "), secrets)
}

fn rebuild(launcher: &str, args: &[String], approve: &str, secrets: &[String]) -> String {
    rebuild_with(launcher, args, true, approve, secrets)
}

/// `args` as a command again, with `added` (options, quoted) at the end,
/// and without their `--approve=` options when it replaces them
/// (`replace_approve`). It goes before a `--`, after which nothing is an option. The
/// command is printed, so a secret parameter's value (`--param token=…`,
/// declared secret by the workflow) becomes `<secret>`.
fn rebuild_with(
    launcher: &str,
    args: &[String],
    replace_approve: bool,
    added: &str,
    secrets: &[String],
) -> String {
    let terminator = args.iter().position(|arg| arg == "--");
    let (options, rest) = args.split_at(terminator.unwrap_or(args.len()));
    let shown = |arg: &String| quote(&redact_param(arg, secrets));
    let mut kept: Vec<String> = options
        .iter()
        .filter(|arg| !(replace_approve && arg.starts_with("--approve=")))
        .map(shown)
        .collect();
    kept.push(added.to_string());
    kept.extend(rest.iter().map(shown));
    format!("{launcher} {}", kept.join(" "))
}

/// The arguments this process was run with, as `run <package>` and
/// `workflow run` read them. In `codemod -- <package> ...`, what follows the
/// `--` is a run's arguments, options included, so that `--` is left out.
/// `package` stands for them when it was typed at a prompt.
pub(crate) fn this_args(package: Option<&str>) -> Vec<String> {
    let args = run_args(std::env::args().skip(1).collect());
    match package {
        Some(package) if args.is_empty() => vec![package.to_string()],
        _ => args,
    }
}

fn run_args(mut args: Vec<String>) -> Vec<String> {
    let first = args
        .iter()
        .position(|arg| arg == "--" || !arg.starts_with('-'));
    if let Some(at) = first.filter(|at| args[*at] == "--") {
        args.remove(at);
    }
    args
}

/// `key=value` (or `--param=key=value`), without the value of a secret.
fn redact_param(arg: &str, secrets: &[String]) -> String {
    let (option, param) = match arg.strip_prefix("--param=") {
        Some(param) => ("--param=", param),
        None => ("", arg),
    };
    match param.split_once('=') {
        Some((key, _)) if secrets.iter().any(|secret| secret == key) => {
            format!("{option}{key}=<secret>")
        }
        _ => arg.to_string(),
    }
}

/// An argument as this system's shell reads it back.
fn quote(arg: &str) -> String {
    quote_for(cfg!(windows), arg)
}

/// Double quotes group an argument in both `cmd.exe` and PowerShell; single
/// quotes do in every POSIX shell, and nothing in them is special.
fn quote_for(windows: bool, arg: &str) -> String {
    let plain = !arg.is_empty()
        && arg.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, '-' | '_' | '.' | '/' | '@' | '=' | ':' | ',')
                || (windows && c == '\\')
        });
    if plain && !(windows && arg.starts_with('@')) {
        arg.to_string()
    } else if windows {
        format!("\"{}\"", arg.replace('"', "\\\""))
    } else {
        format!("'{}'", arg.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn the_rerun_command_adds_the_kinds_to_what_was_run() {
        assert_eq!(
            rerun_command(
                "npx codemod",
                &args(&["pnpm-v10-to-v11", "--allow-dirty"]),
                &["shell", "http"],
                &[]
            ),
            "npx codemod pnpm-v10-to-v11 --allow-dirty --approve=shell,http"
        );
    }

    #[test]
    fn the_rerun_command_keeps_kinds_already_given_once() {
        assert_eq!(
            rerun_command(
                "codemod",
                &args(&["@org/pkg", "--approve=http,shell"]),
                &["shell", "agent"],
                &[]
            ),
            "codemod @org/pkg --approve=http,shell,agent"
        );
    }

    #[test]
    fn the_rerun_command_quotes_arguments_a_shell_would_split() {
        assert_eq!(
            rerun_command(
                "codemod",
                &args(&["pkg", "--target", "my repo", "--param", "it's"]),
                &["shell"],
                &[]
            ),
            r"codemod pkg --target 'my repo' --param 'it'\''s' --approve=shell"
        );
    }

    #[test]
    fn the_rerun_command_never_prints_a_secret_parameter() {
        let secrets = ["token".to_string()];
        assert_eq!(
            [
                rerun_command(
                    "codemod",
                    &args(&["pkg", "--param", "token=abc123", "--param", "dir=src"]),
                    &["shell"],
                    &secrets,
                ),
                approve_all_command("codemod", &args(&["pkg", "--param=token=abc123"]), &secrets),
            ],
            [
                "codemod pkg --param 'token=<secret>' --param dir=src --approve=shell",
                "codemod pkg '--param=token=<secret>' --approve",
            ]
        );
    }

    #[test]
    fn the_rerun_command_gives_approval_before_the_option_terminator() {
        assert_eq!(
            [
                rerun_command("codemod", &args(&["run", "--", "pkg"]), &["shell"], &[]),
                approve_all_command("codemod", &args(&["run", "--", "pkg"]), &[]),
            ],
            [
                "codemod run --approve=shell -- pkg",
                "codemod run --approve -- pkg"
            ]
        );
    }

    #[test]
    fn a_leading_terminator_neither_hides_a_secret_nor_misplaces_options() {
        let args = run_args(args(&["--", "pkg", "--param", "token=abc123"]));
        assert_eq!(
            rerun_command("codemod", &args, &["shell"], &["token".to_string()]),
            "codemod pkg --param 'token=<secret>' --approve=shell"
        );
    }

    #[test]
    fn a_secret_after_the_option_terminator_is_not_printed() {
        assert_eq!(
            rerun_command(
                "codemod",
                &args(&["run", "pkg", "--", "--param=token=abc123"]),
                &["shell"],
                &["token".to_string()]
            ),
            "codemod run pkg --approve=shell -- '--param=token=<secret>'"
        );
    }

    #[test]
    fn arguments_are_quoted_for_the_shell_of_the_system() {
        for (arg, posix, windows) in [
            ("my repo", "'my repo'", "\"my repo\""),
            ("it's", r"'it'\''s'", "\"it's\""),
            (
                "version=<value>",
                "'version=<value>'",
                "\"version=<value>\"",
            ),
            (r"C:\src", r"'C:\src'", r"C:\src"),
            ("@org/pkg", "@org/pkg", "\"@org/pkg\""),
        ] {
            assert_eq!(
                (quote_for(false, arg), quote_for(true, arg)),
                (posix.to_string(), windows.to_string())
            );
        }
    }

    #[test]
    fn npx_is_named_when_npm_started_the_cli() {
        assert_eq!(
            launcher(Some("exec")),
            format!("npx codemod@{}", crate::CLI_VERSION)
        );
        assert_eq!(launcher(None), "codemod");
    }

    #[test]
    fn a_refusal_names_every_kind_and_the_command() {
        console::set_colors_enabled(false);
        let text = Refusal {
            subject: Subject::Package("pnpm-v10-to-v11"),
            scopes: vec!["shell", "http", "agent"],
            review_url: Some("https://app.codemod.com/registry/pnpm-v10-to-v11"),
            next: "npx codemod pnpm-v10-to-v11 --approve=shell,http,agent".into(),
        }
        .render();
        assert!(
            text.contains("wants to run shell commands, send HTTP requests and start an AI agent."),
            "{text}"
        );
        assert!(text.contains("Nothing was run"), "{text}");
        assert!(
            text.contains("npx codemod pnpm-v10-to-v11 --approve=shell,http,agent"),
            "{text}"
        );
    }
}
