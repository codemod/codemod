# Fifty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w53/` (flask-sqlalchemy rerun with a
new q7 in `logs-w53b/`; fixture runs in `logs-w53c/` and `logs-w53d/`; real-code checks for P59 in `logs-w53e/`). Specs in `specs/{serve-index,changelogen,unbuild,flask-sqlalchemy,stamina,rustc-demangle}.json`.

**Result: 49 right of 60**, with one new Python finding (P59: at the top level of a function, an assignment inside
a `try` or `with` block does not replace an earlier assignment, so `sources` after the block names only the earlier
one, which the block usually overwrites). None of the 60 questions hit P59; I found it while working out why flask-sqlalchemy's `except`
assignments were found when `fixtures/py-sources-except` still fails. This wave asks 16 `sources` questions (2 or more per repo, most on
variables that are reassigned), and all 11 misses are `sources` answers that leave out a reassignment: T7 six times
(JS and TS), R8 four times (Rust) and P2 once (Python loop). The 44 `callers`, `callees` and `def` answers are all
right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| serve-index | js (CJS) | fc0c0ab | 8/10 | q6 T7, q7 T7 | 0.2s |
| changelogen | ts | 3717bb3 | 8/10 | q6 T7, q7 T7 | 0.1s |
| unbuild | ts | cf1c303 | 8/10 | q7 T7, q8 T7 | 0.1s |
| flask-sqlalchemy | py | 80ac6ef | 10/10 | | 0.2s |
| stamina | py | cec3d12 | 9/10 | q6 P2 | 0.2s |
| rustc-demangle | rust | 811b2bc | 6/10 | q4-q7 R8 | 12s |

## New findings

| ID | Repro |
|---|---|
| P59 | `fixtures/py-except-shapes`, `init_with`: `x = None` (app.py:64), `with lock:` / `x = table[key]` (:66), `return x` (:67). `sources` of `x` at :67 gives only :64, which can never reach :67. Expected :66. |

- **P59 high.** At the top level of a function body, an assignment inside a `try` body or a `with` body is dropped
  from `sources` when the variable was already assigned (or is a parameter) before the block. The answer is then
  only the earlier assignment, which the block always replaces. The fixture (spec `fx-py-except-shapes`, 11
  queries, `logs-w53d/`) narrows it:

  | Function | Shape | `sources` at the read | Expected |
  |---|---|---|---|
  | `plain` | `try: x = ...` / `except: x = 0` | :3 | :3, :5 (P2, as in `py-sources-except`) |
  | `nested_in_if` | `x = None`, then the same `try` inside `if cond:` | :10, :13, :15 | right |
  | `from_param` | param `x`, the `try` inside `if x is None:` | :19, :22, :24 | right |
  | `param_no_if` | param `x`, the `try` at top level | :28 (param) | :30, :32 |
  | `init_first` | `x = None`, the `try` at top level | :37 | :39, :41 |
  | `init_pass` | `x = None`, `try: x = ...` / `except: pass` | :46 | :46, :48 |
  | `init_finally` | `x = None`, `try: x = ...` / `finally:` | :55 | :57 |
  | `init_with` | `x = None`, `with lock: x = ...` | :64 | :66 |
  | `with_in_if` | `x = None`, the `with` inside `if cond:` | :71, :74 | right |
  | `with_no_init` | `with lock: x = ...`, no earlier `x` | :80 | right |
  | `with_then_plain` | as `init_with`, then `y = x` | :85 | :87 |

  So the same block inside an `if` is right, and with no earlier assignment it is right; only a top-level block
  after an earlier assignment loses its assignments. Real code (`logs-w53e/`, specs `*-p59.json`):
  - quart `sources` of `response` at app.py:1638 (`return response` in `finalize_request`) gives only
    `response = await self.make_response(result)` (:1626) and misses
    `response = await self.process_response(ctx, response)` (:1628) in the `try`, the value actually returned.
  - databases `sources` of `instance` at importer.py:35 gives only `instance = module` (:25) and misses
    `instance = getattr(instance, attr_str)` (:28) in the `for` inside the `try`.
  - sqlite-utils `sources` of `result` at db.py:4766 gives :4714, :4723 and :4746 and misses
    `result = self.db.execute(query, params)` (:4718), inside `try` inside `for` inside `with self.db.atomic():`.

  It looks like the same cause as the P2 loop case (`fixtures/py-sources-loop-kill` q1-q3: the first assignment in
  a `for` body is dropped the same way when the variable was assigned before the loop), now shown for `try` and
  `with`, which are not loops. P58 (an assignment after a bare annotation is dropped) may be related too. I gave
  it its own ID because `with` blocks are everywhere in Python and the answer here is not just short but names a
  value that can never reach the read.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 6 times:
  - serve-index `sources` of `iconName` at index.js:486 gives `var iconName = icon.fileName` (:469), which the loop
    above ends with; the right answer is `iconName = list[i]` (:485) on the line before. `sources` of `style` at
    :489 gives `var style = ''` (:460) and misses `style += ...` (:486).
  - changelogen `sources` of `hasMajor` at semver.ts:33 gives the destructuring `let` (:20) and misses
    `hasMajor = true` (:24). `sources` of `type` at :64 gives :47 and misses `type = "minor"` (:55) and
    `type = "patch"` (:57).
  - unbuild `sources` of `relativeInput` at build.ts:221 gives :215 and misses :219 (inside `if`). `sources` of
    `entry` at :328 gives :320 and misses `entry = {...}` (:322).
