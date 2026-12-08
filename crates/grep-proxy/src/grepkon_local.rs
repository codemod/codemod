//! Development backend: a private Grepkon running on this machine, reached through the
//! `grepkon_local` tool of the codemod-app repository, which signs each request.
//!
//! It stands in for the Codemod API until that has routes the CLI can call.

use std::cell::OnceCell;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};

use crate::backend::{Backend, Entry, ListPage, MatchedFile, Named, Query, Repository, SearchPage};

pub const STATE_DIR_ENV: &str = "CODEMOD_GREP_LOCAL_DIR";
pub const TOOL_ENV: &str = "CODEMOD_GREP_LOCAL_BIN";

const OWNER: &str = "local";
/// Grepkon's limits for one search request.
const FILES_PER_PAGE: usize = 20;
const SEARCH_BUDGET_MS: u64 = 10_000;
const LIST_PAGE: usize = 1_000;

pub struct GrepkonLocal {
    tool: PathBuf,
    state: PathBuf,
    snapshots: OnceCell<Vec<Repository>>,
}

struct Reply {
    status: u16,
    body: Value,
}

impl GrepkonLocal {
    /// `None` unless `CODEMOD_GREP_LOCAL_DIR` names a `.grepkon-local` state directory.
    pub fn from_env() -> Option<Self> {
        let state = std::env::var_os(STATE_DIR_ENV).filter(|value| !value.is_empty())?;
        let tool = std::env::var_os(TOOL_ENV)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "grepkon_local".into());
        Some(Self {
            tool: tool.into(),
            state: state.into(),
            snapshots: OnceCell::new(),
        })
    }

    fn call(&self, action: &str, endpoint: &str, body: &Value) -> Result<Reply> {
        let mut child = Command::new(&self.tool)
            .args(["call", action, endpoint, "-"])
            .env("GREPKON_LOCAL_DIR", &self.state)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("cannot run {}", self.tool.display()))?;
        child
            .stdin
            .take()
            .context("grepkon_local has no stdin")?
            .write_all(body.to_string().as_bytes())?;
        let output = child.wait_with_output()?;
        // `grepkon_local call` prints "HTTP <status> ..." on stderr and the body on stdout.
        let stderr = String::from_utf8_lossy(&output.stderr);
        let status = stderr
            .lines()
            .find_map(|line| line.strip_prefix("HTTP ")?.split(' ').next()?.parse().ok())
            .ok_or_else(|| anyhow!("grepkon_local {endpoint} failed: {}", stderr.trim()))?;
        let body = match serde_json::from_slice(&output.stdout) {
            Ok(body) => body,
            Err(_) if status >= 400 => Value::Null,
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("grepkon_local {endpoint} sent broken JSON"))
            }
        };
        Ok(Reply { status, body })
    }

    fn ok(&self, action: &str, endpoint: &str, body: &Value) -> Result<Value> {
        let reply = self.call(action, endpoint, body)?;
        if reply.status != 200 {
            bail!(
                "Grepkon {endpoint} returned HTTP {}: {}",
                reply.status,
                reply.body
            );
        }
        Ok(reply.body)
    }

    fn list_page(
        &self,
        repository: &Repository,
        directory: &str,
        recursive: bool,
        query: Option<&str>,
        after: Option<&str>,
    ) -> Result<Value> {
        self.ok(
            "source",
            "ls",
            &json!({
                "snapshot": repository.handle,
                "path": directory,
                "recursive": recursive,
                "query": query,
                "after": after,
                "limit": LIST_PAGE,
            }),
        )
    }

    /// Every repository at its current snapshot, asked for once.
    fn snapshots(&self) -> Result<&[Repository]> {
        if self.snapshots.get().is_none() {
            let _ = self.snapshots.set(self.load_snapshots()?);
        }
        Ok(self.snapshots.get().map_or(&[], Vec::as_slice))
    }

    fn load_snapshots(&self) -> Result<Vec<Repository>> {
        let path = self.state.join("local.json");
        let local: Value = serde_json::from_slice(
            &std::fs::read(&path).with_context(|| format!("cannot read {}", path.display()))?,
        )?;
        let names: Vec<(&String, &str)> = local["repositories"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(name, repository)| Some((name, repository["id"].as_str()?)))
            .collect();
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let selections: Vec<Value> = names
            .iter()
            .map(|(_, id)| json!({ "repositoryId": id }))
            .collect();
        let reply = self.ok(
            "status",
            "snapshots",
            &json!({
                "domainId": local["domainId"],
                "repositories": selections,
                "includeLanguages": false,
            }),
        )?;
        let snapshots = reply["snapshots"].as_array().cloned().unwrap_or_default();
        Ok(names
            .into_iter()
            .filter_map(|(name, id)| {
                let descriptor = &snapshots
                    .iter()
                    .find(|snapshot| snapshot["repositoryId"] == id)?["descriptor"];
                Some(Repository {
                    slug: format!("{OWNER}/{name}"),
                    commit: descriptor["commitSha"].as_str()?.to_owned(),
                    handle: descriptor.clone(),
                })
            })
            .collect())
    }

    fn read_one(&self, repository: &Repository, path: &str) -> Result<Option<Vec<u8>>> {
        let reply = self.call(
            "source",
            "source",
            &json!({
                "snapshot": repository.handle,
                "path": path,
                "ranges": [{ "startLine": 1, "endLine": u32::MAX }],
            }),
        )?;
        match reply.status {
            200 => {}
            404 => return Ok(None),
            status => bail!("Grepkon source returned HTTP {status}: {}", reply.body),
        }
        let mut bytes = reply.body["ranges"][0]["content"]
            .as_str()
            .context("Grepkon source returned no content")?
            .as_bytes()
            .to_vec();
        // The source endpoint drops the file's final newline; the listing's size tells whether
        // there was one.
        let (directory, name) = path.rsplit_once('/').unwrap_or(("", path));
        let listing = self.list_page(repository, directory, false, Some(name), None)?;
        let size = listing["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|entry| entry["path"] == path)
            .and_then(|entry| entry["size"].as_u64());
        if size == Some(bytes.len() as u64 + 1) {
            bytes.push(b'\n');
        }
        Ok(Some(bytes))
    }
}

