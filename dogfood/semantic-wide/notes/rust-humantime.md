# humantime 997ff56 (rust, 1.9k lines) — 9/10 on 24b7326; offline and 171cd09 same

humantime defines its own `trait OverflowOp { fn mul; fn add; fn div }` for `u64`, so `n.mul(60)?` and
`sec.add(x)?` must resolve to it and not to `std::ops`.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `OverflowOp::add` for `u64` (duration 95) | 295, 297, 300 | right (295 is on a cast, `(x as u64).add(nsec)`) |
| q2 | def | `add` in `sec.add(...)` at 297 | 95 | right |
| q3 | callers | `parse_rfc3339_weak` (date 108) | date 92, wrapper 127, 8 test calls | right |
| q4 | callers | `two_digits` (date 66) | all 7, including two on line 121 | right |
| q5 | callees | `add_current` | `add` ×3 | right (std `subsec_nanos`, `as_secs`, `Duration::new` not listed, by convention) |
| q6 | sources | `nsec` at 301 | 295 `let mut nsec = ...` | **wrong (R8)**: misses `nsec %= 1_000_000_000` at 298 |
| q7 | sources | `start` at 165 | 147 | right |
| q8 | callers | `Parser::parse` (118) | 368 `Parser { .. }.parse()` | right (kept apart from `str::parse`) |
| q9 | def | `parse_unit` at 165 | 234 | right |
| q10 | callers | `OverflowOp::div` (98) | all 9 `n.mul(x)?.div(d)?` chains at 277-285 | right |
