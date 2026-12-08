//! The recursive walks that work out types, call targets and owners, on
//! one thread: the guards that stop them going round a cycle, and an exact
//! memo of their answers.
//!
//! # Guards
//!
//! A walk that may come back to where it started (`b = b.inner`, `f()()`
//! inside `f`, a chain of reassignments on branches) pushes a key onto a
//! guard stack ([`Stack`]) while it works, and refuses to enter a key that
//! is already there ([`check`]). Some stacks also refuse to grow past a
//! limit, and some walks carry a depth they stop at; both are cuts that
//! depend on how deep the walk already is ([`cut`]).
//!
//! # The memo
//!
//! An answer is a function of its arguments and of what the guards saw
//! while it was worked out. [`memo`] keeps each answer with exactly that:
//!
//! - the keys it was refused because they were on the stack from outside
//!   (its *cuts*);
//! - the keys it found off the stack, and entered (its *entered* set): a
//!   key that is on the stack now would be refused where it was entered;
//! - whether a limit stopped it anywhere (*truncated*), its depth argument,
//!   and how full each limited stack was from outside.
//!
//! A kept answer is given again only when working it out anew would make
//! every one of those checks the same way: every cut key is on the stack,
//! no entered key is, and either the depth and the limited stacks' fill
//! are what they were, or nothing was truncated and there is at least as
//! much room as there was (a depth or fill no larger: every limit check
//! passed and still passes). The answer is then the one the walk gives,
//! by construction, not an approximation of it.
//!
//! An answer worked out with every guard stack empty depends on none of
//! that: it is given again whenever the stacks are empty, and, when the
//! host keeps a [`WalkMemo`], for the rest of the step (until an edit).
//! Other answers live until the outermost walk on the thread ends.
//!
//! `CODEMOD_WALK_MEMO=off` turns the memo off; `CODEMOD_WALK_MEMO=check`
//! works every answer out both ways, the memo's and afresh with no memo,
//! and panics where they differ.

use parking_lot::RwLock;
use rustc_hash::{FxHashMap, FxHashSet};
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

/// A guard stack: its name, and how many keys it holds at most.
pub struct Stack {
    pub name: &'static str,
    pub limit: Option<usize>,
}

/// Whether the memo is used, and checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    On,
    Off,
    /// Every answer worked out both ways, and compared.
    Check,
}

fn env_mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("CODEMOD_WALK_MEMO").as_deref() {
        Ok("off") => Mode::Off,
        Ok("check") => Mode::Check,
        _ => Mode::On,
    })
}

/// The memo's mode on this thread.
pub fn mode() -> Mode {
    MODE_OVERRIDE.with(Cell::get).unwrap_or_else(env_mode)
}

/// Runs `work` with the memo in `mode` on this thread (tests).
pub fn with_mode<T>(mode: Mode, work: impl FnOnce() -> T) -> T {
    struct Restore(Option<Mode>);
    impl Drop for Restore {
        fn drop(&mut self) {
            MODE_OVERRIDE.with(|cell| cell.set(self.0));
        }
    }
    let _restore = Restore(MODE_OVERRIDE.with(|cell| cell.replace(Some(mode))));
    work()
}

/// Answers [`Mode::Check`] found to differ (it panics too).
pub static MISMATCHES: AtomicUsize = AtomicUsize::new(0);

/// A guard key, interned: (stack, file, node, sub).
type Id = u32;

