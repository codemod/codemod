# Forty-fifth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w45/` (router q8 rerun in
`logs-w45b/`, fixtures in `logs-w45fx*/`). Specs in
`specs/{rou3,accepts,router,referencing,parsimonious,console}.json`.

**Result: 49 right of 60**, with three new Python findings (P51, P52, P53). Most misses are in
referencing, whose types are all generic (`Registry[D]`).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| rou3 | ts | c3bdbf5 | 9/10 | T7 | 0.6s |
| accepts | js (CJS) | 19db02a | 8/10 | T7, T32 | 0.1s |
| router | js (CJS) | d4f4d86 | 8/10 | T31, T7 | 0.1s |
| referencing | py | da335d1 | 5/10 | P51 x4, P52 | 0.3s |
| parsimonious | py | eb79639 | 9/10 | P53 | 0.2s |
| console | rust | 1532683 | 10/10 | | 16s |

## New findings

| ID | Repro |
|---|---|
| P51 | `fixtures/py-generic-ret`: `def step(self) -> Box[D]: return evolve(self)` (evolve from an uninstalled package), then `a = Box().step(); a.done()` gives no callee for `a.done()`. With `-> Box` it works, and with `-> Box[D]: return self` it works. A class attribute `box: Box[D]` is lost the same way (`self.box.done()` has no edge; `plain_box: Box` works). So a subscripted annotation `X[T]` is never read as `X`; on a return the type only survives when the body can be inferred. |
| P52 | `fixtures/py-try-src/t.py`: `x = a()`, then `try: x = a() + 2` / `except ValueError: raise`, then `print(x)`: `sources` of `x` gives only the first `x = a()` (line 12), which is dead there. Same inside `try`/`else`. A reassignment in straight code or inside an `if` is followed. |
| P53 | `fixtures/py-raise-def`: `from errs import Sub, Base` where `Base` defines `__init__` and `Sub(Base)` doesn't; `def` of `Sub` in `raise Sub(x)` or `e = Sub(x)` is empty, and so is `Base(x)` and `errs.Sub(x)`. Bare `raise Sub` works, an imported class with no `__init__` anywhere works, and in the same file the call resolves (to the class, or for a subclass to the parent's `__init__`). |

- **P51 is the most visible.** referencing's `Registry` methods are all annotated `-> Registry[D]` and return
  `evolve(...)` from attrs, so any chain like `Registry().with_resources([...]).crawl()` or `registry = self.crawl();
  registry.with_resource(...)` loses its edges, and so do the attrs fields `_registry: Registry[D]` and
  `registry: Registry[D]`. It hit 4 of referencing's 10 queries. Generic classes are common in typed Python
  (attrs, pydantic, SQLAlchemy `Mapped[...]`).
- **P52** gives a wrong answer, not just a short one: it names an assignment that the try body overwrote.
- **P53** hits every `raise SomeError(...)` where the exception class comes from another module and inherits an
  `__init__`, which is the usual shape for library exceptions.

## Known findings seen again

- **T7 (rou3 q7).** `sources` of `path` at find.ts:46 answers only the parameter (:22) and misses
  `path = normalizePath(path)` (:26) and `path = path.slice(0, -1)` (:31).
- **T7 (accepts q4).** `sources` of `types` at index.js:105 answers `var types = types_` (:85) and misses
  `types = new Array(arguments.length)` (:89).
- **T7 (router q8).** `sources` of `done` at index.js:236 answers `let done = restore(...)` (:172) and misses
  `done = wrap(done, ...)` (:180). The first try at :180 named the write target, so it was asked again at a read.
- **T32 (accepts q9).** `callers` of `Accepts.prototype.types` is empty; the tests call `accept.types(...)` on
  `accepts(req)`.
- **T31 (router q5).** `def` of `callParam` at index.js:697 stops at `const callParam = require('./lib/param')`
  (:15), although `callees` of `paramCallback` (q9) resolves the same call to lib/param.js:16.

## Notes on judging

- referencing q3 (`callees` of `get_or_retrieve`) lists only `self.crawl()`; it misses
  `registry.with_resource(uri, resource)` (P51). `registry._retrieve(uri)` calls an attrs field holding a
  callable, so leaving it out is right. q4 (`lookup`) misses `self._registry.get_or_retrieve(uri)` and
  `retrieved.registry.anchor(...)` through the fields typed `Registry[D]` (P51); `retrieved.value.*` is a TypeVar
  and not required.
- referencing q1 (`callers` of `crawl`) finds 4 sites; the tests have 13 more on registries built with
  `.with_resources(...)` or `.with_resource(...)`. q10 (`callers` of `with_resource`) finds 30 but misses the
  chained `.with_resource(...).with_resource(...)` (test_core.py:61) and `.crawl().with_resource(...)` (:564).
- referencing q6 is P52: `resource` at _core.py:432 (in the `else:` of the `try`) comes from
  `registry._retrieve(uri)` (:423), not from :418.
- parsimonious q5: `self._uncached_match(...)` in `match_core` is defined only on subclasses, so it isn't
  required.
- router q4: `invokeWithTrace`'s other calls (`handlePromise`, `recordThrown`, `publishEnd`) sit inside the
  callback passed to `runStores`, so they belong to that callback.

## Cases that worked (no fixture)

- console q6: `def` of `move_cursor_up(self, n)` at term.rs:439 follows two glob re-exports
  (`pub(crate) use crate::unix_term::*`, then `pub(crate) use crate::common_term::*`) to common_term.rs:26.
- console q7: `def` of `self.write_through(...)` picks the cfg variant that is on for this platform (term.rs:546).
- accepts q7: `callers` of the constructor `Accepts` finds `new Accepts(req)` and all 32 `accepts(req)` test
  calls through `require('..')` and `module.exports = Accepts`.
- router q1: `callers` of `recordError` reaches index.js through the destructured
  `const { recordError, ... } = require('./lib/tracing')` and `exports.recordError = recordError`.
- rou3 q6: `refs` of `normalizePath` lists all 18 uses across src and tests, and skips the string in an
  `it("normalizePath() ...")` title and the unrelated `normalizePathHelper`.
- parsimonious q2: `callers` of `is_callable` includes `is_callable(v)` inside a dict comprehension in
  `Grammar.__init__`.
