use inquire::Confirm;

/// Determine whether the user wants to view the report.
///
/// - `--report` → always true
/// - `--no-interactive`, or no terminal to ask on → always false
/// - otherwise → prompt the user, when files were modified
pub fn should_show_report(report_flag: bool, no_interactive: bool, files_modified: usize) -> bool {
    if super::prompt::cancelled() {
        return false;
    }
    if report_flag {
        return true;
    }
    if !crate::utils::interactive::is_interactive(no_interactive) || files_modified == 0 {
        return false;
    }
    super::prompt::ask(|| {
        Confirm::new("View results in the browser?")
            .with_default(true)
            .with_help_message("Everything is processed offline and stays on your machine.")
            .prompt()
    })
    .unwrap_or(false)
}

/// `--share`: upload the run's report to Codemod and print its link.
#[derive(clap::Args, Debug, Clone, Default)]
pub struct ShareFlags {
    /// Share a report of the run on app.codemod.com and print its link
    /// (needs `codemod login`)
    #[arg(long)]
    pub share: bool,

    /// Include code changes (diffs) in the shared report (the default)
    #[arg(long, overrides_with = "no_share_code", requires = "share")]
    pub share_code: bool,

    /// Share only file paths and line counts, without code changes
    #[arg(long, overrides_with = "share_code", requires = "share")]
    pub no_share_code: bool,
}

impl ShareFlags {
    pub fn include_code(&self) -> bool {
        !self.no_share_code
    }

    /// Whether to open the report: `--share` alone doesn't ask.
    pub fn should_show_report(
        &self,
        report_flag: bool,
        no_interactive: bool,
        files_modified: usize,
    ) -> bool {
        if self.share {
            return report_flag;
        }
        should_show_report(report_flag, no_interactive, files_modified)
    }
}

/// Share `report` when `--share` asks for it, then open it when `show`.
/// A failed share is reported but doesn't fail the run, which already
/// finished.
pub async fn share_and_show(
    report: butterflow_core::report::ExecutionReport,
    redactor: std::sync::Arc<codemod_workflow::redact::Redactor>,
    share: &ShareFlags,
    show: bool,
) -> anyhow::Result<()> {
    if super::prompt::cancelled() {
        return Ok(());
    }
    if share.share {
        match crate::report_server::share_report(&report, share.include_code(), &redactor).await {
            Ok(url) => eprintln!(
                "Shared report{}: {url}",
                if share.include_code() {
                    ""
                } else {
                    " (without code changes)"
                }
            ),
            // A registry URL in the error (a request that failed to send)
            // may carry credentials.
            Err(error) => eprintln!(
                "Could not share the report: {}",
                butterflow_core::registry::redact_urls_in_text(&format!("{error:#}"))
            ),
        }
    }
    if show {
        crate::report_server::serve_report(report, redactor).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::ShareFlags;
    use clap::Parser;

    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        share: ShareFlags,
    }

    #[test]
    fn share_code_is_on_unless_turned_off() {
        let parse = |args: &[&str]| {
            Cli::try_parse_from(std::iter::once("codemod").chain(args.iter().copied()))
                .unwrap()
                .share
                .include_code()
        };
        assert!(parse(&["--share"]));
        assert!(parse(&["--share", "--share-code"]));
        assert!(!parse(&["--share", "--no-share-code"]));
        assert!(parse(&["--share", "--no-share-code", "--share-code"]));
        assert!(!parse(&["--share", "--share-code", "--no-share-code"]));
    }

    #[test]
    fn share_code_flags_need_share() {
        for flag in ["--share-code", "--no-share-code"] {
            let error = Cli::try_parse_from(["codemod", flag]).err().unwrap();
            assert_eq!(
                error.kind(),
                clap::error::ErrorKind::MissingRequiredArgument
            );
        }
    }
}
