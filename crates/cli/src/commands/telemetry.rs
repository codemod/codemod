use std::ffi::OsStr;
use std::io::IsTerminal;

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::auth::TokenStorage;
use crate::utils::interactive::is_interactive;

#[derive(Args, Debug)]
pub struct Command {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand, Debug)]
enum Action {
    /// Enable telemetry for this installation
    On,
    /// Disable telemetry for this installation
    Off,
    /// Show whether telemetry is enabled
    Status,
}

pub(crate) fn handler(args: &Command, invocation_opt_out: bool) -> Result<()> {
    let storage = TokenStorage::new()?;
    match args.action {
        Action::On => storage.set_telemetry_enabled(true)?,
        Action::Off => storage.set_telemetry_enabled(false)?,
        Action::Status => {}
    }
    let status = if storage.telemetry_disabled()? {
        "off"
    } else if invocation_opt_out {
        "off for this invocation (environment or --disable-analytics)"
    } else {
        "on"
    };
    println!("Telemetry is {status}.");
    Ok(())
}

/// Tell a person once that the CLI collects usage, unless they opted out:
/// `opted_out` is this invocation's opt-out (DO_NOT_TRACK,
/// DISABLE_ANALYTICS or --disable-analytics); `codemod telemetry off` is
/// read here.
pub(crate) fn maybe_print_notice(opted_out: bool) {
    if !notice_wanted(opted_out, std::env::args_os().skip(1))
        || !is_interactive(false)
        || !std::io::stdout().is_terminal()
    {
        return;
    }

    match TokenStorage::new().and_then(|storage| claim_notice(&storage)) {
        Ok(true) => eprintln!(
            "Codemod collects CLI usage (commands, versions, platform and run results) and may include your account email when signed in. Turn it off with DO_NOT_TRACK=1 or codemod telemetry off."
        ),
        Ok(false) => {}
        Err(error) => log::debug!("Failed to record the telemetry notice: {error}"),
    }
}

/// Whether this invocation may show the notice, by its opt-out and flags.
fn notice_wanted(opted_out: bool, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> bool {
    !opted_out && !suppress_notice(args)
}

/// Claim the notice, unless telemetry is off for this installation: then it
/// is not shown, and not claimed either.
fn claim_notice(storage: &TokenStorage) -> Result<bool> {
    if storage.telemetry_disabled()? {
        return Ok(false);
    }
    storage.claim_telemetry_notice()
}

// Check flags before dispatch, including implicit package runs. An end of
// options marker allows literal arguments that happen to have these names.
fn suppress_notice(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> bool {
    let mut format_value = false;
    for arg in args {
        let arg = arg.as_ref().to_string_lossy();
        if arg == "--" {
            break;
        }
        if (format_value && matches!(arg.as_ref(), "json" | "jsonl" | "yaml"))
            || matches!(arg.as_ref(), "--no-interactive" | "--control" | "--jsonl")
            || arg.starts_with("--control=")
            || matches!(
                arg.as_ref(),
                "--format=json" | "--format=jsonl" | "--format=yaml"
            )
        {
            return true;
        }
        format_value = arg == "--format";
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_notice_for_unattended_and_structured_flags() {
        for flags in [
            &["--no-interactive"][..],
            &["--control", "stdio"],
            &["--control=stdio"],
            &["--format", "jsonl"],
            &["--format=jsonl"],
            &["--format", "json"],
        ] {
            assert!(suppress_notice(flags));
        }
        assert!(!suppress_notice([
            "--format",
            "text",
            "--",
            "--no-interactive"
        ]));
    }

    /// Opted out (DO_NOT_TRACK, DISABLE_ANALYTICS, --disable-analytics, or
    /// `codemod telemetry off`), a person is not told what is collected.
    #[test]
    fn no_notice_once_opted_out() {
        assert!(notice_wanted(false, ["--dry-run"]));
        assert!(!notice_wanted(true, ["--dry-run"]));

        let dir = tempfile::tempdir().unwrap();
        let storage = TokenStorage::with_config_dir(dir.path().to_path_buf()).unwrap();
        storage.set_telemetry_enabled(false).unwrap();
        assert!(!claim_notice(&storage).unwrap());
        // Not claimed: turned back on, the notice is shown once.
        storage.set_telemetry_enabled(true).unwrap();
        assert!(claim_notice(&storage).unwrap());
        assert!(!claim_notice(&storage).unwrap());
    }

    #[test]
    fn notice_and_preference_are_independent_and_persistent() {
        let dir = tempfile::tempdir().unwrap();
        let storage = TokenStorage::with_config_dir(dir.path().to_path_buf()).unwrap();
        assert!(!storage.telemetry_disabled().unwrap());
        assert!(storage.claim_telemetry_notice().unwrap());
        storage.set_telemetry_enabled(false).unwrap();
        storage.set_telemetry_enabled(false).unwrap();

        let next = TokenStorage::with_config_dir(dir.path().to_path_buf()).unwrap();
        assert!(!next.claim_telemetry_notice().unwrap());
        assert!(next.telemetry_disabled().unwrap());
        next.set_telemetry_enabled(true).unwrap();
        next.set_telemetry_enabled(true).unwrap();
        assert!(!next.telemetry_disabled().unwrap());
        assert!(!next.claim_telemetry_notice().unwrap());
    }
}
