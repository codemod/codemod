use std::path::{Path, PathBuf};
use std::time::Duration;

use reqwest::Url;
use serde_json::Value;

use super::{
    describe, get_with_retry, redact_url, unpack_archive, Fetched, RegistryClient, RegistryError,
    Result,
};

pub struct LegacyPackage {
    pub package_dir: PathBuf,
    _cache: tempfile::TempDir,
}

impl RegistryClient {
    /// Fetch the old JavaScript CLI's package before starting it. It can
    /// report a successful exit even when its own registry request fails.
    pub async fn download_legacy_package(
        &self,
        backend: &str,
        package: &str,
        select_recipe: impl FnOnce(Vec<String>) -> Result<Vec<String>>,
    ) -> Result<LegacyPackage> {
        let cache = tempfile::tempdir()?;
        let root = cache.path().join("package");
        let mut config = self.fetch_legacy_archive(backend, package, &root).await?;

        // The legacy CLI also fetches a recipe's named children. Resolve all
        // of them here so none can bypass retry/error handling. The old
        // registry runner did not support nested recipes.
        if config["engine"] == "recipe" {
            let names =
                serde_json::from_value(std::mem::take(&mut config["names"])).map_err(|_| {
                    RegistryError::InvalidLegacySource(format!("{package}: invalid recipe names"))
                })?;
            let names = select_recipe(names)?;
            let mut paths = Vec::with_capacity(names.len());
            for (index, child) in names.iter().enumerate() {
                let dir = cache.path().join(index.to_string());
                let config = self.fetch_legacy_archive(backend, child, &dir).await?;
                if config["engine"] == "recipe" {
                    return Err(RegistryError::InvalidLegacySource(format!(
                        "{child}: nested recipes are not supported"
                    )));
                }
                paths.push(Value::String(dir.to_string_lossy().into_owned()));
            }
            config["names"] = Value::Array(paths);
            std::fs::write(root.join(".codemodrc.json"), serde_json::to_vec(&config)?)?;
        }

        Ok(LegacyPackage {
            package_dir: root,
            _cache: cache,
        })
    }

    async fn fetch_legacy_archive(
        &self,
        backend: &str,
        package: &str,
        dir: &Path,
    ) -> Result<Value> {
        let endpoint = format!("{}/codemods/downloadLink", backend.trim_end_matches('/'));
        let mut lookup = parse_http_url(&endpoint)
            .filter(|url| url.query().is_none() && url.fragment().is_none())
            .ok_or_else(|| {
                RegistryError::InvalidLegacySource("invalid legacy backend URL".into())
            })?;
        lookup.query_pairs_mut().append_pair("name", package);
        let response = legacy_get(&self.client, &lookup, lookup.as_str(), "resolve").await?;
        let archive_url = serde_json::from_slice::<DownloadLink>(&response.body)
            .ok()
            .and_then(|data| parse_http_url(&data.link))
            .ok_or_else(|| {
                legacy_response(
                    "resolve",
                    lookup.as_str(),
                    &response,
                    "response did not contain a valid HTTP(S) download link",
                )
            })?;

        let display_url = &redact_url(archive_url.as_str());
        let archive =
            legacy_get(&self.download_client, &archive_url, display_url, "download").await?;
        std::fs::create_dir(dir)?;
        unpack_archive(flate2::read::GzDecoder::new(archive.body.as_ref()), dir).map_err(
            |err| {
                legacy_response(
                    "download",
                    display_url,
                    &archive,
                    &format!("invalid archive: {err:#}"),
                )
            },
        )?;
        let config = std::fs::read(dir.join(".codemodrc.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter(|config| config["engine"].is_string())
            .ok_or_else(|| {
                legacy_response(
                    "download",
                    display_url,
                    &archive,
                    "archive is missing a valid .codemodrc.json",
                )
            })?;
        Ok(config)
    }
}

#[derive(serde::Deserialize)]
struct DownloadLink {
    link: String,
}

fn parse_http_url(text: &str) -> Option<Url> {
    Url::parse(text).ok().filter(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.username().is_empty()
            && url.password().is_none()
    })
}

async fn legacy_get(
    client: &reqwest::Client,
    url: &Url,
    display_url: &str,
    operation: &'static str,
) -> Result<Fetched> {
    let response = get_with_retry(client, url.as_str(), |request| {
        request.timeout(Duration::from_secs(10))
    })
    .await
    .map_err(|(error, attempts)| RegistryError::RequestFailed {
        url: display_url.to_string(),
        attempts,
        cause: describe(error),
    })?;
    if !response.status.is_success() {
        return Err(legacy_response(operation, display_url, &response, ""));
    }
    Ok(response)
}

fn legacy_response(
    operation: &'static str,
    url: &str,
    response: &Fetched,
    detail: &str,
) -> RegistryError {
    let prefix = &response.body[..response.body.len().min(super::ERROR_BODY_LIMIT)];
    let body = if prefix.starts_with(&[0x1f, 0x8b]) {
        "<gzip data>".to_string()
    } else {
        let text = String::from_utf8_lossy(prefix);
        format!("{:?}", text.trim())
    };
    RegistryError::LegacyResponse {
        operation,
        url: url.to_string(),
        status: response.status.into(),
        attempts: response.attempts,
        message: if detail.is_empty() {
            format!("response body: {body}")
        } else {
            format!("{detail}; response body: {body}")
        },
    }
}
