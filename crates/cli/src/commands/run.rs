use crate::commands::run_telemetry::{
    send_completed_event, send_event as send_telemetry_event, send_started_event,
    send_success_events, CodemodRunOutcome, CodemodRunStats, CodemodRunTelemetry,
};
use crate::engine::create_registry_client;
use crate::pro_dry_run::{notify_pro_dry_run_required, ProDryRunReason};
use crate::progress_bar::download_progress_bar;
use crate::utils::manifest::CodemodManifest;
use crate::utils::package_validation::{default_workflow_path, select_workflow_path};
use crate::TelemetrySenderMutex;
use crate::CLI_VERSION;
use anyhow::{anyhow, Result};
use butterflow_core::diff::{generate_unified_diff, DiffConfig, DiffMetadata};
use butterflow_core::nested_codemod_run::FailureReport;
use butterflow_core::registry::{RegistryError, RegistryPackageMetadata};
use butterflow_core::report::{convert_diffs, ExecutionReport};
use butterflow_core::structured_log::OutputFormat;
use butterflow_core::utils::generate_execution_id;
use clap::Args;
use codemod_telemetry::send_event::BaseEvent;
use codemod_workflow::Ending;
use console::{strip_ansi_codes, style};
use log::{debug, info};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

mod llm_usage;
pub mod v1_delegate;

fn telemetry_codemod_name(
    registry_metadata: Option<&RegistryPackageMetadata>,
    requested_name: &str,
) -> String {
    registry_metadata
        .map(|metadata| metadata.package_web_path.clone())
        .unwrap_or_else(|| requested_name.to_string())
}

fn format_file_count(count: usize) -> String {
    if count == 1 {
        "1 file".to_string()
    } else {
        format!("{count} files")
    }
}

fn print_dry_run_summary(files_modified: usize, files_unmodified: usize, files_with_errors: usize) {
    println!();
    println!("{}", style("Dry run summary").bold());
    println!(
        "  {:<12} {}",
        style("Would modify").yellow(),
        format_file_count(files_modified)
    );
    println!(
        "  {:<12} {}",
        style("Unchanged").green(),
        format_file_count(files_unmodified)
    );
    if files_with_errors > 0 {
        println!(
            "  {:<12} {}",
            style("Errors").red(),
            format_file_count(files_with_errors)
        );
    }
}

/// Represents a file change from legacy codemod JSON output
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyFileChange {
    kind: String,
    old_path: String,
    old_data: String,
    new_data: String,
}
#[derive(Args, Debug, Default)]
pub struct Command {
    /// Package name with optional version (e.g., @org/package@1.0.0)
    #[arg(value_name = "PACKAGE")]
    pub(crate) package: String,

    /// Registry URL
    #[arg(long)]
    registry: Option<String>,

    /// Force re-download even if cached
    #[arg(long)]
    force: bool,

    /// Dry run mode - don't make actual changes
    #[arg(long)]
    dry_run: bool,

    /// Additional arguments to pass to the codemod
    #[arg(long = "param", value_name = "KEY=VALUE")]
    params: Option<Vec<String>>,

    /// Allow dirty git status
    #[arg(long)]
    allow_dirty: bool,

    /// Optional target path to run the codemod on (default: current directory)
    #[arg(long = "target", short = 't')]
    target_path: Option<PathBuf>,

    /// Disable colored diff output in dry-run mode
    #[arg(long)]
    no_color: bool,

    /// Open a web-based execution report after the run completes
    #[arg(long)]
    report: bool,

    /// Write provider-reported nested LLM usage JSON to this path
    #[arg(long, value_name = "PATH")]
    llm_usage_output: Option<PathBuf>,

    /// Name of the workflow to run when the package defines multiple workflows
    #[arg(long, value_name = "NAME")]
    workflow: Option<String>,

    /// Run a 1.x package with codemod 1.18.7 (deprecated, will be removed).
    /// Also CODEMOD_V1=on
    #[arg(long = "v1")]
    v1: bool,

    #[command(flatten)]
    pub(crate) start: crate::workflow_exec::StartFlags,

    #[command(flatten)]
    flags: crate::workflow_exec::RunFlags,
}

/// The `failureKind` of a run whose `--llm-usage-output` file could not be
/// written.
const USAGE_WRITE_FAILED: &str = "usage_write_failed";

/// Removes a directory when dropped.
struct RemoveWhenDone(Option<PathBuf>);

impl Drop for RemoveWhenDone {
    fn drop(&mut self) {
        if let Some(dir) = &self.0 {
            if let Err(e) = std::fs::remove_dir_all(dir) {
                debug!("Failed to remove cached pro codemod: {}", e);
            }
        }
    }
}

impl Command {
    pub fn from_package_for_prompt(package: String) -> Self {
        Self {
            package,
            ..Default::default()
        }
    }
}

