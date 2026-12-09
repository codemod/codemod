//! `setTimeout(fn)`, `queueMicrotask(fn)`, `process.nextTick(fn)` and the
//! like queue `fn` to run later: a call-graph edge `via: "queue"` (not a
//! callback), with the extra arguments flowing into its parameters. And
//! data-flow steps name the `return` statement or assignment behind them.

use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, FlowDirection, FlowEdgeKind,
    FlowOptions, SemanticProvider,
};
use language_javascript::OxcSemanticProvider;
use std::path::PathBuf;
use tempfile::TempDir;

const APP: &str = "function flush(batch) {
  return batch;
}

function tick() {}

export function schedule(items) {
  setTimeout(flush, 10, items);
  queueMicrotask(tick);
  process.nextTick(() => flush(items));
  requestAnimationFrame(tick);
  flush(items);
}

export function pick(pg, table) {
  let sql = `SELECT * FROM ${table}`;
  if (pg) {
    sql = `SELECT * FROM \"${table}\"`;
  }
  sql += \" LIMIT 10\";
  if (table) {
    return sql;
  }
  return null;
}
";

struct Fixture {
    _dir: TempDir,
    path: PathBuf,
    provider: OxcSemanticProvider,
}

fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    let root: PathBuf = dir.path().canonicalize().unwrap();
    let path = root.join("app.js");
    std::fs::write(&path, APP).unwrap();
    let provider = OxcSemanticProvider::workspace_scope(root);
    provider.notify_file_processed(&path, APP).unwrap();
    Fixture {
        _dir: dir,
        path,
        provider,
    }
}

fn at(needle: &str, name: &str) -> ByteRange {
    assert_eq!(
        APP.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let start = APP.find(needle).unwrap() + needle.rfind(name).unwrap();
    ByteRange::new(start as u32, (start + name.len()) as u32)
}

fn text(range: ByteRange) -> &'static str {
    &APP[range.start as usize..range.end as usize]
}

fn call_graph(
    f: &Fixture,
    range: ByteRange,
    direction: CallGraphDirection,
) -> Vec<(String, String, CallEdgeKind)> {
    let found = f
        .provider
        .get_call_graph(
            &f.path,
            range,
            CallGraphOptions {
                direction,
                ..Default::default()
            },
        )
        .unwrap();
    let mut entries: Vec<_> = found
        .files
        .iter()
        .flat_map(|file| &file.entries)
        .filter(|entry| entry.resolved)
        .map(|entry| {
            let site = entry.call_site.as_ref().unwrap().1;
            (
                text(site).to_string(),
                entry.name.clone().unwrap_or_default(),
                entry.via,
            )
        })
        .collect();
    entries.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    entries
}

#[test]
fn timers_and_microtasks_queue_their_function() {
    let f = fixture();
    let callees = call_graph(
        &f,
        at("export function schedule", "schedule"),
        CallGraphDirection::Callees,
    );
    let via = |site: &str, name: &str| {
        callees
            .iter()
            .filter(|(s, n, _)| s == site && n == name)
            .map(|(_, _, via)| *via)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        via("setTimeout(flush, 10, items)", "flush"),
        vec![CallEdgeKind::Queue]
    );
    assert_eq!(
        via("queueMicrotask(tick)", "tick"),
        vec![CallEdgeKind::Queue]
    );
    assert_eq!(
        via("requestAnimationFrame(tick)", "tick"),
        vec![CallEdgeKind::Queue]
    );
    assert_eq!(
        via("process.nextTick(() => flush(items))", ""),
        vec![CallEdgeKind::Queue],
        "{callees:#?}"
    );
    assert_eq!(via("flush(items)", "flush"), vec![CallEdgeKind::Direct]);

    let callers = call_graph(
        &f,
        at("function flush", "flush"),
        CallGraphDirection::Callers,
    );
    assert!(
        callers.contains(&(
            "setTimeout(flush, 10, items)".to_string(),
            "schedule".to_string(),
            CallEdgeKind::Queue
        )),
        "{callers:#?}"
    );
}

#[test]
fn a_timer_argument_flows_into_the_queued_function() {
    let f = fixture();
    let found = f
        .provider
        .get_data_flow(
            &f.path,
            at("setTimeout(flush, 10, items)", "items"),
            FlowOptions {
                direction: FlowDirection::Forward,
                interprocedural: true,
                ..Default::default()
            },
        )
        .unwrap();
    let texts: Vec<&str> = found
        .files
        .iter()
        .flat_map(|file| &file.steps)
        .map(|step| text(step.range))
        .collect();
    assert!(texts.contains(&"batch"), "{texts:#?}");
}

#[test]
fn steps_name_their_return_statement_and_assignments() {
    let f = fixture();
    let flow = |range, direction| {
        f.provider
            .get_data_flow(
                &f.path,
                range,
                FlowOptions {
                    direction,
                    ..Default::default()
                },
            )
            .unwrap()
            .files
            .into_iter()
            .flat_map(|file| file.steps)
            .map(|step| (text(step.range), step.via, step.statement.map(text)))
            .collect::<Vec<_>>()
    };
    let back = flow(at("return sql", "sql"), FlowDirection::Backward);
    let mut assigned: Vec<_> = back
        .iter()
        .filter(|(_, via, _)| *via == FlowEdgeKind::Assign)
        .map(|(_, _, statement)| *statement)
        .collect();
    assigned.sort();
    assert_eq!(
        assigned,
        vec![
            Some("sql += \" LIMIT 10\""),
            Some("sql = `SELECT * FROM \"${table}\"`"),
            Some("sql = `SELECT * FROM ${table}`"),
        ],
        "{back:#?}"
    );
    let forward = flow(at("return null", "null"), FlowDirection::Forward);
    let returns: Vec<_> = forward
        .iter()
        .filter(|(_, via, _)| *via == FlowEdgeKind::Return)
        .map(|(node, _, statement)| (node.starts_with("function pick"), *statement))
        .collect();
    assert_eq!(returns, vec![(true, Some("return null;"))], "{forward:#?}");
}
