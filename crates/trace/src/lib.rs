//! Opt-in metering of where a run spends its time and memory.
//!
//! Off unless `CODEMOD_TRACE` names a file: then the run appends JSON lines
//! to it (see [`summarize`] for reading them back). When off, every entry
//! point is one atomic load and a branch, and nothing reads the clock.
//!
//! What is recorded:
//!
//! - **Aggregates** (`"t":"agg"`), per step, phase and label: calls, wall
//!   time, the longest call, how much the process tree's resident memory
//!   grew while the phase ran, and named counters (files, hits, misses...).
//!   They are written as cumulative snapshots every few seconds and when
//!   the step ends, so a run killed at a timeout still leaves them: the last
//!   snapshot of a key wins.
//! - **Slow calls** (`"t":"slow"`): any one call over [`SLOW`].
//! - **Memory** (`"t":"rss"`): the resident memory of this process and its
//!   children (checkers, language servers), sampled.
//! - **Events** (`"t":"event"`): things worth a line of their own, such as
//!   a checker that is unavailable (which is not an empty answer).
//! - **Steps** (`"t":"step"`): begin and end, with wall time and peak memory.
//!
//! Phases nest (a semantic lookup includes the checker calls and index
//! builds it makes), so their times add up to more than the run's.
//!
//! This crate writes only to the trace file, never to the terminal.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

mod rss;
mod summary;

pub use serde_json::json;
pub use summary::summarize;

/// A single call longer than this gets its own `"slow"` line.
pub const SLOW: Duration = Duration::from_millis(500);

/// How often memory is sampled (`CODEMOD_TRACE_SAMPLE_MS` overrides it).
const SAMPLE_EVERY: Duration = Duration::from_millis(250);

/// How often running aggregates are written while a step goes on.
const SNAPSHOT_EVERY: Duration = Duration::from_secs(5);

static TRACER: OnceLock<Option<Tracer>> = OnceLock::new();

/// Whether metering is on for this process. The first call reads
/// `CODEMOD_TRACE`; later calls are one atomic load.
#[inline]
pub fn on() -> bool {
    tracer().is_some()
}

#[inline]
fn tracer() -> Option<&'static Tracer> {
    TRACER.get_or_init(init_from_env).as_ref()
}

fn init_from_env() -> Option<Tracer> {
    let path = std::env::var_os("CODEMOD_TRACE")?;
    if path.is_empty() {
        return None;
    }
    let tracer = Tracer::open(Path::new(&path)).ok()?;
    Some(tracer)
}

#[derive(Default)]
struct Agg {
    calls: u64,
    wall: Duration,
    max: Duration,
    rss_grow_kb: u64,
    counters: Vec<(&'static str, u64)>,
    dirty: bool,
}

type Key = (Arc<str>, &'static str, Cow<'static, str>);

struct Tracer {
    out: Mutex<BufWriter<File>>,
    t0: Instant,
    step: RwLock<Arc<str>>,
    aggs: Mutex<HashMap<Key, Agg>>,
    /// The latest sample of the process tree's resident memory, in KiB.
    rss_kb: AtomicU64,
    peak_kb: AtomicU64,
    /// The peak since the current step began.
    step_peak_kb: AtomicU64,
    once: Mutex<std::collections::HashSet<String>>,
}

impl Tracer {
    fn open(path: &Path) -> std::io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        let tracer = Self {
            out: Mutex::new(BufWriter::with_capacity(1 << 16, file)),
            t0: Instant::now(),
            step: RwLock::new(Arc::from("")),
            aggs: Mutex::default(),
            rss_kb: AtomicU64::new(0),
            peak_kb: AtomicU64::new(0),
            step_peak_kb: AtomicU64::new(0),
            once: Mutex::default(),
        };
        tracer.line(json!({
            "t": "start",
            "pid": std::process::id(),
            "argv": std::env::args().collect::<Vec<_>>(),
            "version": env!("CARGO_PKG_VERSION"),
        }));
        Ok(tracer)
    }

    fn ms(&self) -> f64 {
        (self.t0.elapsed().as_micros() as f64 / 1000.0 * 10.0).round() / 10.0
    }

    fn line(&self, mut value: Value) {
        if let Some(object) = value.as_object_mut() {
            object.insert("ms".into(), json!(self.ms()));
        }
        let mut out = self.out.lock().unwrap_or_else(|e| e.into_inner());
        let _ = serde_json::to_writer(&mut *out, &value);
        let _ = out.write_all(b"\n");
    }

    fn flush(&self) {
        let _ = self.out.lock().unwrap_or_else(|e| e.into_inner()).flush();
    }

