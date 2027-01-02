use bytes::BytesMut;
use log::{debug, info};
use reqwest;
use reqwest::header::CONTENT_LENGTH;
use serde::Deserialize;
use serde_json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use tempfile::TempDir;
use thiserror::Error;

use crate::replace_dir::replace_dir;
use crate::utils::get_cache_dir;

pub type ProgressBarCallback = Arc<Box<dyn Fn(u64, u64) + Send + Sync>>;

/// What arrived instead of the archive that the registry published. Security
/// tools and proxies can unpack a download or answer with a page of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnexpectedArchive {
    Unpacked,
    WebPage,
    WrongSize,
    WrongChecksum,
    NotAnArchive,
}

impl UnexpectedArchive {
    /// Where a tar archive has its `ustar` magic.
    const TAR_MAGIC: std::ops::Range<usize> = 257..262;

    fn of(bytes: &[u8], expected_size: usize) -> Self {
        if bytes.starts_with(&[0x1f, 0x8b]) {
            if bytes.len() == expected_size {
                Self::WrongChecksum
            } else {
                Self::WrongSize
            }
        } else if bytes.get(Self::TAR_MAGIC) == Some(b"ustar") {
            Self::Unpacked
        } else if bytes.iter().find(|byte| !byte.is_ascii_whitespace()) == Some(&b'<') {
            Self::WebPage
        } else {
            Self::NotAnArchive
        }
    }

    /// A fixed name, for telemetry.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Unpacked => "unpacked",
            Self::WebPage => "web_page",
            Self::WrongSize => "wrong_size",
            Self::WrongChecksum => "wrong_checksum",
            Self::NotAnArchive => "not_an_archive",
        }
    }
}

impl std::fmt::Display for UnexpectedArchive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unpacked => "it was unpacked on the way",
            Self::WebPage => "a web page arrived instead",
            Self::WrongSize => "its size is different",
            Self::WrongChecksum => "its SHA-256 checksum is different",
            Self::NotAnArchive => "what arrived is not a package archive",
        })
    }
}

/// What failed while a package was saved in the cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveStep {
    CreateFolder,
    Unpack,
    Move,
}

impl SaveStep {
    /// A fixed name, for telemetry.
    pub fn kind(self) -> &'static str {
        match self {
            Self::CreateFolder => "create_folder",
            Self::Unpack => "unpack",
            Self::Move => "move",
        }
    }
}

const CHANGED_DOWNLOAD_HELP: &str = "A proxy, VPN or security tool may be changing downloads: try another network, or see https://docs.codemod.com/community/troubleshooting#corporate-proxy-or-firewall-blocks-the-download";

#[derive(Error, Debug)]
pub enum RegistryError {
    #[error("Package is legacy: {package}")]
    LegacyPackage { package: String },

    #[error("Local package path does not exist: {path}")]
    LocalPackageNotFound { path: String },

    #[error("Local package path is not a directory: {path}")]
    LocalPackageNotDirectory { path: String },

    #[error("Package not found: {package}")]
    PackageNotFound { package: String },

    #[error("Access denied to package: {package}. You may need to login.")]
    AccessDenied { package: String },

    #[error("Failed to fetch package info ({status}): {message}")]
    FetchPackageInfoFailed { status: u16, message: String },

    #[error("Invalid package cache component")]
    InvalidComponent,

    #[error("The downloaded package is not the one the registry published: {received}. {CHANGED_DOWNLOAD_HELP}")]
    Integrity { received: UnexpectedArchive },

    #[error("Registry archive may contain only regular files and directories within the package")]
    InvalidArchiveEntry,

    #[error("Invalid scoped package name: {name}")]
    InvalidScopedPackageName { name: String },

    #[error("Version {version} not found for package {package}")]
    VersionNotFound { version: String, package: String },

    #[error("No version specified and no latest version available for package {package}")]
    NoVersionAvailable { package: String },

