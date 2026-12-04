//! `languageServer(language).format(paths)` of `codemod/semantic`: format
//! the given files with the formatter the repository set up at the target's
//! root, never one it would have to download.
//!
//! The language picks the toolchain, not the files: JavaScript and
//! TypeScript use the JavaScript formatters (oxfmt, prettier, biome), and
//! each formatter gets the files of `paths` it formats.

use std::path::{Path, PathBuf};

use butterflow_runners::direct_runner::DirectRunner;
use regex::Regex;
use serde::Deserialize;
use serde_json::{json, Value};

use super::shell::{failure, step_log};
use super::{block_on, child_env, not_approved, TaskContext, TaskError, TaskOutcome, TaskResult};
use crate::interaction::{Approval, Decision};

#[derive(Deserialize)]
pub(crate) struct Request {
    language: String,
    paths: Vec<String>,
}

/// A formatter of the JavaScript toolchain, as it is set up and run.
#[derive(Debug)]
struct Formatter {
    name: &'static str,
    /// Its npm package, declared in the root package.json.
    package: &'static str,
    /// Its config files at the root.
    configs: &'static [&'static str],
    /// A key of the root package.json that configures it too.
    package_json_key: Option<&'static str>,
    /// Its bin in `node_modules/.bin`.
    bin: &'static str,
    /// Arguments before the paths.
    args: &'static [&'static str],
    /// The files it formats, by name.
    files: &'static str,
}

const JS_AND_WEB: &str = r"\.(m|c)?(j|t)sx?$|\.(jsonc?|css|scss|less|md|mdx|ya?ml|html|vue)$";

const FORMATTERS: [Formatter; 3] = [
    Formatter {
        name: "oxfmt",
        package: "oxfmt",
        configs: &[".oxfmtrc.json", ".oxfmtrc.jsonc"],
        package_json_key: None,
        bin: "oxfmt",
        args: &[],
        files: JS_AND_WEB,
    },
    Formatter {
        name: "prettier",
        package: "prettier",
        configs: &[
            ".prettierrc",
            ".prettierrc.json",
            ".prettierrc.yaml",
            ".prettierrc.yml",
            ".prettierrc.js",
            ".prettierrc.cjs",
            ".prettierrc.mjs",
            "prettier.config.js",
            "prettier.config.cjs",
            "prettier.config.mjs",
        ],
        package_json_key: Some("prettier"),
        bin: "prettier",
        args: &["--write", "--ignore-unknown"],
        files: JS_AND_WEB,
    },
    Formatter {
        name: "biome",
        package: "@biomejs/biome",
        configs: &["biome.json", "biome.jsonc"],
        package_json_key: None,
        bin: "biome",
        args: &["format", "--write", "--no-errors-on-unmatched"],
        files: r"\.(m|c)?(j|t)sx?$|\.(jsonc?|css)$",
    },
];

/// Never formatted: the package managers write them.
const LOCKFILES: [&str; 6] = [
    "pnpm-lock.yaml",
    "package-lock.json",
    "npm-shrinkwrap.json",
    "yarn.lock",
    "bun.lock",
    "bun.lockb",
];

/// Paths given to one run of a formatter, at most.
const CHUNK: usize = 200;

/// The language names that use the JavaScript toolchain.
fn javascript(language: &str) -> bool {
    matches!(
        language,
        "typescript" | "tsx" | "javascript" | "jsx" | "ts" | "js"
    )
}

pub(crate) fn run(task: &TaskContext<'_>, request: Request) -> TaskResult {
    let run = task.run;
    if !javascript(&request.language) {
        return Err(TaskError::Failed(format!(
            "languageServer(\"{}\").format() isn't supported yet: JavaScript and TypeScript only (ruff for Python and rustfmt for Rust are planned)",
            request.language
        )));
    }
    if run.dry_run {
        task.log("skipped: files are not formatted in a dry run");
        return Ok(TaskOutcome::new(json!({ "skipped": true })));
    }
    let root = if run.target.is_file() {
        run.target.parent().unwrap_or(&run.target)
    } else {
        &run.target
    };
    let formatter = match detect(root) {
        Ok(formatter) => formatter,
        Err(reason) => {
            task.log(format!("nothing formatted: {reason}"));
            return Ok(TaskOutcome::new(
                json!({ "formatter": Value::Null, "files": [], "reason": reason }),
            ));
        }
    };
    let (files, left_out) = files_for(root, formatter, &request.paths);
    for (path, why) in &left_out {
        task.log(format!("left out {path}: {why}"));
    }
    if files.is_empty() {
        return Ok(TaskOutcome::new(
            json!({ "formatter": formatter.name, "files": [] }),
        ));
    }

    let shown = shown_command(formatter, &files);
    match task.approve(&Approval::ShellCommand {
        command: shown.clone(),
    }) {
        Decision::Approved => {}
        Decision::Denied => {
            return Err(TaskError::Failed(not_approved(
                task,
                "the shell command of the formatter",
            )))
        }
        Decision::Deferred => {
            return Err(TaskError::AwaitingApproval(format!(
                "approve running: {shown}"
            )))
        }
    }

    let program = bin_path(root, formatter.bin);
    let env = child_env(task);
    for chunk in files.chunks(CHUNK) {
        let args: Vec<String> = formatter
            .args
            .iter()
            .map(|arg| arg.to_string())
            .chain(chunk.iter().cloned())
            .collect();
        let runner = DirectRunner::with_quiet(true)
            .with_cancel(std::sync::Arc::clone(&task.cancel))
            .with_cwd(root.to_path_buf());
        let output = block_on(runner.run_program(&program, &args, &env, Some(step_log(task))))
            .map_err(|e| match e {
                butterflow_models::Error::Canceled => TaskError::Canceled,
                other => TaskError::Failed(format!("{}: {other}", formatter.name)),
            })?;
        if output.exit_code != 0 {
            return Err(TaskError::Failed(format!(
                "{} {}",
                formatter.name,
                failure(task, &output)
            )));
        }
    }
    Ok(TaskOutcome::new(
        json!({ "formatter": formatter.name, "files": files }),
    ))
}

