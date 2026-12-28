use crate::commands::TelemetrySenderExt;
use crate::engine::create_progress_callback;
use crate::engine::create_registry_client;
use crate::utils::resolve_capabilities::resolve_capabilities;
use crate::utils::resolve_capabilities::ResolveCapabilitiesArgs;
use crate::TelemetrySenderMutex;
use crate::CLI_VERSION;
use crate::{capabilities_security_callback::capabilities_security_callback, dirty_git_check};
use anyhow::Result;
use butterflow_core::diff::{generate_unified_diff, DiffConfig, DiffMetadata, FileDiff};
use butterflow_core::report::{convert_diffs, ExecutionReport};
use butterflow_core::utils::generate_execution_id;
use butterflow_core::utils::parse_params;
use butterflow_core::{execution::CodemodExecutionConfig, execution::PreRunCallback};
use clap::Args;
use codemod_sandbox::sandbox::engine::{
    CodemodOutput, ExecutionResult, JssgExecutionOptions, PendingFiles,
};
use codemod_sandbox::sandbox::{
    engine::execute_codemod_with_quickjs_compat, filesystem::RealFileSystem, resolvers::OxcResolver,
};
use codemod_sandbox::utils::project_discovery::find_tsconfig;
use codemod_telemetry::send_event::BaseEvent;
use language_core::SemanticProvider;
use log::{debug, error, warn};
use semantic_factory::{LazySemanticProvider, SemanticConfig};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    time::Instant,
};

/// How many times one file's transform may give way to others (see
/// [`codemod_sandbox::sandbox::engine::Transaction::aborted`]) before it fails.
const RETRIES: usize = 50;

#[derive(Args, Debug)]
pub struct Command {
    /// Path to the JavaScript file to execute
    pub js_file: String,

    /// Optional target path to run the codemod on (default: current directory)
    #[arg(long = "target", short = 't')]
    pub target_path: Option<PathBuf>,

    /// Set maximum number of concurrent threads (default: CPU cores)
    #[arg(long)]
    pub max_threads: Option<usize>,

    /// Perform a dry run without making changes
    #[arg(long)]
    pub dry_run: bool,

    /// Language to process
    #[arg(long)]
    pub language: String,

    /// Allow dirty git status
    #[arg(long)]
    pub allow_dirty: bool,

    /// No interaction mode
    #[arg(long)]
    pub no_interactive: bool,

    /// Parameters to pass to the codemod
    #[arg(long = "param", value_name = "KEY=VALUE")]
    pub params: Option<Vec<String>>,

    /// Allow fs access
    #[arg(long)]
    pub allow_fs: bool,

    /// Allow fetch access
    #[arg(long)]
    pub allow_fetch: bool,

    /// Allow child process access
    #[arg(long)]
    pub allow_child_process: bool,

    /// Enable workspace-wide semantic analysis for cross-file references.
    /// Uses the provided path as workspace root.
    #[arg(long)]
    pub semantic_workspace: Option<PathBuf>,

    /// Run the transform in 2.1 compatibility mode (`2.1`) or not (`off`).
    /// By default a transform whose package doesn't declare `engine: "2.2"`
    /// in codemod.yaml, or has none, runs in it
    #[arg(long, value_name = "MODE", value_parser = ["2.1", "off"])]
    pub compat: Option<String>,

    /// Disable colored diff output in dry-run mode
    #[arg(long)]
    pub no_color: bool,

    /// Open a web-based execution report after the run completes
    #[arg(long)]
    pub report: bool,

    #[command(flatten)]
    pub share: crate::utils::report_prompt::ShareFlags,

    /// Has no effect: workflows no longer keep state to print. Kept so
    /// existing commands still parse.
    #[arg(long, short)]
    pub verbose: bool,
}

/// The `--allow-*` flag that grants what a transform's error says is
/// missing: a module it could not import, or `fetch`.
fn missing_capability_flag(error: &str) -> Option<&'static str> {
    if error.contains("fetch is not defined") {
        return Some("--allow-fetch");
    }
    let start = error.find("Error resolving module '")? + "Error resolving module '".len();
    let module = &error[start..];
    let module = module[..module.find('\'')?].trim_start_matches("node:");
    match module.split('/').next()? {
        "fs" => Some("--allow-fs"),
        "child_process" => Some("--allow-child-process"),
        _ => None,
    }
}