    #[error("Failed to download package ({status}): {message}")]
    DownloadFailed { status: u16, message: String },

    #[error("Could not download package: {message}. If you are behind a proxy or firewall, see https://docs.codemod.com/community/troubleshooting#corporate-proxy-or-firewall-blocks-the-download")]
    DownloadRequestFailed { message: String },

    #[error("Failed to download package from CDN ({status}): {message}")]
    CdnDownloadFailed { status: u16, message: String },

    #[error("Downloaded data is not a valid gzip file. Expected magic bytes 1f 8b, got {magic}")]
    InvalidGzipFile { magic: String },

    #[error("The registry's answer is not a package: {received}. {CHANGED_DOWNLOAD_HELP}")]
    InvalidDownloadData { received: UnexpectedArchive },

    /// The archive is the published one, but it can't be read.
    #[error("The published package archive cannot be unpacked: {message}")]
    UnreadableArchive { message: String },

    /// This machine couldn't store the package. Nothing is wrong with the
    /// package or its download.
    #[error("Could not save the package in {}: {}. Check that you can write to this folder and that the disk has free space. If another program, such as a virus scanner, was using the folder, run the command again", path.display(), with_causes(source))]
    SaveFailed {
        step: SaveStep,
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Invalid package: missing {file} in {path}")]
    MissingPackageFile { file: String, path: String },

    #[error("Invalid package workflow: {0}")]
    InvalidPackageWorkflow(String),

    #[error("HTTP request failed")]
    HttpError(#[from] reqwest::Error),

    #[error("JSON parsing failed")]
    JsonError(#[from] serde_json::Error),

    #[error("File I/O error")]
    IoError(#[from] std::io::Error),

    #[error("Walkdir error")]
    WalkdirError(#[from] walkdir::Error),

    #[error("Auth provider error")]
    AuthProviderError(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl RegistryError {
    /// A fixed name for the error, for telemetry: unlike its message, it
    /// never holds a path, a URL or a response.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::LegacyPackage { .. } => "registry_legacy_package",
            Self::LocalPackageNotFound { .. } => "local_package_not_found",
            Self::LocalPackageNotDirectory { .. } => "local_package_not_directory",
            Self::PackageNotFound { .. } => "registry_package_not_found",
            Self::AccessDenied { .. } => "registry_access_denied",
            Self::FetchPackageInfoFailed { .. } => "registry_package_info_failed",
            Self::InvalidComponent => "registry_invalid_component",
            Self::Integrity { .. } => "registry_integrity",
            Self::InvalidArchiveEntry => "registry_invalid_archive_entry",
            Self::InvalidScopedPackageName { .. } => "registry_invalid_package_name",
            Self::VersionNotFound { .. } => "registry_version_not_found",
            Self::NoVersionAvailable { .. } => "registry_no_version_available",
            Self::DownloadFailed { .. } => "registry_download_failed",
            Self::DownloadRequestFailed { .. } => "registry_download_request_failed",
            Self::CdnDownloadFailed { .. } => "registry_cdn_download_failed",
            Self::InvalidGzipFile { .. } | Self::InvalidDownloadData { .. } => {
                "registry_invalid_download"
            }
            Self::UnreadableArchive { .. } => "registry_unreadable_archive",
            Self::SaveFailed { .. } => "registry_save_failed",
            Self::MissingPackageFile { .. } => "package_file_missing",
            Self::InvalidPackageWorkflow(_) => "package_workflow_invalid",
            Self::HttpError(_) => "registry_request_failed",
            Self::JsonError(_) => "registry_invalid_response",
            Self::IoError(_) | Self::WalkdirError(_) => "registry_file_error",
            Self::AuthProviderError(_) => "registry_auth_failed",
        }
    }

    /// The HTTP status the registry or its CDN answered with, when the error
    /// is about one.
    pub fn http_status(&self) -> Option<u16> {
        match self {
            Self::FetchPackageInfoFailed { status, .. }
            | Self::DownloadFailed { status, .. }
            | Self::CdnDownloadFailed { status, .. } => Some(*status),
            Self::PackageNotFound { .. } => Some(404),
            Self::AccessDenied { .. } => Some(403),
            _ => None,
        }
    }

    /// More about the error, for telemetry: property names and their values,
    /// which are fixed names and numbers as in [`Self::kind`].
    pub fn details(&self) -> Vec<(&'static str, String)> {
        let mut details = Vec::new();
        if let Some(status) = self.http_status() {
            details.push(("httpStatus", status.to_string()));
        }
        if let Self::Integrity { received } | Self::InvalidDownloadData { received } = self {
            details.push(("downloadProblem", received.kind().to_string()));
        }
        if let Self::SaveFailed { step, source, .. } = self {
            details.push(("saveStep", step.kind().to_string()));
            if let Some(code) = os_error_code(source) {
                details.push(("osErrorCode", code.to_string()));
            }
        }
        details
    }

    fn save_failed(step: SaveStep, path: &Path) -> impl FnOnce(std::io::Error) -> Self + '_ {
        move |source| Self::SaveFailed {
            step,
            path: path.to_path_buf(),
            source,
        }
    }
}

/// An error's message with those of its causes, which many errors leave out.
fn with_causes(error: &(dyn std::error::Error + 'static)) -> String {
    std::iter::successors(Some(error), |error| error.source())
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ")
}

/// The operating system's number for the error. `tar` wraps the original.
fn os_error_code(error: &(dyn std::error::Error + 'static)) -> Option<i32> {
    std::iter::successors(Some(error), |error| error.source())
        .filter_map(|error| error.downcast_ref::<std::io::Error>())
        .find_map(std::io::Error::raw_os_error)
}

pub type Result<T> = std::result::Result<T, RegistryError>;

#[derive(Debug, Clone)]
pub struct AuthTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RegistryAuth {
    pub tokens: AuthTokens,
}

#[derive(Debug, Clone)]
pub struct RegistryConfig {
    pub default_registry: String,
    pub cache_dir: PathBuf,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        let registry_url =
            std::env::var("CODEMOD_REGISTRY_URL").unwrap_or("https://app.codemod.com".to_string());

        Self {
            default_registry: registry_url,
            cache_dir: get_cache_dir().unwrap(),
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
    /// Whether a registry package was already in the cache, so nothing was
    /// downloaded. `None` for a local package.
    pub cache_hit: Option<bool>,
    pub registry_metadata: Option<RegistryPackageMetadata>,
}

/// Sent on every registry request. The registry routes clients by it: a
/// request without it, or from `codemod-cli/1.x`, only gets versions that 1.x
/// can run.
pub const REGISTRY_USER_AGENT: &str = concat!("codemod-cli/", env!("CARGO_PKG_VERSION"));

/// A client builder for requests to the registry and its auth host (search,
/// login, OIDC, reports, ...): it sends [`REGISTRY_USER_AGENT`], so the
/// registry knows which CLI is asking. Use it for every such request.
pub fn registry_http_client() -> reqwest::ClientBuilder {
    reqwest::Client::builder().user_agent(REGISTRY_USER_AGENT)
}

/// reqwest's own message is only `error sending request for url (…)`; the
/// cause (refused, DNS, TLS, reset by a proxy) is in its source chain.
fn download_request_failed(error: reqwest::Error) -> RegistryError {
    RegistryError::DownloadRequestFailed {
        message: with_causes(&error),
    }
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
        Self {
            config,
            auth_provider,
            client: registry_http_client().build().expect("registry client"),
            download_client: registry_http_client()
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
        if is_local_source(source) {
            return self.resolve_local_package(source);
        }

        // It's a registry package
        let registry = registry_url.unwrap_or(&self.config.default_registry);
        let package_spec = parse_package_spec(source)?;

        info!(
            "Resolving package: {} from registry: {}",
            format_package_spec(&package_spec),
            registry
        );

        // Get package information
        let package_info = self
            .get_package_info(registry, &package_spec, !force_download)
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

        // Determine version to use
        let version = determine_version(&package_spec, &package_info)?;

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
            info!("Downloading package: {source}@{version}");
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
            cache_hit: Some(!should_download),
            registry_metadata: Some(RegistryPackageMetadata {
                registry_base_url: registry.to_string(),
                package_web_path,
                access: package_info.access.clone(),
            }),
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
            cache_hit: None,
            registry_metadata: None,
        })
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
        let package_path = if let Some(scope) = &spec.scope {
            format!("{}/{}", scope, spec.name)
        } else {
            spec.name.clone()
        };

        let url = format!("{registry_url}/api/v1/registry/packages/{package_path}");
        debug!("Fetching package info from: {url}");

        let mut request = self
            .client
            .get(&url)
            .header("x-supports-dry-run-only", "true");

        // Add authentication header if available
        if let Some(auth_provider) = &self.auth_provider {
            if let Ok(Some(auth)) = auth_provider.get_auth_for_registry(registry_url) {
                request = request.header(
                    "Authorization",
                    format!("Bearer {}", auth.tokens.access_token),
                );
            }
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            if status == reqwest::StatusCode::NOT_FOUND {
                return Err(RegistryError::PackageNotFound {
                    package: format_package_spec(spec),
                });
            } else if status == reqwest::StatusCode::FORBIDDEN {
                return Err(RegistryError::AccessDenied {
                    package: format_package_spec(spec),
                });
            }

            let error_text = response.text().await.unwrap_or_default();
            return Err(RegistryError::FetchPackageInfoFailed {
                status: status.into(),
                message: error_text,
            });
        }

        let package_info: PackageInfo = response.json().await?;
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
        let parent = package_dir.parent().expect("cache entry has a parent");
        fs::create_dir_all(parent)
            .map_err(RegistryError::save_failed(SaveStep::CreateFolder, parent))?;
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

        debug!("Downloading package from: {download_url}");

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
                            install_archive(&actual_package_data, cache_dir).await?;
                            info!("Package cached to: {}", cache_dir.display());
                            return Ok((cache_dir.to_path_buf(), dry_run_only));
                        }
                    }
                }

                // If we get here, it's not a valid gzip file and not a JSON redirect
                return Err(RegistryError::InvalidDownloadData {
                    received: UnexpectedArchive::of(&package_data, artifact.size as usize),
                });
            }
        }

        // If we get here, it's a direct gzip file (public package)
        artifact.verify(&package_data)?;
        install_archive(&package_data, cache_dir).await?;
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
        // Get content length for progress tracking
        let mut head_request = self.download_client.head(url);
        if let Some(token) = auth_token {
            head_request = head_request.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(headers) = extra_headers {
            for (key, value) in headers {
                head_request = head_request.header(*key, *value);
            }
        }

        let head_response = head_request.send().await.map_err(download_request_failed)?;

        let total_size = head_response
            .headers()
            .get(CONTENT_LENGTH)
            .and_then(|val| val.to_str().ok()?.parse().ok())
            .unwrap_or(0);

        // Download the actual data
        let mut get_request = self.download_client.get(url);
        if let Some(token) = auth_token {
            get_request = get_request.header("Authorization", format!("Bearer {token}"));
        }
        if let Some(headers) = extra_headers {
            for (key, value) in headers {
                get_request = get_request.header(*key, *value);
            }
        }

        let response = get_request.send().await.map_err(download_request_failed)?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(RegistryError::DownloadFailed {
                status: status.into(),
                message: error_text,
            });
        }

        let mut package_data = BytesMut::new();
        let bytes = response.bytes().await.map_err(download_request_failed)?;
        package_data.extend_from_slice(&bytes);
        let downloaded = bytes.len() as u64;

        if let Some(callback) = &progress_bar {
            callback(downloaded, total_size);
        }

        Ok(package_data)
    }
}

