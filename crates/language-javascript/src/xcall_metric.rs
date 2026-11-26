//! Prototype measurement: one-hop cross-call steps in `sources` / `uses`.
//!
//! ```sh
//! XCALL_CORPUS_DIR=/path/to/repos XCALL_SCOPE=workspace|file \
//!   cargo test --release -p language-javascript xcall_metric -- --ignored --nocapture
//! ```

use crate::accurate::AccurateAnalyzer;
use crate::flow_query::FlowHost;
use crate::lightweight::LightweightAnalyzer;
use language_flow::xcall_measure::measure;
use std::path::{Path, PathBuf};
use std::time::Instant;

const EXTENSIONS: &[&str] = &["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"];

fn source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if name.starts_with('.')
                || matches!(
                    name.as_str(),
                    "node_modules" | "dist" | "build" | "coverage"
                )
            {
                continue;
            }
            source_files(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| EXTENSIONS.contains(&e.to_string_lossy().as_ref()))
        {
            out.push(path);
        }
    }
}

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
        let mut files = Vec::new();
        source_files(&root, &mut files);
        files.sort();
        if files.is_empty() {
            continue;
        }
        let report = if scope == "file" {
            let analyzer = LightweightAnalyzer::new();
            let started = Instant::now();
            let mut loaded = Vec::new();
            for file in &files {
                let Ok(content) = std::fs::read_to_string(file) else {
                    continue;
                };
                if analyzer.process_file_with_flow(file, &content).is_ok() {
                    loaded.push(file.clone());
                }
            }
            let load = started.elapsed();
            measure(
                &analyzer,
                &loaded,
                &format!("{name} js file"),
                load,
                sample,
                false,
            )
        } else {
            let analyzer = AccurateAnalyzer::new(root.clone());
            let started = Instant::now();
            let ws: Vec<PathBuf> = analyzer
                .workspace_files()
                .into_iter()
                .filter(|f| !f.components().any(|c| c.as_os_str() == "node_modules"))
                .filter(|f| analyzer.flow(f).is_some())
                .collect();
            let load = started.elapsed();
            measure(
                &analyzer,
                &ws,
                &format!("{name} js workspace"),
                load,
                sample,
                true,
            )
        };
        print!("{}", report.render());
    }
}
