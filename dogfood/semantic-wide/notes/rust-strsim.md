# strsim-rs dacc84c (rust) — 8/10 on 24b7326; offline and 171cd09 same

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `HybridGrowingHashmapChar::get` (572) | 644 `last_row_id.get(ch2)` | right |
| q2 | callers | `GrowingHashmapChar::get` (461) | 578 `self.map.get(value)` | right (kept apart from the hybrid `get` and HashMap `get` at 384) |
| q3 | callers | `HybridGrowingHashmapChar::get_mut` (582) | 659 | right |
| q4 | callers | `flat_index` | all 10 calls | right |
| q5 | callers | `generic_jaro` | 183, 193, 867 | right |
| q6 | sources | `temp` at 657 | 637 only | **wrong, R8**: misses `temp = min(...)` at 649 and 652 |
| q7 | sources | `t` at 651 | 631 only | **wrong, R8**: misses `t = last_i2l1` at 642 (earlier loop pass) |
| q8 | callees | `damerau_levenshtein` | `damerau_levenshtein_impl` | right |
| q9 | def | `bigrams` from 734 | 701 | right |
| q10 | uses | `matches` (112) | 124, 131, 152, 155, 156, 157 x2 | right |

ENTRY: 125 (14 exports, 96 tests, 10 benches, 5 trait impls).
