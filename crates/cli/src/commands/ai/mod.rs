use crate::commands::harness_adapter::{
    current_file_fingerprints, install_next_steps, install_sdk_migration_skill, mcp_config_path,
    mcp_entry_left_out_by_user, mcs_install_files_to_overwrite, persist_managed_install_state,
    read_managed_install_state, recorded_file_fingerprints, remove_periodic_update_trigger,
    remove_sdk_migration_skill, resolve_adapter, resolve_install_scope,
    runtime_paths_for_execution, sdk_migration_previously_installed, skill_discovery_guide_paths,
    skill_discovery_guides_missing_section, upsert_mcs_command_entrypoints_with_runtime,
    upsert_periodic_update_trigger, upsert_skill_discovery_guides_with_command_status, Harness,
    HarnessAdapterError, InstallRequest, InstallScope, InstalledSkill, ManagedComponentKind,
    ManagedComponentSnapshot, OutputFormat, PeriodicUpdatePolicy,
    PeriodicUpdateTriggerUpsertResult, ResolvedAdapter, SdkMigrationInstall, VerificationCheck,
    VerificationStatus, WrittenFiles, CODEMOD_MCP_COMPONENT_ID, CODEMOD_REMOTE_MCP_URL,
};
use crate::commands::output::{
    exit_adapter_error, format_output_path, prompt_for_overwrite_confirmation, prompt_yes_no,
    KEPT_EXISTING_SKILL_FILES,
};
use crate::commands::TelemetrySenderExt;
use crate::feedback;
use crate::{TelemetrySenderMutex, CLI_VERSION};
use anyhow::{bail, Result};
use clap::{Args, Subcommand};
use codemod_telemetry::send_event::BaseEvent;
use inquire::Select;
use std::collections::HashMap;
use std::fmt;
use std::io::IsTerminal;
use std::path::PathBuf;

mod cli_tools;
mod update;

use update::auto_safe::maybe_apply_auto_safe_updates;
use update::output::{
    build_install_output, build_list_output, print_install_output, print_list_output,
    BuildInstallOutputInput,
};
use update::policy::{
    resolve_update_policy_context, UpdatePolicyResolveOptions, DEFAULT_UPDATE_SOURCE,
};
use update::reconcile::{build_component_reconcile_decisions, update_policy_runtime_message};
use update::types::{
    AutoSafeComponentStatus, UpdatePolicyMode, MANAGED_UPDATE_POLICY_LOCAL_SOURCE,
};
#[derive(Args, Debug)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
#[command(
    about = "Install Codemod AI integrations, or run update/list subcommands (experimental)",
    after_help = "Run `codemod ai` without a subcommand to install Codemod integrations."
)]
pub struct Command {
    #[command(subcommand)]
    action: Option<AiAction>,
    /// Opt in to anonymous Codemod AI and MCP feedback for this OS user
    #[arg(long, global = true)]
    allow_feedback: bool,
    #[command(flatten)]
    install: InstallCommand,
}

#[derive(Subcommand, Debug)]
enum AiAction {
    /// Dump AST nodes for source code from stdin or a file
    DumpAst(cli_tools::DumpAstCommand),
    /// Print tree-sitter node types for a language
    NodeTypes(cli_tools::NodeTypesCommand),
    /// List, read, or search Codemod AI documentation resources
    Docs(cli_tools::DocsCommand),
    /// List MCP-equivalent tools exposed by the CLI
    Tools(cli_tools::ToolsCommand),
    /// Show metadata for one MCP-equivalent tool
    Tool(cli_tools::ToolCommand),
    /// Call an MCP-equivalent tool with JSON input
    Call(cli_tools::CallCommand),
    /// List MCP-equivalent resources exposed by the CLI
    Resources(cli_tools::ResourcesCommand),
    /// Read one MCP-equivalent resource by URI or name
    Resource(cli_tools::ResourceCommand),
    /// Reconcile/apply managed updates; falls back to install when not installed yet
    Update(UpdateCommand),
    /// List installed codemod skills for a harness
    List(ListCommand),
    /// Submit short anonymous platform feedback after recording consent
    Feedback(FeedbackCommand),
}

#[derive(Args, Debug)]
struct InstallCommand {
    /// Target harness adapter
    #[arg(long, value_enum, default_value_t = Harness::Auto)]
    harness: Harness,
    /// Disable interactive install wizard prompts
    #[arg(long)]
    no_interactive: bool,
    /// Install into current repo workspace
    #[arg(long, conflicts_with = "user")]
    project: bool,
    /// Install into user-level skills path
    #[arg(long, conflicts_with = "project")]
    user: bool,
    /// Overwrite existing skill files
    #[arg(long)]
    force: bool,
    /// Also install the sdk-migration skill, for authoring codemods for an SDK upgrade
    #[arg(long)]
    sdk_migration: bool,
    /// Add the Codemod section to AGENTS.md (CLAUDE.md for Claude Code) without asking
    #[arg(long)]
    agents_md: bool,
    /// Remove a skill codemod ai added (files you changed since are kept)
    #[arg(
        long,
        value_enum,
        value_name = "SKILL",
        conflicts_with = "sdk_migration"
    )]
    remove: Option<RemovableSkill>,
    /// Set by the update runner: nobody ran this by hand
    #[arg(long = "update-check", hide = true)]
    update_check: bool,
    /// Internal mode switch used by `ai update`
    #[arg(skip)]
    update: bool,
    /// Managed update policy for this install and periodic harness checks
    #[arg(long, value_enum, default_value_t = UpdatePolicyMode::AutoSafe)]
    update_policy: UpdatePolicyMode,
    /// Remote source for managed update metadata: local, registry, or absolute URL
    #[arg(long, default_value = DEFAULT_UPDATE_SOURCE)]
    update_source: String,
    /// Require signed remote manifests for this install execution
    #[arg(long, conflicts_with = "allow_unsigned_manifest")]
    require_signed_manifest: bool,
    /// Allow unsigned remote manifests for this install execution
    #[arg(long, conflicts_with = "require_signed_manifest")]
    allow_unsigned_manifest: bool,
    /// Output format
    #[arg(long, value_enum, default_value_t = OutputFormat::Logs)]
    format: OutputFormat,
}