/// What a memoized answer is of: (kind, file, node, extra, values only).
type LocalKey = (&'static str, u32, u32, u64, bool);
type SharedKey = (&'static str, PathBuf, u32, u64, bool);

/// What an answer depends on, besides its key.
struct Deps {
    /// The answer's depth argument.
    depth: u32,
    truncated: bool,
    /// None: worked out with every guard stack empty.
    context: Option<Context>,
}

struct Context {
    /// How full each limited stack was from outside (nonzero only).
    fill: Vec<(&'static str, usize)>,
    cuts: Vec<Id>,
    entered: FxHashSet<Id>,
}

struct Entry {
    deps: Deps,
    value: Box<dyn Any>,
}

/// What a frame being worked out has seen so far.
struct Rec {
    /// Guard entries below this are outside the frame.
    base: usize,
    truncated: bool,
    cuts: FxHashSet<Id>,
    entered: FxHashSet<Id>,
}

#[derive(Default)]
struct State {
    paths: FxHashMap<PathBuf, u32>,
    ids: FxHashMap<(&'static str, u32, u32, u32), Id>,
    /// Keys on the guard stacks, in push order.
    stack: Vec<Id>,
    /// Where each key on the stacks is.
    on_stack: FxHashMap<Id, usize>,
    /// How many keys each limited stack holds.
    fill: FxHashMap<&'static str, usize>,
    frames: Vec<Rec>,
    /// Over zero while an answer is worked out afresh for [`Mode::Check`]:
    /// nothing is kept or recorded.
    fresh: u32,
    memo: FxHashMap<LocalKey, Vec<Entry>>,
}

impl State {
    fn path_id(&mut self, path: &Path) -> u32 {
        if let Some(&id) = self.paths.get(path) {
            return id;
        }
        let id = self.paths.len() as u32;
        self.paths.insert(path.to_path_buf(), id);
        id
    }

    fn intern(&mut self, stack: &'static str, path: &Path, node: u32, sub: u32) -> Id {
        let path = self.path_id(path);
        let next = self.ids.len() as Id;
        *self.ids.entry((stack, path, node, sub)).or_insert(next)
    }

    fn recording(&self) -> bool {
        self.fresh == 0
    }

    /// Nothing in progress: what is kept here is dropped. The keys are
    /// interned afresh only when a guard comes off (`keys`): a [`Key`] from
    /// [`check`] may still be entered after a frame ends.
    fn settle(&mut self, keys: bool) {
        if self.stack.is_empty() && self.frames.is_empty() {
            self.memo.clear();
            if keys {
                self.ids.clear();
                self.paths.clear();
            }
        }
    }
}

fn limited_fill(fill: &FxHashMap<&'static str, usize>) -> Vec<(&'static str, usize)> {
    let mut fill: Vec<_> = fill
        .iter()
        .filter(|(_, &count)| count > 0)
        .map(|(&name, &count)| (name, count))
        .collect();
    fill.sort_unstable();
    fill
}

/// Adds what a frame (or a kept answer) depends on to the frame now being
/// worked out: its cuts of keys outside that frame too, and what it
/// entered.
fn merge(
    frames: &mut [Rec],
    on_stack: &FxHashMap<Id, usize>,
    truncated: bool,
    cuts: &[Id],
    entered: &FxHashSet<Id>,
) {
    let Some(top) = frames.last_mut() else {
        return;
    };
    top.truncated |= truncated;
    if top.base == 0 {
        return;
    }
    let base = top.base;
    top.cuts.extend(
        cuts.iter()
            .copied()
            .filter(|id| on_stack.get(id).is_some_and(|&at| at < base)),
    );
    top.entered.extend(entered.iter().copied());
}

/// Whether working the answer out now would make every check it made the
/// same way (see the module docs).
fn valid(
    stack: &[Id],
    on_stack: &FxHashMap<Id, usize>,
    fill: &FxHashMap<&'static str, usize>,
    deps: &Deps,
    depth: u32,
) -> bool {
    let room = depth == deps.depth || (!deps.truncated && depth <= deps.depth);
    if !room {
        return false;
    }
    let Some(context) = &deps.context else {
        return stack.is_empty();
    };
    if stack.is_empty() {
        return false;
    }
    let fill = limited_fill(fill);
    let fill_ok = if deps.truncated {
        fill == context.fill
    } else {
        fill.iter().all(|(name, count)| {
            context
                .fill
                .iter()
                .find(|(kept, _)| kept == name)
                .is_some_and(|(_, kept)| count <= kept)
        })
    };
    fill_ok
        && context.cuts.iter().all(|id| on_stack.contains_key(id))
        && stack.iter().all(|id| !context.entered.contains(id))
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
    static MODE_OVERRIDE: Cell<Option<Mode>> = const { Cell::new(None) };
    /// Set while method calls follow values only (see
    /// `query::with_values_only`). Part of every memo key.
    static VALUES_ONLY: Cell<bool> = const { Cell::new(false) };
}

/// Whether method calls follow values only on this thread.
pub fn values_only() -> bool {
    VALUES_ONLY.with(Cell::get)
}

/// Runs `work` with [`values_only`] set to `on`, restoring it after, even
/// by a panic.
pub fn with_values_only<T>(on: bool, work: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            VALUES_ONLY.with(|cell| cell.set(self.0));
        }
    }
    let _restore = Restore(VALUES_ONLY.with(|cell| cell.replace(on)));
    work()
}

/// Whether nothing is on any guard stack: an answer worked out now
/// depends on nothing around it.
pub fn at_top() -> bool {
    STATE.with(|state| state.borrow().stack.is_empty())
}

/// A limit stopped the walk (a depth argument, a full stack): what is
/// worked out around it depends on how deep it already was.
pub fn cut() {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        if state.recording() {
            if let Some(top) = state.frames.last_mut() {
                top.truncated = true;
            }
        }
    });
}

