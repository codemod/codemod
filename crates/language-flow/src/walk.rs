//! The recursive walks that work out types and call results, on one thread:
//! their frames, the cuts their cycle guards and depth limits make, and the
//! answers kept for the rest of the outermost walk.
//!
//! A walk asks for the same answer again and again: a chain of calls on
//! values built by calls (`qs = qs.only(…)`, then `qs.get()`) asks for each
//! call's result once per way of reaching it, and a host's own inference
//! (Python's ORM shapes) asks the queries here, which ask the host again.
//! Each guard stops a cycle by refusing to enter a frame already on the
//! stack, so an answer may depend on what is in progress around it. An
//! answer is kept only when every cut that went into it was of a frame at
//! or inside its own: it is then what working it out anew gives. A cut by
//! a depth limit or a full stack depends on where the walk started, and
//! nothing around it is kept.
//!
//! Kept answers live until the outermost frame on the thread ends, so each
//! top-level query starts afresh and its answers do not depend on the
//! queries before it.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// What an answer is of ([`kept`]'s kind), and the (file, node) it is for.
type KeptKey = (&'static str, PathBuf, u32);

thread_local! {
    /// Frames on this thread's stack.
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    /// The outermost frame a cut inside the current frame reached (0: one
    /// that depends on where the walk started; `u32::MAX`: none).
    static LOW: Cell<u32> = const { Cell::new(u32::MAX) };
    static KEPT: RefCell<HashMap<KeptKey, Box<dyn Any>>> =
        RefCell::new(HashMap::new());
}

/// The depth of the current frame (1 for the outermost, 0 outside any).
/// A guard records it with the key it pushes, for [`cut_at`].
pub fn depth() -> u32 {
    DEPTH.with(Cell::get)
}

/// A guard refused to enter again the frame at `depth`.
pub fn cut_at(depth: u32) {
    LOW.with(|low| low.set(low.get().min(depth)));
}

/// A depth limit or a full stack stopped the walk: what is worked out
/// around it depends on where the walk started.
pub fn cut() {
    cut_at(0);
}

/// Restores the frame state when `work` ends, even by a panic.
struct Frame {
    depth: u32,
    outer_low: u32,
}

impl Drop for Frame {
    fn drop(&mut self) {
        let low = LOW.with(Cell::get);
        LOW.with(|cell| cell.set(self.outer_low.min(low)));
        DEPTH.with(|cell| cell.set(self.depth - 1));
        if self.depth == 1 {
            KEPT.with(|kept| kept.borrow_mut().clear());
        }
    }
}

/// Runs `work` as a frame; true when no cut inside it reached outside it.
pub fn frame<T>(work: impl FnOnce() -> T) -> (T, bool) {
    let depth = DEPTH.with(|cell| {
        let depth = cell.get() + 1;
        cell.set(depth);
        depth
    });
    let outer_low = LOW.with(|cell| cell.replace(u32::MAX));
    let frame = Frame { depth, outer_low };
    let found = work();
    let clean = LOW.with(Cell::get) >= depth;
    drop(frame);
    (found, clean)
}

/// `work`'s answer for (`kind`, path, node), kept for the rest of the
/// outermost walk when no cut inside it reached outside it.
pub fn kept<T: Clone + 'static>(
    kind: &'static str,
    path: &Path,
    node: u32,
    work: impl FnOnce() -> Option<T>,
) -> Option<T> {
    let key = (kind, path.to_path_buf(), node);
    let found = KEPT.with(|kept| {
        kept.borrow()
            .get(&key)
            .and_then(|found| found.downcast_ref::<Option<T>>())
            .cloned()
    });
    if let Some(found) = found {
        return found;
    }
    let (found, clean) = frame(work);
    if clean && depth() > 0 {
        KEPT.with(|kept| kept.borrow_mut().insert(key, Box::new(found.clone())));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_of_a_frame_inside_keeps_the_answer_and_one_outside_does_not() {
        let path = Path::new("a.py");
        let (_, outer_clean) = frame(|| {
            let outer = depth();
            // Cut of itself: kept.
            assert_eq!(
                kept("t", path, 1, || {
                    cut_at(depth());
                    Some(1)
                }),
                Some(1)
            );
            assert_eq!(kept("t", path, 1, || Some(2)), Some(1));
            // Cut of the frame around it: not kept.
            assert_eq!(
                kept("t", path, 2, || {
                    cut_at(outer);
                    Some(3)
                }),
                Some(3)
            );
            assert_eq!(kept("t", path, 2, || Some(4)), Some(4));
            // A depth limit: not kept.
            assert_eq!(
                kept("t", path, 3, || {
                    cut();
                    Some(5)
                }),
                Some(5)
            );
            assert_eq!(kept("t", path, 3, || Some(6)), Some(6));
        });
        assert!(!outer_clean);
        assert_eq!(depth(), 0);
        // The outermost frame ended: nothing is kept.
        let (found, clean) = frame(|| kept("t", path, 1, || Some(7)));
        assert_eq!(found, Some(7));
        assert!(clean);
    }
}