#[derive(Args, Debug)]
struct UpdateCommand {
    /// Target harness adapter
    #[arg(long, value_enum, default_value_t = Harness::Auto)]
    harness: Harness,
    /// Disable interactive install wizard prompts
    #[arg(long)]
    no_interactive: bool,
    /// Update within current repo workspace scope
    #[arg(long, conflicts_with = "user")]
    project: bool,
    /// Update within user-level scope
    #[arg(long, conflicts_with = "project")]
    user: bool,
    /// If fallback install is needed, overwrite existing skill files
    #[arg(long)]
    force: bool,
    /// Managed update policy for this update execution
    #[arg(long, value_enum, default_value_t = UpdatePolicyMode::AutoSafe)]
    update_policy: UpdatePolicyMode,
    /// Remote source for managed update metadata: local, registry, or absolute URL
    #[arg(long, default_value = DEFAULT_UPDATE_SOURCE)]
    update_source: String,
    /// Require signed remote manifests for this update execution
    #[arg(long, conflicts_with = "allow_unsigned_manifest")]
    require_signed_manifest: bool,
    /// Allow unsigned remote manifests for this update execution
    #[arg(long, conflicts_with = "require_signed_manifest")]
    allow_unsigned_manifest: bool,
    /// Output format
    #[arg(long, value_enum, default_value_t = OutputFormat::Logs)]
    format: OutputFormat,
}

