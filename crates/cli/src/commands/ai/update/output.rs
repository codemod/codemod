use super::reconcile::update_policy_behavior;
use super::types::{
    AutoSafeApplyResult, ComponentReconcileDecision, IncompleteRollback, UpdatePolicyContext,
    MANAGED_UPDATE_POLICY_TRIGGER,
};
use crate::commands::ai::PreviousFiles;
use crate::commands::harness_adapter::{
    Harness, InstallScope, InstalledSkill, ManagedStateWriteResult, OutputFormat,
    UPDATE_CHECK_NOTE_PREFIX,
};
use crate::commands::output::format_output_path;
use anyhow::Result;
use console::style;
use serde::Serialize;
use tabled::settings::{object::Columns, Alignment, Modify, Style};
use tabled::{Table, Tabled};

#[derive(Serialize)]
pub(in crate::commands::ai) struct InstallSkillsOutput {
    pub(in crate::commands::ai) ok: bool,
    pub(in crate::commands::ai) harness: String,
    pub(in crate::commands::ai) scope: String,
    pub(in crate::commands::ai) installed: Vec<InstalledSkillOutput>,
    pub(in crate::commands::ai) managed_state: Option<ManagedStateOutput>,
    pub(in crate::commands::ai) update_policy: UpdatePolicyOutput,
    pub(in crate::commands::ai) notes: Vec<String>,
    pub(in crate::commands::ai) warnings: Vec<String>,
    pub(in crate::commands::ai) restart_hint: Option<String>,
    pub(in crate::commands::ai) next_steps: Vec<String>,
    pub(in crate::commands::ai) detected_by: Option<String>,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct ManagedStateOutput {
    pub(in crate::commands::ai) path: String,
    pub(in crate::commands::ai) status: String,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct UpdatePolicyOutput {
    pub(in crate::commands::ai) mode: String,
    pub(in crate::commands::ai) trigger: String,
    pub(in crate::commands::ai) behavior: String,
    pub(in crate::commands::ai) remote_source: String,
    pub(in crate::commands::ai) fallback_applied: bool,
    pub(in crate::commands::ai) remote_manifest: Option<RemoteManifestOutput>,
    pub(in crate::commands::ai) component_decisions: Vec<ComponentDecisionOutput>,
    pub(in crate::commands::ai) auto_safe_apply: Option<AutoSafeApplyOutput>,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct RemoteManifestOutput {
    pub(in crate::commands::ai) source: String,
    pub(in crate::commands::ai) schema_version: String,
    pub(in crate::commands::ai) component_count: usize,
    pub(in crate::commands::ai) authenticity_verified: bool,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct ComponentDecisionOutput {
    pub(in crate::commands::ai) id: String,
    pub(in crate::commands::ai) kind: String,
    pub(in crate::commands::ai) local_version: Option<String>,
    pub(in crate::commands::ai) remote_version: Option<String>,
    pub(in crate::commands::ai) status: String,
    pub(in crate::commands::ai) reason: String,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct AutoSafeApplyOutput {
    pub(in crate::commands::ai) attempted: usize,
    pub(in crate::commands::ai) applied: usize,
    pub(in crate::commands::ai) skipped: usize,
    pub(in crate::commands::ai) failed: usize,
    pub(in crate::commands::ai) rolled_back: bool,
    pub(in crate::commands::ai) rollback_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::commands::ai) incomplete_rollback: Option<IncompleteRollback>,
    pub(in crate::commands::ai) components: Vec<AutoSafeComponentOutput>,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct AutoSafeComponentOutput {
    pub(in crate::commands::ai) id: String,
    pub(in crate::commands::ai) path: String,
    pub(in crate::commands::ai) status: String,
    pub(in crate::commands::ai) reason: String,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct InstalledSkillOutput {
    pub(in crate::commands::ai) name: String,
    pub(in crate::commands::ai) path: String,
    pub(in crate::commands::ai) version: Option<String>,
    pub(in crate::commands::ai) status: &'static str,
}

#[derive(Tabled)]
struct InstalledSkillRow {
    #[tabled(rename = "Skill")]
    name: String,
    #[tabled(rename = "Version")]
    version: String,
    #[tabled(rename = "Path")]
    path: String,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct ListSkillsOutput {
    pub(in crate::commands::ai) ok: bool,
    pub(in crate::commands::ai) harness: String,
    pub(in crate::commands::ai) skills: Vec<ListedSkillOutput>,
    pub(in crate::commands::ai) warnings: Vec<String>,
}

#[derive(Serialize)]
pub(in crate::commands::ai) struct ListedSkillOutput {
    pub(in crate::commands::ai) name: String,
    pub(in crate::commands::ai) scope: Option<String>,
    pub(in crate::commands::ai) path: String,
    pub(in crate::commands::ai) version: Option<String>,
}

#[derive(Tabled)]
struct ListedSkillRow {
    #[tabled(rename = "Skill")]
    name: String,
    #[tabled(rename = "Scope")]
    scope: String,
    #[tabled(rename = "Version")]
    version: String,
    #[tabled(rename = "Path")]
    path: String,
}

pub(in crate::commands::ai) struct BuildInstallOutputInput<'a> {
    pub(in crate::commands::ai) harness: Harness,
    pub(in crate::commands::ai) scope: InstallScope,
    pub(in crate::commands::ai) installed: Vec<InstalledSkill>,
    pub(in crate::commands::ai) managed_state: Option<ManagedStateWriteResult>,
    pub(in crate::commands::ai) update_policy: &'a UpdatePolicyContext,
    pub(in crate::commands::ai) component_decisions: Vec<ComponentReconcileDecision>,
    pub(in crate::commands::ai) auto_safe_apply: Option<AutoSafeApplyResult>,
    pub(in crate::commands::ai) notes: Vec<String>,
    pub(in crate::commands::ai) warnings: Vec<String>,
    pub(in crate::commands::ai) detected_by: Option<String>,
    pub(in crate::commands::ai) previous_files: &'a PreviousFiles,
    pub(in crate::commands::ai) next_steps: Vec<String>,
}

pub(in crate::commands::ai) fn build_install_output(
    input: BuildInstallOutputInput<'_>,
) -> InstallSkillsOutput {
    let BuildInstallOutputInput {
        harness,
        scope,
        installed,
        managed_state,
        update_policy,
        component_decisions,
        auto_safe_apply,
        notes,
        warnings,
        detected_by,
        previous_files,
        next_steps,
    } = input;

    InstallSkillsOutput {
        ok: !auto_safe_apply
            .as_ref()
            .is_some_and(|result| result.incomplete_rollback.is_some()),
        harness: harness.as_str().to_string(),
        scope: scope.as_str().to_string(),
        installed: installed
            .into_iter()
            .map(|skill| InstalledSkillOutput {
                version: installed_component_version_for_output(&skill),
                status: previous_files.status(&skill.path).as_str(),
                path: format_output_path(&skill.path),
                name: skill.name,
            })
            .collect(),
        managed_state: managed_state.map(|state| ManagedStateOutput {
            path: format_output_path(&state.path),
            status: state.status.as_str().to_string(),
        }),
        update_policy: build_update_policy_output(
            update_policy,
            component_decisions,
            auto_safe_apply,
        ),
        notes,
        warnings,
        restart_hint: next_steps.first().cloned(),
        next_steps,
        detected_by,
    }
}

fn installed_component_version_for_output(skill: &InstalledSkill) -> Option<String> {
    if skill.version.is_some() {
        return skill.version.clone();
    }
    None
}

pub(in crate::commands::ai) fn print_install_output(
    output: &InstallSkillsOutput,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Logs => {
            print_install_output_logs(output);
        }
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(output)?);
        }
        OutputFormat::Yaml => {
            println!("{}", serde_yaml::to_string(output)?);
        }
        OutputFormat::Table => {
            print_install_output_table(output);
        }
    }

    Ok(())
}

pub(in crate::commands::ai) fn print_install_output_logs(output: &InstallSkillsOutput) {
    print!("{}", render_install_output_logs(output));
}

pub(in crate::commands::ai) fn render_install_output_logs(output: &InstallSkillsOutput) -> String {
    let mut lines = vec![String::new(), format!("  {}", install_summary_line(output))];

    if output.installed.is_empty() {
        lines.push(format!(
            "  {} No skills were installed.",
            style("⚠").yellow()
        ));
    }
    for skill in &output.installed {
        // "v1.2.8", not "codemod@1.2.8": the skill's version reads like an
        // old CLI version when written as a package spec.
        let version_suffix = skill
            .version
            .as_deref()
            .map(|v| format!(" v{v}"))
            .unwrap_or_default();
        lines.push(format!(
            "  {} {}{} ({})",
            style("✓").green().bold(),
            component_status_label(&skill.name, skill.status),
            version_suffix,
            style(&skill.path).dim(),
        ));
    }

    for note in &output.notes {
        if let Some(line) = humanize_note(note) {
            lines.push(format!("  {} {line}", style("✓").green().bold()));
        }
    }

    for warning in &output.warnings {
        lines.push(format!(
            "  {} {}",
            style("⚠").yellow(),
            humanize_warning(warning)
        ));
    }

    if !output.next_steps.is_empty() {
        lines.push(String::new());
        lines.push(format!("  {}", style("Next:").bold()));
        for (index, step) in output.next_steps.iter().enumerate() {
            lines.push(format!("  {}. {step}", index + 1));
        }
    }

    lines.push(String::new());
    lines.join("\n") + "\n"
}

fn install_summary_line(output: &InstallSkillsOutput) -> String {
    if !output.ok {
        return "Skill update failed; some changes could not be rolled back.".to_string();
    }
    let agent = <Harness as clap::ValueEnum>::from_str(&output.harness, true)
        .map_or("your coding agent", |harness| harness.display_name());
    let place = if output.scope == "user" {
        "for all your projects"
    } else {
        "in this project"
    };
    let already_set_up = !output.installed.is_empty()
        && output
            .installed
            .iter()
            .all(|skill| skill.status == "unchanged")
        && output
            .notes
            .iter()
            .all(|note| humanize_note(note).is_none());
    let detected = output
        .detected_by
        .as_deref()
        .map(|reason| format!(" (detected: {reason})"))
        .unwrap_or_default();
    if already_set_up {
        format!("Codemod is already set up for {agent} {place}; nothing changed{detected}.")
    } else {
        format!("Setting up Codemod for {agent} {place}{detected}.")
    }
}

fn component_status_label(name: &str, status: &str) -> String {
    let component = match name {
        "codemod" => "Codemod skill".to_string(),
        "codemod-mcp" => "Codemod MCP".to_string(),
        "sdk-migration" => "sdk-migration skill".to_string(),
        other => other.to_string(),
    };
    match status {
        "unchanged" => format!("{component} up to date"),
        "updated" => format!("Updated {component}"),
        _ => format!("Installed {component}"),
    }
}

fn humanize_warning(warning: &str) -> String {
    if warning.starts_with("Remote update manifest lookup failed") {
        return "Couldn't reach Codemod's update service, so the versions bundled with this CLI were installed.".to_string();
    }
    warning.to_string()
}

fn humanize_note(note: &str) -> Option<String> {
    for verb in ["Installed", "Updated"] {
        if let Some(paths) = note.strip_prefix(&format!("{verb} codemod creation command in: ")) {
            return Some(format!("{verb} /codemod command ({})", style(paths).dim()));
        }
    }
    if let Some(paths) = note.strip_prefix("Updated discovery hints in: ") {
        return Some(format!(
            "Added the Codemod section to {}",
            style(paths).dim()
        ));
    }
    if note.starts_with(UPDATE_CHECK_NOTE_PREFIX) {
        return Some(note.to_string());
    }
    // Suppress internal/noisy messages
    None
}

pub(in crate::commands::ai) fn print_install_output_table(output: &InstallSkillsOutput) {
    println!("Harness: {}", output.harness);
    println!("Scope: {}", output.scope);

    if output.installed.is_empty() {
        println!("Components installed: none");
    } else {
        let rows = output
            .installed
            .iter()
            .map(|installed_skill| InstalledSkillRow {
                name: installed_skill.name.clone(),
                version: installed_skill
                    .version
                    .clone()
                    .unwrap_or_else(|| "n/a".to_string()),
                path: installed_skill.path.clone(),
            })
            .collect::<Vec<_>>();

        println!("Components installed:");
        let mut table = Table::new(rows);
        table
            .with(Style::rounded())
            .with(Modify::new(Columns::new(..)).with(Alignment::left()));
        println!("{table}");
    }

    for note in &output.notes {
        if let Some(human_note) = humanize_note(note) {
            println!("  {human_note}");
        }
    }

    for warning in &output.warnings {
        println!("  Warning: {}", humanize_warning(warning));
    }

    for step in &output.next_steps {
        println!("  Next: {step}");
    }
}

pub(in crate::commands::ai) fn build_list_output(
    harness: Harness,
    listed_skills: Vec<InstalledSkill>,
    warnings: Vec<String>,
) -> ListSkillsOutput {
    ListSkillsOutput {
        ok: true,
        harness: harness.as_str().to_string(),
        skills: listed_skills
            .into_iter()
            .map(|skill| ListedSkillOutput {
                name: skill.name,
                scope: skill.scope.map(|scope| scope.as_str().to_string()),
                path: format_output_path(&skill.path),
                version: skill.version,
            })
            .collect(),
        warnings,
    }
}

pub(in crate::commands::ai) fn print_list_output(
    output: &ListSkillsOutput,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Logs => {
            print_list_output_logs(output);
        }
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(output)?);
        }
        OutputFormat::Yaml => {
            println!("{}", serde_yaml::to_string(output)?);
        }
        OutputFormat::Table => {
            print_list_output_table(output);
        }
    }

