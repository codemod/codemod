# dateutil 261e291 (Python, src layout, no venv) on 24b7326 — 7/10

| q | api | at | answer | verdict |
|---|---|---|---|---|
| q1 | callers | _ymd.resolve_ymd | 1 (_parse:850) | right |
| q2 | callers | parserinfo.weekday | 2 (`info.weekday` with `info = self.info`, `self.info = info or parserinfo()`) | right; the other 10 `.weekday(` are datetime |
| q3 | callers | module `parse` | 103, every .py call; 3 extra are `parse` passed to assertRaisesRegex | right |
| q4 | callers | relativedelta.normalized | 15 of 15 (rg 16 incl. a docstring) | right |
| q5 | def | `DEFAULTPARSER.parse` (module instance) | parser.parse :566 | right |
| q6 | callees | parser._parse | 26 of 27; misses `res = self._result()` (nested class) | wrong, **P24** |
| q7 | sources | rv in gettz `__call__` | 982, 989 | right |
| q8 | uses | ymd in _parse | 734 744 750 754 767 850 852 | right |
| q9 | callers | `_rrulestr.__call__` | 0; `rrulestr(...)` x 30 in tests (module instance) | wrong, **P25** |
| q10 | def | `tz.gettz(...)` with `from dateutil import tz as tz` | empty; so is `tz.tzutc`, `tz.resolve_imaginary` | wrong, **P26** |

- P24: a class defined in a class. `self.R()` and `P.R()` are not callees, `r.mark()` has no def and no callers.
  Fixture py-nested-class-self (all 0/empty). Same on 5023488 and 171cd09.
- P25: def of `parsestr("x")` (instance of a class with `__call__`) answers `__call__`, but callers of `__call__` is 0,
  also for `p = _Parser(); p("y")`. Fixture py-callable-instance q1, q5.
- P26: `dateutil/__init__.py` defines `def __getattr__` (lazy submodules). With it, `from top import sub` then
  `sub.helper()` has no def; without it def works. Fixtures py-subpkg-import vs py-subpkg-import-plain.
  On 5023488 the plain one is also empty, so 171cd09 fixed the plain case. callers misses `sub.helper()` in both (P21).
