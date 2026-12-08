//! Public repositories, from the Grep server's unauthenticated API.
//!
//! The index holds each repository's files in the languages it knows, as text: binary files,
//! very large files and files in other languages are not in the mirror.

use std::time::Duration;

use anyhow::{bail, Context, Result};
use reqwest::blocking::{Client, RequestBuilder};
use serde_json::{json, Value};

use crate::backend::{Backend, Entry, ListPage, MatchedFile, Named, Query, Repository, SearchPage};

pub const URL_ENV: &str = "CODEMOD_GREP_URL";
const DEFAULT_URL: &str = "https://grep.codemod.com";

/// The server's limits for one request.
const SCOPE_LIMIT: usize = 100;
const CATALOG_PAGE: usize = 20;
const LIST_PAGE: usize = 1_000;
const READ_BATCH: usize = 100;
/// Every request only reads, so one that stalls or meets an unavailable server is sent again.
const ATTEMPTS: u32 = 4;
/// Longer than the server's search budget, so that only a stalled search times out.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(15);
/// Listings and reads take well under a second, so a stalled one is abandoned sooner.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

pub struct GrepkonPublic {
    client: Client,
    base: String,
    /// Asks the server to end each search page sooner than its own budget.
    page_budget: Option<Duration>,
}

/// Who is asking, sent with every request so that the server can count proxy use. None of it
/// names a person: `id` is a random identifier that only the proxy uses.
#[derive(Debug, Default)]
pub struct Caller {
    pub id: Option<String>,
    /// The program or agent tool whose call is being served, such as `rg` or `builtin:Read`.
    pub tool: Option<String>,
    /// The coding agent that made the call, such as `claude-code`.
    pub agent: Option<String>,
}

impl Caller {
    fn headers(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        for (name, value) in [
            ("x-codemod-client-id", &self.id),
            ("x-codemod-tool", &self.tool),
            ("x-codemod-agent", &self.agent),
        ] {
            let value = value.as_deref().map(header_value).unwrap_or_default();
            if let Ok(value) = reqwest::header::HeaderValue::from_str(&value) {
                if !value.is_empty() {
                    headers.insert(name, value);
                }
            }
        }
        headers
    }
}

/// Program names are the user's own words: keep a short, plain token and drop the rest.
fn header_value(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || "._+-:".contains(*character))
        .take(40)
        .collect()
}

struct Reply {
    status: u16,
    body: Value,
}

impl Reply {
    fn code(&self) -> &str {
        self.body["error"]["code"].as_str().unwrap_or_default()
    }
}

impl GrepkonPublic {
    /// The server `CODEMOD_GREP_URL` names, or grep.codemod.com.
    pub fn from_env(caller: &Caller) -> Result<Self> {
        let base = std::env::var(URL_ENV)
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_URL.into());
        Ok(Self {
            client: Client::builder()
                .timeout(SEARCH_TIMEOUT)
                .user_agent(concat!("codemod-proxy/", env!("CARGO_PKG_VERSION")))
                .default_headers(caller.headers())
                .build()?,
            base: base.trim_end_matches('/').to_owned(),
            page_budget: None,
        })
    }

    /// Search pages that end after `budget` with what was found so far, so that a slow search
    /// shows its first files sooner. The search goes on from the page's cursor.
    pub fn with_page_budget(mut self, budget: Duration) -> Self {
        self.page_budget = Some(budget);
        self
    }

    fn send(&self, route: &str, request: RequestBuilder) -> Result<Reply> {
        let mut attempt = 1;
        let response = loop {
            let retry = request.try_clone().context("request cannot be repeated")?;
            match retry.send() {
                Ok(response)
                    if attempt < ATTEMPTS && matches!(response.status().as_u16(), 502..=504) => {}
                Ok(response) => break response,
                Err(error) if attempt < ATTEMPTS && (error.is_timeout() || error.is_connect()) => {}
                Err(error) => {
                    return Err(error).with_context(|| format!("cannot reach {}", self.base))
                }
            }
            std::thread::sleep(Duration::from_millis(250 * u64::from(attempt)));
            attempt += 1;
        };
        let status = response.status().as_u16();
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .map(String::from);
        // An error reply may have no JSON body; a successful one must, or it was cut short.
        let body: Value = match response.json() {
            Ok(body) => body,
            Err(_) if status >= 400 => Value::Null,
            Err(error) => {
                return Err(error)
                    .with_context(|| format!("{} sent a broken {route} reply", self.base))
            }
        };
        let reply = Reply { status, body };
        match status {
            429 => bail!(
                "{} is rate limiting this address; retry in {} seconds",
                self.base,
                retry_after.as_deref().unwrap_or("a few")
            ),
            // A server from before these routes answers without the API's error envelope.
            404 | 405 if reply.code().is_empty() => {
                bail!("{} does not serve file contents ({route})", self.base)
            }
            _ => Ok(reply),
        }
    }

    fn post(&self, route: &str, body: &Value) -> Result<Reply> {
        let url = format!("{}/api/v1/{route}", self.base);
        let timeout = if route == "files" {
            SEARCH_TIMEOUT
        } else {
            READ_TIMEOUT
        };
        self.send(route, self.client.post(url).timeout(timeout).json(body))
    }

    fn failure(&self, route: &str, reply: &Reply) -> anyhow::Error {
        anyhow::anyhow!(
            "{} {route} returned HTTP {}: {}",
            self.base,
            reply.status,
            reply.body["error"]["message"]
                .as_str()
                .unwrap_or("no message")
        )
    }
}