    Ok(())
}

pub(in crate::commands::ai) fn print_list_output_logs(output: &ListSkillsOutput) {
    println!(
        "Found {} codemod skill(s) for `{}`",
        output.skills.len(),
        output.harness
    );

    if output.skills.is_empty() {
        println!("No codemod skills found.");
    } else {
        for skill in &output.skills {
            let scope = skill.scope.as_deref().unwrap_or("unknown");
            let version = skill.version.as_deref().unwrap_or("n/a");
            println!(
                "  - {}@{} [{}] -> {}",
                skill.name, version, scope, skill.path
            );
        }
    }

    if !output.warnings.is_empty() {
        println!("Warnings:");
        for warning in &output.warnings {
            println!("  - {warning}");
        }
    }
}

pub(in crate::commands::ai) fn print_list_output_table(output: &ListSkillsOutput) {
    println!("Harness: {}", output.harness);
    if !output.warnings.is_empty() {
        println!("Warnings:");
        for warning in &output.warnings {
            println!("  - {warning}");
        }
    }

    if output.skills.is_empty() {
        println!("No codemod skills found.");
        return;
    }

    let rows = output
        .skills
        .iter()
        .map(|skill| ListedSkillRow {
            name: skill.name.clone(),
            scope: skill.scope.clone().unwrap_or_else(|| "unknown".to_string()),
            version: skill.version.clone().unwrap_or_else(|| "n/a".to_string()),
            path: skill.path.clone(),
        })
        .collect::<Vec<_>>();

    let mut table = Table::new(rows);
    table
        .with(Style::rounded())
        .with(Modify::new(Columns::new(..)).with(Alignment::left()));
    println!("{table}");
}

