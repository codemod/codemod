//! Script installs and their updates.
//!
//! `install.sh` / `install.ps1` put the binary in `~/.codemod/bin` (a
//! directory the user owns, so updating never needs sudo) and write
//! `~/.codemod/install.json`. Only such an install updates itself: npm,
//! Homebrew and cargo own the binaries they installed (see [`ownership`]).
//!
//! Releases are GitHub release assets. Each `codemod-cli@<version>` release
//! carries a `manifest.json` describing itself, and the `codemod-cli-channels`
//! release holds one copy per channel (`stable.json`, `next.json`,
//! `alpha.json`), replaced as releases are published and promoted. Asset
//! downloads are not subject to the GitHub API rate limit.

pub(crate) mod auto;
pub(crate) mod ownership;

use anyhow::{anyhow, bail, Context, Result};
use futures::StreamExt;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::CLI_VERSION;

const DEFAULT_RELEASES_URL: &str = "https://github.com/codemod/codemod/releases/download";
const CHANNELS_TAG: &str = "codemod-cli-channels";
pub(crate) const INSTALL_COMMAND: &str = "curl -fsSL https://codemod.com/install.sh | sh";
const HEALTH_CHECK_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Channel {
    /// Releases promoted after their soak (npm `latest`)
    #[default]
    Stable,
    /// Every stable release, as soon as it is published (npm `next`)
    Next,
    /// Prereleases (npm `alpha`)
    Alpha,
}

impl Channel {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Channel::Stable => "stable",
            Channel::Next => "next",
            Channel::Alpha => "alpha",
        }
    }
}

/// Where a script install lives: `$CODEMOD_HOME`, or `~/.codemod`.
#[derive(Clone, Debug)]
pub(crate) struct InstallPaths {
    home: PathBuf,
}

impl InstallPaths {
    pub(crate) fn from_env() -> Option<Self> {
        let home = std::env::var_os("CODEMOD_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| dirs::home_dir().map(|home| home.join(".codemod")))?;
        Some(Self { home })
    }

    #[cfg(test)]
    pub(crate) fn new(home: PathBuf) -> Self {
        Self { home }
    }

    pub(crate) fn bin_dir(&self) -> PathBuf {
        self.home.join("bin")
    }

    pub(crate) fn exe(&self) -> PathBuf {
        self.bin_dir()
            .join(format!("codemod{}", std::env::consts::EXE_SUFFIX))
    }

    /// The binary the last update replaced, for `self-update --rollback`.
    pub(crate) fn previous_exe(&self) -> PathBuf {
        self.bin_dir()
            .join(format!("codemod.old{}", std::env::consts::EXE_SUFFIX))
    }

    pub(crate) fn receipt(&self) -> PathBuf {
        self.home.join("install.json")
    }
}

/// `~/.codemod/install.json`, written by the install scripts.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Receipt {
    pub method: String,
    #[serde(default)]
    pub channel: Channel,
    /// False after `install.sh --version X`: a pinned install updates only
    /// when asked to.
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(flatten)]
    pub other: serde_json::Map<String, serde_json::Value>,
}

fn default_true() -> bool {
    true
}

impl Receipt {
    pub(crate) fn is_script(&self) -> bool {
        self.method == "script"
    }

    pub(crate) fn read(path: &Path) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .inspect_err(|error| log::debug!("Ignoring {}: {error}", path.display()))
            .ok()
    }

    fn write(&self, path: &Path) -> Result<()> {
        let mut text = serde_json::to_string_pretty(self)?;
        text.push('\n');
        write_atomically(path, text.as_bytes())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Manifest {
    pub version: Version,
    #[serde(default)]
    pub minimum_version: Option<Version>,
    pub targets: BTreeMap<String, Asset>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Asset {
    pub url: String,
    pub sha256: String,
}

/// The release target this binary was built for, as the manifest names it.
pub(crate) fn current_target() -> Option<&'static str> {
    let target = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "aarch64-apple-darwin"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "x86_64-apple-darwin"
    } else if cfg!(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "musl"
    )) {
        "x86_64-unknown-linux-musl"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "x86_64-unknown-linux-gnu"
    } else if cfg!(all(
        target_os = "linux",
        target_arch = "aarch64",
        target_env = "musl"
    )) {
        "aarch64-unknown-linux-musl"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "aarch64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "x86_64-pc-windows-msvc"
    } else {
        return None;
    };
    Some(target)
}

