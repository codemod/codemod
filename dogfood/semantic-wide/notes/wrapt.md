# wrapt (Python) @ 71835a8: 4/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | sources | original at patches.py:120 | 114 | WRONG, P2 (loop): misses 118 in `for attribute in path[1:]` |
| q2 | sources | parent at 120 | 80 | WRONG, P2 (loop): misses 117 |
| q3 | sources | target at 80 | param 51 | WRONG, P2 (try inside if): misses `target = importlib.import_module(target)` at 73 |
| q4 | sources | attribute at 120 | 83 | WRONG, P2 (loop): misses the `for attribute in` target at 116 |
| q5 | callers | lookup_attribute 98 (nested def) | 114, 118 | right |
| q6 | callers | apply_patch 171 | 11 | right (rg 11, src + tests + mypy test) |
| q7 | sources | created at 223 | 216 | WRONG, P2 (except): misses `created = False` at 218 |
| q8 | callees | wrap_object 180 | resolve_path, apply_patch | right (factory is a parameter) |
| q9 | def | CallableObjectProxy in decorators.py:23 | the `from ._wrappers import` line in __wrapt__.py:21 | WRONG, P41: should be wrappers.py:805 |
| q10 | callers | resolve_owner 123 | 10 | right (rg 10) |

P41 reduced: fixture py-ext-fallback. `pkg/__switch__.py` imports `Proxy` from `.impl`, then again from a
missing `._speedups` inside `if ...: try:`; with a sibling `pkg-stubs/__init__.pyi`, `def` of `Proxy` in
`pkg/use.py` stops at the `._speedups` import line. Without the stubs package, or without the second
import, it answers impl.py:1. wrapt ships `src/wrapt-stubs/__init__.pyi`.
Fixture py-for-target: q1 for-target, q2 loop-body assignment (both P2 loop).
