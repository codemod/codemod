//! Opt-in metering of where a run spends its time and memory.
//!
//! Off unless `CODEMOD_TRACE` names a file: then the run appends JSON lines
//! to it (see [`summarize`] for reading them back). When off, every entry
//! point is one atomic load and a branch, and nothing reads the clock.
//!
//! What is recorded:
//!
//! - **Start** (`"t":"start"`): the process id and the CLI version. Every
//!   line carries `"run"`, an id of the process that wrote it, so a file
//!   several runs appended to can be read back one run at a time.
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
//! Steps may overlap. A record belongs to the step that began last of those
//! still running; while more than one runs, its line also lists the others
//! under `"shared"`, and a step that overlapped another ends with
//! `"overlapped": true` (its peak memory is the process tree's, shared).
//!
//! Phases nest (a semantic lookup includes the checker calls and index
//! builds it makes), so their times add up to more than the run's.
//!
//! **What a trace holds.** Step labels (the workflow's own), phase names,
//! languages, counts, durations and memory; slow lines name the file (relative
//! to the workspace) and byte range asked about; events give reason codes
//! and counts. It does not record the command line, parameters, file
//! contents, or step results (only their size). Still, file names and step
//! labels describe the code base: treat a trace like a log of the run.
//!
//! The trace file must be a regular file (or not exist yet); anything else
//! (a FIFO, a device) leaves metering off.
//!
//! This crate writes only to the trace file, never to the terminal.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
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

/// The shortest sampling interval `CODEMOD_TRACE_SAMPLE_MS` may ask for.
const SAMPLE_MIN: Duration = Duration::from_millis(50);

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

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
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

/// Which step a record belongs to: the one that began last of those still
/// running, and the others running with it.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Scope {
    step: Arc<str>,
    shared: Arc<[Arc<str>]>,
}

impl Scope {
    fn none() -> Self {
        Self {
            step: Arc::from(""),
            shared: Arc::from(Vec::new()),
        }
    }

    fn only(step: Arc<str>) -> Self {
        Self {
            step,
            shared: Arc::from(Vec::new()),
        }
    }

    fn of(active: &[Arc<Active>]) -> Self {
        match active.split_last() {
            None => Self::none(),
            Some((last, others)) => Self {
                step: Arc::clone(&last.name),
                shared: others.iter().map(|a| Arc::clone(&a.name)).collect(),
            },
        }
    }

    fn mentions(&self, name: &str) -> bool {
        &*self.step == name || self.shared.iter().any(|s| &**s == name)
    }

    /// `"step"`, and `"shared"` when other steps ran too.
    fn put(&self, object: &mut Map<String, Value>) {
        object.insert("step".into(), json!(&*self.step));
        if !self.shared.is_empty() {
            let shared: Vec<&str> = self.shared.iter().map(|s| &**s).collect();
            object.insert("shared".into(), json!(shared));
        }
    }
}

type Key = (Scope, &'static str, Cow<'static, str>);

/// A step that is running.
struct Active {
    id: u64,
    name: Arc<str>,
    /// The process tree's peak while this step ran.
    peak_kb: AtomicU64,
    /// Whether another step ran at some point while this one did.
    overlapped: AtomicBool,
}

struct State {
    aggs: HashMap<Key, Agg>,
    /// Running steps, in the order they began.
    active: Vec<Arc<Active>>,
    scope: Scope,
}

struct Tracer {
    out: Mutex<BufWriter<File>>,
    run: String,
    t0: Instant,
    state: Mutex<State>,
    /// Held across gathering and writing a snapshot, so snapshots reach the
    /// file in the order they were taken (the last of a key is the newest).
    publish: Mutex<()>,
    /// The latest sample of the process tree's resident memory, in KiB.
    rss_kb: AtomicU64,
    peak_kb: AtomicU64,
    next_step: AtomicU64,
    once: Mutex<HashSet<String>>,
    finished: AtomicBool,
    stop: AtomicBool,
    sampler: Mutex<Option<std::thread::JoinHandle<()>>>,
}

/// An id for this process's lines: its start time and pid.
fn run_id() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    format!("{millis:x}-{}", std::process::id())
}

fn not_a_file() -> std::io::Error {
    std::io::Error::other("CODEMOD_TRACE must name a regular file")
}