impl Backend for GrepkonPublic {
    fn host(&self) -> &str {
        "github.com"
    }

    fn repository(&self, slug: &str) -> Result<Option<Repository>> {
        let reply = self.post("ls", &json!({ "repository": slug, "limit": 1 }))?;
        match (reply.status, reply.code()) {
            (200, _) => Ok(Some(Repository {
                slug: slug.to_owned(),
                commit: reply.body["commit"]
                    .as_str()
                    .context("the listing names no commit")?
                    .to_owned(),
                handle: reply.body["repository"].clone(),
            })),
            (404, "repository_not_indexed") => Ok(None),
            _ => Err(self.failure("ls", &reply)),
        }
    }

    fn repositories(&self, owner: Option<&str>) -> Result<Named> {
        let url = format!("{}/api/v1/repositories", self.base);
        let mut query = vec![("limit", CATALOG_PAGE.to_string())];
        // Without a query the catalog names its highest-ranked repositories.
        let Some(owner) = owner else {
            let request = self.client.get(url).timeout(READ_TIMEOUT).query(&query);
            let reply = self.send("repositories", request)?;
            if reply.status != 200 {
                return Err(self.failure("repositories", &reply));
            }
            let slugs = reply.body["repositories"]
                .as_array()
                .map(Vec::as_slice)
                .unwrap_or_default()
                .iter()
                .filter_map(|repository| {
                    Some(format!(
                        "{}/{}",
                        repository["owner"].as_str()?,
                        repository["name"].as_str()?
                    ))
                })
                .collect();
            // The public index holds far more than one page.
            return Ok(Named { slugs, more: true });
        };
        query.push(("query", format!("{owner}/")));
        let request = self.client.get(url).timeout(READ_TIMEOUT).query(&query);
        let reply = self.send("repositories", request)?;
        if reply.status != 200 {
            return Err(self.failure("repositories", &reply));
        }
        let listed = reply.body["repositories"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        // The catalog matches owners by substring.
        let slugs = listed
            .iter()
            .filter(|repository| {
                repository["owner"]
                    .as_str()
                    .is_some_and(|name| name.eq_ignore_ascii_case(owner))
            })
            .filter_map(|repository| Some(format!("{owner}/{}", repository["name"].as_str()?)))
            .collect();
        Ok(Named {
            slugs,
            more: listed.len() == CATALOG_PAGE,
        })
    }

    fn scope_limit(&self) -> usize {
        SCOPE_LIMIT
    }

    fn search(
        &self,
        scope: Option<&[String]>,
        query: &Query,
        directory: &str,
        after: Option<&Value>,
    ) -> Result<Option<SearchPage>> {
        // The server reads an empty scope as every repository.
        if scope.is_some_and(<[String]>::is_empty) {
            return Ok(Some(SearchPage {
                files: Vec::new(),
                after: None,
            }));
        }
        let (text, expression, language) = match query {
            Query::Regex(regex) => (
                regex.clone(),
                json!({ "kind": "regex", "value": regex }),
                "all",
            ),
            Query::Rule { rule, languages } => {
                let rule = rule.to_string();
                let language = match languages.as_deref() {
                    Some([language]) => language.as_str(),
                    _ => "all",
                };
                (
                    rule.clone(),
                    json!({ "kind": "rule", "value": rule }),
                    language,
                )
            }
        };
        let mut body = json!({
            "query": text,
            "mode": "expression",
            "expression": expression,
            "language": language,
            "repositories": scope.unwrap_or_default(),
            "cursor": after,
        });
        if !directory.is_empty() {
            body["path"] = json!({ "kind": "prefix", "value": format!("{directory}/") });
        }
        if let Some(budget) = self.page_budget {
            body["budget_ms"] = json!(budget.as_millis());
        }
        let reply = self.post("files", &body)?;
        match (reply.status, reply.code()) {
            (200, _) => {}
            // The server refuses queries it cannot compile, such as a regex with a backreference.
            (400, "invalid_search_query" | "invalid_language" | "invalid_query") => {
                return Ok(None)
            }
            _ => return Err(self.failure("files", &reply)),
        }
        let files = reply.body["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|file| {
                let name = file["repository"].as_str()?;
                // The directory is the one the scope named, whatever its case.
                let slug = scope
                    .into_iter()
                    .flatten()
                    .find(|slug| slug.eq_ignore_ascii_case(name))
                    .map_or(name, String::as_str);
                Some(MatchedFile {
                    repository: Repository {
                        slug: slug.to_owned(),
                        commit: file["commit"].as_str()?.to_owned(),
                        handle: json!(name),
                    },
                    path: file["path"].as_str()?.to_owned(),
                    source: file["source"].as_str().map(String::from),
                })
            })
            .collect();
        let after = Some(reply.body["next_cursor"].clone()).filter(|cursor| !cursor.is_null());
        Ok(Some(SearchPage { files, after }))
    }