impl Default for RegistryClient {
    fn default() -> Self {
        Self::new(RegistryConfig::default(), None)
    }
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
            return Err(RegistryError::Integrity {
                received: UnexpectedArchive::of(bytes, self.size as usize),
            });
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
            package: format_package_spec(spec),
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
            package: format_package_spec(spec),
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

/// Unpacks a verified `.tar.gz` or `.tar` next to `dst`, and moves it there
/// once it is complete.
async fn install_archive(archive: &[u8], dst: &Path) -> Result<()> {
    let parent = dst.parent().expect("cache entry has a parent");
    // Errors while unpacking don't say if reading or writing failed. Read
    // everything first, so that those can only come from writing. Both passes
    // decompress as they go: a small archive can hold more than fits in memory.
    check_archive(tar_in(archive))?;

    let staging = TempDir::new_in(parent)
        .map_err(RegistryError::save_failed(SaveStep::CreateFolder, parent))?;
    for entry in tar::Archive::new(tar_in(archive))
        .entries()
        .map_err(unreadable_archive)?
    {
        let unpacked = entry
            .map_err(unreadable_archive)?
            .unpack_in(staging.path())
            .map_err(RegistryError::save_failed(SaveStep::Unpack, parent))?;
        if !unpacked {
            return Err(RegistryError::InvalidArchiveEntry);
        }
    }
    validate_package_structure(staging.path())?;
    replace_dir(staging.path(), dst)
        .await
        .map_err(RegistryError::save_failed(SaveStep::Move, parent))
}

fn tar_in(archive: &[u8]) -> Box<dyn Read + '_> {
    if archive.starts_with(&[0x1f, 0x8b]) {
        Box::new(flate2::read::GzDecoder::new(archive))
    } else {
        Box::new(archive)
    }
}

