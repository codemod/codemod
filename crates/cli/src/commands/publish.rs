use crate::utils::manifest::CodemodManifest;
use crate::utils::package_validation::{
    detect_package_behavior_shape, expected_workflow_paths, validate_package_behavior_structure,
    validate_skill_behavior, PackageBehaviorShape,
};
use crate::utils::path_safety::resolve_relative_path_within_root;
use crate::utils::rolldown_bundler::{RolldownBundler, RolldownBundlerConfig};
use anyhow::{anyhow, Result};
use butterflow_core::utils::validate_workflow;
use butterflow_core::Workflow;
use butterflow_models::step::StepAction;
use clap::Args;
use console::style;
use log::{debug, info, warn};
use regex::Regex;
use reqwest;
use serde::Deserialize;
use serde_yaml;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[cfg(test)]
use crate::utils::package_validation::DEFAULT_WORKFLOW_FILE_NAME;
#[cfg(test)]
use crate::utils::skill_layout::expected_authored_skill_file;

use crate::auth::TokenStorage;
use crate::commands::cache::format_size;
use crate::commands::output::TextOrJson;
use crate::commands::TelemetrySenderExt;
use crate::{TelemetrySenderMutex, CLI_VERSION};
use codemod_telemetry::send_event::BaseEvent;

#[derive(Args, Debug)]
pub struct Command {
    /// Path to codemod directory
    path: Option<PathBuf>,

    /// Release channel to update
    #[arg(long, default_value = "latest")]
    tag: String,

    /// Output format
    #[arg(long, default_value = "text")]
    format: TextOrJson,

    /// Validate and bundle the package, list what would be uploaded, and
    /// upload nothing. Needs no login.
    #[arg(long)]
    dry_run: bool,
}

/// The archive a publish uploads, and what is in it.
struct PackageBundle {
    path: PathBuf,
    files: Vec<BundleFile>,
    /// Size of the compressed archive, in bytes.
    size: u64,
    /// Owns the private directory that holds `path`. The archive is written
    /// and removed only inside that directory, and dropping this removes it,
    /// on every publish path (dry run, success, and failure alike).
    _temp_dir: TempDir,
}

/// One file in a [`PackageBundle`]. `size` is what the archive holds: for a
/// bundled script, the size of the bundled code.
#[derive(serde::Serialize, Debug)]
struct BundleFile {
    path: String,
    size: u64,
    bundled: bool,
}

#[derive(Deserialize, serde::Serialize, Debug)]
struct PublishResponse {
    success: bool,
    package: PublishedPackage,
}

#[derive(Deserialize, serde::Serialize, Debug)]
struct PublishedPackage {
    id: String,
    name: String,
    version: String,
    scope: Option<String>,
    published_at: String,
}

pub async fn handler(args: &Command, telemetry: TelemetrySenderMutex) -> Result<()> {
    let package_path = args
        .path
        .as_ref()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .canonicalize()
        .map_err(|e| anyhow!("Failed to resolve package path: {}", e))?;

    info!("Publishing codemod from: {}", package_path.display());

    // Load and validate manifest
    let manifest = load_manifest(&package_path)?;

    // Validate package structure and get JS files to bundle
    let js_files_to_bundle = validate_package_structure(&package_path, &manifest)?;

    // Create package bundle with bundled JS files
    let bundle = create_package_bundle(&package_path, &manifest, &js_files_to_bundle).await?;
    let bundle_path = bundle.path.clone();

    // Get registry configuration
    let storage = TokenStorage::new()?;
    let config = storage.load_config()?;
    let registry_url = config.default_registry.clone();

    if args.dry_run {
        print_dry_run(args, &manifest, &registry_url, &bundle);
        return Ok(());
    }

    let access_token = match std::env::var("CODEMOD_AUTH_TOKEN") {
        Ok(token) if !token.trim().is_empty() => {
            debug!("Using auth token from CODEMOD_AUTH_TOKEN environment variable");
            token
        }
        _ => get_stored_auth_token(&storage, &registry_url)?,
    };

    // Upload package
    let response = upload_package(
        &registry_url,
        &bundle_path,
        &manifest,
        &access_token,
        &args.tag,
    )
    .await?;

    if !response.success {
        return Err(anyhow!("Failed to publish package"));
    }

    telemetry
        .send_event_logged(
            BaseEvent {
                kind: "codemodPublished".to_string(),
                properties: HashMap::from([
                    ("codemodName".to_string(), manifest.name.clone()),
                    ("version".to_string(), manifest.version.clone()),
                    ("cliVersion".to_string(), CLI_VERSION.to_string()),
                    ("os".to_string(), std::env::consts::OS.to_string()),
                    ("arch".to_string(), std::env::consts::ARCH.to_string()),
                ]),
            },
            None,
        )
        .await;

    if args.format == TextOrJson::Json {
        println!(
            "{}",
            serde_json::json!({
                "success": true,
                "registry": butterflow_core::registry::redact_url(&registry_url),
                "tag": args.tag,
                "package": response.package,
            })
        );
    } else {
        println!(
            "{} Package published successfully!",
            style("✓").green().bold()
        );
        println!(
            "  {} {}",
            style("Package:").dim(),
            style(butterflow_core::registry::package_selector(
                None,
                response.package.scope.as_deref(),
                &response.package.name,
                None,
            ))
            .cyan()
        );
        println!(
            "  {} {}",
            style("Version:").dim(),
            style(&response.package.version).cyan()
        );
        println!(
            "  {} {}",
            style("Published:").dim(),
            style(&response.package.published_at).cyan()
        );
    }

    Ok(())
}

fn print_dry_run(
    args: &Command,
    manifest: &CodemodManifest,
    registry_url: &str,
    bundle: &PackageBundle,
) {
    let scope = manifest
        .registry
        .as_ref()
        .and_then(|registry| registry.scope.clone());
    let unpacked_size: u64 = bundle.files.iter().map(|file| file.size).sum();
    if args.format == TextOrJson::Json {
        println!(
            "{}",
            serde_json::json!({
                "success": true,
                "dry_run": true,
                "registry": butterflow_core::registry::redact_url(registry_url),
                "tag": args.tag,
                "package": {
                    "name": manifest.name,
                    "version": manifest.version,
                    "scope": scope,
                },
                "files": bundle.files,
                "file_count": bundle.files.len(),
                "unpacked_size": unpacked_size,
                "bundle_size": bundle.size,
            })
        );
        return;
    }
    let name = published_name(manifest)
        .map(|name| butterflow_core::registry::display_package_name(&name, None))
        .unwrap_or_else(|_| manifest.name.clone());
    println!(
        "{} Dry run: package is ready to publish (nothing was uploaded)",
        style("✓").green().bold()
    );
    println!("  {} {}", style("Package:").dim(), style(&name).cyan());
    println!(
        "  {} {}",
        style("Version:").dim(),
        style(&manifest.version).cyan()
    );
    println!("  {} {}", style("Tag:").dim(), style(&args.tag).cyan());
    println!(
        "  {} {}",
        style("Registry:").dim(),
        style(butterflow_core::registry::redact_url(registry_url)).cyan()
    );
    println!(
        "  {}",
        style(format!("Files ({}):", bundle.files.len())).dim()
    );
    for file in &bundle.files {
        println!(
            "    {:>10}  {}{}",
            format_size(file.size),
            file.path,
            if file.bundled { " (bundled)" } else { "" }
        );
    }
    println!(
        "  {} {} unpacked, {} compressed",
        style("Total:").dim(),
        format_size(unpacked_size),
        format_size(bundle.size)
    );
}

