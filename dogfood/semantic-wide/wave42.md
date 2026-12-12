# Forty-second wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w42/`. Specs in
`specs/{jose,polka,cors,prettytable,mccabe,hyperfine}.json`.

**Result: 60 right of 60**, with no new finding.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| jose | ts | 58bb92a | 10/10 | | 0.3s |
| polka | js (CJS) | c36cf8b | 10/10 | | 0.1s |
| cors | js (CJS, IIFE) | 5317ebe | 10/10 | | 0.1s |
| prettytable | py | a2aae1c | 10/10 | | 0.3s |
| mccabe | py | 7f9921b | 10/10 | | 0.1s |
| hyperfine | rust | c516152 | 10/10 | | 17s |

## New findings

None.

## Known findings seen again

None.

## Notes on judging

- polka q10: `def` of `parser` at packages/polka/index.js:32 stops at `const parser = require('@polka/url')` (:4).
  The specifier is a lerna workspace package and the repo has no `node_modules` (no `lerna bootstrap`), so
  it is an unresolved package, not T31. Counted right.
- jose q10: `def` of `checkModulusLength` at jws_sign.ts:93 lands on key.ts:217 (right place) but is labelled
  `kind=external`. Counted right; the label is cosmetic.
- prettytable q1 and q4 list the `@lru_cache` decorator as a callback caller of `_get_size` and
  `_str_block_width`. Decorator edges are OK by our convention.
- prettytable q6 (`callees` of `_compute_widths`) lists property getters (`field_names`, `max_width`, ...)
  as callees. Correct.
- hyperfine q10: two of the three `time_overhead` call sites sit in closures, so the closure is the caller.

## Cases that worked (no fixture)

- cors q10: `callers` of `middlewareWrapper`, exported with `module.exports = middlewareWrapper` inside an
  IIFE, finds all 48 test call sites through `cors = require('../lib')`.
- cors q6: `cors(...)` called inside two nested callbacks is attributed to the inner callback.
- polka q9: `callers` of `Polka#use` finds 24 sites through the `polka()` factory, including chained
  `.use(...).use(...)`.
- prettytable q8: `from_csv` called in tests/conftest.py through the `from prettytable import from_csv`
  re-export in `__init__.py`.
- mccabe q7: `self.graph.connect(...)` resolves to `PathGraph.connect` though `self.graph` starts as `None`
  and is assigned `PathGraph(...)` in other methods.
- hyperfine q6: `def` of `add_exporter(...)` at export/mod.rs:86 goes to the local closure of the same name
  (:80), not the `ExportManager::add_exporter` method.
- hyperfine q10: `callers` of the `Executor::time_overhead` trait declaration finds calls through
  `self.executor` (a trait object).
