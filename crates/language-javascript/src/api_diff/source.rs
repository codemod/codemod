//! The files of a git ref, read from git objects so the working tree is
//! never touched, or of the working tree when no ref is given.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use globset::{Glob, GlobSet, GlobSetBuilder};

/// Which files to read.
#[derive(Debug, Clone, Default)]
pub struct SourceSpec {
    /// Globs of the files to read; empty: every TypeScript file.
    pub include: Vec<String>,
    /// Globs of files to leave out.
    pub exclude: Vec<String>,
    /// Exact paths read as well, when they exist (a `package.json`).
    pub extra: Vec<String>,
}

/// A file of the ref, by its path relative to the repository root.
#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: String,
    pub text: String,
}

/// The files read, and the commit the ref named (empty for the working
/// tree).
#[derive(Debug, Clone)]
pub struct ReadFiles {
    pub commit: String,
    pub files: Vec<SourceFile>,
}

const TYPESCRIPT: &str = "**/*.{ts,tsx,mts,cts}";

fn globs(patterns: &[String]) -> Result<GlobSet, String> {
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        let glob = Glob::new(pattern).map_err(|error| format!("bad glob '{pattern}': {error}"))?;
        builder.add(glob);
    }
    builder.build().map_err(|error| error.to_string())
}

pub(super) fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|error| format!("git {}: {error}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

/// The files of `reference` (a commit, tag or branch) under `repo` that
/// `spec` selects, or of the working tree (tracked and untracked files that
/// are not ignored) when `reference` is `None`.
pub fn read_files(
    repo: &Path,
    reference: Option<&str>,
    spec: &SourceSpec,
) -> Result<ReadFiles, String> {
    let include = if spec.include.is_empty() {
        globs(&[TYPESCRIPT.to_string()])?
    } else {
        globs(&spec.include)?
    };
    let exclude = globs(&spec.exclude)?;
    let wanted = |path: &str| {
        spec.extra.iter().any(|extra| extra == path)
            || (include.is_match(path) && !exclude.is_match(path))
    };
    let prefix = String::from_utf8_lossy(&git(repo, &["rev-parse", "--show-prefix"])?)
        .trim()
        .to_string();
    let Some(reference) = reference else {
        let listed = git(
            repo,
            &[
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ],
        )?;
        let mut files = Vec::new();
        for path in listed
            .split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
        {
            let path = String::from_utf8_lossy(path).to_string();
            if !wanted(&path) {
                continue;
            }
            // Listed but deleted in the working tree: not part of it.
            if let Ok(text) = std::fs::read_to_string(repo.join(&path)) {
                files.push(SourceFile { path, text });
            }
        }
        return Ok(ReadFiles {
            commit: String::new(),
            files,
        });
    };
    let commit = String::from_utf8_lossy(&git(
        repo,
        &["rev-parse", "--verify", &format!("{reference}^{{commit}}")],
    )?)
    .trim()
    .to_string();
    let tree = git(repo, &["ls-tree", "-r", "-z", "--full-tree", &commit])?;
    let mut blobs = Vec::new();
    for line in tree
        .split(|byte| *byte == 0)
        .filter(|line| !line.is_empty())
    {
        let line = String::from_utf8_lossy(line);
        let Some((meta, path)) = line.split_once('\t') else {
            continue;
        };
        let mut meta = meta.split(' ');
        let (_, kind, object) = (meta.next(), meta.next(), meta.next());
        if kind != Some("blob") {
            continue;
        }
        // Paths relative to the repository root, as when `repo` is it.
        let Some(path) = path.strip_prefix(prefix.as_str()) else {
            continue;
        };
        if wanted(path) {
            blobs.push((path.to_string(), object.unwrap_or_default().to_string()));
        }
    }
    let files = cat_blobs(repo, &blobs)?;
    Ok(ReadFiles { commit, files })
}

/// Reads the blobs with one `git cat-file --batch`.
pub(super) fn cat_blobs(
    repo: &Path,
    blobs: &[(String, String)],
) -> Result<Vec<SourceFile>, String> {
    if blobs.is_empty() {
        return Ok(Vec::new());
    }
    let mut child = Command::new("git")
        .args(["cat-file", "--batch"])
        .current_dir(repo)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("git cat-file: {error}"))?;
    let mut stdin = child.stdin.take().ok_or("git cat-file: no stdin")?;
    let names: String = blobs
        .iter()
        .map(|(_, object)| format!("{object}\n"))
        .collect();
    let writer = std::thread::spawn(move || stdin.write_all(names.as_bytes()));
    let mut stdout = BufReader::new(child.stdout.take().ok_or("git cat-file: no stdout")?);
    let mut files = Vec::with_capacity(blobs.len());
    for (path, _) in blobs {
        let mut header = String::new();
        stdout
            .read_line(&mut header)
            .map_err(|error| format!("git cat-file: {error}"))?;
        let size: usize = header
            .split_whitespace()
            .nth(2)
            .and_then(|size| size.parse().ok())
            .ok_or_else(|| format!("git cat-file: unexpected header '{}'", header.trim()))?;
        let mut content = vec![0; size + 1];
        stdout
            .read_exact(&mut content)
            .map_err(|error| format!("git cat-file: {error}"))?;
        content.pop();
        files.push(SourceFile {
            path: path.clone(),
            text: String::from_utf8_lossy(&content).into_owned(),
        });
    }
    let _ = writer.join();
    let _ = child.wait();
    Ok(files)
}
