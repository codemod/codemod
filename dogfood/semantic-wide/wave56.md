# Fifty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w56/` (repos) and `logs-w56b/`
(one fixture). Specs in `specs/{vary,range-parser,rc9,python-multipart,cachecontrol,rust-termcolor}.json` and
`specs/fx-py-nested-while.json`.

**Result: 46 right of 60.** No new finding. All 14 misses are `sources` answers that leave out a reassignment:
T7 ten times (TS), P59 twice, P30 once and the P2 loop case once (Python). 5 of the 19 `sources` questions are
right. The 41 `callers`, `callees` and `def` answers are all right. vary and range-parser have moved from JS to
TypeScript upstream, so this wave has no plain JS repo.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| vary (jshttp) | ts | d31197c | 7/10 | q5-q7 T7 | 0.1s |
| range-parser (jshttp) | ts | a493aad | 6/10 | q5-q8 T7 | 0.1s |
| rc9 | ts | b95fe6a | 7/10 | q6-q8 T7 | 0.1s |
| python-multipart | py | 55054bf | 8/10 | q5 P59, q7 P2 loop | 0.2s |
| cachecontrol | py | f713a57 | 8/10 | q5 P59, q8 P30 | 0.2s |
| termcolor (BurntSushi) | rust | d672e7b | 10/10 | | 19s |

## New findings

None.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 10 times:
  - vary src/index.ts `append`: `sources` of `wildcard` at :41 gives :27 and misses `wildcard = true` (:34);
    `result` at :41 gives :28 and misses :37 (both in the loop).
  - vary `parse`: `sources` of `start` at :91 gives `let start = 0` (:73) and misses `start++` (:80) and
    `start = end + 1` (:92).
  - range-parser src/index.ts `parse`: `sources` of `start` at :150 gives `let start = NaN` (:114), which both
    branches overwrite, and misses :129 and :132; `hasRange` at :167 gives :73 and misses :101; `parsePos`:
    `value` at :183 gives :176 and misses :180; `combineRanges`: `j` at :215 gives :202 and misses `++j` (:208).
  - rc9 src/index.ts: `sources` of `options` at :102 gives the parameter and misses
    `options = withDefaults(options)` (:101); same at :205 (misses :203); `config` at :222 gives the parameter and
    misses `config = unflatten(...)` (:220).
- **P59** (Python: assignment in a top-level `try` dropped when the variable had an earlier value), twice:
  - python-multipart multipart.py `QuerystringParser.write`: `sources` of `l` at :870 gives `l = 0` (:864) and
    misses `l = self._internal_write(...)` (:866) in the `try`. With `try`/`finally`, :864 can't reach :870 (an
    exception propagates past it), so the answer is only the dead value.
  - cachecontrol controller.py `cached_request`: `sources` of `keep_response` at :211 gives `keep_response = False`
    (:200) and misses :204 in the `try`. Same `try`/`finally` shape.
- **P30** (Python augmented assignment ignored): cachecontrol `_is_fresh`: `sources` of `current_age` at :282 gives
  :233 and misses `current_age += min_fresh` (:278).
- **P2 loop case** (Python: assignment inside a loop dropped when the variable had an earlier value):
  python-multipart `_parseparam`: `sources` of `end` at :211 gives :202 and :210 and misses
  `end, ind = ind, s.find(...)` (:208) in the inner `while`. That loop sits inside another loop and the target is a
  tuple, so I checked with a fixture (`fixtures/py-nested-while`, 6 queries): the loop assignment is dropped in all
  six shapes (top-level or nested `while`, plain or tuple target, with or without `break`, and a `for` inside a
  `while`). Same cause as the P2 loop case.

## Notes on judging

- P59 contrast: cachecontrol `sources` of `date_tuple` at :214, assigned only inside the same `try` (no earlier
  value), is right (:203).
- python-multipart q3 and q4: the two `_internal_write` methods (`QuerystringParser` :872 and `MultipartParser`
  :1142) each get only their own `self._internal_write(...)` call (:866 and :1136).
- cachecontrol q3 (`callers` of `_cache_set`) leaves out a test call on `cc`, a pytest fixture parameter; untyped
  receiver, not required. q4 (`parse_uri`) gives :69; the other grep hit (:41) is in its docstring.
- termcolor q3 (`callers` of `Ansi::write_str`) lists the 8 direct calls, the test call, and the 16
  `write_intense!`/`write_normal!` macro invocations in `write_color` whose bodies call `self.write_str`. Listing the
  invocation sites is fine.
- termcolor q1 (`should_attempt_color`) includes both `cfg(windows)` and `cfg(not(windows))` versions of `create`;
  tolerated.
- vary q2-q4 also find the bench file's calls through local aliases (`const _parse = parse`, then `_parse(header)`).

## Cases that worked (no fixture)

- range-parser q10: all 69 calls of `parse` across the spec and bench files.
- python-multipart q2: all 26 calls of `parse_options_header`, including the fuzz harness and a call inside a
  nested callback in `FormParser.__init__` (:1858).
- cachecontrol q9: `self.cache.delete(...)` resolves to both `BaseCache.delete` and `DictCache.delete` through the
  typed attribute.
- termcolor q8: `set_color` callees are `self.reset()`, the five `write_str` calls and two `write_color` calls,
  all on `Ansi<W>` rather than the other `WriteColor` impls in the file.
