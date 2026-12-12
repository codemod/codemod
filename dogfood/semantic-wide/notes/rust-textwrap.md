# textwrap 07fdbbb (rust) — 9/10 on 24b7326; offline and 171cd09 same

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | free fn `core::break_words` (core.rs:352) | wrap.rs:236 | right (kept apart from `Options::break_words`) |
| q2 | callers | builder `Options::break_words` (options.rs:217) | all 14 `.break_words(false)` calls in src and examples | right |
| q3 | callers | `wrap::wrap_single_line` | wrap.rs:190, fuzzing.rs:15 | right |
| q4 | callers | `core::display_width` | all 18 calls | right (enclosing name for word_splitters.rs:185/196 shows the closure's first line, cosmetic) |
| q5 | def | `split_words` at wrap.rs:236 | 234 local `let split_words = split_words(...)` | right (shadowing handled) |
| q6 | def | `break_words` at wrap.rs:236 | core.rs:352 | right |
| q7 | sources | `broken_words` at 250 | 235 | right |
| q8 | sources | `idx` at 284 | 252 only | **wrong, R8**: misses `idx += len` at 298 (earlier loop pass) |
| q9 | callees | `wrap` | `wrap_single_line`, `LineEnding::as_str` | right |
| q10 | uses | `last_word` (254) | 283, 286, 289, 290 | right |

ENTRY: 195 (36 exports, 139 tests, 7 example mains, 13 trait impls).