fn load_manifest(package_path: &Path) -> Result<CodemodManifest> {
    let manifest_path = package_path.join("codemod.yaml");

    if !manifest_path.exists() {
        return Err(anyhow!(
            "codemod.yaml not found in {}",
            package_path.display()
        ));
    }

    let manifest_content = fs::read_to_string(&manifest_path)?;
    let manifest: CodemodManifest = serde_yaml::from_str(&manifest_content)
        .map_err(|e| anyhow!("Failed to parse codemod.yaml: {}", e))?;

    debug!(
        "Loaded manifest for package: {} v{}",
        manifest.name, manifest.version
    );
    Ok(manifest)
}

/// Find all JS files used in JS AST grep steps
fn find_js_files_in_workflow(workflow: &Workflow, package_path: &Path) -> Result<Vec<String>> {
    let mut js_files = Vec::new();

    for node in &workflow.nodes {
        for step in &node.steps {
            if let StepAction::JSAstGrep(js_step) = &step.action {
                let js_file_path =
                    resolve_relative_path_within_root(package_path, &js_step.js_file).ok_or_else(
                        || {
                            anyhow!(
                                "JS file referenced in workflow must be package-relative and stay within the package root: {}",
                                js_step.js_file
                            )
                        },
                    )?;
                if !js_file_path.exists() {
                    return Err(anyhow!(
                        "JS file referenced in workflow not found: {}",
                        js_file_path.display()
                    ));
                }
                js_files.push(package_relative(package_path, &js_file_path));
            }
        }
    }

    info!(
        "Found {} JS files to bundle: {:?}",
        js_files.len(),
        js_files
    );
    Ok(js_files)
}

/// Check that a workflow.ts builds, and find the files to bundle for it,
/// relative to the package: the workflow itself, and the callbacks it
/// imports for `forEachFile` and `shard`. Bundling takes in what they import
/// from `node_modules`, which is not published. Imported YAML is checked to
/// exist and published as it is.
fn typescript_workflow_scripts(package_path: &Path, workflow_path: &Path) -> Result<Vec<String>> {
    codemod_workflow::load_workflow(workflow_path).map_err(|e| anyhow!("Invalid workflow: {e}"))?;
    let source = fs::read_to_string(workflow_path)?;
    let inspection = codemod_workflow::inspect(&workflow_path.display().to_string(), &source)
        .map_err(|e| anyhow!("Invalid workflow: {e}"))?;
    let workflow_dir = workflow_path.parent().unwrap_or(package_path);
    let mut js_files = vec![package_relative(package_path, workflow_path)];
    for file in inspection.files {
        let resolved = resolve_relative_path_within_root(workflow_dir, &file).ok_or_else(|| {
            anyhow!("File referenced in workflow must stay within the package: {file}")
        })?;
        if !resolved.exists() {
            return Err(anyhow!(
                "File referenced in workflow not found: {}",
                resolved.display()
            ));
        }
        let is_script = matches!(
            resolved.extension().and_then(|e| e.to_str()),
            Some("js" | "ts" | "mjs" | "mts" | "jsx" | "tsx")
        );
        if !is_script {
            continue;
        }
        js_files.push(package_relative(package_path, &resolved));
    }
    Ok(js_files)
}

