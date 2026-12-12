# Twenty-second wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip at the time of the run). Logs in `logs-w22/`, fixture
runs in `logs-w22fx/`. Specs in `specs/{blinker,peewee,express,tsyringe,hashbrown,slotmap}.json`. This wave picked
harder code on purpose: dynamic Python, CommonJS with prototypes, a TS DI container, generic-heavy Rust.

**Result: 45 right of 60**, with 4 new findings (T31, T32, T33, R23) and P21 wider. Express alone is 1 of 10.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| blinker | py | c336405 | 8/10 | P11 x2 | 0.2s |
| peewee | py | ec789e8 | 9/10 | P21 (wider) | 2.2s |
| express | js (CommonJS) | 43fca52 | 1/10 | **T32** x6, **T31** x2, T7 | 0.2s |
| tsyringe | ts | 7822233 | 8/10 | **T33** x2 | 0.5s |
| hashbrown | rust | b904f42 | 10/10 | | 56s |
| slotmap | rust | eccedef | 9/10 | **R23** | 26s |

## New findings

- **T31 medium. JavaScript `def` stops at a CommonJS `require` binding.** express `def` of `View` at
  application.js:134 answers `var View = require('./view')` (:18), and `def` of `compileETag` at :365 answers
  `var compileETag = require('./utils').compileETag` (:21). The call graph does follow `require`: callers of
  `function View` list `new View(...)` in another file, and callees list `View` as a callback. Fixture
  `js-proto-cjs` q6, q7 (expected lib/utils.js:2 and lib/view.js:4).

- **T32 high for older Node code. JavaScript methods assigned as properties have no call edges through `this` or an
  instance.** `View.prototype.lookup = function lookup(name) {...}`: callers of `lookup` miss both
  `this.lookup(name)` in the constructor and `new View('a').lookup('b')` in another file, callees of `lookup`
  miss `this.resolve(...)`, and `def` of `v.lookup` is empty. On an object (`var app = module.exports = {};
  app.setup = function setup() {...}`) the direct `app.setup()` is found but `this.setup()` inside
  `app.init` is not. Express is written this way throughout: callers of `enabled`, `defaultConfiguration`,
  `lookup`, `resolve` are all 0, and callees of `enable` and `defaultConfiguration` miss every `this.set(...)`.
  Fixture `js-proto-cjs` q1 to q5, q8:

  ```js
  function View(name) { this.path = this.lookup(name); }       // not a caller of lookup
  View.prototype.lookup = function lookup(name) { return this.resolve('/', name); };  // no callees
  View.prototype.resolve = function resolve(dir, file) { return dir + file; };
  ```

- **T33 medium. The type of a TypeScript constructor parameter property is not used for calls through it.** tsyringe
  `constructor(private parent?: InternalDependencyContainer)`: callers of `getRegistration` miss
  `this.parent.getRegistration(token)` (dependency-container.ts:499) and callers of `isRegistered` miss
  `this.parent.isRegistered(token, true)` (:394). The same call through a declared field is found. `def` of `this.parent` itself is right (the
  parameter). Fixture `ts-param-property`: `def` of `this.parent.get()` and `this.peer.get()` is empty,
  `this.other.get()` works.

- **R23 low. Rust `callees` of a call on a generic bound lists only the impls written out in the crate, never the
  trait method.** slotmap `callees` of `SlotMap::remove` misses `key.data()` (`K: Key`), because every `Key` impl
  is made by `new_key_type!`. `callers` of `Key::data` does find the call. Fixture `rs-impl-bound-method`: with no
  impl, or with only a `macro_rules!` impl, `callees` of `remove` is 0; with one plain impl it lists that impl.

- **P21 is wider: a plain module's `from mod import *` loses callers too, not only a package re-export.** peewee's
  tests do `from peewee import *` (`chunked` is in `__all__`); callers of `chunked` find 4 of 13 and miss the 9 test
  calls in tests/db_tests.py and tests/models.py. `def` from the test is right. Fixture `py-star-module-all`:
  callers of `chunked` 0, while `quote` imported by name is found.

## Known findings seen again

- **P11.** blinker `callers` of `Signal.send` miss about 24 calls in tests/test_signals.py on `sig = blinker.Signal()`,
  and `callers` of `Namespace.signal` miss tests/test_signals.py:207-209 (`ns = blinker.Namespace()`).
  Repro: `fixtures/py-module-attr-ctor`.
- **T7 in JavaScript.** express `sources` of `view` at application.js:574 gives only `var view;` (:527) and misses
  `view = cache[name]` (:545) and `view = new View(...)` (:552).

## Cases that worked

- Python callers of a name bound to a `lambda` (peewee `is_model`, all 16 sites in 2 files).
- Python `sources` that skips an annotation-only line correctly enough (blinker `sender_id` lists the two `if`
  branches; it also lists the bare `sender_id: c.Hashable`, harmless).
- TS DI container: callers through `this.interceptors.preResolution.getAll(...)`, 17 `isRegistered` test calls on
  `container.createChildContainer()` results, refs across `instanceof` and type positions.
- hashbrown: closures passed to `find_or_find_insert_index` listed as callees, `def` into raw.rs through
  `self.table`, callers inside a `ScopeGuard` closure.
- slotmap: `def` of `DefaultKey` lands on the `new_key_type!` invocation; callers through `self.sm.remove_from_slot`.

## Harness note

The probe could not pick a function written as `X.prototype.m = function m() {}` or `name = lambda ...` and
answered "no enclosing function" for those queries. I fixed the probe (`probe/src/workflow.ts`: a property assigned
a function, and `lambda`, now count) and reran express, peewee and the fixtures; the numbers above are from the rerun.

## Repros (one line each)

| Finding | Repro |
|---|---|
| T31 | `fixtures/js-proto-cjs`: `def lib/app.js:12 compile` gives lib/app.js:3, expected lib/utils.js:2 |
| T32 | `fixtures/js-proto-cjs`: `callers lib/view.js:9 lookup` is 0, expected lib/view.js:6 and lib/app.js:17 |
| T33 | `fixtures/ts-param-property`: `def a.ts:8 get` (`this.parent.get()`) is empty, expected a.ts:6 |
| R23 | `fixtures/rs-impl-bound-method`: `callees src/lib.rs:20 remove2` is 0, expected `Plain::data2` (src/lib.rs:6) |
| P21 wider | `fixtures/py-star-module-all`: `callers mod.py:4 chunked` is 0, expected tests/test_star.py:5 |
