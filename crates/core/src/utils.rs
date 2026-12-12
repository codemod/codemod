use rand::Rng;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

use butterflow_models::step::{SemanticAnalysisConfig, SemanticAnalysisMode, StepAction};
use serde_yaml;

use butterflow_models::{Error, Node, Result, Workflow};

use crate::{
    nested_codemod_service::{CodemodDependency, NestedCodemodService},
    registry::RegistryClient,
};

fn has_parent_path_components(path: &Path) -> bool {
    path.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::Prefix(_) | Component::RootDir
        )
    })
}

fn validate_relative_workflow_path_value<'a>(value: &'a str, field: &str) -> Result<&'a str> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(Error::WorkflowValidation(format!(
            "Workflow path field `{field}` must not be empty"
        )));
    }
    if trimmed.as_bytes().contains(&0) {
        return Err(Error::WorkflowValidation(format!(
            "Workflow path field `{field}` must not contain null bytes"
        )));
    }

    let path = Path::new(trimmed);
    if path.is_absolute() || has_parent_path_components(path) {
        return Err(Error::WorkflowValidation(format!(
            "Workflow path field `{field}` must be relative and stay within the workspace root"
        )));
    }

    Ok(trimmed)
}

pub(crate) fn validate_workflow_relative_path(value: &str, field: &str) -> Result<()> {
    validate_relative_workflow_path_value(value, field).map(|_| ())
}

pub(crate) fn validate_workflow_glob_pattern(value: &str, field: &str) -> Result<()> {
    let trimmed = value.trim();
    let pattern = trimmed.trim_start_matches('!').trim();
    validate_relative_workflow_path_value(pattern, field).map(|_| ())
}

pub(crate) fn validate_workflow_glob_patterns(
    values: &Option<Vec<String>>,
    field: &str,
) -> Result<()> {
    if let Some(values) = values {
        for value in values {
            validate_workflow_glob_pattern(value, field)?;
        }
    }
    Ok(())
}

pub(crate) fn resolve_workflow_path_within_root(
    root: &Path,
    value: &str,
    field: &str,
) -> Result<PathBuf> {
    let relative = validate_relative_workflow_path_value(value, field)?;
    Ok(root.join(relative))
}

pub(crate) fn resolve_optional_workflow_path_within_root(
    root: &Path,
    value: Option<&str>,
    field: &str,
) -> Result<PathBuf> {
    match value {
        Some(value) => resolve_workflow_path_within_root(root, value, field),
        None => Ok(root.to_path_buf()),
    }
}

/// Parse a workflow definition from a file
pub fn parse_workflow_file<P: AsRef<Path>>(path: P) -> Result<Workflow> {
    let content = fs::read_to_string(path.as_ref())?;
    parse_workflow_text(path, &content)
}

/// [`parse_workflow_file`] for text already read; `path` names it in errors.
pub fn parse_workflow_text<P: AsRef<Path>>(path: P, content: &str) -> Result<Workflow> {
    // Try to parse as YAML first
    match serde_yaml::from_str::<Workflow>(content) {
        Ok(workflow) => Ok(workflow),
        Err(yaml_err) => {
            // If YAML parsing fails, try JSON
            match serde_json::from_str::<Workflow>(content) {
                Ok(workflow) => Ok(workflow),
                Err(json_err) => {
                    let yaml_location = yaml_err.location();
                    Err(Error::WorkflowParse {
                        path: path.as_ref().to_path_buf(),
                        yaml_error: yaml_err.to_string().into_boxed_str(),
                        yaml_line: yaml_location.as_ref().map(|location| location.line()),
                        yaml_column: yaml_location.as_ref().map(|location| location.column()),
                        json_error: json_err.to_string().into_boxed_str(),
                        json_line: Some(json_err.line()),
                        json_column: Some(json_err.column()),
                    })
                }
            }
        }
    }
}

/// Finds a nested codemod of `workflow` that may only run as a dry run.
/// `bundle_path` is the workflow's package directory, which local `./` and
/// `../` sources are relative to.
pub async fn find_dry_run_only_codemod_dependency(
    workflow: &Workflow,
    bundle_path: Option<&Path>,
    registry_client: &RegistryClient,
) -> Result<Option<String>> {
    NestedCodemodService::new(registry_client)
        .find_dry_run_only_dependency(workflow, bundle_path, &[] as &[CodemodDependency])
        .await
}

/// Resolve every nested `codemod` step (transitively) and reject dependency
/// cycles, before a run starts.
pub async fn validate_codemod_dependencies(
    workflow: &Workflow,
    bundle_path: Option<&Path>,
    registry_client: &RegistryClient,
) -> Result<()> {
    NestedCodemodService::new(registry_client)
        .validate_workflow_dependencies(workflow, bundle_path, &[] as &[CodemodDependency])
        .await
}