/// `failure` and `kind` are fixed descriptions of the kind of failure, never
/// an error's text (it quotes paths, responses and parameters), and so are the
/// properties in `details`; a local package is sent without its path.
async fn send_failure_event(
    telemetry: &TelemetrySenderMutex,
    codemod_name: &str,
    package_version: Option<&str>,
    kind: &'static str,
    failure: &str,
    details: Vec<(&'static str, String)>,
) {
    let mut properties = HashMap::from([
        (
            "codemodName".to_string(),
            super::run_telemetry::telemetry_package_name(codemod_name),
        ),
        ("cliVersion".to_string(), CLI_VERSION.to_string()),
        (
            "commandName".to_string(),
            "codemod.executeCodemod".to_string(),
        ),
        ("os".to_string(), std::env::consts::OS.to_string()),
        ("arch".to_string(), std::env::consts::ARCH.to_string()),
        ("errorMessage".to_string(), failure.to_string()),
        ("failureKind".to_string(), kind.to_string()),
    ]);
    if let Some(version) = package_version {
        properties.insert("packageVersion".to_string(), version.to_string());
    }
    for (name, value) in details {
        properties.insert(name.to_string(), value);
    }
    send_telemetry_event(
        telemetry,
        BaseEvent {
            kind: "failedToExecuteCommand".to_string(),
            properties,
        },
    )
    .await;
}

/// Reports a command that ends before its run starts, and hands its error on.
async fn reported<T>(
    result: Result<T>,
    telemetry: &TelemetrySenderMutex,
    codemod_name: &str,
    package_version: &str,
    kind: &'static str,
    failure: &str,
) -> Result<T> {
    if result.is_err() {
        send_failure_event(
            telemetry,
            codemod_name,
            Some(package_version),
            kind,
            failure,
            Vec::new(),
        )
        .await;
    }
    result
}

pub async fn handler(
    args: &Command,
    telemetry: TelemetrySenderMutex,
    disable_analytics: bool,
) -> Result<()> {
    if args.no_color {
        console::set_colors_enabled(false);
    }

    // Resolve the package (local path or registry package)
    let download_progress_bar = Some(download_progress_bar());
    let registry_client = create_registry_client(args.registry.clone())?;
    let registry_url = registry_client.config.default_registry.clone();
    // Progress lines go to stderr with `--format jsonl`, so stdout stays JSON.
    let jsonl = args.flags.format == OutputFormat::Jsonl;
    let progress = |line: String| {
        if jsonl {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    };
    if butterflow_core::registry::is_local_source(&args.package) {
        progress(format!(
            "{} 📁 Using local package: {}",
            style("[1/2]").bold().dim(),
            args.package
        ));
    } else {
        progress(format!(
            "{} 🔍 Resolving package from registry: {} ...",
            style("[1/2]").bold().dim(),
            registry_url
        ));
    }
    let resolved_package = match registry_client
        .resolve_package(
            &args.package,
            Some(&registry_url),
            args.force,
            download_progress_bar,
        )
        .await
    {
        Ok(package) => package,
        Err(RegistryError::LegacyPackage { package }) => {
            info!("Package {package} is legacy, running npx codemod@legacy");
            progress(format!(
                "{}",
                style(format!("⚠️ Package {package} is legacy")).yellow()
            ));
            progress(format!(
                "{} 🏁 Running codemod: {}",
                style("[2/2]").bold().dim(),
                args.package,
            ));
            return run_legacy_codemod(args, disable_analytics).await;
        }
        Err(e) => {
            let error_msg = format!("Registry error: {}", e);
            send_failure_event(
                &telemetry,
                &args.package,
                None,
                e.kind(),
                "registry error",
                e.details(),
            )
            .await;
            return Err(anyhow::anyhow!("{}", error_msg));
        }
    };

    info!(
        "Resolved codemod package: {} -> {}",
        args.package,
        resolved_package.package_dir.display()
    );
    let canonical_codemod_name =
        telemetry_codemod_name(resolved_package.registry_metadata.as_ref(), &args.package);

    progress(format!(
        "{} 🏁 Running codemod: {}",
        style("[2/2]").bold().dim(),
        args.package,
    ));

    let target_path = args
        .target_path
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap());

    let codemod_config_path = resolved_package.package_dir.join("codemod.yaml");
    // A package that may only be dry-run is not kept after this command,
    // however it ends.
    let _remove_package = RemoveWhenDone(
        resolved_package
            .dry_run_only
            .then(|| resolved_package.package_dir.clone()),
    );
    let codemod_config = load_codemod_manifest(&codemod_config_path)?;

    let (workflow_path, selected_workflow_name) = match select_workflow_for_run(
        &resolved_package.package_dir,
        codemod_config.as_ref(),
        args.workflow.as_deref(),
        args.flags.no_interactive,
    ) {
        Ok(selected) => selected,
        Err(error) => {
            send_failure_event(
                &telemetry,
                &canonical_codemod_name,
                Some(&resolved_package.version),
                "no_workflow_selected",
                "no workflow selected",
                Vec::new(),
            )
            .await;
            return Err(error);
        }
    };
    if !workflow_path.exists() {
        let error = missing_workflow_error(&args.package, &workflow_path);
        send_failure_event(
            &telemetry,
            &canonical_codemod_name,
            Some(&resolved_package.version),
            "missing_workflow_file",
            "missing workflow file",
            Vec::new(),
        )
        .await;
        return Err(error);
    }

    // codemod 1.x runs a package only when asked: `--v1` or CODEMOD_V1=on.
    let asks = v1_delegate::RunAsks {
        flag: args.v1,
        control: args.flags.control.is_some(),
        env: std::env::var("CODEMOD_V1").ok(),
    };
    match v1_delegate::detect(&resolved_package.package_dir, &workflow_path, &asks) {
        Ok(v1_delegate::Engine::V1) => {
            return run_on_v1(args, &resolved_package, &workflow_path, disable_analytics).await;
        }
        Ok(v1_delegate::Engine::V2) => {}
        Err(error) => {
            send_failure_event(
                &telemetry,
                &canonical_codemod_name,
                Some(&resolved_package.version),
                "unknown_engine",
                "could not tell the package's engine",
                Vec::new(),
            )
            .await;
            return Err(error);
        }
    }

    let is_yaml = !codemod_workflow::is_typescript(&workflow_path);
    let mut params = reported(
        crate::commands::workflow::run::parse_workflow_params(
            &workflow_path,
            args.params.as_deref().unwrap_or(&[]),
        ),
        &telemetry,
        &canonical_codemod_name,
        &resolved_package.version,
        "invalid_params",
        "invalid parameters",
    )
    .await?;
    let approve_kinds = reported(
        args.start.approve_kinds(),
        &telemetry,
        &canonical_codemod_name,
        &resolved_package.version,
        "invalid_approval",
        "unknown kind of approval",
    )
    .await?;

    let dry_run_only_dependency = if resolved_package.dry_run_only {
        Some(args.package.clone())
    } else {
        crate::commands::workflow::run::dry_run_only_dependency(&workflow_path, &registry_client)
            .await?
    };
    let pro_dry_run_required = dry_run_only_dependency.is_some();
    if pro_dry_run_required && !args.dry_run {
        if resolved_package.dry_run_only {
            notify_pro_dry_run_required(
                ProDryRunReason::TopLevelCodemod,
                args.flags.no_interactive,
            );
        } else if let Some(source) = dry_run_only_dependency.as_deref() {
            notify_pro_dry_run_required(
                ProDryRunReason::BundledChild { source },
                args.flags.no_interactive,
            );
        }
    }
    let mut dry_run = args.dry_run || pro_dry_run_required;
    let mut flags = args.flags.clone();
    let mut target_path = target_path;

    // The setup screen lists them itself, and a driving program knows them.
    let param_hints = (args.flags.control.is_none() && !crate::launcher::enabled(&flags))
        .then(|| crate::param_hints::ParamHints::new(&workflow_path, &params, Some(&args.package)))
        .flatten();
    if let Some(hints) = &param_hints {
        eprintln!("\n{}", hints.before_run());
    }

    // Nobody can be asked: refuse before any step runs, rather than at the
    // first step that asks, after earlier ones changed files.
    let unattended = args.flags.control.is_none()
        && !crate::utils::interactive::is_interactive(args.flags.no_interactive);
    if unattended
        && !dry_run
        && !butterflow_core::registry::is_local_source(&args.package)
        && !args.start.approve_all()
    {
        let missing = refused_before_start(
            codemod_workflow::approval_scopes(&workflow_path).unwrap_or_default(),
            &approve_kinds,
        );
        if !missing.is_empty() {
            let mut command = crate::approval_refusal::this_args(Some(&args.package));
            if let Some(hints) = &param_hints {
                hints.add_needed(&mut command);
            }
            let rerun = crate::approval_refusal::rerun_command(
                &crate::approval_refusal::this_launcher(),
                &command,
                &missing,
                &codemod_workflow::params::secret_params(&workflow_path),
            );
            report_unapproved_before_start(
                &args.package,
                &missing,
                &rerun,
                &crate::utils::registry_link::registry_link_url_for_resolved_package(
                    &registry_url,
                    &resolved_package,
                ),
                args.flags.format,
            );
            send_failure_event(
                &telemetry,
                &canonical_codemod_name,
                Some(&resolved_package.version),
                "approval_not_given",
                &format!("approval required ({}) before start", missing.join(",")),
                Vec::new(),
            )
            .await;
            return Err(crate::workflow_exec::WorkflowFailureAlreadyReported.into());
        }
    }

    if crate::launcher::enabled(&flags) {
        let Some(choices) = crate::launcher::setup(crate::launcher::Plan {
            title: canonical_codemod_name.clone(),
            workflow: &workflow_path,
            target: target_path.clone(),
            params,
            dry_run,
            dry_run_locked: pro_dry_run_required,
            flags: &flags,
        })
        .await?
        else {
            return Ok(());
        };
        choices.apply_to(&mut flags);
        target_path = choices.target;
        params = choices.params;
        dry_run = choices.dry_run || pro_dry_run_required;
    }

    let capabilities = flags.capabilities(codemod_config, None, dry_run);

    let mut run_telemetry = CodemodRunTelemetry::new(
        canonical_codemod_name.clone(),
        resolved_package.version.clone(),
        generate_execution_id(),
        selected_workflow_name.clone(),
        dry_run,
        resolved_package.cache_hit,
    );
    send_started_event(&telemetry, &run_telemetry).await;

    let started = std::time::Instant::now();
    let run_result = crate::workflow_exec::start(crate::workflow_exec::ExecRequest {
        workflow: workflow_path,
        target: target_path.clone(),
        params,
        name: Some(canonical_codemod_name.clone()),
        dry_run,
        settings: crate::workflow_exec::ExecSettings {
            approve_all: args.start.approve_all() || pro_dry_run_required,
            approve_ids: approve_kinds,
            // A local directory the person names is theirs; a package from
            // the registry is not.
            trusted: butterflow_core::registry::is_local_source(&args.package),
            managed_git: args.start.managed_git,
            compat: args.start.compat.as_deref().map(|mode| mode == "2.1"),
            skip_shard_steps: pro_dry_run_required,
            nested_observer: Some(run_telemetry.nested_observer(telemetry.clone())),
            package: Some(run_telemetry.package()),
            allow_dirty: args.allow_dirty,
            ..flags.settings(capabilities, registry_client.clone(), &telemetry)
        },
    })
    .await;
    let run_result = if is_yaml {
        v1_delegate::with_refusal_hint(run_result, &args.package)
    } else {
        run_result
    };
    if let Ok(outcome) = &run_result {
        run_telemetry.set_ended(outcome);
    }
    let llm_usage_output_error = match args.llm_usage_output.as_deref() {
        Some(path) => llm_usage::write_llm_usage_output(path, &[]),
        None => Ok(()),
    }
    .err();

    // Telemetry gets step identity and a sanitized reason, never raw error
    // text: errors quote command output, responses, paths and parameters.
    let failure = super::run_telemetry::failure_report(&run_result);
    let duration_ms = super::run_telemetry::run_duration(&run_result, started).as_millis();
    let outcome = match run_result.and_then(|outcome| outcome.ended().map(|_| outcome)) {
        Ok(outcome) => outcome,
        Err(e) => {
            let error_msg = match llm_usage_output_error.as_ref() {
                None => format!("Workflow execution failed: {}", failure.message),
                Some(_) => format!(
                    "Workflow execution failed: {}; additionally failed to write LLM usage",
                    failure.message
                ),
            };
            let failure_kind = failure.failure_kind;
            // Not for a run that was refused, paused, canceled or rejected.
            if failure_kind.is_some_and(|kind| kind != "approval_not_given") {
                if let Some(hint) = param_hints.as_ref().and_then(|hints| hints.after_failure()) {
                    eprintln!("\n{hint}");
                }
            }
            send_completed_event(
                &telemetry,
                &run_telemetry,
                CodemodRunOutcome::Failed(FailureReport {
                    message: error_msg.clone(),
                    ..failure
                }),
                duration_ms,
            )
            .await;
            // A run that was paused, canceled or rejected did not fail.
            if let Some(kind) = failure_kind {
                send_failure_event(
                    &telemetry,
                    &canonical_codemod_name,
                    Some(&resolved_package.version),
                    kind,
                    &error_msg,
                    Vec::new(),
                )
                .await;
            }
            return Err(e);
        }
    };
    let dry_run = outcome.dry_run;

    if let Some(usage_error) = llm_usage_output_error {
        let error_msg = "Workflow completed but failed to write LLM usage".to_string();
        send_completed_event(
            &telemetry,
            &run_telemetry,
            CodemodRunOutcome::Failed(FailureReport::failed(USAGE_WRITE_FAILED, &error_msg)),
            duration_ms,
        )
        .await;
        send_failure_event(
            &telemetry,
            &canonical_codemod_name,
            Some(&resolved_package.version),
            USAGE_WRITE_FAILED,
            &error_msg,
            Vec::new(),
        )
        .await;
        return Err(anyhow!("{error_msg}: {usage_error}"));
    }

    let files_modified = outcome.files_modified();
    let files_unmodified = outcome.files_unmodified();
    let files_with_errors = outcome.files_with_errors();

    if matches!(outcome.report.ending, Ending::AwaitingApproval(_)) {
        // `workflow resume` reports the success, once there is one.
        send_completed_event(
            &telemetry,
            &run_telemetry,
            CodemodRunOutcome::Failed(failure),
            duration_ms,
        )
        .await;
    } else {
        send_success_events(
            &telemetry,
            &run_telemetry,
            Some(CodemodRunStats::of(&outcome)),
            duration_ms,
        )
        .await;
    }

    if flags.format == OutputFormat::Text {
        if dry_run {
            print_dry_run_summary(files_modified, files_unmodified, files_with_errors);
        } else {
            println!();
            println!("{}", style("Run summary").bold());
            println!("  {:<12} {files_modified}", style("Modified").green());
            println!("  {:<12} {files_unmodified}", style("Unmodified").dim());
            if files_with_errors > 0 {
                println!("  {:<12} {files_with_errors}", style("Errors").red());
            }
            if outcome.counts_are_partial() {
                println!(
                    "  {}",
                    style("Files changed by shell commands or coding agents are not counted.")
                        .dim()
                );
            }
        }
    }

    if crate::utils::report_prompt::should_show_report(
        args.report,
        flags.no_interactive,
        files_modified,
    ) {
        let report = ExecutionReport::build(
            args.package.clone(),
            Some(resolved_package.version.clone()),
            duration_ms as f64,
            dry_run,
            target_path.display().to_string(),
            CLI_VERSION.to_string(),
            files_modified,
            files_unmodified,
            files_with_errors,
            convert_diffs(&outcome.summary.diffs(), &target_path.display().to_string()),
        )
        .with_registry_link_url(Some(
            crate::utils::registry_link::registry_link_url_for_resolved_package(
                &registry_url,
                &resolved_package,
            ),
        ));

        crate::report_server::serve_report(report).await?;
    }

    // Some files failed: exit code 2, after the summary.
    outcome.result()
}

/// The kinds an unattended run of a registry package lacks to start: only
/// what is asked whenever the run gets there (a step in a branch may not run,
/// and is left to the runtime gate), and not a pull request, which is skipped
/// without approval rather than refused.
fn refused_before_start(
    scopes: codemod_workflow::ApprovalScopes,
    given: &[String],
) -> Vec<&'static str> {
    scopes
        .always_asked
        .into_iter()
        .filter(|scope| *scope != "pull-request")
        .filter(|scope| !given.iter().any(|kind| kind == scope))
        .collect()
}

