# slab 0b67407 (rust, 2.6k lines) — 9/10 on 24b7326; offline and 171cd09 same

`serde.rs` is loaded with `#[cfg(feature = "serde")] mod serde;`; only `std` is a default feature.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `Slab::insert_at` (1096) | 1037, 1450 (`self.slab.insert_at` from `VacantEntry::insert`) | right |
| q2 | callers | `recreate_vacant_list` (481) | builder 51, 468, 560 (in `Drop for` a struct declared inside `compact`) | right |
| q3 | callers | `try_remove` (1128) | 1172, tests 706, 707 | right |
| q4 | callers | `key_of` (1000) | tests 135, 147, 156 | right |
| q5 | def | `get` in `guard.slab.entries.get(..)` at 576 | empty | right (a `Vec` method; it does not pick `Slab::get`) |
| q6 | sources | `slab` at builder 51 | 46 `let mut slab = self.slab` | right |
| q7 | callees | `CleanupGuard::drop` (555) | `recreate_vacant_list` | right |
| q8 | def | `recreate_vacant_list` at builder 51 | 481 | right |
| q9 | callers | `Builder::pair` (builder 18) | lib 1363, serde 45 | right (callers covers the gated module) |
| q10 | def | `builder.build()` at serde 48 | empty | **wrong (R22)**: expected builder 45. Same feature-gated module bug as tinyvec |
