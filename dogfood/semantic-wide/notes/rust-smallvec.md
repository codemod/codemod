# smallvec (smallvec/smallvec 163eb43, 2.0.0-rc.2), fixes-4 tip 24b7326

| q | api | query | result |
|---|---|---|---|
| q1 | callers | try_grow (lib.rs:621) | ✓ 6 of 6 (3 in lib.rs, 3 in tests/allocator.rs, one inside `assert_allocation_error(…)`) |
| q2 | callers | grow (lib.rs:615) | ✓ 8 of 8, including tests/main.rs:1235 inside `assert_panics_here!`; `Global.grow(…)` (the Allocator trait) correctly left out |
| q3 | callers | try_grow_raw (rawsmallvec.rs:143) | ✓ 4 of 4 |
| q4 | callers | from_elem (lib.rs:1385) | ✓ 3 bench calls plus the 4 `check!([x; n])` sites in tests/macro.rs, through two macro layers (`check!` → `smallvec!` → `$crate::from_elem`) |
| q5 | callees | retain_mut (lib.rs:1000) | ✓ len, as_mut_ptr ×2, set_len; slice and std calls left out |
| q6 | callers | extend_fallback (lib.rs:1486) | ✓ 3 of 3 |
| q7 | callers | insert_mut (lib.rs:891) | ✓ 3 of 3 |
| q8 | refs | RawSmallVec (rawsmallvec.rs:34) | ✓ 27 (rg 29 counts the declaration and two strings) |
| q9 | def | `v.grow(5)` (tests/main.rs:463) | ✓ lib.rs:615 |
| q10 | callers | with_capacity_in (lib.rs:1247) | ✓ 9 of 9 (rg's other hits are `try_with_capacity_in` and `Vec::with_capacity_in`) |

ENTRY 382 (export 72, trait-impl 88, test 228). Wall time 137 s.