/// Says why an unattended run of a registry package did not start: on
/// stderr for people and agents reading the output, or as one JSON line on
/// stdout with `--format jsonl`.
fn report_unapproved_before_start(
    package: &str,
    missing: &[&str],
    rerun: &str,
    review_url: &str,
    format: OutputFormat,
) {
    if format == OutputFormat::Jsonl {
        println!(
            "{}",
            serde_json::json!({
                "type": "run_refused",
                "reason": "approval-required",
                "needs": missing,
                "rerun": rerun,
                "changed": false,
            })
        );
        return;
    }
    // A private package links to the registry home: no page to review.
    let review_url = (!review_url.ends_with("/registry")).then_some(review_url);
    eprintln!(
        "\n{}",
        crate::approval_refusal::Refusal {
            subject: crate::approval_refusal::Subject::Package(package),
            scopes: missing.to_vec(),
            review_url,
            next: rerun.to_string(),
        }
        .render()
    );
}

/// Runs a 1.x package with codemod 1.x (`--v1`), passing its exit code on.
async fn run_on_v1(
    args: &Command,
    resolved: &butterflow_core::registry::ResolvedPackage,
    workflow_path: &Path,
    disable_analytics: bool,
) -> Result<()> {
    let is_local = ["./", "../", "/"]
        .iter()
        .any(|prefix| args.package.starts_with(prefix));
    let package = if is_local {
        resolved.package_dir.to_string_lossy().into_owned()
    } else {
        // The version 2.0 just resolved, so 1.x runs the same one.
        let mut spec = resolved.spec.clone();
        spec.version = Some(resolved.version.clone());
        butterflow_core::registry::format_package_spec(&spec)
    };
    let interactive = crate::utils::interactive::is_interactive(args.flags.no_interactive);
    // codemod 1.x asks nothing before a step runs: the trust decision this
    // version makes for a registry package is made here.
    if v1_delegate::refuses_unattended(
        butterflow_core::registry::is_local_source(&args.package),
        interactive,
        args.start.approve_all(),
    ) {
        eprintln!(
            "\n{}",
            crate::approval_refusal::Refusal {
                subject: crate::approval_refusal::Subject::Package(&args.package),
                scopes: vec![],
                review_url: None,
                next: crate::approval_refusal::approve_all_command(
                    &crate::approval_refusal::this_launcher(),
                    &crate::approval_refusal::this_args(Some(&args.package)),
                    &codemod_workflow::params::secret_params(workflow_path),
                ),
            }
            .render()
        );
        return Err(crate::workflow_exec::WorkflowFailureAlreadyReported.into());
    }
    // One line, on stderr so `--format jsonl` stays clean.
    eprintln!("{}", style(v1_delegate::DEPRECATION_NOTE).yellow());
    let (binary, downloaded) = v1_delegate::resolve_binary().await?;
    if downloaded {
        info!(
            "Downloaded codemod {} to {}",
            v1_delegate::V1_VERSION,
            binary.display()
        );
    }
    let v1_args = v1_delegate::v1_args(&v1_delegate::Passthrough {
        package,
        registry: args.registry.clone(),
        force: args.force,
        // A Pro package may only be dry-run; codemod 1.x checks it too.
        dry_run: args.dry_run || resolved.dry_run_only,
        params: args.params.clone().unwrap_or_default(),
        allow_dirty: args.allow_dirty,
        // codemod 1.x starts in this directory, so a relative target holds.
        target: args.target_path.clone(),
        no_color: args.no_color,
        report: args.report,
        llm_usage_output: args.llm_usage_output.clone(),
        workflow: args.workflow.clone(),
        allow_fs: args.flags.allow_fs,
        allow_fetch: args.flags.allow_fetch,
        allow_child_process: args.flags.allow_child_process,
        no_interactive: !interactive,
        agent: args.flags.agent.clone(),
        install_skill: args.flags.install_skill,
        jsonl: args.flags.format == OutputFormat::Jsonl,
        verbose: log::log_enabled!(log::Level::Debug),
        disable_analytics,
    });
    debug!("Running {} {:?}", binary.display(), v1_args);
    match v1_delegate::run(&binary, &v1_args)? {
        0 => Ok(()),
        exit_code => Err(crate::workflow_exec::FailedByWorkflow { exit_code }.into()),
    }
}

