//! Measurement (not shipped): what following values across calls with
//! function summaries costs in the `sources` / `uses` lookups, and what it
//! does to a crawl over them.
//! Called by ignored tests in language-javascript and language-python.

use crate::facts::FileFlow;
use crate::query::{data_flow, FlowHost};
use language_core::{ByteRange, Crossing, FlowDirection, FlowEdgeKind, FlowNodeKind, FlowOptions};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A lookup slower than this is reported with its node.
const SLOW: Duration = Duration::from_secs(2);
/// A crawl stops here (and counts as capped).
const CRAWL_NODES: usize = 200_000;
const CRAWL_TIME: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Series {
    pub times_us: Vec<u64>,
    pub edges: Vec<u32>,
}

impl Series {
    fn push(&mut self, time: Duration, edges: usize) {
        self.times_us.push(time.as_micros() as u64);
        self.edges.push(edges as u32);
    }
}

#[derive(Default)]
pub struct Report {
    pub label: String,
    pub files: usize,
    pub load: Duration,
    pub index_build: Option<Duration>,
    pub rss_kb: Vec<(String, u64)>,
    /// (lookup, off|on) -> series
    pub series: HashMap<(&'static str, &'static str), Series>,
    /// Cross-call part alone, per lookup.
    pub cross: HashMap<&'static str, Series>,
    /// Off, asked with maxDepth 1 instead of a full walk filtered to depth 1.
    pub depth1: HashMap<&'static str, Series>,
    pub nonempty_cross: HashMap<&'static str, usize>,
    pub slow: Vec<String>,
    pub mismatched_depth1: usize,
    /// (crawl name, mode) -> (reached, time, capped) per crawl
    pub crawls: HashMap<(String, &'static str), Vec<CrawlRun>>,
}

/// Nodes reached, time taken, and whether the crawl hit the cap.
pub type CrawlRun = (usize, Duration, bool);

fn status_kb(field: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with(field))
                .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
        })
        .unwrap_or(0)
}

type Step = (PathBuf, ByteRange, FlowEdgeKind, bool, Option<Crossing>);

/// How the lookups answer: `off`, no summaries; `on`, summaries with the
/// steps into callees and out to callers in the same lookups; `summary`,
/// summaries with only the edges that stay in the function (the steps
/// across calls would be a separate lookup the crawl leaves out).
const MODES: [&str; 3] = ["off", "on", "summary"];

/// The `sources` / `uses` lookup as the sandbox answers it: one hop.
fn lookup(
    host: &dyn FlowHost,
    path: &Path,
    range: ByteRange,
    dir: FlowDirection,
    mode: &str,
) -> Vec<Step> {
    let result = data_flow(
        host,
        path,
        range,
        FlowOptions {
            direction: dir,
            one_hop: true,
            across_calls: mode != "off",
            ..Default::default()
        },
    );
    let keep_crossing = mode != "summary";
    result
        .files
        .into_iter()
        .flat_map(|f| {
            let p = f.file_path;
            f.steps
                .into_iter()
                .map(move |s| (p.clone(), s.range, s.via, s.stop, s.crossing))
        })
        .filter(|s| keep_crossing || s.4.is_none())
        .collect()
}

/// The same answer the old way: a full walk filtered to depth 1.
fn depth1(host: &dyn FlowHost, path: &Path, range: ByteRange, dir: FlowDirection) -> usize {
    let result = data_flow(
        host,
        path,
        range,
        FlowOptions {
            direction: dir,
            ..Default::default()
        },
    );
    result
        .files
        .iter()
        .map(|f| f.steps.iter().filter(|s| s.depth == 1).count())
        .sum()
}

type Key = (PathBuf, ByteRange);

