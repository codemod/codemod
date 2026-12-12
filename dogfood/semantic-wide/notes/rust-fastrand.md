# fastrand (Rust) @ 3ec0158: 8/10 on 666ca9d44 (after `cargo fetch`), 36s

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | Rng::gen_mod_u64 src/lib.rs:201 | 0 | WRONG, R2 (known): every call is `self.$mod(...)` inside `macro_rules! rng_integer`, with `gen_mod_u64` passed in as a macro argument (506, 539, 630, 663) |
| q2 | callers | mul_high_u64 244 | 204, 210 | right |
| q3 | callers | split_mix64 307 | 325, 327, 329 | right |
| q4 | callers | choice_impl 735 | global_rng.rs:119 `crate::choice_impl(...)`, lib.rs:567 | right |
| q5 | def | random_seed at global_rng.rs:31 (3 `#[cfg]` versions) | 201, the one active on x86_64 Linux | right |
| q6 | callers | with_rng global_rng.rs:36 | 13 of 14 | WRONG, R2 (known): misses 151 inside `macro_rules! integer` |
| q7 | callers | try_with_rng 48 | 26 | right |
| q8 | def | RestoreOnDrop at 40 | 59 | right |
| q9 | sources | current at 40 | 38 | right |
| q10 | callers | Rng::gen_u32 156 | 185, 191 | right |

Entry points 86 (exports, trait impls, tests, benches). Right.