/// Returns an error for a failed legacy codemod command.
fn legacy_command_error(exit_code: Option<i32>) -> anyhow::Error {
    anyhow!(
        "Legacy codemod command failed with exit code: {:?}",
        exit_code
    )
}

fn load_codemod_manifest(codemod_config_path: &Path) -> Result<Option<CodemodManifest>> {
    if !codemod_config_path.exists() {
        return Ok(None);
    }

    let codemod_config_content = fs::read_to_string(codemod_config_path)?;
    let codemod_config: CodemodManifest = serde_yaml::from_str(&codemod_config_content)
        .map_err(|e| anyhow!("Failed to parse codemod.yaml: {}", e))?;
    Ok(Some(codemod_config))
}

fn workflow_path_for_run(
    package_dir: &Path,
    manifest: Option<&CodemodManifest>,
    workflow_name: Option<&str>,
) -> Result<PathBuf> {
    if let Some(manifest) = manifest {
        if workflow_name.is_some() {
            return Ok(select_workflow_path(package_dir, manifest, workflow_name)?.path);
        }
        return default_workflow_path(package_dir, manifest);
    }

    if workflow_name.is_some() {
        return Err(anyhow!(
            "Cannot select a named workflow without a codemod.yaml manifest."
        ));
    }
    butterflow_core::package_workflows::locate_workflow(package_dir, None)
        .map_err(|error| anyhow!(error))
}

