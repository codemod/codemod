//! Who may replace the running binary.
//!
//! Only a script install updates itself: the receipt says `script` and the
//! running executable is the one in `~/.codemod/bin`. Package managers keep
//! their own records of what they installed, so a binary they own is never
//! replaced; the CLI prints their update command instead.

use std::path::{Component, Path};

use super::{InstallPaths, Receipt, INSTALL_COMMAND};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Owner {
    Script,
    /// Run through `npx`, from npm's cache.
    Npx,
    /// A global or project install by npm, pnpm, Yarn or Bun.
    NodePackage,
    Homebrew,
    Cargo,
    Unknown,
}

/// Decides from the running executable's path (resolved through symlinks),
/// where the script install would put it, and the install receipt.
pub(crate) fn detect(exe: &Path, script_exe: &Path, receipt: Option<&Receipt>) -> Owner {
    if exe == script_exe {
        return if receipt.is_some_and(Receipt::is_script) {
            Owner::Script
        } else {
            Owner::Unknown
        };
    }
    let names: Vec<String> = exe
        .components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name.to_string_lossy().to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    let has = |name: &str| names.iter().any(|component| component == name);
    if has("_npx") {
        Owner::Npx
    } else if has("node_modules") {
        Owner::NodePackage
    } else if has("cellar") || has("homebrew") || has(".linuxbrew") {
        Owner::Homebrew
    } else if names
        .windows(2)
        .any(|pair| pair[0] == ".cargo" && pair[1] == "bin")
    {
        Owner::Cargo
    } else {
        Owner::Unknown
    }
}

/// The owner of the running executable.
pub(crate) fn detect_current(paths: &InstallPaths) -> Owner {
    let Some(exe) = std::env::current_exe()
        .ok()
        .and_then(|exe| dunce::canonicalize(exe).ok())
    else {
        return Owner::Unknown;
    };
    let script_exe = dunce::canonicalize(paths.exe()).unwrap_or_else(|_| paths.exe());
    detect(&exe, &script_exe, Receipt::read(&paths.receipt()).as_ref())
}

/// How to update a binary this CLI may not replace.
pub(crate) fn update_hint(owner: Owner) -> String {
    let exe = std::env::current_exe()
        .map(|exe| exe.display().to_string())
        .unwrap_or_else(|_| "codemod".to_string());
    match owner {
        Owner::Script => "Run `codemod self-update`.".to_string(),
        Owner::Npx => "This codemod runs through npx, which runs the version you ask for: \
             `npx codemod@<version>`."
            .to_string(),
        Owner::NodePackage => format!(
            "{exe} was installed by a Node.js package manager. Update it with \
             `npm install -g codemod` (or your package manager's equivalent), \
             or switch to the script install: `{INSTALL_COMMAND}`."
        ),
        Owner::Homebrew => {
            format!("{exe} was installed by Homebrew. Update it with `brew upgrade codemod`.")
        }
        Owner::Cargo => format!(
            "{exe} was installed by cargo. Update it with \
             `cargo install --locked --git https://github.com/codemod/codemod codemod`."
        ),
        Owner::Unknown => format!(
            "{exe} was not installed by the codemod install script, so it cannot update \
             itself. Update it the way you installed it, or install with `{INSTALL_COMMAND}`."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn receipt(method: &str) -> Receipt {
        serde_json::from_value(serde_json::json!({ "method": method })).unwrap()
    }

    const SCRIPT_EXE: &str = "/home/ada/.codemod/bin/codemod";

    fn owner(exe: &str, receipt: Option<&Receipt>) -> Owner {
        detect(&PathBuf::from(exe), &PathBuf::from(SCRIPT_EXE), receipt)
    }

    #[test]
    fn the_script_binary_with_a_script_receipt_is_a_script_install() {
        assert_eq!(owner(SCRIPT_EXE, Some(&receipt("script"))), Owner::Script);
    }

    #[test]
    fn the_script_location_without_a_script_receipt_is_not_ours() {
        assert_eq!(owner(SCRIPT_EXE, None), Owner::Unknown);
        assert_eq!(owner(SCRIPT_EXE, Some(&receipt("manual"))), Owner::Unknown);
    }

    #[test]
    fn a_script_receipt_does_not_claim_binaries_elsewhere() {
        let script = receipt("script");
        for (exe, expected) in [
            (
                "/usr/local/lib/node_modules/@codemod.com/cli-darwin-arm64/codemod",
                Owner::NodePackage,
            ),
            (
                "/home/ada/.local/share/pnpm/global/5/node_modules/.pnpm/@codemod.com+cli-linux-x64-gnu@2.1.0/node_modules/@codemod.com/cli-linux-x64-gnu/codemod",
                Owner::NodePackage,
            ),
            (
                "/home/ada/.npm/_npx/0123abcd/node_modules/@codemod.com/cli-linux-x64-gnu/codemod",
                Owner::Npx,
            ),
            ("/opt/homebrew/Cellar/codemod/2.1.0/bin/codemod", Owner::Homebrew),
            (
                "/home/linuxbrew/.linuxbrew/Cellar/codemod/2.1.0/bin/codemod",
                Owner::Homebrew,
            ),
            ("/home/ada/.cargo/bin/codemod", Owner::Cargo),
            ("/usr/local/bin/codemod", Owner::Unknown),
            ("/home/ada/codemod/target/release/codemod", Owner::Unknown),
        ] {
            assert_eq!(owner(exe, Some(&script)), expected, "{exe}");
        }
    }
}
