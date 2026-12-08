//! Automatic updates for script installs.
//!
//! At most once a day a command starts a detached `codemod self-update
//! --background` and carries on without waiting; the new binary takes effect
//! on the next run. Agent hooks (`codemod proxy --hook …`) go through the
//! same path, so people who only use codemod through an agent stay current
//! too, and a hook never waits on the network.

use anyhow::Result;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::ownership::{self, Owner};
use super::{
    current_version, fetch_manifest, http_client, install, update_receipt, write_atomically,
    InstallPaths, ManifestRef, Receipt, UpdateOutcome,
};
use crate::utils::interactive::in_ci;

pub(crate) const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// An update holding the lock longer than this has died.
const LOCK_STALE_AFTER: Duration = Duration::from_secs(15 * 60);
/// How long `codemod self-update` waits for a running update to finish.
pub(crate) const LOCK_WAIT: Duration = Duration::from_secs(5 * 60);

/// `<cache dir>/codemod/self-update.json`: when a check last started and
/// what the manifest said then.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct State {
    /// Unix seconds.
    #[serde(default)]
    pub last_check: Option<u64>,
    #[serde(default)]
    pub latest_version: Option<Version>,
    #[serde(default)]
    pub minimum_version: Option<Version>,
}

impl State {
    fn path(dir: &Path) -> PathBuf {
        dir.join("self-update.json")
    }

