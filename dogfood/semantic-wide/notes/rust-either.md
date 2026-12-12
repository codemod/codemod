# either 1e4326d (Rust, 2.5k lines) — 9/10 on 24b7326 (same on 171cd09 and offline)

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | is_left (240) | is_right:357 `self.is_left()` | ✓ (others are doctests) |
| q2 | callers | IterEither::new (iterator.rs:24) | factor_into_iter 871, factor_iter 895, factor_iter_mut 921 (inside map_both! args) | ✓ |
| q3 | callers | `Read::read for Either` (1481) | tests seek 1816/1820/1825, read_write 1843, plus `inner.read(buf)` in itself (generic L: Read dispatch) | ✓ (receiver typed through `if {Left(..)} else {Right(..)}`; the self edge is a trait-dispatch over-approximation) |
| q4 | callers | right (389) | basic 1731, 1732 (`e.as_ref().right()`), 1733 | ✓ |
| q5 | callees | basic (1724) | left, right, as_ref, right, as_mut, right | ✓ (Left/Right variant constructors not functions) |
| q6 | def | `Left` in basic | lib.rs:51 enum variant (via `pub use crate::Either::{Left, Right}`) | ✓ |
| q7 | sources | `e` at 1730 | 1725 `let mut e = Left(2)` | ✗ R8: the read sees `e = r` at 1728; the reassignment is dropped |
| q8 | uses | `r` (1726) | 1728 | ✓ |
| q9 | callers | nested fn is_str (1756) | deref:1758 | ✓ |
| q10 | def | `a()` inside assert_eq! (1744) | nested fn a at 1740 | ✓ |

ENTRY: 136 (57 exports, 71 trait impls, 8 tests). Fine.

Repro q7 (R8, already covered by fx/rs-sources-kinds):
```rust
let mut e = Left(2);
let r = Right(2);
e = r;
e.left(); // sources(e) -> line 1, expected line 3
```
