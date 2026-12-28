use bytes::BytesMut;
use log::{debug, info};
use reqwest;
use serde::Deserialize;
use serde_json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::Duration;
use tempfile::TempDir;
use thiserror::Error;

use crate::utils::get_cache_dir;

mod legacy;
pub use legacy::LegacyPackage;

pub type ProgressBarCallback = Arc<Box<dyn Fn(u64, u64) + Send + Sync>>;

#[derive(Error, Debug)]
pub enum RegistryError {
    #[error("Package is legacy: {package}")]
    LegacyPackage { package: String },

    #[error("Failed to {operation} legacy package from {url} (HTTP {status}, {}): {message}", attempts_word(*.attempts))]
    LegacyResponse {
        operation: &'static str,
        url: String,
        status: u16,
        attempts: u32,
        message: String,
    },

    #[error("Invalid legacy package source: {0}")]
    InvalidLegacySource(String),

    #[error("Local package path does not exist: {path}")]
    LocalPackageNotFound { path: String },

    #[error("Local package path is not a directory: {path}")]
    LocalPackageNotDirectory { path: String },

    #[error("Package not found: {package}")]
    PackageNotFound { package: String },

    #[error("Access denied to package: {package}. You may need to login.")]
    AccessDenied { package: String },

    #[error("Failed to fetch package info from {url} (HTTP {status}, {}): {message}", attempts_word(*.attempts))]
    FetchPackageInfoFailed {
        url: String,
        status: u16,
        attempts: u32,
        message: String,
    },

    /// A registry request that got no answer (connection error, timeout),
    /// after every retry.
    #[error("Registry request GET {url} failed ({}): {cause}", attempts_word(*.attempts))]
    RequestFailed {
        url: String,
        attempts: u32,
        cause: String,
    },

    #[error("Invalid package cache component")]
    InvalidComponent,

    #[error("Registry package does not match the advertised size or SHA-256 checksum")]
    Integrity,

    #[error("Registry archive may contain only regular files and directories within the package")]
    InvalidArchiveEntry,

    #[error("Invalid scoped package name: {name}")]
    InvalidScopedPackageName { name: String },

    #[error("Version {version} not found for package {package}")]
    VersionNotFound { version: String, package: String },

    #[error("No version specified and no latest version available for package {package}")]
    NoVersionAvailable { package: String },

    #[error("Failed to download package from {url} (HTTP {status}, {}): {message}", attempts_word(*.attempts))]
    DownloadFailed {
        url: String,
        status: u16,
        attempts: u32,
        message: String,
    },

    #[error("Could not download package: {message}. If you are behind a proxy or firewall, see https://docs.codemod.com/community/troubleshooting#corporate-proxy-or-firewall-blocks-the-download")]
    DownloadRequestFailed { message: String },

    #[error("Failed to download package from CDN ({status}): {message}")]
    CdnDownloadFailed { status: u16, message: String },

    #[error("Downloaded data is not a valid gzip file. Expected magic bytes 1f 8b, got {magic}")]
    InvalidGzipFile { magic: String },

    #[error("CDN file is not a valid gzip file. Expected magic bytes 1f 8b, got {magic}")]
    InvalidCdnGzipFile { magic: String },

    #[error("Downloaded data is not a valid gzip file and not a JSON redirect. Expected gzip magic bytes 1f 8b, got {magic}")]
    InvalidDownloadData { magic: String },

    #[error("Invalid package: missing {file} in {path}")]
    MissingPackageFile { file: String, path: String },

    #[error("Invalid package workflow: {0}")]
    InvalidPackageWorkflow(String),