/// Validate a workflow definition
pub fn validate_workflow(workflow: &Workflow, package_path: &Path) -> Result<()> {
    validate_workflow_with(workflow, package_path, &|path| path.exists())
}

/// [`validate_workflow`], checking that referenced files exist with `exists`
/// (`codemod workflow upgrade` reads a package through the run's view of the
/// target, not the disk).
pub fn validate_workflow_with(
    workflow: &Workflow,
    package_path: &Path,
    exists: &dyn Fn(&Path) -> bool,
) -> Result<()> {
    // Check that all node IDs are unique
    let mut node_ids = HashSet::new();
    for node in &workflow.nodes {
        if !node_ids.insert(&node.id) {
            return Err(Error::WorkflowValidation(format!(
                "Duplicate node ID: {}",
                node.id
            )));
        }
    }

    // Check that all template IDs are unique
    let mut template_ids = HashSet::new();
    for template in &workflow.templates {
        if !template_ids.insert(&template.id) {
            return Err(Error::WorkflowValidation(format!(
                "Duplicate template ID: {}",
                template.id
            )));
        }
    }

    // Check that all dependencies exist
    for node in &workflow.nodes {
        for dep_id in &node.depends_on {
            if !node_ids.contains(dep_id) {
                return Err(Error::WorkflowValidation(format!(
                    "Node {} depends on non-existent node: {}",
                    node.id, dep_id
                )));
            }
        }
    }

    // Check for cyclic dependencies
    detect_cycles(&workflow.nodes)?;

    // Check that all template references are valid
    for node in &workflow.nodes {
        for step in &node.steps {
            if let StepAction::UseTemplate(template_use) = &step.action {
                if !template_ids.contains(&template_use.template) {
                    return Err(Error::WorkflowValidation(format!(
                        "Step {} in node {} uses non-existent template: {}",
                        step.name, node.id, template_use.template
                    )));
                }
            } else if let StepAction::JSAstGrep(js_step) = &step.action {
                validate_workflow_relative_path(&js_step.js_file, "js-ast-grep.js_file")?;
                validate_workflow_glob_patterns(&js_step.include, "js-ast-grep.include")?;
                validate_workflow_glob_patterns(&js_step.exclude, "js-ast-grep.exclude")?;
                if let Some(base_path) = &js_step.base_path {
                    validate_workflow_relative_path(base_path, "js-ast-grep.base_path")?;
                }
                if let Some(SemanticAnalysisConfig::Detailed(detailed)) = &js_step.semantic_analysis
                {
                    if matches!(detailed.mode, SemanticAnalysisMode::Workspace) {
                        if let Some(root) = &detailed.root {
                            validate_workflow_relative_path(
                                root,
                                "js-ast-grep.semantic_analysis.root",
                            )?;
                        }
                    }
                }

                let js_file_path = package_path.join(js_step.js_file.trim());
                if !exists(&js_file_path) {
                    return Err(Error::WorkflowValidation(format!(
                        "JS file referenced in workflow not found: {}",
                        js_file_path.display()
                    )));
                }
            } else if let StepAction::AstGrep(ast_step) = &step.action {
                validate_workflow_relative_path(&ast_step.config_file, "ast-grep.config_file")?;
                validate_workflow_glob_patterns(&ast_step.include, "ast-grep.include")?;
                validate_workflow_glob_patterns(&ast_step.exclude, "ast-grep.exclude")?;
                if let Some(base_path) = &ast_step.base_path {
                    validate_workflow_relative_path(base_path, "ast-grep.base_path")?;
                }

                let ast_file_path = package_path.join(ast_step.config_file.trim());
                if !exists(&ast_file_path) {
                    return Err(Error::WorkflowValidation(format!(
                        "AST file referenced in workflow not found: {}",
                        ast_file_path.display()
                    )));
                }
            } else if let StepAction::Shard(shard) = &step.action {
                use butterflow_models::step::ShardMethod;
                // Validate file discovery — shared across all methods
                if shard.file_pattern.is_none() && shard.js_ast_grep.is_none() {
                    return Err(Error::WorkflowValidation(format!(
                        "Step '{}' in node '{}': shard step requires either 'file_pattern' or 'js-ast-grep'",
                        step.name, node.id
                    )));
                }
                if let Some(js_ast_grep) = &shard.js_ast_grep {
                    validate_workflow_relative_path(
                        &js_ast_grep.js_file,
                        "shard.js-ast-grep.js_file",
                    )?;
                    validate_workflow_glob_patterns(
                        &js_ast_grep.include,
                        "shard.js-ast-grep.include",
                    )?;
                    validate_workflow_glob_patterns(
                        &js_ast_grep.exclude,
                        "shard.js-ast-grep.exclude",
                    )?;
                    if let Some(base_path) = &js_ast_grep.base_path {
                        validate_workflow_relative_path(base_path, "shard.js-ast-grep.base_path")?;
                    }

                    let js_file_path = package_path.join(js_ast_grep.js_file.trim());
                    if !exists(&js_file_path) {
                        return Err(Error::WorkflowValidation(format!(
                            "JS file referenced in shard js-ast-grep not found: {}",
                            js_file_path.display()
                        )));
                    }
                }
                match &shard.method {
                    ShardMethod::Builtin(_) => {
                        if shard.target.as_ref().map_or(true, |t| t.trim().is_empty()) {
                            return Err(Error::WorkflowValidation(format!(
                                "Step '{}' in node '{}': built-in shard method requires a non-empty 'target' field",
                                step.name, node.id
                            )));
                        }
                    }
                    ShardMethod::Function(func) => {
                        validate_workflow_relative_path(&func.function, "shard.method.function")?;
                        let func_path = package_path.join(func.function.trim());
                        if !exists(&func_path) {
                            return Err(Error::WorkflowValidation(format!(
                                "Shard function referenced in workflow not found: {}",
                                func_path.display()
                            )));
                        }
                    }
                }
                if shard.output_state.trim().is_empty() {
                    return Err(Error::WorkflowValidation(format!(
                        "Step '{}' in node '{}': shard step requires non-empty 'output_state' field",
                        step.name, node.id
                    )));
                }
                if let Some(target) = &shard.target {
                    validate_workflow_relative_path(target, "shard.target")?;
                }
                if let Some(file_pattern) = &shard.file_pattern {
                    validate_workflow_glob_pattern(file_pattern, "shard.file_pattern")?;
                }
            } else if let StepAction::InstallSkill(install_skill) = &step.action {
                if install_skill.package.trim().is_empty() {
                    return Err(Error::WorkflowValidation(format!(
                        "Step {} in node {} has invalid install-skill package value",
                        step.name, node.id
                    )));
                }
                if let Some(path) = &install_skill.path {
                    let trimmed = path.trim();
                    if trimmed.is_empty() {
                        return Err(Error::WorkflowValidation(format!(
                            "Step {} in node {} has invalid install-skill path value",
                            step.name, node.id
                        )));
                    }
                    let parsed_path = Path::new(trimmed);
                    if parsed_path.is_absolute() {
                        return Err(Error::WorkflowValidation(format!(
                            "Step {} in node {} has invalid install-skill path value: absolute paths are not allowed",
                            step.name, node.id
                        )));
                    }
                    if has_parent_path_components(parsed_path) {
                        return Err(Error::WorkflowValidation(format!(
                            "Step {} in node {} has invalid install-skill path value: parent-directory traversal is not allowed",
                            step.name, node.id
                        )));
                    }
                }
            }
        }
    }

    // Check matrix strategies
    for node in &workflow.nodes {
        if let Some(strategy) = &node.strategy {
            if strategy.values.is_none() && strategy.from_state.is_none() {
                return Err(Error::WorkflowValidation(format!(
                    "Matrix strategy for node {} requires either 'values' or 'from_state'",
                    node.id
                )));
            }
        }
    }

    Ok(())
}

