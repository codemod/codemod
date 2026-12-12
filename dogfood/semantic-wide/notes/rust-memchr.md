# memchr (Rust) @ 9a17961: 8/10 on 666ca9d44, deps fetched

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | memchr_raw memchr.rs:504 | closures at 32 (memchr) and 322 (Memchr::next) | right |
| q2 | callers | count_raw memchr.rs:730 | closure at 331 (Memchr::count) | right |
| q3 | def | memchr_raw at 515 (`crate::arch::x86_64::memchr::memchr_raw`) | x86_64/memchr.rs:174 | right |
| q4 | callers | Memchr::new 300 | memchr_iter 217, memrchr_iter 224 | right |
| q5 | def | search_slice_with_raw at 31 | generic/memchr.rs:1125 | right |
| q6 | sources | ptr at generic/memchr.rs:1162 | 1160 | WRONG, R8: misses `ptr = ptr.offset(1)` at 1165 in the loop |
| q7 | callers | Hash::roll rabinkarp.rs:330 | 172, 271 | right |
| q8 | callers | is_equal_raw rabinkarp.rs:362 | 166, 264 | right |
| q9 | sources | cur at rabinkarp.rs:166 | 162 | WRONG, R8: misses `cur = cur.add(1)` at 173 in the loop |
| q10 | callers | Hash::forward rabinkarp.rs:300 | 164 | right |

PF6: 313s on 666ca9d44 (q1 `callers` 197s, first `sources` 47s, entry points 108s). Measured with
mem/run-target.sh: 24b7326 was killed for lack of memory (exit -9) at 13,601 MB after 84s, still in the point
queries; 666ca9d44 finishes in 325s with a 6,348 MB peak and the same answers. memchr has 183 `#[cfg]` lines
(x86_64, aarch64, wasm32 code paths), so the conditional views are the likely cause; not measured per view.
Entry points 285.