    pub(crate) fn load(dir: &Path) -> Self {
        fs::read_to_string(Self::path(dir))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub(crate) fn save(&self, dir: &Path) -> Result<()> {
        write_atomically(&Self::path(dir), &serde_json::to_vec_pretty(self)?)
    }
}

pub(crate) fn state_dir() -> Option<PathBuf> {
    dirs::cache_dir().map(|dir| dir.join("codemod"))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

/// Whether a day has passed since the last check. A check stamped in the
/// future (the clock moved back) is due, so one bad timestamp cannot stop
/// updates.
pub(crate) fn check_due(now: u64, last_check: Option<u64>) -> bool {
    match last_check {
        None => true,
        Some(last) => now < last || now - last >= CHECK_INTERVAL.as_secs(),
    }
}

/// `CODEMOD_NO_AUTO_UPDATE` set to anything but empty, `0` or `false`.
fn opted_out(value: Option<&str>) -> bool {
    value.map(str::trim).is_some_and(|value| {
        !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false")
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    Nothing,
    /// Start a detached update and carry on.
    Background,
    /// The running version is below the release's `minimum_version`: update
    /// before running the command.
    Foreground,
}

pub(crate) struct Inputs<'a> {
    pub ci: Option<&'a str>,
    pub no_auto_update: Option<&'a str>,
    pub owner: Owner,
    pub receipt: Option<&'a Receipt>,
    pub state: &'a State,
    pub now: u64,
    pub current: &'a Version,
    pub interactive: bool,
}

pub(crate) fn decide(inputs: &Inputs) -> Action {
    if in_ci(inputs.ci) || opted_out(inputs.no_auto_update) || inputs.owner != Owner::Script {
        return Action::Nothing;
    }
    if !inputs
        .receipt
        .is_some_and(|receipt| receipt.is_script() && receipt.auto_update)
    {
        return Action::Nothing;
    }
    let below_minimum = inputs
        .state
        .minimum_version
        .as_ref()
        .is_some_and(|minimum| inputs.current < minimum);
    if below_minimum && inputs.interactive {
        Action::Foreground
    } else if check_due(inputs.now, inputs.state.last_check) {
        Action::Background
    } else {
        Action::Nothing
    }
}

/// Whether someone is at the terminal waiting on this command, so it may
/// update in the foreground: terminals on every stream, no CI, and nothing
/// on the command line asking for an unattended run.
pub(crate) fn attended() -> bool {
    use std::io::IsTerminal;
    crate::utils::interactive::is_interactive(false)
        && std::io::stdout().is_terminal()
        && !unattended_invocation(std::env::args().skip(1))
}

/// `--no-interactive`, machine-readable output (`--format json`, `jsonl`)
/// or a control channel (`--control`), anywhere on the command line: implicit
/// package runs (`codemod @org/pkg --no-interactive`) are not parsed yet when
/// this is decided.
fn unattended_invocation(args: impl IntoIterator<Item = String>) -> bool {
    let args: Vec<String> = args.into_iter().collect();
    args.iter().enumerate().any(|(i, arg)| match arg.as_str() {
        "--no-interactive" | "--control" => true,
        "--format" => args.get(i + 1).is_some_and(|format| format != "text"),
        _ => {
            arg.starts_with("--control=")
                || arg
                    .strip_prefix("--format=")
                    .is_some_and(|format| format != "text")
        }
    })
}

/// Runs before every command but `self-update`. Never fails the command.
pub(crate) async fn before_command(attended: bool) {
    let ci = std::env::var("CI").ok();
    let no_auto_update = std::env::var("CODEMOD_NO_AUTO_UPDATE").ok();
    // The cheap checks first: most runs stop at the missing receipt.
    if in_ci(ci.as_deref()) || opted_out(no_auto_update.as_deref()) {
        return;
    }
    let Some(paths) = InstallPaths::from_env() else {
        return;
    };
    let Some(receipt) = Receipt::read(&paths.receipt()) else {
        return;
    };
    let Some(dir) = state_dir() else {
        return;
    };
    let mut state = State::load(&dir);
    let current = current_version();
    let action = decide(&Inputs {
        ci: ci.as_deref(),
        no_auto_update: no_auto_update.as_deref(),
        owner: ownership::detect_current(&paths),
        receipt: Some(&receipt),
        state: &state,
        now: now(),
        current: &current,
        interactive: attended,
    });
    match action {
        Action::Nothing => {}
        Action::Background => {
            // Stamp before spawning, so a burst of agent hooks starts one update.
            state.last_check = Some(now());
            if let Err(error) = state.save(&dir) {
                log::debug!("Could not record the update check: {error}");
                return;
            }
            if let Err(error) = spawn_background(&paths.exe()) {
                log::debug!("Could not start a background update: {error}");
            }
        }
        Action::Foreground => update_in_foreground(&paths, &dir, &state).await,
    }
}

fn spawn_background(exe: &Path) -> std::io::Result<()> {
    let mut command = std::process::Command::new(exe);
    command
        .args(["self-update", "--background"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(unix)]
    {
        // Its own process group: Ctrl-C in the terminal, or an agent killing
        // a hook's group, does not stop an update halfway.
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    // Not waited for: it outlives this command.
    command.spawn().map(drop)
}

async fn update_in_foreground(paths: &InstallPaths, dir: &Path, state: &State) {
    let current = current_version();
    let minimum = state
        .minimum_version
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_default();
    eprintln!(
        "codemod {current} is older than the oldest supported version, {minimum}. Updating first…"
    );
    let progress = |message: &str| eprintln!("{message}");
    // A background update already running will do the same; let it.
    let Some(lock) = Lock::acquire(dir) else {
        return;
    };
    let result = async {
        let manifest = fetch_manifest(&http_client()?, &ManifestRef::Latest).await?;
        record_manifest(dir, &manifest);
        let outcome = install(paths, &manifest, false, &progress).await?;
        if let UpdateOutcome::Updated { to, .. } = &outcome {
            update_receipt(paths, true, to)?;
        }
        anyhow::Ok(outcome)
    }
    .await;
    // Released before the re-exec, which never returns to drop it.
    drop(lock);
    match result {
        Ok(UpdateOutcome::Updated { to, .. }) => {
            eprintln!("Updated codemod to {to}.");
            reexec(&paths.exe());
        }
        Ok(UpdateOutcome::UpToDate(_)) => {}
        Err(error) => {
            eprintln!("Could not update codemod: {error:#}. Continuing with {current}.");
        }
    }
}

/// Runs the command again with the updated binary.
fn reexec(exe: &Path) {
    let mut command = std::process::Command::new(exe);
    command
        .args(std::env::args_os().skip(1))
        .env("CODEMOD_NO_AUTO_UPDATE", "1");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = command.exec();
        eprintln!("Could not restart codemod: {error}");
    }
    #[cfg(not(unix))]
    match command.status() {
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(error) => eprintln!("Could not restart codemod: {error}"),
    }
}

pub(crate) fn record_manifest(dir: &Path, manifest: &super::Manifest) {
    let mut state = State::load(dir);
    state.last_check = Some(now());
    state.latest_version = Some(manifest.version.clone());
    state.minimum_version = manifest.minimum_version.clone();
    if let Err(error) = state.save(dir) {
        log::debug!("Could not record the update check: {error}");
    }
}

/// `codemod self-update --background`: what [`before_command`] starts. It
/// writes nothing to the terminal; the outcome goes to
/// `<cache dir>/codemod/self-update.log`.
pub(crate) async fn run_background() -> Result<()> {
    let (Some(paths), Some(dir)) = (InstallPaths::from_env(), state_dir()) else {
        return Ok(());
    };
    if ownership::detect_current(&paths) != Owner::Script {
        return Ok(());
    }
    let Some(_lock) = Lock::acquire(&dir) else {
        return Ok(());
    };
    // Checked under the lock: a `--version` pin or `--rollback` that finished
    // since this update was started turned automatic updates off.
    if !Receipt::read(&paths.receipt()).is_some_and(|receipt| receipt.auto_update) {
        return Ok(());
    }
    let result = async {
        let manifest = fetch_manifest(&http_client()?, &ManifestRef::Latest).await?;
        record_manifest(&dir, &manifest);
        let outcome = install(&paths, &manifest, false, &|_| {}).await?;
        if let UpdateOutcome::Updated { to, .. } = &outcome {
            update_receipt(&paths, true, to)?;
        }
        anyhow::Ok(outcome)
    }
    .await;
    let line = match &result {
        Ok(UpdateOutcome::Updated { from, to }) => format!("updated {from} -> {to}"),
        Ok(UpdateOutcome::UpToDate(version)) => format!("up to date ({version})"),
        Err(error) => format!("failed: {error:#}"),
    };
    let _ = write_atomically(
        &dir.join("self-update.log"),
        format!("{} {line}\n", chrono::Utc::now().to_rfc3339()).as_bytes(),
    );
    Ok(())
}

/// One update or rollback at a time, automatic or not, so neither undoes the
/// other's swap or receipt.
pub(crate) struct Lock(PathBuf);

impl Lock {
    pub(crate) fn acquire(dir: &Path) -> Option<Self> {
        let path = dir.join("self-update.lock");
        fs::create_dir_all(dir).ok()?;
        for _ in 0..2 {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    let _ = write!(file, "{}", std::process::id());
                    return Some(Self(path));
                }
                Err(_) => {
                    let stale = fs::metadata(&path)
                        .and_then(|metadata| metadata.modified())
                        .ok()
                        .and_then(|modified| modified.elapsed().ok())
                        .is_some_and(|age| age > LOCK_STALE_AFTER);
                    if !stale {
                        return None;
                    }
                    let _ = fs::remove_file(&path);
                }
            }
        }
        None
    }
}

impl Lock {
    /// Waits up to `timeout` for a running update to finish.
    pub(crate) async fn wait(dir: &Path, timeout: Duration) -> Option<Self> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            if let Some(lock) = Self::acquire(dir) {
                return Some(lock);
            }
            if tokio::time::Instant::now() >= deadline {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 24 * 60 * 60;
    const NOW: u64 = 1_800_000_000;

    #[test]
    fn checks_at_most_once_a_day() {
        assert!(check_due(NOW, None));
        assert!(!check_due(NOW, Some(NOW)));
        assert!(!check_due(NOW, Some(NOW - DAY + 1)));
        assert!(check_due(NOW, Some(NOW - DAY)));
        assert!(check_due(NOW, Some(NOW - 30 * DAY)));
    }

    #[test]
    fn a_check_stamped_in_the_future_is_due() {
        assert!(check_due(NOW, Some(NOW + 60)));
    }

    fn script_receipt(auto_update: bool) -> Receipt {
        serde_json::from_value(serde_json::json!({
            "method": "script",
            "auto_update": auto_update,
        }))
        .unwrap()
    }

    struct Case {
        ci: Option<&'static str>,
        no_auto_update: Option<&'static str>,
        owner: Owner,
        receipt: Option<Receipt>,
        last_check: Option<u64>,
        minimum: Option<&'static str>,
        interactive: bool,
    }

    impl Default for Case {
        fn default() -> Self {
            Self {
                ci: None,
                no_auto_update: None,
                owner: Owner::Script,
                receipt: Some(script_receipt(true)),
                last_check: None,
                minimum: None,
                interactive: false,
            }
        }
    }

    fn decide_case(case: Case) -> Action {
        let state = State {
            last_check: case.last_check,
            latest_version: None,
            minimum_version: case.minimum.map(|minimum| Version::parse(minimum).unwrap()),
        };
        decide(&Inputs {
            ci: case.ci,
            no_auto_update: case.no_auto_update,
            owner: case.owner,
            receipt: case.receipt.as_ref(),
            state: &state,
            now: NOW,
            current: &Version::new(2, 1, 0),
            interactive: case.interactive,
        })
    }

    #[test]
    fn a_script_install_due_for_a_check_updates_in_the_background() {
        assert_eq!(decide_case(Case::default()), Action::Background);
        assert_eq!(
            decide_case(Case {
                last_check: Some(NOW - 60),
                ..Case::default()
            }),
            Action::Nothing
        );
    }

    #[test]
    fn opting_out_ci_and_pinned_installs_never_update() {
        for case in [
            Case {
                ci: Some("true"),
                ..Case::default()
            },
            Case {
                no_auto_update: Some("1"),
                ..Case::default()
            },
            Case {
                receipt: None,
                ..Case::default()
            },
            Case {
                receipt: Some(script_receipt(false)),
                ..Case::default()
            },
        ] {
            assert_eq!(decide_case(case), Action::Nothing);
        }
        assert_eq!(
            decide_case(Case {
                no_auto_update: Some("0"),
                ..Case::default()
            }),
            Action::Background
        );
    }

    #[test]
    fn binaries_owned_by_package_managers_never_update() {
        for owner in [
            Owner::Npx,
            Owner::NodePackage,
            Owner::Homebrew,
            Owner::Cargo,
            Owner::Unknown,
        ] {
            assert_eq!(
                decide_case(Case {
                    owner,
                    ..Case::default()
                }),
                Action::Nothing,
                "{owner:?}"
            );
        }
    }

    #[test]
    fn below_the_minimum_version_an_interactive_run_updates_first() {
        let below = || Case {
            minimum: Some("2.2.0"),
            last_check: Some(NOW - 60),
            ..Case::default()
        };
        assert_eq!(
            decide_case(Case {
                interactive: true,
                ..below()
            }),
            Action::Foreground
        );
        // Hooks and scripts never wait on a download.
        assert_eq!(decide_case(below()), Action::Nothing);
        assert_eq!(
            decide_case(Case {
                minimum: Some("2.1.0"),
                interactive: true,
                ..below()
            }),
            Action::Nothing
        );
    }

    #[test]
    fn unattended_flags_rule_out_a_foreground_update() {
        let unattended =
            |args: &[&str]| unattended_invocation(args.iter().map(|arg| arg.to_string()));
        for args in [
            &["workflow", "run", "--no-interactive"][..],
            &["@org/pkg", "--no-interactive"],
            &["workflow", "run", "--format", "jsonl"],
            &["workflow", "status", "--format=json"],
            &["workflow", "run", "--control"],
        ] {
            assert!(unattended(args), "{args:?}");
        }
        for args in [
            &["workflow", "run"][..],
            &["search", "react", "--format", "text"],
        ] {
            assert!(!unattended(args), "{args:?}");
        }
    }

    #[tokio::test]
    async fn a_manual_update_waits_for_a_running_update_to_finish() {
        let dir = tempfile::tempdir().unwrap();
        let background = Lock::acquire(dir.path()).unwrap();
        let finished = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            drop(background);
        });

        assert!(Lock::wait(dir.path(), Duration::from_secs(5))
            .await
            .is_some());
        finished.await.unwrap();
    }

    #[tokio::test]
    async fn a_manual_update_gives_up_on_a_lock_that_stays_held() {
        let dir = tempfile::tempdir().unwrap();
        let _background = Lock::acquire(dir.path()).unwrap();
        assert!(Lock::wait(dir.path(), Duration::from_millis(300))
            .await
            .is_none());
    }

    #[test]
    fn only_one_update_holds_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        let first = Lock::acquire(dir.path());
        assert!(first.is_some());
        assert!(Lock::acquire(dir.path()).is_none());
        drop(first);
        assert!(Lock::acquire(dir.path()).is_some());
    }
}
