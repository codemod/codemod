//! How much memory the run may still take, and how many workers a step can
//! afford with it.
//!
//! A step's workers each hold an isolate and the files they have in flight,
//! and the step's semantic analysis grows as they ask it questions. Sizing
//! the pool by cores alone runs a big repository on a small machine out of
//! memory: the pool is sized by headroom instead (at least one worker), and
//! shrinks while the step runs when the headroom runs low.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MIB: u64 = 1024 * 1024;

/// What one worker takes besides what the step shares: its isolate with the
/// step's modules loaded.
const WORKER_BASE: u64 = 128 * MIB;
/// What each file a worker has in flight adds: its text, syntax tree and the
/// callback's own data.
const PER_FILE: u64 = 32 * MIB;

/// Memory one worker with `concurrency` files in flight is counted at.
pub(crate) fn worker_cost(concurrency: usize) -> u64 {
    WORKER_BASE + PER_FILE * concurrency.max(1) as u64
}

/// How much memory the process may still take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Headroom {
    /// Before the system runs short: the least of what it has available
    /// and what any limit below leaves.
    pub available: u64,
    /// Before a limit kills the process (a cgroup's `memory.max`,
    /// `ulimit -v`); `None` without one.
    pub hard: Option<u64>,
}

/// The run's headroom now; `None` where it can't be told.
pub(crate) fn headroom() -> Option<Headroom> {
    let hard = hard_headroom();
    let available = match (system_available(), hard) {
        (Some(system), Some(hard)) => system.min(hard),
        (system, hard) => system.or(hard)?,
    };
    Some(Headroom { available, hard })
}

/// How many workers a step over `files` files, `concurrency` in flight per
/// worker, runs: one per core, no more than there are batches of files,
/// and no more than half of `available` pays for, leaving the rest to what
/// the step shares. At least one.
pub(crate) fn pool_size(
    cores: usize,
    files: usize,
    concurrency: usize,
    available: Option<u64>,
) -> usize {
    let wanted = cores.min(files.div_ceil(concurrency.max(1))).max(1);
    match available {
        Some(available) => {
            let affordable = (available / 2 / worker_cost(concurrency)).max(1);
            wanted.min(usize::try_from(affordable).unwrap_or(usize::MAX))
        }
        None => wanted,
    }
}

/// A step's workers, shrinking when memory runs low: before a worker takes
/// more files it asks [`Pool::retire`], and stops when told to. The files it
/// would have taken go to the others, so what the step does is the same.
pub(crate) struct Pool {
    active: AtomicUsize,
    cost: u64,
    available: Box<dyn Fn() -> Option<u64> + Send + Sync>,
    sampled: Mutex<Instant>,
    every: Duration,
}

impl Pool {
    /// How often the pool looks at memory, at most.
    const EVERY: Duration = Duration::from_millis(250);

    /// A pool of `workers`, each counted at `cost`, watching the run's
    /// headroom.
    pub fn new(workers: usize, cost: u64) -> Self {
        Self::watching(
            workers,
            cost,
            Self::EVERY,
            Box::new(|| headroom().map(|headroom| headroom.available)),
        )
    }

    pub fn watching(
        workers: usize,
        cost: u64,
        every: Duration,
        available: Box<dyn Fn() -> Option<u64> + Send + Sync>,
    ) -> Self {
        Self {
            active: AtomicUsize::new(workers.max(1)),
            cost,
            available,
            sampled: Mutex::new(Instant::now()),
            every,
        }
    }

    /// Whether the calling worker should stop: the headroom no longer pays
    /// for the workers still running. One worker stops per look at memory,
    /// and the last one never does.
    pub fn retire(&self) -> bool {
        if self.active.load(Ordering::SeqCst) <= 1 {
            return false;
        }
        {
            let mut sampled = self.sampled.lock().unwrap_or_else(|e| e.into_inner());
            if sampled.elapsed() < self.every {
                return false;
            }
            *sampled = Instant::now();
        }
        let Some(available) = (self.available)() else {
            return false;
        };
        let active = self.active.load(Ordering::SeqCst);
        if available >= self.cost.saturating_mul(active as u64) {
            return false;
        }
        self.active
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |active| {
                (active > 1).then(|| active - 1)
            })
            .is_ok()
    }

    /// Workers still running.
    #[cfg(test)]
    pub fn active(&self) -> usize {
        self.active.load(Ordering::SeqCst)
    }
}