impl From<&UpdateCommand> for InstallCommand {
    fn from(value: &UpdateCommand) -> Self {
        Self {
            harness: value.harness,
            no_interactive: value.no_interactive,
            project: value.project,
            user: value.user,
            force: value.force,
            sdk_migration: false,
            agents_md: false,
            remove: None,
            update_check: false,
            update: true,
            update_policy: value.update_policy,
            update_source: value.update_source.clone(),
            require_signed_manifest: value.require_signed_manifest,
            allow_unsigned_manifest: value.allow_unsigned_manifest,
            format: value.format,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
enum RemovableSkill {
    /// The opt-in sdk-migration skill
    SdkMigration,
}

#[derive(Args, Debug)]
struct ListCommand {
    /// Target harness adapter
    #[arg(long, value_enum, default_value_t = Harness::Auto)]
    harness: Harness,
    /// Output format
    #[arg(long, value_enum, default_value_t = OutputFormat::Logs)]
    format: OutputFormat,
}

#[derive(Args, Debug)]
struct FeedbackCommand {
    /// Thematic feedback category, for example jssg, workflow, ai-docs, mcp, cli, registry, or other
    #[arg(long, value_name = "CATEGORY")]
    category: String,
    /// Short feedback message to submit anonymously
    #[arg(long, value_name = "TEXT")]
    message: String,
}

pub async fn handler(args: &Command, telemetry: TelemetrySenderMutex) -> Result<()> {
    eprintln!("{}", crate::experimental_notice("codemod ai"));
    feedback::persist_feedback_consent_if_requested(args.allow_feedback)?;

    let result = match &args.action {
        None => {
            let command = &args.install;
            handle_install_like_action(
                command,
                &telemetry,
                "aiMcsInstalled",
                "codemod.ai.install",
                command.harness,
            )
            .await
        }
        Some(AiAction::Update(command)) => {
            let install_like_command = InstallCommand::from(command);
            handle_install_like_action(
                &install_like_command,
                &telemetry,
                "aiMcsUpdated",
                "codemod.ai.update",
                command.harness,
            )
            .await
        }
        Some(AiAction::DumpAst(command)) => cli_tools::handle_dump_ast(command).await,
        Some(AiAction::NodeTypes(command)) => cli_tools::handle_node_types(command).await,
        Some(AiAction::Docs(command)) => cli_tools::handle_docs(command).await,
        Some(AiAction::Tools(command)) => cli_tools::handle_tools(command),
        Some(AiAction::Tool(command)) => cli_tools::handle_tool(command),
        Some(AiAction::Call(command)) => cli_tools::handle_call(command).await,
        Some(AiAction::Resources(command)) => cli_tools::handle_resources(command),
        Some(AiAction::Resource(command)) => cli_tools::handle_resource(command).await,
        Some(AiAction::Feedback(command)) => handle_feedback_command(command).await,
        Some(AiAction::List(command)) => {
            let resolved_adapter = resolve_adapter(command.harness).unwrap_or_else(|error| {
                exit_adapter_error(error, command.format);
            });
            let listed_skills = resolved_adapter
                .adapter
                .list_skills()
                .unwrap_or_else(|error| {
                    exit_adapter_error(error, command.format);
                });
            let output = build_list_output(
                resolved_adapter.harness,
                listed_skills,
                resolved_adapter.warnings,
            );
            print_list_output(&output, command.format)?;
            send_ai_list_event(
                &telemetry,
                command.harness,
                resolved_adapter.harness,
                command.format,
                output.skills.len(),
                output.warnings.len(),
            )
            .await;
            Ok(())
        }
    };

    if result.is_ok() && !matches!(args.action, Some(AiAction::Feedback(_))) {
        send_ai_feedback_event(args);
    }

    result
}

fn send_ai_feedback_event(args: &Command) {
    let (event, command_name) = match &args.action {
        None => ("install", "codemod.ai.install"),
        Some(AiAction::Update(_)) => ("update", "codemod.ai.update"),
        Some(AiAction::DumpAst(_)) => ("dump_ast", "codemod.ai.dump_ast"),
        Some(AiAction::NodeTypes(_)) => ("node_types", "codemod.ai.node_types"),
        Some(AiAction::Docs(_)) => ("docs", "codemod.ai.docs"),
        Some(AiAction::Tools(_)) => ("tools", "codemod.ai.tools"),
        Some(AiAction::Tool(_)) => ("tool", "codemod.ai.tool"),
        Some(AiAction::Call(_)) => ("call", "codemod.ai.call"),
        Some(AiAction::Resources(_)) => ("resources", "codemod.ai.resources"),
        Some(AiAction::Resource(_)) => ("resource", "codemod.ai.resource"),
        Some(AiAction::List(_)) => ("list", "codemod.ai.list"),
        Some(AiAction::Feedback(_)) => ("feedback", "codemod.ai.feedback"),
    };

    let event = event.to_string();
    let metadata = HashMap::from([("command".to_string(), command_name.to_string())]);
    let _handle = tokio::spawn(async move {
        feedback::send_anonymous_feedback_event("cli-ai", &event, metadata).await;
    });
}

async fn handle_feedback_command(command: &FeedbackCommand) -> Result<()> {
    let category = command.category.trim();
    let message = command.message.trim();

    if category.is_empty() {
        bail!("Feedback category cannot be empty.");
    }

    if category.len() > 64
        || !category.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')
        })
    {
        bail!("Feedback category must be 64 characters or fewer and contain only letters, numbers, '.', '_', or '-'.");
    }

    if message.is_empty() {
        bail!("Feedback message cannot be empty.");
    }

    if message.chars().count() > 40000 {
        bail!("Feedback message must be 40000 characters or fewer.");
    }

    let consented_at = feedback::persist_feedback_consent()?;
    feedback::submit_anonymous_feedback(category.to_string(), message.to_string()).await?;

    match consented_at {
        Some(consented_at) => {
            println!("Anonymous feedback submitted. Feedback consent recorded at {consented_at}.")
        }
        None => println!("Anonymous feedback submitted."),
    }

    Ok(())
}

async fn handle_install_like_action(
    command: &InstallCommand,
    telemetry: &TelemetrySenderMutex,
    event_kind: &'static str,
    command_name: &'static str,
    requested_harness: Harness,
) -> Result<()> {
    let mut install_inputs = resolve_install_inputs(command).unwrap_or_else(|error| {
        exit_adapter_error(error, command.format);
    });
    let resolved_adapter = resolve_adapter(install_inputs.harness).unwrap_or_else(|error| {
        exit_adapter_error(error, command.format);
    });
    if let Some(skill) = command.remove {
        return handle_remove(
            skill,
            &resolved_adapter,
            install_inputs.scope,
            command.format,
        );
    }
    install_inputs.unattended = is_unattended(command, install_inputs.interactive);
    let ask = install_inputs.interactive && !command.update;
    install_inputs.sdk_migration = command.sdk_migration
        || sdk_migration_previously_installed(resolved_adapter.harness, install_inputs.scope)
        || (ask
            && prompt_yes_no(
                "Also add the sdk-migration skill? It helps write codemods for an SDK upgrade.",
                false,
            )
            .unwrap_or_else(|error| exit_adapter_error(error, command.format)));
    install_inputs.create_agent_guides = command.agents_md || {
        let missing = if ask {
            skill_discovery_guides_missing_section(resolved_adapter.harness, install_inputs.scope)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        !missing.is_empty()
            && prompt_yes_no(
                &format!(
                    "Add a short Codemod section to {} so {} finds the skill?",
                    missing
                        .iter()
                        .map(|path| format_output_path(path))
                        .collect::<Vec<_>>()
                        .join(" and "),
                    resolved_adapter.harness.display_name()
                ),
                true,
            )
            .unwrap_or_else(|error| exit_adapter_error(error, command.format))
    };
    if ask && !install_inputs.force {
        let files_to_overwrite = mcs_install_files_to_overwrite(
            resolved_adapter.harness,
            install_inputs.scope,
            install_inputs.sdk_migration,
        )
        .unwrap_or_else(|error| exit_adapter_error(error, command.format));
        if !files_to_overwrite.is_empty() {
            install_inputs.force = prompt_for_overwrite_confirmation(&files_to_overwrite)
                .unwrap_or_else(|error| exit_adapter_error(error, command.format));
            if !install_inputs.force {
                eprintln!("{KEPT_EXISTING_SKILL_FILES}");
                return Ok(());
            }
        }
    }
    let update_policy = resolve_update_policy_context(&UpdatePolicyResolveOptions {
        mode: install_inputs.update_policy,
        remote_source: install_inputs.update_source.clone(),
        require_signed_manifest: install_inputs.require_signed_manifest,
    })
    .await
    .unwrap_or_else(|error| {
        exit_adapter_error(
            HarnessAdapterError::InstallFailed(format!("failed to resolve update policy: {error}")),
            command.format,
        )
    });
    let mut warnings = resolved_adapter.warnings.clone();
    let mut messages = Vec::new();
    warnings.extend(update_policy.warnings.iter().cloned());
    if let Some(warning) =
        goose_project_scope_command_warning(resolved_adapter.harness, install_inputs.scope)
    {
        warnings.push(warning);
    }
    let previous_files = if command.update {
        PreviousFiles::default()
    } else {
        PreviousFiles::capture(resolved_adapter.harness, install_inputs.scope)
    };
    // `codemod ai update` with managed state writes no files itself: only the
    // updates applied below do.
    let mut setup_ran = true;
    let (installed, mut managed_components) = if command.update {
        let mut managed_state =
            read_managed_install_state(resolved_adapter.harness, install_inputs.scope)
                .unwrap_or_else(|error| {
                    exit_adapter_error(error, command.format);
                });
        if managed_state.is_none() && !install_inputs.scope_explicit {
            let alternate = alternate_scope(install_inputs.scope);
            let alternate_state = read_managed_install_state(resolved_adapter.harness, alternate)
                .unwrap_or_else(|error| {
                    exit_adapter_error(error, command.format);
                });
            if let Some(found_state) = alternate_state {
                messages.push(format!(
                    "No managed state found for `{}` scope; using existing `{}` scope state.",
                    install_inputs.scope.as_str(),
                    alternate.as_str()
                ));
                install_inputs.scope = alternate;
                managed_state = Some(found_state);
            }
        }
        if let Some(managed_state) = managed_state {
            messages.push(format!(
                "Loaded managed state from: {}",
                format_output_path(&managed_state.path)
            ));
            setup_ran = false;
            (Vec::new(), managed_state.components)
        } else {
            messages.push(
                "No managed install state found; running install fallback before update."
                    .to_string(),
            );
            run_install_flow(
                &resolved_adapter,
                &install_inputs,
                command.format,
                &previous_files,
                &mut messages,
                &mut warnings,
            )
        }
    } else {
        run_install_flow(
            &resolved_adapter,
            &install_inputs,
            command.format,
            &previous_files,
            &mut messages,
            &mut warnings,
        )
    };
    let component_decisions = build_component_reconcile_decisions(
        &update_policy,
        resolved_adapter.harness,
        &managed_components,
    );
    // Setup has just written the files, so the state's fingerprints are older.
    let mut fingerprints =
        recorded_file_fingerprints(resolved_adapter.harness, install_inputs.scope)
            .unwrap_or_else(|error| exit_adapter_error(error, command.format));
    if setup_ran {
        fingerprints.extend(current_file_fingerprints(&managed_components));
    }
    let auto_safe_apply = maybe_apply_auto_safe_updates(
        &update_policy,
        &component_decisions,
        &managed_components,
        &fingerprints,
    )
    .await;

    // A later online or offline check must compare with what was actually
    // installed, not the previous bundled version or a stale SKILL.md marker.
    if let Some(result) = &auto_safe_apply.result {
        for component in managed_components
            .iter_mut()
            .filter(|component| component.kind == ManagedComponentKind::Skill)
        {
            if result.components.iter().any(|applied| {
                applied.id == component.id && applied.status == AutoSafeComponentStatus::Applied
            }) {
                component.version = component_decisions
                    .iter()
                    .find(|decision| decision.id == component.id)
                    .and_then(|decision| decision.remote_version.clone());
            }
        }
    }

    warnings.extend(auto_safe_apply.warnings.iter().cloned());
    if command.update {
        messages
            .push("Executed managed update reconciliation for existing components.".to_string());
    }
    let written = if setup_ran {
        WrittenFiles::Setup(&auto_safe_apply.written_files)
    } else {
        WrittenFiles::Only(&auto_safe_apply.written_files)
    };
    let incomplete = auto_safe_apply
        .result
        .as_ref()
        .is_some_and(|result| result.incomplete_rollback.is_some());
    let managed_state = if incomplete {
        // Setup would fingerprint everything currently on disk, which would
        // claim the partial update as an owned install.
        None
    } else {
        match persist_managed_install_state(
            resolved_adapter.harness,
            install_inputs.scope,
            &managed_components,
            written,
        ) {
            Ok(state_write) => Some(state_write),
            Err(error) => {
                warnings.push(format!(
                    "Installed skills, but failed to persist managed install state: {error}"
                ));
                None
            }
        }
    };
    if let Some(policy_runtime_message) = update_policy_runtime_message(
        &update_policy,
        managed_state.as_ref(),
        auto_safe_apply.result.as_ref(),
    ) {
        messages.push(policy_runtime_message);
    }

    let show_next_steps = if incomplete {
        false
    } else if command.update {
        auto_safe_apply
            .result
            .as_ref()
            .is_some_and(|result| result.applied > 0)
    } else {
        true
    };
    let next_steps = if show_next_steps {
        install_next_steps(resolved_adapter.harness, install_inputs.scope)
    } else {
        Vec::new()
    };
    let output = build_install_output(BuildInstallOutputInput {
        harness: resolved_adapter.harness,
        scope: install_inputs.scope,
        installed,
        managed_state,
        update_policy: &update_policy,
        component_decisions,
        auto_safe_apply: auto_safe_apply.result,
        notes: messages,
        warnings,
        detected_by: resolved_adapter.detected_by.clone(),
        previous_files: &previous_files,
        next_steps,
    });
    print_install_output(&output, command.format)?;
    send_ai_install_event(
        telemetry,
        event_kind,
        command_name,
        requested_harness,
        resolved_adapter.harness,
        &install_inputs,
        &output,
    )
    .await;
    if incomplete {
        bail!("Skill update failed and rollback is incomplete; see recovery details above.");
    }
    Ok(())
}

async fn send_ai_install_event(
    telemetry: &TelemetrySenderMutex,
    event_kind: &'static str,
    command_name: &'static str,
    requested_harness: Harness,
    resolved_harness: Harness,
    inputs: &InstallInputs,
    output: &update::output::InstallSkillsOutput,
) {
    let auto_safe = output.update_policy.auto_safe_apply.as_ref();
    let require_signed_manifest = match inputs.require_signed_manifest {
        Some(true) => "true",
        Some(false) => "false",
        None => "default",
    };
    let update_source_kind =
        if output.update_policy.remote_source == MANAGED_UPDATE_POLICY_LOCAL_SOURCE {
            "local"
        } else if output.update_policy.remote_source.starts_with("registry:") {
            "registry"
        } else if output.update_policy.remote_source.starts_with("url:") {
            "url"
        } else {
            "unknown"
        };

    telemetry
        .send_event_logged(
            BaseEvent {
                kind: event_kind.to_string(),
                properties: HashMap::from([
                    ("commandName".to_string(), command_name.to_string()),
                    (
                        "requestedHarness".to_string(),
                        requested_harness.as_str().to_string(),
                    ),
                    (
                        "resolvedHarness".to_string(),
                        resolved_harness.as_str().to_string(),
                    ),
                    ("scope".to_string(), inputs.scope.as_str().to_string()),
                    ("interactive".to_string(), inputs.interactive.to_string()),
                    ("force".to_string(), inputs.force.to_string()),
                    (
                        "updatePolicy".to_string(),
                        inputs.update_policy.as_str().to_string(),
                    ),
                    (
                        "requireSignedManifest".to_string(),
                        require_signed_manifest.to_string(),
                    ),
                    (
                        "updateSourceKind".to_string(),
                        update_source_kind.to_string(),
                    ),
                    (
                        "remoteManifestAvailable".to_string(),
                        output.update_policy.remote_manifest.is_some().to_string(),
                    ),
                    (
                        "fallbackApplied".to_string(),
                        output.update_policy.fallback_applied.to_string(),
                    ),
                    (
                        "installedCount".to_string(),
                        output.installed.len().to_string(),
                    ),
                    (
                        "mcsInstalled".to_string(),
                        output
                            .installed
                            .iter()
                            .any(|entry| entry.name == "codemod")
                            .to_string(),
                    ),
                    (
                        "mcpInstalled".to_string(),
                        output
                            .installed
                            .iter()
                            .any(|entry| entry.name == "codemod-mcp")
                            .to_string(),
                    ),
                    (
                        "autoSafeAttempted".to_string(),
                        auto_safe
                            .map(|result| result.attempted.to_string())
                            .unwrap_or_else(|| "0".to_string()),
                    ),
                    (
                        "autoSafeApplied".to_string(),
                        auto_safe
                            .map(|result| result.applied.to_string())
                            .unwrap_or_else(|| "0".to_string()),
                    ),
                    (
                        "autoSafeFailed".to_string(),
                        auto_safe
                            .map(|result| result.failed.to_string())
                            .unwrap_or_else(|| "0".to_string()),
                    ),
                    (
                        "warningsCount".to_string(),
                        output.warnings.len().to_string(),
                    ),
                    ("cliVersion".to_string(), CLI_VERSION.to_string()),
                    ("os".to_string(), std::env::consts::OS.to_string()),
                    ("arch".to_string(), std::env::consts::ARCH.to_string()),
                ]),
            },
            None,
        )
        .await;
}

async fn send_ai_list_event(
    telemetry: &TelemetrySenderMutex,
    requested_harness: Harness,
    resolved_harness: Harness,
    format: OutputFormat,
    listed_count: usize,
    warnings_count: usize,
) {
    telemetry
        .send_event_logged(
            BaseEvent {
                kind: "aiSkillsListed".to_string(),
                properties: HashMap::from([
                    ("commandName".to_string(), "codemod.ai.list".to_string()),
                    (
                        "requestedHarness".to_string(),
                        requested_harness.as_str().to_string(),
                    ),
                    (
                        "resolvedHarness".to_string(),
                        resolved_harness.as_str().to_string(),
                    ),
                    ("format".to_string(), format.as_str().to_string()),
                    ("listedCount".to_string(), listed_count.to_string()),
                    ("warningsCount".to_string(), warnings_count.to_string()),
                    ("cliVersion".to_string(), CLI_VERSION.to_string()),
                    ("os".to_string(), std::env::consts::OS.to_string()),
                    ("arch".to_string(), std::env::consts::ARCH.to_string()),
                ]),
            },
            None,
        )
        .await;
}

fn managed_components_from_install(
    installed: &[InstalledSkill],
    command_paths: &[PathBuf],
    discovery_paths: &[PathBuf],
    periodic_trigger_paths: &[PathBuf],
) -> Vec<ManagedComponentSnapshot> {
    let mut components = installed
        .iter()
        .map(|entry| ManagedComponentSnapshot {
            id: entry.name.clone(),
            kind: managed_component_kind_from_install_entry(entry),
            path: entry.path.clone(),
            version: entry.version.clone(),
        })
        .collect::<Vec<_>>();

    for command_path in command_paths {
        let component_id = command_path
            .file_stem()
            .and_then(|name| name.to_str())
            .map(|name| format!("command:{name}"))
            .unwrap_or_else(|| format!("command:{}", command_path.to_string_lossy()));

        components.push(ManagedComponentSnapshot {
            id: component_id,
            kind: ManagedComponentKind::Command,
            path: command_path.clone(),
            version: Some(CLI_VERSION.to_string()),
        });
    }

    for discovery_path in discovery_paths {
        let component_id = discovery_path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| format!("discovery-guide:{name}"))
            .unwrap_or_else(|| format!("discovery-guide:{}", discovery_path.to_string_lossy()));

        components.push(ManagedComponentSnapshot {
            id: component_id,
            kind: ManagedComponentKind::DiscoveryGuide,
            path: discovery_path.clone(),
            version: None,
        });
    }

    for trigger_path in periodic_trigger_paths {
        let component_id = trigger_path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| format!("periodic-trigger:{name}"))
            .unwrap_or_else(|| format!("periodic-trigger:{}", trigger_path.to_string_lossy()));

        components.push(ManagedComponentSnapshot {
            id: component_id,
            kind: ManagedComponentKind::DiscoveryGuide,
            path: trigger_path.clone(),
            version: None,
        });
    }