pub async fn handler(args: &Command, telemetry: TelemetrySenderMutex) -> Result<()> {
    if args.no_color {
        console::set_colors_enabled(false);
    }

    let js_file_path = Path::new(&args.js_file);
    let target_directory = args
        .target_path
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap());

    let dirty_check = dirty_git_check::dirty_check(args.no_interactive);
    dirty_check(&target_directory, args.allow_dirty, None)?;

    // Verify the JavaScript file exists
    if !js_file_path.exists() {
        anyhow::bail!(
            "JavaScript file '{}' does not exist",
            js_file_path.display()
        );
    }

    // Set up the new modular system with OxcResolver
    let _filesystem = Arc::new(RealFileSystem::new());
    let script_base_dir = js_file_path
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();

    let tsconfig_path = find_tsconfig(&script_base_dir);

    let resolver = Arc::new(OxcResolver::new(script_base_dir.clone(), tsconfig_path)?);

    let capabilities = resolve_capabilities(
        ResolveCapabilitiesArgs {
            allow_fs: args.allow_fs,
            allow_fetch: args.allow_fetch,
            allow_child_process: args.allow_child_process,
        },
        None,
        Some(script_base_dir.to_path_buf()),
    );

    let capabilities_security_callback = capabilities_security_callback(args.no_interactive, None);
    let pre_run_callback = PreRunCallback {
        callback: Arc::new(Box::new(move |_, _, config: &CodemodExecutionConfig| {
            capabilities_security_callback(config).map_err(|e| {
                error!("Failed to check capabilities: {e}");
                Box::<dyn std::error::Error + Send + Sync>::from(format!(
                    "Failed to check capabilities: {e}"
                ))
            })?;
            Ok(())
        })),
    };

    let config = CodemodExecutionConfig {
        pre_run_callback: Some(pre_run_callback),
        progress_callback: Arc::new(Some(create_progress_callback())),
        target_path: Some(target_directory.to_path_buf()),
        base_path: None,
        include_globs: None,
        explicit_files: None,
        exclude_globs: None,
        dry_run: args.dry_run,
        languages: Some(vec![args.language.clone()]),
        threads: args.max_threads,
        capabilities: Some(capabilities),
    };

    let started = Instant::now();

    let params = parse_params(args.params.as_deref().unwrap_or(&[]))
        .map_err(|e| anyhow::anyhow!("Failed to parse parameters: {}", e))?;

    let compat_mode = super::compat_mode(args.compat.as_deref(), js_file_path);
    // Create semantic provider once, shared across all files. 2.1
    // compatibility mode resolves modules as 2.1 did, unless the transform
    // uses codemod/semantic (2.2's), itself or through what it imports.
    let resolution_2_1 =
        compat_mode && !codemod_workflow::api_compat::reaches_semantic(js_file_path);
    let semantic_provider: Option<Arc<dyn SemanticProvider>> =
        if let Some(workspace_root) = &args.semantic_workspace {
            Some(Arc::new(LazySemanticProvider::new(
                SemanticConfig::workspace_scope(workspace_root.clone())
                    .with_2_1_resolution(resolution_2_1),
            )))
        } else {
            Some(Arc::new(LazySemanticProvider::file_scope()))
        };

    // For workspace scope semantic analysis, pre-index all target files
    if let Some(ref provider) = semantic_provider {
        if provider.mode() == language_core::ProviderMode::WorkspaceScope {
            let target_files: Vec<PathBuf> = config.collect_files();
            for file_path in &target_files {
                if file_path.is_file() {
                    if let Ok(content) = std::fs::read_to_string(file_path) {
                        let _ = provider.notify_file_processed(file_path, &content);
                    }
                }
            }
        }
    }

    // 2.1 compatibility mode: what codemod 1.x's `codemod:metrics` counts
    // in any file of the run, for the report's `metrics`.
    let v1_metrics = codemod_sandbox::v1_metrics::MetricsContext::new();
    let compat = compat_mode.then(|| codemod_sandbox::ApiCompat {
        workspace: args.semantic_workspace.is_some(),
        root: None,
        metrics: Some(v1_metrics.clone()),
    });
    let capabilities_for_closure = config.capabilities.clone();
    let language: codemod_sandbox::CodemodLang = args
        .language
        .clone()
        .parse()
        .unwrap_or_else(|_| panic!("Invalid language: {}", args.language));
    let runtime_event_output = super::RuntimeEventOutput::stdout().for_package(
        codemod_workflow::api_compat::script_package_name(js_file_path),
    );

    // Create diff config for dry-run mode
    let diff_config = DiffConfig::with_color_control(args.no_color);

    // Collect diffs only when a report can be shown or shared: a real run
    // otherwise keeps every written file's text until it ends for nothing.
    let keep_diffs = wants_report_diffs(
        args.report,
        args.share.share,
        crate::utils::interactive::is_interactive(args.no_interactive),
    );
    let diff_collector: Option<Arc<Mutex<Vec<FileDiff>>>> =
        keep_diffs.then(|| Arc::new(Mutex::new(Vec::new())));
    let execution_errors = Mutex::new(Vec::<String>::new());
    let recovered = AtomicUsize::new(0);
    let target_directory_for_report = target_directory.clone();

    // Every file's text goes through `pending`, so a file changed by several
    // transforms (its own, and other files' `jssgTransform` calls) keeps all
    // of the changes. Each file's transform runs in a transaction: what it
    // returns and what its `jssgTransform` calls change are kept only when
    // it succeeds (`root.write()` writes at once and is not rolled back).
    // Once no transform holds a changed file it is written, so a later
    // `root.write()` starts from it; a dry run keeps everything in memory
    // and shows it at the end. Renames are applied at the end.
    let pending = PendingFiles::default();
    // Keyed by the file's canonical path: the path it was given as (to
    // remove, so renaming a symlink removes the link, not its target) and
    // the new path.
    let renames = Mutex::new(BTreeMap::<PathBuf, (PathBuf, PathBuf)>::new());
    // A real run writes files as transforms release them, maybe more than
    // once: each file's text before its first write and after its last, for
    // the report.
    let written = Arc::new(Mutex::new(
        BTreeMap::<PathBuf, (Option<String>, String)>::new(),
    ));
    let note_written = |path: &Path, before: Option<String>, after: &str| {
        if keep_diffs {
            note_write(&written, path, before, after);
        }
    };
    // 2.1's `root.write()` writes past `pending`: what it wrote (or, in a
    // dry run, would have) is reported with the rest.
    let direct_dry = Arc::new(Mutex::new(Vec::<(PathBuf, Option<String>, String)>::new()));
    {
        let written = Arc::clone(&written);
        let direct_dry = Arc::clone(&direct_dry);
        pending.observe_direct_writes(Arc::new(move |path, before, after, dry_run| {
            if dry_run {
                direct_dry
                    .lock()
                    .unwrap()
                    .push((path.to_path_buf(), before, after.to_string()));
            } else if keep_diffs {
                note_write(&written, path, before, after);
            }
        }));
    }
    let write_released = || {
        if config.dry_run {
            return;
        }
        for (path, error) in pending.write_released(|path, text| {
            // The run is one step: answers keep describing the file as it
            // was when the run started.
            if let Some(ref provider) = semantic_provider {
                let _ = provider.snapshot_content(path);
            }
            let before = if keep_diffs {
                std::fs::read_to_string(path).ok()
            } else {
                None
            };
            std::fs::write(path, text)?;
            note_written(path, before, text);
            Ok(())
        }) {
            execution_errors.lock().unwrap().push(format!(
                "Failed to write modified file {}: {}",
                path.display(),
                error
            ));
        }
    };

    // The walker blocks while its workers drive transforms on the CLI runtime.
    let runtime = tokio::runtime::Handle::current();
    let execute_file = |file_path: &Path, _config: &CodemodExecutionConfig| {
        // Only process files
        if !file_path.is_file() {
            return;
        }

        let mut attempts = 0;
        loop {
            let runtime_event_buffer = super::RuntimeEventBuffer::new();
            let runtime_event_callback = runtime_event_buffer.callback_for_title(
                super::display_path_title(file_path, Some(&target_directory)),
            );

            let transaction = pending.begin();
            let (content, taken) = match pending.take(file_path) {
                Ok(taken) => taken,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    warn!("Failed to read file {}: {}", file_path.display(), e);
                    transaction.finish(false);
                    return;
                }
                // Another transform kept it too long: the file was not transformed.
                Err(e) => {
                    transaction.finish(false);
                    execution_errors.lock().unwrap().push(format!(
                        "Failed to execute codemod on {}:\n{}",
                        file_path.display(),
                        e
                    ));
                    return;
                }
            };

            let options = JssgExecutionOptions {
                script_path: js_file_path,
                resolver: resolver.clone(),
                language,
                file_path,
                content: &content,
                selector_config: None,
                params: Some(params.clone()),
                matrix_values: None,
                capabilities: capabilities_for_closure.clone(),
                semantic_provider: semantic_provider.clone(),
                llm_request_handler: None,
                runtime_event_callback: Some(runtime_event_callback),
                cancellation_flag: None,
                test_mode: false,
                // In a dry run the script's own file system access is off too.
                dry_run: config.dry_run,
                target_directory: &target_directory,
                pending_files: Some(pending.clone()),
            };
            // What this attempt counts is added to the run's once it is not
            // to be done again.
            let attempt_metrics = v1_metrics.attempt();
            let compat = compat.clone().map(|compat| codemod_sandbox::ApiCompat {
                metrics: Some(attempt_metrics.clone()),
                ..compat
            });
            let result = runtime.block_on(execute_codemod_with_quickjs_compat(options, compat));

            // It gave way to another file's transform that was waiting for a
            // file it held, so what it did is incomplete: drop it and run it
            // again once that one is done.
            if transaction.aborted() {
                drop(taken);
                transaction.give_way();
                attempts += 1;
                if attempts < RETRIES {
                    continue;
                }
                runtime_event_output.flush(&runtime_event_buffer);
                execution_errors.lock().unwrap().push(format!(
                    "Failed to execute codemod on {}:\nother files' transforms kept waiting for the files this one changes with jssgTransform; run it again",
                    file_path.display()
                ));
                return;
            }
            attempt_metrics.keep();

            let outcome = match result {
                Ok(CodemodOutput {
                    primary,
                    secondary,
                    recovered_syntax,
                    ..
                }) => {
                    if recovered_syntax {
                        recovered.fetch_add(1, Ordering::Relaxed);
                    }
                    let mut file_renames = Vec::new();
                    if let ExecutionResult::Modified(modified) = primary {
                        taken.set(modified.content);
                        if let Some(to) = modified.rename_to {
                            file_renames
                                .push((taken.path().to_path_buf(), (file_path.to_path_buf(), to)));
                        }
                    }
                    // What `jssgTransform` made of other files is in
                    // `pending`; only their renames are left to note.
                    for change in secondary {
                        if let ExecutionResult::Modified(modified) = change.result {
                            if let Some(to) = modified.rename_to {
                                let key = change
                                    .path
                                    .canonicalize()
                                    .unwrap_or_else(|_| change.path.clone());
                                file_renames.push((key, (change.path, to)));
                            }
                        }
                    }
                    Ok(file_renames)
                }
                Err(e) => Err(e.to_string()),
            };
            drop(taken);

            // A transform still running would change files after they are
            // given back: refuse what this one did.
            let outcome = match outcome {
                Ok(_) if transaction.unsettled() => Err(
                    "a jssgTransform() call was still running when the transform finished; await it"
                        .to_string(),
                ),
                outcome => outcome,
            };
            match outcome {
                Ok(file_renames) => {
                    // Before the files are given back, so a later transform
                    // of one of them renames it last.
                    renames.lock().unwrap().extend(file_renames);
                    transaction.finish(true);
                }
                Err(e) => {
                    transaction.finish(false);
                    let hint = missing_capability_flag(&e)
                        .map(|flag| format!("\nThe transform needs a capability: pass {flag}."))
                        .unwrap_or_default();
                    execution_errors.lock().unwrap().push(format!(
                        "Failed to execute codemod on {}:\n{}{hint}",
                        file_path.display(),
                        e
                    ));
                }
            }
            write_released();
            runtime_event_output.flush(&runtime_event_buffer);
            return;
        }
    };
    let executed = tokio::task::block_in_place(|| config.execute(execute_file));
    // Nothing ran (a capability was refused, the target can't be read):
    // the run failed.
    if let Err(error) = executed {
        anyhow::bail!("{error}");
    }
    let recovered = recovered.load(Ordering::Relaxed);
    if recovered > 0 {
        eprintln!("{recovered} files had syntax errors; transformed with error recovery");
    }

    // Every file is done: apply what is left (everything, in a dry run).
    let mut renames = renames.into_inner().unwrap();
    // Each renamed file's new path, by the path it was given as and its
    // canonical path: the report shows a file under the path it had, and
    // withholds its diff when either path may hold secrets.
    let mut moved: HashMap<PathBuf, PathBuf> = HashMap::new();
    // A renamed file's earlier writes are recorded under its canonical path:
    // its rename is recorded there too, so it is one change.
    let mut canonical_of: HashMap<PathBuf, PathBuf> = HashMap::new();
    for (canonical, (given, to)) in &renames {
        moved.insert(canonical.clone(), to.clone());
        moved.insert(given.clone(), to.clone());
        canonical_of.insert(given.clone(), canonical.clone());
    }
    type Change = (PathBuf, Option<String>, String, Option<PathBuf>);
    let mut changes: Vec<Change> = pending
        .changed()
        .into_iter()
        .map(|(path, original, content)| match renames.remove(&path) {
            Some((given, to)) => (given, Some(original), content, Some(to)),
            None => (path, Some(original), content, None),
        })
        .collect();
    // Files whose new text is written already, or that were only renamed.
    for (given, to) in renames.into_values() {
        if let Ok(text) = std::fs::read_to_string(&given) {
            changes.push((given, Some(text.clone()), text, Some(to)));
        }
    }
    changes.extend(
        pending
            .created()
            .into_iter()
            .map(|(path, content)| (path, None, content, None)),
    );
    changes.sort();

    // A dry run's `root.write()` calls, each file from its text on disk to
    // the last text written. A file its own transform changed too is one
    // change, as in a real run: both edits on its text on disk.
    let mut direct: BTreeMap<PathBuf, (Option<String>, String)> = BTreeMap::new();
    for (path, before, after) in std::mem::take(&mut *direct_dry.lock().unwrap()) {
        direct
            .entry(path)
            .or_insert_with(|| (before, String::new()))
            .1 = after;
    }
    if !direct.is_empty() {
        let canonical = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let mut by_canonical: HashMap<PathBuf, PathBuf> = direct
            .keys()
            .map(|path| (canonical(path), path.clone()))
            .collect();
        for (path, original, content, _) in &mut changes {
            let Some(original) = original.as_deref() else {
                continue;
            };
            let Some(key) = by_canonical.remove(&canonical(path)) else {
                continue;
            };
            let (before, after) = direct.remove(&key).unwrap_or_default();
            if before.as_deref() == Some(original) {
                *content = merge_edits(original, content, &after);
            } else {
                // The transform started from other text: the write is last.
                *content = after;
            }
        }
    }

    let report_diff = |path: &Path, original: &str, content: &str| {
        let Some(ref collector) = diff_collector else {
            return;
        };
        let plain_config = DiffConfig {
            color: false,
            ..DiffConfig::default()
        };
        let mut plain_diff = generate_unified_diff(
            path,
            original,
            content,
            &plain_config,
            DiffMetadata {
                step_id: Some("jssg".to_string()),
                step_name: Some("JSSG".to_string()),
                ..DiffMetadata::default()
            },
        );
        plain_diff.sensitive |= moved.get(path).is_some_and(|to| {
            butterflow_core::report::is_sensitive_share_path(&to.to_string_lossy())
        });
        if let Ok(mut diffs) = collector.lock() {
            diffs.push(plain_diff);
        }
    };

    for (change_path, original, content, rename_to) in &changes {
        let write_path = rename_to.as_deref().unwrap_or(change_path);
        if !config.dry_run {
            let written = if original.is_none() {
                target_file_create(write_path, content)
            } else {
                std::fs::write(write_path, content)
            };
            if let Err(e) = written {
                execution_errors.lock().unwrap().push(format!(
                    "Failed to write modified file {}: {}",
                    write_path.display(),
                    e
                ));
                continue;
            }
            // If renamed, delete the original file
            if rename_to.is_some() && write_path != change_path.as_path() {
                if let Err(e) = std::fs::remove_file(change_path) {
                    execution_errors.lock().unwrap().push(format!(
                        "Failed to remove original file {}: {}",
                        change_path.display(),
                        e
                    ));
                } else {
                    debug!(
                        "Renamed file: {} -> {}",
                        change_path.display(),
                        write_path.display()
                    );
                }
            } else {
                debug!("Modified file: {}", change_path.display());
            }
            // Notify semantic provider of the change
            if let Some(ref provider) = semantic_provider {
                let _ = provider.notify_file_processed(write_path, content);
            }
            note_written(
                canonical_of
                    .get(change_path)
                    .map_or(change_path.as_path(), PathBuf::as_path),
                original.clone(),
                content,
            );
        } else {
            // Dry-run mode: print diff
            if rename_to.is_some() {
                println!(
                    "Rename: {} -> {}",
                    change_path.display(),
                    write_path.display()
                );
            }
            let diff = generate_unified_diff(
                change_path,
                original.as_deref().unwrap_or_default(),
                content,
                &diff_config,
                DiffMetadata::default(),
            );
            diff.print();

            report_diff(
                change_path,
                original.as_deref().unwrap_or_default(),
                content,
            );

            debug!("Would modify file (dry run): {}", change_path.display());
        }
    }
    // A dry run's `root.write()` calls to files no transform changed.
    for (path, (before, after)) in direct {
        let before = before.unwrap_or_default();
        if before != after {
            generate_unified_diff(
                &path,
                &before,
                &after,
                &diff_config,
                DiffMetadata::default(),
            )
            .print();
            report_diff(&path, &before, &after);
        }
    }
    // A real run's changes, each file once: from before its first write.
    // A rename with the same text and a new empty file are changes too.
    let written = std::mem::take(&mut *written.lock().unwrap());
    for (path, (before, after)) in written {
        if before.as_deref() != Some(after.as_str()) || moved.contains_key(&path) {
            report_diff(&path, before.as_deref().unwrap_or_default(), &after);
        }
    }

    let duration_ms = started.elapsed().as_millis() as f64;
    let seconds = duration_ms / 1000.0;
    println!("✨ Done in {seconds:.3}s");

    // A file that could not be written is tried again after each later file
    // and at the end: report its error once.
    let mut seen = std::collections::HashSet::new();
    let collected_errors: Vec<String> = execution_errors
        .lock()
        .map(|errors| errors.clone())
        .unwrap_or_default()
        .into_iter()
        .filter(|error| seen.insert(error.clone()))
        .collect();
    match collected_errors.as_slice() {
        [] => {}
        [error] => return Err(anyhow::anyhow!("{error}")),
        // Each on its own: rendered together, a JavaScript error's
        // diagnostic would hide the others.
        errors => {
            for error in errors {
                eprintln!("{}", crate::diagnostics::render_error_message(error));
            }
            eprintln!(
                "{}",
                console::style(format!(
                    "jssg run failed with {} errors (above).",
                    errors.len()
                ))
                .red()
                .bold()
            );
            return Err(crate::workflow_exec::WorkflowFailureAlreadyReported.into());
        }
    }

    let collected_diffs = diff_collector
        .map(|c| c.lock().unwrap().clone())
        .unwrap_or_default();
    let files_modified = collected_diffs.len();
    // As 1.x: a run that only counted with codemod:metrics also offers the
    // report, and shows the counts in the terminal when it isn't opened.
    let counted = !v1_metrics.is_empty();

    let show_report = args.share.should_show_report(
        args.report,
        args.no_interactive,
        files_modified.max(usize::from(counted)),
    );
    if crate::utils::prompt::cancelled() {
        return Ok(());
    }
    if show_report || args.share.share {
        let registry_client = create_registry_client(None)?;
        let mut report = ExecutionReport::build(
            args.js_file.clone(),
            None,
            duration_ms,
            args.dry_run,
            target_directory_for_report.display().to_string(),
            CLI_VERSION.to_string(),
            files_modified,
            0,
            0,
            convert_diffs(
                &collected_diffs,
                &target_directory_for_report.display().to_string(),
            ),
        )
        .with_registry_link_url(Some(
            crate::utils::registry_link::registry_link_url_for_local_run(
                &registry_client.config.default_registry,
            ),
        ));
        report.metrics = report_metrics(&v1_metrics);

        use codemod_workflow::redact::{environment, Redactor};
        crate::utils::report_prompt::share_and_show(
            report,
            std::sync::Arc::new(Redactor::with_env(environment())),
            &args.share,
            show_report,
        )
        .await?;
    }
    if !show_report && counted {
        print!("{}", v1_metrics_table(&v1_metrics));
    }

    // Generate a 20-byte execution ID (160 bits of entropy for collision resistance)
    let execution_id = generate_execution_id();

    telemetry
        .send_event_logged(
            BaseEvent {
                kind: "localJssgExecuted".to_string(),
                properties: HashMap::from([
                    ("executionId".to_string(), execution_id.clone()),
                    ("runTimeSeconds".to_string(), seconds.to_string()),
                    ("language".to_string(), args.language.clone()),
                    ("dirtyRun".to_string(), args.allow_dirty.to_string()),
                    ("dryRun".to_string(), args.dry_run.to_string()),
                    ("cliVersion".to_string(), CLI_VERSION.to_string()),
                    ("os".to_string(), std::env::consts::OS.to_string()),
                    ("arch".to_string(), std::env::consts::ARCH.to_string()),
                ]),
            },
            None,
        )
        .await;

    Ok(())
}