impl Backend for GrepkonLocal {
    fn host(&self) -> &str {
        "grepkon.local"
    }

    fn repository(&self, slug: &str) -> Result<Option<Repository>> {
        Ok(self.snapshots()?.iter().find(|r| r.slug == slug).cloned())
    }

    fn repositories(&self, owner: Option<&str>) -> Result<Named> {
        let slugs = self
            .snapshots()?
            .iter()
            .map(|repository| repository.slug.clone())
            .filter(|slug| owner.map_or(true, |owner| slug.split('/').next() == Some(owner)))
            .collect();
        Ok(Named { slugs, more: false })
    }

    fn scope_limit(&self) -> usize {
        // Grepkon takes at most 1000 snapshots in one search.
        500
    }

    fn search(
        &self,
        scope: Option<&[String]>,
        query: &Query,
        directory: &str,
        after: Option<&Value>,
    ) -> Result<Option<SearchPage>> {
        let repositories: Vec<&Repository> = self
            .snapshots()?
            .iter()
            .filter(|r| scope.map_or(true, |scope| scope.contains(&r.slug)))
            .collect();
        let snapshots: Vec<&Value> = repositories.iter().map(|r| &r.handle).collect();
        let path = (!directory.is_empty()).then(|| format!("^{}/", regex::escape(directory)));
        let mut body = json!({
            "snapshots": snapshots,
            "pathExpression": path,
            "after": after,
            "fileLimit": FILES_PER_PAGE,
            "budgetMs": SEARCH_BUDGET_MS,
        });
        match query {
            Query::Regex(regex) => body["regex"] = json!(regex),
            Query::Rule { rule, languages } => {
                body["rule"] = rule.clone();
                body["languages"] = json!(languages);
            }
        }
        let reply = self.call("search", "search", &body)?;
        match reply.status {
            200 => {}
            // Grepkon refuses queries it cannot compile, such as an unknown language.
            422 => return Ok(None),
            status => bail!("Grepkon search returned HTTP {status}: {}", reply.body),
        }
        let files = reply.body["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|file| {
                let id = &file["snapshot"]["repositoryId"];
                Some(MatchedFile {
                    repository: (*repositories
                        .iter()
                        .find(|r| &r.handle["repositoryId"] == id)?)
                    .clone(),
                    path: file["path"].as_str()?.to_owned(),
                    source: Some(file["source"].as_str()?.to_owned()),
                })
            })
            .collect();
        let after = Some(reply.body["after"].clone()).filter(|after| !after.is_null());
        Ok(Some(SearchPage { files, after }))
    }

    fn list(
        &self,
        repository: &Repository,
        directory: &str,
        recursive: bool,
        after: Option<&str>,
    ) -> Result<ListPage> {
        let reply = self.list_page(repository, directory, recursive, None, after)?;
        let entries = reply["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                Some(Entry {
                    path: entry["path"].as_str()?.to_owned(),
                    directory: entry["type"] == "directory",
                })
            })
            .collect();
        let more = reply["page"]["hasMore"].as_bool().unwrap_or(false);
        let after = reply["after"].as_str().filter(|_| more).map(String::from);
        Ok(ListPage { entries, after })
    }

    fn read(&self, repository: &Repository, paths: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        let mut files = Vec::new();
        for path in paths {
            if let Some(bytes) = self.read_one(repository, path)? {
                files.push((path.clone(), bytes));
            }
        }
        Ok(files)
    }
}