/// The formatter set up at `root`, or why none is used.
fn detect(root: &Path) -> Result<&'static Formatter, String> {
    let manifest: Option<Value> = std::fs::read_to_string(root.join("package.json"))
        .ok()
        .and_then(|text| serde_json::from_str(text.trim_start_matches('\u{feff}')).ok());
    let declared = |package: &str| {
        manifest.as_ref().is_some_and(|json| {
            [
                "dependencies",
                "devDependencies",
                "peerDependencies",
                "optionalDependencies",
            ]
            .iter()
            .any(|section| json.get(section).and_then(|s| s.get(package)).is_some())
        })
    };
    let configured = |formatter: &Formatter| {
        formatter
            .configs
            .iter()
            .any(|config| root.join(config).is_file())
            || formatter.package_json_key.is_some_and(|key| {
                manifest
                    .as_ref()
                    .is_some_and(|json| json.get(key).is_some())
            })
    };
    let set_up: Vec<&'static Formatter> = FORMATTERS
        .iter()
        .filter(|formatter| declared(formatter.package) && configured(formatter))
        .collect();
    match set_up.as_slice() {
        [one] if installed(root, one.bin) => Ok(one),
        [one] => Err(format!(
            "node_modules/.bin/{} isn't installed: install dependencies first (dependencies().install())",
            one.bin
        )),
        [] => {
            let prettier = &FORMATTERS[1];
            if installed(root, prettier.bin) {
                Ok(prettier)
            } else {
                Err("no formatter found (oxfmt, prettier or biome declared at the root with its config and installed), and prettier isn't installed to format with its defaults".to_string())
            }
        }
        several => {
            let names: Vec<&str> = several.iter().map(|f| f.name).collect();
            Err(format!(
                "more than one formatter is set up ({}): the repository's formatter isn't clear, so nothing was formatted; keep the config of the one it uses",
                names.join(", ")
            ))
        }
    }
}

/// `node_modules/.bin/<bin>` at `root`, as the platform names it.
fn bin_path(root: &Path, bin: &str) -> PathBuf {
    let dir = root.join("node_modules").join(".bin");
    if cfg!(windows) {
        dir.join(format!("{bin}.cmd"))
    } else {
        dir.join(bin)
    }
}

/// Whether the bin is there; a link (pnpm links bins) counts by what it points to.
fn installed(root: &Path, bin: &str) -> bool {
    std::fs::metadata(bin_path(root, bin)).is_ok_and(|meta| meta.is_file())
}