/// `base` with both `ours` and `theirs`' edits, by line: each edit `theirs`
/// made is applied to `ours` where `ours` left those lines as they were.
/// Where both changed the same lines, `theirs` wins, as the later write.
fn merge_edits(base: &str, ours: &str, theirs: &str) -> String {
    use similar::{capture_diff_slices, Algorithm, DiffOp};
    let base_lines: Vec<&str> = base.split_inclusive('\n').collect();
    let ours_lines: Vec<&str> = ours.split_inclusive('\n').collect();
    let theirs_lines: Vec<&str> = theirs.split_inclusive('\n').collect();
    // Where each base line is in `ours`, for the lines `ours` kept.
    let mut in_ours: Vec<Option<usize>> = vec![None; base_lines.len() + 1];
    for op in capture_diff_slices(Algorithm::Myers, &base_lines, &ours_lines) {
        if let DiffOp::Equal {
            old_index,
            new_index,
            len,
        } = op
        {
            for i in 0..len {
                in_ours[old_index + i] = Some(new_index + i);
            }
        }
    }
    in_ours[base_lines.len()] = Some(ours_lines.len());
    // `theirs`' edits as (base range, new lines), mapped onto `ours`.
    let mut edits: Vec<(usize, usize, &[&str])> = Vec::new();
    for op in capture_diff_slices(Algorithm::Myers, &base_lines, &theirs_lines) {
        let (old_index, old_len, new_index, new_len) = match op {
            DiffOp::Equal { .. } => continue,
            DiffOp::Delete {
                old_index,
                old_len,
                new_index,
            } => (old_index, old_len, new_index, 0),
            DiffOp::Insert {
                old_index,
                new_index,
                new_len,
            } => (old_index, 0, new_index, new_len),
            DiffOp::Replace {
                old_index,
                old_len,
                new_index,
                new_len,
            } => (old_index, old_len, new_index, new_len),
        };
        // The lines it replaces (or the line it inserts before) must be
        // unchanged in `ours`, in one piece.
        let Some(start) = in_ours[old_index] else {
            return theirs.to_string();
        };
        let kept =
            (old_index..old_index + old_len).all(|i| in_ours[i] == Some(start + (i - old_index)));
        if !kept {
            return theirs.to_string();
        }
        edits.push((
            start,
            old_len,
            &theirs_lines[new_index..new_index + new_len],
        ));
    }
    let mut merged: Vec<&str> = ours_lines.clone();
    for (start, len, lines) in edits.into_iter().rev() {
        merged.splice(start..start + len, lines.iter().copied());
    }
    merged.concat()
}