    components
}

/// Splits failed skill checks by owner. A skill that this run of `codemod ai`
/// wrote must pass: its failure is returned as the error. Any other skill in the
/// folder (an older or unrelated one) only gets a warning naming the file, what
/// is wrong and how to fix it, and setup goes on.
pub(crate) fn split_verification_failures(
    installed: &[InstalledSkill],
    checks: &[VerificationCheck],
) -> std::result::Result<Vec<String>, HarnessAdapterError> {
    let owned_paths = installed
        .iter()
        .map(|entry| entry.path.as_path())
        .collect::<Vec<_>>();
    let mut warnings = Vec::new();

    for check in checks
        .iter()
        .filter(|check| check.status == VerificationStatus::Fail)
    {
        let file = format_output_path(&check.path);
        let reason = check.reason.as_deref().unwrap_or("failed validation");
        let fix = check
            .fix
            .as_deref()
            .map(|fix| format!(" To fix it, {fix}."))
            .unwrap_or_default();

        if owned_paths.contains(&check.path.as_path()) {
            return Err(HarnessAdapterError::InvalidSkillPackage(format!(
                "codemod's skill `{}` at {file} is invalid: {reason}.{fix}",
                check.skill
            )));
        }

        warnings.push(format!(
            "Skipped skill `{}` at {file}: {reason}. codemod ai didn't install it, so setup went on.{fix}",
            check.skill
        ));
    }

    Ok(warnings)
}

