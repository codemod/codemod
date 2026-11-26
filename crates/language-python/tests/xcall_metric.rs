//! Prototype measurement: one-hop cross-call steps in `sources` / `uses`.
//!
//! ```sh
//! XCALL_CORPUS_DIR=/path/to/repos XCALL_SCOPE=workspace|file \
//!   cargo test --release -p language-python --test xcall_metric -- --ignored --nocapture
//! ```

use language_flow::query::FlowHost;
use language_flow::xcall_measure::measure;
use language_python::PyFlow;
use std::path::PathBuf;
use std::time::Instant;

#[test]
#[ignore]
fn xcall_metric() {
    let Ok(dir) = std::env::var("XCALL_CORPUS_DIR") else {
        return;
    };
    let scope = std::env::var("XCALL_SCOPE").unwrap_or_else(|_| "workspace".into());
    let sample: usize = std::env::var("XCALL_SAMPLE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let only = std::env::var("XCALL_ONLY").ok();
    let mut repos: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    repos.sort();
    for root in repos {
        let name = root.file_name().unwrap().to_string_lossy().to_string();
        if only
            .as_ref()
            .is_some_and(|o| !o.split(',').any(|x| x == name))
        {
            continue;
        }
        let root = std::fs::canonicalize(&root).unwrap();
        let workspace = PyFlow::new(Some(root.clone()));
        let files: Vec<PathBuf> = workspace.workspace_files();
        if files.is_empty() {
            continue;
        }
        let report = if scope == "file" {
            let host = PyFlow::new(None);
            let started = Instant::now();
            let mut loaded = Vec::new();
            for file in &files {
                let Ok(content) = std::fs::read_to_string(file) else {
                    continue;
                };
                host.update(file, &content);
                if host.flow(file).is_some() {
                    loaded.push(file.clone());
                }
            }
            let load = started.elapsed();
            measure(
                &host,
                &loaded,
                &format!("{name} py file"),
                load,
                sample,
                false,
            )
        } else {
            let started = Instant::now();
            let loaded: Vec<PathBuf> = files
                .into_iter()
                .filter(|f| workspace.flow(f).is_some())
                .collect();
            let load = started.elapsed();
            measure(
                &workspace,
                &loaded,
                &format!("{name} py workspace"),
                load,
                sample,
                true,
            )
        };
        print!("{}", report.render());
    }
}
