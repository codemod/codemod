//! Read a trace back: the top phases by wall time and by memory.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use serde_json::Value;

#[derive(Default, Clone)]
struct Agg {
    calls: u64,
    wall_us: u64,
    max_us: u64,
    rss_grow_kb: u64,
    counters: BTreeMap<String, u64>,
}

impl Agg {
    fn add(&mut self, other: &Agg) {
        self.calls += other.calls;
        self.wall_us += other.wall_us;
        self.max_us = self.max_us.max(other.max_us);
        self.rss_grow_kb += other.rss_grow_kb;
        for (name, n) in &other.counters {
            *self.counters.entry(name.clone()).or_default() += n;
        }
    }
}

#[derive(Default)]
struct StepInfo {
    order: usize,
    wall_us: Option<u64>,
    peak_kb: Option<u64>,
    result_bytes: Option<u64>,
    overlapped: bool,
}

/// One process's run in the file: its clock and its steps' intervals.
#[derive(Default)]
struct RunTimes {
    last_ms: f64,
    /// Steps that ended: (begin ms, end ms).
    spans: Vec<(f64, f64)>,
    /// Steps that began and did not end: begin ms by step id.
    open: HashMap<u64, f64>,
}

impl RunTimes {
    /// How long at least one step ran, in microseconds.
    fn in_steps_us(&self) -> u64 {
        let mut spans = self.spans.clone();
        spans.extend(self.open.values().map(|&begin| (begin, self.last_ms)));
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut total = 0.0;
        let mut current: Option<(f64, f64)> = None;
        for (begin, end) in spans {
            match &mut current {
                Some((_, until)) if begin <= *until => *until = until.max(end),
                _ => {
                    if let Some((from, until)) = current {
                        total += until - from;
                    }
                    current = Some((begin, end));
                }
            }
        }
        if let Some((from, until)) = current {
            total += until - from;
        }
        (total.max(0.0) * 1000.0) as u64
    }
}

