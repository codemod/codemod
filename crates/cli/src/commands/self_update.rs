use anyhow::{anyhow, bail, Result};
use clap::Args;
use semver::Version;

use crate::self_update::ownership::{self, Owner};
use crate::self_update::{
    auto, fetch_manifest, http_client, install, rollback, update_receipt, InstallPaths,
    ManifestRef, UpdateOutcome,
};

/// Update a codemod installed by the install script
#[derive(Args, Debug)]
pub struct Command {
    /// Install this exact version and stop updating automatically (a plain
    /// `self-update` resumes)
    #[arg(long, value_name = "VERSION", conflicts_with = "rollback")]
    version: Option<Version>,

    /// Switch back to the binary the last update replaced
    #[arg(long)]
    rollback: bool,

    /// Run quietly, as started by the daily update check
    #[arg(long, hide = true)]
    background: bool,
}

pub async fn handler(args: &Command) -> Result<()> {
    if args.background {
        return auto::run_background().await;
    }
    let paths =
        InstallPaths::from_env().ok_or_else(|| anyhow!("Could not find your home directory"))?;
    let owner = ownership::detect_current(&paths);
    if owner != Owner::Script {
        bail!("{}", ownership::update_hint(owner));
    }
    let state_dir =
        auto::state_dir().ok_or_else(|| anyhow!("Could not find your cache directory"))?;
    let _lock = match auto::Lock::acquire(&state_dir) {
        Some(lock) => lock,
        None => {
            eprintln!("Waiting for another codemod update to finish…");
            auto::Lock::wait(&state_dir, auto::LOCK_WAIT)
                .await
                .ok_or_else(|| {
                    anyhow!("Another codemod update is still running; try again later")
                })?
        }
    };

    if args.rollback {
        let version = rollback(&paths).await?;
        update_receipt(&paths, false, &version)?;
        println!("Rolled back to codemod {version}.");
        println!("Automatic updates are paused; run `codemod self-update` to resume.");
        return Ok(());
    }

    let manifest_ref = match &args.version {
        Some(version) => ManifestRef::Version(version.clone()),
        None => ManifestRef::Latest,
    };
    let manifest = fetch_manifest(&http_client()?, &manifest_ref).await?;
    auto::record_manifest(&state_dir, &manifest);
    let progress = |message: &str| eprintln!("{message}");
    let outcome = install(&paths, &manifest, args.version.is_some(), &progress).await?;
    let installed = match &outcome {
        UpdateOutcome::UpToDate(version) => version,
        UpdateOutcome::Updated { to, .. } => to,
    };
    update_receipt(&paths, args.version.is_none(), installed)?;
    match outcome {
        UpdateOutcome::UpToDate(version) => match &args.version {
            Some(_) => println!("codemod {version} is already installed."),
            None => println!("codemod {version} is the latest release."),
        },
        UpdateOutcome::Updated { from, to } => {
            println!("Updated codemod {from} -> {to}.");
            if args.version.is_some() {
                println!("Automatic updates are paused; run `codemod self-update` to resume.");
            }
        }
    }
    Ok(())
}
