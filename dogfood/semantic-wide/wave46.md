# Forty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w46/` (fixtures in
`logs-w46fx*/`). Specs in `specs/{unplugin,type-is,on-finished,dataclasses-json,pyrsistent,bstr}.json`.

**Result: 56 right of 60**, with one new Python finding (P54): an instance of a class defined inside another
class has no type, so no method call on it gets an edge.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| unplugin | ts | 8b76beb | 10/10 | | 0.2s |
| type-is | ts | 74fc347 | 10/10 | | 0.1s |
| on-finished | js (CJS) | 00ed69c | 9/10 | T7 | 0.1s |
| dataclasses-json | py | dc63902 | 10/10 | | 0.2s |
| pyrsistent | py | 0c0b7ae | 7/10 | P54 x3 | 0.3s |
| bstr | rust | cb7e1d4 | 10/10 | | 18s |

## New findings

| ID | Repro |
|---|---|
| P54 | `fixtures/py-nested-class/k.py`: `class Outer3:` with a nested `class Inner3: def poke(self)`, then in a free function `d = Outer3.Inner3(); d.poke()` and `Outer3.Inner3().poke()`: `callees` of `f` is empty and `callers` of `poke` is empty. `n.py` shows the same for `self.Inner(self)`, `Outer.Inner(self)` and a method that returns either. `m.py` is the control: the same code with a module-level class gets every edge, including `self.via_self().poke()`. |

- **P54** hits the "evolver" or "builder" pattern, where a class keeps its helper class nested inside it.
  In pyrsistent, `PMap.evolver()` returns `self._Evolver(self)`, so `self.evolver().set(...)`,
  `evolver.set(...)` and `.persistent()` have no edges (q4, q5, q8). The same shape is common for `Meta`,
  `Config` and builder classes.

## Known findings seen again

- **T7 (on-finished q9).** `sources` of `attached` at index.js:151 answers `var attached = msg.__onFinished`
  (:143) and misses `attached = msg.__onFinished = createListener(msg)` (:147).

## Notes on judging

- pyrsistent q4 (`callees` of `update_with`) lists only `self.evolver()`; it misses `evolver.set(...)` (:350) and
  `evolver.persistent()` (:352). `evolver[key]` is a dunder and not required. q5 (`callees` of `PMap.set`) misses
  the chained `.set(key, val).persistent()` on the evolver. q8 (`callers` of `_Evolver.set`) finds only the
  three calls inside `_Evolver` and misses :291 and :350.
- pyrsistent q1 (`callers` of `_get_bucket`) adds the `@staticmethod` decorator edge, which is fine.
- unplugin q8 is `callees` of the nested `apply` function, and its answer stays inside that function.

## Cases that worked (no fixture)

- unplugin: the same-named `createBuildContext`, `normalizeMessage`, `guessLoader` and `unwrapLoader` in
  `bun/`, `esbuild/`, `rspack/` and `webpack/` are kept apart in every answer.
- type-is: counts checked against grep (`normalize` 13, `match` 19, `hasBody` 8, `is` 47, `contentType` 10).
- on-finished q1: `callers` of `isFinished` follows `module.exports.isFinished = isFinished` and finds all 19
  `onFinished.isFinished(...)` test calls.
- dataclasses-json q8: `sources` of `xs` gives all five assignments in an `if`/`elif` chain (:305 to :315).
- bstr q8: `def` follows the `crate::unicode` re-export; q7 resolves `scalar::inv_memrchr` to scalar.rs:61.