fn run_install_flow(
    resolved_adapter: &ResolvedAdapter,
    install_inputs: &InstallInputs,
    format: OutputFormat,
    previous_files: &PreviousFiles,
    messages: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> (Vec<InstalledSkill>, Vec<ManagedComponentSnapshot>) {
    let request = InstallRequest {
        scope: install_inputs.scope,
        force: install_inputs.force,
        replace_mcp_entry: install_inputs.force_flag,
        unattended: install_inputs.unattended,
    };
    let installed = resolved_adapter
        .adapter
        .install_skills(&request)
        .unwrap_or_else(|error| {
            exit_adapter_error(error, format);
        });
    let verification_checks = resolved_adapter
        .adapter
        .verify_skills()
        .unwrap_or_else(|error| {
            exit_adapter_error(error, format);
        });

    match split_verification_failures(&installed, &verification_checks) {
        Err(owned_failure) => exit_adapter_error(owned_failure, format),
        Ok(foreign_warnings) => warnings.extend(foreign_warnings),
    }
    let mut installed = installed;

    if !installed
        .iter()
        .any(|entry| entry.name == CODEMOD_MCP_COMPONENT_ID)
    {
        if mcp_entry_left_out_by_user(resolved_adapter.harness, install_inputs.scope) {
            messages.push(
                "Left out the `codemod` MCP entry: you removed it. Run `npx codemod ai` to add it back.".to_string(),
            );
        } else if let Ok(Some(config_path)) =
            mcp_config_path(resolved_adapter.harness, install_inputs.scope)
        {
            warnings.push(format!(
                "Kept your own `codemod` MCP entry in {}. To use Codemod's hosted MCP, point it at {CODEMOD_REMOTE_MCP_URL} or run `npx codemod ai --force`.",
                format_output_path(&config_path)
            ));
        }
    }

    let mut sdk_migration_command_paths = Vec::new();
    let mut sdk_migration_other_files = Vec::new();
    if install_inputs.sdk_migration {
        match install_sdk_migration_skill(resolved_adapter.harness, &request) {
            Ok(SdkMigrationInstall::Installed {
                skill,
                command_paths,
                other_files,
                kept_openai_yaml,
            }) => {
                installed.push(skill);
                if let Some(path) = kept_openai_yaml {
                    messages.push(format!(
                        "Kept {}: only Codex uses it, but it was edited. Delete it if you don't need it.",
                        format_output_path(&path)
                    ));
                }
                sdk_migration_command_paths = command_paths;
                sdk_migration_other_files = other_files;
            }
            Ok(SdkMigrationInstall::SkippedUserSkill(path)) => warnings.push(format!(
                "Skipped the sdk-migration skill: {} is already there and codemod ai didn't install it, so it stays as it is.",
                format_output_path(&path)
            )),
            Err(error) => warnings.push(format!(
                "Installed the Codemod skill, but not sdk-migration: {error}"
            )),
        }
    }

    let mut command_paths = match runtime_paths_for_execution(None, None) {
        Ok(runtime_paths) => match upsert_mcs_command_entrypoints_with_runtime(
            resolved_adapter.harness,
            install_inputs.scope,
            install_inputs.force,
            &runtime_paths,
        ) {
            Ok(paths) => {
                let verb = match previous_files.combined_status(&paths) {
                    FileChange::Installed => Some("Installed"),
                    FileChange::Updated => Some("Updated"),
                    FileChange::Unchanged => None,
                };
                if let Some(verb) = verb.filter(|_| !paths.is_empty()) {
                    messages.push(format!(
                        "{verb} codemod creation command in: {}",
                        paths
                            .iter()
                            .map(|path| format_output_path(path))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
                paths
            }
            Err(error) => {
                warnings.push(format!(
                    "Installed skills, but failed to install codemod creation command: {error}"
                ));
                Vec::new()
            }
        },
        Err(error) => {
            warnings.push(format!(
                "Installed skills, but failed to resolve runtime paths for command entrypoints: {error}"
            ));
            Vec::new()
        }
    };

    command_paths.extend(sdk_migration_command_paths);

    match upsert_skill_discovery_guides_with_command_status(
        resolved_adapter.harness,
        install_inputs.scope,
        !command_paths.is_empty(),
        install_inputs.create_agent_guides,
    ) {
        Ok(updated_files) if !updated_files.is_empty() => messages.push(format!(
            "Updated discovery hints in: {}",
            updated_files
                .iter()
                .map(|path| format_output_path(path))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        Ok(_) => {}
        Err(error) => warnings.push(format!(
            "Installed skills, but failed to update harness discovery hints: {error}"
        )),
    }

    let discovery_paths = match skill_discovery_guide_paths(
        resolved_adapter.harness,
        install_inputs.scope,
    ) {
        Ok(paths) => paths,
        Err(error) => {
            warnings.push(format!(
                "Installed skills, but failed to resolve harness discovery hint paths for managed-state tracking: {error}"
            ));
            Vec::new()
        }
    };

    // `--update-policy manual` means nothing runs on its own: no update check.
    let periodic_trigger_paths = if matches!(install_inputs.update_policy, UpdatePolicyMode::Manual)
    {
        messages.push(
            "No update check was added (--update-policy manual). Run `npx codemod ai update` to update.".to_string(),
        );
        // An earlier install's update check would keep running: remove it.
        match remove_periodic_update_trigger(resolved_adapter.harness, install_inputs.scope) {
            Ok(notes) => messages.extend(notes),
            Err(error) => warnings.push(format!(
                "Couldn't remove the update check an earlier install added: {error}"
            )),
        }
        Vec::new()
    } else {
        // `.goosehints` is a guide file: written only when the user picked
        // Goose or agreed to the guide files.
        let create_goose_hints = install_inputs.create_agent_guides
            || (install_inputs.harness == Harness::Goose && !install_inputs.unattended);
        record_periodic_trigger_result(
            upsert_periodic_update_trigger(
                resolved_adapter.harness,
                install_inputs.scope,
                periodic_policy_from_update_mode(install_inputs.update_policy),
                create_goose_hints,
            ),
            messages,
            warnings,
        )
    };
    let mut managed_components = managed_components_from_install(
        &installed,
        &command_paths,
        &discovery_paths,
        &periodic_trigger_paths,
    );
    // Each file of sdk-migration gets its own fingerprint, so an edit next to
    // an untouched SKILL.md is kept.
    for path in sdk_migration_other_files {
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        managed_components.push(ManagedComponentSnapshot {
            id: format!("sdk-migration-file:{file}"),
            kind: ManagedComponentKind::Skill,
            path,
            version: None,
        });
    }
    (installed, managed_components)
}

/// Surfaces the trigger's notes (for example a skipped Codex notification)
/// in the install output and returns the paths to track as managed.
fn record_periodic_trigger_result(
    result: Result<PeriodicUpdateTriggerUpsertResult, impl fmt::Display>,
    messages: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Vec<PathBuf> {
    match result {
        Ok(result) => {
            messages.extend(result.notes);
            result.tracked_paths
        }
        Err(error) => {
            warnings.push(format!(
                "Installed skills, but failed to upsert periodic update triggers: {error}"
            ));
            Vec::new()
        }
    }
}

fn managed_component_kind_from_install_entry(entry: &InstalledSkill) -> ManagedComponentKind {
    if entry.name == CODEMOD_MCP_COMPONENT_ID {
        ManagedComponentKind::McpConfig
    } else {
        ManagedComponentKind::Skill
    }
}

/// File contents from the previous install, so a reinstall can say what it
/// actually changed instead of reporting everything as freshly installed.
#[derive(Default)]
pub(super) struct PreviousFiles(HashMap<PathBuf, Option<Vec<u8>>>);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FileChange {
    Installed,
    Updated,
    Unchanged,
}

impl FileChange {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::Updated => "updated",
            Self::Unchanged => "unchanged",
        }
    }
}

impl PreviousFiles {
    fn capture(harness: Harness, scope: InstallScope) -> Self {
        let components = read_managed_install_state(harness, scope)
            .ok()
            .flatten()
            .map(|state| state.components)
            .unwrap_or_default();
        Self::from_paths(components.iter().map(|component| component.path.clone()))
    }

    pub(super) fn from_paths(paths: impl IntoIterator<Item = PathBuf>) -> Self {
        Self(
            paths
                .into_iter()
                .map(|path| {
                    let bytes = std::fs::read(&path).ok();
                    (path, bytes)
                })
                .collect(),
        )
    }

    pub(super) fn status(&self, path: &std::path::Path) -> FileChange {
        match self.0.get(path) {
            None | Some(None) => FileChange::Installed,
            Some(Some(before)) if std::fs::read(path).ok().as_ref() == Some(before) => {
                FileChange::Unchanged
            }
            Some(Some(_)) => FileChange::Updated,
        }
    }

    fn combined_status(&self, paths: &[PathBuf]) -> FileChange {
        let statuses = paths
            .iter()
            .map(|path| self.status(path))
            .collect::<Vec<_>>();
        if statuses.contains(&FileChange::Installed) {
            FileChange::Installed
        } else if statuses.contains(&FileChange::Updated) {
            FileChange::Updated
        } else {
            FileChange::Unchanged
        }
    }
}

#[derive(Clone)]
struct InstallInputs {
    harness: Harness,
    scope: InstallScope,
    scope_explicit: bool,
    force: bool,
    /// `--force` was passed (`force` is also set by the overwrite prompt).
    force_flag: bool,
    interactive: bool,
    update_policy: UpdatePolicyMode,
    update_source: String,
    require_signed_manifest: Option<bool>,
    /// Install the opt-in sdk-migration skill.
    sdk_migration: bool,
    /// Add the Codemod section to guide files that don't have it yet.
    create_agent_guides: bool,
    /// Nobody ran this by hand (the update check, `codemod ai update`).
    unattended: bool,
}

#[derive(Clone)]
struct HarnessPromptOption {
    harness: Harness,
    label: String,
}

impl fmt::Display for HarnessPromptOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

#[derive(Clone)]
struct ScopePromptOption {
    scope: InstallScope,
    label: String,
}

impl fmt::Display for ScopePromptOption {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

fn resolve_install_inputs(
    command: &InstallCommand,
) -> std::result::Result<InstallInputs, HarnessAdapterError> {
    let interactive = crate::utils::interactive::is_interactive(command.no_interactive)
        && std::io::stdout().is_terminal();
    let scope_explicit = command.project || command.user;

    if !interactive {
        let scope = resolve_install_scope(command.project, command.user)?;
        return Ok(InstallInputs {
            harness: command.harness,
            scope,
            scope_explicit,
            force: command.force,
            force_flag: command.force,
            interactive,
            update_policy: command.update_policy,
            update_source: command.update_source.clone(),
            require_signed_manifest: resolve_signed_manifest_override(
                command.require_signed_manifest,
                command.allow_unsigned_manifest,
            ),
            sdk_migration: command.sdk_migration,
            create_agent_guides: command.agents_md,
            unattended: false,
        });
    }

    let harness = if command.harness != Harness::Auto {
        command.harness
    } else {
        let detected = detected_harness_for_interactive_prompt();
        let options = [
            Harness::Claude,
            Harness::Cursor,
            Harness::Codex,
            Harness::Opencode,
            Harness::Goose,
        ]
        .into_iter()
        .map(|harness| HarnessPromptOption {
            harness,
            label: if Some(harness) == detected {
                format!("{} (detected)", harness.display_name())
            } else {
                harness.display_name().to_string()
            },
        })
        .collect::<Vec<_>>();
        let starting_cursor = detected
            .and_then(|detected| options.iter().position(|option| option.harness == detected))
            .unwrap_or(0);

        let _exit = crate::utils::prompt::ExitWithTerminal::new();
        Select::new("Which coding agent do you use?", options)
            .with_starting_cursor(starting_cursor)
            .prompt()
            .map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "interactive harness prompt failed: {error}"
                ))
            })?
            .harness
    };

    let scope = if command.project || command.user {
        resolve_install_scope(command.project, command.user)?
    } else {
        let (options, starting_cursor) = scope_prompt_options(harness);

        let _exit = crate::utils::prompt::ExitWithTerminal::new();
        Select::new("Set it up for:", options)
            .with_starting_cursor(starting_cursor)
            .prompt()
            .map_err(|error| {
                HarnessAdapterError::InstallFailed(format!(
                    "interactive scope prompt failed: {error}"
                ))
            })?
            .scope
    };

    Ok(InstallInputs {
        harness,
        scope,
        scope_explicit,
        force: command.force,
        force_flag: command.force,
        interactive,
        update_policy: command.update_policy,
        update_source: command.update_source.clone(),
        require_signed_manifest: resolve_signed_manifest_override(
            command.require_signed_manifest,
            command.allow_unsigned_manifest,
        ),
        sdk_migration: command.sdk_migration,
        create_agent_guides: command.agents_md,
        unattended: false,
    })
}

/// `codemod ai --remove <skill>`: deletes the skill's files that nobody
/// changed since `codemod ai` wrote them and keeps (and lists) the others.
fn handle_remove(
    skill: RemovableSkill,
    resolved_adapter: &ResolvedAdapter,
    scope: InstallScope,
    format: OutputFormat,
) -> Result<()> {
    let RemovableSkill::SdkMigration = skill;
    let removal = remove_sdk_migration_skill(resolved_adapter.harness, scope)
        .unwrap_or_else(|error| exit_adapter_error(error, format));
    let paths = |paths: &[PathBuf]| {
        paths
            .iter()
            .map(|path| format_output_path(path))
            .collect::<Vec<_>>()
    };
    if matches!(format, OutputFormat::Json) {
        println!(
            "{}",
            serde_json::json!({
                "skill": "sdk-migration",
                "harness": resolved_adapter.harness.as_str(),
                "scope": scope.as_str(),
                "was_installed": removal.was_installed,
                "removed": paths(&removal.removed),
                "kept": paths(&removal.kept),
            })
        );
        return Ok(());
    }
    if !removal.was_installed {
        println!(
            "codemod ai didn't install sdk-migration for {} ({} scope), so nothing was removed.",
            resolved_adapter.harness.display_name(),
            scope.as_str()
        );
        return Ok(());
    }
    for path in paths(&removal.removed) {
        println!("Removed {path}");
    }
    for path in paths(&removal.kept) {
        println!("Kept {path}: it changed since codemod ai wrote it. Delete it yourself if you don't need it.");
    }
    println!("sdk-migration is removed. Later runs and the update check won't add it back; `npx codemod ai --sdk-migration` does.");
    Ok(())
}

/// Whether nobody ran this by hand. The update runner passes
/// `--update-check`; runners written before that flag are recognised by the
/// flags they pass (`--require-signed-manifest --format json`, no terminal).
fn is_unattended(command: &InstallCommand, interactive: bool) -> bool {
    command.update
        || command.update_check
        || (command.require_signed_manifest
            && matches!(command.format, OutputFormat::Json)
            && !interactive)
}

fn alternate_scope(scope: InstallScope) -> InstallScope {
    match scope {
        InstallScope::Project => InstallScope::User,
        InstallScope::User => InstallScope::Project,
    }
}

fn detected_harness_for_interactive_prompt() -> Option<Harness> {
    let resolved = resolve_adapter(Harness::Auto).ok()?;
    if resolved.warnings.is_empty() {
        Some(resolved.harness)
    } else {
        None
    }
}

fn scope_label_harness(harness: Harness) -> Harness {
    match harness {
        Harness::Auto => Harness::Claude,
        resolved => resolved,
    }
}

fn user_skills_root_hint_for_harness(harness: Harness) -> &'static str {
    match harness {
        Harness::Claude | Harness::Auto => "~/.claude/skills",
        Harness::Goose => "~/.goose/skills",
        Harness::Opencode => "~/.opencode/skills",
        Harness::Cursor => "~/.cursor/skills",
        Harness::Codex => "~/.agents/skills",
        Harness::Antigravity => "~/.gemini/antigravity/skills",
    }
}

fn interactive_user_scope_label(harness: Harness) -> String {
    let label_harness = scope_label_harness(harness);
    match label_harness {
        Harness::Goose => {
            "All my projects (~/.goose/skills + ~/.config/goose/config.yaml)".to_string()
        }
        _ => format!(
            "All my projects ({})",
            user_skills_root_hint_for_harness(label_harness)
        ),
    }
}

fn scope_prompt_options(harness: Harness) -> (Vec<ScopePromptOption>, usize) {
    if scope_label_harness(harness) == Harness::Goose {
        return (
            vec![
                ScopePromptOption {
                    scope: InstallScope::User,
                    label:
                        "user (recommended; enables Goose /codemod via ~/.config/goose/config.yaml)"
                            .to_string(),
                },
                ScopePromptOption {
                    scope: InstallScope::Project,
                    label: "project (current workspace; skills only, /codemod stays unavailable)"
                        .to_string(),
                },
            ],
            0,
        );
    }

    (
        vec![
            ScopePromptOption {
                scope: InstallScope::Project,
                label: "This project (current folder)".to_string(),
            },
            ScopePromptOption {
                scope: InstallScope::User,
                label: interactive_user_scope_label(harness),
            },
        ],
        0,
    )
}

fn goose_project_scope_command_warning(harness: Harness, scope: InstallScope) -> Option<String> {
    if harness == Harness::Goose && scope == InstallScope::Project {
        return Some(
            "Goose reads /codemod and MCP extensions only from `~/.config/goose/config.yaml`, so this project setup installed the skill only. Run `npx codemod ai --harness goose --user` to add the /codemod command and Codemod MCP.".to_string(),
        );
    }

    None
}

fn resolve_signed_manifest_override(require_signed: bool, allow_unsigned: bool) -> Option<bool> {
    if require_signed {
        Some(true)
    } else if allow_unsigned {
        Some(false)
    } else {
        None
    }
}

fn periodic_policy_from_update_mode(mode: UpdatePolicyMode) -> PeriodicUpdatePolicy {
    match mode {
        UpdatePolicyMode::Manual => PeriodicUpdatePolicy::Manual,
        UpdatePolicyMode::Notify => PeriodicUpdatePolicy::Notify,
        UpdatePolicyMode::AutoSafe => PeriodicUpdatePolicy::AutoSafe,
    }
}

#[cfg(test)]
mod tests;