    #[error("HTTP request failed")]
    HttpError(#[source] reqwest::Error),

    #[error("JSON parsing failed")]
    JsonError(#[from] serde_json::Error),

    #[error("File I/O error")]
    IoError(#[from] std::io::Error),

    #[error("Walkdir error")]
    WalkdirError(#[from] walkdir::Error),

    #[error("Auth provider error")]
    AuthProviderError(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl From<reqwest::Error> for RegistryError {
    /// The error's URL loses its user info and query, so the cause chain an
    /// error report prints never shows a registry's credentials.
    fn from(error: reqwest::Error) -> Self {
        Self::HttpError(sanitize_reqwest_error(error))
    }
}

/// `error` with the user info, query and fragment of its URL removed.
pub fn sanitize_reqwest_error(mut error: reqwest::Error) -> reqwest::Error {
    if let Some(url) = error.url_mut() {
        let _ = url.set_username("");
        let _ = url.set_password(None);
        url.set_query(None);
        url.set_fragment(None);
    }
    error
}

pub type Result<T> = std::result::Result<T, RegistryError>;

#[derive(Clone)]
pub struct AuthTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
}

impl std::fmt::Debug for AuthTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthTokens")
            .field("access_token", &"<redacted>")
            .field(
                "refresh_token",
                &self.refresh_token.as_ref().map(|_| "<redacted>"),
            )
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct RegistryAuth {
    pub tokens: AuthTokens,
}

#[derive(Clone)]
pub struct RegistryConfig {
    pub default_registry: String,
    pub cache_dir: PathBuf,
}

impl std::fmt::Debug for RegistryConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegistryConfig")
            .field("default_registry", &redact_url(&self.default_registry))
            .field("cache_dir", &self.cache_dir)
            .finish()
    }
}

impl Default for RegistryConfig {
    fn default() -> Self {
        let registry_url = std::env::var("CODEMOD_REGISTRY_URL")
            .unwrap_or_else(|_| PUBLIC_REGISTRY_URL.to_string());

        Self {
            default_registry: registry_url,
            // Never fails: without a data folder it falls back to the temp
            // folder.
            cache_dir: get_cache_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("codemod-packages")),
        }
    }
}

#[derive(Deserialize, Debug)]
struct PackageInfo {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    name: String,
    #[allow(dead_code)]
    scope: Option<String>,
    is_legacy: bool,
    latest_version: Option<String>,
    #[serde(default)]
    dist_tags: HashMap<String, String>,
    versions: HashMap<String, PackageVersion>,
    #[serde(default)]
    access: Option<String>,
}

const PACKAGE_INFO_CACHE_CAPACITY: usize = 256;
type PackageInfoCacheCell = Arc<tokio::sync::OnceCell<Arc<PackageInfo>>>;
type PackageInfoCache = Arc<tokio::sync::Mutex<HashMap<String, PackageInfoCacheCell>>>;

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct PackageVersion {
    version: String,
    description: Option<String>,
    checksum: String,
    size: u32,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct DownloadResponse {
    download_url: String,
    expires_at: String,
    #[serde(default)]
    dry_run_only: bool,
}

#[derive(Debug, Clone)]
pub struct PackageSpec {
    pub scope: Option<String>,
    pub name: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RegistryPackageMetadata {
    pub registry_base_url: String,
    pub package_web_path: String,
    pub access: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ResolvedPackage {
    pub spec: PackageSpec,
    pub version: String,
    pub package_dir: PathBuf,
    pub dry_run_only: bool,
    pub registry_metadata: Option<RegistryPackageMetadata>,
    /// A bare name resolved to the official scope while an unscoped package
    /// of that name exists too: say which one ran (see [`shadow_notice`]).
    pub shadows_unscoped: bool,
}

/// Sent on every registry request. The registry routes clients by it: a
/// request without it, or from `codemod-cli/1.x`, only gets versions that 1.x
/// can run.
pub const REGISTRY_USER_AGENT: &str = concat!("codemod-cli/", env!("CARGO_PKG_VERSION"));

/// A client builder for requests to the registry and its auth host (search,
/// login, OIDC, reports, ...): it sends [`REGISTRY_USER_AGENT`], so the
/// registry knows which CLI is asking. Use it for every such request.
pub fn registry_http_client() -> reqwest::ClientBuilder {
    registry_http_client_with(REGISTRY_TIMEOUTS)
}

/// How long a registry request waits: to connect, and for each read. The
/// read timeout resets on every chunk, so a large download on a slow line
/// still works, while a connection that stalls (a proxy that accepts and
/// never answers, a half-open TCP connection) fails and is retried.
#[derive(Debug, Clone, Copy)]
struct Timeouts {
    connect: Duration,
    read: Duration,
}

const REGISTRY_TIMEOUTS: Timeouts = Timeouts {
    connect: Duration::from_secs(10),
    read: Duration::from_secs(30),
};

fn registry_http_client_with(timeouts: Timeouts) -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .user_agent(REGISTRY_USER_AGENT)
        .connect_timeout(timeouts.connect)
        .read_timeout(timeouts.read)
}

/// Waits before each retry of a registry request: connection errors,
/// timeouts, 429 and 5xx answers are retried three times, so a request is
/// tried four times in all. Other 4xx answers are never retried. Each wait
/// gets up to a quarter more at random, so clients don't all retry at once
/// after a registry blip, and a 429's `Retry-After` (up to
/// [`MAX_RETRY_AFTER`]) is waited out in full.
const RETRY_DELAYS: [Duration; 3] = if cfg!(test) {
    [
        Duration::from_millis(5),
        Duration::from_millis(10),
        Duration::from_millis(20),
    ]
} else {
    [
        Duration::from_millis(500),
        Duration::from_millis(1000),
        Duration::from_millis(2000),
    ]
};

/// The most the optional check for an unscoped package that a bare name's
/// official package shadows may take.
const SHADOW_CHECK_TIMEOUT: Duration = if cfg!(test) {
    Duration::from_millis(500)
} else {
    Duration::from_secs(3)
};

/// The longest `Retry-After` honored; a longer one waits this long.
const MAX_RETRY_AFTER: Duration = Duration::from_secs(30);

/// How long to wait before retry number `retry` (0-based): the base delay
/// with up to 25% jitter, and at least `retry_after`.
fn retry_delay(retry: usize, retry_after: Option<Duration>) -> Duration {
    let base = RETRY_DELAYS[retry];
    let jitter_ms = rand::random_range(0..=base.as_millis() as u64 / 4);
    let delay = base + Duration::from_millis(jitter_ms);
    retry_after.map_or(delay, |after| delay.max(after.min(MAX_RETRY_AFTER)))
}

/// A `Retry-After`: delay seconds, or an HTTP date (a date already past is
/// no wait). [`retry_delay`] caps it at [`MAX_RETRY_AFTER`].
fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    let value = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    retry_after_value(value, chrono::Utc::now())
}

fn retry_after_value(value: &str, now: chrono::DateTime<chrono::Utc>) -> Option<Duration> {
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let date = chrono::DateTime::parse_from_rfc2822(value).ok()?;
    Some(
        (date.with_timezone(&chrono::Utc) - now)
            .to_std()
            .unwrap_or(Duration::ZERO),
    )
}

/// Whether an answer is worth another try: rate limited, or a server error.
fn retryable_status(status: reqwest::StatusCode) -> bool {
    status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

fn attempts_word(attempts: u32) -> String {
    match attempts {
        1 => "1 attempt".to_string(),
        n => format!("{n} attempts"),
    }
}

/// A URL safe to log or show: without its query and fragment (a CDN
/// download URL is signed there; a custom registry may carry a token) and
/// without user info (`https://user:secret@host/`).
/// `text` with the user info of every URL in it removed
/// (`https://user:secret@host/` becomes `https://host/`): a catch-all for
/// log lines and error reports that may quote a registry URL. Queries are
/// left alone; use [`redact_url`] where the text is one URL.
pub fn redact_urls_in_text(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains("://") || !text.contains('@') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find("://") {
        let (before, after) = rest.split_at(index + 3);
        out.push_str(before);
        // The authority ends at the path, query, fragment, or anything that
        // can't be in it (whitespace, quotes, brackets around the URL).
        let end = after
            .find(|c: char| {
                matches!(
                    c,
                    // Not `,` `(` `)` `'`: they are legal in user info
                    // (`https://u:pa,ss@host`), and stopping at them
                    // would leave the password in place.
                    '/' | '?' | '#' | '"' | '<' | '>' | '[' | ']' | '{' | '}' | '`'
                ) || c.is_whitespace()
            })
            .unwrap_or(after.len());
        let authority = &after[..end];
        match authority.rfind('@') {
            Some(at) => out.push_str(&authority[at + 1..]),
            None => out.push_str(authority),
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    std::borrow::Cow::Owned(out)
}

pub fn redact_url(url: &str) -> String {
    let without_query = url.split(['?', '#']).next().unwrap_or(url);
    let (scheme, rest) = match without_query.find("://") {
        Some(index) => without_query.split_at(index + 3),
        None => ("", without_query),
    };
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let (authority, path) = rest.split_at(authority_end);
    // The last `@` ends the user info: a password may itself contain `@`.
    let host = authority
        .rfind('@')
        .map_or(authority, |at| &authority[at + 1..]);
    format!("{scheme}{host}{path}")
}

/// Whether a request error is worth another try: no connection, a
/// timeout, or the connection dropped while sending or reading.
fn retryable(error: &reqwest::Error) -> bool {
    error.is_connect()
        || error.is_timeout()
        || error.is_request()
        || error.is_body()
        || error.is_decode()
}

fn body_error_inside(error: &reqwest::Error) -> bool {
    let mut source = std::error::Error::source(error);
    while let Some(cause) = source {
        if cause
            .downcast_ref::<reqwest::Error>()
            .is_some_and(reqwest::Error::is_body)
        {
            return true;
        }
        source = cause.source();
    }
    false
}

/// What went wrong, without the URL (the caller names it, redacted).
/// reqwest's own message is only `error sending request`; the cause
/// (refused, DNS, TLS, reset by a proxy) is in its source chain.
fn describe(error: reqwest::Error) -> String {
    let kind = if error.is_timeout() {
        "timed out"
    } else if error.is_connect() {
        "connection failed"
    } else if error.is_body() || body_error_inside(&error) {
        // `Response::bytes()` labels a body cut short a decode error, with
        // the body error inside.
        "reading the answer failed"
    } else if error.is_decode() {
        "could not decode the answer"
    } else if error.is_request() {
        "connection error"
    } else {
        "request failed"
    };
    let error = error.without_url();
    let mut message = format!("{kind}: {error}");
    let mut source = std::error::Error::source(&error);
    while let Some(cause) = source {
        message.push_str(": ");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    message
}

/// A registry answer, read in full, and how many tries it took.
struct Fetched {
    status: reqwest::StatusCode,
    content_length: Option<u64>,
    body: bytes::Bytes,
    attempts: u32,
}

const ERROR_BODY_LIMIT: usize = 512;

/// GET `url` with `client`, retrying connection errors, timeouts, 429 and
/// 5xx answers after each of [`RETRY_DELAYS`] (see [`retry_delay`]). Gives
/// the last answer (which may still be a 429 or 5xx), or the last error and
/// the number of attempts.
async fn get_with_retry(
    client: &reqwest::Client,
    url: &str,
    prepare: impl Fn(reqwest::RequestBuilder) -> reqwest::RequestBuilder,
) -> std::result::Result<Fetched, (reqwest::Error, u32)> {
    get_with_retries(client, url, RETRY_DELAYS.len(), prepare).await
}

/// [`get_with_retry`] with at most `retries` retries (0: one attempt).
async fn get_with_retries(
    client: &reqwest::Client,
    url: &str,
    retries: usize,
    prepare: impl Fn(reqwest::RequestBuilder) -> reqwest::RequestBuilder,
) -> std::result::Result<Fetched, (reqwest::Error, u32)> {
    let retries = retries.min(RETRY_DELAYS.len());
    let mut attempts = 0;
    loop {
        attempts += 1;
        let last = attempts as usize > retries;
        let outcome = async {
            let mut response = prepare(client.get(url)).send().await?;
            let status = response.status();
            let content_length = response.content_length();
            let wait = retry_after(response.headers());
            let body = if status.is_success() {
                response.bytes().await?
            } else {
                // A failed body read doesn't change the HTTP status or make
                // a 4xx retryable. Keep only enough body for the diagnostic.
                let mut body = BytesMut::new();
                while body.len() < ERROR_BODY_LIMIT {
                    let Ok(Some(chunk)) = response.chunk().await else {
                        break;
                    };
                    body.extend_from_slice(
                        &chunk[..chunk.len().min(ERROR_BODY_LIMIT - body.len())],
                    );
                }
                body.freeze()
            };
            Ok::<_, reqwest::Error>((status, content_length, wait, body))
        }
        .await;
        let wait = match outcome {
            Ok((status, content_length, _, body)) if !retryable_status(status) || last => {
                return Ok(Fetched {
                    status,
                    content_length,
                    body,
                    attempts,
                })
            }
            Err(error) if !retryable(&error) || last => return Err((error, attempts)),
            Ok((status, _, wait, _)) => {
                debug!("GET {} answered {status}; retrying", redact_url(url));
                wait
            }
            Err(error) => {
                debug!(
                    "GET {} failed ({}); retrying",
                    redact_url(url),
                    describe(error)
                );
                None
            }
        };
        tokio::time::sleep(retry_delay(attempts as usize - 1, wait)).await;
    }
}

/// A registry GET outside [`RegistryClient`] (search, ...) with the same
/// retry policy as package info and downloads: connection errors, timeouts
/// and 5xx answers are retried after each of [`RETRY_DELAYS`]. Gives the
/// final status and body; a request that never got an answer is
/// [`RegistryError::RequestFailed`], naming the URL without its query.
pub async fn get_registry_with_retry(
    client: &reqwest::Client,
    url: &str,
    prepare: impl Fn(reqwest::RequestBuilder) -> reqwest::RequestBuilder,
) -> Result<(reqwest::StatusCode, bytes::Bytes)> {
    get_with_retry(client, url, prepare)
        .await
        .map(|fetched| (fetched.status, fetched.body))
        .map_err(|(error, attempts)| RegistryError::RequestFailed {
            url: redact_url(url),
            attempts,
            cause: describe(error),
        })
}

#[derive(Clone)]
pub struct RegistryClient {
    pub config: RegistryConfig,
    pub auth_provider: Option<Arc<dyn AuthProvider>>,
    client: reqwest::Client,
    /// Package archives are verified against the registry's digest of the
    /// stored `.tar.gz`. The CDN serves those bytes with
    /// `Content-Encoding: gzip`, so a client that decodes transparently would
    /// hand back the inner tar. Downloads therefore never decode.
    download_client: reqwest::Client,
    package_locks: Arc<tokio::sync::Mutex<HashMap<PathBuf, Weak<tokio::sync::Mutex<()>>>>>,
    package_info_cache: PackageInfoCache,
}

pub trait AuthProvider: Send + Sync {
    fn get_auth_for_registry(&self, registry_url: &str) -> Result<Option<RegistryAuth>>;
}

impl RegistryClient {
    pub fn new(config: RegistryConfig, auth_provider: Option<Arc<dyn AuthProvider>>) -> Self {
        Self::with_timeouts(config, auth_provider, REGISTRY_TIMEOUTS)
    }

    fn with_timeouts(
        config: RegistryConfig,
        auth_provider: Option<Arc<dyn AuthProvider>>,
        timeouts: Timeouts,
    ) -> Self {
        Self {
            config,
            auth_provider,
            client: registry_http_client_with(timeouts)
                .build()
                .expect("registry client"),
            download_client: registry_http_client_with(timeouts)
                .no_gzip()
                .no_brotli()
                .no_deflate()
                .no_zstd()
                .build()
                .expect("registry download client"),
            package_locks: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            package_info_cache: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        }
    }

    async fn package_lock(&self, package_cache_dir: &Path) -> Arc<tokio::sync::Mutex<()>> {
        let mut locks = self.package_locks.lock().await;
        // Completed resolutions leave only weak entries behind. Prune them
        // opportunistically so a long-lived client does not retain every
        // package path it has ever seen.
        locks.retain(|_, lock| lock.strong_count() > 0);

        if let Some(lock) = locks.get(package_cache_dir).and_then(Weak::upgrade) {
            return lock;
        }

        let lock = Arc::new(tokio::sync::Mutex::new(()));
        locks.insert(package_cache_dir.to_path_buf(), Arc::downgrade(&lock));
        lock
    }

    pub async fn resolve_package(
        &self,
        source: &str,
        registry_url: Option<&str>,
        force_download: bool,
        progress_bar: Option<ProgressBarCallback>,
    ) -> Result<ResolvedPackage> {
        let registry = registry_url.unwrap_or(&self.config.default_registry);
        self.resolve_package_with_official_probe(
            source,
            Some(registry),
            force_download,
            progress_bar,
            is_public_registry(registry),
        )
        .await
    }

    /// [`resolve_package`] with the official-scope probe decision explicit.
    /// Production derives it from [`is_public_registry`]; tests set it to
    /// exercise public-registry behavior against a loopback registry without
    /// ever contacting the real registry.
    async fn resolve_package_with_official_probe(
        &self,
        source: &str,
        registry_url: Option<&str>,
        force_download: bool,
        progress_bar: Option<ProgressBarCallback>,
        probe_official_scope: bool,
    ) -> Result<ResolvedPackage> {
        if is_local_source(source) {
            return self.resolve_local_package(source);
        }

        // It's a registry package
        let registry = registry_url.unwrap_or(&self.config.default_registry);
        let (requested_spec, explicit_unscoped) = parse_requested_package(source)?;

        info!(
            "Resolving package: {} from registry: {}",
            source,
            redact_url(registry)
        );

        // Get package information. A bare name may resolve to the official
        // scope, so the spec used from here on is the one that was found.
        let (package_spec, package_info, shadows_unscoped) = self
            .lookup_package_info(
                registry,
                requested_spec,
                explicit_unscoped,
                !force_download,
                probe_official_scope,
            )
            .await?;

        if package_info.is_legacy {
            return Err(RegistryError::LegacyPackage {
                package: format_package_spec(&package_spec),
            });
        }

        let resolved_package_spec = PackageSpec {
            name: package_info.name.clone(),
            scope: package_info.scope.as_deref().map(normalize_scope),
            version: None,
        };

        // Determine version to use. When the official package shadows an
        // unscoped one, the error names how to ask for the unscoped one.
        let version =
            determine_version(&package_spec, &package_info).map_err(|error| match error {
                RegistryError::VersionNotFound { version, package } if shadows_unscoped => {
                    RegistryError::VersionNotFound {
                        version: version.clone(),
                        package: format!(
                            "{package} (for the unscoped package, use {})",
                            package_selector(None, None, &package_spec.name, Some(&version))
                        ),
                    }
                }
                error => error,
            })?;

        // Get or create cache directory
        let artifact = &package_info.versions[&version];
        resolved_package_spec.validate()?;
        validate_component(&version)?;
        let package_cache_dir =
            self.get_package_cache_dir(&package_spec, &version, registry, artifact)?;
        // Parallel bundle resolution can discover the same transitive package
        // through multiple branches. Serialize writes to that package's cache
        // directory so concurrent downloads cannot remove or partially copy
        // each other's extracted files.
        let package_lock = self.package_lock(&package_cache_dir).await;
        let _package_guard = package_lock.lock().await;

        // Check if package is cached and valid.
        let is_pro_package = package_info.access.as_deref() == Some("pro");
        let should_download = force_download
            || !is_package_cached(&package_cache_dir)
            || is_pro_package
            || package_cache_dir.join(".dry_run_only").exists();

        let (package_dir, dry_run_only) = if should_download {
            info!(
                "Downloading package: {}",
                package_selector(
                    None,
                    package_spec.scope.as_deref(),
                    &package_spec.name,
                    Some(&version)
                )
            );
            let (dir, dry_run_only) = self
                .download_and_extract_package(
                    registry,
                    &resolved_package_spec,
                    &version,
                    artifact,
                    &package_cache_dir,
                    progress_bar,
                )
                .await?;

            if dry_run_only {
                let _ = std::fs::write(dir.join(".dry_run_only"), "");
            }

            (dir, dry_run_only)
        } else {
            debug!("Using cached package: {}", package_cache_dir.display());
            (package_cache_dir, false)
        };

        // Validate package structure
        validate_package_structure(&package_dir)?;

        let package_web_path = registry_package_web_path(&resolved_package_spec);

        Ok(ResolvedPackage {
            spec: package_spec,
            version,
            package_dir,
            dry_run_only,
            registry_metadata: Some(RegistryPackageMetadata {
                // Shown to users as a link: never with credentials.
                registry_base_url: redact_url(registry),
                package_web_path,
                access: package_info.access.clone(),
            }),
            shadows_unscoped,
        })
    }

    fn resolve_local_package(&self, source: &str) -> Result<ResolvedPackage> {
        self.resolve_local_package_at(Path::new(source))
    }

    /// Resolves a package from a local directory.
    pub fn resolve_local_package_at(&self, path: &Path) -> Result<ResolvedPackage> {
        let path = path.to_path_buf();

        if !path.exists() {
            return Err(RegistryError::LocalPackageNotFound {
                path: path.display().to_string(),
            });
        }

        if !path.is_dir() {
            return Err(RegistryError::LocalPackageNotDirectory {
                path: path.display().to_string(),
            });
        }

        // Validate package structure
        validate_package_structure(&path)?;

        // Extract name from path for spec
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("local-package")
            .to_string();

        Ok(ResolvedPackage {
            spec: PackageSpec {
                scope: None,
                name,
                version: Some("local".to_string()),
            },
            version: "local".to_string(),
            package_dir: path,
            dry_run_only: false,
            registry_metadata: None,
            shadows_unscoped: false,
        })
    }

    /// Looks `spec` up in the registry. On the public registry
    /// (`probe_official_scope`) a bare name (`pqc-audit`) is tried in the
    /// official scope first (`@codemod/pqc-audit`), so nobody else can take
    /// an official short name; only a definite 404 there allows the unscoped
    /// lookup. Every other failure from that probe is returned as-is: a
    /// restricted, throttled or unreachable public registry must never make
    /// a bare name silently run a different package. A custom registry has
    /// its own scopes and no official one: `probe_official_scope` is false,
    /// and bare names are looked up as written. A scoped name, or one written
    /// `@/name` (`explicit_unscoped`), is looked up as written on either
    /// registry. The flag returned is whether the official package was
    /// chosen over an existing unscoped one.
    async fn lookup_package_info(
        &self,
        registry_url: &str,
        spec: PackageSpec,
        explicit_unscoped: bool,
        use_cache: bool,
        probe_official_scope: bool,
    ) -> Result<(PackageSpec, Arc<PackageInfo>, bool)> {
        if probe_official_scope && spec.scope.is_none() && !explicit_unscoped {
            let official = PackageSpec {
                scope: Some(OFFICIAL_SCOPE.to_string()),
                ..spec.clone()
            };
            match self
                .get_package_info(registry_url, &official, use_cache)
                .await
            {
                Ok(info) => {
                    debug!(
                        "Bare name {} resolved to {}",
                        spec.name,
                        format_package_spec(&official)
                    );
                    // Only "it exists" counts: any error means we can't
                    // tell, and the run goes on with the official package.
                    // The check only adds a note, so it is one short try:
                    // a throttled or slow registry doesn't hold the run.
                    let shadows_unscoped = tokio::time::timeout(
                        SHADOW_CHECK_TIMEOUT,
                        self.fetch_package_info_with_retries(registry_url, &spec, 0),
                    )
                    .await
                    .is_ok_and(|info| info.is_ok());
                    if shadows_unscoped {
                        info!(
                            "{} also exists; {UNSCOPED_PREFIX}{} runs it",
                            spec.name, spec.name
                        );
                    }
                    return Ok((official, info, shadows_unscoped));
                }
                Err(RegistryError::PackageNotFound { .. }) => {
                    debug!(
                        "No {}/{}; looking up the unscoped package",
                        OFFICIAL_SCOPE, spec.name
                    );
                }
                Err(error) => return Err(error),
            }
        }
        let info = self
            .get_package_info(registry_url, &spec, use_cache)
            .await?;
        Ok((spec, info, false))
    }

    async fn get_package_info(
        &self,
        registry_url: &str,
        spec: &PackageSpec,
        use_cache: bool,
    ) -> Result<Arc<PackageInfo>> {
        let exact_version = spec
            .version
            .as_deref()
            .filter(|version| semver::Version::parse(version).is_ok());

        if !use_cache || exact_version.is_none() {
            return self
                .fetch_package_info(registry_url, spec)
                .await
                .map(Arc::new);
        }

        let cache_key = format!(
            "{}|{}",
            registry_url.trim_end_matches('/'),
            format_package_spec(spec)
        );
        let cache_cell = self.package_info_cache_cell(cache_key).await;
        let package_info = cache_cell
            .get_or_try_init(|| async {
                self.fetch_package_info(registry_url, spec)
                    .await
                    .map(Arc::new)
            })
            .await?;

        Ok(Arc::clone(package_info))
    }

    async fn package_info_cache_cell(&self, cache_key: String) -> PackageInfoCacheCell {
        let mut cache = self.package_info_cache.lock().await;
        if let Some(cell) = cache.get(&cache_key) {
            return Arc::clone(cell);
        }

        if cache.len() >= PACKAGE_INFO_CACHE_CAPACITY {
            let completed_key = cache.iter().find_map(|(key, cell)| {
                if cell.get().is_some() {
                    Some(key.clone())
                } else {
                    None
                }
            });
            if let Some(completed_key) = completed_key {
                cache.remove(&completed_key);
            }
        }

        let cell = Arc::new(tokio::sync::OnceCell::new());
        // If every bounded entry is currently being fetched, leave this cell
        // uncached instead of evicting an in-flight request.
        if cache.len() < PACKAGE_INFO_CACHE_CAPACITY {
            cache.insert(cache_key, Arc::clone(&cell));
        }
        cell
    }

    async fn fetch_package_info(
        &self,
        registry_url: &str,
        spec: &PackageSpec,
    ) -> Result<PackageInfo> {
        self.fetch_package_info_with_retries(registry_url, spec, RETRY_DELAYS.len())
            .await
    }

    async fn fetch_package_info_with_retries(
        &self,
        registry_url: &str,
        spec: &PackageSpec,
        retries: usize,
    ) -> Result<PackageInfo> {
        let package_path = if let Some(scope) = &spec.scope {
            format!("{}/{}", scope, spec.name)
        } else {
            spec.name.clone()
        };

        let url = format!("{registry_url}/api/v1/registry/packages/{package_path}");
        debug!("Fetching package info from: {}", redact_url(&url));

        // Add authentication header if available
        let token = self.auth_provider.as_ref().and_then(|auth_provider| {
            auth_provider
                .get_auth_for_registry(registry_url)
                .ok()
                .flatten()
                .map(|auth| auth.tokens.access_token)
        });
        let response = get_with_retries(&self.client, &url, retries, |request| {
            let request = request.header("x-supports-dry-run-only", "true");
            match &token {
                Some(token) => request.header("Authorization", format!("Bearer {token}")),
                None => request,
            }
        })
        .await
        .map_err(|(error, attempts)| RegistryError::RequestFailed {
            url: redact_url(&url),
            attempts,
            cause: describe(error),
        })?;

        if !response.status.is_success() {
            let status = response.status;
            if status == reqwest::StatusCode::NOT_FOUND {
                return Err(RegistryError::PackageNotFound {
                    package: display_package_spec(spec, None),
                });
            } else if status == reqwest::StatusCode::FORBIDDEN {
                return Err(RegistryError::AccessDenied {
                    package: display_package_spec(spec, None),
                });
            }

            return Err(RegistryError::FetchPackageInfoFailed {
                url: redact_url(&url),
                status: status.into(),
                attempts: response.attempts,
                message: String::from_utf8_lossy(&response.body).into_owned(),
            });
        }

        let package_info: PackageInfo = serde_json::from_slice(&response.body)?;
        Ok(package_info)
    }

    fn get_package_cache_dir(
        &self,
        spec: &PackageSpec,
        version: &str,
        registry: &str,
        artifact: &PackageVersion,
    ) -> Result<PathBuf> {
        // "verified" keeps entries written before downloads were checked
        // (2.0.0-alpha.11 and earlier) from being reused; cache hits are not
        // re-hashed.
        let identity =
            Sha256::digest(format!("{registry}\0{}\0verified", artifact.checksum).as_bytes());
        let version = format!("{version}--{identity:x}");
        let package_dir = if let Some(scope) = &spec.scope {
            self.config
                .cache_dir
                .join(scope)
                .join(spec.name.replace('/', "%2F"))
                .join(version)
        } else {
            self.config
                .cache_dir
                .join("global")
                .join(spec.name.replace('/', "%2F"))
                .join(version)
        };

        for ancestor in package_dir
            .ancestors()
            .take_while(|p| *p != self.config.cache_dir)
        {
            if ancestor.is_symlink() {
                return Err(RegistryError::InvalidComponent);
            }
        }
        fs::create_dir_all(package_dir.parent().expect("cache entry has a parent"))?;
        Ok(package_dir)
    }

    async fn download_and_extract_package(
        &self,
        registry_url: &str,
        spec: &PackageSpec,
        version: &str,
        artifact: &PackageVersion,
        cache_dir: &Path,
        progress_bar: Option<ProgressBarCallback>,
    ) -> Result<(PathBuf, bool)> {
        let package_path = if let Some(scope) = &spec.scope {
            format!("{}/{}", scope, spec.name)
        } else {
            spec.name.clone()
        };

        let download_url =
            format!("{registry_url}/api/v1/registry/packages/{package_path}/download/{version}");

        debug!("Downloading package from: {}", redact_url(&download_url));

        // Get auth token if available
        let auth_token = if let Some(auth_provider) = &self.auth_provider {
            auth_provider
                .get_auth_for_registry(registry_url)
                .ok()
                .flatten()
                .map(|auth| auth.tokens.access_token)
        } else {
            None
        };

        // Signal to the server that this CLI version can enforce dry-run-only mode
        let dry_run_headers: &[(&str, &str)] = &[("x-supports-dry-run-only", "true")];

        // Download the initial response (might be gzip data or JSON redirect)
        let package_data = self
            .download_from_url(
                &download_url,
                auth_token.as_deref(),
                Some(dry_run_headers),
                progress_bar.clone(),
            )
            .await?;

        // Check if this is a JSON redirect response
        if package_data.len() >= 2 {
            let magic = &package_data[0..2];
            if magic != [0x1f, 0x8b] {
                // Check if this is a JSON response with a download_url
                if let Ok(text) = std::str::from_utf8(&package_data) {
                    if text.trim().starts_with('{') {
                        // Try to parse as JSON to get the actual download URL
                        if let Ok(download_response) =
                            serde_json::from_str::<DownloadResponse>(text)
                        {
                            debug!(
                                "Server returned dry_run_only: {}",
                                download_response.dry_run_only
                            );
                            // CDN URLs may carry signed query parameters; never log them.

                            let dry_run_only = download_response.dry_run_only;

                            // Download from the actual CDN URL
                            let actual_package_data = self
                                .download_from_url(
                                    &download_response.download_url,
                                    None,
                                    None,
                                    progress_bar,
                                )
                                .await?;

                            artifact.verify(&actual_package_data)?;
                            // Check if this is a gzip file or uncompressed tar
                            if actual_package_data.len() >= 2 {
                                let actual_magic = &actual_package_data[0..2];
                                if actual_magic == [0x1f, 0x8b] {
                                    // It's a gzip file, extract as usual
                                    self.extract_package(&actual_package_data, cache_dir)
                                        .await
                                        .map_err(|e| RegistryError::InvalidCdnGzipFile {
                                            magic: e.to_string(),
                                        })?;
                                } else {
                                    // It might be an uncompressed tar file, try to extract it directly
                                    self.extract_uncompressed_tar(&actual_package_data, cache_dir)
                                        .await
                                        .map_err(|e| RegistryError::InvalidCdnGzipFile {
                                            magic: e.to_string(),
                                        })?;
                                }
                            } else {
                                return Err(RegistryError::InvalidCdnGzipFile {
                                    magic: "empty file".to_string(),
                                });
                            }
                            info!("Package cached to: {}", cache_dir.display());
                            return Ok((cache_dir.to_path_buf(), dry_run_only));
                        }
                    }
                }

                // If we get here, it's not a valid gzip file and not a JSON redirect
                return Err(RegistryError::InvalidDownloadData {
                    magic: format!("{:02x} {:02x}", magic[0], magic[1]),
                });
            }
        }

        // If we get here, it's a direct gzip file (public package)
        artifact.verify(&package_data)?;
        self.extract_package(&package_data, cache_dir).await?;
        info!("Package cached to: {}", cache_dir.display());
        Ok((cache_dir.to_path_buf(), false))
    }

    async fn download_from_url(
        &self,
        url: &str,
        auth_token: Option<&str>,
        extra_headers: Option<&[(&str, &str)]>,
        progress_bar: Option<ProgressBarCallback>,
    ) -> Result<BytesMut> {
        // The size, for progress. Best effort: the GET below says why a
        // download fails, after its retries.
        let mut head_request = self.download_client.head(url);
        if let Some(token) = auth_token {
            head_request = head_request.header("Authorization", format!("Bearer {token}"));
        }
        for (key, value) in extra_headers.unwrap_or_default() {
            head_request = head_request.header(*key, *value);
        }
        let head_size = match head_request.send().await {
            // `content_length()` is the length of the body reqwest reads,
            // and a HEAD answer has none: read the header.
            Ok(head) if head.status().is_success() => head
                .headers()
                .get(reqwest::header::CONTENT_LENGTH)
                .and_then(|value| value.to_str().ok()?.parse().ok())
                .filter(|size: &u64| *size > 0),
            Ok(_) => None,
            Err(error) => {
                debug!("HEAD {} failed: {}", redact_url(url), describe(error));
                None
            }
        };

        let response = get_with_retry(&self.download_client, url, |mut request| {
            if let Some(token) = auth_token {
                request = request.header("Authorization", format!("Bearer {token}"));
            }
            for (key, value) in extra_headers.unwrap_or_default() {
                request = request.header(*key, *value);
            }
            request
        })
        .await
        .map_err(|(error, attempts)| RegistryError::DownloadRequestFailed {
            message: format!(
                "GET {} failed ({}): {}",
                redact_url(url),
                attempts_word(attempts),
                describe(error)
            ),
        })?;

        if !response.status.is_success() {
            return Err(RegistryError::DownloadFailed {
                url: redact_url(url),
                status: response.status.into(),
                attempts: response.attempts,
                message: String::from_utf8_lossy(&response.body).into_owned(),
            });
        }

        // The download client never decodes, so the length is the body's.
        let total_size = head_size.or(response.content_length).unwrap_or(0);
        let mut package_data = BytesMut::new();
        package_data.extend_from_slice(&response.body);
        let downloaded = response.body.len() as u64;

        if let Some(callback) = &progress_bar {
            callback(downloaded, total_size);
        }

        Ok(package_data)
    }

    async fn extract_package(&self, package_data: &[u8], cache_dir: &Path) -> Result<()> {
        install_archive(flate2::read::GzDecoder::new(package_data), cache_dir)
    }

    async fn extract_uncompressed_tar(&self, package_data: &[u8], cache_dir: &Path) -> Result<()> {
        install_archive(package_data, cache_dir)
    }
}

impl Default for RegistryClient {
    fn default() -> Self {
        Self::new(RegistryConfig::default(), None)
    }
}

/// The public registry, the only one that owns [`OFFICIAL_SCOPE`].
pub const PUBLIC_REGISTRY_URL: &str = "https://app.codemod.com";

/// The scope of Codemod's official packages. On the public registry a bare
/// package name (`pqc-audit`) resolves here first: see
/// [`RegistryClient::resolve_package`].
pub const OFFICIAL_SCOPE: &str = "@codemod";

/// Whether `registry_url` is the public registry, whose official scope owns
/// short names. Only there is a bare name probed in `@codemod` first; a
/// custom (for example enterprise) registry has its own scopes, so its bare
/// names are looked up as written. Compare the parsed URL so a trailing
/// slash, a different case or an explicit default port still counts as
/// public, while a lookalike host or a URL with a path/query never does.
pub fn is_public_registry(registry_url: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(registry_url) else {
        return false;
    };
    url.scheme() == "https"
        && url.host_str() == Some("app.codemod.com")
        && url.port_or_known_default() == Some(443)
        && matches!(url.path(), "" | "/")
        && url.query().is_none()
        && url.fragment().is_none()
}

/// A command argument for a known registry package, not a web path or a
/// raw metadata field. Unscoped packages use `@/` so an official package
/// can never shadow them. With a public registry URL, an official package
/// may use its short name; pass `None` when only the exact scope will do.
pub fn package_selector(
    registry_url: Option<&str>,
    scope: Option<&str>,
    name: &str,
    version: Option<&str>,
) -> String {
    let name = match scope {
        Some(scope)
            if scope.trim_start_matches('@') == OFFICIAL_SCOPE.trim_start_matches('@')
                && registry_url.is_some_and(is_public_registry) =>
        {
            name.to_string()
        }
        Some(scope) => format!("{}/{name}", normalize_scope(scope)),
        None => format!("{UNSCOPED_PREFIX}{name}"),
    };
    match version {
        Some(version) => format!("{name}@{version}"),
        None => name,
    }
}

pub fn display_package_spec(spec: &PackageSpec, registry_url: Option<&str>) -> String {
    package_selector(
        registry_url,
        spec.scope.as_deref(),
        &spec.name,
        spec.version.as_deref(),
    )
}

/// Written before a name, `@/` asks for the unscoped package: `@/pqc-audit`
/// is the unscoped `pqc-audit`, never `@codemod/pqc-audit`.
pub const UNSCOPED_PREFIX: &str = "@/";

/// A registry name as typed, and whether it was written `@/name` (the
/// unscoped package, with no lookup in the official scope).
pub fn parse_requested_package(source: &str) -> Result<(PackageSpec, bool)> {
    match source.strip_prefix(UNSCOPED_PREFIX) {
        Some(rest) => {
            let spec = parse_package_spec(rest)?;
            if spec.scope.is_some() {
                return Err(RegistryError::InvalidScopedPackageName {
                    name: source.to_string(),
                });
            }
            Ok((spec, true))
        }
        None => Ok((parse_package_spec(source)?, false)),
    }
}

/// The one line to show when a bare name ran the official package though an
/// unscoped package of that name exists too.
pub fn shadow_notice(spec: &PackageSpec) -> String {
    format!(
        "{name} is {OFFICIAL_SCOPE}/{name}; an unscoped {name} exists too, run it as {unscoped}",
        name = spec.name,
        unscoped = package_selector(None, None, &spec.name, None)
    )
}

/// [`display_package_spec`] for a resolved package ID. Local paths and
/// invalid names are returned as is.
pub fn display_package_name(source: &str, registry_url: Option<&str>) -> String {
    if is_local_source(source) {
        return source.to_string();
    }
    parse_requested_package(source)
        .map(|(spec, _)| display_package_spec(&spec, registry_url))
        .unwrap_or_else(|_| source.to_string())
}

/// Whether `source` names a package directory on this machine (`./x`,
/// `../x`, `/x`) rather than a registry package.
pub fn is_local_source(source: &str) -> bool {
    source.starts_with("./") || source.starts_with("../") || source.starts_with('/')
}

pub fn parse_package_spec(package: &str) -> Result<PackageSpec> {
    // Scoped packages are prefixed with @
    let (scope, rest) = if package.starts_with('@') {
        let parts: Vec<&str> = package.splitn(2, '/').collect();
        if parts.len() == 2 {
            (Some(parts[0].to_string()), parts[1])
        } else {
            return Err(RegistryError::InvalidScopedPackageName {
                name: package.to_string(),
            });
        }
    } else {
        (None, package)
    };

    // Get version
    let (name, version) = if rest.contains('@') {
        let parts: Vec<&str> = rest.rsplitn(2, '@').collect();
        if parts.len() == 2 {
            (parts[1].to_string(), Some(parts[0].to_string()))
        } else {
            (rest.to_string(), None)
        }
    } else {
        (rest.to_string(), None)
    };

    let spec = PackageSpec {
        scope,
        name,
        version,
    };
    spec.validate()?;
    Ok(spec)
}

impl PackageSpec {
    fn validate(&self) -> Result<()> {
        for part in self.name.split('/') {
            validate_component(part)?;
        }
        if let Some(scope) = &self.scope {
            validate_component(
                scope
                    .strip_prefix('@')
                    .ok_or(RegistryError::InvalidComponent)?,
            )?;
        }
        if let Some(version) = &self.version {
            validate_component(version)?;
        }
        Ok(())
    }
}

fn validate_component(value: &str) -> Result<()> {
    if value.is_empty()
        || value.starts_with('.')
        || value.ends_with('.')
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._+".contains(&b))
    {
        return Err(RegistryError::InvalidComponent);
    }
    Ok(())
}

impl PackageVersion {
    /// `checksum` and `size` describe the archive exactly as published and
    /// stored, before any transfer decoding.
    fn verify(&self, bytes: &[u8]) -> Result<()> {
        let expected = self
            .checksum
            .strip_prefix("sha256:")
            .unwrap_or(&self.checksum);
        if bytes.len() != self.size as usize
            || !format!("{:x}", Sha256::digest(bytes)).eq_ignore_ascii_case(expected)
        {
            return Err(RegistryError::Integrity);
        }
        Ok(())
    }
}

fn normalize_scope(scope: &str) -> String {
    if scope.starts_with('@') {
        scope.to_string()
    } else {
        format!("@{scope}")
    }
}

pub fn registry_package_web_path(spec: &PackageSpec) -> String {
    if let Some(scope) = &spec.scope {
        format!("{scope}/{}", spec.name)
    } else {
        spec.name.clone()
    }
}

pub fn format_package_spec(spec: &PackageSpec) -> String {
    let name = if let Some(scope) = &spec.scope {
        format!("{}/{}", scope, spec.name)
    } else {
        spec.name.clone()
    };

    if let Some(version) = &spec.version {
        format!("{name}@{version}")
    } else {
        name
    }
}

fn determine_version(spec: &PackageSpec, package_info: &PackageInfo) -> Result<String> {
    if let Some(selector) = &spec.version {
        if package_info.versions.contains_key(selector) {
            return Ok(selector.clone());
        }

        if let Some(version) = package_info.dist_tags.get(selector) {
            if package_info.versions.contains_key(version) {
                return Ok(version.clone());
            }
        }

        if selector == "latest" {
            if let Some(version) = package_info
                .latest_version
                .as_ref()
                .filter(|version| package_info.versions.contains_key(*version))
            {
                return Ok(version.clone());
            }
        }

        return Err(RegistryError::VersionNotFound {
            version: selector.clone(),
            package: package_selector(None, spec.scope.as_deref(), &spec.name, None),
        });
    }

    if let Some(version) = package_info
        .dist_tags
        .get("latest")
        .filter(|version| package_info.versions.contains_key(*version))
    {
        return Ok(version.clone());
    }

    if let Some(version) = package_info
        .latest_version
        .as_ref()
        .filter(|version| package_info.versions.contains_key(*version))
    {
        return Ok(version.clone());
    }

    package_info
        .dist_tags
        .get("codemod-builder")
        .filter(|version| package_info.versions.contains_key(*version))
        .cloned()
        .ok_or_else(|| RegistryError::NoVersionAvailable {
            package: display_package_spec(spec, None),
        })
}

fn is_package_cached(package_dir: &Path) -> bool {
    validate_package_structure(package_dir).is_ok()
}

fn validate_package_structure(package_dir: &Path) -> Result<()> {
    let codemod_yaml = package_dir.join("codemod.yaml");

    if !codemod_yaml.is_file() {
        return Err(RegistryError::MissingPackageFile {
            file: "codemod.yaml".to_string(),
            path: package_dir.display().to_string(),
        });
    }

    crate::package_workflows::locate_workflow(package_dir, None)
        .map_err(RegistryError::InvalidPackageWorkflow)?;

    debug!("Package structure validated");
    Ok(())
}

fn install_archive(reader: impl std::io::Read, dst: &Path) -> Result<()> {
    let staging = TempDir::new_in(dst.parent().expect("cache entry has a parent"))?;
    unpack_archive(reader, staging.path())?;
    validate_package_structure(staging.path())?;
    if dst.exists() {
        fs::remove_dir_all(dst)?;
    }
    fs::rename(staging.path(), dst)?;
    Ok(())
}

fn unpack_archive(reader: impl std::io::Read, dst: &Path) -> Result<()> {
    for entry in tar::Archive::new(reader).entries()? {
        let mut entry = entry?;
        let kind = entry.header().entry_type();
        if !(kind.is_dir() || kind.is_file()) || !entry.unpack_in(dst)? {
            return Err(RegistryError::InvalidArchiveEntry);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::GzEncoder, Compression};
    use std::io::{Cursor, Write};
    use std::sync::Mutex;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    #[test]
    fn redact_url_drops_user_info_query_and_fragment() {
        assert_eq!(
            redact_url("https://bob:s3cr@t@registry.example.com:8443/api/v1/x?token=abc#frag"),
            "https://registry.example.com:8443/api/v1/x"
        );
        assert_eq!(
            redact_url("https://tok@registry.example.com"),
            "https://registry.example.com"
        );
        // An `@` in the path is not user info.
        assert_eq!(
            redact_url("https://cdn.example.com/pkg/@scope/name.tgz?X-Amz-Signature=1"),
            "https://cdn.example.com/pkg/@scope/name.tgz"
        );
        assert_eq!(redact_url("http://127.0.0.1:9/a"), "http://127.0.0.1:9/a");
    }

    #[test]
    fn retry_after_takes_seconds_or_an_http_date() {
        let now = chrono::DateTime::parse_from_rfc2822("Wed, 21 Oct 2015 07:28:00 GMT")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert_eq!(retry_after_value("7", now), Some(Duration::from_secs(7)));
        assert_eq!(
            retry_after_value("Wed, 21 Oct 2015 07:28:20 GMT", now),
            Some(Duration::from_secs(20))
        );
        // A date already past: no wait.
        assert_eq!(
            retry_after_value("Wed, 21 Oct 2015 07:00:00 GMT", now),
            Some(Duration::ZERO)
        );
        // Far ahead: the retry caps it.
        let far = retry_after_value("Thu, 22 Oct 2015 07:28:00 GMT", now);
        assert_eq!(far, Some(Duration::from_secs(86_400)));
        assert!(retry_delay(0, far) <= MAX_RETRY_AFTER);
        assert_eq!(retry_after_value("soon", now), None);
    }

    #[test]
    fn redact_urls_in_text_handles_user_info_punctuation() {
        for secret in ["pa,ss", "pa(ss)", "pa'ss", "a,b(c)'d"] {
            let text =
                format!("error sending request for url (https://bob:{secret}@reg.example/api)");
            let redacted = redact_urls_in_text(&text);
            assert!(!redacted.contains(secret), "{redacted}");
            assert_eq!(
                redacted,
                "error sending request for url (https://reg.example/api)"
            );
        }
        // A URL ending at `,` or `)` keeps the text after it.
        assert_eq!(
            redact_urls_in_text("see (https://h.example), then bob@x.example"),
            "see (https://h.example), then bob@x.example"
        );
    }

    #[test]
    fn redact_urls_in_text_drops_user_info_everywhere() {
        let text = "GET http://bob:hunter2@127.0.0.1:9/api?q=1 failed (\"https://tok@h.example/x\"), see https://docs.example/a@b";
        assert_eq!(
            redact_urls_in_text(text),
            "GET http://127.0.0.1:9/api?q=1 failed (\"https://h.example/x\"), see https://docs.example/a@b"
        );
        assert!(matches!(
            redact_urls_in_text("nothing to see: user@example.com"),
            std::borrow::Cow::Borrowed(_)
        ));
    }

    #[test]
    fn registry_config_and_tokens_debug_hide_credentials() {
        let config = RegistryConfig {
            default_registry: "https://alice:hunter2@registry.example".to_string(),
            cache_dir: PathBuf::from("/cache"),
        };
        let debug = format!("{config:?}");
        assert!(debug.contains("https://registry.example"), "{debug}");
        assert!(
            !debug.contains("hunter2") && !debug.contains("alice"),
            "{debug}"
        );
        let tokens = AuthTokens {
            access_token: "acc-secret".to_string(),
            refresh_token: Some("ref-secret".to_string()),
        };
        let debug = format!("{tokens:?}");
        assert!(!debug.contains("secret"), "{debug}");
    }

    #[tokio::test]
    async fn reqwest_errors_lose_url_credentials() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = closed.local_addr().unwrap();
        drop(closed);
        let error = reqwest::get(format!("http://bob:hunter2@{address}/x?token=letmein"))
            .await
            .expect_err("nothing listens");
        let error: RegistryError = error.into();
        let mut chain = format!("{error}");
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            chain.push_str(&format!(" | {cause} | {cause:?}"));
            source = cause.source();
        }
        assert!(chain.contains(&address.to_string()), "{chain}");
        for secret in ["bob", "hunter2", "letmein"] {
            assert!(!chain.contains(secret), "{secret} leaked: {chain}");
        }
    }

    #[tokio::test]
    async fn retry_error_never_shows_url_credentials() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = closed.local_addr().unwrap();
        drop(closed);
        let url = format!("http://bob:hunter2@{address}/api/v1/registry/search?token=letmein");
        let client = registry_http_client().build().unwrap();
        let error = get_registry_with_retry(&client, &url, |request| request)
            .await
            .expect_err("nothing listens");
        let message = error.to_string();
        assert!(message.contains(&format!("http://{address}/api/v1/registry/search")));
        for secret in ["bob", "hunter2", "letmein", "token"] {
            assert!(!message.contains(secret), "{secret} leaked: {message}");
        }
    }

    #[test]
    fn registry_validation_and_cache_recognize_typescript_workflows() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("workflows")).unwrap();
        fs::write(
            root.join("codemod.yaml"),
            "name: demo\nworkflow: workflows/main.ts\n",
        )
        .unwrap();
        assert!(!is_package_cached(root));
        fs::write(root.join("workflows/main.ts"), "export default () => 1;").unwrap();
        assert!(is_package_cached(root));
        validate_package_structure(root).unwrap();
        fs::write(root.join("codemod.yaml"), "name: demo\n").unwrap();
        fs::write(root.join("workflow.ts"), "export default () => 1;").unwrap();
        assert!(is_package_cached(root));
        validate_package_structure(root).unwrap();
    }

    #[test]
    fn registry_integrity_requires_matching_size_and_digest() {
        let bytes = b"fixture";
        let mut metadata = PackageVersion {
            version: "1".into(),
            description: None,
            size: 7,
            checksum: format!("sha256:{:x}", Sha256::digest(bytes)),
        };
        metadata.verify(bytes).unwrap();
        assert!(metadata.verify(b"Fixture").is_err());
        metadata.size = 0;
        assert!(metadata.verify(bytes).is_err());
    }

    #[test]
    fn registry_names_are_single_components() {
        for value in ["", ".", "..", "/tmp", "one/two", "C:", "a\\b"] {
            assert!(validate_component(value).is_err());
        }
        assert!(parse_package_spec("@org/my-package@2.0.0-alpha.10").is_ok());
        assert!(parse_package_spec("@org/group/recipe@1.0.0").is_ok());
        assert!(parse_package_spec("@org/group/../recipe").is_err());
    }

    fn write_package(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("package dir");
        for (name, contents) in files {
            let path = dir.path().join(name);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create parent");
            }
            fs::write(path, contents).expect("write package file");
        }
        dir
    }

    #[test]
    fn package_with_declared_workflows_list_is_valid_and_cached() {
        let package = write_package(&[
            (
                "codemod.yaml",
                "name: demo\nworkflows:\n  - name: main\n    path: workflow.ts\n",
            ),
            ("workflow.ts", "export default {};\n"),
        ]);
        validate_package_structure(package.path()).expect("code-first package is valid");
        assert!(is_package_cached(package.path()));
    }

    #[test]
    fn yaml_package_is_still_valid_and_cached() {
        let package = write_package(&[
            ("codemod.yaml", "name: demo\n"),
            ("workflow.yaml", "version: '1'\n"),
        ]);
        validate_package_structure(package.path()).expect("YAML package is valid");
        assert!(is_package_cached(package.path()));
    }

    #[test]
    fn package_without_any_workflow_is_rejected() {
        let package = write_package(&[("codemod.yaml", "name: demo\n")]);
        let error = validate_package_structure(package.path()).unwrap_err();
        assert!(
            matches!(error, RegistryError::InvalidPackageWorkflow(_)),
            "unexpected error: {error}"
        );
        assert!(!is_package_cached(package.path()));
    }

    #[test]
    fn package_whose_declared_workflow_is_missing_is_rejected() {
        let package = write_package(&[
            (
                "codemod.yaml",
                "name: demo\nworkflows:\n  - name: main\n    path: workflow.ts\n",
            ),
            // A stray workflow.yaml does not stand in for the declared workflow.
            ("workflow.yaml", "version: '1'\n"),
        ]);
        let error = validate_package_structure(package.path()).unwrap_err();
        assert!(error.to_string().contains("workflow.ts"), "{error}");
        assert!(!is_package_cached(package.path()));
    }

    #[test]
    fn package_without_codemod_yaml_is_rejected() {
        let package = write_package(&[("workflow.ts", "export default {};\n")]);
        let error = validate_package_structure(package.path()).unwrap_err();
        assert!(matches!(
            error,
            RegistryError::MissingPackageFile { ref file, .. } if file == "codemod.yaml"
        ));
        assert!(!is_package_cached(package.path()));
    }

    #[tokio::test]
    async fn package_locks_are_shared_while_live_and_pruned_after_use() {
        let cache_dir = tempfile::tempdir().expect("cache dir");
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: "https://example.invalid".to_string(),
                cache_dir: cache_dir.path().to_path_buf(),
            },
            None,
        );

        let shared_path = cache_dir.path().join("shared");
        let first = client.package_lock(&shared_path).await;
        let second = client.package_lock(&shared_path).await;
        assert!(Arc::ptr_eq(&first, &second));
        drop(first);
        drop(second);

        for index in 0..100 {
            let lock = client
                .package_lock(&cache_dir.path().join(format!("package-{index}")))
                .await;
            drop(lock);
        }

        let live = client.package_lock(&cache_dir.path().join("live")).await;
        let locks = client.package_locks.lock().await;
        assert_eq!(locks.len(), 1);
        assert!(locks
            .get(&cache_dir.path().join("live"))
            .and_then(Weak::upgrade)
            .is_some());
        drop(locks);
        drop(live);
    }