/// A key entered on its stack: taken off when dropped.
pub struct Entered {
    id: Id,
    stack: &'static Stack,
}

impl Drop for Entered {
    fn drop(&mut self) {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            let popped = state.stack.pop();
            debug_assert_eq!(popped, Some(self.id));
            state.on_stack.remove(&self.id);
            if self.stack.limit.is_some() {
                if let Some(count) = state.fill.get_mut(self.stack.name) {
                    *count -= 1;
                }
            }
            state.settle(true);
        });
    }
}

/// A key that may go on a stack: see [`check`].
#[derive(Clone, Copy)]
pub struct Key {
    id: Id,
    stack: &'static Stack,
}

impl Key {
    /// Puts the key on its stack until the returned guard is dropped.
    pub fn enter(self) -> Entered {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            let at = state.stack.len();
            state.stack.push(self.id);
            state.on_stack.insert(self.id, at);
            if self.stack.limit.is_some() {
                *state.fill.entry(self.stack.name).or_insert(0) += 1;
            }
        });
        Entered {
            id: self.id,
            stack: self.stack,
        }
    }
}

/// Whether the walk may enter (`stack`, file, node, sub): None when the key
/// is already on the stack, or the stack is full. Either way the check is
/// recorded for the answers being worked out.
pub fn check(stack: &'static Stack, path: &Path, node: u32, sub: u32) -> Option<Key> {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let id = state.intern(stack.name, path, node, sub);
        let recording = state.recording();
        let base = state.frames.last().map(|top| top.base);
        if let Some(&at) = state.on_stack.get(&id) {
            if recording && base.is_some_and(|base| at < base) {
                state.frames.last_mut().expect("a frame").cuts.insert(id);
            }
            return None;
        }
        if recording && base.is_some_and(|base| base > 0) {
            state.frames.last_mut().expect("a frame").entered.insert(id);
        }
        let full = stack
            .limit
            .is_some_and(|limit| state.fill.get(stack.name).copied().unwrap_or(0) >= limit);
        if full {
            if recording {
                if let Some(top) = state.frames.last_mut() {
                    top.truncated = true;
                }
            }
            return None;
        }
        Some(Key { id, stack })
    })
}

/// [`check`], then `work` with the key entered.
pub fn guarded<T>(
    stack: &'static Stack,
    path: &Path,
    node: u32,
    sub: u32,
    work: impl FnOnce() -> Option<T>,
) -> Option<T> {
    let key = check(stack, path, node, sub)?;
    let _entered = key.enter();
    work()
}

/// A shared answer: its depth argument, whether it was truncated, and
/// the answer.
type SharedEntry = (u32, bool, Arc<dyn Any + Send + Sync>);

/// Answers worked out with every guard stack empty, kept for a step
/// (cleared on an edit, with the host's other tables).
#[derive(Default)]
pub struct WalkMemo {
    entries: RwLock<FxHashMap<SharedKey, Vec<SharedEntry>>>,
}

impl WalkMemo {
    pub fn clear(&self) {
        self.entries.write().clear();
    }

    fn get<T: Clone + 'static>(&self, key: &SharedKey, depth: u32) -> Option<(T, bool)> {
        let entries = self.entries.read();
        entries
            .get(key)?
            .iter()
            .find_map(|(kept, truncated, value)| {
                let room = depth == *kept || (!truncated && depth <= *kept);
                if !room {
                    return None;
                }
                value.downcast_ref::<T>().map(|v| (v.clone(), *truncated))
            })
    }

    fn put<T: Send + Sync + 'static>(&self, key: SharedKey, depth: u32, truncated: bool, value: T) {
        let mut entries = self.entries.write();
        let list = entries.entry(key).or_default();
        if list.len() < MAX_ENTRIES {
            list.push((depth, truncated, Arc::new(value)));
        }
    }
}

/// Most answers kept for one key.
const MAX_ENTRIES: usize = 128;

/// What a memoized answer is of.
pub struct Query<'a> {
    pub kind: &'static str,
    pub path: &'a Path,
    pub node: u32,
    /// Anything else the answer is a function of (flags, a name's hash
    /// is not enough: use only exact values).
    pub extra: u64,
    /// The walk's depth argument, if it stops at a depth (0 if not).
    pub depth: u32,
}