/// A file's path inside the package, in the one spelling bundles are keyed
/// by: relative, `/` separators, no `.` parts.
fn package_relative(package_path: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(package_path).unwrap_or(path);
    relative
        .components()
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Bundle a JavaScript file and return the bundled code
async fn bundle_js_file(package_path: &Path, js_file: &str) -> Result<String> {
    let js_file_path = resolve_relative_path_within_root(package_path, js_file).ok_or_else(|| {
        anyhow!(
            "Cannot publish: JS file path must be package-relative and stay within the package root: {js_file}"
        )
    })?;

    debug!("Bundling JS file: {}", js_file_path.display());

    // A workflow's imported callbacks and YAML stay imports of their own
    // files: callbacks are bundled on their own, as the modules the build
    // extracts import them, and the module loader reads YAML as data.
    let externals = fs::read_to_string(&js_file_path)
        .ok()
        .and_then(|source| {
            codemod_workflow::inspect(&js_file_path.display().to_string(), &source).ok()
        })
        .map(|inspection| inspection.external_imports)
        .unwrap_or_default();

    let config = RolldownBundlerConfig {
        entry_path: js_file_path.clone(),
        base_dir: Some(package_path.to_path_buf()),
        output_path: None, // Return code directly, don't write to file
        source_maps: false,
        fail_on_unresolved_imports: true,
        externals,
    };

    let bundler = RolldownBundler::new(config);
    let bundle_result = bundler
        .bundle()
        .await
        .map_err(|e| {
            anyhow!(
                "Cannot publish: JS file {js_file} imports a module that could not be resolved or bundled.\n{e}"
            )
        })?;

    info!(
        "Successfully bundled {} ({} bytes)",
        js_file,
        bundle_result.code.len()
    );
    // Bundling drops comments; an upgraded workflow keeps the header that
    // gives its transforms 1.x fs reads.
    if codemod_workflow::compat::is_upgraded(&js_file_path) {
        return Ok(format!(
            "{}\n{}",
            codemod_workflow::compat::GENERATED_HEADER,
            bundle_result.code
        ));
    }
    Ok(bundle_result.code)
}

fn validate_package_structure(
    package_path: &Path,
    manifest: &CodemodManifest,
) -> Result<Vec<String>> {
    manifest.validate_workflow_entries()?;
    validate_package_behavior_structure(package_path, manifest)?;
    validate_common_package_metadata(package_path, manifest)?;

    let behavior_shape = detect_package_behavior_shape(package_path, manifest);
    if behavior_shape == PackageBehaviorShape::Missing {
        return Err(anyhow!(
            "Invalid package structure in {}: package must include executable workflow steps and/or skill installation steps with authored skill files.",
            package_path.display(),
        ));
    }

    let workflows = expected_workflow_paths(package_path, manifest)?;
    let mut js_files: Vec<String> = Vec::new();
    let mut seen_js = std::collections::HashSet::new();
    for resolved in &workflows {
        if !resolved.path.exists() {
            return Err(anyhow!(
                "Workflow file not found: {}",
                resolved.path.display()
            ));
        }
        for js_file in validate_workflow_behavior(package_path, &resolved.path)? {
            if seen_js.insert(js_file.clone()) {
                js_files.push(js_file);
            }
        }
    }

    if behavior_shape.includes_skill() || behavior_shape == PackageBehaviorShape::SkillOnly {
        validate_skill_behavior(package_path, manifest)?;
    }

    if !behavior_shape.includes_workflow() {
        info!("Skill-only package validation successful");
        info!(
            "Package validation successful ({}, {} workflow{})",
            behavior_shape.as_str(),
            workflows.len(),
            if workflows.len() == 1 { "" } else { "s" }
        );
        return Ok(js_files);
    }

    info!(
        "Package validation successful ({}, {} workflow{})",
        behavior_shape.as_str(),
        workflows.len(),
        if workflows.len() == 1 { "" } else { "s" }
    );
    Ok(js_files)
}

fn validate_common_package_metadata(package_path: &Path, manifest: &CodemodManifest) -> Result<()> {
    // Check optional files
    if let Some(readme) = &manifest.readme {
        let readme_path = package_path.join(readme);
        if !readme_path.exists() {
            warn!("README file not found: {}", readme_path.display());
        }
    }

    published_name(manifest)?;

    // Validate version format (semver)
    if !is_valid_semver(&manifest.version) {
        return Err(anyhow!(
            "Invalid version: {}. Must be a valid semantic version.",
            manifest.version
        ));
    }

    // Check package size
    let package_size = calculate_package_size(package_path)?;
    const MAX_PACKAGE_SIZE: u64 = 50 * 1024 * 1024; // 50MB

    if package_size > MAX_PACKAGE_SIZE {
        return Err(anyhow!(
            "Package too large: {} bytes. Maximum allowed: {} bytes.",
            package_size,
            MAX_PACKAGE_SIZE
        ));
    }

    Ok(())
}

fn validate_workflow_behavior(package_path: &Path, workflow_path: &Path) -> Result<Vec<String>> {
    if codemod_workflow::is_typescript(workflow_path) {
        return typescript_workflow_scripts(package_path, workflow_path);
    }

    // Validate workflow file
    let workflow_content = fs::read_to_string(workflow_path)?;
    let workflow: Workflow = serde_yaml::from_str(&workflow_content)
        .map_err(|e| anyhow!("Invalid workflow YAML: {}", e))?;

    let validation_result = validate_workflow(&workflow, package_path);
    if let Err(e) = validation_result {
        return Err(anyhow!("Invalid workflow: {}", e));
    }

    // Find all JS AST grep steps that need bundling
    find_js_files_in_workflow(&workflow, package_path)
}

async fn create_package_bundle(
    package_path: &Path,
    manifest: &CodemodManifest,
    js_files_to_bundle: &[String],
) -> Result<PackageBundle> {
    let temp_dir = TempDir::new()?;
    let bundle_name = format!(
        "{}-{}.tar.gz",
        manifest.name.replace("/", "__"),
        manifest.version
    )
    .to_string();
    let temp_bundle_path = temp_dir.path().join(&bundle_name);

    // Bundle JS files first and prepare replacements
    let mut bundled_files = HashMap::new();
    for js_file in js_files_to_bundle {
        bundled_files.insert(
            js_file.clone(),
            bundle_js_file(package_path, js_file).await?,
        );
    }

    // Create tar.gz archive
    let tar_gz = fs::File::create(&temp_bundle_path)?;
    let enc = flate2::write::GzEncoder::new(tar_gz, flate2::Compression::default());
    let mut tar = tar::Builder::new(enc);

    // Add files to archive
    let mut files = Vec::new();
    for path in package_files(package_path)? {
        let relative_path = path.strip_prefix(package_path)?;
        let relative_path_str = package_relative(package_path, &path);

        debug!("Adding file to bundle: {}", relative_path.display());

        // Check if this is a JS file that should be replaced with bundled version
        if let Some(bundled_code) = bundled_files.remove(&relative_path_str) {
            // Add bundled version instead of original
            let mut header = tar::Header::new_gnu();
            header.set_path(relative_path)?;
            header.set_size(bundled_code.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append(&header, bundled_code.as_bytes())?;
            info!(
                "Replaced {} with bundled version ({} bytes)",
                relative_path_str,
                bundled_code.len()
            );
            files.push(BundleFile {
                path: relative_path_str,
                size: bundled_code.len() as u64,
                bundled: true,
            });
        } else {
            // Add original file
            tar.append_path_with_name(&path, relative_path)?;
            files.push(BundleFile {
                path: relative_path_str,
                size: fs::metadata(&path)?.len(),
                bundled: false,
            });
        }
    }

    info!("Added {} files to bundle", files.len());
    // A bundle that replaced no file would ship the unbundled original.
    if let Some(missed) = bundled_files.keys().next() {
        return Err(anyhow!(
            "Cannot publish: '{missed}' was bundled but is not among the package's published files (is it gitignored?)"
        ));
    }

    // Finish the tar archive and flush the gzip encoder
    let enc = tar.into_inner()?;
    enc.finish()?;

    let bundle_size = fs::metadata(&temp_bundle_path)?.len();
    const MAX_BUNDLE_SIZE: u64 = 10 * 1024 * 1024; // 10MB compressed

    if bundle_size > MAX_BUNDLE_SIZE {
        return Err(anyhow!(
            "Compressed bundle too large: {} bytes. Maximum allowed: {} bytes.",
            bundle_size,
            MAX_BUNDLE_SIZE
        ));
    }

    info!("Created bundle: {bundle_name} ({bundle_size} bytes)");

    // Keep the archive in the private directory we created. A name shared with
    // a file in the system temp directory must not be overwritten or removed.
    Ok(PackageBundle {
        path: temp_bundle_path,
        files,
        size: bundle_size,
        _temp_dir: temp_dir,
    })
}

/// Directories never published, at any depth.
const EXCLUDED_DIRECTORIES: [&str; 2] = ["node_modules", ".git"];

/// The files a publish packs: every file under the package, minus what the
/// package's `.gitignore` files (nested ones too) ignore, `node_modules` and
/// `.git` directories at any depth, and the development artifacts
/// [`should_include_file`] leaves out. Sorted, so bundles are reproducible.
fn package_files(package_path: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let walk = ignore::WalkBuilder::new(package_path)
        .hidden(false)
        // The package's own `.gitignore` files apply whether or not it is
        // in a git repository; ones above it, and global excludes, do not.
        .require_git(false)
        .parents(false)
        .git_global(false)
        .git_exclude(false)
        .ignore(false)
        .filter_entry(|entry| {
            !(entry.file_type().is_some_and(|t| t.is_dir())
                && entry
                    .file_name()
                    .to_str()
                    .is_some_and(|name| EXCLUDED_DIRECTORIES.contains(&name)))
        })
        .build();
    for entry in walk {
        let entry = entry?;
        if entry.file_type().is_some_and(|t| t.is_file())
            && should_include_file(entry.path(), package_path)
        {
            files.push(entry.into_path());
        }
    }
    files.sort();
    Ok(files)
}

fn should_include_file(file_path: &Path, package_root: &Path) -> bool {
    let relative_path = match file_path.strip_prefix(package_root) {
        Ok(path) => path,
        Err(_) => {
            debug!("Failed to strip prefix for: {}", file_path.display());
            return false;
        }
    };

    let path_str = relative_path.to_string_lossy();
    if relative_path
        .file_name()
        .is_some_and(|name| name == ".gitignore")
    {
        return false;
    }

    // Exclude common development/build artifacts
    const EXCLUDED_PATTERNS: &[&str] = &[
        ".git/",
        ".gitignore",
        "node_modules/",
        "target/",
        ".cargo/",
        "__pycache__/",
        "*.pyc",
        ".venv/",
        ".env",
        ".DS_Store",
        "Thumbs.db",
    ];

    for pattern in EXCLUDED_PATTERNS {
        if pattern.ends_with('/') {
            if path_str.starts_with(pattern) {
                debug!("Excluding directory: {path_str} (matches {pattern})");
                return false;
            }
        } else if pattern.contains('*') {
            // Simple glob matching
            if *pattern == "*.pyc" && path_str.ends_with(".pyc") {
                debug!("Excluding file: {path_str} (matches {pattern})");
                return false;
            }
        } else if path_str == *pattern {
            debug!("Excluding file: {path_str} (matches {pattern})");
            return false;
        }
    }

    debug!("Including file: {path_str}");
    true
}

async fn upload_package(
    registry_url: &str,
    bundle_path: &Path,
    manifest: &CodemodManifest,
    access_token: &str,
    tag: &str,
) -> Result<PublishResponse> {
    let client = reqwest::Client::new();

    let package_name = published_name(manifest)?;

    let url = format!("{registry_url}/api/v1/registry/packages/{package_name}");

    // Read bundle file
    let bundle_data = fs::read(bundle_path)?;
    let manifest_json = serde_json::to_string(manifest)?;

    // Create multipart form
    let form = reqwest::multipart::Form::new()
        .part(
            "packageFile",
            reqwest::multipart::Part::bytes(bundle_data)
                .file_name(format!("{}-{}.tar.gz", manifest.name, manifest.version))
                .mime_str("application/gzip")?,
        )
        .text("manifest", manifest_json)
        .text("tag", tag.to_owned());

    debug!(
        "Uploading to: {}",
        butterflow_core::registry::redact_url(&url)
    );

    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {access_token}"))
        .header("User-Agent", butterflow_core::registry::REGISTRY_USER_AGENT)
        .multipart(form)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();

        if status == reqwest::StatusCode::CONFLICT {
            return Err(anyhow!("Version {} already exists.", manifest.version));
        } else if status == reqwest::StatusCode::FORBIDDEN {
            return Err(anyhow!(
                "Access denied. You may not have permission to publish to this package."
            ));
        } else if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(anyhow!(
                "Authentication failed. Please run '{}' again.",
                crate::utils::cli_command::npx_codemod("login")
            ));
        }

        return Err(anyhow!("Upload failed ({}): {}", status, error_text));
    }

    let publish_response: PublishResponse = response.json().await?;
    Ok(publish_response)
}