    #[test]
    fn parse_package_spec_accepts_builder_tag() {
        let spec = parse_package_spec("@codemod/example@codemod-builder").unwrap();

        assert_eq!(spec.scope.as_deref(), Some("@codemod"));
        assert_eq!(spec.name, "example");
        assert_eq!(spec.version.as_deref(), Some("codemod-builder"));
    }

    #[test]
    fn determine_version_resolves_builder_tag() {
        let spec = PackageSpec {
            scope: Some("@codemod".to_string()),
            name: "example".to_string(),
            version: Some("codemod-builder".to_string()),
        };
        let package_info = package_info_with_dist_tags();

        assert_eq!(
            determine_version(&spec, &package_info).unwrap(),
            "0.0.1-codemod-builder.1"
        );
    }

    #[test]
    fn determine_version_accepts_exact_prerelease() {
        let spec = PackageSpec {
            scope: Some("@codemod".to_string()),
            name: "example".to_string(),
            version: Some("0.0.1-codemod-builder.1".to_string()),
        };
        let package_info = package_info_with_dist_tags();

        assert_eq!(
            determine_version(&spec, &package_info).unwrap(),
            "0.0.1-codemod-builder.1"
        );
    }

    #[test]
    fn determine_version_defaults_to_latest_dist_tag() {
        let spec = PackageSpec {
            scope: Some("@codemod".to_string()),
            name: "example".to_string(),
            version: None,
        };
        let mut package_info = package_info_with_dist_tags();
        package_info.latest_version = Some("0.9.0".to_string());

        assert_eq!(determine_version(&spec, &package_info).unwrap(), "1.0.0");
    }