/// Detect cycles in the dependency graph
fn detect_cycles(nodes: &[Node]) -> Result<()> {
    // Build adjacency list
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for node in nodes {
        graph.insert(
            &node.id,
            node.depends_on.iter().map(|s| s.as_str()).collect(),
        );
    }

    // Track visited and in-progress nodes
    let mut visited = HashSet::new();
    let mut in_progress = HashSet::new();

    // DFS to detect cycles
    for node in nodes {
        if !visited.contains(node.id.as_str()) {
            if let Some(cycle) =
                dfs_cycle_detect(&graph, node.id.as_str(), &mut visited, &mut in_progress)
            {
                return Err(Error::CyclicDependency(cycle));
            }
        }
    }

    Ok(())
}

/// DFS helper for cycle detection
fn dfs_cycle_detect<'a>(
    graph: &HashMap<&'a str, Vec<&'a str>>,
    node: &'a str,
    visited: &mut HashSet<&'a str>,
    in_progress: &mut HashSet<&'a str>,
) -> Option<String> {
    // Mark node as in-progress
    in_progress.insert(node);

    // Visit all neighbors
    if let Some(neighbors) = graph.get(node) {
        for &neighbor in neighbors {
            if in_progress.contains(neighbor) {
                // Found a cycle
                let mut cycle = format!("{node} → {neighbor}");
                let mut current = neighbor;
                while current != node {
                    for &n in graph.keys() {
                        if let Some(deps) = graph.get(n) {
                            if deps.contains(&current) {
                                cycle = format!("{n} → {cycle}");
                                current = n;
                                break;
                            }
                        }
                    }
                }
                return Some(cycle);
            }

            if !visited.contains(neighbor) {
                if let Some(cycle) = dfs_cycle_detect(graph, neighbor, visited, in_progress) {
                    return Some(cycle);
                }
            }
        }
    }

    // Mark node as visited and remove from in-progress
    visited.insert(node);
    in_progress.remove(node);

    None
}