fn select_workflow_for_run(
    package_dir: &Path,
    manifest: Option<&CodemodManifest>,
    workflow_name: Option<&str>,
    no_interactive: bool,
) -> Result<(PathBuf, Option<String>)> {
    let Some(manifest) = manifest else {
        let path = workflow_path_for_run(package_dir, None, workflow_name)?;
        return Ok((path, None));
    };

    if let Some(name) = workflow_name {
        let resolved = select_workflow_path(package_dir, manifest, Some(name))?;
        return Ok((resolved.path, Some(resolved.entry.name)));
    }

    let entries = manifest.resolved_workflows()?;
    if entries.len() == 1 {
        // One workflow: the file `workflow run` would pick too, which for a
        // manifest that names none is the first default file present.
        let entry = entries.into_iter().next().unwrap();
        let path = butterflow_core::package_workflows::locate_workflow(package_dir, None)
            .map_err(|error| anyhow!(error))?;
        return Ok((path, Some(entry.name)));
    }

    if !crate::utils::interactive::is_interactive(no_interactive) || !io::stdout().is_terminal() {
        let entry = manifest.default_workflow()?;
        return Ok((package_dir.join(&entry.path), Some(entry.name)));
    }

    let chosen = prompt_workflow_selection(&entries)?;
    let path = package_dir.join(&chosen.path);
    Ok((path, Some(chosen.name)))
}