    #[test]
    fn determine_version_resolves_explicit_latest_from_legacy_projection() {
        let spec = PackageSpec {
            scope: Some("@codemod".to_string()),
            name: "example".to_string(),
            version: Some("latest".to_string()),
        };
        let mut package_info = package_info_with_dist_tags();
        package_info.dist_tags.clear();

        assert_eq!(determine_version(&spec, &package_info).unwrap(), "1.0.0");
    }

    #[test]
    fn determine_version_ignores_stale_latest_dist_tag() {
        let spec = PackageSpec {
            scope: Some("@codemod".to_string()),
            name: "example".to_string(),
            version: None,
        };
        let mut package_info = package_info_with_dist_tags();
        package_info
            .dist_tags
            .insert("latest".to_string(), "2.0.0".to_string());

        assert_eq!(determine_version(&spec, &package_info).unwrap(), "1.0.0");
    }

    #[test]
    fn determine_version_defaults_to_builder_tag_without_latest_release() {
        let spec = PackageSpec {
            scope: Some("@codemod".to_string()),
            name: "example".to_string(),
            version: None,
        };
        let mut package_info = package_info_with_dist_tags();
        package_info.dist_tags.remove("latest");
        package_info.latest_version = None;

        assert_eq!(
            determine_version(&spec, &package_info).unwrap(),
            "0.0.1-codemod-builder.1"
        );
    }