fn check_archive(tar: impl Read) -> Result<()> {
    for entry in tar::Archive::new(tar)
        .entries()
        .map_err(unreadable_archive)?
    {
        let mut entry = entry.map_err(unreadable_archive)?;
        let kind = entry.header().entry_type();
        if !(kind.is_dir() || kind.is_file()) {
            return Err(RegistryError::InvalidArchiveEntry);
        }
        entry.path().map_err(unreadable_archive)?;
        let size = entry.size();
        if std::io::copy(&mut entry, &mut std::io::sink()).map_err(unreadable_archive)? != size {
            return Err(unreadable_archive(std::io::ErrorKind::UnexpectedEof.into()));
        }
    }
    Ok(())
}

fn unreadable_archive(error: std::io::Error) -> RegistryError {
    RegistryError::UnreadableArchive {
        message: with_causes(&error),
    }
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
        // The second waits for the first one's download.
        assert_eq!(first.expect("first resolution").cache_hit, Some(false));
        second.expect("concurrent resolution");
        let cached = client
            .resolve_package(source, Some(&registry_url), false, None)
            .await
            .expect("cached resolution");
        assert_eq!(cached.cache_hit, Some(true));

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
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let url = format!("http://{}", listener.local_addr().expect("address"));
        let routes = Arc::new(routes(&url));
        let heads = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&heads);
        let handle = tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let routes = Arc::clone(&routes);
                let heads = Arc::clone(&recorded);
                tokio::spawn(async move {
                    let Some(head) = read_request_head(&mut stream).await else {
                        return;
                    };
                    heads.lock().expect("heads").push(head.clone());
                    let mut line = head.lines().next().unwrap_or_default().split_whitespace();
                    let method = line.next().unwrap_or_default();
                    let path = line.next().unwrap_or_default();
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
    async fn a_missing_package_is_named_with_its_status() {
        let (url, _, server) = spawn_routes(|_| vec![]).await;
        let cache = tempfile::tempdir().unwrap();

        let error = resolve_from(&url, cache.path()).await.unwrap_err();

        assert_eq!(
            (error.kind(), error.http_status()),
            ("registry_package_not_found", Some(404))
        );
        server.abort();
    }

    #[tokio::test]
    async fn archives_that_differ_from_the_advertised_digest_or_size_are_refused_before_caching() {
        let good = package_archive();
        let mut same_length = good.clone();
        *same_length.last_mut().unwrap() ^= 0xff;
        let mut unpacked = Vec::new();
        flate2::read::GzDecoder::new(good.as_slice())
            .read_to_end(&mut unpacked)
            .unwrap();
        let page = b"\n<!doctype html><title>Blocked</title>".to_vec();
        let cases = [
            ("wrong_checksum", same_length, good.len()),
            ("wrong_size", good.clone(), good.len() + 1),
            ("unpacked", unpacked, good.len()),
            ("web_page", page, good.len()),
            ("not_an_archive", b"blocked".to_vec(), good.len()),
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

                let error = result.expect_err(case);
                // Without an envelope, what isn't gzip is refused before the checksum.
                let compared = signed_url || served.starts_with(&[0x1f, 0x8b]);
                let kind = if compared {
                    "registry_integrity"
                } else {
                    "registry_invalid_download"
                };
                assert_eq!(
                    (error.kind(), error.details()),
                    (kind, vec![("downloadProblem", case.to_string())]),
                    "signed url {signed_url}: {error:?}"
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

    /// Resolves a package whose published archive is `archive`, for each way
    /// to download it.
    async fn resolve_published(archive: Vec<u8>, cache_dir: &Path) -> Vec<Result<ResolvedPackage>> {
        let mut results = Vec::new();
        for signed_url in [false, true] {
            let (url, _, server) = spawn_routes(|url| {
                let mut routes = vec![info_route(&archive, archive.len())];
                routes.extend(package_routes(url, signed_url, archive.clone()));
                routes
            })
            .await;
            results.push(resolve_from(&url, cache_dir).await);
            server.abort();
        }
        results
    }

    #[tokio::test]
    async fn a_package_that_cannot_be_saved_is_not_reported_as_a_bad_download() {
        let cache = tempfile::tempdir().unwrap();
        fs::write(cache.path().join("@codemod"), "not a folder").unwrap();

        for result in resolve_published(package_archive(), cache.path()).await {
            let error = result.unwrap_err();
            assert_eq!(error.kind(), "registry_save_failed");
            assert_eq!(error.details()[0], ("saveStep", "create_folder".into()));
            let message = error.to_string();
            assert!(
                message.contains(&cache.path().join("@codemod").display().to_string()),
                "{message}"
            );
        }
    }

    #[tokio::test]
    async fn a_file_that_cannot_be_written_is_reported_with_its_cause_and_leaves_nothing_behind() {
        let too_long = "x".repeat(300);
        let archive = archive_of(&[
            ("codemod.yaml", b"name: test\n"),
            ("workflow.yaml", b"version: '1'\n"),
            (&too_long, b""),
        ]);
        let cache = tempfile::tempdir().unwrap();

        for result in resolve_published(archive, cache.path()).await {
            let error = result.unwrap_err();
            let RegistryError::SaveFailed { source, .. } = &error else {
                panic!("unexpected error: {error:?}");
            };
            let code = os_error_code(source).expect("the system's error");
            assert_eq!(
                error.details(),
                [
                    ("saveStep", "unpack".to_string()),
                    ("osErrorCode", code.to_string())
                ]
            );
            let cause = std::io::Error::from_raw_os_error(code).to_string();
            assert!(error.to_string().contains(&cause), "{error}");
        }
        assert_eq!(cached_files(cache.path()), Vec::<PathBuf>::new());
    }

    #[tokio::test]
    async fn a_published_archive_with_a_problem_is_reported_as_that_problem() {
        let complete = package_archive();
        let mut truncated_tar = Vec::new();
        flate2::read::GzDecoder::new(complete.as_slice())
            .read_to_end(&mut truncated_tar)
            .unwrap();
        truncated_tar.truncate(515);
        let cases = [
            (
                complete[..complete.len() / 2].to_vec(),
                "registry_unreadable_archive",
            ),
            (truncated_tar, "registry_unreadable_archive"),
            (
                archive_of(&[("workflow.yaml", b"version: '1'\n")]),
                "package_file_missing",
            ),
            (
                archive_of(&[("codemod.yaml", b"name: test\n")]),
                "package_workflow_invalid",
            ),
        ];
        for (archive, expected) in cases {
            let gzip = archive.starts_with(&[0x1f, 0x8b]);
            let cache = tempfile::tempdir().unwrap();
            let results = resolve_published(archive, cache.path()).await;
            // Only a signed URL may answer with an archive that isn't gzip.
            for result in results.into_iter().skip(usize::from(!gzip)) {
                assert_eq!(result.unwrap_err().kind(), expected);
            }
            assert_eq!(
                cached_files(cache.path()),
                Vec::<PathBuf>::new(),
                "{expected}"
            );
        }
    }

    /// The padding is cut off, so reading all of it would fail. That shows that
    /// a small archive can't make the CLI decompress a lot of it.
    #[tokio::test]
    async fn nothing_after_the_end_of_the_tar_archive_is_decompressed() {
        let mut tar = Vec::new();
        flate2::read::GzDecoder::new(package_archive().as_slice())
            .read_to_end(&mut tar)
            .unwrap();
        tar.resize(tar.len() + 8 * 1024 * 1024, 0);
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&tar).unwrap();
        let mut archive = encoder.finish().unwrap();
        archive.truncate(archive.len() / 2);
        let cache = tempfile::tempdir().unwrap();

        for result in resolve_published(archive, cache.path()).await {
            result.unwrap();
        }
    }

    #[tokio::test]
    async fn a_forced_download_replaces_a_damaged_cached_package() {
        let archive = package_archive();
        let (url, _, server) = spawn_routes(|url| {
            let mut routes = vec![info_route(&archive, archive.len())];
            routes.extend(package_routes(url, true, archive.clone()));
            routes
        })
        .await;
        let cache = tempfile::tempdir().unwrap();
        let package = resolve_from(&url, cache.path()).await.unwrap().package_dir;
        fs::write(package.join("workflow.yaml"), "damaged").unwrap();

        let client = RegistryClient::new(
            RegistryConfig {
                default_registry: url.clone(),
                cache_dir: cache.path().to_path_buf(),
            },
            None,
        );
        client
            .resolve_package("@codemod/example@1.0.0", Some(&url), true, None)
            .await
            .unwrap();

        assert_eq!(
            fs::read_to_string(package.join("workflow.yaml")).unwrap(),
            "version: '1'\n"
        );
        assert_eq!(cached_files(cache.path()).len(), 2);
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
        archive_of(&[
            ("codemod.yaml", b"name: test\n"),
            ("workflow.yaml", b"version: '1'\n"),
        ])
    }

    fn archive_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut tar_buffer = Vec::new();
        {
            let mut archive = tar::Builder::new(&mut tar_buffer);
            for (path, contents) in files {
                append_tar_file(&mut archive, path, contents);
            }
            archive.finish().expect("finish tar");
        }

        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&tar_buffer).expect("write gzip");
        encoder.finish().expect("finish gzip")
    }

    fn append_tar_file(archive: &mut tar::Builder<&mut Vec<u8>>, path: &str, contents: &[u8]) {
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        archive
            .append_data(&mut header, path, Cursor::new(contents))
            .expect("append tar file");
    }
}