- **R8** (Rust `sources` drops every reassignment), 4 times in rustc-demangle:
  - `suffix` at lib.rs:146 gives `let mut suffix = ""` (:93) and misses :96, :101, :129 and :137.
  - `style` at :144 gives :94 and misses `style = None` (:138).
  - `len` at legacy.rs:92 gives `let mut len = 0usize` (:81) and misses `len = len.checked_mul(...)...` (:83).
  - `c` at legacy.rs:76 (`while c != 'E'`) gives :75 and misses :87 and :93 inside the loop.
- **P2** (loop variant, as in `fixtures/py-sources-loop-kill`): stamina `sources` of `item` at _core.py:1047
  (`to_send = yield item`, top of a `while True` loop) gives only :1041 (before the loop) and misses the three
  assignments in the loop body (:1053 in `except`, :1059 and :1061 in `else`).

## Notes on judging

- flask-sqlalchemy q7 was first asked at pagination.py:87 for `total`, but the first `total` on that line is the
  attribute in `self.total: int | None = total`, so the question was about the wrong name. I replaced it with
  `sources` of `page` at :138 (`logs-w53b/`): the param (:93) and four reassignments (:101 in `try`, :106 in
  `except`, :118, :130), all found.
- flask-sqlalchemy `sources` of `per_page` at :138 finds all six, including `per_page = 20` (:115) inside
  `except (TypeError, ValueError):`. That `try` sits inside `if per_page is None:`, and inside an `if` the `except`
  case works. `fixtures/py-sources-except` (top-level `try`) still misses its `except` assignments on 06c07e503
  (`logs-w53c/`), and `fixtures/py-sources-loop-kill` q1-q3 are still wrong (q4, straight-line, is right).
- flask-sqlalchemy q1 (`callers` of `_make_metadata`) also finds the two calls through `cls.__fsa__` in model.py
  (:85, :117), a receiver I didn't require.
- flask-sqlalchemy q9 lists the `@staticmethod` decorator line as a caller of `_prepare_page_args`, as usual.
- stamina q8 (`callees` of `_jittered_backoff_for_rcs`) also lists the `CONFIG.testing` property getter twice; fair.
- unbuild q10 and rustc-demangle q10 (`def`) point at the right function but label it `kind=external`; cosmetic.
- changelogen q3 and rustc-demangle q2 put the caller in the arrow or closure the call sits in (`.map((commit) =>
  ...)`, `s.chars().all(|c| ...)`), which is how nested callbacks are counted.

## Cases that worked (no fixture)

- serve-index q4: `fileList.sort(fileSort)` three times, as argument edges.
- serve-index q1: `iconLookup` called from inside a callback (:284) and from `iconStyle` (:468).
- unbuild q1-q3: 10, 6 and 11 callers across src and tests, with no misses.
- stamina q10: `def` of `retry_ctx.with_name(...)` inside a nested generator, where `retry_ctx` comes from a
  `classmethod` in the enclosing function, goes to `_RetryContextIterator.with_name` (:636).
- rustc-demangle q8: `legacy::demangle` and `v0::demangle`, two functions with the same name in sibling modules,
  each resolved to its own file.
