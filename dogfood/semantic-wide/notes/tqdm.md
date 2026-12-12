# tqdm 9cf5a12 (Python, no venv) on 24b7326 — 9/10

| q | api | at | answer | verdict |
|---|---|---|---|---|
| q1 | callers | tqdm.moveto | 4 of 4 | right |
| q2 | callers | tqdm.refresh | 14; misses only `inst.refresh` in loops over untyped instance sets | right |
| q3 | callers | staticmethod format_meter | 53, all real calls | right |
| q4 | callers | tqdm_notebook.update override | 0; nothing calls the notebook class statically (tests use set_description) | right |
| q5 | callers | trange | 32; the rest are in strings, docs, or other modules' own `trange` | right |
| q6 | callees | tqdm.update | refresh, and `self._ema_dt(dt)` resolved to the `lambda: None` assigned in close(); `self._ema_dn(dn)`, `self._ema_miniters(...)` (EMA instances, `__call__`) missing | wrong, **P25** |
| q7 | sources | cur_t | 1238, 1241 | right |
| q8 | uses | dn | all 6 | right |
| q9 | callers | status_printer | `self.status_printer(self.fp)` (+ known @staticmethod noise); the notebook call goes to its own override | right |
| q10 | def | `t2.set_postfix` with `with trange(...) as t2` | std.py:1409 | right |

Worth noting: `trange` return type flows through `with ... as`.
