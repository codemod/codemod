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
//! - the keys it *checked*: the ones it was refused because they were on
//!   the stack from outside (its *cuts*), and the ones it found off the
//!   stack and entered;
//! - whether a limit stopped it anywhere (*truncated*), its depth argument,
//!   and how full each limited stack was from outside.
//!
//! A kept answer is given again only where working it out anew would make
//! every one of those checks the same way: the keys on the stack among the
//! ones it checked are exactly its cuts, and either the depth and the
//! limited stacks' fill are what they were, or nothing was truncated and
//! there is at least as much room as there was (a depth or fill no larger:
//! every limit check passed and still passes). The answer is then the one
//! the walk gives, by construction, not an approximation of it. A walk
//! inside a cycle depends on which of the cycle's keys are in progress, so
//! the memo takes it from once per way of reaching each key to once per
//! set of keys in progress that it checks.
//!
//! Each key's answers are grouped by the keys they checked, and found in a
//! group by those of them on the stack now (their cuts, if one is given).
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

/// About how many bytes of answers one thread keeps during one outermost
/// walk; past it, answers are worked out and not kept.
const MAX_KEPT_BYTES: usize = 128 << 20;

/// Most answers kept for one key in a [`WalkMemo`].
const MAX_SHARED: usize = 16;

/// A key's part in the hash of a set of keys (order does not matter).
fn mix(id: Id) -> u64 {
    let mut x = (id as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A set of interned keys.
#[derive(Default, Clone, PartialEq, Eq)]
struct Bits(Vec<u64>);

impl Bits {
    fn insert(&mut self, id: Id) {
        let (word, bit) = (id as usize / 64, id % 64);
        if self.0.len() <= word {
            self.0.resize(word + 1, 0);
        }
        self.0[word] |= 1 << bit;
    }

    fn remove(&mut self, id: Id) {
        let (word, bit) = (id as usize / 64, id % 64);
        if let Some(w) = self.0.get_mut(word) {
            *w &= !(1 << bit);
        }
    }

    fn contains(&self, id: Id) -> bool {
        let (word, bit) = (id as usize / 64, id % 64);
        self.0.get(word).is_some_and(|w| w & (1 << bit) != 0)
    }

    fn union(&mut self, other: &Bits) {
        if self.0.len() < other.0.len() {
            self.0.resize(other.0.len(), 0);
        }
        for (mine, theirs) in self.0.iter_mut().zip(&other.0) {
            *mine |= theirs;
        }
    }

    /// Without its trailing empty words, to keep or compare.
    fn shrunk(mut self) -> Bits {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self.0.shrink_to_fit();
        self
    }
}

/// A kept answer.
struct Entry {
    /// Its depth argument.
    depth: u32,
    truncated: bool,
    /// How full each limited stack was from outside (nonzero only).
    fill: Vec<(&'static str, usize)>,
    /// Its cuts, sorted (none for an answer worked out at the top).
    cuts: Box<[Id]>,
    value: Box<dyn Any>,
}

impl Entry {
    /// Whether the room the walk has now is the room it had: see the
    /// module docs.
    fn fits(&self, depth: u32, fill: &[(&'static str, usize)]) -> bool {
        if self.truncated {
            return depth == self.depth && fill == self.fill.as_slice();
        }
        depth <= self.depth
            && fill.iter().all(|(name, count)| {
                self.fill
                    .iter()
                    .find(|(kept, _)| kept == name)
                    .is_some_and(|(_, kept)| count <= kept)
            })
    }
}

/// A key's answers that checked the same keys, by the hash of their cuts.
struct Group {
    checked: Bits,
    by_cuts: FxHashMap<u64, Vec<Entry>>,
}

/// A key's kept answers.
#[derive(Default)]
struct Kept {
    /// Worked out with every guard stack empty.
    top: Vec<Entry>,
    groups: Vec<Group>,
}

/// What a frame being worked out has seen so far.
struct Rec {
    /// Guard entries below this are outside the frame.
    base: usize,
    truncated: bool,
    cuts: FxHashSet<Id>,
    entered: Bits,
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
    memo: FxHashMap<LocalKey, Kept>,
    /// About how many bytes `memo` holds.
    kept: usize,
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
            self.kept = 0;
            if keys {
                self.ids.clear();
                self.paths.clear();
            }
        }
    }

    /// The limited stacks' fill, nonzero only, sorted.
    fn limited_fill(&self) -> Vec<(&'static str, usize)> {
        let mut fill: Vec<_> = self
            .fill
            .iter()
            .filter(|(_, &count)| count > 0)
            .map(|(&name, &count)| (name, count))
            .collect();
        fill.sort_unstable();
        fill
    }

    /// Adds what a frame, or a kept answer given now, depends on to the
    /// frame being worked out: its truncation, its cuts of keys outside
    /// that frame, and the keys it entered (`checked` less its cuts).
    fn merge(&mut self, truncated: bool, cuts: &[Id], checked: &Bits) {
        let Some(top) = self.frames.last_mut() else {
            return;
        };
        top.truncated |= truncated;
        if top.base == 0 {
            return;
        }
        let base = top.base;
        top.entered.union(checked);
        for &id in cuts {
            match self.on_stack.get(&id) {
                // Outside the frame: a cut of the frame too. It was on the
                // stack all through the frame, so nothing in it entered it.
                Some(&at) if at < base => {
                    top.cuts.insert(id);
                    top.entered.remove(id);
                }
                // Entered inside the frame: it stays entered.
                _ => {}
            }
        }
    }

    /// The kept answer for `key` that working it out now would give, if
    /// there is one: its group's checked keys (to merge) and the entry.
    fn find(&self, key: &LocalKey, depth: u32) -> Option<(&Bits, &Entry)> {
        static NONE: OnceLock<Bits> = OnceLock::new();
        let kept = self.memo.get(key)?;
        let fill = self.limited_fill();
        if self.stack.is_empty() {
            let entry = kept.top.iter().find(|entry| entry.fits(depth, &fill))?;
            return Some((NONE.get_or_init(Bits::default), entry));
        }
        let mut here = Vec::new();
        for group in &kept.groups {
            here.clear();
            here.extend(
                self.stack
                    .iter()
                    .copied()
                    .filter(|&id| group.checked.contains(id)),
            );
            here.sort_unstable();
            let hash = here.iter().fold(0, |hash, &id| hash ^ mix(id));
            let Some(entries) = group.by_cuts.get(&hash) else {
                continue;
            };
            let found = entries
                .iter()
                .find(|entry| *entry.cuts == *here && entry.fits(depth, &fill));
            if let Some(entry) = found {
                return Some((&group.checked, entry));
            }
        }
        None
    }

    /// Keeps an answer worked out as `rec`, `size` bytes.
    fn keep(&mut self, key: LocalKey, depth: u32, rec: Rec, value: Box<dyn Any>, size: usize) {
        if self.kept >= MAX_KEPT_BYTES {
            return;
        }
        let fill = self.limited_fill();
        self.kept += std::mem::size_of::<Entry>()
            + size
            + fill.len() * std::mem::size_of::<(&str, usize)>()
            + rec.cuts.len() * std::mem::size_of::<Id>();
        let kept = self.memo.entry(key).or_default();
        if rec.base == 0 {
            kept.top.push(Entry {
                depth,
                truncated: rec.truncated,
                fill,
                cuts: Box::new([]),
                value,
            });
            return;
        }
        let mut cuts: Vec<Id> = rec.cuts.into_iter().collect();
        cuts.sort_unstable();
        let mut checked = rec.entered;
        for &id in &cuts {
            checked.insert(id);
        }
        let checked = checked.shrunk();
        let hash = cuts.iter().fold(0, |hash, &id| hash ^ mix(id));
        let at = match kept.groups.iter().position(|g| g.checked == checked) {
            Some(at) => at,
            None => {
                self.kept += std::mem::size_of::<Group>() + checked.0.len() * 8 + 64;
                kept.groups.push(Group {
                    checked,
                    by_cuts: FxHashMap::default(),
                });
                kept.groups.len() - 1
            }
        };
        kept.groups[at]
            .by_cuts
            .entry(hash)
            .or_default()
            .push(Entry {
                depth,
                truncated: rec.truncated,
                fill,
                cuts: cuts.into(),
                value,
            });
    }
}

thread_local! {
    static STATS: RefCell<FxHashMap<(&'static str, &'static str), u64>> =
        RefCell::new(FxHashMap::default());
    static STATE: RefCell<State> = RefCell::new(State::default());
    static MODE_OVERRIDE: Cell<Option<Mode>> = const { Cell::new(None) };
    /// Set while method calls follow values only (see
    /// `query::with_values_only`). Part of every memo key.
    static VALUES_ONLY: Cell<bool> = const { Cell::new(false) };
}

/// Counts of what the memo did on this thread, by answer kind: (kind,
/// what) -> count, what being "hit", "shared hit" or "miss".
pub fn stats() -> Vec<((&'static str, &'static str), u64)> {
    STATS.with(|stats| {
        let mut all: Vec<_> = stats.borrow().iter().map(|(k, v)| (*k, *v)).collect();
        all.sort_unstable();
        all
    })
}

/// Clears [`stats`] on this thread.
pub fn clear_stats() {
    STATS.with(|stats| stats.borrow_mut().clear());
}

fn count(kind: &'static str, what: &'static str) {
    STATS.with(|stats| *stats.borrow_mut().entry((kind, what)).or_insert(0) += 1);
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
        if list.len() < MAX_SHARED {
            list.push((depth, truncated, Arc::new(value)));
        }
    }
}

/// What a memoized answer is of.
pub struct Query<'a> {
    pub kind: &'static str,
    pub path: &'a Path,
    pub node: u32,
    /// Anything else the answer is a function of (flags; exact values
    /// only).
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
        let mut state = state.borrow_mut();
        let (checked, entry) = state.find(&local_key, query.depth)?;
        let value = entry.value.downcast_ref::<T>()?.clone();
        let (truncated, cuts, checked) = (entry.truncated, entry.cuts.clone(), checked.clone());
        state.merge(truncated, &cuts, &checked);
        Some(value)
    });
    if let Some(value) = hit {
        count(query.kind, "hit");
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
            count(query.kind, "shared hit");
            STATE.with(|state| state.borrow_mut().merge(truncated, &[], &Bits::default()));
            return value;
        }
    }
    // Worked out, as a frame of its own.
    count(query.kind, "miss");
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let base = state.stack.len();
        state.frames.push(Rec {
            base,
            truncated: false,
            cuts: FxHashSet::default(),
            entered: Bits::default(),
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
        let mut state = state.borrow_mut();
        let rec = state.frames.pop().expect("the frame");
        if top {
            if let Some(shared) = shared {
                shared.put(shared_key(), query.depth, rec.truncated, value.clone());
            }
        }
        // The frame's dependencies are its parent's too.
        let cuts: Vec<Id> = rec.cuts.iter().copied().collect();
        state.merge(rec.truncated, &cuts, &rec.entered);
        let size = std::mem::size_of::<T>();
        state.keep(local_key, query.depth, rec, Box::new(value.clone()), size);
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

    /// A walk over a graph where node n reaches the nodes after it, and
    /// the last one the first: one cycle.
    fn ring(node: u32, nodes: u32, skip: u32) -> Option<u32> {
        guarded(&A, Path::new("r.py"), node, 0, || {
            Some(memo(q(100 + node, 0), None, || {
                let mut total = node + 1;
                let next = (node + 1) % nodes;
                total += ring(next, nodes, skip).unwrap_or(0);
                if node.is_multiple_of(skip) {
                    total += ring((node + 2) % nodes, nodes, skip).unwrap_or(0);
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
                let found = (0..nodes).map(|n| reach(n, nodes)).collect::<Vec<_>>();
                assert!(found.iter().all(Option::is_some));
                for skip in 1..4 {
                    for start in 0..nodes {
                        assert!(ring(start, nodes, skip).is_some());
                    }
                }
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
    fn an_answer_cut_at_a_key_not_on_the_stack_now_is_not_given() {
        with_mode(Mode::On, || {
            let path = Path::new("c.py");
            // x reads y; with y on the stack, x is cut there.
            let y = || guarded(&A, path, 2, 0, || Some(2));
            let x = || {
                guarded(&A, path, 1, 0, || {
                    memo(q(1, 0), None, || Some(y().unwrap_or(0) + 1))
                })
            };
            guarded(&A, path, 9, 0, || {
                guarded(&A, path, 2, 0, || {
                    assert_eq!(x(), Some(1));
                    Some(())
                });
                assert_eq!(x(), Some(3));
                Some(())
            });
        });
    }

    #[test]
    fn a_truncated_answer_needs_the_same_room() {
        with_mode(Mode::Check, || {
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
            let p: &'static Path = Path::new("l.py");
            let key = check(&A, p, 50, 0).unwrap();
            let _outer = key.enter();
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
