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
    let mut kept: Vec<String> = Vec::new();
    let mut param_value_next = false;
    for arg in options {
        if replace_approve && arg.starts_with("--approve=") {
            continue;
        }
        let shown = if param_value_next {
            redact_param(arg, secrets)
        } else if let Some(value) = arg.strip_prefix("--param=") {
            format!("--param={}", redact_param(value, secrets))
        } else {
            arg.clone()
        };
        param_value_next = arg == "--param";
        kept.push(quote(&shown));
    }
    kept.push(added.to_string());
    kept.extend(rest.iter().map(|arg| quote(arg)));
    format!("{launcher} {}", kept.join(" "))
}

/// `key=value`, with the value left out when `key` is secret.
fn redact_param(param: &str, secrets: &[String]) -> String {
    match param.split_once('=') {
        Some((key, _)) if secrets.iter().any(|secret| secret == key) => format!("{key}=<secret>"),
        _ => param.to_string(),
    }
}

/// An argument as a POSIX shell reads it back.
fn quote(arg: &str) -> String {
    let plain = !arg.is_empty()
        && arg.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/' | '@' | '=' | ':' | ',')
        });
    if plain {
        arg.to_string()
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