/// An update source as shown in the output: a `registry:` or `url:`
/// source loses the user info and query of its URL, so credentials in a
/// custom registry or manifest URL never show.
fn displayed_source(source: &str) -> String {
    ["registry:", "url:"]
        .iter()
        .find_map(|prefix| {
            source
                .strip_prefix(prefix)
                .map(|url| format!("{prefix}{}", butterflow_core::registry::redact_url(url)))
        })
        .unwrap_or_else(|| butterflow_core::registry::redact_url(source))
}

pub(in crate::commands::ai) fn build_update_policy_output(
    context: &UpdatePolicyContext,
    component_decisions: Vec<ComponentReconcileDecision>,
    auto_safe_apply: Option<AutoSafeApplyResult>,
) -> UpdatePolicyOutput {
    UpdatePolicyOutput {
        mode: context.mode.as_str().to_string(),
        trigger: MANAGED_UPDATE_POLICY_TRIGGER.to_string(),
        behavior: update_policy_behavior(context).to_string(),
        remote_source: displayed_source(&context.remote_source),
        fallback_applied: context.fallback_applied,
        remote_manifest: context
            .remote_manifest
            .as_ref()
            .map(|snapshot| RemoteManifestOutput {
                source: displayed_source(&snapshot.source),
                schema_version: snapshot.manifest.schema_version.clone(),
                component_count: snapshot.manifest.components.len(),
                authenticity_verified: snapshot.authenticity_verified,
            }),
        component_decisions: component_decisions
            .into_iter()
            .map(|decision| ComponentDecisionOutput {
                id: decision.id,
                kind: decision.kind,
                local_version: decision.local_version,
                remote_version: decision.remote_version,
                status: decision.status.as_str().to_string(),
                reason: decision.reason,
            })
            .collect::<Vec<_>>(),
        auto_safe_apply: auto_safe_apply.map(auto_safe_apply_output_from_result),
    }
}