fn prompt_workflow_selection(
    entries: &[crate::utils::manifest::WorkflowEntry],
) -> Result<crate::utils::manifest::WorkflowEntry> {
    let labels: Vec<String> = entries
        .iter()
        .map(|entry| {
            let suffix = match (&entry.description, entry.default) {
                (Some(desc), true) => format!(" — {desc} (default)"),
                (Some(desc), false) => format!(" — {desc}"),
                (None, true) => " (default)".to_string(),
                (None, false) => String::new(),
            };
            format!("{}{}", entry.name, suffix)
        })
        .collect();
    let default_idx = entries.iter().position(|e| e.default).unwrap_or(0);

    let selected = inquire::Select::new("Select a workflow to run:", labels.clone())
        .with_starting_cursor(default_idx)
        .prompt()
        .map_err(|e| anyhow!("Workflow selection cancelled: {e}"))?;
    let index = labels
        .iter()
        .position(|l| l == &selected)
        .ok_or_else(|| anyhow!("Internal error: workflow selection mismatch"))?;
    Ok(entries[index].clone())
}

fn missing_workflow_error(package_id: &str, workflow_path: &Path) -> anyhow::Error {
    anyhow!(
        "Package `{}` is missing required workflow file at {}.",
        package_id,
        workflow_path.display()
    )
}

pub async fn run_legacy_codemod_with_raw_args(raw_args: &[String]) -> Result<()> {
    let mut cmd = if cfg!(target_os = "windows") {
        let mut cmd = ProcessCommand::new("cmd");
        cmd.args(["/C", "npx", "codemod@legacy"]);
        cmd.args(raw_args);
        cmd
    } else {
        let mut cmd = ProcessCommand::new("npx");
        cmd.arg("codemod@legacy");
        cmd.args(raw_args);
        cmd
    };

    let is_non_interactive = raw_args.iter().any(|arg| arg == "--no-interactive");

    if is_non_interactive {
        // Disable interactive features for CI/headless environments
        cmd.env("CI", "true")
            .env("TERM", "dumb")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
    }

    info!(
        "Executing: {} with args: {:?}",
        if cfg!(target_os = "windows") {
            "cmd /C npx codemod@legacy"
        } else {
            "npx codemod@legacy"
        },
        cmd.get_args().collect::<Vec<_>>()
    );

    if is_non_interactive {
        let output = cmd.output()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let filtered_stdout = strip_ansi_codes(&stdout);
        let filtered_stderr = strip_ansi_codes(&stderr);

        if !filtered_stdout.is_empty() {
            print!("{filtered_stdout}");
        }
        if !filtered_stderr.is_empty() {
            eprint!("{filtered_stderr}");
        }

        if !output.status.success() {
            return Err(legacy_command_error(output.status.code()));
        }
    } else {
        let status = cmd.status()?;
        if !status.success() {
            return Err(legacy_command_error(status.code()));
        }
    }

    Ok(())
}

