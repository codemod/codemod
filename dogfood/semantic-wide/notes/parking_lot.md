# parking_lot 85827ff (Rust, root crate + path deps core/ and lock_api/) on 24b7326 — 8/10 (8/10 before cargo fetch too, no answer changes)

Wall 28.7s fetched, 22.1s with empty CARGO_HOME.

| q | api | at | answer | verdict |
|---|---|---|---|---|
| q1 | callers | lock_api `Mutex::lock` | 95; every `.lock()` on `Mutex<T>` (crate alias `type Mutex<T> = lock_api::Mutex<RawMutex, T>`), FairMutex, `Arc<Mutex<..>>`; ReentrantMutex, WordLock, std Mutex and `self.raw.lock()` kept apart | right |
| q2 | callers | RawMutex::lock_slow | 3 of 3 | right |
| q3 | callers | parking_lot_core::park | 10, every call of this fn across the 3 crates; ThreadParker::park kept apart | right |
| q4 | def | `parking_lot_core::park(` | core/src/parking_lot.rs:584 | right |
| q5 | def | `c.notify_one()` with `c = Condvar::new()` (alias of a generic) | lock_api/src/condvar.rs:201 | right |
| q6 | callees | lock_slow | SpinWait::new/spin/reset, park, the 3 closures; `crate::GuardMarker::new()` listed as both `GuardSend::new` and `GuardNoSend::new` | wrong, **R17** (cfg type alias) |
| q7 | sources | state at the loop head | 188 only; misses 199 (match arm), 206 and 219 (if), 263 (loop back edge) | wrong, R8 |
| q8 | uses | spinwait | 205, 262 | right |
| q9 | callers | lock_api Condvar::notify_one | 14, all but one doc comment | right |
| q10 | def | `self.raw.lock()` with `R: RawMutex` | trait method lock_api/src/mutex.rs:59 | right |

- R17 also covers `#[cfg(a)] type GuardMarker = GuardSend; #[cfg(not(a))] type GuardMarker = GuardNoSend;`:
  def of `GuardMarker::new()` picks the active one, callees and callers list both. Fixture rs-cfg-type-alias.