pub(crate) fn current_version() -> Version {
    Version::parse(CLI_VERSION).expect("the crate version is semver")
}

#[derive(Clone, Debug)]
pub(crate) enum ManifestRef {
    Channel(Channel),
    Version(Version),
}

impl ManifestRef {
    /// `$CODEMOD_RELEASES_URL` replaces the GitHub releases download URL, to
    /// test against a local server.
    fn url(&self) -> String {
        let base = std::env::var("CODEMOD_RELEASES_URL")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_RELEASES_URL.to_string());
        let base = base.trim_end_matches('/');
        match self {
            ManifestRef::Channel(channel) => {
                format!("{base}/{CHANNELS_TAG}/{}.json", channel.as_str())
            }
            ManifestRef::Version(version) => {
                format!("{base}/codemod-cli%40{version}/manifest.json")
            }
        }
    }
}

/// The only identifying data update requests carry is this User-Agent:
/// the running version and target.
fn user_agent() -> String {
    format!(
        "codemod/{CLI_VERSION} ({})",
        current_target().unwrap_or(std::env::consts::OS)
    )
}

pub(crate) fn http_client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(user_agent())
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(60))
        .build()?)
}

pub(crate) async fn fetch_manifest(
    client: &reqwest::Client,
    manifest: &ManifestRef,
) -> Result<Manifest> {
    let url = manifest.url();
    let response = client
        .get(&url)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .with_context(|| format!("Could not fetch {url}"))?;
    if !response.status().is_success() {
        bail!("Could not fetch {url}: HTTP {}", response.status());
    }
    response
        .json()
        .await
        .with_context(|| format!("{url} is not a codemod release manifest"))
}

pub(crate) enum UpdateOutcome {
    UpToDate(Version),
    Updated { from: Version, to: Version },
}

/// Downloads, verifies and swaps in `manifest`'s release when it is newer
/// than the running version, or, with `exact`, whenever it differs. The
/// caller has checked that `paths` is this process's own script install.
pub(crate) async fn install(
    paths: &InstallPaths,
    manifest: &Manifest,
    exact: bool,
    progress: &dyn Fn(&str),
) -> Result<UpdateOutcome> {
    let current = current_version();
    if manifest.version == current || (manifest.version < current && !exact) {
        return Ok(UpdateOutcome::UpToDate(current));
    }
    let target =
        current_target().ok_or_else(|| anyhow!("No codemod releases for this platform"))?;
    let asset = manifest
        .targets
        .get(target)
        .ok_or_else(|| anyhow!("codemod {} has no build for {target}", manifest.version))?;

    progress(&format!(
        "Downloading codemod {} ({target})",
        manifest.version
    ));
    let client = http_client()?;
    let downloaded = download_verified(&client, asset, &paths.bin_dir()).await?;
    let installed_version = health_check(&downloaded).await?;
    if installed_version != manifest.version {
        bail!(
            "The downloaded binary reports version {installed_version}, not {}",
            manifest.version
        );
    }
    swap_in(downloaded, paths)?;
    Ok(UpdateOutcome::Updated {
        from: current,
        to: manifest.version.clone(),
    })
}

/// Swaps the current binary and the one the last update replaced.
pub(crate) async fn rollback(paths: &InstallPaths) -> Result<Version> {
    let previous = paths.previous_exe();
    if !previous.is_file() {
        bail!(
            "Nothing to roll back to: {} does not exist",
            previous.display()
        );
    }
    let version = health_check(&previous).await?;
    let bin_dir = paths.bin_dir();
    let restored = copy_to_temp(&previous, &bin_dir)?;
    swap_in(restored, paths)?;
    Ok(version)
}

