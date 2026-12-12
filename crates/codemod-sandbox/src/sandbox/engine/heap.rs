//! A memory budget the JavaScript heaps of several [`Worker`]s share.
//!
//! A host that knows how much memory the process may still take before it
//! is killed (a cgroup's `memory.max`, `ulimit -v`) gives a step's workers
//! one [`HeapBudget`]. Their runtimes then allocate through
//! [`BudgetedAllocator`]: an allocation that would take the heaps past the
//! budget is refused, QuickJS throws its "out of memory" error, and the
//! budget remembers it was exceeded. The code may catch that error; the
//! host still sees [`HeapBudget::exceeded`] and fails the step instead of
//! keeping what it did with too little memory.
//!
//! [`Worker`]: super::worker::Worker

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use rquickjs::allocator::{Allocator, RustAllocator};

/// Bytes the heaps of a step's workers may hold together.
#[derive(Debug)]
pub struct HeapBudget {
    limit: usize,
    used: AtomicUsize,
    exceeded: AtomicBool,
}

impl HeapBudget {
    pub fn new(limit: usize) -> Arc<Self> {
        Arc::new(Self {
            limit,
            used: AtomicUsize::new(0),
            exceeded: AtomicBool::new(false),
        })
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Bytes the heaps hold now.
    pub fn used(&self) -> usize {
        self.used.load(Ordering::Relaxed)
    }

    /// An allocation was refused since the budget was made: some code ran
    /// out of memory, whether or not it caught the error.
    pub fn exceeded(&self) -> bool {
        self.exceeded.load(Ordering::SeqCst)
    }

    fn take(&self, bytes: usize) -> bool {
        let taken = self
            .used
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                used.checked_add(bytes).filter(|after| *after <= self.limit)
            })
            .is_ok();
        if !taken {
            self.exceeded.store(true, Ordering::SeqCst);
        }
        taken
    }

    /// Count bytes an allocation took beyond what it asked for, which can't
    /// be refused any more.
    fn add(&self, bytes: usize) {
        self.used.fetch_add(bytes, Ordering::Relaxed);
    }

    fn give(&self, bytes: usize) {
        let _ = self
            .used
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                Some(used.saturating_sub(bytes))
            });
    }
}

/// Rust's allocator, counted against a [`HeapBudget`].
pub(crate) struct BudgetedAllocator(pub Arc<HeapBudget>);

// SAFETY: every pointer comes from, and goes back to, `RustAllocator`; the
// budget only decides whether an allocation is attempted.
unsafe impl Allocator for BudgetedAllocator {
    fn alloc(&mut self, size: usize) -> *mut u8 {
        if !self.0.take(size) {
            return std::ptr::null_mut();
        }
        let ptr = RustAllocator.alloc(size);
        if ptr.is_null() {
            self.0.give(size);
        } else {
            // SAFETY: allocated by `RustAllocator` just now.
            let usable = unsafe { RustAllocator::usable_size(ptr) };
            self.0.add(usable.saturating_sub(size));
        }
        ptr
    }

    fn calloc(&mut self, count: usize, size: usize) -> *mut u8 {
        let Some(total) = count.checked_mul(size) else {
            return std::ptr::null_mut();
        };
        if !self.0.take(total) {
            return std::ptr::null_mut();
        }
        let ptr = RustAllocator.calloc(count, size);
        if ptr.is_null() {
            self.0.give(total);
        } else {
            // SAFETY: allocated by `RustAllocator` just now.
            let usable = unsafe { RustAllocator::usable_size(ptr) };
            self.0.add(usable.saturating_sub(total));
        }
        ptr
    }

    unsafe fn dealloc(&mut self, ptr: *mut u8) {
        let size = RustAllocator::usable_size(ptr);
        RustAllocator.dealloc(ptr);
        self.0.give(size);
    }

    unsafe fn realloc(&mut self, ptr: *mut u8, new_size: usize) -> *mut u8 {
        let old = RustAllocator::usable_size(ptr);
        let grow = new_size.saturating_sub(old);
        if grow > 0 && !self.0.take(grow) {
            return std::ptr::null_mut();
        }
        let new = RustAllocator.realloc(ptr, new_size);
        if new.is_null() {
            self.0.give(grow);
            return new;
        }
        let usable = RustAllocator::usable_size(new);
        // What the budget holds for this allocation is now `usable`.
        let held = old + grow;
        if usable > held {
            self.0.add(usable - held);
        } else {
            self.0.give(held - usable);
        }
        new
    }

    unsafe fn usable_size(ptr: *mut u8) -> usize {
        RustAllocator::usable_size(ptr)
    }
}
