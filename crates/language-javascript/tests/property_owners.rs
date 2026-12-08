//! Property links ask for the owners of every access named like the one
//! asked about, across the workspace. Those owners follow method calls by
//! values only, as the callers table does: following a receiver's declared
//! type inside, a call's result asks for its targets, which ask for the
//! receiver's type, which asks for call results again, each walk afresh.
//! On a value rebuilt from calls on itself in a loop (cal.com's slots.ts)
//! one `uses` of `{ set: jest.fn() }` took minutes.

use language_core::{ByteRange, FlowDirection, FlowOptions, SemanticProvider};
use language_javascript::OxcSemanticProvider;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tempfile::TempDir;

const MOCK: &str = "export const Mocked = {\n  redis: {\n    set: jest.fn(),\n  },\n};\n";

/// cal.com's slots.ts, cut down to the shape that took minutes.
const SLOTS: &str = r#"function corrected({ t }) {
  if (flag) {
  }
}
export function build(ranges, tz, n, min, prev, end, seen) {
  ranges.forEach((range) => {
    let t = range.start.utc().isAfter(min) ? range.start : min;
    t = t.set("second", 0).set("millisecond", 0);
    t = t.tz(tz);
    if (t.minute() % n !== 0) {
      t = corrected({ t });
    }
    if (prev) {
      if (end.isAfter(t)) {
        t = t.tz(tz);
      }
    }
    while (!t.add(n, "minutes").subtract(1, "second").utc().isAfter(range.end)) {
      if (seen.has(t)) {
        t = t.add(n, "minutes");
      }
      t = t.add(n, "minutes");
    }
  });
}
"#;

/// The texts of the steps one forward hop from the first `needle` in
/// `file`, sorted, and how long the query took.
fn uses(files: &[(&str, &str)], file: &str, needle: &str) -> (Vec<String>, Duration) {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    for (name, text) in files {
        std::fs::write(root.join(name), text).unwrap();
    }
    let provider = OxcSemanticProvider::workspace_scope(root.clone());
    let text = files.iter().find(|(name, _)| *name == file).unwrap().1;
    let start = text.find(needle).unwrap() as u32;
    let began = Instant::now();
    let found = provider
        .get_data_flow(
            &root.join(file),
            ByteRange::new(start, start + needle.len() as u32),
            FlowOptions {
                direction: FlowDirection::Forward,
                one_hop: true,
                ..Default::default()
            },
        )
        .unwrap();
    let took = began.elapsed();
    let mut steps: Vec<String> = found
        .files
        .iter()
        .flat_map(|f| {
            f.steps
                .iter()
                .map(|s| f.content[s.range.start as usize..s.range.end as usize].to_string())
        })
        .collect();
    steps.sort();
    (steps, took)
}

#[test]
fn owners_of_a_value_rebuilt_from_calls_on_itself_in_a_loop_resolve_quickly() {
    let files = [
        ("mock.ts", MOCK),
        ("slots.ts", SLOTS),
        ("other.ts", "export {};\n"),
    ];
    let (steps, took) = uses(&files, "mock.ts", "jest.fn()");
    // `set` is stored into the literal; no `.set` read is on that object.
    assert!(steps.iter().all(|s| !s.contains("t.set")), "{steps:#?}");
    assert!(took < Duration::from_secs(10), "{took:?}");
}
