# tinyvec 02b0c97 (rust) — 8/10 on 24b7326

`TinyVec` lives in `src/tinyvec.rs`, which `lib.rs` loads as `#[cfg(feature = "alloc")] mod tinyvec;`. `alloc` is not a default feature.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `ArrayVec::try_push` (arrayvec 815) | arrayvec 357, 797; tinyvec 1151 | right |
| q2 | callers | `ArrayVec::try_insert` (695) | arrayvec 674; tinyvec 1102 | right |
| q3 | callers | `drain_to_vec_and_reserve` (2051) | all 6 | right |
| q4 | uses | `x` at arrayvec 674 | 675 | right |
| q5 | def | `try_push` in `arr.try_push(val)` at tinyvec 1151 | empty | **wrong (R22)**: expected arrayvec 815, which callers and callees already link to this call |
| q6 | callers | nested `fn drain_to_heap_and_push` (1139) | 1152 | right |
| q7 | callees | `ArrayVec::push` | `try_push` | right |
| q8 | sources | `itemref` at 823 | 818 `let itemref = ...`, plus the `val` store at 823 | right |
| q9 | sources | `arr` at tinyvec 1102 | empty | **wrong (R22)**: expected 1097 `let arr = match self { ... }` |
| q10 | callees | `TinyVec::push` | `drain_to_heap_and_push`, `try_push` | right |

Offline and 171cd09: same answers.

## R22: `def` and `sources` are empty in a module behind a non-default cargo feature

Repro `fx/rs-cfg-feature-mod` (same on 24b7326 and 171cd09):

```rust
// Cargo.toml: [features] default = [], alloc = []
// lib.rs
#[cfg(feature = "alloc")] mod gated;
mod open;
// gated.rs and open.rs, identical
pub fn run(b: &mut Bag) -> u32 { let x = b; x.add(1) }
```

| query | gated.rs | open.rs |
|---|---|---|
| def of `add` | empty | `Bag::add` |
| sources of `x` | empty | `let x = b` |
| callers of `Bag::add` | both sites found | |
| callees of `gated::run` | `Bag::add` | |

So callers and callees index the gated module, but def and sources answer nothing there. Removing the `#[cfg]` line from a copy of tinyvec makes q5 and q9 right.

`fx/rs-match-ref-binding` is a control: `let arr = match self { A(v) => return ..., B(a) => a }; if let Some(x) = arr.f() {}`, a nested `fn` item, `assert!` before the `let` and a generic impl all answer right. None of those is the cause.
