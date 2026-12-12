# dayjs (JavaScript) @ 86949ca: 9/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | parseLocale src/index.js:14 | 28, 87, 402 and 70 test calls through `dayjs.locale = parseLocale` | right |
| q2 | callers | wrapper 50 | 150, 157, 234, 255, 408, all through `Utils.w = wrapper` | right |
| q3 | callers | parseDate 63 | 94 | right |
| q4 | sources | l at 36 | `let l` (15) only | WRONG, T7 (known): misses 20, 24 and 33, assigned inside `if`/`else` |
| q5 | callees | Dayjs#parse 93 | parseDate, init | right |
| q6 | def | isDayjs at 40 | 12 | right |
| q7 | callers | Dayjs#init 98 | 95, 213 (`date.init()` on `this.clone().set(...)`), 217 | right |
| q8 | sources | cfg at 45 | 44 | right |
| q9 | def | `this.parse(cfg)` at 88 | 93 | right |
| q10 | callers | isValid 115 | 265, 416 and 27 test calls | right |

Entry points: none found; dayjs is a JS library without an `exports` map. Not counted.