/// Records what is installed now, a channel switch (`self-update --channel
/// next`), and whether the install follows its channel: `--version X` and
/// `--rollback` pause automatic updates, a plain `self-update` resumes them.
pub(crate) fn update_receipt(
    paths: &InstallPaths,
    channel: Option<Channel>,
    auto_update: bool,
    installed: &Version,
) -> Result<()> {
    let path = paths.receipt();
    let Some(mut receipt) = Receipt::read(&path) else {
        return Ok(());
    };
    receipt.channel = channel.unwrap_or(receipt.channel);
    receipt.auto_update = auto_update;
    receipt
        .other
        .insert("version".to_string(), installed.to_string().into());
    receipt.write(&path)
}

/// Streams `asset` into a temporary file in `dir` (next to the binary it
/// will replace, so the swap is a rename on one filesystem), checks its
/// SHA-256, and unpacks it when it is gzipped.
async fn download_verified(
    client: &reqwest::Client,
    asset: &Asset,
    dir: &Path,
) -> Result<tempfile::TempPath> {
    fs::create_dir_all(dir).with_context(|| format!("Could not create {}", dir.display()))?;
    let response = client
        .get(&asset.url)
        .send()
        .await
        .with_context(|| format!("Could not download {}", asset.url))?;
    if !response.status().is_success() {
        bail!(
            "Could not download {}: HTTP {}",
            asset.url,
            response.status()
        );
    }
    let mut download = temp_file(dir)?;
    let mut hasher = Sha256::new();
    let mut body = response.bytes_stream();
    while let Some(chunk) = body.next().await {
        let chunk = chunk.with_context(|| format!("Could not download {}", asset.url))?;
        hasher.update(&chunk);
        download.write_all(&chunk)?;
    }
    download.flush()?;
    let digest = hex(&hasher.finalize());
    if !digest.eq_ignore_ascii_case(asset.sha256.trim()) {
        bail!(
            "Checksum mismatch for {}: expected {}, got {digest}",
            asset.url,
            asset.sha256
        );
    }

    let binary = if is_gzip_url(&asset.url) {
        let mut unpacked = temp_file(dir)?;
        let mut decoder = flate2::read::GzDecoder::new(fs::File::open(download.path())?);
        std::io::copy(&mut decoder, &mut unpacked)
            .with_context(|| format!("Could not unpack {}", asset.url))?;
        unpacked.flush()?;
        unpacked
    } else {
        download
    };
    make_executable(binary.path())?;
    // Closed: Windows does not run a file that is open for writing.
    Ok(binary.into_temp_path())
}

fn is_gzip_url(url: &str) -> bool {
    url.split(['?', '#'])
        .next()
        .is_some_and(|path| path.ends_with(".gz"))
}

fn temp_file(dir: &Path) -> Result<tempfile::NamedTempFile> {
    tempfile::Builder::new()
        .prefix(".codemod-update-")
        // Windows runs only files named `.exe` (the health check runs it).
        .suffix(std::env::consts::EXE_SUFFIX)
        .tempfile_in(dir)
        .with_context(|| format!("Could not write to {}", dir.display()))
}