pub(in crate::commands::ai) fn auto_safe_apply_output_from_result(
    result: AutoSafeApplyResult,
) -> AutoSafeApplyOutput {
    AutoSafeApplyOutput {
        attempted: result.attempted,
        applied: result.applied,
        skipped: result.skipped,
        failed: result.failed,
        rolled_back: result.rolled_back,
        rollback_reason: result.rollback_reason,
        incomplete_rollback: result.incomplete_rollback,
        components: result
            .components
            .into_iter()
            .map(|component| AutoSafeComponentOutput {
                id: component.id,
                path: format_output_path(&component.path),
                status: component.status.as_str().to_string(),
                reason: component.reason,
            })
            .collect::<Vec<_>>(),
    }
}

#[cfg(test)]
fn should_print_component_decisions_table(update_policy: &UpdatePolicyOutput) -> bool {
    if update_policy.component_decisions.is_empty() {
        return false;
    }
    if update_policy.remote_manifest.is_some() {
        return true;
    }

    update_policy.component_decisions.iter().any(|decision| {
        !(decision.status == "unverifiable"
            && matches!(
                decision.reason.as_str(),
                "remote_manifest_not_requested" | "remote_manifest_unavailable"
            ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update_policy_with_decisions(
        component_decisions: Vec<ComponentDecisionOutput>,
        remote_manifest: Option<RemoteManifestOutput>,
    ) -> UpdatePolicyOutput {
        UpdatePolicyOutput {
            mode: "auto-safe".to_string(),
            trigger: "install_and_periodic".to_string(),
            behavior: "auto_reconcile_with_remote_checks".to_string(),
            remote_source: "registry:https://app.codemod.com/".to_string(),
            fallback_applied: false,
            remote_manifest,
            component_decisions,
            auto_safe_apply: None,
        }
    }

    fn decision(status: &str, reason: &str) -> ComponentDecisionOutput {
        ComponentDecisionOutput {
            id: "codemod".to_string(),
            kind: "skill".to_string(),
            local_version: Some("1.0.0".to_string()),
            remote_version: None,
            status: status.to_string(),
            reason: reason.to_string(),
        }
    }

    #[test]
    fn component_decision_table_hidden_when_only_manifest_missing_reasons_exist() {
        let output = update_policy_with_decisions(
            vec![
                decision("unverifiable", "remote_manifest_not_requested"),
                decision("unverifiable", "remote_manifest_unavailable"),
            ],
            None,
        );
        assert!(!should_print_component_decisions_table(&output));
    }

    #[test]
    fn component_decision_table_shown_when_remote_manifest_is_available() {
        let output = update_policy_with_decisions(
            vec![decision("up_to_date", "versions_match")],
            Some(RemoteManifestOutput {
                source: "registry:https://app.codemod.com/".to_string(),
                schema_version: "1".to_string(),
                component_count: 1,
                authenticity_verified: true,
            }),
        );
        assert!(should_print_component_decisions_table(&output));
    }

    #[test]
    fn component_decision_table_shown_when_actionable_local_decision_exists_without_manifest() {
        let output = update_policy_with_decisions(
            vec![
                decision("unverifiable", "remote_manifest_not_requested"),
                decision(
                    "incompatible",
                    "cli_version_below_min(current=1.0.0,min=2.0.0)",
                ),
            ],
            None,
        );
        assert!(should_print_component_decisions_table(&output));
    }
}
