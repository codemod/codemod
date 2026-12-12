# Fifty-eighth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w58/` (repos), `logs-w58b/` (python-ftfy
q3 asked again at a read, plus a fixture) and `logs-w58c/` (the fixture with one more case). Specs in
`specs/{klona,mime-types,cRonstrue,wcwidth,python-ftfy,rust-ini}.json` and `specs/fx-py-lambda-capture.json`.

**Result: 43 right of 60.** No new finding. All 17 misses are `sources` answers that leave out a reassignment:
T7 eleven times (JS/TS), R8 twice, P30 twice, P35 once and the P2 loop case once (Python). 13 of the 30 `sources`
questions are right. The 30 `callers`, `callees` and `def` answers are all right, including a call through
`module.exports = function mimeScore` and `require('./mimeScore')`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| klona (lukeed) | js | e563341 | 4/10 | q4-q8, q10 T7 | 0.1s |
| mime-types (jshttp) | js | 3a1187e | 9/10 | q5 T7 | 0.1s |
| cRonstrue | ts | 09b351c | 6/10 | q4, q7-q9 T7 | 0.3s |
| wcwidth | py | e7bee81 | 7/10 | q3 P35; q5, q6 P30 | 0.7s |
| python-ftfy | py | 42add4d | 9/10 | q6 P2 loop | 0.1s |
| rust-ini | rust | a0aa25c | 8/10 | q5, q6 R8 | 19s |

## New findings

None. wcwidth q3 looked new, but a fixture shows it is P35 (below).

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 11 times:
  - klona src/full.js `klona`: `sources` of `tmp` at :41 gives only the bare `var` (:11) and misses the nine branch
    assignments (:14-:38); `k` at :48 misses `k=list[i]` inside the `if` condition (:47); `list` at :47 misses the
    `for` header assignment (:46). src/index.js: `tmp` at :29 misses :8 and :15, `tmp` at :63 misses :61, `k` at
    :35 misses `k = x.length` (:33) and `k--` (:34). All give the `var` at :4 or :11.
  - mime-types index.js `contentType`: `sources` of `mime` at :97 gives :85 and misses `mime += '; charset=' ...`
    (:94).
  - cRonstrue src/cronParser.ts `parse`: `parsed` at :58 gives the bare `let parsed` (:43) and misses :53 and :55.
    src/expressionDescriptor.ts `formatTime`: `hour` at :744 misses `hour -= 12` (:732) and `hour = 12` (:735);
    `period` at :750 misses :730. `transformVerbosity`: `description` at :768 gives the parameter and misses the
    five `description = description.replace(...)` lines (:757-:760, :764).
- **R8** (Rust `sources` drops reassignments), twice: rust-ini src/lib.rs `Parser::parse`: `curkey` at :1439 gives
  `let mut curkey` (:1397) and misses :1447, :1512 and :1535; `cursec` at :1418 gives :1398 and misses
  `cursec = Some(sec)` (:1417), one line above the read.
- **P30** (Python augmented assignment ignored), twice: wcwidth wcwidth/_wcswidth.py `_scan_zwj_cluster_end`:
  `idx` at :58 gives `idx = start + 1` (:38) and misses the four `idx += 1` (:41, :46, :52, :55); `wcswidth`:
  `total_width` at :199 gives :105 and misses `total_width -= 1` (:152) and `total_width += ...` (:178, :198).
- **P35** (once a nested function captures a variable, its reassignments are dropped): wcwidth `wcswidth`:
  `ambiguous_width = _clamp_ambiguous_width(ambiguous_width)` (:100), then
  `_wcwidth = wcwidth if ambiguous_width == 1 else lambda c: wcwidth(c, 'auto', ambiguous_width)` (:102).
  `sources` of `ambiguous_width` at :102 gives only the parameter. Fixture `fixtures/py-lambda-capture` (spec
  `fx-py-lambda-capture`, 7 queries): a `lambda` or a nested `def` that captures the variable makes `sources`
  give only its first value (the parameter, or the first `v = 1`) at every read, in the outer function and inside
  the lambda (q1, q3, q4, q6, q7). Without the capture (q2), or with a single assignment (q5), it is right. So P35
  also covers `lambda`, and a parameter counts as the first value. Repro:
  `./run.sh fx-py-lambda-capture fx/py-lambda-capture`.
- **P2 loop case**: python-ftfy ftfy/__init__.py `fix_text`: `pos` at :349 gives `pos = 0` (:347) and misses
  `pos = textbreak` (:360) at the end of the `while`.

## Notes on judging

- python-ftfy q3 first asked at :342, `config = _config_from_kwargs(config, kwargs)`. The probe takes the first
  `config` on the line, which is the assignment target, and the answer (the call) is right for that. I asked again
  at the read on :383: it gives :378 and :381 (the `if` branch), which is right.
- rust-ini q3 (`callers` of `parse_str_until`) gives 5 of the 7 grep hits. The other two (:1661, :1679) are in
  `parse_section`, inside a `cfg_if! { ... }` block; macro bodies are not required.
- klona q2 and q3 list the `x.forEach(function ...)` and `suites.X(klona)` test sites as callback edges; fine.
- cRonstrue q3 (`parse` callees) also lists the two `hasWildcardItem(...)` calls through a local arrow const; fine.

## Cases that worked (no fixture)

- mime-types q3 and q4: `callers` and `callees` cross the CommonJS boundary from `index.js` to
  `module.exports = function mimeScore` in mimeScore.js.
- mime-types q1 and q2: calls inside the `forEachMimeType` callback are credited to that inner function.
- cRonstrue q10: `RangeValidator.stepRange(part)` (a static call on an imported default-export class, inside an
  arrow callback) is found from rangeValidator.ts.
- python-ftfy q4: `config` at :358 gives :342 and :357. Here the loop assignment sits in an `if` inside the loop,
  and it is kept, unlike the P2 loop case.
- wcwidth q9: all five `_clamp_ambiguous_width` calls across four modules.