/// A text summary of the trace at `path`: steps, the `top` phases by wall
/// time and by memory growth, the slowest single calls, and events. Only
/// the last run in the file unless `all` (a file several runs appended to).
pub fn summarize(path: &Path, top: usize, all: bool) -> std::io::Result<String> {
    let text = std::fs::read_to_string(path)?;
    let parsed: Vec<Value> = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .collect();
    let run_of = |v: &Value| v.get("run").and_then(Value::as_str).map(str::to_string);
    // Runs in the order they started; lines from before run ids were written
    // belong to no run.
    let mut runs: Vec<Option<String>> = Vec::new();
    for v in &parsed {
        let run = run_of(v);
        if !runs.contains(&run) {
            runs.push(run);
        }
    }
    let last_run = parsed
        .iter()
        .rev()
        .find(|v| v.get("t").and_then(Value::as_str) == Some("start"))
        .or(parsed.last())
        .map(run_of)
        .unwrap_or_default();
    let mut aggs: HashMap<(Option<String>, String, String, String, String), Agg> = HashMap::new();
    let mut steps: BTreeMap<(Option<String>, String), StepInfo> = BTreeMap::new();
    let mut times: HashMap<Option<String>, RunTimes> = HashMap::new();
    let mut slow: Vec<(u64, String, String, String, String)> = Vec::new();
    let mut events: BTreeMap<String, u64> = BTreeMap::new();
    let mut event_examples: BTreeMap<String, String> = BTreeMap::new();
    let mut peak: (u64, String, f64, u64) = (0, String::new(), 0.0, 0);
    let mut lines = 0usize;
    let str_of = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let u64_of = |v: &Value, k: &str| v.get(k).and_then(Value::as_u64);
    // `step`, with the steps that ran alongside it.
    let step_of = |v: &Value| {
        let step = str_of(v, "step");
        match v.get("shared").and_then(Value::as_array) {
            Some(shared) if !shared.is_empty() => format!(
                "{step} (with {})",
                shared
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            _ => step,
        }
    };
    for v in &parsed {
        let run = run_of(v);
        if !all && run != last_run {
            continue;
        }
        lines += 1;
        let ms = v.get("ms").and_then(Value::as_f64).unwrap_or(0.0);
        let clock = times.entry(run.clone()).or_default();
        clock.last_ms = clock.last_ms.max(ms);
        match v.get("t").and_then(Value::as_str).unwrap_or("") {
            "agg" => {
                let key = (
                    run,
                    str_of(v, "step"),
                    v.get("shared").map(Value::to_string).unwrap_or_default(),
                    str_of(v, "phase"),
                    str_of(v, "label"),
                );
                let counters = v
                    .get("n")
                    .and_then(Value::as_object)
                    .map(|n| {
                        n.iter()
                            .filter_map(|(k, v)| Some((k.clone(), v.as_u64()?)))
                            .collect()
                    })
                    .unwrap_or_default();
                // Cumulative: the last snapshot of a key wins.
                aggs.insert(
                    key,
                    Agg {
                        calls: u64_of(v, "calls").unwrap_or(0),
                        wall_us: u64_of(v, "wall_us").unwrap_or(0),
                        max_us: u64_of(v, "max_us").unwrap_or(0),
                        rss_grow_kb: u64_of(v, "rss_grow_kb").unwrap_or(0),
                        counters,
                    },
                );
            }
            "step" => {
                let name = str_of(v, "step");
                let id = u64_of(v, "id");
                let order = steps.len();
                let ended = str_of(v, "event") == "end";
                match (id, ended) {
                    (Some(id), false) => {
                        clock.open.insert(id, ms);
                    }
                    (id, true) => {
                        if let Some(id) = id {
                            clock.open.remove(&id);
                        }
                        let wall_ms = u64_of(v, "wall_us").unwrap_or(0) as f64 / 1000.0;
                        clock.spans.push(((ms - wall_ms).max(0.0), ms));
                    }
                    _ => {}
                }
                let info = steps.entry((run, name)).or_insert_with(|| StepInfo {
                    order,
                    ..Default::default()
                });
                if ended {
                    info.wall_us = u64_of(v, "wall_us");
                    info.peak_kb = u64_of(v, "peak_rss_kb");
                    info.result_bytes = u64_of(v, "result_bytes");
                    info.overlapped = v.get("overlapped").and_then(Value::as_bool) == Some(true);
                }
            }
            "rss" => {
                let kb = u64_of(v, "kb").unwrap_or(0);
                if kb > peak.0 {
                    peak = (kb, step_of(v), ms, u64_of(v, "procs").unwrap_or(0));
                }
            }
            "end" => {
                let kb = u64_of(v, "peak_rss_kb").unwrap_or(0);
                if kb > peak.0 {
                    peak.0 = kb;
                }
            }
            "slow" => slow.push((
                u64_of(v, "us").unwrap_or(0),
                step_of(v),
                str_of(v, "phase"),
                str_of(v, "label"),
                str_of(v, "detail"),
            )),
            "event" => {
                let name = str_of(v, "name");
                *events.entry(name.clone()).or_default() += 1;
                event_examples.entry(name).or_insert_with(|| {
                    let mut v = v.clone();
                    if let Some(o) = v.as_object_mut() {
                        for k in ["t", "name", "ms", "run"] {
                            o.remove(k);
                        }
                    }
                    v.to_string()
                });
            }
            _ => {}
        }
    }

    let mut out = String::new();
    // Runs have clocks of their own: their lengths add up.
    let run_s = times.values().map(|t| t.last_ms).sum::<f64>() / 1000.0;
    let _ = writeln!(
        out,
        "trace: {} lines, {:.1} s, peak process-tree RSS {}{}",
        lines,
        run_s,
        mib(peak.0),
        if peak.1.is_empty() && peak.3 == 0 {
            String::new()
        } else {
            format!(
                " at {:.1} s in step '{}' ({} processes)",
                peak.2 / 1000.0,
                peak.1,
                peak.3
            )
        }
    );
    if runs.len() > 1 {
        let _ = writeln!(
            out,
            "{} runs in this file: {}",
            runs.len(),
            if all {
                "all of them, added up"
            } else {
                "the last only (--all for every run)"
            }
        );
    }

    if !steps.is_empty() {
        // Steps may overlap: the time at least one ran, not their sum.
        let in_steps: u64 = times.values().map(RunTimes::in_steps_us).sum();
        let outside = (run_s * 1e6) as u64;
        let _ = writeln!(
            out,
            "time in steps {} ({:.1}%); outside steps (setup, registry, compile, teardown) {}",
            secs(in_steps),
            if outside > 0 {
                in_steps as f64 / outside as f64 * 100.0
            } else {
                0.0
            },
            secs(outside.saturating_sub(in_steps))
        );
        let _ = writeln!(out, "\nsteps:");
        let mut ordered: Vec<_> = steps.iter().collect();
        ordered.sort_by_key(|(_, info)| info.order);
        for ((_, name), info) in ordered {
            let _ = writeln!(
                out,
                "  {:>9}  peak {:>10}  result {:>10}  {}{}",
                info.wall_us.map_or("running".into(), secs),
                info.peak_kb.map_or("-".into(), mib),
                info.result_bytes
                    .map_or("-".into(), |b| format!("{:.1} KiB", b as f64 / 1024.0)),
                name,
                if info.overlapped {
                    "  (overlapped another step: peak and records shared)"
                } else {
                    ""
                }
            );
        }
    }

    let mut by_phase: HashMap<(String, String), Agg> = HashMap::new();
    for ((_, _, _, phase, label), agg) in &aggs {
        by_phase
            .entry((phase.clone(), label.clone()))
            .or_default()
            .add(agg);
    }
    let mut rows: Vec<_> = by_phase.into_iter().collect();
    rows.sort_by(|a, b| b.1.wall_us.cmp(&a.1.wall_us).then(a.0.cmp(&b.0)));
    let _ = writeln!(
        out,
        "\ntop phases by wall time (inclusive: phases nest; worker time adds up across threads):"
    );
    let _ = writeln!(
        out,
        "  {:>9} {:>6} {:>9} {:>9} {:>10}  phase [label]  counters",
        "wall", "%run", "calls", "max", "rss grow"
    );
    for ((phase, label), agg) in rows.iter().filter(|(_, a)| a.calls > 0).take(top) {
        let _ = writeln!(out, "  {}", row(phase, label, agg, run_s));
    }
    let mut counted: Vec<_> = rows
        .iter()
        .filter(|(_, a)| a.calls == 0 && !a.counters.is_empty())
        .collect();
    counted.sort_by(|a, b| a.0.cmp(&b.0));
    if !counted.is_empty() {
        let _ = writeln!(out, "\ncounters:");
        for ((phase, label), agg) in counted.into_iter().take(top * 2) {
            let _ = writeln!(
                out,
                "  {}{}  {}",
                phase,
                bracket(label),
                counters(&agg.counters)
            );
        }
    }
    rows.sort_by(|a, b| b.1.rss_grow_kb.cmp(&a.1.rss_grow_kb).then(a.0.cmp(&b.0)));
    let grew: Vec<_> = rows
        .iter()
        .filter(|(_, a)| a.rss_grow_kb > 0)
        .take(top)
        .collect();
    if !grew.is_empty() {
        let _ = writeln!(
            out,
            "\ntop phases by memory growth while they ran (sampled; nested phases share it):"
        );
        for ((phase, label), agg) in grew {
            let _ = writeln!(out, "  {}", row(phase, label, agg, run_s));
        }
    }

    if !slow.is_empty() {
        slow.sort_by_key(|call| std::cmp::Reverse(call.0));
        let _ = writeln!(out, "\nslowest single calls:");
        for (us, step, phase, label, detail) in slow.iter().take(top) {
            let _ = writeln!(
                out,
                "  {:>9}  {}{}{}  (step '{}')",
                secs(*us),
                phase,
                bracket(label),
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(" {detail}")
                },
                step
            );
        }
    }

    if !events.is_empty() {
        let _ = writeln!(out, "\nevents:");
        for (name, n) in &events {
            let _ = writeln!(
                out,
                "  {:>6}x {}  e.g. {}",
                n,
                name,
                event_examples.get(name).map(String::as_str).unwrap_or("")
            );
        }
    }
    Ok(out)
}

fn row(phase: &str, label: &str, agg: &Agg, run_s: f64) -> String {
    let pct = if run_s > 0.0 {
        format!("{:.1}", agg.wall_us as f64 / 1e6 / run_s * 100.0)
    } else {
        "-".into()
    };
    format!(
        "{:>9} {:>6} {:>9} {:>9} {:>10}  {}{}  {}",
        secs(agg.wall_us),
        pct,
        agg.calls,
        secs(agg.max_us),
        mib(agg.rss_grow_kb),
        phase,
        bracket(label),
        counters(&agg.counters)
    )
}

fn bracket(label: &str) -> String {
    if label.is_empty() {
        String::new()
    } else {
        format!(" [{label}]")
    }
}

fn counters(counters: &BTreeMap<String, u64>) -> String {
    counters
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn secs(us: u64) -> String {
    if us >= 1_000_000 {
        format!("{:.2} s", us as f64 / 1e6)
    } else {
        format!("{:.1} ms", us as f64 / 1e3)
    }
}

fn mib(kb: u64) -> String {
    format!("{:.1} MiB", kb as f64 / 1024.0)
}
