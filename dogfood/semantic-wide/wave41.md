# Forty-first wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w41/`. Specs in
`specs/{superjson,micromatch,apscheduler,environs,destr,indicatif}.json`.

**Result: 58 right of 60**, with no new finding. Both misses are the known T35 in micromatch, whose whole API
is built as `micromatch.name = (...) => ...` on an exported function.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| superjson | ts | 84d65e8 | 10/10 | | 0.2s |
| micromatch | js (CJS) | 8bd704e | 8/10 | T35 x2 | 0.6s |
| apscheduler | py | a37e6c9 | 10/10 | | 0.4s |
| environs | py | 0ab445e | 10/10 | | 0.2s |
| destr | ts | 541b6f9 | 10/10 | | 0.1s |
| indicatif | rust | 440cddd | 10/10 | | 17s |

## New findings

None.

## Known findings seen again

- **T35 x2.** micromatch q7: `def` of `micromatch.braces` at index.js:465 is empty, expected index.js:451
  (`micromatch.braces = (pattern, options) => {`). q8: `def` of `micromatch.isMatch` at index.js:212 is
  empty, expected index.js:128. `callers` of the same two properties work (q3: 5 sites including index.js:465;
  q4: 4,373, mostly tests through `const mm = require('..')`), so only `def` is missing, as T35 describes.

## Notes on judging

- **superjson q1** (`callers plainer.ts:313 walk`) gives only plainer.ts:386 and :448, and rightly leaves out
  accessDeep.ts:111 and :126, which call accessDeep's own `walk`.
- **environs q2** (`callers _get_from_environ`) also finds the two calls inside the nested `def method(self, ...)`
  closures that `_field2method` and `_func2method` build (lines 125 and 169), where `self` is untyped. That is
  more than the convention asks.
- **indicatif q1** (`callers state.rs:46 BarState::finish_using_style`) finds all 9 sites, including the six
  through `self.state()`, which returns a `MutexGuard<BarState>`. It does not mix it up with
  `ProgressBar::finish_using_style` (progress_bar.rs:419), a different method of the same name.
- **micromatch:** for every query the runner's first try errors with "no node ... (0 candidates)", and the
  fallback finds the token. The answers judged are the fallback's.

## Cases that worked (no fixture)

- superjson: same-named local functions in two modules kept apart; `walkRoot` and
  `generateReferentialEqualityAnnotations` as callees of the `serialize` method.
- micromatch: 638 callers of the exported function, nearly all from tests through `require('..')`.
- apscheduler: callers inside f-strings (`timezone_repr`), inside list comprehensions in methods, and
  `pytest.raises(error, callable_from_ref, input)` as an argument edge.
- destr: `JSON.parse(value, jsonParseTransform)` as a callback edge; `sources` of a parameter and of a local.
- indicatif: `Self::with_draw_target` and `ProgressBar::with_draw_target` kept apart from
  `MultiProgress::with_draw_target`; 20 callers of `new_spinner` across examples and tests.