fn copy_to_temp(source: &Path, dir: &Path) -> Result<tempfile::TempPath> {
    let mut copy = temp_file(dir)?;
    std::io::copy(&mut fs::File::open(source)?, &mut copy)?;
    copy.flush()?;
    make_executable(copy.path())?;
    Ok(copy.into_temp_path())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<()> {
    Ok(())
}

/// Runs `binary --version` and returns the version it prints, so a binary
/// that does not start on this machine never replaces one that does.
async fn health_check(binary: &Path) -> Result<Version> {
    let run = tokio::process::Command::new(binary)
        .arg("--version")
        .env("CODEMOD_NO_AUTO_UPDATE", "1")
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(HEALTH_CHECK_TIMEOUT, run)
        .await
        .map_err(|_| anyhow!("`{} --version` did not finish", binary.display()))?
        .with_context(|| format!("Could not run {}", binary.display()))?;
    if !output.status.success() {
        bail!(
            "`{} --version` failed ({}): {}",
            binary.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    parse_version_output(&String::from_utf8_lossy(&output.stdout))
        .ok_or_else(|| anyhow!("`{} --version` printed no version", binary.display()))
}

/// `codemod 2.1.0` → 2.1.0.
fn parse_version_output(output: &str) -> Option<Version> {
    output
        .split_whitespace()
        .find_map(|word| Version::parse(word.trim_start_matches('v')).ok())
}

/// Keeps the installed binary as `codemod.old` and moves `new` into its
/// place. On Unix the move is one rename; Windows cannot replace a running
/// executable, which `self_replace` works around.
fn swap_in(new: tempfile::TempPath, paths: &InstallPaths) -> Result<()> {
    let exe = paths.exe();
    let bin_dir = paths.bin_dir();
    let previous = if exe.is_file() {
        Some(copy_to_temp(&exe, &bin_dir)?)
    } else {
        None
    };
    replace_executable(new, &exe)?;
    if let Some(previous) = previous {
        previous
            .persist(paths.previous_exe())
            .map_err(|error| error.error)
            .context("Could not keep the previous binary for --rollback")?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace_executable(new: tempfile::TempPath, exe: &Path) -> Result<()> {
    new.persist(exe)
        .map_err(|error| error.error)
        .with_context(|| format!("Could not replace {}", exe.display()))?;
    Ok(())
}

#[cfg(windows)]
fn replace_executable(new: tempfile::TempPath, exe: &Path) -> Result<()> {
    let running = std::env::current_exe()
        .ok()
        .and_then(|path| dunce::canonicalize(path).ok());
    if running.as_deref() == dunce::canonicalize(exe).ok().as_deref() {
        self_replace::self_replace(&new)
            .with_context(|| format!("Could not replace {}", exe.display()))?;
        return Ok(());
    }
    new.persist(exe)
        .map_err(|error| error.error)
        .with_context(|| format!("Could not replace {}", exe.display()))?;
    Ok(())
}

fn write_atomically(path: &Path, contents: &[u8]) -> Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| anyhow!("{} has no parent directory", path.display()))?;
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(contents)?;
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_output_is_parsed() {
        assert_eq!(
            parse_version_output("codemod 2.1.0\n"),
            Some(Version::new(2, 1, 0))
        );
        assert_eq!(
            parse_version_output("codemod 2.2.0-alpha.1"),
            Version::parse("2.2.0-alpha.1").ok()
        );
        assert_eq!(parse_version_output("codemod"), None);
    }

    #[test]
    fn manifest_urls_follow_the_release_layout() {
        assert_eq!(
            ManifestRef::Channel(Channel::Next).url(),
            "https://github.com/codemod/codemod/releases/download/codemod-cli-channels/next.json"
        );
        assert_eq!(
            ManifestRef::Version(Version::new(2, 1, 0)).url(),
            "https://github.com/codemod/codemod/releases/download/codemod-cli%402.1.0/manifest.json"
        );
    }

    #[test]
    fn receipt_keeps_fields_it_does_not_know() {
        let receipt: Receipt =
            serde_json::from_str(r#"{"method":"script","channel":"next","installed_at":"x"}"#)
                .unwrap();
        assert!(receipt.is_script());
        assert_eq!(receipt.channel, Channel::Next);
        assert!(receipt.auto_update);
        let written = serde_json::to_value(&receipt).unwrap();
        assert_eq!(written["installed_at"], "x");
    }

    #[cfg(unix)]
    #[test]
    fn swap_in_keeps_the_previous_binary() {
        let home = tempfile::tempdir().unwrap();
        let paths = InstallPaths::new(home.path().to_path_buf());
        fs::create_dir_all(paths.bin_dir()).unwrap();
        fs::write(paths.exe(), "old").unwrap();
        let mut new = temp_file(&paths.bin_dir()).unwrap();
        new.write_all(b"new").unwrap();

        swap_in(new.into_temp_path(), &paths).unwrap();

        assert_eq!(fs::read_to_string(paths.exe()).unwrap(), "new");
        assert_eq!(fs::read_to_string(paths.previous_exe()).unwrap(), "old");
        let leftovers: Vec<_> = fs::read_dir(paths.bin_dir())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".codemod-update-")
            })
            .collect();
        assert!(leftovers.is_empty());
    }
}
