//! Workspace tables built once, however many threads ask at the same time.
//!
//! A step's `forEachFile` workers share one provider. The first worker to
//! ask for a table (the callers table, the importers table) builds it; the
//! others wait for that build instead of starting their own.
//!
//! The build runs on a thread pool of its own, from a thread of its own.
//! A waiting thread blocks without taking work from any pool, and the build
//! never needs a thread that is waiting for it, so the two cannot deadlock
//! however the callers are scheduled (plain threads, rayon jobs, nested).

use parking_lot::{Condvar, Mutex};
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

/// How many tables were taken from an earlier provider instead of built.
static ADOPTED: AtomicUsize = AtomicUsize::new(0);

/// How many tables this process took from an earlier provider instead of
/// building them (see [`BuildOnce::offer`]), for tests.
pub fn adopted() -> usize {
    ADOPTED.load(Ordering::SeqCst)
}

enum State<T> {
    Empty,
    Building,
    Built(Arc<T>),
}

/// A value built once, on demand, and kept until [`BuildOnce::clear`].
///
/// A value built with [`BuildOnce::get_or_build_stamped`] also records the
/// stamp of what it was built from (the host's workspace state, see
/// `FlowHost::domain_stamp`). It can then be handed to the next provider
/// of the same workspace ([`BuildOnce::kept`], [`BuildOnce::offer`]),
/// which uses it instead of building only when its own stamp, taken at the
/// moment it would build, is the same.
pub struct BuildOnce<T> {
    state: Mutex<State<T>>,
    ready: Condvar,
    /// The stamp the built value was built (or adopted) at.
    stamp: Mutex<Option<u64>>,
    /// A value an earlier provider built, with its stamp: used instead of a
    /// build when the stamps agree, else dropped.
    offered: Mutex<Option<(u64, Arc<T>)>>,
}

impl<T> Default for BuildOnce<T> {
    fn default() -> Self {
        BuildOnce {
            state: Mutex::new(State::Empty),
            ready: Condvar::new(),
            stamp: Mutex::new(None),
            offered: Mutex::new(None),
        }
    }
}

impl<T: Send + Sync> BuildOnce<T> {
    /// The value, built by `build` if no one has built it yet. While another
    /// thread builds it, wait for that build. If a build panics, the panic
    /// reaches its caller and the next caller builds again.
    pub fn get_or_build(&self, build: impl FnOnce() -> T + Send) -> Arc<T> {
        self.get_or_build_stamped(|| None, build)
    }

    /// [`Self::get_or_build`], where `stamp` says what the value would be
    /// built from. It runs once, on the build pool, just before the build. When a value was offered with the same stamp, that value is
    /// used and nothing is built. A `None` stamp never matches.
    pub fn get_or_build_stamped(
        &self,
        stamp: impl FnOnce() -> Option<u64> + Send,
        build: impl FnOnce() -> T + Send,
    ) -> Arc<T> {
        {
            let mut state = self.state.lock();
            loop {
                match &*state {
                    State::Built(value) => return Arc::clone(value),
                    State::Building => self.ready.wait(&mut state),
                    State::Empty => {
                        *state = State::Building;
                        break;
                    }
                }
            }
        }
        // The stamp is taken on the build pool too: it may index files in
        // parallel, which a waiting caller's pool must not be asked to do.
        let built = std::panic::catch_unwind(AssertUnwindSafe(|| {
            on_build_pool(|| {
                let stamp = stamp();
                let offered = self.offered.lock().take();
                *self.stamp.lock() = stamp;
                match (stamp, offered) {
                    (Some(now), Some((then, value))) if now == then => {
                        ADOPTED.fetch_add(1, Ordering::SeqCst);
                        value
                    }
                    _ => Arc::new(build()),
                }
            })
        }));
        let mut state = self.state.lock();
        match built {
            Ok(value) => {
                *state = State::Built(Arc::clone(&value));
                self.ready.notify_all();
                value
            }
            Err(panic) => {
                *state = State::Empty;
                self.ready.notify_all();
                drop(state);
                std::panic::resume_unwind(panic)
            }
        }
    }

    /// The value, if it is built.
    pub fn get(&self) -> Option<Arc<T>> {
        match &*self.state.lock() {
            State::Built(value) => Some(Arc::clone(value)),
            _ => None,
        }
    }

