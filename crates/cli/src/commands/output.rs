use crate::commands::harness_adapter::{HarnessAdapterError, OutputFormat};
use inquire::{Confirm, InquireError};
use serde::Serialize;
use std::path::Path;

#[derive(clap::ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextOrJson {
    Text,
    Json,
}

#[derive(Serialize)]
struct InstallErrorEnvelope {
    ok: bool,
    code: String,
    exit_code: i32,
    message: String,
    hint: String,
}

pub(crate) fn exit_adapter_error(error: HarnessAdapterError, format: OutputFormat) -> ! {
    let envelope = InstallErrorEnvelope {
        ok: false,
        code: error.code().to_string(),
        exit_code: error.exit_code(),
        message: error.to_string(),
        hint: error.hint().to_string(),
    };

    match format {
        OutputFormat::Json => match serde_json::to_string_pretty(&envelope) {
            Ok(json) => println!("{json}"),
            Err(_) => eprintln!("{}: {}", envelope.code, envelope.message),
        },
        OutputFormat::Yaml => match serde_yaml::to_string(&envelope) {
            Ok(yaml) => println!("{yaml}"),
            Err(_) => eprintln!("{}: {}", envelope.code, envelope.message),
        },
        OutputFormat::Logs | OutputFormat::Table => {
            eprintln!("Error [{}]: {}", envelope.code, envelope.message);
            eprintln!("Hint: {}", envelope.hint);
        }
    }

    std::process::exit(envelope.exit_code);
}

/// Asks whether to overwrite the listed files. Declining or interrupting the
/// prompt returns `Ok(false)`.
pub(crate) fn prompt_for_overwrite_confirmation(
    files: &[std::path::PathBuf],
) -> std::result::Result<bool, HarnessAdapterError> {
    let listed = files
        .iter()
        .map(|path| format!("  {}", format_output_path(path)))
        .collect::<Vec<_>>()
        .join("\n");
    eprintln!("These files differ from Codemod's versions:\n{listed}");
    prompt_yes_no("Overwrite them?", false)
}

/// A yes/no question. Interrupting it counts as no.
pub(crate) fn prompt_yes_no(
    question: &str,
    default: bool,
) -> std::result::Result<bool, HarnessAdapterError> {
    let _exit = crate::utils::prompt::ExitWithTerminal::new();
    match Confirm::new(question).with_default(default).prompt() {
        Ok(confirmed) => Ok(confirmed),
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => Ok(false),
        Err(error) => Err(HarnessAdapterError::InstallFailed(format!(
            "interactive prompt failed: {error}"
        ))),
    }
}

/// Shown when the user keeps their existing skill files.
pub(crate) const KEPT_EXISTING_SKILL_FILES: &str = "Kept your existing skill files.";

pub(crate) fn format_output_path(path: &Path) -> String {
    if let Ok(current_dir) = std::env::current_dir() {
        if let Ok(relative_path) = path.strip_prefix(current_dir) {
            return relative_path.display().to_string();
        }
    }

    if let Some(home_dir) = dirs::home_dir() {
        if let Ok(home_relative_path) = path.strip_prefix(home_dir) {
            return format!("~/{}", home_relative_path.display());
        }
    }

    path.display().to_string()
}