impl Tracer {
    fn open(path: &Path) -> std::io::Result<Self> {
        // Opening a FIFO would block until a reader comes; a device is not a
        // trace. Only a regular file, or a new one.
        if let Ok(meta) = std::fs::metadata(path) {
            if !meta.is_file() {
                return Err(not_a_file());
            }
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(not_a_file());
        }
        // A run killed mid-line leaves a partial last line: start on a new one.
        let mut torn = false;
        if meta.len() > 0 {
            let mut last = [0u8; 1];
            file.seek(SeekFrom::End(-1))?;
            file.read_exact(&mut last)?;
            torn = last[0] != b'\n';
        }
        let mut out = BufWriter::with_capacity(1 << 16, file);
        if torn {
            out.write_all(b"\n")?;
        }
        let tracer = Self {
            out: Mutex::new(out),
            run: run_id(),
            t0: Instant::now(),
            state: Mutex::new(State {
                aggs: HashMap::new(),
                active: Vec::new(),
                scope: Scope::none(),
            }),
            publish: Mutex::new(()),
            rss_kb: AtomicU64::new(0),
            peak_kb: AtomicU64::new(0),
            next_step: AtomicU64::new(1),
            once: Mutex::default(),
            finished: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            sampler: Mutex::new(None),
        };
        // Not the command line: it can hold parameters and paths.
        tracer.line(json!({
            "t": "start",
            "pid": std::process::id(),
            "version": env!("CARGO_PKG_VERSION"),
        }));
        Ok(tracer)
    }

    fn ms(&self) -> f64 {
        (self.t0.elapsed().as_micros() as f64 / 1000.0 * 10.0).round() / 10.0
    }

    fn line(&self, mut value: Value) {
        if let Some(object) = value.as_object_mut() {
            object.insert("run".into(), json!(self.run));
            object.insert("ms".into(), json!(self.ms()));
        }
        let mut out = lock(&self.out);
        let _ = serde_json::to_writer(&mut *out, &value);
        let _ = out.write_all(b"\n");
    }

    fn flush(&self) {
        let _ = lock(&self.out).flush();
    }

    fn scope(&self) -> Scope {
        lock(&self.state).scope.clone()
    }

    /// `object` with the current step put in.
    fn scoped(&self, mut value: Value) -> Value {
        if let Some(object) = value.as_object_mut() {
            self.scope().put(object);
        }
        value
    }

