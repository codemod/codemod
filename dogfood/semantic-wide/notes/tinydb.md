# tinydb a8307cb (Python, 2.4k lines) — 9/10 on 24b7326 (same on 171cd09, except q10 is empty there: the P16 fix)

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `perform_update` defined in the `if` arm (table.py:485) | 514, 543, 562 | ✓ (both arms' defs reach all three calls) |
| q2 | callers | `perform_update` in the `else` arm (490) | same 3 | ✓ |
| q3 | callers | Table._update_table (844) | 10, every `self._update_table(...)` | ✓ |
| q4 | callers | Table._coerce_doc_id (434) | get:367, _coerce_doc_ids:458, 7 test calls | ✓ |
| q5 | callers | TinyDB.table (database.py:111) | 4 in database.py + 11 test calls | ✓ (the other 20 test calls are on the untyped pytest fixture `db`, known gap) |
| q6 | callees | TinyDB.__init__ | [] | ✓ (`storage(*args)` is a class picked from kwargs at run time) |
| q7 | sources | `updated_ids` at 548 (`elif` arm) | 504 `updated_ids: list[int] = []` from the `if` arm | ✗ P34 + P35: expected 525 `updated_ids = []` |
| q8 | uses | requested_ids (503) | 511 (inside the nested `updater`) | ✓ |
| q9 | callers | storages.touch | JSONStorage.__init__:117, test 234 | ✓ |
| q10 | def | `self._coerce_doc_ids` | 454 | ✓ |

ENTRY: 0 (library). Fine.

q7 has two causes, split in fixture py-sources-annassign:
- P34: an annotated assignment `x: T = v` in one branch reaches reads in sibling branches.
- P35: once a nested `def` captures the variable, later plain assignments to it are dropped.