/// Whether a run keeps its diffs: only `--report`, `--share` or a terminal
/// that may be asked to open the report use them.
fn wants_report_diffs(report: bool, share: bool, interactive: bool) -> bool {
    report || share || interactive
}

/// Records a write of `path` for the report: its text before the first
/// write and after the last.
fn note_write(
    written: &Mutex<BTreeMap<PathBuf, (Option<String>, String)>>,
    path: &Path,
    before: Option<String>,
    after: &str,
) {
    let mut written = written.lock().unwrap();
    let entry = written
        .entry(path.to_path_buf())
        .or_insert_with(|| (before, String::new()));
    entry.1 = after.to_string();
}

/// What codemod 1.x's `codemod:metrics` counted (2.1 compatibility mode), as
/// the report's `metrics`.
fn report_metrics(
    metrics: &codemod_sandbox::v1_metrics::MetricsContext,
) -> HashMap<String, Vec<butterflow_core::report::ReportMetricEntry>> {
    metrics
        .get_all()
        .into_iter()
        .map(|(name, entries)| {
            let entries = entries
                .into_iter()
                .map(|entry| butterflow_core::report::ReportMetricEntry {
                    cardinality: entry.cardinality.into_iter().collect(),
                    count: entry.count,
                })
                .collect();
            (name, entries)
        })
        .collect()
}