    /// Drop the value; the next caller builds it again. A build already
    /// running still stores its result when it finishes.
    pub fn clear(&self) {
        let mut state = self.state.lock();
        if matches!(*state, State::Built(_)) {
            *state = State::Empty;
        }
        drop(state);
        self.offered.lock().take();
    }

    /// The stamp of the built value, if it has one.
    pub fn stamp(&self) -> Option<u64> {
        self.get()?;
        *self.stamp.lock()
    }

    /// The built value with the stamp it was built at, for the next
    /// provider of the same workspace. None when nothing is built or the
    /// value has no stamp.
    pub fn kept(&self) -> Option<(u64, Arc<T>)> {
        let value = self.get()?;
        let stamp = (*self.stamp.lock())?;
        Some((stamp, value))
    }

    /// Offer a value an earlier provider built (see [`Self::kept`]). The
    /// first stamped build uses it if the stamps agree.
    pub fn offer(&self, kept: (u64, Arc<T>)) {
        *self.offered.lock() = Some(kept);
    }
}

/// One stamp from several: what a table was built from when it also used
/// other tables (each with its own stamp, or none when not built).
pub fn mix_stamps(parts: &[Option<u64>]) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    parts.hash(&mut hasher);
    parts[0]?;
    Some(hasher.finish())
}

/// The pool workspace tables are built on, apart from rayon's global pool.
fn build_pool() -> &'static rayon::ThreadPool {
    static POOL: OnceLock<rayon::ThreadPool> = OnceLock::new();
    POOL.get_or_init(|| {
        rayon::ThreadPoolBuilder::new()
            .thread_name(|index| format!("codemod-semantic-{index}"))
            .build()
            .expect("semantic analysis thread pool")
    })
}

/// Run `work` on the build pool, from a fresh thread: the calling thread
/// only waits for it (a worker of another pool would otherwise run that
/// pool's jobs while it waits, and one of them could be waiting for us).
fn on_build_pool<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        scope
            .spawn(|| build_pool().install(work))
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[test]
    fn concurrent_askers_share_one_build() {
        let once: BuildOnce<usize> = BuildOnce::default();
        let builds = AtomicUsize::new(0);
        let values: Vec<usize> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|_| {
                    scope.spawn(|| {
                        *once.get_or_build(|| {
                            builds.fetch_add(1, Ordering::SeqCst);
                            std::thread::sleep(Duration::from_millis(50));
                            42
                        })
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert_eq!(values, vec![42; 8]);
        assert_eq!(builds.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn askers_inside_rayon_jobs_do_not_deadlock() {
        use rayon::prelude::*;
        // Every global-pool thread asks while the build itself needs a pool.
        let once: BuildOnce<usize> = BuildOnce::default();
        let total: usize = (0..64usize)
            .into_par_iter()
            .map(|_| *once.get_or_build(|| (0..1000usize).into_par_iter().sum()))
            .sum();
        assert_eq!(total, 64 * 499_500);
    }

    #[test]
    fn a_failed_build_is_retried() {
        let once: BuildOnce<usize> = BuildOnce::default();
        let failed = std::panic::catch_unwind(AssertUnwindSafe(|| {
            once.get_or_build(|| panic!("no"));
        }));
        assert!(failed.is_err());
        assert_eq!(*once.get_or_build(|| 7), 7);
        once.clear();
        assert_eq!(*once.get_or_build(|| 8), 8);
    }

    #[test]
    fn an_offered_value_is_used_only_at_the_same_stamp() {
        let once: BuildOnce<usize> = BuildOnce::default();
        once.offer((1, Arc::new(7)));
        // Another stamp: built, and the offer is gone.
        assert_eq!(*once.get_or_build_stamped(|| Some(2), || 8), 8);
        assert_eq!(once.kept(), Some((2, Arc::new(8))));
        let next: BuildOnce<usize> = BuildOnce::default();
        next.offer(once.kept().unwrap());
        assert_eq!(
            *next.get_or_build_stamped(|| Some(2), || panic!("built")),
            8
        );
        // No stamp: never taken, never kept.
        let unstamped: BuildOnce<usize> = BuildOnce::default();
        unstamped.offer((0, Arc::new(1)));
        assert_eq!(*unstamped.get_or_build(|| 5), 5);
        assert!(unstamped.kept().is_none());
        // Cleared: the offer goes too.
        let cleared: BuildOnce<usize> = BuildOnce::default();
        cleared.offer((3, Arc::new(1)));
        cleared.clear();
        assert_eq!(*cleared.get_or_build_stamped(|| Some(3), || 4), 4);
    }
}