    fn current_step(&self) -> Arc<str> {
        self.step.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn record(
        &self,
        phase: &'static str,
        label: Cow<'static, str>,
        elapsed: Option<Duration>,
        rss_grow_kb: u64,
        counters: &[(&'static str, u64)],
        detail: Option<&str>,
    ) {
        let step = self.current_step();
        let slow = elapsed.filter(|elapsed| *elapsed >= SLOW);
        if let Some(elapsed) = slow {
            self.line(json!({
                "t": "slow",
                "step": &*step,
                "phase": phase,
                "label": &*label,
                "us": elapsed.as_micros() as u64,
                "rss_grow_kb": rss_grow_kb,
                "n": counters_json(counters),
                "detail": detail,
            }));
        }
        let mut aggs = self.aggs.lock().unwrap_or_else(|e| e.into_inner());
        let agg = aggs.entry((step, phase, label)).or_default();
        if let Some(elapsed) = elapsed {
            agg.calls += 1;
            agg.wall += elapsed;
            agg.max = agg.max.max(elapsed);
        }
        agg.rss_grow_kb += rss_grow_kb;
        for (name, n) in counters {
            match agg.counters.iter_mut().find(|(have, _)| have == name) {
                Some((_, total)) => *total += n,
                None => agg.counters.push((name, *n)),
            }
        }
        agg.dirty = true;
    }

    /// Write the aggregates that changed (of `step`, or all), cumulative.
    fn snapshot(&self, step: Option<&str>, last: bool) {
        let lines: Vec<Value> = {
            let mut aggs = self.aggs.lock().unwrap_or_else(|e| e.into_inner());
            let mut lines = Vec::new();
            for ((of, phase, label), agg) in aggs.iter_mut() {
                if !agg.dirty || step.is_some_and(|step| step != &**of) {
                    continue;
                }
                agg.dirty = false;
                lines.push(json!({
                    "t": "agg",
                    "step": &**of,
                    "phase": phase,
                    "label": &**label,
                    "calls": agg.calls,
                    "wall_us": agg.wall.as_micros() as u64,
                    "max_us": agg.max.as_micros() as u64,
                    "rss_grow_kb": agg.rss_grow_kb,
                    "n": counters_json(&agg.counters),
                    "final": last,
                }));
            }
            if last {
                if let Some(step) = step {
                    aggs.retain(|(of, _, _), _| &**of != step);
                }
            }
            lines
        };
        for line in lines {
            self.line(line);
        }
    }
}

fn counters_json(counters: &[(&'static str, u64)]) -> Value {
    let mut map = Map::new();
    for (name, n) in counters {
        map.insert((*name).to_string(), json!(n));
    }
    Value::Object(map)
}

/// Start the memory sampler (and the periodic snapshots). Called once by
/// the CLI after it decides to run; nothing happens when metering is off.
pub fn start_sampler() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static STARTED: OnceLock<()> = OnceLock::new();
        let Some(tracer) = tracer() else {
            return;
        };
        STARTED.get_or_init(|| {
            let every = std::env::var("CODEMOD_TRACE_SAMPLE_MS")
                .ok()
                .and_then(|ms| ms.parse().ok())
                .map(Duration::from_millis)
                .unwrap_or(SAMPLE_EVERY);
            let _ = std::thread::Builder::new()
                .name("codemod-trace".into())
                .spawn(move || sample_forever(tracer, every));
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sample_forever(tracer: &'static Tracer, every: Duration) {
    let mut last_written = 0u64;
    let mut last_snapshot = Instant::now();
    loop {
        if let Some(tree) = rss::process_tree(std::process::id()) {
            tracer.rss_kb.store(tree.rss_kb, Ordering::Relaxed);
            tracer.peak_kb.fetch_max(tree.rss_kb, Ordering::Relaxed);
            tracer
                .step_peak_kb
                .fetch_max(tree.rss_kb, Ordering::Relaxed);
            // A line when memory moved by 2% or more.
            if tree.rss_kb.abs_diff(last_written) * 50 >= last_written.max(1) {
                last_written = tree.rss_kb;
                tracer.line(json!({
                    "t": "rss",
                    "kb": tree.rss_kb,
                    "self_kb": tree.self_kb,
                    "procs": tree.procs,
                    "step": &*tracer.current_step(),
                }));
            }
        }
        if last_snapshot.elapsed() >= SNAPSHOT_EVERY {
            last_snapshot = Instant::now();
            tracer.snapshot(None, false);
            tracer.flush();
        }
        std::thread::sleep(every);
    }
}

/// The process tree's resident memory at the last sample, in KiB (0 when
/// off or not sampled yet).
pub fn rss_kb() -> u64 {
    tracer().map_or(0, |t| t.rss_kb.load(Ordering::Relaxed))
}

/// A call being timed. Recorded under its phase and label when dropped
/// (or [`Timer::done`]); does nothing when metering is off.
#[must_use = "a timer records when it is dropped"]
pub struct Timer {
    inner: Option<TimerInner>,
}

struct TimerInner {
    tracer: &'static Tracer,
    phase: &'static str,
    label: Cow<'static, str>,
    started: Instant,
    rss_kb: u64,
    counters: Vec<(&'static str, u64)>,
    detail: Option<String>,
}

/// Time a call of `phase` (`"semantic.references"`), labelled `label`
/// (a language, a method). The label is only built when metering is on.
#[inline]
pub fn timer<L: Into<Cow<'static, str>>>(phase: &'static str, label: impl FnOnce() -> L) -> Timer {
    Timer {
        inner: tracer().map(|tracer| TimerInner {
            tracer,
            phase,
            label: label().into(),
            started: Instant::now(),
            rss_kb: tracer.rss_kb.load(Ordering::Relaxed),
            counters: Vec::new(),
            detail: None,
        }),
    }
}

impl Timer {
    /// Whether this timer records anything (metering is on).
    #[inline]
    pub fn on(&self) -> bool {
        self.inner.is_some()
    }

    /// Add `n` to the counter `name` for this call.
    #[inline]
    pub fn add(&mut self, name: &'static str, n: u64) {
        if let Some(inner) = &mut self.inner {
            match inner.counters.iter_mut().find(|(have, _)| *have == name) {
                Some((_, total)) => *total += n,
                None => inner.counters.push((name, n)),
            }
        }
    }

    /// Change the label (an outcome only known at the end).
    pub fn relabel<L: Into<Cow<'static, str>>>(&mut self, label: impl FnOnce() -> L) {
        if let Some(inner) = &mut self.inner {
            inner.label = label().into();
        }
    }

    /// What this one call was about (a file and range), shown only on its
    /// `"slow"` line; built only when metering is on.
    pub fn detail(&mut self, detail: impl FnOnce() -> String) {
        if let Some(inner) = &mut self.inner {
            inner.detail = Some(detail());
        }
    }

    /// Record now.
    pub fn done(self) {}
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(inner) = self.inner.take() {
            let now_kb = inner.tracer.rss_kb.load(Ordering::Relaxed);
            inner.tracer.record(
                inner.phase,
                inner.label,
                Some(inner.started.elapsed()),
                now_kb.saturating_sub(inner.rss_kb),
                &inner.counters,
                inner.detail.as_deref(),
            );
        }
    }
}

/// Add counters to `phase`/`label` without timing a call.
#[inline]
pub fn count<L: Into<Cow<'static, str>>>(
    phase: &'static str,
    label: impl FnOnce() -> L,
    counters: &[(&'static str, u64)],
) {
    if let Some(tracer) = tracer() {
        tracer.record(phase, label().into(), None, 0, counters, None);
    }
}

/// A line of its own: `name` with `fields` (an object), in the current step.
pub fn event(name: &str, fields: impl FnOnce() -> Value) {
    if let Some(tracer) = tracer() {
        let mut line = json!({ "t": "event", "name": name, "step": &*tracer.current_step() });
        if let (Some(line), Value::Object(fields)) = (line.as_object_mut(), fields()) {
            line.extend(fields);
        }
        tracer.line(line);
    }
}

/// [`event`], once per process for each `name` and `key`.
pub fn event_once(name: &str, key: &str, fields: impl FnOnce() -> Value) {
    let Some(tracer) = tracer() else {
        return;
    };
    let fresh = tracer
        .once
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(format!("{name}\0{key}"));
    if fresh {
        event(name, fields);
    }
}

/// A step that is running: its aggregates are written, final, when it ends.
#[must_use = "the step ends when this is dropped"]
pub struct Step {
    inner: Option<(&'static Tracer, Arc<str>, Instant, Arc<str>)>,
    result_bytes: Option<u64>,
}

/// Begin the step `name` (the workflow's label for it, with its position).
/// Steps that run at the same time share the name of the last to begin.
pub fn step(name: impl FnOnce() -> String) -> Step {
    let inner = tracer().map(|tracer| {
        let name: Arc<str> = Arc::from(name());
        let previous = std::mem::replace(
            &mut *tracer.step.write().unwrap_or_else(|e| e.into_inner()),
            Arc::clone(&name),
        );
        let now = tracer.rss_kb.load(Ordering::Relaxed);
        tracer.step_peak_kb.store(now, Ordering::Relaxed);
        tracer.line(json!({ "t": "step", "event": "begin", "step": &*name, "rss_kb": now }));
        (tracer, name, Instant::now(), previous)
    });
    Step {
        inner,
        result_bytes: None,
    }
}

impl Step {
    /// The size of the step's result as JSON, measured only when on.
    pub fn result(&mut self, result: &Value) {
        if self.inner.is_some() {
            let mut counter = ByteCounter(0);
            if serde_json::to_writer(&mut counter, result).is_ok() {
                self.result_bytes = Some(counter.0);
            }
        }
    }
}

impl Drop for Step {
    fn drop(&mut self) {
        let Some((tracer, name, started, previous)) = self.inner.take() else {
            return;
        };
        let elapsed = started.elapsed();
        if let Some(bytes) = self.result_bytes {
            tracer.record(
                "step.result",
                Cow::Borrowed("json"),
                None,
                0,
                &[("bytes", bytes)],
                None,
            );
        }
        tracer.snapshot(Some(&name), true);
        tracer.line(json!({
            "t": "step",
            "event": "end",
            "step": &*name,
            "wall_us": elapsed.as_micros() as u64,
            "peak_rss_kb": tracer.step_peak_kb.load(Ordering::Relaxed),
            "result_bytes": self.result_bytes,
        }));
        let mut current = tracer.step.write().unwrap_or_else(|e| e.into_inner());
        if Arc::ptr_eq(&current, &name) {
            *current = previous;
        }
        drop(current);
        tracer.flush();
    }
}

struct ByteCounter(u64);

impl Write for ByteCounter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0 += buf.len() as u64;
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Write everything still in memory: call before the process exits.
pub fn finish() {
    // Only a tracer already in use: reading `CODEMOD_TRACE` now would start one.
    if let Some(tracer) = TRACER.get().and_then(Option::as_ref) {
        if let Some(tree) = rss::process_tree(std::process::id()) {
            tracer.peak_kb.fetch_max(tree.rss_kb, Ordering::Relaxed);
        }
        tracer.snapshot(None, true);
        tracer.line(json!({
            "t": "end",
            "peak_rss_kb": tracer.peak_kb.load(Ordering::Relaxed),
        }));
        tracer.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_by_default_records_nothing() {
        // The tests never set CODEMOD_TRACE.
        if std::env::var_os("CODEMOD_TRACE").is_some() {
            return;
        }
        assert!(!on());
        let mut timer = timer("x", || "y");
        timer.add("n", 1);
        assert!(!timer.on());
        drop(timer);
        let _ = step(|| unreachable!("not built when off"));
        finish();
    }

    #[test]
    fn a_tracer_writes_lines_the_summary_reads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("trace.jsonl");
        let tracer: &'static Tracer = Box::leak(Box::new(Tracer::open(&path).unwrap()));
        *tracer.step.write().unwrap() = Arc::from("1 scan");
        tracer.record(
            "parse",
            "tsx".into(),
            Some(Duration::from_millis(3)),
            0,
            &[],
            None,
        );
        tracer.record(
            "parse",
            "tsx".into(),
            Some(Duration::from_millis(5)),
            0,
            &[("bytes", 10)],
            None,
        );
        tracer.record(
            "semantic.references",
            "TypeScript".into(),
            Some(Duration::from_millis(900)),
            2048,
            &[("hit", 1)],
            Some("src/a.ts:1-2"),
        );
        tracer.snapshot(None, false);
        tracer.record(
            "parse",
            "tsx".into(),
            Some(Duration::from_millis(1)),
            0,
            &[],
            None,
        );
        tracer.snapshot(Some("1 scan"), true);
        tracer.line(json!({ "t": "rss", "kb": 4096, "procs": 2, "step": "1 scan" }));
        tracer.flush();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.lines().any(|l| l.contains("\"t\":\"slow\"")));
        let summary = summarize(&path, 10).unwrap();
        assert!(summary.contains("semantic.references"), "{summary}");
        // Last snapshot wins: three parse calls, 9 ms.
        assert!(summary.contains("parse"), "{summary}");
        let parse = summary
            .lines()
            .find(|line| line.contains("parse") && line.contains("tsx"))
            .unwrap();
        assert!(parse.contains(" 3 "), "{parse}");
        assert!(summary.contains("4.0 MiB"), "{summary}");
        assert!(summary.contains("src/a.ts:1-2"), "{summary}");
    }
}