fn calculate_package_size(package_path: &Path) -> Result<u64> {
    let mut total_size = 0;
    for path in package_files(package_path)? {
        total_size += fs::metadata(path)?.len();
    }

    Ok(total_size)
}

/// The name the package is published under: `name`, or `@scope/name`
/// with `registry.scope` (with or without its `@`). Checked against the
/// registry's rules here, so a bad name fails before anything is uploaded.
pub(crate) fn published_name(manifest: &CodemodManifest) -> Result<String> {
    let scope = manifest
        .registry
        .as_ref()
        .and_then(|registry| registry.scope.as_deref())
        .map(str::trim)
        .filter(|scope| !scope.is_empty());
    let name = match scope {
        None => manifest.name.clone(),
        Some(scope) if manifest.name.starts_with('@') => {
            return Err(anyhow!(
                "codemod.yaml: name \"{}\" already has a scope, and registry.scope is \"{scope}\". Keep one: an unscoped name with registry.scope, or the scoped name without registry.scope.",
                manifest.name
            ));
        }
        Some(scope) => format!("@{}/{}", scope.trim_start_matches('@'), manifest.name),
    };
    validate_package_name(&name)?;
    Ok(name)
}

const MAX_PACKAGE_NAME_LENGTH: usize = 50;
const PACKAGE_NAME_PATTERN: &str = r"^(@[A-Za-z0-9\-_.]+/)?[A-Za-z0-9\-_]+$";

pub(crate) fn validate_package_name(name: &str) -> Result<()> {
    let mut reasons = Vec::new();

    if name.is_empty() {
        reasons.push("name cannot be empty".to_string());
    }

    if name.len() > MAX_PACKAGE_NAME_LENGTH {
        reasons.push(format!(
            "name is {} characters long; maximum allowed is {}",
            name.len(),
            MAX_PACKAGE_NAME_LENGTH
        ));
    }

    let re = Regex::new(PACKAGE_NAME_PATTERN).unwrap();
    if !re.is_match(name) {
        reasons.push(format!(
            "name must match {} (optional @scope/ prefix, then letters, numbers, hyphens, or underscores)",
            PACKAGE_NAME_PATTERN
        ));
    }

    if reasons.is_empty() {
        Ok(())
    } else {
        Err(anyhow!(
            "Invalid package name: {}. {}.",
            name,
            reasons.join("; ")
        ))
    }
}

fn is_valid_semver(version: &str) -> bool {
    semver::Version::parse(version).is_ok()
}