/// The JavaScript heap budget for a step's isolates: what a hard limit
/// leaves, since going past it kills the run anyway. `None` without a limit,
/// where the heaps are left unbounded as before.
pub(crate) fn heap_budget() -> Option<Arc<codemod_sandbox::HeapBudget>> {
    let hard = hard_headroom()?;
    Some(codemod_sandbox::HeapBudget::new(
        usize::try_from(hard).unwrap_or(usize::MAX),
    ))
}

#[cfg(target_os = "linux")]
fn system_available() -> Option<u64> {
    meminfo_available(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(target_os = "macos")]
fn system_available() -> Option<u64> {
    // The share of memory free without paging (what memory pressure is
    // measured against), as a percentage.
    let total = sysctl(c"hw.memsize")?;
    let level = sysctl(c"kern.memorystatus_level")?.min(100);
    Some(total / 100 * level)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn system_available() -> Option<u64> {
    None
}

#[cfg(target_os = "macos")]
fn sysctl(name: &std::ffi::CStr) -> Option<u64> {
    let mut value = [0u8; 8];
    let mut size = value.len();
    // SAFETY: `value` has `size` writable bytes; no new value is set.
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            value.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    match (status, size) {
        (0, 4) => Some(u32::from_ne_bytes(value[..4].try_into().ok()?) as u64),
        (0, 8) => Some(u64::from_ne_bytes(value)),
        _ => None,
    }
}

/// For tests: act as if a hard limit left `bytes`, whatever the system
/// says, for the rest of the process.
static PRETEND_HARD: std::sync::OnceLock<u64> = std::sync::OnceLock::new();

#[doc(hidden)]
pub fn pretend_hard_headroom(bytes: u64) {
    let _ = PRETEND_HARD.set(bytes);
}

fn hard_headroom() -> Option<u64> {
    PRETEND_HARD.get().copied().or_else(system_hard_headroom)
}

/// What the tightest hard limit leaves: the process's cgroups (v2 and v1)
/// and its address space limit.
#[cfg(target_os = "linux")]
fn system_hard_headroom() -> Option<u64> {
    let read = |path: &str| std::fs::read_to_string(path).ok();
    let mut least: Option<u64> = None;
    let mut keep = |left: u64| least = Some(least.map_or(left, |least| least.min(left)));
    // cgroup v2: the process's group and every group above it.
    if let Some(own) = read("/proc/self/cgroup")
        .as_deref()
        .and_then(cgroup_v2_path)
    {
        let mut dir = std::path::PathBuf::from("/sys/fs/cgroup").join(own.trim_start_matches('/'));
        loop {
            let limit = std::fs::read_to_string(dir.join("memory.max"))
                .ok()
                .and_then(|text| limit_bytes(&text));
            let current = std::fs::read_to_string(dir.join("memory.current"))
                .ok()
                .and_then(|text| text.trim().parse::<u64>().ok());
            if let (Some(limit), Some(current)) = (limit, current) {
                keep(limit.saturating_sub(current));
            }
            if dir == std::path::Path::new("/sys/fs/cgroup") || !dir.pop() {
                break;
            }
        }
    }
    // cgroup v1.
    if let (Some(limit), Some(usage)) = (
        read("/sys/fs/cgroup/memory/memory.limit_in_bytes")
            .as_deref()
            .and_then(limit_bytes),
        read("/sys/fs/cgroup/memory/memory.usage_in_bytes")
            .and_then(|text| text.trim().parse::<u64>().ok()),
    ) {
        keep(limit.saturating_sub(usage));
    }
    // `ulimit -v`: counts address space, not resident memory.
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: getrlimit writes one rlimit.
    if unsafe { libc::getrlimit(libc::RLIMIT_AS, &mut limit) } == 0
        && limit.rlim_cur != libc::RLIM_INFINITY
    {
        if let Some(size) = read("/proc/self/status").as_deref().and_then(vm_size) {
            keep((limit.rlim_cur as u64).saturating_sub(size));
        }
    }
    least
}

#[cfg(not(target_os = "linux"))]
fn system_hard_headroom() -> Option<u64> {
    None
}

/// `MemAvailable` of `/proc/meminfo`, in bytes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn meminfo_available(meminfo: &str) -> Option<u64> {
    kib_field(meminfo, "MemAvailable:")
}

/// `VmSize` of `/proc/self/status`, in bytes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn vm_size(status: &str) -> Option<u64> {
    kib_field(status, "VmSize:")
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn kib_field(text: &str, name: &str) -> Option<u64> {
    let line = text.lines().find(|line| line.starts_with(name))?;
    let kib: u64 = line[name.len()..]
        .trim()
        .trim_end_matches("kB")
        .trim()
        .parse()
        .ok()?;
    Some(kib * 1024)
}

/// The process's cgroup v2 path, from `/proc/self/cgroup` (`0::/path`).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn cgroup_v2_path(cgroup: &str) -> Option<&str> {
    cgroup.lines().find_map(|line| line.strip_prefix("0::"))
}

