# schedule 82a43db (Python, 945-line module + 1.6k-line tests) — 7/10 on 24b7326; 171cd09 same

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | Job._correct_utc_offset (773) | 736, 769 + 7 test calls on `job` | right |
| q2 | callers | Job._is_overdue (819) | 686, 695 | right |
| q3 | callers | module `every` (843) | 201 (bare `every(` and `schedule.every(` in tests) | right (AST count 201) |
| q4 | callers | Scheduler.every (162) | 847 only | **wrong, P11**: misses test 1597, 1598 on `scheduler = schedule.Scheduler()` |
| q5 | sources | `interval` at 729 | 712, 714 | right |
| q6 | sources | `next_run` at 748 (RHS, nth 1) | 736, 744, 746 | **wrong, P36**: 744 is always overwritten by 746 in the same `if` body |
| q7 | sources | `next_run` at 733 (`while next_run <= now`) | 719, 724, 727 | **wrong, P30**: misses `next_run += period` at 731 and 734 |
| q8 | callees | Job.run | _is_overdue x2, _schedule_next_run | right (`self.job_func()` is dynamic) |
| q9 | def | `next_run` at 748 (RHS) | 719 local | right (module function `next_run` at 885 not picked) |
| q10 | callers | Scheduler.get_next_run | 889, test 232 | right |

ENTRY: 0 (library).

Spec note: q6/q9 first ran without `nth` and picked `self.next_run`'s attribute token; rerun with nth 1.
