use codemod_llrt_capabilities::types::LlrtSupportedModules;
use codemod_sandbox::sandbox::engine::language_data::get_extensions_for_language;
use ignore::{
    overrides::{Override, OverrideBuilder},
    WalkBuilder, WalkState,
};
use std::{
    collections::HashSet,
    error::Error,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

/// The walker every task selects files with: `.gitignore` and friends are
/// honoured (also outside a git repository), hidden files are included, and
/// links are not followed.
pub fn file_walker(base: &Path, overrides: Option<Override>) -> WalkBuilder {
    let mut builder = WalkBuilder::new(base);
    if let Some(overrides) = overrides {
        builder.overrides(overrides);
    }
    builder
        .follow_links(false)
        .git_ignore(true)
        .git_global(true)
        .git_exclude(true)
        .require_git(false)
        .parents(true)
        .ignore(true)
        .hidden(false)
        // Hidden files are walked, but git's own files never are: a `.git`
        // directory, or the `.git` file of a worktree or submodule.
        .filter_entry(|entry| entry.file_name() != ".git");
    builder
}

/// Globs that match a language's files (`**/*.ts`, ...), for a language name
/// or alias as transforms use them.
pub fn language_globs(language: &str) -> Result<Vec<String>, String> {
    let parsed = language
        .parse()
        .map_err(|_| format!("unknown language '{language}'"))?;
    Ok(get_extensions_for_language(parsed)
        .into_iter()
        .map(|extension| format!("**/*{extension}"))
        .collect())
}

/// Include and exclude globs as walker overrides; `None` without any.
pub fn glob_overrides(
    base: &Path,
    include: &[String],
    exclude: &[String],
) -> Result<Option<Override>, String> {
    if include.is_empty() && exclude.is_empty() {
        return Ok(None);
    }
    let mut builder = OverrideBuilder::new(base);
    for glob in include {
        builder
            .add(glob)
            .map_err(|e| format!("Invalid include glob '{glob}': {e}"))?;
    }
    for glob in exclude {
        let pattern = if glob.starts_with('!') {
            glob.to_string()
        } else {
            format!("!{glob}")
        };
        builder
            .add(&pattern)
            .map_err(|e| format!("Invalid exclude glob '{pattern}': {e}"))?;
    }
    builder
        .build()
        .map(Some)
        .map_err(|e| format!("Failed to build glob overrides: {e}"))
}

/// The files under `base` the globs select, sorted. Entries that cannot be
/// read are left out.
pub fn select_files(
    base: &Path,
    include: &[String],
    exclude: &[String],
) -> Result<Vec<PathBuf>, String> {
    let overrides = glob_overrides(base, include, exclude)?;
    let mut walking = codemod_trace::timer("select.walk", || "");
    // The files the ignore files left out: a second walk without them, only
    // when asked, since it may cross `node_modules`.
    let count_ignored = walking.on() && std::env::var_os("CODEMOD_TRACE_IGNORED").is_some();
    let again = count_ignored.then(|| overrides.clone());
    let mut files: Vec<PathBuf> = file_walker(base, overrides)
        .threads(1)
        .build()
        .flatten()
        .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
        .map(|entry| entry.into_path())
        .collect();
    files.sort();
    if walking.on() {
        walking.add("listed", files.len() as u64);
        drop(walking);
        if let Some(overrides) = again {
            let mut counting = codemod_trace::timer("select.count_ignored", || "");
            let mut walker = file_walker(base, overrides);
            walker
                .git_ignore(false)
                .git_global(false)
                .git_exclude(false)
                .ignore(false)
                .parents(false);
            let all = walker
                .build()
                .flatten()
                .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
                .count();
            counting.add("ignored", all.saturating_sub(files.len()) as u64);
        }
    }
    Ok(files)
}

type PreRunCallbackError = Box<dyn Error + Send + Sync>;
type PreRunCallbackFn = Box<
    dyn Fn(&Path, bool, &CodemodExecutionConfig) -> Result<(), PreRunCallbackError> + Send + Sync,
>;

#[derive(Clone)]
pub struct PreRunCallback {
    pub callback: Arc<PreRunCallbackFn>,
}

type ProgressCallbackFn = Box<dyn Fn(&str, &str, &str, Option<&u64>, &u64) + Send + Sync>;

#[derive(Clone)]
pub struct ProgressCallback {
    pub callback: Arc<ProgressCallbackFn>,
}

/// Shared execution context to minimize Arc cloning in parallel processing
struct SharedExecutionContext<'a, F>
where
    F: Fn(&Path, &CodemodExecutionConfig) + Send + Sync,
{
    task_id: Arc<str>,
    progress_callback: Arc<Option<ProgressCallback>>,
    callback: Arc<F>,
    config: &'a CodemodExecutionConfig,
    processed_count: Arc<AtomicU64>,
    total_files: u64,
}

#[derive(Clone)]
pub struct CodemodExecutionConfig {
    /// Callback to run before the codemod execution
    pub pre_run_callback: Option<PreRunCallback>,
    /// Callback to report progress
    pub progress_callback: Arc<Option<ProgressCallback>>,
    /// Path to the target file or directory
    pub target_path: Option<PathBuf>,
    /// Path to the base directory relative to the target path
    pub base_path: Option<PathBuf>,
    /// Globs to include
    pub include_globs: Option<Vec<String>>,
    /// Explicit files to process without glob walking
    pub explicit_files: Option<Vec<PathBuf>>,
    /// Globs to exclude
    pub exclude_globs: Option<Vec<String>>,
    /// Dry run mode
    pub dry_run: bool,
    /// Language
    pub languages: Option<Vec<String>>,
    /// Number of threads to use
    pub threads: Option<usize>,
    /// Capabilities
    pub capabilities: Option<HashSet<LlrtSupportedModules>>,
}

impl CodemodExecutionConfig {
    /// Execute the codemod by iterating through files and calling the provided callback
    pub fn execute<F>(&self, callback: F) -> Result<(), Box<dyn Error>>
    where
        F: Fn(&Path, &CodemodExecutionConfig) + Send + Sync,
    {
        self.execute_with_task_id("main", callback)
    }

    pub fn execute_before_finish<F, G>(
        &self,
        callback: F,
        before_finish: G,
    ) -> Result<(), Box<dyn Error>>
    where
        F: Fn(&Path, &CodemodExecutionConfig) + Send + Sync,
        G: FnOnce(),
    {
        self.execute_with_task_id_before_finish("main", callback, before_finish)
    }

    /// Execute the codemod with a specific task ID for progress tracking
    pub fn execute_with_task_id<F>(&self, task_id: &str, callback: F) -> Result<(), Box<dyn Error>>
    where
        F: Fn(&Path, &CodemodExecutionConfig) + Send + Sync,
    {
        self.execute_with_task_id_before_finish(task_id, callback, || {})
    }

    pub fn execute_with_task_id_before_finish<F, G>(
        &self,
        task_id: &str,
        callback: F,
        before_finish: G,
    ) -> Result<(), Box<dyn Error>>
    where
        F: Fn(&Path, &CodemodExecutionConfig) + Send + Sync,
        G: FnOnce(),
    {
        let search_base = self.get_search_base()?;

        if let Some(ref pre_run_cb) = self.pre_run_callback {
            (pre_run_cb.callback)(&search_base, !self.dry_run, self)
                .map_err(|e| -> Box<dyn Error> { e })?;
        }

        let explicit_files = self.explicit_files.clone();
        let globs = if explicit_files.is_some() {
            None
        } else {
            self.build_globs(&search_base)?
        };

        let total_files = if let Some(files) = explicit_files.as_ref() {
            files.len() as u64
        } else {
            self.count_files(&search_base, &globs)?
        };

        if let Some(ref progress_cb) = self.progress_callback.as_ref() {
            (progress_cb.callback)(task_id, "start", "counting", Some(&total_files), &0);
        }

        let shared_context = Arc::new(SharedExecutionContext {
            task_id: Arc::from(task_id),
            progress_callback: self.progress_callback.clone(),
            callback: Arc::new(callback),
            config: self,
            processed_count: Arc::new(AtomicU64::new(0)),
            total_files,
        });

        if let Some(files) = explicit_files {
            for file_path in files {
                if let Some(ref progress_cb) = shared_context.progress_callback.as_ref() {
                    let file_path_str = file_path.to_string_lossy();
                    (progress_cb.callback)(
                        &shared_context.task_id,
                        &file_path_str,
                        "processing",
                        Some(&shared_context.total_files),
                        &shared_context.processed_count.load(Ordering::Relaxed),
                    );
                }

                (shared_context.callback)(&file_path, shared_context.config);

                let current_count = shared_context
                    .processed_count
                    .fetch_add(1, Ordering::Relaxed);

                if let Some(ref progress_cb) = shared_context.progress_callback.as_ref() {
                    (progress_cb.callback)(
                        &shared_context.task_id,
                        "",
                        "increment",
                        Some(&shared_context.total_files),
                        &(current_count + 1),
                    );
                }
            }
        } else {
            let num_threads = self.threads.unwrap_or_else(|| {
                std::thread::available_parallelism()
                    .map_or(1, |n| n.get())
                    .min(12)
            });

            let walker = file_walker(&search_base, globs)
                .threads(num_threads)
                .build_parallel();

            walker.run(|| {
                let ctx = Arc::clone(&shared_context);

                Box::new(move |entry| match entry {
                    Ok(dir_entry) => {
                        let file_path = dir_entry.path();

                        if dir_entry.file_type().is_some_and(|ft| ft.is_file()) {
                            if let Some(ref progress_cb) = ctx.progress_callback.as_ref() {
                                let file_path_str = file_path.to_string_lossy();
                                (progress_cb.callback)(
                                    &ctx.task_id,
                                    &file_path_str,
                                    "processing",
                                    Some(&ctx.total_files),
                                    &ctx.processed_count.load(Ordering::Relaxed),
                                );
                            }

                            (ctx.callback)(file_path, ctx.config);

                            let current_count = ctx.processed_count.fetch_add(1, Ordering::Relaxed);

                            if let Some(ref progress_cb) = ctx.progress_callback.as_ref() {
                                (progress_cb.callback)(
                                    &ctx.task_id,
                                    "",
                                    "increment",
                                    Some(&ctx.total_files),
                                    &(current_count + 1),
                                );
                            }
                        }
                        WalkState::Continue
                    }
                    // An entry that cannot be read is left out, as when counting.
                    Err(_) => WalkState::Continue,
                })
            });
        }

        before_finish();

        if let Some(ref progress_cb) = self.progress_callback.as_ref() {
            let final_count = shared_context.processed_count.load(Ordering::Relaxed);
            (progress_cb.callback)(task_id, "", "finish", Some(&total_files), &final_count);
        }

        Ok(())
    }

    /// Count total files that will be processed
    fn count_files(&self, search_base: &Path, globs: &Option<Override>) -> Result<u64, String> {
        let walker = file_walker(search_base, globs.clone()).threads(1).build();

        let mut count = 0u64;
        for entry in walker {
            match entry {
                Ok(dir_entry) => {
                    if dir_entry.file_type().is_some_and(|ft| ft.is_file()) {
                        count += 1;
                    }
                }
                Err(_) => {
                    continue;
                }
            }
        }

        Ok(count)
    }

    /// Collect all files that will be processed into a Vec
    /// This is useful for pre-processing files (e.g., semantic analysis indexing)
    pub fn collect_files(&self) -> Vec<PathBuf> {
        self.try_collect_files().unwrap_or_default()
    }

    /// The files [`Self::execute`] would visit, in walk order, from one walk;
    /// fails as it does on a bad base path or glob.
    pub fn try_collect_files(&self) -> Result<Vec<PathBuf>, String> {
        let search_base = self.get_search_base()?;

        if let Some(files) = self.explicit_files.clone() {
            return Ok(files);
        }

        let globs = self.build_globs(&search_base)?;

        let walker = file_walker(&search_base, globs).threads(1).build();

        let mut files = Vec::new();
        for dir_entry in walker.flatten() {
            if dir_entry.file_type().is_some_and(|ft| ft.is_file()) {
                files.push(dir_entry.path().to_path_buf());
            }
        }

        Ok(files)
    }

    /// Get the search base path by combining target_path and base_path
    fn get_search_base(&self) -> Result<PathBuf, String> {
        let target = self
            .target_path
            .as_ref()
            .ok_or_else(|| "target_path is required".to_string())?;

        if let Some(base) = &self.base_path {
            if base.is_absolute() {
                Err(format!("base_path is absolute: {}", base.display()))
            } else {
                Ok(target.join(base))
            }
        } else {
            Ok(target.clone())
        }
    }

    /// Glob overrides for this configuration: its include globs, or its
    /// languages' files when it has none, minus its exclude globs.
    fn build_globs(&self, base_path: &Path) -> Result<Option<Override>, String> {
        let include = match &self.include_globs {
            Some(globs) => globs.clone(),
            None => {
                let mut globs = Vec::new();
                for language in self.languages.iter().flatten() {
                    globs.extend(language_globs(language)?);
                }
                globs
            }
        };
        glob_overrides(
            base_path,
            &include,
            self.exclude_globs.as_deref().unwrap_or_default(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::CodemodExecutionConfig;
    use std::collections::HashSet;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    fn temp_dir() -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("butterflow-exec-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn select_files_skips_git_files_but_not_other_hidden_files() {
        let root = temp_dir();
        for path in [
            ".git/HEAD",
            ".git/config",
            "sub/.git",
            ".github/CODEOWNERS",
            "a.ts",
        ] {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "x").unwrap();
        }
        let files: Vec<String> = super::select_files(&root, &["**/*".to_string()], &[])
            .unwrap()
            .into_iter()
            .map(|file| {
                file.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        assert_eq!(files, vec![".github/CODEOWNERS", "a.ts"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn collect_files_uses_explicit_include_files_without_walking_repo() {
        let root = temp_dir();
        let nested = root.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let first = root.join("a.ts");
        let second = nested.join("b.ts");
        let ignored = nested.join("c.ts");
        fs::write(&first, "a").unwrap();
        fs::write(&second, "b").unwrap();
        fs::write(&ignored, "c").unwrap();

        let config = CodemodExecutionConfig {
            pre_run_callback: None,
            progress_callback: Arc::new(None),
            target_path: Some(root.clone()),
            base_path: None,
            include_globs: None,
            explicit_files: Some(vec![first.clone(), second.clone()]),
            exclude_globs: None,
            dry_run: false,
            languages: None,
            threads: Some(1),
            capabilities: Some(HashSet::new()),
        };

        let mut files = config.collect_files();
        files.sort();
        assert_eq!(files, vec![first, second]);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn execute_with_explicit_include_files_processes_only_targeted_files() {
        let root = temp_dir();
        let nested = root.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let first = root.join("a.ts");
        let second = nested.join("b.ts");
        let ignored = nested.join("c.ts");
        fs::write(&first, "a").unwrap();
        fs::write(&second, "b").unwrap();
        fs::write(&ignored, "c").unwrap();

        let config = CodemodExecutionConfig {
            pre_run_callback: None,
            progress_callback: Arc::new(None),
            target_path: Some(root.clone()),
            base_path: None,
            include_globs: None,
            explicit_files: Some(vec![first.clone(), second.clone()]),
            exclude_globs: None,
            dry_run: false,
            languages: None,
            threads: Some(1),
            capabilities: Some(HashSet::new()),
        };

        let seen = Arc::new(Mutex::new(Vec::new()));
        let seen_for_callback = Arc::clone(&seen);
        config
            .execute(|path, _| {
                seen_for_callback.lock().unwrap().push(path.to_path_buf());
            })
            .unwrap();

        let mut seen_paths = seen.lock().unwrap().clone();
        seen_paths.sort();
        assert_eq!(seen_paths, vec![first, second]);

        fs::remove_dir_all(root).unwrap();
    }
}
