//! A codemod package on GitHub, named `github:<owner>/<repo>[/<dir>][#<ref>]`
//! (like npm's `github:` specs): cloned for one run, then run like a package
//! directory.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{anyhow, bail, Context, Result};

pub(crate) const PREFIX: &str = "github:";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct GithubSource {
    pub owner: String,
    pub repo: String,
    /// The package's directory in the repository; empty for its root.
    pub dir: String,
    /// A branch or tag; the default branch when `None`.
    pub git_ref: Option<String>,
}

/// A clone of the repository, removed when dropped.
pub(crate) struct Checkout {
    dir: tempfile::TempDir,
    subdir: String,
}

impl Checkout {
    /// The package directory in the clone.
    pub fn package_dir(&self) -> PathBuf {
        if self.subdir.is_empty() {
            self.dir.path().to_path_buf()
        } else {
            self.dir.path().join(&self.subdir)
        }
    }
}

/// Whether `source` names a GitHub package.
pub(crate) fn is_github_source(source: &str) -> bool {
    source.starts_with(PREFIX)
}

impl GithubSource {
    pub fn parse(source: &str) -> Result<Self> {
        let spec = source
            .strip_prefix(PREFIX)
            .ok_or_else(|| anyhow!("not a GitHub source: {source}"))?;
        let (path, git_ref) = match spec.split_once('#') {
            Some((path, git_ref)) => (path, Some(git_ref.to_string())),
            None => (spec, None),
        };
        let usage = || {
            anyhow!(
                "`{source}`: a GitHub package is github:<owner>/<repo>[/<dir>][#<branch-or-tag>]"
            )
        };
        let mut parts = path.trim_matches('/').splitn(3, '/');
        let owner = parts.next().filter(|s| !s.is_empty()).ok_or_else(usage)?;
        let repo = parts.next().filter(|s| !s.is_empty()).ok_or_else(usage)?;
        let repo = repo.strip_suffix(".git").unwrap_or(repo);
        let dir = parts.next().unwrap_or("").trim_matches('/').to_string();
        let name_ok = |s: &str| {
            !s.starts_with(['-', '.'])
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        };
        if !name_ok(owner) || !name_ok(repo) {
            return Err(usage());
        }
        if !dir.is_empty() && dir.split('/').any(|part| part.is_empty() || part == "..") {
            return Err(usage());
        }
        if git_ref
            .as_deref()
            .is_some_and(|r| r.is_empty() || r.starts_with('-') || r.contains(char::is_whitespace))
        {
            return Err(usage());
        }
        Ok(Self {
            owner: owner.to_string(),
            repo: repo.to_string(),
            dir,
            git_ref,
        })
    }

    pub fn url(&self) -> String {
        format!("https://github.com/{}/{}.git", self.owner, self.repo)
    }

    /// Shallow-clone the repository into a temporary directory with `git`.
    pub fn checkout(&self) -> Result<Checkout> {
        let dir = tempfile::Builder::new()
            .prefix("codemod-github-")
            .tempdir()
            .context("Failed to create a directory for the GitHub checkout")?;
        let mut command = Command::new("git");
        command.args(["clone", "--quiet", "--depth", "1"]);
        if let Some(git_ref) = &self.git_ref {
            command.args(["--branch", git_ref]);
        }
        command.arg("--").arg(self.url()).arg(dir.path());
        // Never ask for credentials: a private repository fails instead of hanging.
        command.env("GIT_TERMINAL_PROMPT", "0");
        let output = command
            .output()
            .context("Failed to run git to fetch the GitHub package: is git installed?")?;
        if !output.status.success() {
            bail!(
                "Failed to clone {}{}: {}",
                self.url(),
                self.git_ref
                    .as_deref()
                    .map(|r| format!(" at {r}"))
                    .unwrap_or_default(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        let checkout = Checkout {
            dir,
            subdir: self.dir.clone(),
        };
        if !Path::new(&checkout.package_dir()).is_dir() {
            bail!("{} has no directory {}", self.url(), self.dir);
        }
        Ok(checkout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_owner_repo_dir_and_ref() {
        assert_eq!(
            GithubSource::parse("github:acme/codemods/react/19#v2").unwrap(),
            GithubSource {
                owner: "acme".into(),
                repo: "codemods".into(),
                dir: "react/19".into(),
                git_ref: Some("v2".into()),
            }
        );
        let root = GithubSource::parse("github:acme/one.git").unwrap();
        assert_eq!((root.repo.as_str(), root.dir.as_str()), ("one", ""));
        assert_eq!(root.git_ref, None);
        assert_eq!(root.url(), "https://github.com/acme/one.git");
    }

    #[test]
    fn rejects_what_is_not_a_repository_or_could_be_a_git_flag() {
        for bad in [
            "github:",
            "github:acme",
            "github:-x/repo",
            "github:acme/repo#--upload-pack=x",
            "github:acme/repo/../x",
            "github:acme/re po",
            "github:acme/repo#",
        ] {
            assert!(GithubSource::parse(bad).is_err(), "{bad}");
        }
    }
}