async fn run_legacy_codemod(args: &Command, disable_analytics: bool) -> Result<()> {
    // If dry-run mode, use JSON output and generate diffs ourselves
    if args.dry_run {
        return run_legacy_codemod_with_diff(args, disable_analytics).await;
    }

    let mut legacy_args = vec![args.package.clone()];
    if let Some(target_path) = args.target_path.as_ref() {
        legacy_args.push("--target".to_string());
        legacy_args.push(target_path.to_string_lossy().to_string());
    }
    if args.allow_dirty {
        legacy_args.push("--skip-git-check".to_string());
    }
    if args.flags.no_interactive {
        legacy_args.push("--no-interactive".to_string());
    }
    if disable_analytics {
        legacy_args.push("--no-telemetry".to_string());
    }
    run_legacy_codemod_with_raw_args(&legacy_args).await
}

/// Run legacy codemod in dry-run mode with diff output
async fn run_legacy_codemod_with_diff(args: &Command, disable_analytics: bool) -> Result<()> {
    let mut legacy_args = vec![args.package.clone()];
    if let Some(target_path) = args.target_path.as_ref() {
        legacy_args.push("--target".to_string());
        legacy_args.push(target_path.to_string_lossy().to_string());
    }
    legacy_args.push("--dry".to_string());
    legacy_args.push("--mode".to_string());
    legacy_args.push("json".to_string());
    legacy_args.push("--no-interactive".to_string());
    if args.allow_dirty {
        legacy_args.push("--skip-git-check".to_string());
    }
    if disable_analytics {
        legacy_args.push("--no-telemetry".to_string());
    }

    // Build command
    let mut cmd = if cfg!(target_os = "windows") {
        let mut cmd = ProcessCommand::new("cmd");
        cmd.args(["/C", "npx", "codemod@legacy"]);
        cmd.args(&legacy_args);
        cmd
    } else {
        let mut cmd = ProcessCommand::new("npx");
        cmd.arg("codemod@legacy");
        cmd.args(&legacy_args);
        cmd
    };

    // Capture output
    cmd.env("CI", "true")
        .env("TERM", "dumb")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());

    info!(
        "Executing legacy codemod with JSON output: {:?}",
        cmd.get_args().collect::<Vec<_>>()
    );

    let output = cmd.output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Print stderr (contains progress info)
    if !stderr.is_empty() {
        let filtered_stderr = strip_ansi_codes(&stderr);
        eprint!("{}", filtered_stderr);
    }

    // Try to find JSON array in stdout (it may have other output before it)
    let json_start = stdout.find('[');
    let json_end = stdout.rfind(']');

    if let (Some(start), Some(end)) = (json_start, json_end) {
        let json_str = &stdout[start..=end];

        match serde_json::from_str::<Vec<LegacyFileChange>>(json_str) {
            Ok(changes) => {
                let diff_config = DiffConfig::with_color_control(args.no_color);

                let mut total_additions = 0;
                let mut total_deletions = 0;
                let files_modified = changes.len();

                for change in &changes {
                    if change.kind == "updateFile" {
                        let path = PathBuf::from(&change.old_path);
                        let diff = generate_unified_diff(
                            &path,
                            &change.old_data,
                            &change.new_data,
                            &diff_config,
                            DiffMetadata::default(),
                        );
                        diff.print();
                        total_additions += diff.additions;
                        total_deletions += diff.deletions;
                    }
                }

                println!();
                println!("{}", style("Dry run summary").bold());
                println!(
                    "  {:<12} {}",
                    style("Would modify").yellow(),
                    format_file_count(files_modified)
                );
                println!(
                    "  {:<12} +{} -{}",
                    style("Changes").cyan(),
                    total_additions,
                    total_deletions
                );
            }
            Err(e) => {
                // JSON parsing failed, print raw output
                info!("Failed to parse JSON output: {}", e);
                let filtered_stdout = strip_ansi_codes(&stdout);
                if !filtered_stdout.is_empty() {
                    print!("{}", filtered_stdout);
                }
            }
        }
    } else {
        // No JSON found, print raw output
        let filtered_stdout = strip_ansi_codes(&stdout);
        if !filtered_stdout.is_empty() {
            print!("{}", filtered_stdout);
        }
    }

    if !output.status.success() {
        return Err(legacy_command_error(output.status.code()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_with_workflow(workflow: &str) -> CodemodManifest {
        CodemodManifest {
            schema_version: "1.0".to_string(),
            name: "sample".to_string(),
            version: "0.1.0".to_string(),
            description: "sample".to_string(),
            author: "codemod".to_string(),
            license: None,
            copyright: None,
            repository: None,
            homepage: None,
            bugs: None,
            registry: None,
            workflow: Some(workflow.to_string()),
            workflows: None,
            targets: None,
            dependencies: None,
            keywords: None,
            category: None,
            readme: None,
            changelog: None,
            documentation: None,
            validation: None,
            capabilities: None,
        }
    }

    #[test]
    fn test_legacy_file_change_deserialization() {
        let json = r#"{
            "kind": "updateFile",
            "oldPath": "/path/to/file.js",
            "oldData": "const x = 1;",
            "newData": "const x = 2;"
        }"#;

        let change: LegacyFileChange = serde_json::from_str(json).unwrap();
        assert_eq!(change.kind, "updateFile");
        assert_eq!(change.old_path, "/path/to/file.js");
        assert_eq!(change.old_data, "const x = 1;");
        assert_eq!(change.new_data, "const x = 2;");
    }

    #[test]
    fn test_legacy_file_change_array_deserialization() {
        let json = r#"[
            {
                "kind": "updateFile",
                "oldPath": "/path/to/file1.js",
                "oldData": "import { it } from 'jest';",
                "newData": "import { it } from 'vitest';"
            },
            {
                "kind": "updateFile",
                "oldPath": "/path/to/file2.js",
                "oldData": "jest.fn()",
                "newData": "vi.fn()"
            }
        ]"#;

        let changes: Vec<LegacyFileChange> = serde_json::from_str(json).unwrap();
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0].old_path, "/path/to/file1.js");
        assert_eq!(changes[1].old_path, "/path/to/file2.js");
    }

    #[test]
    fn test_extract_json_from_mixed_output() {
        // Simulates output with stderr noise before JSON
        let mixed_output = r#"- Fetching "jest/vitest"...
✔ Successfully fetched "jest/vitest" from local cache.
[
  {
    "kind": "updateFile",
    "oldPath": "/path/to/test.js",
    "oldData": "old content",
    "newData": "new content"
  }
]"#;

        let json_start = mixed_output.find('[');
        let json_end = mixed_output.rfind(']');

        assert!(json_start.is_some());
        assert!(json_end.is_some());

        let json_str = &mixed_output[json_start.unwrap()..=json_end.unwrap()];
        let changes: Vec<LegacyFileChange> = serde_json::from_str(json_str).unwrap();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].kind, "updateFile");
        assert_eq!(changes[0].old_path, "/path/to/test.js");
    }

    #[test]
    fn an_unattended_run_starts_without_approvals_it_may_not_need() {
        let scopes = codemod_workflow::ApprovalScopes {
            asked: vec!["shell", "http", "agent", "pull-request"],
            always_asked: vec!["shell", "agent", "pull-request"],
        };
        assert_eq!(
            [
                refused_before_start(scopes.clone(), &[]),
                refused_before_start(scopes.clone(), &["shell".to_string()]),
                refused_before_start(scopes, &["shell".to_string(), "agent".to_string()]),
            ],
            [vec!["shell", "agent"], vec!["agent"], vec![]]
        );
    }

    #[test]
    fn test_workflow_path_for_run_prefers_manifest_workflow_path() {
        let package_dir = Path::new("/tmp/sample");
        let manifest = manifest_with_workflow("custom/workflow.yaml");

        let workflow_path = workflow_path_for_run(package_dir, Some(&manifest), None).unwrap();
        assert_eq!(workflow_path, package_dir.join("custom/workflow.yaml"));
    }

    fn manifest_with_named_workflows(entries: Vec<(&str, &str, bool)>) -> CodemodManifest {
        let mut manifest = manifest_with_workflow("workflow.yaml");
        manifest.workflow = None;
        manifest.workflows = Some(
            entries
                .into_iter()
                .map(
                    |(name, path, default)| crate::utils::manifest::WorkflowEntry {
                        name: name.to_string(),
                        path: path.to_string(),
                        description: None,
                        default,
                    },
                )
                .collect(),
        );
        manifest
    }

    #[test]
    fn test_workflow_path_for_run_uses_default_when_no_workflow_name() {
        let package_dir = Path::new("/tmp/multi");
        let manifest = manifest_with_named_workflows(vec![
            ("plain", "workflow.yaml", true),
            ("sharded", "workflows/sharded.yaml", false),
        ]);

        let path = workflow_path_for_run(package_dir, Some(&manifest), None).unwrap();
        assert_eq!(path, package_dir.join("workflow.yaml"));
    }

    #[test]
    fn test_workflow_path_for_run_resolves_named_workflow() {
        let package_dir = Path::new("/tmp/multi");
        let manifest = manifest_with_named_workflows(vec![
            ("plain", "workflow.yaml", true),
            ("sharded", "workflows/sharded.yaml", false),
        ]);

        let path = workflow_path_for_run(package_dir, Some(&manifest), Some("sharded")).unwrap();
        assert_eq!(path, package_dir.join("workflows/sharded.yaml"));
    }

    #[test]
    fn test_workflow_path_for_run_unknown_workflow_errors() {
        let package_dir = Path::new("/tmp/multi");
        let manifest = manifest_with_named_workflows(vec![
            ("plain", "workflow.yaml", true),
            ("sharded", "workflows/sharded.yaml", false),
        ]);

        let err = workflow_path_for_run(package_dir, Some(&manifest), Some("missing")).unwrap_err();
        assert!(err.to_string().contains("not found"));
    }

    #[test]
    fn test_missing_workflow_error_mentions_expected_path() {
        let error = missing_workflow_error("@codemod/any", Path::new("/tmp/any/workflow.yaml"));
        let message = error.to_string();

        assert!(message.contains("missing required workflow file"));
        assert!(message.contains("/tmp/any/workflow.yaml"));
    }

    #[test]
    fn telemetry_uses_canonical_registry_name_instead_of_requested_alias() {
        let metadata = RegistryPackageMetadata {
            registry_base_url: "https://app.codemod.com".to_string(),
            package_web_path: "@codemod/react/19/migration-recipe".to_string(),
            access: Some("public".to_string()),
        };

        assert_eq!(
            telemetry_codemod_name(Some(&metadata), "@alias/react-migration@1.2.3"),
            "@codemod/react/19/migration-recipe"
        );
    }
}
