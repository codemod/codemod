//! Reproducible demo against this repository, not a portable fixture.

use std::path::Path;
use std::time::Instant;

use language_javascript::api_diff::timeline::{timeline, EventKind, TimelineOptions};

#[test]
#[ignore = "requires the Codemod checkout's Git history"]
fn filemod_public_export_history() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let start = Instant::now();
    let trace = timeline(
        &root,
        "packages/filemod/src/unified-file-system.ts:UnifiedFileSystem",
        &TimelineOptions {
            from: None,
            to: Some("d33c0a37caac209929f1803de91ab714a802e7a0".into()),
        },
    )
    .unwrap();
    let elapsed = start.elapsed();
    assert!(trace
        .events
        .iter()
        .any(|event| event.kind == EventKind::Moved));
    assert!(trace
        .events
        .iter()
        .any(|event| event.kind == EventKind::Deleted));
    println!("{}", serde_json::to_string_pretty(&trace).unwrap());
    println!(
        "Timeline query time: {:.3} ms",
        elapsed.as_secs_f64() * 1_000.
    );
}
