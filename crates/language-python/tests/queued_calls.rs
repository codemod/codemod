//! Calls that queue a function to run later (Celery's `task.delay(x)`,
//! `task.apply_async(...)`, `task.s(x)`, FastAPI's
//! `background_tasks.add_task(fn, x)`) are call-graph edges `via: "queue"`:
//! the arguments flow into the task's parameters, but the call's result is
//! not what the task returns.

use language_core::{
    ByteRange, CallEdgeKind, CallGraphDirection, CallGraphOptions, FlowDirection, FlowOptions,
    SemanticProvider,
};
use language_python::RuffSemanticProvider;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const CELERY: &str = "def shared_task(fn):
    return fn


def chain(*signatures):
    return signatures
";

const FASTAPI: &str = "class BackgroundTasks:
    def __init__(self):
        self.tasks = []

    def add_task(self, func, *args, **kwargs):
        self.tasks.append((func, args, kwargs))
";

const TASKS: &str = "from celery import shared_task


@shared_task
def send_tactical_report(incident_id, channel=\"ops\"):
    return incident_id


@shared_task
def archive(record_id):
    return record_id
";

const ROUTES: &str = "from celery import chain
from fastapi import BackgroundTasks
from tasks import archive, send_tactical_report


async def report(incident, chan, background_tasks: BackgroundTasks):
    rid = incident.id
    send_tactical_report.delay(rid)
    send_tactical_report.apply_async((rid,), {\"channel\": chan}, countdown=5)
    background_tasks.add_task(archive, incident.key)
    chain(send_tactical_report.s(incident.ref), archive.si(incident.ref))()
    handle = send_tactical_report.delay(incident.other)
    archive(incident.direct)
    return handle
";

struct Fixture {
    _dir: TempDir,
    root: PathBuf,
    provider: RuffSemanticProvider,
}

fn fixture() -> Fixture {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for (name, text) in [
        ("celery/__init__.py", CELERY),
        ("fastapi/__init__.py", FASTAPI),
        ("tasks.py", TASKS),
        ("routes.py", ROUTES),
    ] {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    Fixture {
        provider: RuffSemanticProvider::workspace_scope(root.clone()),
        root,
        _dir: dir,
    }
}

fn range_of(text: &str, needle: &str, name: &str) -> ByteRange {
    assert_eq!(
        text.matches(needle).count(),
        1,
        "`{needle}` should occur once"
    );
    let start = text.find(needle).unwrap() + needle.rfind(name).unwrap();
    ByteRange::new(start as u32, (start + name.len()) as u32)
}

fn slice(path: &Path, range: ByteRange) -> String {
    fs::read_to_string(path).unwrap()[range.start as usize..range.end as usize].to_string()
}

/// (call site text, callee name, how) for the call graph from a range.
fn call_graph(
    f: &Fixture,
    file: &str,
    range: ByteRange,
    direction: CallGraphDirection,
) -> Vec<(String, Option<String>, bool, CallEdgeKind)> {
    let found = f
        .provider
        .get_call_graph(
            &f.root.join(file),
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
        .map(|entry| {
            let (path, site) = entry.call_site.as_ref().unwrap();
            (
                slice(path, *site),
                entry.name.clone(),
                entry.resolved,
                entry.via,
            )
        })
        .collect();
    entries.sort_by(|a, b| (&a.0, &a.1, a.3.as_str()).cmp(&(&b.0, &b.1, b.3.as_str())));
    entries
}

#[test]
fn queued_calls_are_callees_via_queue() {
    let f = fixture();
    let report = range_of(ROUTES, "async def report", "report");
    let callees = call_graph(&f, "routes.py", report, CallGraphDirection::Callees);
    let to = |site: &str, name: &str| {
        callees
            .iter()
            .filter(|(s, n, resolved, _)| s == site && n.as_deref() == Some(name) && *resolved)
            .map(|(_, _, _, via)| *via)
            .collect::<Vec<_>>()
    };
    let queue = vec![CallEdgeKind::Queue];
    assert_eq!(
        to("send_tactical_report.delay(rid)", "send_tactical_report"),
        queue
    );
    assert_eq!(
        to(
            "send_tactical_report.apply_async((rid,), {\"channel\": chan}, countdown=5)",
            "send_tactical_report"
        ),
        queue
    );
    assert_eq!(
        to(
            "background_tasks.add_task(archive, incident.key)",
            "archive"
        ),
        queue
    );
    assert_eq!(
        to(
            "send_tactical_report.s(incident.ref)",
            "send_tactical_report"
        ),
        queue
    );
    assert_eq!(to("archive.si(incident.ref)", "archive"), queue);
    // A plain call is still direct.
    assert_eq!(
        to("archive(incident.direct)", "archive"),
        vec![CallEdgeKind::Direct]
    );
    // `add_task` is not reported as the callee: the queued function is.
    assert!(
        !callees
            .iter()
            .any(|(_, n, _, _)| n.as_deref() == Some("add_task")),
        "{callees:#?}"
    );
}

#[test]
fn callers_of_a_task_include_the_queued_calls() {
    let f = fixture();
    let task = range_of(TASKS, "def send_tactical_report", "send_tactical_report");
    let callers = call_graph(&f, "tasks.py", task, CallGraphDirection::Callers);
    let sites: Vec<(&str, CallEdgeKind)> = callers
        .iter()
        .map(|(site, _, _, via)| (site.as_str(), *via))
        .collect();
    for site in [
        "send_tactical_report.delay(rid)",
        "send_tactical_report.apply_async((rid,), {\"channel\": chan}, countdown=5)",
        "send_tactical_report.s(incident.ref)",
        "send_tactical_report.delay(incident.other)",
    ] {
        assert!(
            sites.contains(&(site, CallEdgeKind::Queue)),
            "{site} in {sites:#?}"
        );
    }
    let archive = range_of(TASKS, "def archive", "archive");
    let callers = call_graph(&f, "tasks.py", archive, CallGraphDirection::Callers);
    let sites: Vec<(&str, CallEdgeKind)> = callers
        .iter()
        .map(|(site, _, _, via)| (site.as_str(), *via))
        .collect();
    assert!(sites.contains(&(
        "background_tasks.add_task(archive, incident.key)",
        CallEdgeKind::Queue
    )));
    assert!(sites.contains(&("archive(incident.direct)", CallEdgeKind::Direct)));
}

/// Every (file name, node text) a walk from `range` reaches.
fn reached(
    f: &Fixture,
    file: &str,
    range: ByteRange,
    direction: FlowDirection,
) -> Vec<(String, String)> {
    let found = f
        .provider
        .get_data_flow(
            &f.root.join(file),
            range,
            FlowOptions {
                direction,
                interprocedural: true,
                ..Default::default()
            },
        )
        .unwrap();
    found
        .files
        .iter()
        .flat_map(|file| {
            let name = file.file_path.file_name().unwrap().to_string_lossy();
            file.steps.iter().map(move |step| {
                (
                    name.to_string(),
                    file.content[step.range.start as usize..step.range.end as usize].to_string(),
                )
            })
        })
        .collect()
}

#[test]
fn arguments_of_a_queued_call_flow_into_the_task() {
    let f = fixture();
    let rid = range_of(ROUTES, "rid = incident.id", "rid");
    let found = reached(&f, "routes.py", rid, FlowDirection::Forward);
    assert!(
        found.contains(&("tasks.py".to_string(), "incident_id".to_string())),
        "{found:#?}"
    );
    // Packed in apply_async's kwargs dict: the keyword parameter.
    let chan = range_of(ROUTES, "{\"channel\": chan}", "chan");
    let found = reached(&f, "routes.py", chan, FlowDirection::Forward);
    assert!(
        found.contains(&("tasks.py".to_string(), "channel".to_string())),
        "{found:#?}"
    );
    // add_task's arguments after the function.
    let key = range_of(ROUTES, "incident.key", "incident.key");
    let found = reached(&f, "routes.py", key, FlowDirection::Forward);
    assert!(
        found.contains(&("tasks.py".to_string(), "record_id".to_string())),
        "{found:#?}"
    );
    // And backward, from the task's parameter to the queued arguments.
    let param = range_of(TASKS, "def archive(record_id)", "record_id");
    let found = reached(&f, "tasks.py", param, FlowDirection::Backward);
    assert!(
        found.contains(&("routes.py".to_string(), "incident.key".to_string())),
        "{found:#?}"
    );
}

#[test]
fn a_queued_call_does_not_return_what_the_task_returns() {
    let f = fixture();
    let handle = range_of(ROUTES, "return handle", "handle");
    let found = reached(&f, "routes.py", handle, FlowDirection::Backward);
    assert!(
        found.iter().all(|(file, _)| file == "routes.py"),
        "{found:#?}"
    );
    // Forward from a queued argument, the task's return does not come back
    // out of the call it was queued by.
    let other = range_of(ROUTES, "incident.other", "incident.other");
    let found = reached(&f, "routes.py", other, FlowDirection::Forward);
    assert!(
        found.contains(&("tasks.py".to_string(), "incident_id".to_string())),
        "{found:#?}"
    );
    assert!(
        !found.contains(&("routes.py".to_string(), "handle".to_string())),
        "{found:#?}"
    );
}
