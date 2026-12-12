# Fifty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w54/`. Specs in
`specs/{connect,confbox,magic-regexp,flask-wtf,tablib,xshell}.json`.

**Result: 52 right of 60.** No new finding. All 8 misses are `sources` answers that leave out a reassignment:
T7 seven times (JS and TS) and R8 once (Rust). The 8 Python `sources` questions are all right, and each one fits
what P59 (wave 53) predicts: the reassignments sit inside an `if`, or the variable had no earlier value. The
`callers`, `callees` and `def` answers are all right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| connect (senchalabs) | js (CJS) | 98ab0c4 | 6/10 | q4-q7 T7 | 0.1s |
| confbox | ts | 199e223 | 10/10 | | 0.1s |
| magic-regexp | ts | 3de9978 | 7/10 | q5, q6, q9 T7 | 0.3s |
| flask-wtf | py | a69cdab | 10/10 | | 0.1s |
| tablib | py | b5181e1 | 10/10 | | 0.2s |
| xshell | rust | 52f71ba | 9/10 | q8 R8 | 45s |

## New findings

None.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 7 times:
  - connect `proto.use` (index.js): `sources` of `handle` at :106 gives `var handle = fn` (:77) and misses :82, :90
    and :97; `sources` of `path` at :106 gives :78 and misses :83 and :102.
  - connect `call`: `sources` of `error` at :248 gives `var error = err` (:227) and misses `error = e` (:244) in the
    `catch`.
  - connect `proto.handle`: `sources` of `removed` at :173 (inside the nested `next` function) gives
    `var removed = ''` (:122) from the outer function and misses `removed = route` (:172) on the line before. The
    answer names a value that can't reach :173.
  - magic-regexp converter.ts: `sources` of `result` at :528 gives :517 and misses `result = chain(...)` (:525)
    in the loop; `result` at :404 gives :395 and misses :401 and :403; `current` at :236 gives :226 and misses
    `current = current.left` (:233) in the `while`.
- **R8** (Rust `sources` drops every reassignment): xshell `sources` of `sleep_ms` at exec.rs:62 gives
  `let mut sleep_ms = 1` (:50) and misses `sleep_ms = std::cmp::min(...)` (:63) at the end of the loop.

## Notes on judging

- P59 check: flask-wtf `sources` of `token` at csrf.py:63 finds both `token = s.dumps(...)` (:58, in `try`) and
  :61 (in `except`); that `try` sits inside `if field_name not in g:`. tablib `sources` of `fmt_title` at core.py:951
  finds :940 and :944; :944 is inside an `if` inside `try` inside `for`. flask-wtf `sources` of `token` at :116
  (top-level `try`, no earlier `token`) is right too. None of these is the P59 shape.
- tablib q2 (`callers` of `insert_col`) leaves out two test calls on `data`, a `global` set in `setUp` by
  `data = tablib.Dataset()`. That is P21 (`import pkg; x = pkg.Cls()` leaves `x` untyped) plus a global; not
  required. tablib q3 does find the 11 `tablib.detect_format(...)` test calls, which go through the module
  attribute but need no receiver type.
- flask-wtf q2 finds all 21 calls of `generate_csrf`, including `pytest.raises(RuntimeError, generate_csrf)` as an
  argument edge. The other grep hits are docstrings and `app.jinja_env.globals[...] = generate_csrf` (no call).
- confbox q10 (`def`) points at the right function with `kind=external`; cosmetic.
- connect q3 (`callers` of the inner `next`) lists `next()` (:186) in `proto.handle`, the two recursive calls and the
  `call(..., next)` argument edge.

## Cases that worked (no fixture)

- confbox q9: `confbox.parseJSON(...)` through `import * as confbox from "../src"` and an `export *` re-export,
  5 of 5.
- tablib q9: `callers` of `Row.insert` gives only the two `self.insert` calls in `Row`, not the four
  `self.insert` calls in `Dataset`, which has its own `insert`.
- xshell q1: `callers` of `Shell::path` gives all 13 `sh.path(...)` and `self.path(...)` calls, and none of the
  `entry.path()` (std) or `TempDir::path` calls.
- magic-regexp q1: all 17 calls of `chain`, across 7 functions.