/// crawl(lookup, start, { stopAt }) as the sandbox runs it: breadth first;
/// a node is walked on from at most once before and once after stepping
/// into a callee; no step out to a function's callers after stepping in;
/// nothing past an edge marked stop.
fn crawl(
    host: &dyn FlowHost,
    start: Key,
    dir: FlowDirection,
    mode: &str,
    stop: &HashSet<Key>,
) -> (Vec<(Key, FlowEdgeKind, FlowNodeKind)>, Duration, bool) {
    let started = Instant::now();
    let mut seen: HashSet<Key> = HashSet::from([start.clone()]);
    let mut walked: HashSet<(Key, bool)> = HashSet::from([(start.clone(), false)]);
    let mut reached = Vec::new();
    let mut queue = VecDeque::from([(start, false)]);
    let mut capped = false;
    while let Some((key, inside)) = queue.pop_front() {
        if stop.contains(&key) {
            continue;
        }
        if reached.len() >= CRAWL_NODES || started.elapsed() > CRAWL_TIME {
            capped = true;
            break;
        }
        for (path, range, via, stops, crossing) in lookup(host, &key.0, key.1, dir, mode) {
            if inside && crossing == Some(Crossing::Out) {
                continue;
            }
            let target = (path, range);
            if seen.insert(target.clone()) {
                let kind = host
                    .flow(&target.0)
                    .and_then(|f| f.exact(range).map(|n| f.nodes[n as usize].kind))
                    .unwrap_or(FlowNodeKind::Expression);
                reached.push((target.clone(), via, kind));
            }
            if stops {
                continue;
            }
            let inside = inside || crossing == Some(Crossing::Into);
            if walked.insert((target.clone(), inside)) {
                queue.push_back((target, inside));
            }
        }
    }
    (reached, started.elapsed(), capped)
}

struct Watch {
    current: Arc<Mutex<(Instant, String, bool)>>,
}

impl Watch {
    fn start() -> Self {
        let current = Arc::new(Mutex::new((Instant::now(), String::new(), true)));
        let shared = Arc::clone(&current);
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(5));
            let (since, what, idle) = shared.lock().unwrap().clone();
            if idle {
                continue;
            }
            let took = since.elapsed();
            if took > Duration::from_secs(30) {
                eprintln!("STILL RUNNING after {took:?}: {what}");
            }
            if took > Duration::from_secs(300) {
                eprintln!("HARD CAP (300s) hit by {what}; aborting");
                std::process::exit(3);
            }
        });
        Watch { current }
    }
    fn begin(&self, what: impl FnOnce() -> String) {
        let mut c = self.current.lock().unwrap();
        *c = (Instant::now(), what(), false);
    }
    fn end(&self) {
        self.current.lock().unwrap().2 = true;
    }
}

fn line_of(flow: &FileFlow, host: &dyn FlowHost, path: &Path, range: ByteRange) -> String {
    let _ = flow;
    let line = host
        .content(path)
        .map(|c| {
            c[..(range.start as usize).min(c.len())]
                .matches('\n')
                .count()
                + 1
        })
        .unwrap_or(0);
    format!("{}:{line}", host.relative_path(path))
}