/// A memory limit as a cgroup file has it: bytes, `max` (none), or v1's
/// near-`u64::MAX` for none.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn limit_bytes(text: &str) -> Option<u64> {
    let bytes: u64 = text.trim().parse().ok()?;
    (bytes < 1 << 60).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * MIB;

    #[test]
    fn the_pool_follows_cores_when_memory_is_plenty_or_unknown() {
        assert_eq!(pool_size(8, 1000, 1, None), 8);
        assert_eq!(pool_size(8, 1000, 1, Some(64 * GIB)), 8);
        // No more workers than batches of files.
        assert_eq!(pool_size(8, 3, 1, Some(64 * GIB)), 3);
        assert_eq!(pool_size(8, 10, 4, None), 3);
        assert_eq!(pool_size(8, 0, 1, None), 1);
    }

    #[test]
    fn the_pool_shrinks_to_what_the_headroom_pays_for() {
        // Half of 1 GiB pays for three workers of 160 MiB.
        assert_eq!(pool_size(16, 10_000, 1, Some(GIB)), 3);
        // More files in flight per worker cost more.
        assert!(pool_size(16, 10_000, 8, Some(4 * GIB)) < pool_size(16, 10_000, 1, Some(4 * GIB)));
        // Never fewer than one.
        assert_eq!(pool_size(16, 10_000, 1, Some(MIB)), 1);
        assert_eq!(pool_size(16, 10_000, 1, Some(0)), 1);
    }

    #[test]
    fn workers_retire_one_at_a_time_when_memory_runs_low() {
        let available = Arc::new(std::sync::atomic::AtomicU64::new(64 * GIB));
        let watched = Arc::clone(&available);
        let pool = Pool::watching(
            4,
            100,
            Duration::ZERO,
            Box::new(move || Some(watched.load(Ordering::SeqCst))),
        );
        assert!(!pool.retire());
        assert_eq!(pool.active(), 4);
        // Enough for two workers of 100.
        available.store(250, Ordering::SeqCst);
        assert!(pool.retire());
        assert!(pool.retire());
        assert_eq!(pool.active(), 2);
        assert!(!pool.retire());
        // The last worker stays, however short memory is.
        available.store(0, Ordering::SeqCst);
        assert!(pool.retire());
        assert!(!pool.retire());
        assert_eq!(pool.active(), 1);
    }

    #[test]
    fn the_pool_looks_at_memory_at_most_once_an_interval() {
        let looks = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&looks);
        let pool = Pool::watching(
            4,
            100,
            Duration::from_secs(3600),
            Box::new(move || {
                counted.fetch_add(1, Ordering::SeqCst);
                Some(0)
            }),
        );
        for _ in 0..10 {
            assert!(!pool.retire());
        }
        assert_eq!(looks.load(Ordering::SeqCst), 0);
        assert_eq!(pool.active(), 4);
    }

    #[test]
    fn reads_linux_memory_files() {
        let meminfo = "MemTotal:       16384000 kB\nMemFree:  1000 kB\nMemAvailable:    2048 kB\n";
        assert_eq!(meminfo_available(meminfo), Some(2048 * 1024));
        assert_eq!(meminfo_available("MemTotal: 1 kB\n"), None);
        assert_eq!(
            vm_size("Name:\tcodemod\nVmPeak:\t  9 kB\nVmSize:\t  4 kB\n"),
            Some(4096)
        );
        assert_eq!(
            cgroup_v2_path("0::/system.slice/run-u1.scope\n"),
            Some("/system.slice/run-u1.scope")
        );
        assert_eq!(cgroup_v2_path("12:memory:/docker/x\n"), None);
        assert_eq!(limit_bytes("2684354560\n"), Some(2_684_354_560));
        assert_eq!(limit_bytes("max\n"), None);
        assert_eq!(limit_bytes("9223372036854771712\n"), None);
    }

    #[test]
    fn the_headroom_is_known_here() {
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            let headroom = headroom().expect("headroom");
            assert!(headroom.available > 0);
        }
    }
}