/// 1.x's "Metrics:" table of what `codemod:metrics` counted: each metric's
/// entries by count, largest first, as `key=value, ...: count` (just the
/// count for an entry without labels).
fn v1_metrics_table(metrics: &codemod_sandbox::v1_metrics::MetricsContext) -> String {
    use std::fmt::Write;
    let mut table = String::from("\nMetrics:\n");
    for (name, mut entries) in metrics.get_all() {
        if entries.is_empty() {
            continue;
        }
        let _ = writeln!(table, "  {name}:");
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.count));
        for entry in entries {
            let labels: Vec<String> = entry
                .cardinality
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect();
            if labels.is_empty() {
                let _ = writeln!(table, "    {}", entry.count);
            } else {
                let _ = writeln!(table, "    {}: {}", labels.join(", "), entry.count);
            }
        }
    }
    table
}

fn target_file_create(path: &Path, content: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(content.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::{merge_edits, missing_capability_flag, wants_report_diffs};

    #[test]
    fn an_unattended_run_without_report_or_share_keeps_no_diffs() {
        // A --no-interactive run (CI, the performance guard) never shows a
        // report: keeping every written file's text cost ~2 KB per file.
        assert!(!wants_report_diffs(false, false, false));
        assert!(wants_report_diffs(true, false, false));
        assert!(wants_report_diffs(false, true, false));
        assert!(wants_report_diffs(false, false, true));
    }

    #[test]
    fn prints_what_codemod_metrics_counted_as_1x_did() {
        let metrics = codemod_sandbox::v1_metrics::MetricsContext::new();
        let label = |k: &str, v: &str| vec![(k.to_string(), v.to_string())];
        metrics.increment("calls", label("arg", "1"), 2);
        metrics.increment("calls", label("arg", "2"), 5);
        metrics.increment(
            "calls",
            vec![("b".into(), "y".into()), ("a".into(), "x".into())],
            1,
        );
        metrics.increment("total", vec![], 3);
        assert_eq!(
            super::v1_metrics_table(&metrics),
            "\nMetrics:\n  calls:\n    arg=2: 5\n    arg=1: 2\n    a=x, b=y: 1\n  total:\n    3\n"
        );
    }

    #[test]
    fn names_the_flag_for_a_missing_capability() {
        let error = |module: &str| {
            format!("Runtime error: Failed to declare module: Error: Error resolving module '{module}' from '/x/t.ts'")
        };
        assert_eq!(
            missing_capability_flag(&error("child_process")),
            Some("--allow-child-process")
        );
        assert_eq!(
            missing_capability_flag(&error("node:fs/promises")),
            Some("--allow-fs")
        );
        assert_eq!(
            missing_capability_flag("ReferenceError: fetch is not defined"),
            Some("--allow-fetch")
        );
        assert_eq!(missing_capability_flag(&error("lodash")), None);
        assert_eq!(missing_capability_flag("Error: boom"), None);
    }

    #[test]
    fn merge_edits_keeps_both_writes() {
        let base = "a = 1\nb = 1\nc = 1\n";
        assert_eq!(
            merge_edits(
                base,
                "a = 2\nb = 1\nc = 1\n",
                "a = 1\nb = 1\nc = 3\n// end\n"
            ),
            "a = 2\nb = 1\nc = 3\n// end\n"
        );
        // The same line changed by both: the later write wins.
        assert_eq!(
            merge_edits(base, "a = 2\nb = 1\nc = 1\n", "a = 9\nb = 1\nc = 1\n"),
            "a = 9\nb = 1\nc = 1\n"
        );
    }
}
