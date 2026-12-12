//! Perf research prototype: function summaries kept between runs.
//!
//! Switched on by `CODEMOD_SUMMARY_CACHE_DIR=<dir>`. The providers keep the
//! summaries they compute in a file named by a fingerprint of everything
//! besides the files read that a summary can depend on: the engine binary,
//! the provider settings and the whole workspace (how an import resolves can
//! turn on a file the summary never read, such as a barrel's re-exports).
//! Any change to the workspace starts cold; within a run, each summary is
//! taken only while the files it read are unchanged.

use std::path::{Path, PathBuf};

/// The file to keep `family`'s summaries in for this workspace, or None
/// when the switch is off or the workspace can't be read.
pub(crate) fn summaries_file(root: &Path, family: usize, settings: &str) -> Option<PathBuf> {
    let dir =
        PathBuf::from(std::env::var_os("CODEMOD_SUMMARY_CACHE_DIR")?)
            .join(hex(
                &blake3::hash(root.as_os_str().as_encoded_bytes()).as_bytes()[..8]
            ));
    let prefix = format!(
        "{family}-{}-",
        hex(&blake3::hash(settings.as_bytes()).as_bytes()[..4])
    );
    let file = dir.join(format!(
        "{prefix}{}.summaries",
        fingerprint(root, settings)?
    ));
    std::fs::create_dir_all(&dir).ok()?;
    // Older fingerprints of the same provider are stale.
    for entry in std::fs::read_dir(&dir).ok()?.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) && entry.path() != file {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    Some(file)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Hash of the engine, the settings and every file under `root` (by size
/// and modification time under `node_modules/` and `target/`).
fn fingerprint(root: &Path, settings: &str) -> Option<String> {
    let mut paths = Vec::new();
    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| e.file_name() != ".git")
    {
        let entry = entry.ok()?;
        if entry.file_type().is_file() {
            paths.push(entry.into_path());
        }
    }
    paths.sort();
    let stamp = |path: &Path| {
        std::fs::metadata(path)
            .map(|m| format!("{}:{:?}", m.len(), m.modified().ok()))
            .unwrap_or_default()
    };
    let hashes: Vec<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = paths
            .chunks(paths.len().div_ceil(4).max(1))
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|path| {
                            let installed = path.strip_prefix(root).is_ok_and(|rel| {
                                rel.components().any(|c| {
                                    matches!(
                                        c.as_os_str().to_str(),
                                        Some("node_modules" | "target")
                                    )
                                })
                            });
                            match std::fs::read(path) {
                                Ok(bytes) if !installed => {
                                    blake3::hash(&bytes).to_hex().to_string()
                                }
                                _ => stamp(path),
                            }
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        parts
            .into_iter()
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    let mut hasher = blake3::Hasher::new();
    let exe = std::env::current_exe()
        .map(|exe| stamp(&exe))
        .unwrap_or_default();
    hasher.update(format!("{exe}\0{settings}\0").as_bytes());
    for (path, hash) in paths.iter().zip(&hashes) {
        hasher.update(
            path.strip_prefix(root)
                .unwrap_or(path)
                .as_os_str()
                .as_encoded_bytes(),
        );
        hasher.update(format!("\0{hash}\0").as_bytes());
    }
    Some(hex(&hasher.finalize().as_bytes()[..16]))
}