/// `work`'s answer for `query`: a kept one when working it out anew would
/// give the same (see the module docs), else worked out and kept.
/// `shared`: where answers that depend on nothing around them are kept
/// for the step, for answers that may be kept across threads.
pub fn memo<T>(query: Query<'_>, shared: Option<&WalkMemo>, work: impl Fn() -> T) -> T
where
    T: Clone + PartialEq + Debug + Send + Sync + 'static,
{
    match mode() {
        Mode::Off => work(),
        Mode::On => memo_on(&query, shared, &work),
        Mode::Check => {
            if STATE.with(|state| state.borrow().fresh > 0) {
                return work();
            }
            let found = memo_on(&query, shared, &work);
            let fresh = fresh(&work);
            if found != fresh {
                MISMATCHES.fetch_add(1, Ordering::Relaxed);
                panic!(
                    "walk memo: {} at {}:{} (depth {}) gave {:?}, worked out afresh {:?}",
                    query.kind,
                    query.path.display(),
                    query.node,
                    query.depth,
                    found,
                    fresh
                );
            }
            found
        }
    }
}

/// `work` with no memo and nothing recorded.
fn fresh<T>(work: &impl Fn() -> T) -> T {
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            STATE.with(|state| state.borrow_mut().fresh -= 1);
        }
    }
    STATE.with(|state| state.borrow_mut().fresh += 1);
    let _restore = Restore;
    work()
}