fn get_stored_auth_token(storage: &TokenStorage, registry_url: &str) -> Result<String> {
    let auth = storage
        .get_auth_for_registry(registry_url)?
        .ok_or_else(|| {
            anyhow!(
                "Not authenticated with registry: {}. Run '{}' first, or set CODEMOD_AUTH_TOKEN environment variable.",
                butterflow_core::registry::redact_url(registry_url),
                crate::utils::cli_command::npx_codemod("login")
            )
        })?;
    Ok(auth.tokens.access_token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use hyper::service::{make_service_fn, service_fn};
    use hyper::{Body, Response, Server};
    use std::convert::Infallible;
    use std::sync::{Arc, Mutex};
    use tempfile::tempdir;
    use tokio::sync::oneshot;

    #[derive(Debug, Parser)]
    struct PublishArgs {
        #[command(flatten)]
        command: Command,
    }

    #[test]
    fn publish_defaults_to_latest_tag() {
        let args = PublishArgs::try_parse_from(["publish"]).unwrap();

        assert_eq!(args.command.tag, "latest");
    }

    #[test]
    fn publish_accepts_builder_tag() {
        let args = PublishArgs::try_parse_from(["publish", "--tag", "codemod-builder"]).unwrap();

        assert_eq!(args.command.tag, "codemod-builder");
    }

    #[test]
    fn publish_accepts_arbitrary_tag() {
        let args = PublishArgs::try_parse_from(["publish", "--tag", "preview"]).unwrap();

        assert_eq!(args.command.tag, "preview");
    }

    #[test]
    fn semver_validation_accepts_prereleases_and_build_metadata() {
        assert!(is_valid_semver("0.0.1-codemod-builder.1"));
        assert!(is_valid_semver("1.2.3-rc.1+build.42"));
    }

    #[test]
    fn semver_validation_rejects_invalid_versions() {
        assert!(!is_valid_semver("1.2"));
        assert!(!is_valid_semver("01.2.3"));
        assert!(!is_valid_semver("1.2.3-codemod_builder.1"));
    }

    #[tokio::test]
    async fn upload_sends_requested_dist_tag() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let (body_sender, body_receiver) = oneshot::channel();
        let body_sender = Arc::new(Mutex::new(Some(body_sender)));

        let make_service = make_service_fn(move |_| {
            let body_sender = Arc::clone(&body_sender);
            async move {
                Ok::<_, Infallible>(service_fn(move |request| {
                    let body_sender = Arc::clone(&body_sender);
                    async move {
                        let body = hyper::body::to_bytes(request.into_body()).await.unwrap();
                        if let Some(sender) = body_sender.lock().unwrap().take() {
                            let _ = sender.send(body.to_vec());
                        }

                        let response = serde_json::json!({
                            "success": true,
                            "package": {
                                "id": "pkg_1",
                                "name": "example",
                                "version": "0.0.1-codemod-builder.1",
                                "scope": null,
                                "published_at": "2026-08-12T00:00:00.000Z"
                            }
                        });
                        Ok::<_, Infallible>(Response::new(Body::from(response.to_string())))
                    }
                }))
            }
        });
        let server = Server::from_tcp(listener).unwrap().serve(make_service);
        let server_handle = tokio::spawn(server);

        let temp_dir = tempdir().unwrap();
        let bundle_path = temp_dir.path().join("example.tar.gz");
        fs::write(&bundle_path, b"bundle").unwrap();
        let mut manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");
        manifest.version = "0.0.1-codemod-builder.1".to_string();

        let response = upload_package(
            &format!("http://{address}"),
            &bundle_path,
            &manifest,
            "token",
            "codemod-builder",
        )
        .await
        .unwrap();
        assert!(response.success);

        let request_body = body_receiver.await.unwrap();
        let request_body = String::from_utf8_lossy(&request_body);
        assert!(request_body.contains("name=\"tag\"\r\n\r\ncodemod-builder\r\n"));

        server_handle.abort();
    }

    fn create_authored_skill_bundle(package_path: &Path, package_name: &str) {
        let skill_file = expected_authored_skill_file(package_path, package_name);
        fs::create_dir_all(skill_file.parent().unwrap().join("references")).unwrap();
        fs::write(
            &skill_file,
            r#"---
name: "example"
description: "description"
allowed-tools:
  - Bash(codemod *)
---
codemod-compatibility: skill-package-v1
codemod-skill-version: 0.1.0
"#,
        )
        .unwrap();
        fs::write(
            skill_file.parent().unwrap().join("references/index.md"),
            "- [Usage](./usage.md)\n",
        )
        .unwrap();
        fs::write(
            skill_file.parent().unwrap().join("references/usage.md"),
            "# Usage\n",
        )
        .unwrap();
    }

    fn create_invalid_authored_skill_bundle_missing_marker(
        package_path: &Path,
        package_name: &str,
    ) {
        let skill_file = expected_authored_skill_file(package_path, package_name);
        fs::create_dir_all(skill_file.parent().unwrap().join("references")).unwrap();
        fs::write(
            &skill_file,
            r#"---
name: "example"
description: "description"
allowed-tools:
  - Bash(codemod *)
---
codemod-skill-version: 0.1.0
"#,
        )
        .unwrap();
        fs::write(
            skill_file.parent().unwrap().join("references/index.md"),
            "- [Usage](./usage.md)\n",
        )
        .unwrap();
        fs::write(
            skill_file.parent().unwrap().join("references/usage.md"),
            "# Usage\n",
        )
        .unwrap();
    }

    fn manifest_with(workflow: &str, name: &str) -> CodemodManifest {
        CodemodManifest {
            schema_version: "1".to_string(),
            name: name.to_string(),
            version: "1.0.0".to_string(),
            description: "description".to_string(),
            author: "author".to_string(),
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

    fn scoped(name: &str, scope: Option<&str>) -> CodemodManifest {
        let mut manifest = manifest_with("workflow.ts", name);
        manifest.registry = scope.map(|scope| crate::utils::manifest::RegistryConfig {
            access: None,
            scope: Some(scope.to_string()),
            visibility: None,
        });
        manifest
    }

    /// pqc-audit: `name: pqc-audit` with `registry.scope: codemod` was
    /// uploaded as `codemod/pqc-audit`, which the registry refused (400).
    #[test]
    fn published_name_puts_the_scope_in_front_with_its_at() {
        let name = |name, scope| published_name(&scoped(name, scope));
        assert_eq!(
            name("pqc-audit", Some("codemod")).unwrap(),
            "@codemod/pqc-audit"
        );
        assert_eq!(
            name("pqc-audit", Some("@codemod")).unwrap(),
            "@codemod/pqc-audit"
        );
        assert_eq!(name("pqc-audit", None).unwrap(), "pqc-audit");
        assert_eq!(
            name("@codemod/pqc-audit", None).unwrap(),
            "@codemod/pqc-audit"
        );
        let both = name("@codemod/pqc-audit", Some("codemod")).unwrap_err();
        assert!(both.to_string().contains("already has a scope"), "{both}");
        let bad = name("pqc audit", Some("codemod")).unwrap_err();
        assert!(
            bad.to_string()
                .contains("Invalid package name: @codemod/pqc audit"),
            "{bad}"
        );
    }

    #[test]
    fn skill_only_package_validates_with_install_skill_workflow() {
        let temp_dir = tempdir().unwrap();
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");
        create_authored_skill_bundle(temp_dir.path(), &manifest.name);
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "@codemod/example"
"#,
        )
        .unwrap();

        let validation = validate_package_structure(temp_dir.path(), &manifest);

        assert!(validation.is_ok());
        assert!(validation.unwrap().is_empty());
    }

    #[test]
    fn install_skill_workflow_requires_authored_skill_file() {
        let temp_dir = tempdir().unwrap();
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "@codemod/example"
"#,
        )
        .unwrap();

        let error = validate_package_structure(temp_dir.path(), &manifest).unwrap_err();
        assert!(error.to_string().contains("install-skill"));
    }

    #[tokio::test]
    async fn a_workflow_ts_package_bundles_its_workflow_and_imported_callbacks() {
        let temp_dir = tempdir().unwrap();
        // Its own name: bundles go to one path per name in the temp directory,
        // and tests run in parallel.
        let manifest = manifest_with("workflow.ts", "example-callbacks");
        fs::write(
            temp_dir.path().join("workflow.ts"),
            r#"// Generated from workflow.yaml by `codemod workflow upgrade`.
import { forEachFile, step } from "codemod/workflow";
import rewrite from "./src/rewrite.ts";

export default async function main() {
  await step("Rewrite", forEachFile({ include: ["**/*.ts"], language: "typescript" }, rewrite));
}
"#,
        )
        .unwrap();
        fs::create_dir_all(temp_dir.path().join("src")).unwrap();
        fs::write(
            temp_dir.path().join("src/helper.ts"),
            "export const marker = \"bundled-helper\";\n",
        )
        .unwrap();
        fs::write(
            temp_dir.path().join("src/rewrite.ts"),
            "import { marker } from \"./helper.ts\";\nexport default function rewrite(file: { write(text: string): void }) { file.write(marker); }\n",
        )
        .unwrap();

        // The workflow itself is bundled too, with the callbacks it imports.
        let files = validate_package_structure(temp_dir.path(), &manifest).unwrap();
        assert_eq!(files, ["workflow.ts", "src/rewrite.ts"]);

        let bundle = create_package_bundle(temp_dir.path(), &manifest, &files)
            .await
            .unwrap();
        let archive = flate2::read::GzDecoder::new(fs::File::open(&bundle.path).unwrap());
        let mut tar = tar::Archive::new(archive);
        let mut transform = String::new();
        let mut workflow = String::new();
        let mut names = Vec::new();
        for entry in tar.entries().unwrap() {
            let mut entry = entry.unwrap();
            let name = entry.path().unwrap().to_string_lossy().into_owned();
            if name == "src/rewrite.ts" {
                std::io::Read::read_to_string(&mut entry, &mut transform).unwrap();
            }
            if name == "workflow.ts" {
                std::io::Read::read_to_string(&mut entry, &mut workflow).unwrap();
            }
            names.push(name);
        }
        assert!(names.contains(&"workflow.ts".to_string()), "{names:?}");
        // Still marked as upgraded: its transforms keep 1.x fs reads.
        assert!(
            workflow.starts_with(codemod_workflow::compat::GENERATED_HEADER),
            "{workflow}"
        );
        assert!(transform.contains("bundled-helper"), "{transform}");
        // The workflow's bundle still imports its callback, which is not
        // bundled into it.
        assert!(workflow.contains("\"./src/rewrite.ts\""), "{workflow}");
        assert!(!workflow.contains("bundled-helper"), "{workflow}");

        // What a consumer installs runs: the callback comes from its own file.
        let installed = tempdir().unwrap();
        let archive = flate2::read::GzDecoder::new(fs::File::open(&bundle.path).unwrap());
        tar::Archive::new(archive).unpack(installed.path()).unwrap();
        let target = tempdir().unwrap();
        fs::write(target.path().join("a.ts"), "const a = 1;\n").unwrap();
        let loaded = codemod_workflow::load_workflow(&installed.path().join("workflow.ts"))
            .unwrap_or_else(|e| panic!("the bundle does not build: {e}\n{workflow}"));
        let engine = codemod_workflow::Engine::new(
            std::sync::Arc::new(codemod_workflow::MemoryStore::default()),
            std::sync::Arc::new(codemod_workflow::events::CollectEvents::default()),
            std::sync::Arc::new(codemod_workflow::interaction::NonInteractive {
                approve_all: false,
            }),
            codemod_workflow::Services::default(),
        );
        let target_path = target.path().to_path_buf();
        let report = tokio::task::spawn_blocking(move || {
            engine.start(codemod_workflow::StartRequest {
                run_id: None,
                workflow: loaded,
                target: target_path,
                params: serde_json::Value::Null,
                name: None,
                dry_run: false,
                test: None,
                check_uncommitted: false,
            })
        })
        .await
        .unwrap()
        .unwrap();
        assert!(
            matches!(report.ending, codemod_workflow::Ending::Succeeded(_)),
            "{:?}",
            report.ending
        );
        assert_eq!(
            fs::read_to_string(target.path().join("a.ts")).unwrap(),
            "bundled-helper"
        );
    }

    /// The workflow's imported callback stays an import; a helper's import
    /// with the same specifier names another file, which is bundled.
    #[tokio::test]
    async fn only_the_workflows_own_imports_stay_external() {
        let temp_dir = tempdir().unwrap();
        fs::write(
            temp_dir.path().join("workflow.ts"),
            r#"import { forEachFile, step } from "codemod/workflow";
import migrate from "./migrate.ts";
import { label } from "./lib/helper.ts";

export default async function main() {
  await step(label, forEachFile("**/*.ts", migrate));
}
"#,
        )
        .unwrap();
        fs::write(
            temp_dir.path().join("migrate.ts"),
            "export default function migrate(file: any) { file.write(\"root-migrate\"); }\n",
        )
        .unwrap();
        fs::create_dir_all(temp_dir.path().join("lib")).unwrap();
        fs::write(
            temp_dir.path().join("lib/helper.ts"),
            "import name from \"./migrate.ts\";\nexport const label = name();\n",
        )
        .unwrap();
        fs::write(
            temp_dir.path().join("lib/migrate.ts"),
            "export default function name() { return \"helper-label\"; }\n",
        )
        .unwrap();

        let bundle = bundle_js_file(temp_dir.path(), "workflow.ts")
            .await
            .unwrap();
        assert!(bundle.contains("helper-label"), "{bundle}");
        assert!(!bundle.contains("root-migrate"), "{bundle}");
        assert_eq!(bundle.matches("\"./migrate.ts\"").count(), 1, "{bundle}");
    }

    /// Imported YAML rules are published as they are, the workflow's bundle
    /// still imports them, and the installed package runs them.
    #[tokio::test]
    async fn a_workflow_ts_package_publishes_its_imported_rules() {
        let temp_dir = tempdir().unwrap();
        // Its own name: bundles go to one path per name in the temp directory,
        // and tests run in parallel.
        let manifest = manifest_with("workflow.ts", "example-rules");
        fs::write(
            temp_dir.path().join("workflow.ts"),
            r#"import { forEachFile, step } from "codemod/workflow";
            import { astGrep } from "codemod/ast-grep";
import rules from "./rules/config.yml";

export default async function main() {
  await step("Rules", forEachFile(astGrep(rules)));
}
"#,
        )
        .unwrap();
        fs::create_dir_all(temp_dir.path().join("rules")).unwrap();
        fs::write(
            temp_dir.path().join("rules/config.yml"),
            "id: no-var\nlanguage: javascript\nrule:\n  pattern: var $A = $B\nfix: let $A = $B;\n",
        )
        .unwrap();

        let files = validate_package_structure(temp_dir.path(), &manifest).unwrap();
        assert_eq!(files, ["workflow.ts"]);
        let bundle = create_package_bundle(temp_dir.path(), &manifest, &files)
            .await
            .unwrap();
        let installed = tempdir().unwrap();
        let archive = flate2::read::GzDecoder::new(fs::File::open(&bundle.path).unwrap());
        tar::Archive::new(archive).unpack(installed.path()).unwrap();
        assert!(installed.path().join("rules/config.yml").is_file());
        let workflow = fs::read_to_string(installed.path().join("workflow.ts")).unwrap();
        assert!(workflow.contains("\"./rules/config.yml\""), "{workflow}");

        let target = tempdir().unwrap();
        fs::write(target.path().join("a.js"), "var a = 1;\n").unwrap();
        let loaded = codemod_workflow::load_workflow(&installed.path().join("workflow.ts"))
            .unwrap_or_else(|e| panic!("the bundle does not build: {e}\n{workflow}"));
        let engine = codemod_workflow::Engine::new(
            std::sync::Arc::new(codemod_workflow::MemoryStore::default()),
            std::sync::Arc::new(codemod_workflow::events::CollectEvents::default()),
            std::sync::Arc::new(codemod_workflow::interaction::NonInteractive {
                approve_all: false,
            }),
            codemod_workflow::Services::default(),
        );
        let target_path = target.path().to_path_buf();
        let report = tokio::task::spawn_blocking(move || {
            engine.start(codemod_workflow::StartRequest {
                run_id: None,
                workflow: loaded,
                target: target_path,
                params: serde_json::Value::Null,
                name: None,
                dry_run: false,
                test: None,
                check_uncommitted: false,
            })
        })
        .await
        .unwrap()
        .unwrap();
        assert!(
            matches!(report.ending, codemod_workflow::Ending::Succeeded(_)),
            "{:?}",
            report.ending
        );
        assert_eq!(
            fs::read_to_string(target.path().join("a.js")).unwrap(),
            "let a = 1;\n"
        );
    }

    /// A rule file named by path would be missing from the package.
    #[test]
    fn a_workflow_ts_package_with_a_rule_path_is_refused() {
        let temp_dir = tempdir().unwrap();
        let manifest = manifest_with("workflow.ts", "example");
        fs::write(
            temp_dir.path().join("workflow.ts"),
            r#"import { forEachFile, step } from "codemod/workflow";
            import { astGrep } from "codemod/ast-grep";
export default async function main() {
  await step(forEachFile(astGrep("./rules.yml" as any)));
}
"#,
        )
        .unwrap();
        let error = validate_package_structure(temp_dir.path(), &manifest)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("astGrep takes rules, not a file path"),
            "{error}"
        );
    }

    /// A path the build cannot read would be missing from the package:
    /// publishing refuses it, with the build's error.
    #[test]
    fn a_workflow_ts_package_with_a_callback_path_is_refused() {
        let temp_dir = tempdir().unwrap();
        let manifest = manifest_with("workflow.ts", "example");
        fs::write(
            temp_dir.path().join("workflow.ts"),
            r#"import { forEachFile, step } from "codemod/workflow";
export default async function main() {
  await step(forEachFile("**/*.ts", "./transforms/rename.ts" as any));
}
"#,
        )
        .unwrap();
        let error = validate_package_structure(temp_dir.path(), &manifest)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("forEachFile takes a callback, not a file path"),
            "{error}"
        );
    }

    #[test]
    fn workflow_file_is_required() {
        let temp_dir = tempdir().unwrap();
        let manifest = manifest_with("workflow.yaml", "example");

        let error = validate_package_structure(temp_dir.path(), &manifest).unwrap_err();
        let msg = error.to_string();
        assert!(
            msg.contains("Workflow file") && msg.contains("missing"),
            "unexpected error: {msg}"
        );
    }

    #[test]
    fn workflow_package_validates_when_workflow_exists() {
        let temp_dir = tempdir().unwrap();
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: setup
    name: Setup
    type: automatic
    steps:
      - id: init
        name: Initialize
        run: echo hello
"#,
        )
        .unwrap();
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");

        let validation = validate_package_structure(temp_dir.path(), &manifest);

        assert!(validation.is_ok());
    }

    #[test]
    fn package_without_executable_or_install_skill_behavior_is_rejected() {
        let temp_dir = tempdir().unwrap();
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes: []
"#,
        )
        .unwrap();

        let error = validate_package_structure(temp_dir.path(), &manifest).unwrap_err();
        assert!(error.to_string().contains("Invalid package structure"));
    }

    #[test]
    fn expected_workflow_paths_uses_manifest_value_when_set() {
        let manifest = manifest_with("custom-workflow.yaml", "example");
        let paths = expected_workflow_paths(Path::new("/tmp/test"), &manifest).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(
            paths[0].path,
            Path::new("/tmp/test").join("custom-workflow.yaml")
        );
        assert_eq!(paths[0].entry.name, "default");
    }

    #[test]
    fn expected_workflow_paths_returns_all_workflows_for_multi_manifest() {
        let mut manifest = manifest_with("workflow.yaml", "example");
        manifest.workflow = None;
        manifest.workflows = Some(vec![
            crate::utils::manifest::WorkflowEntry {
                name: "plain".to_string(),
                path: "workflow.yaml".to_string(),
                description: None,
                default: true,
            },
            crate::utils::manifest::WorkflowEntry {
                name: "sharded".to_string(),
                path: "workflows/sharded.yaml".to_string(),
                description: Some("Sharded".to_string()),
                default: false,
            },
        ]);
        let paths = expected_workflow_paths(Path::new("/tmp/multi"), &manifest).unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].entry.name, "plain");
        assert_eq!(paths[1].entry.name, "sharded");
    }

    #[test]
    fn detect_behavior_shape_identifies_workflow_and_skill_packages() {
        let temp_dir = tempdir().unwrap();
        create_authored_skill_bundle(temp_dir.path(), "example");
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: run
    name: Run
    type: automatic
    steps:
      - id: run
        name: Run
        run: echo hello
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "@codemod/example"
"#,
        )
        .unwrap();
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");

        let shape = detect_package_behavior_shape(temp_dir.path(), &manifest);
        assert_eq!(shape, PackageBehaviorShape::WorkflowAndSkill);
    }

    #[test]
    fn invalid_package_name_fails_validation() {
        let temp_dir = tempdir().unwrap();
        create_authored_skill_bundle(temp_dir.path(), "Invalid Name");
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "Invalid Name");
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "@codemod/invalid-name"
"#,
        )
        .unwrap();

        let error = validate_package_structure(temp_dir.path(), &manifest).unwrap_err();
        assert!(error.to_string().contains("Invalid package name"));
        assert!(error.to_string().contains("name must match"));
    }

    #[test]
    fn too_long_package_name_fails_with_length_details() {
        let temp_dir = tempdir().unwrap();
        let package_name = "a".repeat(MAX_PACKAGE_NAME_LENGTH + 1);
        create_authored_skill_bundle(temp_dir.path(), &package_name);
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, &package_name);
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "@codemod/example"
"#,
        )
        .unwrap();

        let error = validate_package_structure(temp_dir.path(), &manifest).unwrap_err();
        assert!(error.to_string().contains("Invalid package name"));
        assert!(error.to_string().contains("characters long"));
        assert!(error
            .to_string()
            .contains(&format!("maximum allowed is {}", MAX_PACKAGE_NAME_LENGTH)));
    }

    #[test]
    fn skill_publish_fails_when_skill_markers_are_missing() {
        let temp_dir = tempdir().unwrap();
        create_invalid_authored_skill_bundle_missing_marker(temp_dir.path(), "example");
        let manifest = manifest_with(DEFAULT_WORKFLOW_FILE_NAME, "example");
        fs::write(
            temp_dir.path().join(DEFAULT_WORKFLOW_FILE_NAME),
            r#"
version: "1"
nodes:
  - id: install
    name: Install
    type: automatic
    steps:
      - id: install-skill
        name: Install skill
        install-skill:
          package: "@codemod/example"
"#,
        )
        .unwrap();

        let error = validate_package_structure(temp_dir.path(), &manifest).unwrap_err();
        assert!(error.to_string().contains("missing compatibility marker"));
    }

    /// A publish only writes and removes the archive it created. A file that
    /// happens to have the same name in the system temp directory is left
    /// alone by bundling and by the cleanup every publish path shares.
    #[tokio::test]
    async fn publish_never_touches_an_archive_it_did_not_create() {
        let package = tempdir().unwrap();
        let root = package.path();
        fs::write(root.join("codemod.yaml"), "name: no-clobber\n").unwrap();
        fs::write(
            root.join("workflow.ts"),
            "export default async function main() {}\n",
        )
        .unwrap();

        // A unique name keeps the sentinel clear of every other bundle in the
        // shared system temp directory.
        let name = format!("no-clobber-{}", uuid::Uuid::new_v4());
        let manifest = manifest_with("workflow.ts", &name);
        let foreign = std::env::temp_dir().join(format!("{name}-{}.tar.gz", manifest.version));
        let sentinel = "preexisting archive\n";
        fs::write(&foreign, sentinel).unwrap();

        let bundle = create_package_bundle(root, &manifest, &[]).await.unwrap();
        assert_ne!(bundle.path, foreign);
        assert!(bundle.path.is_file());
        let archive = flate2::read::GzDecoder::new(fs::File::open(&bundle.path).unwrap());
        let names: Vec<String> = tar::Archive::new(archive)
            .entries()
            .unwrap()
            .map(|entry| {
                entry
                    .unwrap()
                    .path()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, ["codemod.yaml", "workflow.ts"]);
        assert_eq!(
            fs::read_to_string(&foreign).unwrap(),
            sentinel,
            "bundling overwrote a foreign archive"
        );

        let own_path = bundle.path.clone();
        drop(bundle); // What the dry-run, success and failure paths all do.
        assert!(!own_path.exists(), "publish left its own archive behind");
        assert_eq!(
            fs::read_to_string(&foreign).unwrap(),
            sentinel,
            "cleanup deleted a foreign archive"
        );
        fs::remove_file(&foreign).unwrap();
    }

    /// react-to-solid-codemod's gitignored `src/lint/node_modules` (49 MB)
    /// made publish fail with "Package too large".
    #[tokio::test]
    async fn publish_leaves_out_gitignored_files_and_nested_node_modules_and_git() {
        let package = tempdir().unwrap();
        let root = package.path();
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write("codemod.yaml", "name: example\n");
        write(".gitignore", "*.log\ncoverage/\n");
        write("src/lint/.gitignore", "dist\n");
        write("src/lint/index.ts", "export {};\n");
        write("src/lint/dist/index.js", "built\n");
        write("src/lint/node_modules/big/index.js", &"x".repeat(1024));
        write("tests/fixture/node_modules/dep/index.js", "kept out\n");
        write("vendor/.git/HEAD", "ref: refs/heads/main\n");
        write("debug.log", "noise\n");
        write("coverage/lcov.info", "noise\n");
        write("README.md", "# example\n");

        let size: u64 = ["README.md", "codemod.yaml", "src/lint/index.ts"]
            .iter()
            .map(|path| fs::metadata(root.join(path)).unwrap().len())
            .sum();
        assert_eq!(calculate_package_size(root).unwrap(), size);

        let manifest = manifest_with("workflow.ts", "example");
        let bundle = create_package_bundle(root, &manifest, &[]).await.unwrap();
        let archive = flate2::read::GzDecoder::new(fs::File::open(&bundle.path).unwrap());
        let mut names: Vec<String> = tar::Archive::new(archive)
            .entries()
            .unwrap()
            .map(|entry| {
                entry
                    .unwrap()
                    .path()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        assert_eq!(names, ["README.md", "codemod.yaml", "src/lint/index.ts"]);
    }

    #[tokio::test]
    async fn publish_bundle_bundles_installed_dependencies() {
        let temp_dir = tempdir().unwrap();
        fs::write(
            temp_dir.path().join("transform.js"),
            r#"
import { helper } from "local-helper";
export default function transform() {
  return helper();
}
"#,
        )
        .unwrap();
        let dependency_dir = temp_dir.path().join("node_modules/local-helper");
        fs::create_dir_all(&dependency_dir).unwrap();
        fs::write(
            dependency_dir.join("package.json"),
            r#"{"name":"local-helper","version":"1.0.0","main":"index.js"}"#,
        )
        .unwrap();
        fs::write(
            dependency_dir.join("index.js"),
            r#"export function helper() { return "bundled"; }"#,
        )
        .unwrap();

        let bundled = bundle_js_file(temp_dir.path(), "transform.js")
            .await
            .unwrap();

        assert!(bundled.contains("bundled"));
        assert!(!bundled.contains("\"local-helper\""));
        assert!(!bundled.contains("'local-helper'"));
    }

    #[tokio::test]
    async fn publish_bundle_rejects_missing_dependencies_before_upload() {
        let temp_dir = tempdir().unwrap();
        fs::write(
            temp_dir.path().join("transform.js"),
            r#"import { helper } from "@nodejs/codemod-utils/ast-grep/require-call";"#,
        )
        .unwrap();

        let error = bundle_js_file(temp_dir.path(), "transform.js")
            .await
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("Cannot publish"));
        assert!(message.contains("transform.js"));
        assert!(message.contains("@nodejs/codemod-utils"));
    }

    #[tokio::test]
    async fn publish_bundle_rejects_js_file_path_traversal() {
        let temp_dir = tempdir().unwrap();
        let error = bundle_js_file(temp_dir.path(), "../outside.js")
            .await
            .unwrap_err();
        let message = error.to_string();
        assert!(message.contains("Cannot publish"));
        assert!(message.contains("package root"));
    }

    #[tokio::test]
    async fn publish_bundle_allows_only_runtime_modules_as_externals() {
        let temp_dir = tempdir().unwrap();
        fs::write(
            temp_dir.path().join("transform.js"),
            r#"
import { format } from "node:util";
import path from "path";
import { readFile } from "fs/promises";
import { parse } from "codemod/ast-grep";
import { warn } from "codemod/runtime";
import { generate } from "codemod:llm";
export default function transform() {
  return [format("%s", "ok"), path.sep, readFile, parse, warn, generate];
}
"#,
        )
        .unwrap();
        // With the codemod npm package installed, its Node.js shims must not be
        // bundled: the CLI provides these modules.
        let installed = temp_dir.path().join("node_modules/codemod");
        fs::create_dir_all(installed.join("runtime")).unwrap();
        fs::write(
            installed.join("package.json"),
            r#"{ "name": "codemod", "type": "module", "exports": { "./ast-grep": "./runtime/ast-grep.mjs", "./runtime": "./runtime/runtime.mjs" } }"#,
        )
        .unwrap();
        for shim in ["ast-grep", "runtime"] {
            fs::write(
                installed.join(format!("runtime/{shim}.mjs")),
                "export const NODE_SHIM = true;\n",
            )
            .unwrap();
        }

        let bundled = bundle_js_file(temp_dir.path(), "transform.js")
            .await
            .unwrap();

        assert!(bundled.contains("node:util"));
        assert!(bundled.contains("path"));
        assert!(bundled.contains("fs/promises"));
        assert!(bundled.contains("codemod/ast-grep"));
        assert!(bundled.contains("codemod/runtime"));
        assert!(bundled.contains("codemod:llm"));
        assert!(!bundled.contains("NODE_SHIM"), "{bundled}");
    }

    /// A bundled workflow still finds its files through `import.meta`: the
    /// bundle takes the workflow's place, so it is in the same directory.
    #[tokio::test]
    async fn a_bundled_workflow_keeps_import_meta() {
        let package = tempdir().unwrap();
        let root = package.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("src/workflow.ts"),
            r#"
import { step, shell } from "codemod/workflow";
export default async function main() {
  await step("Setup", shell`${import.meta.dirname}/scripts/setup.sh`);
}
"#,
        )
        .unwrap();
        let bundled = bundle_js_file(root, "src/workflow.ts").await.unwrap();
        assert!(bundled.contains("import.meta.dirname"), "{bundled}");
    }

    /// A workflow that imports an npm package must work after publishing,
    /// though `node_modules` is not published: the workflow is bundled, and
    /// the bundle is still a workflow the engine builds and runs.
    #[tokio::test]
    async fn a_workflow_with_package_imports_runs_from_its_bundle() {
        let package = tempdir().unwrap();
        let root = package.path();
        fs::create_dir_all(root.join("node_modules/shout")).unwrap();
        fs::write(
            root.join("node_modules/shout/package.json"),
            r#"{ "name": "shout", "type": "module", "exports": "./index.js" }"#,
        )
        .unwrap();
        fs::write(
            root.join("node_modules/shout/index.js"),
            "export const shout = (text) => text.toUpperCase();\n",
        )
        .unwrap();
        fs::write(
            root.join("helpers.ts"),
            "export const suffix: string = \"!\";\n",
        )
        .unwrap();
        fs::write(
            root.join("workflow.ts"),
            r#"
import { step, forEachFile } from "codemod/workflow";
import { shout } from "shout";
import { suffix } from "./helpers.ts";

export default async function main() {
  const greeting: string = shout("hello");
  await step("Shout", forEachFile("*.txt", (file) => {
    file.write(shout(file.text.trim()) + suffix + "\n");
  }));
  return greeting;
}
"#,
        )
        .unwrap();

        let bundled = bundle_js_file(root, "workflow.ts").await.unwrap();
        assert!(bundled.contains("codemod/workflow"), "{bundled}");
        assert!(!bundled.contains("from \"shout\""), "{bundled}");

        // What a consumer gets: the bundle, without node_modules.
        let published = tempdir().unwrap();
        let workflow = published.path().join("workflow.ts");
        fs::write(&workflow, &bundled).unwrap();
        let target = tempdir().unwrap();
        fs::write(target.path().join("a.txt"), "quiet\n").unwrap();

        let loaded = codemod_workflow::load_workflow(&workflow)
            .unwrap_or_else(|e| panic!("the bundle does not build: {e}\n{bundled}"));
        let engine = codemod_workflow::Engine::new(
            std::sync::Arc::new(codemod_workflow::MemoryStore::default()),
            std::sync::Arc::new(codemod_workflow::events::CollectEvents::default()),
            std::sync::Arc::new(codemod_workflow::interaction::NonInteractive {
                approve_all: false,
            }),
            codemod_workflow::Services::default(),
        );
        let target_path = target.path().to_path_buf();
        let report = tokio::task::spawn_blocking(move || {
            engine.start(codemod_workflow::StartRequest {
                run_id: None,
                workflow: loaded,
                target: target_path,
                params: serde_json::Value::Null,
                name: None,
                dry_run: false,
                test: None,
                check_uncommitted: false,
            })
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            report.ending,
            codemod_workflow::Ending::Succeeded(serde_json::json!("HELLO")),
            "{bundled}"
        );
        assert_eq!(
            fs::read_to_string(target.path().join("a.txt")).unwrap(),
            "QUIET!\n"
        );
    }
}