/// Every parameter binding, call and call argument (sources), every call
/// argument and returned value (uses), off and on; then crawls.
/// `sample`: measure every n-th node of each kind.
pub fn measure(
    host: &dyn FlowHost,
    files: &[PathBuf],
    label: &str,
    load: Duration,
    sample: usize,
    workspace_index: bool,
) -> Report {
    let mut report = Report {
        label: label.into(),
        load,
        files: files.len(),
        ..Default::default()
    };
    report
        .rss_kb
        .push(("after load".into(), status_kb("VmRSS:")));
    if workspace_index {
        if let Some(slot) = host.caller_index() {
            let started = Instant::now();
            slot.warm(host);
            report.index_build = Some(started.elapsed());
            report
                .rss_kb
                .push(("after callers table".into(), status_kb("VmRSS:")));
        }
    }
    let watch = Watch::start();
    let mut counter: HashMap<&'static str, usize> = HashMap::new();
    let mut take = |what: &'static str| {
        let n = counter.entry(what).or_default();
        *n += 1;
        (*n - 1).is_multiple_of(sample)
    };
    let mut arg_starts: Vec<Key> = Vec::new();
    let mut param_starts: Vec<Key> = Vec::new();
    let mut request_params: Vec<Key> = Vec::new();
    for file in files {
        let Some(flow) = host.flow(file) else {
            continue;
        };
        let mut queries: Vec<(&'static str, u32)> = Vec::new();
        for (n, node) in flow.nodes.iter().enumerate() {
            if node.binding && node.kind == FlowNodeKind::Parameter {
                queries.push(("sources:parameter", n as u32));
                param_starts.push((file.clone(), node.range));
                if matches!(node.name.as_deref(), Some("req" | "request")) {
                    request_params.push((file.clone(), node.range));
                }
            }
        }
        for call in flow.calls.iter() {
            if let Some(n) = flow.exact(call.range) {
                queries.push(("sources:call", n));
            }
            for &a in call.args.iter() {
                queries.push(("sources:argument", a));
                queries.push(("uses:argument", a));
                arg_starts.push((file.clone(), flow.nodes[a as usize].range));
            }
        }
        for function in &flow.functions {
            for &(value, edge) in &flow.in_edges[function.node as usize] {
                if edge == FlowEdgeKind::Return {
                    queries.push(("uses:returned", value));
                }
            }
        }
        for (what, node) in queries {
            if !take(what) {
                continue;
            }
            let lookup_name: &'static str = if what.starts_with("sources") {
                "sources"
            } else {
                "uses"
            };
            let dir = if lookup_name == "sources" {
                FlowDirection::Backward
            } else {
                FlowDirection::Forward
            };
            let range = flow.nodes[node as usize].range;
            watch.begin(|| format!("{what} {}", line_of(&flow, host, file, range)));
            let t = Instant::now();
            let off = lookup(host, file, range, dir, "off");
            let t_off = t.elapsed();
            let t = Instant::now();
            let on = lookup(host, file, range, dir, "on");
            let t_on = t.elapsed();
            let t = Instant::now();
            let old = depth1(host, file, range, dir);
            let t_old = t.elapsed();
            watch.end();
            if old != off.len() {
                report.mismatched_depth1 += 1;
            }
            let crossing = on.iter().filter(|s| s.4.is_some()).count();
            let stops = on.iter().filter(|s| s.3).count();
            report
                .series
                .entry((lookup_name, "off"))
                .or_default()
                .push(t_off, off.len());
            report
                .series
                .entry((lookup_name, "on"))
                .or_default()
                .push(t_on, on.len());
            report
                .cross
                .entry(lookup_name)
                .or_default()
                .push(t_on, crossing);
            report
                .depth1
                .entry(lookup_name)
                .or_default()
                .push(t_old, old);
            if crossing > 0 {
                *report.nonempty_cross.entry(what).or_default() += 1;
            }
            if stops > 0 {
                *report
                    .nonempty_cross
                    .entry(if lookup_name == "sources" {
                        "sources:stop"
                    } else {
                        "uses:stop"
                    })
                    .or_default() += 1;
            }
            if t_on > SLOW {
                report.slow.push(format!(
                    "{what} {} on {t_on:?} ({} crossing edges)",
                    line_of(&flow, host, file, range),
                    crossing
                ));
            }
        }
    }
    report
        .rss_kb
        .push(("after lookups".into(), status_kb("VmRSS:")));

    // Crawls: sources from call arguments (no stop; stop at calls, as
    // moment-to-date-fns does), uses from parameters (no stop; stop at
    // returns and stores, as stale-flags does).
    let crawl_sample = (arg_starts.len() / 200).max(1);
    let param_sample = (param_starts.len() / 200).max(1);
    let mut crawl_runs: Vec<(String, Key, FlowDirection)> = Vec::new();
    crawl_runs.extend(arg_starts.iter().step_by(crawl_sample).map(|k| {
        (
            "sources<-argument".to_string(),
            k.clone(),
            FlowDirection::Backward,
        )
    }));
    crawl_runs.extend(param_starts.iter().step_by(param_sample).map(|k| {
        (
            "uses->parameter".to_string(),
            k.clone(),
            FlowDirection::Forward,
        )
    }));
    crawl_runs.extend(request_params.iter().take(100).map(|k| {
        (
            "uses->req/request".to_string(),
            k.clone(),
            FlowDirection::Forward,
        )
    }));
    for (name, start, dir) in crawl_runs {
        for mode in MODES {
            watch.begin(|| format!("crawl {name} {mode} {}:{:?}", start.0.display(), start.1));
            let (all, t_all, capped) = crawl(host, start.clone(), dir, mode, &HashSet::new());
            let stop: HashSet<Key> = all
                .iter()
                .filter(|(_, via, kind)| {
                    if dir == FlowDirection::Backward {
                        *kind == FlowNodeKind::Call
                    } else {
                        matches!(via, FlowEdgeKind::Return | FlowEdgeKind::Store)
                    }
                })
                .map(|(k, _, _)| k.clone())
                .collect();
            let (stopped, t_stop, capped2) = crawl(host, start.clone(), dir, mode, &stop);
            watch.end();
            if capped || t_all > SLOW {
                report.slow.push(format!(
                    "crawl {name} {mode} from {}:{:?}: {} nodes in {t_all:?}{}",
                    host.relative_path(&start.0),
                    start.1,
                    all.len(),
                    if capped { " CAPPED" } else { "" }
                ));
            }
            report
                .crawls
                .entry((name.clone(), mode))
                .or_default()
                .push((all.len(), t_all, capped));
            report
                .crawls
                .entry((format!("{name} +stopAt"), mode))
                .or_default()
                .push((stopped.len(), t_stop, capped2));
        }
    }
    report
        .rss_kb
        .push(("peak (VmHWM)".into(), status_kb("VmHWM:")));
    report
}

