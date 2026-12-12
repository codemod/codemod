# boltons d31d821 (Python, 17.7k lines) — 8/10 on 24b7326 (same on 171cd09)

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | LRI._get_link_and_move_to_front_of_ll | LRI.__setitem__:223, LRU.__getitem__:367 (subclass) | ✓ |
| q2 | callers | LRI._remove_from_ll | __delitem__ 259, pop 271, popitem 277 | ✓ |
| q3 | callers | iterutils.remap | 36 = rg (35 tests + research:1496) | ✓ |
| q4 | callees | get_path | PathAccessError ctor ×2, is_iterable | ✓ (builtins omitted) |
| q5 | sources | `cur` at `return cur` (1437) | 1415 `cur = root` | ✗ P2 (loop/try): misses `cur = cur[seg]` at 1419 (in `try` in the loop) and 1427 (in `try` in `except`) |
| q6 | sources | `seg` at 1432 | 1417 (`for seg in path`) | ✗ P2 (try): misses `seg = int(seg)` at 1426 |
| q7 | callers | chunked_iter | chunked:304, chunked_filter:386 | ✓ |
| q8 | def | is_iterable in get_path | 61 | ✓ |
| q9 | uses | param `path` | 1413, 1414, 1417, 1421, 1432 | ✓ (the `path = path.split('.')` is conditional, so the param still reaches the loop) |
| q10 | callers | research | 7 test calls | ✓ |

ENTRY: 9 `__main__` entries (4 modules, 3 misc scripts, 2 test modules). ✓

P2 is still open for assignments inside a loop body or a try/except, as the older fixtures
py-sources-loop-kill (q1, q3) and py-sources-except (all 3) still show on 24b7326.