/// Parse parameters from command line arguments: each value is read as JSON
/// when it parses as JSON, else kept as text.
pub fn parse_params(params: &[String]) -> Result<HashMap<String, serde_json::Value>> {
    parse_params_keeping_text(params, |_| false)
}

/// Like [`parse_params`], but the values of keys `is_text` accepts (the
/// parameters a workflow declares as `string`) are always kept as text, so
/// `version=4` gives `"4"`, not `4`.
pub fn parse_params_keeping_text(
    params: &[String],
    is_text: impl Fn(&str) -> bool,
) -> Result<HashMap<String, serde_json::Value>> {
    let mut result = HashMap::new();

    for param in params {
        let parts: Vec<&str> = param.splitn(2, '=').collect();
        if parts.len() != 2 {
            return Err(Error::Other(format!(
                "Invalid parameter format: {param}. Expected format: key=value"
            )));
        }

        let value = if is_text(parts[0]) {
            serde_json::Value::String(parts[1].to_string())
        } else {
            serde_json::from_str(parts[1])
                .unwrap_or_else(|_| serde_json::Value::String(parts[1].to_string()))
        };

        result.insert(parts[0].to_string(), value);
    }

    Ok(result)
}

/// Get environment variables as a HashMap
pub fn get_env_vars() -> HashMap<String, String> {
    std::env::vars().collect()
}

/// Format a duration in seconds as HH:MM:SS
pub fn format_duration(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;

    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

/// Where downloaded packages are kept: `<data folder>/codemod/cache/packages`.
/// Without a platform data folder (a Windows runner or service account,
/// where the config folder is missing too) it falls back as the config
/// folder does, then to the temp folder, so a run never fails for want of
/// one.
pub fn get_cache_dir() -> Result<PathBuf> {
    let base = data_base(
        dirs::data_dir(),
        |name| std::env::var_os(name),
        dirs::home_dir(),
    )
    .unwrap_or_else(std::env::temp_dir);
    Ok(base.join("codemod").join("cache").join("packages"))
}

/// The data folder: the platform's, else `%APPDATA%`, `%LOCALAPPDATA%`,
/// `%USERPROFILE%\\AppData\\Roaming`, then `~/.local/share`.
fn data_base(
    platform: Option<PathBuf>,
    env: impl Fn(&str) -> Option<std::ffi::OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    let set = |name: &str| {
        env(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    platform
        .or_else(|| set("APPDATA"))
        .or_else(|| set("LOCALAPPDATA"))
        .or_else(|| set("USERPROFILE").map(|profile| profile.join("AppData").join("Roaming")))
        .or_else(|| home.map(|home| home.join(".local").join("share")))
}

pub fn generate_execution_id() -> String {
    let execution_id: [u8; 20] = rand::rng().random();
    base64::Engine::encode(
        &base64::engine::general_purpose::URL_SAFE_NO_PAD,
        execution_id,
    )
}

#[cfg(test)]
mod data_base_tests {
    use super::data_base;
    use std::path::PathBuf;

    fn base(platform: Option<&str>, vars: &[(&str, &str)], home: Option<&str>) -> Option<PathBuf> {
        let vars: Vec<(String, String)> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        data_base(
            platform.map(PathBuf::from),
            |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.into()),
            home.map(PathBuf::from),
        )
    }

    #[test]
    fn no_data_folder_falls_back_as_the_config_folder_does() {
        assert_eq!(
            base(Some("/data"), &[("APPDATA", "/a")], None),
            Some("/data".into())
        );
        assert_eq!(base(None, &[("APPDATA", "/a")], None), Some("/a".into()));
        assert_eq!(
            base(None, &[("APPDATA", ""), ("LOCALAPPDATA", "/l")], None),
            Some("/l".into())
        );
        assert_eq!(
            base(None, &[("USERPROFILE", "/u")], None),
            Some(PathBuf::from("/u").join("AppData").join("Roaming"))
        );
        assert_eq!(
            base(None, &[], Some("/h")),
            Some(PathBuf::from("/h").join(".local").join("share"))
        );
        assert_eq!(base(None, &[], None), None);
    }
}