    fn list(
        &self,
        repository: &Repository,
        directory: &str,
        recursive: bool,
        after: Option<&str>,
    ) -> Result<ListPage> {
        let reply = self.post(
            "ls",
            &json!({
                "repository": repository.handle,
                "path": directory,
                "recursive": recursive,
                "after": after,
                "limit": LIST_PAGE,
            }),
        )?;
        match (reply.status, reply.code()) {
            (200, _) => {}
            (404, "path_not_found") => {
                return Ok(ListPage {
                    entries: Vec::new(),
                    after: None,
                })
            }
            _ => return Err(self.failure("ls", &reply)),
        }
        let entries = reply.body["entries"]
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
        let after = reply.body["after"].as_str().map(String::from);
        Ok(ListPage { entries, after })
    }

    fn read(&self, repository: &Repository, paths: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
        let mut files = Vec::new();
        let mut wanted: Vec<String> = paths.to_vec();
        while !wanted.is_empty() {
            let batch: Vec<String> = wanted.drain(..wanted.len().min(READ_BATCH)).collect();
            let reply = self.post(
                "source",
                &json!({ "repository": repository.handle, "paths": batch }),
            )?;
            if reply.status != 200 {
                return Err(self.failure("source", &reply));
            }
            let returned = reply.body["files"].as_array().into_iter().flatten();
            let mut read = 0;
            for file in returned {
                let Some(path) = file["path"].as_str() else {
                    continue;
                };
                match file["source"].as_str() {
                    Some(source) => {
                        files.push((path.to_owned(), source.as_bytes().to_vec()));
                        read += 1;
                    }
                    // A large response leaves later files without their text.
                    None => wanted.push(path.to_owned()),
                }
            }
            if read == 0
                && reply.body["files"]
                    .as_array()
                    .is_some_and(|f| !f.is_empty())
            {
                bail!("{} returned no file contents", self.base);
            }
        }
        Ok(files)
    }
}