    #[tokio::test]
    async fn resolve_package_downloads_from_resolved_unscoped_package_info_path() {
        assert_resolve_package_downloads_from_resolved_path(
            "alias-package@1.0.0",
            "/api/v1/registry/packages/alias-package",
            "canonical-package",
            None,
            "/api/v1/registry/packages/canonical-package/download/1.0.0",
        )
        .await;
    }

    #[tokio::test]
    async fn resolve_package_downloads_from_resolved_scoped_package_info_path() {
        assert_resolve_package_downloads_from_resolved_path(
            "@alias/alias-package@1.0.0",
            "/api/v1/registry/packages/@alias/alias-package",
            "canonical-package",
            Some("@codemod"),
            "/api/v1/registry/packages/@codemod/canonical-package/download/1.0.0",
        )
        .await;
    }

    #[tokio::test]
    async fn resolve_package_normalizes_resolved_scope_without_at_prefix() {
        assert_resolve_package_downloads_from_resolved_path(
            "@alias/alias-package@1.0.0",
            "/api/v1/registry/packages/@alias/alias-package",
            "canonical-package",
            Some("codemod"),
            "/api/v1/registry/packages/@codemod/canonical-package/download/1.0.0",
        )
        .await;
    }

    #[tokio::test]
    async fn exact_version_package_info_is_singleflight_and_cached() {
        let source = "@codemod/example@1.0.0";
        let info_path = "/api/v1/registry/packages/@codemod/example";
        let download_path = "/api/v1/registry/packages/@codemod/example/download/1.0.0";
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (registry_url, server) = spawn_registry_server(
            info_path.to_string(),
            package_info_response("example", Some("@codemod")),
            download_path.to_string(),
            package_archive(),
            Arc::clone(&requests),
        )
        .await;
        let cache_dir = tempfile::tempdir().expect("cache dir");
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: registry_url.clone(),
                cache_dir: cache_dir.path().to_path_buf(),
            },
            None,
        );

        let (first, second) = tokio::join!(
            client.resolve_package(source, Some(&registry_url), false, None),
            client.resolve_package(source, Some(&registry_url), false, None),
        );
        first.expect("first resolution");
        second.expect("concurrent resolution");
        client
            .resolve_package(source, Some(&registry_url), false, None)
            .await
            .expect("cached resolution");

        let package_info_requests = requests
            .lock()
            .expect("requests lock")
            .iter()
            .filter(|(method, path)| method == "GET" && path == info_path)
            .count();
        assert_eq!(package_info_requests, 1);
        server.abort();
    }

    #[tokio::test]
    async fn moving_version_package_info_is_not_cached() {
        let source = "@codemod/example@latest";
        let info_path = "/api/v1/registry/packages/@codemod/example";
        let download_path = "/api/v1/registry/packages/@codemod/example/download/1.0.0";
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (registry_url, server) = spawn_registry_server(
            info_path.to_string(),
            package_info_response("example", Some("@codemod")),
            download_path.to_string(),
            package_archive(),
            Arc::clone(&requests),
        )
        .await;
        let cache_dir = tempfile::tempdir().expect("cache dir");
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: registry_url.clone(),
                cache_dir: cache_dir.path().to_path_buf(),
            },
            None,
        );

        client
            .resolve_package(source, Some(&registry_url), false, None)
            .await
            .expect("first resolution");
        client
            .resolve_package(source, Some(&registry_url), false, None)
            .await
            .expect("second resolution");

        let package_info_requests = requests
            .lock()
            .expect("requests lock")
            .iter()
            .filter(|(method, path)| method == "GET" && path == info_path)
            .count();
        assert_eq!(package_info_requests, 2);
        server.abort();
    }

    #[tokio::test]
    async fn forced_resolutions_bypass_package_info_cache() {
        let source = "@codemod/example@1.0.0";
        let info_path = "/api/v1/registry/packages/@codemod/example";
        let download_path = "/api/v1/registry/packages/@codemod/example/download/1.0.0";
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (registry_url, server) = spawn_registry_server(
            info_path.to_string(),
            package_info_response("example", Some("@codemod")),
            download_path.to_string(),
            package_archive(),
            Arc::clone(&requests),
        )
        .await;
        let cache_dir = tempfile::tempdir().expect("cache dir");
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: registry_url.clone(),
                cache_dir: cache_dir.path().to_path_buf(),
            },
            None,
        );

        client
            .resolve_package(source, Some(&registry_url), true, None)
            .await
            .expect("first forced resolution");
        client
            .resolve_package(source, Some(&registry_url), true, None)
            .await
            .expect("second forced resolution");

        let package_info_requests = requests
            .lock()
            .expect("requests lock")
            .iter()
            .filter(|(method, path)| method == "GET" && path == info_path)
            .count();
        assert_eq!(package_info_requests, 2);
        server.abort();
    }

    #[tokio::test]
    async fn package_info_cache_stays_bounded() {
        let cache_dir = tempfile::tempdir().expect("cache dir");
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: "https://example.com".to_string(),
                cache_dir: cache_dir.path().to_path_buf(),
            },
            None,
        );

        for index in 0..=PACKAGE_INFO_CACHE_CAPACITY {
            let cell = client
                .package_info_cache_cell(format!("package-{index}"))
                .await;
            cell.set(Arc::new(package_info_with_dist_tags()))
                .expect("cache cell should be empty");
        }

        assert_eq!(
            client.package_info_cache.lock().await.len(),
            PACKAGE_INFO_CACHE_CAPACITY
        );
    }

    const INFO_PATH: &str = "/api/v1/registry/packages/@codemod/example";
    const DOWNLOAD_PATH: &str = "/api/v1/registry/packages/@codemod/example/download/1.0.0";
    const CDN_PATH: &str = "/cdn/example/1.0.0/public.tar.gz?X-Signature=abc";

    struct Route {
        path: &'static str,
        headers: Vec<(&'static str, &'static str)>,
        body: Vec<u8>,
    }

    /// Serves fixed routes the way the registry and CDN do: archives go out
    /// as stored, labelled `Content-Encoding: gzip`. `routes` gets the
    /// server's own URL so an envelope can point back at it. Records request
    /// heads.
    async fn spawn_routes(
        routes: impl FnOnce(&str) -> Vec<Route>,
    ) -> (String, Arc<Mutex<Vec<String>>>, tokio::task::JoinHandle<()>) {
        spawn_flaky(routes, Vec::new()).await
    }

    /// How a request goes wrong before the route answers.
    #[derive(Clone, Copy)]
    enum Fault {
        /// Answer with this status.
        Status(u16),
        /// Close the connection without answering.
        Drop,
        /// Answer 429 with `Retry-After: <seconds>`.
        RateLimited(u64),
        /// Promise a longer body than is sent, then close.
        ShortBody,
    }

    /// [`spawn_routes`], where the first GETs of a path meet its faults,
    /// one per request, in order.
    async fn spawn_flaky(
        routes: impl FnOnce(&str) -> Vec<Route>,
        faults: Vec<(&'static str, Vec<Fault>)>,
    ) -> (String, Arc<Mutex<Vec<String>>>, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}", listener.local_addr().expect("address"));
        let routes = Arc::new(routes(&url));
        let faults = Arc::new(Mutex::new(
            faults
                .into_iter()
                .map(|(path, faults)| (path, std::collections::VecDeque::from(faults)))
                .collect::<HashMap<_, _>>(),
        ));
        let heads = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&heads);
        let handle = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let routes = Arc::clone(&routes);
                let faults = Arc::clone(&faults);
                let heads = Arc::clone(&recorded);
                tokio::spawn(async move {
                    let Some(head) = read_request_head(&mut stream).await else {
                        return;
                    };
                    heads.lock().expect("heads").push(head.clone());
                    let mut line = head.lines().next().unwrap_or_default().split_whitespace();
                    let method = line.next().unwrap_or_default();
                    let path = line.next().unwrap_or_default();
                    // GETs only: a download's HEAD is best effort.
                    let fault = (method == "GET")
                        .then(|| {
                            faults
                                .lock()
                                .expect("faults")
                                .get_mut(path)
                                .and_then(|faults| faults.pop_front())
                        })
                        .flatten();
                    match fault {
                        Some(Fault::Drop) => return,
                        Some(Fault::RateLimited(seconds)) => {
                            let response = format!(
                                "HTTP/1.1 429 Too Many Requests\r\nRetry-After: {seconds}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            );
                            let _ = stream.write_all(response.as_bytes()).await;
                            let _ = stream.shutdown().await;
                            return;
                        }
                        Some(Fault::ShortBody) => {
                            let _ = stream
                                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nabc")
                                .await;
                            let _ = stream.shutdown().await;
                            return;
                        }
                        Some(Fault::Status(status)) => {
                            let body = format!("fault {status}");
                            let response = format!(
                                "HTTP/1.1 {status} Fault\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                                body.len()
                            );
                            let _ = stream.write_all(response.as_bytes()).await;
                            let _ = stream.shutdown().await;
                            return;
                        }
                        None => {}
                    }
                    let response = match routes.iter().find(|route| route.path == path) {
                        Some(route) => {
                            let mut head = format!(
                                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n",
                                route.body.len()
                            );
                            for (name, value) in &route.headers {
                                head.push_str(&format!("{name}: {value}\r\n"));
                            }
                            head.push_str("\r\n");
                            let mut response = head.into_bytes();
                            if method != "HEAD" {
                                response.extend_from_slice(&route.body);
                            }
                            response
                        }
                        None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_vec(),
                    };
                    let _ = stream.write_all(&response).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        (url, heads, handle)
    }

    fn info_route(digest_of: &[u8], size: usize) -> Route {
        Route {
            path: INFO_PATH,
            headers: vec![("Content-Type", "application/json")],
            body: serde_json::json!({
                "id": "pkg_1",
                "name": "example",
                "scope": "@codemod",
                "is_legacy": false,
                "latest_version": "1.0.0",
                "versions": { "1.0.0": {
                    "version": "1.0.0",
                    "description": null,
                    "checksum": format!("{:x}", Sha256::digest(digest_of)),
                    "size": size,
                }}
            })
            .to_string()
            .into_bytes(),
        }
    }

    fn archive_route(path: &'static str, body: Vec<u8>) -> Route {
        Route {
            path,
            headers: vec![
                ("Content-Type", "application/gzip"),
                ("Content-Encoding", "gzip"),
            ],
            body,
        }
    }

    /// The registry's answer for an archive kept behind a signed CDN URL.
    fn envelope_route(registry_url: &str) -> Route {
        Route {
            path: DOWNLOAD_PATH,
            headers: vec![("Content-Type", "application/json")],
            body: serde_json::json!({
                "download_url": format!("{registry_url}{CDN_PATH}"),
                "expires_at": "2099-01-01T00:00:00Z",
            })
            .to_string()
            .into_bytes(),
        }
    }

    fn package_routes(url: &str, signed_url: bool, served: Vec<u8>) -> Vec<Route> {
        if signed_url {
            vec![envelope_route(url), archive_route(CDN_PATH, served)]
        } else {
            vec![archive_route(DOWNLOAD_PATH, served)]
        }
    }

    struct TestAuth;
    impl AuthProvider for TestAuth {
        fn get_auth_for_registry(&self, _: &str) -> Result<Option<RegistryAuth>> {
            Ok(Some(RegistryAuth {
                tokens: AuthTokens {
                    access_token: "registry-token".into(),
                    refresh_token: None,
                },
            }))
        }
    }

    async fn resolve_from(registry_url: &str, cache_dir: &Path) -> Result<ResolvedPackage> {
        RegistryClient::new(
            RegistryConfig {
                default_registry: registry_url.to_string(),
                cache_dir: cache_dir.to_path_buf(),
            },
            Some(Arc::new(TestAuth)),
        )
        .resolve_package("@codemod/example@1.0.0", Some(registry_url), false, None)
        .await
    }

    fn cached_files(cache_dir: &Path) -> Vec<PathBuf> {
        walkdir::WalkDir::new(cache_dir)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| entry.into_path())
            .collect()
    }

    #[tokio::test]
    async fn archives_served_with_content_encoding_gzip_are_verified_as_stored() {
        let archive = package_archive();
        for signed_url in [false, true] {
            let (url, heads, server) = spawn_routes(|url| {
                let mut routes = vec![info_route(&archive, archive.len())];
                routes.extend(package_routes(url, signed_url, archive.clone()));
                routes
            })
            .await;
            let cache = tempfile::tempdir().unwrap();

            let resolved = resolve_from(&url, cache.path())
                .await
                .unwrap_or_else(|error| panic!("signed url {signed_url}: {error:?}"));

            assert!(resolved.package_dir.join("workflow.yaml").is_file());
            let archive_path = if signed_url { CDN_PATH } else { DOWNLOAD_PATH };
            let heads = heads.lock().unwrap();
            let request = heads
                .iter()
                .find(|head| head.starts_with(&format!("GET {archive_path} ")))
                .expect("archive request")
                .to_ascii_lowercase();
            assert!(!request.contains("accept-encoding"), "{request}");
            if signed_url {
                assert!(!request.contains("authorization"), "{request}");
            }
            server.abort();
        }
    }

    #[tokio::test]
    async fn an_unreachable_download_host_is_reported_with_its_cause_not_as_http_500() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let unreachable = format!("http://{}", closed.local_addr().unwrap());
        drop(closed);
        let archive = package_archive();
        let (url, _, server) = spawn_routes(|_| {
            vec![
                info_route(&archive, archive.len()),
                envelope_route(&unreachable),
            ]
        })
        .await;
        let cache = tempfile::tempdir().unwrap();

        let error = resolve_from(&url, cache.path()).await.unwrap_err();

        let RegistryError::DownloadRequestFailed { message } = &error else {
            panic!("unexpected error: {error:?}");
        };
        assert!(message.contains(&unreachable), "{message}");
        assert!(message.contains("tcp connect error"), "{message}");
        assert!(!error.to_string().contains("500"), "{error}");
        server.abort();
    }

    fn requests_to(heads: &Mutex<Vec<String>>, path: &str) -> usize {
        let line = format!("GET {path} ");
        heads
            .lock()
            .unwrap()
            .iter()
            .filter(|head| head.starts_with(&line))
            .count()
    }

    #[tokio::test]
    async fn package_info_is_fetched_again_after_a_5xx_or_a_dropped_connection() {
        for fault in [Fault::Status(503), Fault::Drop] {
            let archive = package_archive();
            let (url, heads, server) = spawn_flaky(
                |url| {
                    let mut routes = vec![info_route(&archive, archive.len())];
                    routes.extend(package_routes(url, false, archive.clone()));
                    routes
                },
                vec![(INFO_PATH, vec![fault])],
            )
            .await;
            let cache = tempfile::tempdir().unwrap();

            resolve_from(&url, cache.path()).await.expect("resolution");

            assert_eq!(requests_to(&heads, INFO_PATH), 2);
            server.abort();
        }
    }

    #[tokio::test]
    async fn a_package_download_is_tried_again_after_a_5xx_or_a_dropped_connection() {
        for fault in [Fault::Status(502), Fault::Drop] {
            let archive = package_archive();
            let (url, heads, server) = spawn_flaky(
                |url| {
                    let mut routes = vec![info_route(&archive, archive.len())];
                    routes.extend(package_routes(url, true, archive.clone()));
                    routes
                },
                vec![(DOWNLOAD_PATH, vec![fault]), (CDN_PATH, vec![fault])],
            )
            .await;
            let cache = tempfile::tempdir().unwrap();

            resolve_from(&url, cache.path()).await.expect("resolution");

            assert_eq!(requests_to(&heads, DOWNLOAD_PATH), 2);
            assert_eq!(requests_to(&heads, CDN_PATH), 2);
            server.abort();
        }
    }

    #[tokio::test]
    async fn a_4xx_is_never_retried() {
        let archive = package_archive();
        let (url, heads, server) = spawn_flaky(
            |url| {
                let mut routes = vec![info_route(&archive, archive.len())];
                routes.extend(package_routes(url, false, archive.clone()));
                routes
            },
            vec![
                (INFO_PATH, vec![Fault::Status(401)]),
                (DOWNLOAD_PATH, vec![Fault::Status(400)]),
            ],
        )
        .await;
        let cache = tempfile::tempdir().unwrap();

        let error = resolve_from(&url, cache.path()).await.unwrap_err();
        let message = error.to_string();
        assert!(
            matches!(
                error,
                RegistryError::FetchPackageInfoFailed {
                    status: 401,
                    attempts: 1,
                    ..
                }
            ),
            "{error:?}"
        );
        assert!(
            message.contains(&format!("{url}{INFO_PATH}"))
                && message.contains("HTTP 401, 1 attempt)"),
            "{message}"
        );
        assert_eq!(requests_to(&heads, INFO_PATH), 1);

        let error = resolve_from(&url, cache.path()).await.unwrap_err();
        assert!(
            matches!(
                error,
                RegistryError::DownloadFailed {
                    status: 400,
                    attempts: 1,
                    ..
                }
            ),
            "{error:?}"
        );
        assert_eq!(requests_to(&heads, DOWNLOAD_PATH), 1);
        server.abort();
    }

    #[tokio::test]
    async fn a_429_is_retried_after_its_retry_after() {
        let archive = package_archive();
        let (url, heads, server) = spawn_flaky(
            |url| {
                let mut routes = vec![info_route(&archive, archive.len())];
                routes.extend(package_routes(url, false, archive.clone()));
                routes
            },
            vec![(INFO_PATH, vec![Fault::RateLimited(1)])],
        )
        .await;
        let cache = tempfile::tempdir().unwrap();

        let started = std::time::Instant::now();
        resolve_from(&url, cache.path()).await.expect("resolution");

        assert_eq!(requests_to(&heads, INFO_PATH), 2);
        assert!(
            started.elapsed() >= Duration::from_secs(1),
            "{:?}",
            started.elapsed()
        );
        server.abort();
    }

    #[test]
    fn retry_delays_have_jitter_and_honor_a_capped_retry_after() {
        for (retry, &base) in RETRY_DELAYS.iter().enumerate() {
            let delay = retry_delay(retry, None);
            assert!(delay >= base && delay <= base + base / 4, "{delay:?}");
            assert_eq!(
                retry_delay(retry, Some(Duration::from_secs(5))),
                Duration::from_secs(5)
            );
            assert_eq!(
                retry_delay(retry, Some(Duration::from_secs(3600))),
                MAX_RETRY_AFTER
            );
        }
    }

    #[tokio::test]
    async fn a_body_cut_short_is_not_called_a_connection_error() {
        let archive = package_archive();
        let (url, heads, server) = spawn_flaky(
            |_| vec![info_route(&archive, archive.len())],
            vec![(INFO_PATH, vec![Fault::ShortBody; 4])],
        )
        .await;
        let cache = tempfile::tempdir().unwrap();

        let message = resolve_from(&url, cache.path())
            .await
            .unwrap_err()
            .to_string();

        assert!(
            message.contains("(4 attempts): reading the answer failed"),
            "{message}"
        );
        assert!(!message.contains("connection error"), "{message}");
        assert_eq!(requests_to(&heads, INFO_PATH), 4);
        server.abort();
    }

    #[tokio::test]
    async fn a_server_that_never_answers_times_out_and_is_retried() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let accepted = Arc::new(Mutex::new(0usize));
        let count = Arc::clone(&accepted);
        let server = tokio::spawn(async move {
            let mut open = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                *count.lock().unwrap() += 1;
                // Hold the connection open and never answer.
                open.push(stream);
            }
        });
        let cache = tempfile::tempdir().unwrap();
        let client = RegistryClient::with_timeouts(
            RegistryConfig {
                default_registry: url.clone(),
                cache_dir: cache.path().to_path_buf(),
            },
            None,
            Timeouts {
                connect: Duration::from_millis(200),
                read: Duration::from_millis(200),
            },
        );

        let error = tokio::time::timeout(
            Duration::from_secs(20),
            client.download_from_url(&url, None, None, None),
        )
        .await
        .expect("the request gives up instead of hanging")
        .unwrap_err()
        .to_string();

        assert!(error.contains("(4 attempts): timed out"), "{error}");
        // The HEAD, then four GETs.
        assert_eq!(*accepted.lock().unwrap(), 5);
        server.abort();
    }

    #[tokio::test]
    async fn the_size_from_the_head_request_is_used_for_progress() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}/file", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                tokio::spawn(async move {
                    let Some(head) = read_request_head(&mut stream).await else {
                        return;
                    };
                    // A chunked GET has no Content-Length, as CDNs and
                    // proxies often answer; only the HEAD knows the size.
                    let response: &[u8] = if head.starts_with("HEAD ") {
                        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\n"
                    } else {
                        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n5\r\nhello\r\n0\r\n\r\n"
                    };
                    let _ = stream.write_all(response).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        let cache = tempfile::tempdir().unwrap();
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: url.clone(),
                cache_dir: cache.path().to_path_buf(),
            },
            None,
        );
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&seen);
        let progress: ProgressBarCallback = Arc::new(Box::new(move |done, total| {
            record.lock().unwrap().push((done, total));
        }));
        let body = client
            .download_from_url(&url, None, None, Some(progress))
            .await
            .expect("download");
        assert_eq!(&body[..], b"hello");
        assert_eq!(*seen.lock().unwrap(), vec![(5, 5)]);
        server.abort();
    }

    #[tokio::test]
    async fn the_last_error_names_the_url_the_status_and_the_attempts() {
        let archive = package_archive();
        let (url, heads, server) = spawn_flaky(
            |_| vec![info_route(&archive, archive.len())],
            vec![(INFO_PATH, vec![Fault::Status(500); 4])],
        )
        .await;
        let cache = tempfile::tempdir().unwrap();

        let message = resolve_from(&url, cache.path())
            .await
            .unwrap_err()
            .to_string();

        assert!(
            message.contains(&format!("{url}{INFO_PATH}"))
                && message.contains("HTTP 500, 4 attempts)"),
            "{message}"
        );
        assert_eq!(requests_to(&heads, INFO_PATH), 4);
        server.abort();
    }

    #[tokio::test]
    async fn an_unreachable_registry_is_named_with_the_error_kind_and_attempts() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let unreachable = format!("http://{}", closed.local_addr().unwrap());
        drop(closed);
        let cache = tempfile::tempdir().unwrap();

        let error = resolve_from(&unreachable, cache.path()).await.unwrap_err();

        let message = error.to_string();
        assert!(
            matches!(error, RegistryError::RequestFailed { attempts: 4, .. }),
            "{error:?}"
        );
        assert!(
            message.contains(&format!(
                "GET {unreachable}{INFO_PATH} failed (4 attempts): connection failed"
            )),
            "{message}"
        );
    }

    #[tokio::test]
    async fn a_failed_cdn_download_does_not_show_the_signed_query() {
        let archive = package_archive();
        let (url, _, server) = spawn_flaky(
            |url| {
                let mut routes = vec![info_route(&archive, archive.len())];
                routes.extend(package_routes(url, true, archive.clone()));
                routes
            },
            vec![(CDN_PATH, vec![Fault::Status(503); 4])],
        )
        .await;
        let cache = tempfile::tempdir().unwrap();

        let message = resolve_from(&url, cache.path())
            .await
            .unwrap_err()
            .to_string();

        assert!(
            message.contains("/cdn/example/1.0.0/public.tar.gz (HTTP 503, 4 attempts)"),
            "{message}"
        );
        assert!(!message.contains("X-Signature"), "{message}");
        server.abort();
    }

    #[tokio::test]
    async fn every_registry_request_names_the_cli_version() {
        let archive = package_archive();
        let (url, heads, server) = spawn_routes(|url| {
            let mut routes = vec![info_route(&archive, archive.len())];
            routes.extend(package_routes(url, true, archive.clone()));
            routes
        })
        .await;
        let cache = tempfile::tempdir().unwrap();

        resolve_from(&url, cache.path()).await.expect("resolution");
        // The CLI's other registry requests (search, login, reports) use
        // the same builder.
        let _ = registry_http_client()
            .build()
            .unwrap()
            .get(format!("{url}/api/v1/registry/search"))
            .send()
            .await;

        let expected = format!("user-agent: codemod-cli/{}", env!("CARGO_PKG_VERSION"));
        let heads = heads.lock().unwrap();
        assert!(heads
            .iter()
            .any(|head| head.starts_with("GET /api/v1/registry/search ")));
        for head in heads.iter() {
            assert!(head.to_ascii_lowercase().contains(&expected), "{head}");
        }
        server.abort();
    }

    #[tokio::test]
    async fn archives_that_differ_from_the_advertised_digest_or_size_are_refused_before_caching() {
        let good = package_archive();
        let mut same_length = good.clone();
        *same_length.last_mut().unwrap() ^= 0xff;
        let cases = [
            ("different bytes", same_length, good.len()),
            ("wrong size", good.clone(), good.len() + 1),
        ];
        for signed_url in [false, true] {
            for (case, served, advertised_size) in &cases {
                let (url, _, server) = spawn_routes(|url| {
                    let mut routes = vec![info_route(&good, *advertised_size)];
                    routes.extend(package_routes(url, signed_url, served.clone()));
                    routes
                })
                .await;
                let cache = tempfile::tempdir().unwrap();

                let result = resolve_from(&url, cache.path()).await;

                assert!(
                    matches!(result, Err(RegistryError::Integrity)),
                    "{case}, signed url {signed_url}: {result:?}"
                );
                assert_eq!(
                    cached_files(cache.path()),
                    Vec::<PathBuf>::new(),
                    "{case}, signed url {signed_url}"
                );
                server.abort();
            }
        }
    }

    const UNSCOPED_INFO_PATH: &str = "/api/v1/registry/packages/example";
    const UNSCOPED_DOWNLOAD_PATH: &str = "/api/v1/registry/packages/example/download/1.0.0";
    const OTHER_INFO_PATH: &str = "/api/v1/registry/packages/@other/example";
    const OTHER_DOWNLOAD_PATH: &str = "/api/v1/registry/packages/@other/example/download/1.0.0";

    /// A registry holding `example` under each of `scopes` (`None` for the
    /// unscoped package).
    async fn registry_with(
        scopes: &[Option<&'static str>],
    ) -> (String, Arc<Mutex<Vec<String>>>, tokio::task::JoinHandle<()>) {
        let scopes = scopes.to_vec();
        spawn_routes(move |_| {
            let mut routes = Vec::new();
            for scope in scopes {
                let (info, download) = match scope {
                    Some("@codemod") => (INFO_PATH, DOWNLOAD_PATH),
                    Some("@other") => (OTHER_INFO_PATH, OTHER_DOWNLOAD_PATH),
                    None => (UNSCOPED_INFO_PATH, UNSCOPED_DOWNLOAD_PATH),
                    Some(other) => panic!("no fixture for {other}"),
                };
                routes.push(Route {
                    path: info,
                    headers: vec![("Content-Type", "application/json")],
                    body: package_info_response("example", scope).into_bytes(),
                });
                routes.push(archive_route(download, package_archive()));
            }
            routes
        })
        .await
    }

    /// The URL of a loopback registry makes it a custom registry: no
    /// official-scope probe, as in normal use.
    async fn resolve_source(registry_url: &str, source: &str) -> Result<ResolvedPackage> {
        resolve_source_with_official_probe(registry_url, source, false).await
    }

    /// A loopback registry standing in for the public registry: the official
    /// scope probe is forced, so these tests never contact app.codemod.com.
    /// URL classification itself is covered by
    /// `only_the_public_registry_url_owns_the_official_scope`.
    async fn resolve_public_source(registry_url: &str, source: &str) -> Result<ResolvedPackage> {
        resolve_source_with_official_probe(registry_url, source, true).await
    }

    async fn resolve_source_with_official_probe(
        registry_url: &str,
        source: &str,
        probe_official_scope: bool,
    ) -> Result<ResolvedPackage> {
        let cache = tempfile::tempdir().unwrap();
        RegistryClient::new(
            RegistryConfig {
                default_registry: registry_url.to_string(),
                cache_dir: cache.path().to_path_buf(),
            },
            None,
        )
        .resolve_package_with_official_probe(
            source,
            Some(registry_url),
            false,
            None,
            probe_official_scope,
        )
        .await
    }

    fn info_requests(heads: &Mutex<Vec<String>>) -> Vec<String> {
        heads
            .lock()
            .unwrap()
            .iter()
            .filter_map(|head| {
                let path = head.strip_prefix("GET ")?.split_whitespace().next()?;
                (!path.contains("/download/")).then(|| path.to_string())
            })
            .collect()
    }

    #[tokio::test]
    async fn custom_registry_bare_name_does_not_probe_the_official_scope() {
        // A loopback URL is a custom registry: its scopes are its own, so a
        // bare name is looked up as written even if an @codemod package of
        // that name exists there.
        let (url, heads, server) = registry_with(&[Some("@codemod"), None]).await;

        let resolved = resolve_source(&url, "example").await.unwrap();

        assert_eq!(format_package_spec(&resolved.spec), "example");
        assert_eq!(info_requests(&heads), vec![UNSCOPED_INFO_PATH.to_string()]);
        server.abort();
    }

    /// Routes for `example` under every scope the matrix uses, so a test can
    /// see exactly which paths a resolution asked for.
    fn all_scopes_routes(_: &str) -> Vec<Route> {
        [
            (Some("@codemod"), INFO_PATH, DOWNLOAD_PATH),
            (None, UNSCOPED_INFO_PATH, UNSCOPED_DOWNLOAD_PATH),
            (Some("@other"), OTHER_INFO_PATH, OTHER_DOWNLOAD_PATH),
        ]
        .into_iter()
        .flat_map(|(scope, info, download)| {
            [
                Route {
                    path: info,
                    headers: vec![("Content-Type", "application/json")],
                    body: package_info_response("example", scope).into_bytes(),
                },
                archive_route(download, package_archive()),
            ]
        })
        .collect()
    }

    // Registry lookup matrix, public vs custom. Both are exercised on
    // loopback servers; the public rows force the official-scope probe, since
    // a loopback URL alone classifies as a custom registry.
    //
    // | official @codemod probe answer | public result | unscoped tried? |
    // | --- | --- | --- |
    // | 200 | official package (+ one short shadow check) | note only |
    // | 404 | unscoped package | yes (the only allowed fallback) |
    // | 401 | FetchPackageInfoFailed, 1 attempt | no |
    // | 403 | AccessDenied | no |
    // | 429 | FetchPackageInfoFailed, 4 attempts | no |
    // | 5xx | FetchPackageInfoFailed, 4 attempts | no |
    // | timeout | RequestFailed, 4 attempts | no |
    // | offline / dropped connection | RequestFailed, 4 attempts | no |
    //
    // Scoped (@codemod/x, @other/x) and @/x forms are looked up as written on
    // both registries: no probe decision, and a failure on their own path is
    // final. On a custom registry none of the rows above reach the official
    // path at all; a stalled unscoped path also never falls back to it.

    #[test]
    fn only_the_public_registry_url_owns_the_official_scope() {
        for public in [
            "https://app.codemod.com",
            "https://app.codemod.com/",
            "https://APP.CODEMOD.COM",
            "https://app.codemod.com:443",
            "https://token@app.codemod.com",
        ] {
            assert!(is_public_registry(public), "{public}");
        }
        for custom in [
            "http://app.codemod.com",
            "https://app.codemod.com:8443",
            "https://app.codemod.com/enterprise",
            "https://app.codemod.com?tenant=acme",
            "https://app.codemod.com.evil.com",
            "https://registry.example.com",
            "http://127.0.0.1:1234",
            "",
            "not a url",
        ] {
            assert!(!is_public_registry(custom), "{custom}");
        }
    }

    #[tokio::test]
    async fn public_registry_official_probe_is_fail_closed() {
        #[derive(Clone, Copy)]
        enum Expected {
            Unscoped,
            Status(u16, u32),
            AccessDenied,
            RequestFailed(u32),
        }
        let cases: Vec<(&str, Vec<Fault>, Expected)> = vec![
            ("401", vec![Fault::Status(401)], Expected::Status(401, 1)),
            ("403", vec![Fault::Status(403)], Expected::AccessDenied),
            ("404", vec![Fault::Status(404)], Expected::Unscoped),
            (
                "429",
                vec![Fault::RateLimited(0); 4],
                Expected::Status(429, 4),
            ),
            ("5xx", vec![Fault::Status(503); 4], Expected::Status(503, 4)),
            ("offline", vec![Fault::Drop; 4], Expected::RequestFailed(4)),
        ];

        for (case, faults, expected) in cases {
            let attempts = faults.len() as u32;
            let (url, heads, server) =
                spawn_flaky(all_scopes_routes, vec![(INFO_PATH, faults)]).await;

            let result = resolve_public_source(&url, "example").await;
            match expected {
                Expected::Unscoped => {
                    let resolved = result.unwrap_or_else(|error| panic!("{case}: {error:?}"));
                    assert_eq!(format_package_spec(&resolved.spec), "example", "{case}");
                }
                expected => {
                    let error = result.unwrap_err();
                    match expected {
                        Expected::Status(status, attempts) => assert!(
                            matches!(
                                &error,
                                RegistryError::FetchPackageInfoFailed {
                                    status: seen,
                                    attempts: count,
                                    ..
                                } if *seen == status && *count == attempts
                            ),
                            "{case}: {error:?}"
                        ),
                        Expected::AccessDenied => assert!(
                            matches!(&error, RegistryError::AccessDenied { .. }),
                            "{case}: {error:?}"
                        ),
                        Expected::RequestFailed(attempts) => assert!(
                            matches!(
                                &error,
                                RegistryError::RequestFailed {
                                    attempts: count,
                                    ..
                                } if *count == attempts
                            ),
                            "{case}: {error:?}"
                        ),
                        Expected::Unscoped => unreachable!(),
                    }
                    assert!(
                        !info_requests(&heads).contains(&UNSCOPED_INFO_PATH.to_string()),
                        "{case}: a failed official probe fell through to the unscoped package"
                    );
                }
            }
            assert_eq!(
                info_requests(&heads)
                    .iter()
                    .filter(|path| *path == INFO_PATH)
                    .count() as u32,
                attempts,
                "{case}: official probe attempts"
            );
            server.abort();
        }
    }

    #[tokio::test]
    async fn public_registry_official_probe_timeout_never_falls_back() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}", listener.local_addr().unwrap());
        let accepted = Arc::new(Mutex::new(0usize));
        let count = Arc::clone(&accepted);
        let server = tokio::spawn(async move {
            let mut open = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                *count.lock().unwrap() += 1;
                // Hold the connection open and never answer.
                open.push(stream);
            }
        });
        let cache = tempfile::tempdir().unwrap();
        let client = RegistryClient::with_timeouts(
            RegistryConfig {
                default_registry: url.clone(),
                cache_dir: cache.path().to_path_buf(),
            },
            None,
            Timeouts {
                connect: Duration::from_millis(200),
                read: Duration::from_millis(200),
            },
        );

        let error = tokio::time::timeout(
            Duration::from_secs(20),
            client.resolve_package_with_official_probe("example", Some(&url), false, None, true),
        )
        .await
        .expect("the request gives up instead of hanging")
        .unwrap_err();

        assert!(
            matches!(&error, RegistryError::RequestFailed { attempts: 4, .. }),
            "{error:?}"
        );
        // Four official attempts, and no fifth connection for an unscoped
        // lookup: the timeout stays fail-closed.
        assert_eq!(*accepted.lock().unwrap(), 4);
        server.abort();
    }

    #[tokio::test]
    async fn custom_registry_bare_name_ignores_every_official_probe_failure() {
        for (case, fault) in [
            ("401", Fault::Status(401)),
            ("403", Fault::Status(403)),
            ("404", Fault::Status(404)),
            ("429", Fault::RateLimited(0)),
            ("5xx", Fault::Status(503)),
            ("offline", Fault::Drop),
        ] {
            let (url, heads, server) =
                spawn_flaky(all_scopes_routes, vec![(INFO_PATH, vec![fault; 4])]).await;

            let resolved = resolve_source(&url, "example")
                .await
                .unwrap_or_else(|error| panic!("{case}: {error:?}"));

            assert_eq!(format_package_spec(&resolved.spec), "example", "{case}");
            assert_eq!(
                info_requests(&heads),
                vec![UNSCOPED_INFO_PATH.to_string()],
                "{case}"
            );
            server.abort();
        }
    }

    #[tokio::test]
    async fn custom_registry_unscoped_timeout_never_falls_back_to_the_official_scope() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}", listener.local_addr().unwrap());
        let accepted = Arc::new(Mutex::new(0usize));
        let count = Arc::clone(&accepted);
        let server = tokio::spawn(async move {
            let mut open = Vec::new();
            while let Ok((stream, _)) = listener.accept().await {
                *count.lock().unwrap() += 1;
                open.push(stream);
            }
        });
        let cache = tempfile::tempdir().unwrap();
        let client = RegistryClient::with_timeouts(
            RegistryConfig {
                default_registry: url.clone(),
                cache_dir: cache.path().to_path_buf(),
            },
            None,
            Timeouts {
                connect: Duration::from_millis(200),
                read: Duration::from_millis(200),
            },
        );

        let error = tokio::time::timeout(
            Duration::from_secs(20),
            client.resolve_package_with_official_probe("example", Some(&url), false, None, false),
        )
        .await
        .expect("the request gives up instead of hanging")
        .unwrap_err();

        assert!(
            matches!(&error, RegistryError::RequestFailed { attempts: 4, .. }),
            "{error:?}"
        );
        // Only the unscoped path was retried: no official probe as a fallback.
        assert_eq!(*accepted.lock().unwrap(), 4);
        server.abort();
    }

    #[tokio::test]
    async fn scoped_and_at_slash_forms_resolve_as_written_on_both_registries() {
        for public in [false, true] {
            let (url, heads, server) = spawn_routes(all_scopes_routes).await;
            for (source, path, spec) in [
                ("@codemod/example", INFO_PATH, "@codemod/example"),
                ("@other/example", OTHER_INFO_PATH, "@other/example"),
                ("@/example", UNSCOPED_INFO_PATH, "example"),
            ] {
                let before = info_requests(&heads).len();
                let resolved = resolve_source_with_official_probe(&url, source, public)
                    .await
                    .unwrap();

                assert_eq!(
                    format_package_spec(&resolved.spec),
                    spec,
                    "{public} {source}"
                );
                assert!(!resolved.shadows_unscoped, "{public} {source}");
                assert_eq!(
                    &info_requests(&heads)[before..],
                    &[path.to_string()],
                    "{public} {source}"
                );
            }
            server.abort();
        }
    }

    #[tokio::test]
    async fn scoped_and_at_slash_errors_never_fall_through_on_either_registry() {
        for public in [false, true] {
            for (source, path) in [
                ("@codemod/example", INFO_PATH),
                ("@other/example", OTHER_INFO_PATH),
                ("@/example", UNSCOPED_INFO_PATH),
            ] {
                let (url, heads, server) =
                    spawn_flaky(all_scopes_routes, vec![(path, vec![Fault::Status(401)])]).await;

                let error = resolve_source_with_official_probe(&url, source, public)
                    .await
                    .unwrap_err();

                assert!(
                    matches!(
                        &error,
                        RegistryError::FetchPackageInfoFailed {
                            status: 401,
                            attempts: 1,
                            ..
                        }
                    ),
                    "{public} {source}: {error:?}"
                );
                assert_eq!(
                    info_requests(&heads),
                    vec![path.to_string()],
                    "{public} {source}"
                );
                server.abort();
            }
        }
    }

    #[tokio::test]
    async fn bare_name_resolves_to_the_official_scope_first() {
        // An unscoped `example` exists too: the official one still wins.
        let (url, heads, server) = registry_with(&[Some("@codemod"), None]).await;

        let resolved = resolve_public_source(&url, "example@1.0.0").await.unwrap();

        assert_eq!(resolved.spec.scope.as_deref(), Some("@codemod"));
        assert_eq!(
            format_package_spec(&resolved.spec),
            "@codemod/example@1.0.0"
        );
        assert_eq!(
            display_package_spec(&resolved.spec, Some(PUBLIC_REGISTRY_URL)),
            "example@1.0.0"
        );
        assert_eq!(
            resolved.registry_metadata.unwrap().package_web_path,
            "@codemod/example"
        );
        // The unscoped one is looked up too, so the run can say which ran.
        assert!(resolved.shadows_unscoped);
        assert_eq!(
            shadow_notice(&resolved.spec),
            "example is @codemod/example; an unscoped example exists too, run it as @/example"
        );
        assert_eq!(
            info_requests(&heads),
            vec![INFO_PATH.to_string(), UNSCOPED_INFO_PATH.to_string()]
        );
        server.abort();
    }

    #[tokio::test]
    async fn a_throttled_shadow_check_does_not_hold_the_official_package() {
        // The unscoped lookup only adds a note: a 429 with a long
        // Retry-After is one try, not four waits.
        let (url, heads, server) = spawn_flaky(
            |_| {
                [(Some("@codemod"), INFO_PATH, DOWNLOAD_PATH)]
                    .into_iter()
                    .flat_map(|(scope, info, download)| {
                        [
                            Route {
                                path: info,
                                headers: vec![("Content-Type", "application/json")],
                                body: package_info_response("example", scope).into_bytes(),
                            },
                            archive_route(download, package_archive()),
                        ]
                    })
                    .collect()
            },
            vec![(UNSCOPED_INFO_PATH, vec![Fault::RateLimited(30); 4])],
        )
        .await;

        let started = std::time::Instant::now();
        let resolved = resolve_public_source(&url, "example").await.unwrap();

        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(format_package_spec(&resolved.spec), "@codemod/example");
        assert!(!resolved.shadows_unscoped);
        assert_eq!(
            info_requests(&heads)
                .iter()
                .filter(|path| *path == UNSCOPED_INFO_PATH)
                .count(),
            1
        );
        server.abort();
    }

    #[tokio::test]
    async fn bare_name_with_only_the_official_package_shadows_nothing() {
        let (url, heads, server) = registry_with(&[Some("@codemod")]).await;

        let resolved = resolve_public_source(&url, "example").await.unwrap();

        assert_eq!(format_package_spec(&resolved.spec), "@codemod/example");
        assert!(!resolved.shadows_unscoped);
        assert_eq!(
            info_requests(&heads),
            vec![INFO_PATH.to_string(), UNSCOPED_INFO_PATH.to_string()]
        );
        server.abort();
    }

    #[tokio::test]
    async fn at_slash_names_the_unscoped_package_without_the_official_lookup() {
        let (url, heads, server) = registry_with(&[Some("@codemod"), None]).await;

        let resolved = resolve_source(&url, "@/example@1.0.0").await.unwrap();

        assert_eq!(resolved.spec.scope, None);
        assert_eq!(format_package_spec(&resolved.spec), "example@1.0.0");
        assert!(!resolved.shadows_unscoped);
        assert_eq!(
            resolved.registry_metadata.unwrap().package_web_path,
            "example"
        );
        assert_eq!(info_requests(&heads), vec![UNSCOPED_INFO_PATH.to_string()]);

        // Only the unscoped package: still found, never the official one.
        let missing = resolve_source(&url, "@/nothing").await.unwrap_err();
        assert!(
            matches!(&missing, RegistryError::PackageNotFound { package } if package == "@/nothing"),
            "{missing:?}"
        );
        server.abort();
    }

    #[test]
    fn at_slash_takes_no_scope() {
        assert!(matches!(
            parse_requested_package("@/@acme/example"),
            Err(RegistryError::InvalidScopedPackageName { .. })
        ));
        let (spec, explicit) = parse_requested_package("@/example@2.0.0").unwrap();
        assert!(explicit);
        assert_eq!(format_package_spec(&spec), "example@2.0.0");
        let (spec, explicit) = parse_requested_package("example").unwrap();
        assert!(!explicit);
        assert_eq!(spec.scope, None);
    }

    #[tokio::test]
    async fn a_version_missing_from_a_shadowing_official_package_names_the_unscoped_spelling() {
        let (url, _, server) = registry_with(&[Some("@codemod"), None]).await;

        let error = resolve_public_source(&url, "example@9.9.9")
            .await
            .unwrap_err();

        assert!(
            matches!(&error, RegistryError::VersionNotFound { package, .. }
                if package.contains("@codemod/example") && package.contains("@/example@9.9.9")),
            "{error:?}"
        );
        server.abort();
    }

    #[tokio::test]
    async fn bare_name_falls_back_to_the_unscoped_package() {
        let (url, heads, server) = registry_with(&[None]).await;

        let resolved = resolve_public_source(&url, "example").await.unwrap();

        assert_eq!(resolved.spec.scope, None);
        assert!(!resolved.shadows_unscoped);
        assert_eq!(resolved.version, "1.0.0");
        assert_eq!(
            resolved.registry_metadata.unwrap().package_web_path,
            "example"
        );
        assert_eq!(
            info_requests(&heads),
            vec![INFO_PATH.to_string(), UNSCOPED_INFO_PATH.to_string()]
        );
        server.abort();
    }

    #[tokio::test]
    async fn bare_name_found_nowhere_is_not_found() {
        let (url, _, server) = registry_with(&[]).await;

        let error = resolve_public_source(&url, "example").await.unwrap_err();

        assert!(
            matches!(&error, RegistryError::PackageNotFound { package } if package == "@/example"),
            "{error:?}"
        );
        server.abort();
    }

    #[tokio::test]
    async fn scoped_names_are_looked_up_as_written() {
        let (url, heads, server) = registry_with(&[Some("@codemod"), Some("@other"), None]).await;

        let official = resolve_source(&url, "@codemod/example").await.unwrap();
        assert_eq!(format_package_spec(&official.spec), "@codemod/example");
        let other = resolve_source(&url, "@other/example").await.unwrap();
        assert_eq!(format_package_spec(&other.spec), "@other/example");
        assert_eq!(
            display_package_spec(&other.spec, Some(&url)),
            "@other/example"
        );

        assert_eq!(
            info_requests(&heads),
            vec![INFO_PATH.to_string(), OTHER_INFO_PATH.to_string()]
        );
        server.abort();
    }

    #[tokio::test]
    async fn local_paths_never_reach_the_registry() {
        let (url, heads, server) = registry_with(&[Some("@codemod"), None]).await;
        let package = write_package(&[
            ("codemod.yaml", "name: example\n"),
            ("workflow.yaml", "version: '1'\n"),
        ]);

        let absolute = package.path().to_str().unwrap();
        let resolved = resolve_source(&url, absolute).await.unwrap();
        assert!(resolved.registry_metadata.is_none());
        assert_eq!(resolved.package_dir, package.path());
        for missing in ["./example", "../example", "/example-does-not-exist"] {
            let error = resolve_source(&url, missing).await.unwrap_err();
            assert!(
                matches!(error, RegistryError::LocalPackageNotFound { .. }),
                "{missing}: {error:?}"
            );
        }

        assert!(heads.lock().unwrap().is_empty(), "{:?}", heads.lock());
        server.abort();
    }

    #[test]
    fn display_names_drop_only_the_official_scope() {
        for (typed, shown) in [
            ("@codemod/pqc-audit", "pqc-audit"),
            ("@codemod/pqc-audit@2.0.1", "pqc-audit@2.0.1"),
            ("pqc-audit", "@/pqc-audit"),
            ("@/pqc-audit", "@/pqc-audit"),
            ("@acme/pqc-audit", "@acme/pqc-audit"),
            ("./pqc-audit", "./pqc-audit"),
        ] {
            assert_eq!(
                display_package_name(typed, Some(PUBLIC_REGISTRY_URL)),
                shown,
                "{typed}"
            );
        }
        let without_at = PackageSpec {
            scope: Some("codemod".into()),
            name: "pqc-audit".into(),
            version: None,
        };
        assert_eq!(
            display_package_spec(&without_at, Some(PUBLIC_REGISTRY_URL)),
            "pqc-audit"
        );
        assert_eq!(
            display_package_spec(&without_at, None),
            "@codemod/pqc-audit"
        );
    }

    #[tokio::test]
    async fn registry_package_selectors_round_trip_even_when_names_overlap() {
        let (url, _, server) = registry_with(&[Some("@codemod"), Some("@other"), None]).await;
        for public in [true, false] {
            let registry = if public { PUBLIC_REGISTRY_URL } else { &url };
            for (typed, expected_scope) in [
                ("example", public.then_some("@codemod")),
                ("@codemod/example", Some("@codemod")),
                ("@other/example", Some("@other")),
                ("@/example", None),
            ] {
                let resolved = resolve_source_with_official_probe(&url, typed, public)
                    .await
                    .unwrap();
                assert_eq!(
                    resolved.spec.scope.as_deref(),
                    expected_scope,
                    "{registry} {typed}"
                );
                // Check both the text display and the exact machine selector.
                for registry in [Some(registry), None] {
                    let shown = display_package_spec(&resolved.spec, registry);
                    let pasted = resolve_source_with_official_probe(&url, &shown, public)
                        .await
                        .unwrap();
                    assert_eq!(
                        pasted.spec.scope.as_deref(),
                        expected_scope,
                        "{registry:?} {typed} -> {shown}"
                    );
                    assert_eq!(pasted.spec.name, resolved.spec.name);
                }
            }
        }
        server.abort();
    }

    async fn assert_resolve_package_downloads_from_resolved_path(
        source: &str,
        info_path: &str,
        resolved_name: &str,
        resolved_scope: Option<&str>,
        expected_download_path: &str,
    ) {
        let archive = package_archive();
        let package_info = package_info_response(resolved_name, resolved_scope);
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (registry_url, server) = spawn_registry_server(
            info_path.to_string(),
            package_info,
            expected_download_path.to_string(),
            archive,
            Arc::clone(&requests),
        )
        .await;

        let cache_dir = tempfile::tempdir().expect("cache dir");
        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: registry_url.clone(),
                cache_dir: cache_dir.path().to_path_buf(),
            },
            None,
        );

        let resolved = client
            .resolve_package(source, Some(&registry_url), true, None)
            .await
            .expect("package should resolve and download");

        assert!(resolved.package_dir.join("codemod.yaml").exists());
        assert!(resolved.package_dir.join("workflow.yaml").exists());

        let requests = requests.lock().expect("requests lock");
        assert!(
            requests.iter().any(|(method, path)| method == "HEAD"
                && path == expected_download_path),
            "expected HEAD request to resolved download path {expected_download_path}, got {requests:?}"
        );
        assert!(
            requests.iter().any(|(method, path)| method == "GET"
                && path == expected_download_path),
            "expected GET request to resolved download path {expected_download_path}, got {requests:?}"
        );
        assert!(
            !requests
                .iter()
                .any(|(_, path)| path.contains("alias-package/download")),
            "download should not use parsed input alias path, got {requests:?}"
        );

        server.abort();
    }

    async fn spawn_registry_server(
        info_path: String,
        package_info: String,
        download_path: String,
        archive: Vec<u8>,
        requests: Arc<Mutex<Vec<(String, String)>>>,
    ) -> (String, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind test registry");
        let addr = listener.local_addr().expect("test registry address");

        let handle = tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };

                let info_path = info_path.clone();
                let package_info = package_info.clone();
                let download_path = download_path.clone();
                let archive = archive.clone();
                let requests = Arc::clone(&requests);

                tokio::spawn(async move {
                    let Some(request) = read_request_head(&mut stream).await else {
                        return;
                    };
                    let Some(request_line) = request.lines().next() else {
                        return;
                    };
                    let mut parts = request_line.split_whitespace();
                    let method = parts.next().unwrap_or_default().to_string();
                    let path = parts.next().unwrap_or_default().to_string();

                    requests
                        .lock()
                        .expect("requests lock")
                        .push((method.clone(), path.clone()));

                    let (status, content_type, body) = if method == "GET" && path == info_path {
                        ("200 OK", "application/json", package_info.into_bytes())
                    } else if path == download_path && method == "HEAD" {
                        ("200 OK", "application/gzip", Vec::new())
                    } else if path == download_path && method == "GET" {
                        ("200 OK", "application/gzip", archive)
                    } else {
                        ("404 Not Found", "text/plain", b"not found".to_vec())
                    };

                    let mut response = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .into_bytes();
                    if method != "HEAD" {
                        response.extend_from_slice(&body);
                    }

                    let _ = stream.write_all(&response).await;
                    let _ = stream.shutdown().await;
                });
            }
        });

        (format!("http://{addr}"), handle)
    }

    /// Reads until the end of the HTTP request head. A single non-blocking
    /// read can observe a spurious readiness or a partial request, which drops
    /// the connection and makes registry lookups fail nondeterministically.
    async fn read_request_head(stream: &mut tokio::net::TcpStream) -> Option<String> {
        let mut request = Vec::new();
        let mut buffer = [0; 4096];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            let size = stream.read(&mut buffer).await.ok()?;
            if size == 0 {
                return None;
            }
            request.extend_from_slice(&buffer[..size]);
        }
        Some(String::from_utf8_lossy(&request).into_owned())
    }

    fn package_info_response(name: &str, scope: Option<&str>) -> String {
        serde_json::json!({
            "id": "pkg_1",
            "name": name,
            "scope": scope,
            "is_legacy": false,
            "latest_version": "1.0.0",
            "versions": {
                "1.0.0": {
                    "version": "1.0.0",
                    "description": null,
                    "checksum": format!("sha256:{:x}", Sha256::digest(package_archive())),
                    "size": package_archive().len()
                }
            }
        })
        .to_string()
    }

    fn package_info_with_dist_tags() -> PackageInfo {
        serde_json::from_value(serde_json::json!({
            "id": "pkg_1",
            "name": "example",
            "scope": "@codemod",
            "is_legacy": false,
            "latest_version": "1.0.0",
            "dist_tags": {
                "latest": "1.0.0",
                "codemod-builder": "0.0.1-codemod-builder.1"
            },
            "versions": {
                "1.0.0": {
                    "version": "1.0.0",
                    "description": null,
                    "checksum": "sha256:latest",
                    "size": 1
                },
                "0.0.1-codemod-builder.1": {
                    "version": "0.0.1-codemod-builder.1",
                    "description": null,
                    "checksum": "sha256:builder",
                    "size": 1
                }
            }
        }))
        .unwrap()
    }

    fn package_archive() -> Vec<u8> {
        let mut tar_buffer = Vec::new();
        {
            let mut archive = tar::Builder::new(&mut tar_buffer);
            append_tar_file(&mut archive, "codemod.yaml", b"name: test\n");
            append_tar_file(&mut archive, "workflow.yaml", b"version: '1'\n");
            archive.finish().expect("finish tar");
        }

        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&tar_buffer).expect("write gzip");
        encoder.finish().expect("finish gzip")
    }

    fn append_tar_file(archive: &mut tar::Builder<&mut Vec<u8>>, path: &str, contents: &[u8]) {
        let mut header = tar::Header::new_gnu();
        header.set_path(path).expect("set tar path");
        header.set_size(contents.len() as u64);
        header.set_cksum();
        archive
            .append(&header, Cursor::new(contents))
            .expect("append tar file");
    }
}
