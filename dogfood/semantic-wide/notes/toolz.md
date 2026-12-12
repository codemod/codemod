# toolz (Python) @ 451af60: 6/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | sources | key at functoolz.py:456 | param 394 only | WRONG, P38: misses the three nested `def key(...)` at 443, 446, 452 (in if/elif/else) |
| q2 | sources | sigspec at 322 | 317, 320 | right |
| q3 | callers | curry._should_curry 311 | __call__ 307 | right |
| q4 | callees | _should_curry | 5 real callees + 5 `callback` edges | WRONG, P40 (low): `func`/`keywords` are `@instanceproperty` properties; passing their value is listed as a callback of the getter |
| q5 | sources | args at 322 | 313 | right (param killed) |
| q6 | sources | kwargs at 322 | param 311, 315 | right |
| q7 | def | has_varargs at 318 | 968 | right |
| q8 | def | _check_sigspec at 969 | 917 only | WRONG, P39: misses the `if PYPY: def _check_sigspec` at 942; callers of either def find the calls |
| q9 | callers | _merge_sorted_binary_key 175 | 132, 181, 186 | right |
| q10 | sources | key2 at itertoolz.py:197 | 193 only | WRONG, P2 (loop): misses `key2 = key(val2)` at 200 inside the inner loop |

Fixtures: py-def-rebind (P38), py-cond-redef (P39), py-custom-prop (P40; py-prop-callback is the `@property` control, right).
Entry points: 0 (Python library, known).
