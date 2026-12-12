# sortedcontainers 3ac3586 (Python, 3 modules, 5k lines + tests) — 10/10 on 24b7326; 171cd09 same

`SortedKeyList` subclasses `SortedList` and overrides `add`, `_delete`, `_expand` and `_check`.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `SortedList._pos` (533) | 739, 742, 779, 793, 830, 921, 927, 1285 | right (739 and 921/927 go through `_pos = self._pos` aliases) |
| q2 | callers | `SortedList._expand` (228) | 221, 446, tests/benchmark_splits_fill.py:78 `super()._expand(pos)` | right (the benchmark class subclasses `sc.SortedList`) |
| q3 | callers | `SortedKeyList._expand` (1721) | 1713, 1999 | right (kept apart from the base class's calls) |
| q4 | callers | `SortedList._delete` (400) | all 9 including the `_delete` alias at 740 | right |
| q5 | def | `_delete` at 740 | local 736 `_pos, _delete = self._pos, self._delete` | right |
| q6 | sources | `_pos` at 739 | 736 | right (tuple assignment) |
| q7 | sources | `max_pos` at 929 | 924, 927 | right |
| q8 | callees | `SortedList.islice` | `_pos` ×2 (alias), `_islice` | right |
| q9 | uses | `_pos` at 919 | 921, 927 | right |
| q10 | def | `slt._check()` in tests after `slt = SortedKeyList(key=modulo)` | `SortedKeyList._check` (2446) | right |
