# httparse (Rust) @ 226f30c: 8/10, same offline and on 171cd09

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | parse_token lib.rs:888 | 822 | right |
| q2 | callers | skip_spaces lib.rs:586 | 493, 497, 672, 688 (inside `complete!(...)`) | right |
| q3 | callers | Bytes::slice iter.rs:101 | 12: 10 direct + `newline!` at 500 and `space!` at 670 | right (macro expansions found) |
| q4 | callees | skip_empty_lines | peek, bump x2, next (inside `expect!`), slice | right |
| q5 | sources | size at lib.rs:1319 | 1259 only | WRONG, R8: misses `size *= RADIX; size += ...` at 1278/1279/1289/1290 |
| q6 | sources | seen_obs_text at lib.rs:854 | 841 only | WRONG, R8: misses `seen_obs_text = true` at 882 (loop back edge) |
| q7 | callers | swar offsetnz swar.rs:162 | 132, 156, 232 | right (neon's own offsetnz not mixed in) |
| q8 | callers | parse_chunk_size | 14 (1984-1997) | right |
| q9 | def | Request::new at 1782 | 472 | right. First tried 1336, which is inside `macro_rules! req` (convention, empty) |
| q10 | refs | in_chunk_size 1260 | 6 | right |

Repro: fixture rs-sources-if-assign (R8). Scored after `cargo fetch`; before fetch and offline the answers are the same. Wall 30s (13.8s entry).