fn dist<T: Copy + Into<u64>>(values: &[T], unit: &str) -> String {
    if values.is_empty() {
        return "-".into();
    }
    let mut v: Vec<u64> = values.iter().map(|x| (*x).into()).collect();
    v.sort_unstable();
    let at = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    format!(
        "p50 {}{unit} p95 {}{unit} max {}{unit} (n {})",
        at(0.5),
        at(0.95),
        v[v.len() - 1],
        v.len()
    )
}

impl Report {
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "== {} ({} files, load {:?}, callers table {:?})",
            self.label, self.files, self.load, self.index_build
        );
        for lookup in ["sources", "uses"] {
            for mode in ["off", "on"] {
                if let Some(s) = self.series.get(&(lookup, mode)) {
                    let _ = writeln!(
                        out,
                        "  {lookup:7} {mode:3} time {}  edges {}",
                        dist(&s.times_us, "us"),
                        dist(&s.edges, "")
                    );
                }
            }
            if let Some(s) = self.cross.get(lookup) {
                let _ = writeln!(
                    out,
                    "  {lookup:7} on, crossing edges {}",
                    dist(&s.edges, "")
                );
            }
            if let Some(s) = self.depth1.get(lookup) {
                let _ = writeln!(
                    out,
                    "  {lookup:7} old (full walk to depth 1) time {}",
                    dist(&s.times_us, "us")
                );
            }
        }
        let _ = writeln!(
            out,
            "  lookups with >=1 cross edge: {:?}",
            self.nonempty_cross
        );
        let _ = writeln!(
            out,
            "  off answers that differ in size from the old full-walk-filtered ones: {}",
            self.mismatched_depth1
        );
        let mut names: Vec<_> = self.crawls.keys().map(|(n, _)| n.clone()).collect();
        names.sort();
        names.dedup();
        for name in names {
            for mode in MODES {
                if let Some(runs) = self.crawls.get(&(name.clone(), mode)) {
                    let reached: Vec<u32> = runs.iter().map(|r| r.0 as u32).collect();
                    let times: Vec<u64> = runs.iter().map(|r| r.1.as_micros() as u64).collect();
                    let capped = runs.iter().filter(|r| r.2).count();
                    let _ = writeln!(
                        out,
                        "  crawl {name:28} {mode:3} nodes {}  time {}  capped {capped}",
                        dist(&reached, ""),
                        dist(&times, "us")
                    );
                }
            }
        }
        let _ = writeln!(out, "  memory: {:?}", self.rss_kb);
        let _ = writeln!(
            out,
            "  slow (>2s lookups, crawls >2s or capped): {}",
            self.slow.len()
        );
        for s in self.slow.iter().take(25) {
            let _ = writeln!(out, "    {s}");
        }
        out
    }
}