    /// Record under the current step, or `scope` when given.
    #[allow(clippy::too_many_arguments)]
    fn record(
        &self,
        scope: Option<Scope>,
        phase: &'static str,
        label: Cow<'static, str>,
        elapsed: Option<Duration>,
        rss_grow_kb: u64,
        counters: &[(&'static str, u64)],
        detail: Option<&str>,
    ) {
        let mut state = lock(&self.state);
        // Read under the same lock that updates the aggregates: once a step
        // has ended (and left `active`), nothing records under it again.
        let scope = scope.unwrap_or_else(|| state.scope.clone());
        let slow = elapsed.filter(|elapsed| *elapsed >= SLOW).map(|elapsed| {
            let mut line = json!({
                "t": "slow",
                "phase": phase,
                "label": &*label,
                "us": elapsed.as_micros() as u64,
                "rss_grow_kb": rss_grow_kb,
                "n": counters_json(counters),
                "detail": detail,
            });
            if let Some(object) = line.as_object_mut() {
                scope.put(object);
            }
            line
        });
        let agg = state.aggs.entry((scope, phase, label)).or_default();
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
        drop(state);
        if let Some(line) = slow {
            self.line(line);
        }
    }

    /// Write the aggregates that changed, cumulative. With `ended`, the
    /// aggregates of that step (alone or shared) are written as final and
    /// dropped: the step has left `active`, so they cannot change again.
    fn snapshot(&self, ended: Option<&str>, last: bool) {
        let _publishing = lock(&self.publish);
        let lines: Vec<Value> = {
            let mut state = lock(&self.state);
            let mut lines = Vec::new();
            for ((scope, phase, label), agg) in state.aggs.iter_mut() {
                if !agg.dirty || ended.is_some_and(|step| !scope.mentions(step)) {
                    continue;
                }
                agg.dirty = false;
                let mut line = json!({
                    "t": "agg",
                    "phase": phase,
                    "label": &**label,
                    "calls": agg.calls,
                    "wall_us": agg.wall.as_micros() as u64,
                    "max_us": agg.max.as_micros() as u64,
                    "rss_grow_kb": agg.rss_grow_kb,
                    "n": counters_json(&agg.counters),
                    "final": last,
                });
                if let Some(object) = line.as_object_mut() {
                    scope.put(object);
                }
                lines.push(line);
            }
            if let Some(step) = ended {
                state.aggs.retain(|(scope, _, _), _| !scope.mentions(step));
            }
            lines
        };
        for line in lines {
            self.line(line);
        }
    }

    /// Take a memory sample: the latest, the run's peak and each running
    /// step's peak.
    fn sample(&self) -> Option<rss::Tree> {
        let tree = rss::process_tree(std::process::id())?;
        self.rss_kb.store(tree.rss_kb, Ordering::Relaxed);
        self.peak_kb.fetch_max(tree.rss_kb, Ordering::Relaxed);
        for step in &lock(&self.state).active {
            step.peak_kb.fetch_max(tree.rss_kb, Ordering::Relaxed);
        }
        Some(tree)
    }
}

fn counters_json(counters: &[(&'static str, u64)]) -> Value {
    let mut map = Map::new();
    for (name, n) in counters {
        map.insert((*name).to_string(), json!(n));
    }
    Value::Object(map)
}

/// The sampling interval for `CODEMOD_TRACE_SAMPLE_MS` (no less than
/// [`SAMPLE_MIN`]).
fn sample_every(ms: Option<&str>) -> Duration {
    ms.and_then(|ms| ms.trim().parse().ok())
        .map(Duration::from_millis)
        .map_or(SAMPLE_EVERY, |every: Duration| every.max(SAMPLE_MIN))
}

/// Start the memory sampler (and the periodic snapshots). Called once by
/// the CLI after it decides to run; nothing happens when metering is off.
/// [`finish`] stops it.
pub fn start_sampler() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(tracer) = tracer() else {
            return;
        };
        let mut sampler = lock(&tracer.sampler);
        if sampler.is_some() || tracer.finished.load(Ordering::Relaxed) {
            return;
        }
        let every = sample_every(std::env::var("CODEMOD_TRACE_SAMPLE_MS").ok().as_deref());
        *sampler = std::thread::Builder::new()
            .name("codemod-trace".into())
            .spawn(move || sample_until_stopped(tracer, every))
            .ok();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sample_until_stopped(tracer: &'static Tracer, every: Duration) {
    let mut last_written = 0u64;
    let mut last_snapshot = Instant::now();
    while !tracer.stop.load(Ordering::Relaxed) {
        if let Some(tree) = tracer.sample() {
            // A line when memory moved by 2% or more.
            if tree.rss_kb.abs_diff(last_written) * 50 >= last_written.max(1) {
                last_written = tree.rss_kb;
                tracer.line(tracer.scoped(json!({
                    "t": "rss",
                    "kb": tree.rss_kb,
                    "self_kb": tree.self_kb,
                    "procs": tree.procs,
                })));
            }
        }
        if last_snapshot.elapsed() >= SNAPSHOT_EVERY {
            last_snapshot = Instant::now();
            tracer.snapshot(None, false);
            tracer.flush();
        }
        // `finish` unparks it to stop at once.
        std::thread::park_timeout(every);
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
    /// `"slow"` line; built only when metering is on. Keep paths relative.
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
                None,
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
        tracer.record(None, phase, label().into(), None, 0, counters, None);
    }
}

/// A line of its own: `name` with `fields` (an object), in the current step.
/// Give reason codes and counts, not raw error text or absolute paths.
pub fn event(name: &str, fields: impl FnOnce() -> Value) {
    if let Some(tracer) = tracer() {
        let mut line = tracer.scoped(json!({ "t": "event", "name": name }));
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
    let fresh = lock(&tracer.once).insert(format!("{name}\0{key}"));
    if fresh {
        event(name, fields);
    }
}

/// `text` with every absolute path in it cut to its file name (`…/tsc`),
/// for messages written to a trace.
pub fn redact_paths(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let space = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, tail) = rest.split_at(space);
        let start = word
            .find(|c: char| !matches!(c, '"' | '\'' | '`' | '(' | '[' | '<'))
            .unwrap_or(word.len());
        let (open, path) = word.split_at(start);
        let bytes = path.as_bytes();
        let absolute = path.starts_with('/')
            || path.starts_with("~/")
            || path.starts_with("\\\\")
            || (bytes.len() > 2
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && matches!(bytes[2], b'\\' | b'/'));
        if absolute {
            let end = path
                .find(['"', '\'', '`', ')', ']', '>', ',', ';'])
                .unwrap_or(path.len());
            let (path, close) = path.split_at(end);
            let name = path
                .trim_end_matches(['/', '\\', ':', '.'])
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("");
            out.push_str(open);
            out.push('…');
            out.push('/');
            out.push_str(name);
            out.push_str(&path[path.trim_end_matches([':', '.']).len()..]);
            out.push_str(close);
        } else {
            out.push_str(word);
        }
        let blank = tail
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(tail.len());
        out.push_str(&tail[..blank]);
        rest = &tail[blank..];
    }
    out
}

/// A step that is running: its aggregates are written, final, when it ends.
#[must_use = "the step ends when this is dropped"]
pub struct Step {
    inner: Option<(&'static Tracer, Arc<Active>, Instant)>,
    result_bytes: Option<u64>,
}

/// Begin the step `name` (the workflow's label for it, with its position).
/// While steps overlap, records go to the last to begin and name the others
/// as `"shared"`.
pub fn step(name: impl FnOnce() -> String) -> Step {
    match tracer() {
        Some(tracer) => begin_step(tracer, Arc::from(name())),
        None => Step {
            inner: None,
            result_bytes: None,
        },
    }
}

fn begin_step(tracer: &'static Tracer, name: Arc<str>) -> Step {
    let now = tracer.rss_kb.load(Ordering::Relaxed);
    let active = Arc::new(Active {
        id: tracer.next_step.fetch_add(1, Ordering::Relaxed),
        name,
        peak_kb: AtomicU64::new(now),
        overlapped: AtomicBool::new(false),
    });
    let scope = {
        let mut state = lock(&tracer.state);
        if !state.active.is_empty() {
            active.overlapped.store(true, Ordering::Relaxed);
            for other in &state.active {
                other.overlapped.store(true, Ordering::Relaxed);
            }
        }
        state.active.push(Arc::clone(&active));
        state.scope = Scope::of(&state.active);
        state.scope.clone()
    };
    let mut line = json!({ "t": "step", "event": "begin", "id": active.id, "rss_kb": now });
    if let Some(object) = line.as_object_mut() {
        scope.put(object);
    }
    tracer.line(line);
    Step {
        inner: Some((tracer, active, Instant::now())),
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
        let Some((tracer, active, started)) = self.inner.take() else {
            return;
        };
        let elapsed = started.elapsed();
        if let Some(bytes) = self.result_bytes {
            // This step's own, whichever began last.
            tracer.record(
                Some(Scope::only(Arc::clone(&active.name))),
                "step.result",
                Cow::Borrowed("json"),
                None,
                0,
                &[("bytes", bytes)],
                None,
            );
        }
        {
            // Only this step leaves: the others stay as they are.
            let mut state = lock(&tracer.state);
            state.active.retain(|other| other.id != active.id);
            state.scope = Scope::of(&state.active);
        }
        tracer.snapshot(Some(&active.name), true);
        let overlapped = active.overlapped.load(Ordering::Relaxed);
        let mut line = json!({
            "t": "step",
            "event": "end",
            "id": active.id,
            "step": &*active.name,
            "wall_us": elapsed.as_micros() as u64,
            "peak_rss_kb": active.peak_kb.load(Ordering::Relaxed),
            "result_bytes": self.result_bytes,
        });
        if overlapped {
            line["overlapped"] = json!(true);
        }
        tracer.line(line);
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

/// The tracer, if this process already started one (never starts one:
/// reading `CODEMOD_TRACE` now would).
fn started() -> Option<&'static Tracer> {
    TRACER.get().and_then(Option::as_ref)
}

/// Write the running aggregates and what is buffered, without ending the
/// trace: for an interrupt, before the run winds down.
pub fn flush() {
    if let Some(tracer) = started() {
        if !tracer.finished.load(Ordering::Relaxed) {
            tracer.snapshot(None, false);
        }
        tracer.flush();
    }
}

/// Write everything still in memory and end the trace: call before the
/// process exits. Stops the sampler; only the first call writes.
pub fn finish() {
    let Some(tracer) = started() else {
        return;
    };
    if tracer.finished.swap(true, Ordering::SeqCst) {
        return;
    }
    tracer.stop.store(true, Ordering::Relaxed);
    if let Some(sampler) = lock(&tracer.sampler).take() {
        sampler.thread().unpark();
        let _ = sampler.join();
    }
    tracer.sample();
    tracer.snapshot(None, true);
    tracer.line(json!({
        "t": "end",
        "peak_rss_kb": tracer.peak_kb.load(Ordering::Relaxed),
    }));
    tracer.flush();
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

    fn leaked(path: &Path) -> &'static Tracer {
        Box::leak(Box::new(Tracer::open(path).unwrap()))
    }

    fn lines(path: &Path) -> Vec<Value> {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn begin(tracer: &'static Tracer, name: &str) -> Step {
        begin_step(tracer, Arc::from(name))
    }

    fn parse(tracer: &Tracer, ms: u64) {
        tracer.record(
            None,
            "parse",
            "tsx".into(),
            Some(Duration::from_millis(ms)),
            0,
            &[],
            None,
        );
    }

    #[test]
    fn a_tracer_writes_lines_the_summary_reads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("trace.jsonl");
        let tracer = leaked(&path);
        let step = begin(tracer, "1 scan");
        parse(tracer, 3);
        tracer.record(
            None,
            "parse",
            "tsx".into(),
            Some(Duration::from_millis(5)),
            0,
            &[("bytes", 10)],
            None,
        );
        tracer.record(
            None,
            "semantic.references",
            "TypeScript".into(),
            Some(Duration::from_millis(900)),
            2048,
            &[("hit", 1)],
            Some("src/a.ts:1-2"),
        );
        tracer.snapshot(None, false);
        parse(tracer, 1);
        tracer.line(tracer.scoped(json!({ "t": "rss", "kb": 4096, "procs": 2 })));
        drop(step);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.lines().any(|l| l.contains("\"t\":\"slow\"")));
        assert!(!text.contains("argv"));
        let summary = summarize(&path, 10, false).unwrap();
        assert!(summary.contains("semantic.references"), "{summary}");
        // Last snapshot wins: three parse calls, 9 ms.
        let parse = summary
            .lines()
            .find(|line| line.contains("parse") && line.contains("tsx"))
            .unwrap();
        assert!(parse.contains(" 3 "), "{parse}");
        assert!(summary.contains("4.0 MiB"), "{summary}");
        assert!(summary.contains("src/a.ts:1-2"), "{summary}");
    }

    #[test]
    fn overlapping_steps_keep_their_own_records() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("trace.jsonl");
        let tracer = leaked(&path);
        let a = begin(tracer, "1 a");
        parse(tracer, 1);
        let b = begin(tracer, "2 b");
        parse(tracer, 2);
        tracer.sample();
        drop(a);
        // A ended: B is the current step again, alone, and A is not restored.
        assert_eq!(&*tracer.scope().step, "2 b");
        assert!(tracer.scope().shared.is_empty());
        parse(tracer, 4);
        drop(b);
        assert_eq!(&*tracer.scope().step, "");

        let lines = lines(&path);
        let aggs: Vec<&Value> = lines.iter().filter(|l| l["t"] == "agg").collect();
        let wall = |step: &str, shared: bool| {
            aggs.iter()
                .filter(|l| l["step"] == step && l.get("shared").is_some() == shared)
                .map(|l| l["wall_us"].as_u64().unwrap())
                .next_back()
        };
        assert_eq!(wall("1 a", false), Some(1000));
        assert_eq!(wall("2 b", true), Some(2000));
        assert_eq!(wall("2 b", false), Some(4000));
        let shared = aggs.iter().find(|l| l.get("shared").is_some()).unwrap();
        assert_eq!(shared["shared"], json!(["1 a"]));
        let ends: Vec<&Value> = lines
            .iter()
            .filter(|l| l["t"] == "step" && l["event"] == "end")
            .collect();
        assert_eq!(ends.len(), 2);
        assert!(ends.iter().all(|l| l["overlapped"] == json!(true)));
        // Each running step got the sample.
        if tracer.rss_kb.load(Ordering::Relaxed) > 0 {
            assert!(ends.iter().all(|l| l["peak_rss_kb"].as_u64().unwrap() > 0));
        }
        let summary = summarize(&path, 10, false).unwrap();
        assert!(summary.contains("overlap"), "{summary}");
    }

    #[test]
    fn snapshots_are_written_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("trace.jsonl");
        let tracer = leaked(&path);
        let threads: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(move || {
                    for _ in 0..200 {
                        parse(tracer, 1);
                        tracer.snapshot(None, false);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        tracer.flush();
        let calls: Vec<u64> = lines(&path)
            .iter()
            .filter(|l| l["t"] == "agg")
            .map(|l| l["calls"].as_u64().unwrap())
            .collect();
        assert!(calls.windows(2).all(|w| w[0] <= w[1]), "{calls:?}");
        assert_eq!(calls.last(), Some(&1600));
    }

    #[test]
    fn sampling_interval_has_a_floor() {
        assert_eq!(sample_every(Some("0")), SAMPLE_MIN);
        assert_eq!(sample_every(Some("10")), SAMPLE_MIN);
        assert_eq!(sample_every(Some("400")), Duration::from_millis(400));
        assert_eq!(sample_every(Some("x")), SAMPLE_EVERY);
        assert_eq!(sample_every(None), SAMPLE_EVERY);
    }

    #[test]
    fn only_regular_files_are_opened() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Tracer::open(dir.path()).is_err());
        #[cfg(unix)]
        {
            let fifo = dir.path().join("fifo");
            let made = std::process::Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .is_ok_and(|s| s.success());
            if made {
                // Would block forever if it were opened.
                assert!(Tracer::open(&fifo).is_err());
            }
        }
    }

    #[test]
    fn appending_after_a_torn_line_starts_a_new_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("trace.jsonl");
        std::fs::write(&path, "{\"t\":\"agg\",\"cal").unwrap();
        let tracer = leaked(&path);
        tracer.flush();
        let text = std::fs::read_to_string(&path).unwrap();
        let second = text.lines().nth(1).unwrap();
        assert!(second.contains("\"t\":\"start\""), "{text}");
    }

    #[test]
    fn the_summary_reads_the_last_run() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("trace.jsonl");
        for ms in [7, 11] {
            let tracer = leaked(&path);
            parse(tracer, ms);
            tracer.snapshot(None, true);
            tracer.line(json!({ "t": "end", "peak_rss_kb": 0 }));
            tracer.flush();
            // Distinct run ids even within one millisecond.
            std::thread::sleep(Duration::from_millis(2));
        }
        let ids: HashSet<String> = lines(&path)
            .iter()
            .map(|l| l["run"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(ids.len(), 2);
        let last = summarize(&path, 10, false).unwrap();
        let row = last.lines().find(|l| l.contains("parse")).unwrap();
        assert!(row.contains("11.0 ms"), "{last}");
        assert!(last.contains("2 runs"), "{last}");
        let all = summarize(&path, 10, true).unwrap();
        let row = all.lines().find(|l| l.contains("parse")).unwrap();
        assert!(row.contains("18.0 ms"), "{all}");
    }

    #[test]
    fn paths_are_cut_to_file_names() {
        assert_eq!(
            redact_paths("/Users/me/x/node_modules/.bin/tsc is TypeScript 5.0, and types need 7.x"),
            "…/tsc is TypeScript 5.0, and types need 7.x"
        );
        assert_eq!(
            redact_paths("could not start \"C:\\work\\tsc.exe\": denied"),
            "could not start \"…/tsc.exe\": denied"
        );
        assert_eq!(redact_paths("no checker found"), "no checker found");
        assert_eq!(redact_paths("at /tmp/a/b.ts:"), "at …/b.ts:");
    }
}