/// The paths the formatter gets, in order, without repeats: relative to
/// `root`, files inside it that it formats. And those left out, with why,
/// except those it doesn't format.
fn files_for(
    root: &Path,
    formatter: &Formatter,
    paths: &[String],
) -> (Vec<String>, Vec<(String, &'static str)>) {
    let pattern = Regex::new(formatter.files).expect("formatter file pattern");
    let canonical_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut files: Vec<String> = Vec::new();
    let mut left_out = Vec::new();
    for path in paths {
        let Some(relative) = crate::tasks::changes::normalize(path) else {
            left_out.push((path.clone(), "not a path inside the target"));
            continue;
        };
        if relative.starts_with('-') {
            left_out.push((path.clone(), "starts with '-'"));
            continue;
        }
        let name = relative.rsplit('/').next().unwrap_or(&relative);
        if LOCKFILES.contains(&name) || !pattern.is_match(name) || files.contains(&relative) {
            continue;
        }
        let full = crate::tasks::changes::under(root, &relative);
        match full.canonicalize() {
            Ok(resolved) if !resolved.starts_with(&canonical_root) => {
                left_out.push((path.clone(), "outside the target"));
            }
            Ok(resolved) if resolved.is_file() => files.push(relative),
            _ => left_out.push((path.clone(), "not a file")),
        }
    }
    (files, left_out)
}

/// The command as the approval shows it: the paths quoted for a POSIX
/// shell, and a long list shortened.
fn shown_command(formatter: &Formatter, files: &[String]) -> String {
    const SHOWN: usize = 10;
    let mut words: Vec<String> = vec![format!("node_modules/.bin/{}", formatter.bin)];
    words.extend(formatter.args.iter().map(|arg| arg.to_string()));
    words.extend(files.iter().take(SHOWN).map(|file| quote(file)));
    if files.len() > SHOWN {
        words.push(format!("… ({} more files)", files.len() - SHOWN));
    }
    words.join(" ")
}

/// One word for a POSIX shell, as the orchestrator's `shellQuote` writes it.
fn quote(text: &str) -> String {
    if !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c))
    {
        text.to_string()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, path: &str, text: &str) {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }

    fn bin(root: &Path, name: &str) {
        let path = bin_path(root, name);
        write(
            root,
            &path.strip_prefix(root).unwrap().to_string_lossy(),
            "",
        );
    }

    #[test]
    fn the_formatter_is_declared_configured_and_installed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert!(detect(root).unwrap_err().starts_with("no formatter found"));

        write(
            root,
            "package.json",
            r#"{ "devDependencies": { "oxfmt": "^0.9.0" } }"#,
        );
        write(root, ".oxfmtrc.json", "{}");
        assert_eq!(
            detect(root).unwrap_err(),
            "node_modules/.bin/oxfmt isn't installed: install dependencies first (dependencies().install())"
        );
        bin(root, "oxfmt");
        assert_eq!(detect(root).unwrap().name, "oxfmt");

        // Declared without a config: not set up.
        write(
            root,
            "package.json",
            r#"{ "devDependencies": { "oxfmt": "^0.9.0", "@biomejs/biome": "^2.0.0" } }"#,
        );
        assert_eq!(detect(root).unwrap().name, "oxfmt");
        write(root, "biome.json", "{}");
        let reason = detect(root).unwrap_err();
        assert!(
            reason.starts_with("more than one formatter is set up (oxfmt, biome)"),
            "{reason}"
        );
    }

    #[test]
    fn prettier_counts_its_package_json_key_and_is_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "package.json", r#"{ "devDependencies": {} }"#);
        bin(root, "prettier");
        // Nothing set up, prettier installed: its defaults.
        assert_eq!(detect(root).unwrap().name, "prettier");
        write(
            root,
            "package.json",
            r#"{ "prettier": { "semi": false }, "devDependencies": { "prettier": "^3.0.0" } }"#,
        );
        assert_eq!(detect(root).unwrap().name, "prettier");
    }

    #[test]
    fn only_existing_files_it_formats_inside_the_target_are_given() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for file in [
            "src/a.tsx",
            "src/b.mts",
            "README.md",
            "pnpm-lock.yaml",
            "src/c.css",
        ] {
            write(root, file, "x");
        }
        let biome = &FORMATTERS[2];
        let oxfmt = &FORMATTERS[0];
        let paths: Vec<String> = [
            "src/a.tsx",
            "./src/a.tsx",
            "src/missing.ts",
            "README.md",
            "pnpm-lock.yaml",
            "../outside.ts",
            "-rf.ts",
            "src/b.mts",
            "src/c.css",
        ]
        .iter()
        .map(|p| p.to_string())
        .collect();
        let (files, left_out) = files_for(root, oxfmt, &paths);
        assert_eq!(files, ["src/a.tsx", "README.md", "src/b.mts", "src/c.css"]);
        let left: Vec<&str> = left_out.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(left, ["src/missing.ts", "../outside.ts", "-rf.ts"]);
        let (files, _) = files_for(root, biome, &paths);
        assert_eq!(files, ["src/a.tsx", "src/b.mts", "src/c.css"]);
    }

    #[test]
    fn the_shown_command_quotes_and_shortens() {
        let files: Vec<String> = (0..12).map(|i| format!("src/f {i}.ts")).collect();
        let shown = shown_command(&FORMATTERS[1], &files);
        assert!(
            shown.starts_with("node_modules/.bin/prettier --write --ignore-unknown 'src/f 0.ts'"),
            "{shown}"
        );
        assert!(shown.ends_with("… (2 more files)"), "{shown}");
    }

    #[test]
    fn languages_pick_the_toolchain() {
        for language in ["typescript", "tsx", "javascript", "jsx", "ts", "js"] {
            assert!(javascript(language));
        }
        assert!(!javascript("python"));
    }
}
