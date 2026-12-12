# glom fd70d30 (Python, 9.7k lines) — 8/10 on 24b7326; 171cd09 same

Much of glom dispatches through `scope[glom](...)`, a dynamic call, so the queries use direct calls.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `format_invocation` (core 549) | all 12 code sites in core, matching, reduction, streaming | right (docstring examples not counted) |
| q2 | callers | `_t_eval` (1541) | 676, 1608 (recursive), 2349, 2369 | right |
| q3 | callers | `arg_val` (2586) | all 12, including the lambda at 1097 | right |
| q4 | callers | `_assign_op` (1662) | 1657, mutation.py:185 (inside a lambda) | right |
| q5 | callers | `_format_t` (1727) | 778, 781, 1505 | right |
| q6 | sources | `fetch_till` at 1568 | 1544 only | **wrong (P30)**: misses `fetch_till -= 2` at 1551 |
| q7 | sources | `pae` at 1650 | 1567, 1575, 1580, 1587, 1649 | right (assignments in `except` blocks found) |
| q8 | sources | `op` at 1657 (`op=op`, nth 1) | 1569, 1654, 1656 | **wrong (P36)**: 1569 (from the loop) is always overwritten by 1654 `op, arg = t_path[-2:]`, which runs just before in the same `if root is A:` body. Expected 1654, 1656 |
| q9 | def | `_s_first_magic` at 1556 | 1526 | right |
| q10 | uses | `todo` at 1604 | 1605, 1608 | right |

## P36 is wider than the wave 16 note says

Fixture `py-sources-if-read` (same on both binaries):

```python
def p(t):
    op = 0          # line 6
    if t:
        op = 2      # line 8
        use(op)     # sources: 6, 8   expected 8
    return op       # sources: 6, 8   right
```

A read inside an `if` body still sees the assignment from before the `if`, even right after the body overwrites it.
The same happens with a tuple assignment (`op, arg = 1, 2`) and after a nested `if`. So inside an `if` body nothing
is killed: wave 16's case (`x = 1; x = 2` in the body) is one form of this.