fn memo_on<T>(query: &Query<'_>, shared: Option<&WalkMemo>, work: &impl Fn() -> T) -> T
where
    T: Clone + PartialEq + Debug + Send + Sync + 'static,
{
    let values_only = values_only();
    let (local_key, top) = STATE.with(|state| {
        let mut state = state.borrow_mut();
        let path = state.path_id(query.path);
        (
            (query.kind, path, query.node, query.extra, values_only),
            state.stack.is_empty(),
        )
    });
    // Kept on this thread.
    let hit = STATE.with(|state| {
        let mut guard = state.borrow_mut();
        let state = &mut *guard;
        let entry = state.memo.get(&local_key)?.iter().find(|entry| {
            valid(
                &state.stack,
                &state.on_stack,
                &state.fill,
                &entry.deps,
                query.depth,
            )
        })?;
        let value = entry.value.downcast_ref::<T>()?.clone();
        match &entry.deps.context {
            Some(context) => merge(
                &mut state.frames,
                &state.on_stack,
                entry.deps.truncated,
                &context.cuts,
                &context.entered,
            ),
            None => merge(
                &mut state.frames,
                &state.on_stack,
                entry.deps.truncated,
                &[],
                &FxHashSet::default(),
            ),
        }
        Some(value)
    });
    if let Some(value) = hit {
        return value;
    }
    let shared_key = || {
        (
            query.kind,
            query.path.to_path_buf(),
            query.node,
            query.extra,
            values_only,
        )
    };
    if top {
        if let Some((value, truncated)) =
            shared.and_then(|shared| shared.get::<T>(&shared_key(), query.depth))
        {
            STATE.with(|state| {
                let mut guard = state.borrow_mut();
                let state = &mut *guard;
                merge(
                    &mut state.frames,
                    &state.on_stack,
                    truncated,
                    &[],
                    &FxHashSet::default(),
                );
            });
            return value;
        }
    }
    // Worked out, as a frame of its own.
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let base = state.stack.len();
        state.frames.push(Rec {
            base,
            truncated: false,
            cuts: FxHashSet::default(),
            entered: FxHashSet::default(),
        });
    });
    struct Close;
    impl Drop for Close {
        fn drop(&mut self) {
            // Only on a panic: the frame is dropped, nothing kept.
            STATE.with(|state| {
                let mut state = state.borrow_mut();
                state.frames.pop();
                state.settle(false);
            });
        }
    }
    let close = Close;
    let value = work();
    std::mem::forget(close);
    STATE.with(|state| {
        let mut guard = state.borrow_mut();
        let state = &mut *guard;
        let rec = state.frames.pop().expect("the frame");
        let context = (rec.base > 0).then(|| Context {
            fill: limited_fill(&state.fill),
            cuts: rec.cuts.into_iter().collect(),
            entered: rec.entered,
        });
        if top {
            if let Some(shared) = shared {
                shared.put(shared_key(), query.depth, rec.truncated, value.clone());
            }
        }
        // The frame's dependencies are its parent's too.
        match &context {
            Some(context) => merge(
                &mut state.frames,
                &state.on_stack,
                rec.truncated,
                &context.cuts,
                &context.entered,
            ),
            None => merge(
                &mut state.frames,
                &state.on_stack,
                rec.truncated,
                &[],
                &FxHashSet::default(),
            ),
        }
        let list = state.memo.entry(local_key).or_default();
        if list.len() < MAX_ENTRIES {
            list.push(Entry {
                deps: Deps {
                    depth: query.depth,
                    truncated: rec.truncated,
                    context,
                },
                value: Box::new(value.clone()),
            });
        }
        state.settle(false);
    });
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    static A: Stack = Stack {
        name: "a",
        limit: None,
    };
    static L: Stack = Stack {
        name: "l",
        limit: Some(2),
    };

    thread_local! {
        static CALLS: Cell<u32> = const { Cell::new(0) };
    }

    fn q(node: u32, depth: u32) -> Query<'static> {
        Query {
            kind: "t",
            path: Path::new("a.py"),
            node,
            extra: 0,
            depth,
        }
    }

    /// A walk over a graph where node n reaches every other node: the
    /// number of nodes it enters.
    fn reach(node: u32, nodes: u32) -> Option<u32> {
        guarded(&A, Path::new("a.py"), node, 0, || {
            Some(memo(q(node, 0), None, || {
                CALLS.with(|c| c.set(c.get() + 1));
                let mut total = 1;
                for other in 0..nodes {
                    total += reach(other, nodes).unwrap_or(0);
                }
                total
            }))
        })
    }

    #[test]
    fn a_kept_answer_is_given_only_where_the_same_cuts_happen() {
        with_mode(Mode::Check, || {
            // Check mode compares every answer with one worked out afresh.
            for nodes in 1..6 {
                CALLS.with(|c| c.set(0));
                let found = (0..nodes).map(|n| reach(n, nodes)).collect::<Vec<_>>();
                assert!(found.iter().all(Option::is_some));
            }
        });
        assert_eq!(MISMATCHES.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn the_memo_takes_a_cycle_from_paths_to_sets() {
        // Without it, every ordering of the nodes is walked (n! paths);
        // with it, each (node, set of nodes on the stack) once at most.
        let count = |mode: Mode| {
            with_mode(mode, || {
                CALLS.with(|c| c.set(0));
                let found = reach(0, 8);
                (found, CALLS.with(Cell::get))
            })
        };
        let (off, off_calls) = count(Mode::Off);
        let (on, on_calls) = count(Mode::On);
        assert_eq!(off, on);
        assert!(on_calls * 10 < off_calls, "{on_calls} vs {off_calls}");
    }

    #[test]
    fn an_answer_that_entered_a_key_on_the_stack_now_is_not_given() {
        with_mode(Mode::On, || {
            let path = Path::new("a.py");
            // x enters y, which reaches nothing: kept with y entered.
            let y = || guarded(&A, path, 2, 0, || Some(2));
            let x = || {
                guarded(&A, path, 1, 0, || {
                    memo(q(1, 0), None, || Some(y().unwrap_or(0) + 1))
                })
            };
            guarded(&A, path, 9, 0, || {
                assert_eq!(x(), Some(3));
                // With y on the stack, x cannot enter it.
                guarded(&A, path, 2, 0, || {
                    assert_eq!(x(), Some(1));
                    Some(())
                })
            });
        });
    }

    #[test]
    fn a_truncated_answer_needs_the_same_room() {
        with_mode(Mode::Check, || {
            let path = Path::new("a.py");
            // Each level enters the limited stack; at depth 2 it is full.
            fn levels(path: &'static Path, node: u32) -> u32 {
                match check(&L, path, node, 0) {
                    None => 0,
                    Some(key) => {
                        let _entered = key.enter();
                        memo(
                            Query {
                                kind: "l",
                                path,
                                node,
                                extra: 0,
                                depth: 0,
                            },
                            None,
                            || 1 + levels(path, node + 1),
                        )
                    }
                }
            }
            let _ = path;
            let p: &'static Path = Path::new("l.py");
            assert_eq!(levels(p, 0), 2);
            // From one level down, the same node gives less.
            let key = check(&L, p, 100, 0).unwrap();
            let _entered = key.enter();
            assert_eq!(levels(p, 1), 1);
        });
        assert_eq!(MISMATCHES.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn a_shared_answer_is_kept_across_walks() {
        with_mode(Mode::On, || {
            let shared = WalkMemo::default();
            CALLS.with(|c| c.set(0));
            for _ in 0..3 {
                let found = memo(q(5, 0), Some(&shared), || {
                    CALLS.with(|c| c.set(c.get() + 1));
                    7
                });
                assert_eq!(found, 7);
            }
            assert_eq!(CALLS.with(Cell::get), 1);
            shared.clear();
            memo(q(5, 0), Some(&shared), || {
                CALLS.with(|c| c.set(c.get() + 1));
                7
            });
            assert_eq!(CALLS.with(Cell::get), 2);
        });
    }
}
