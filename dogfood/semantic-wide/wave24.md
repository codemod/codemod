
# Twenty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w24/`, fixture runs in `logs-w24fx/` and
`logs-w24fx2/`. Specs in `specs/{transitions,voluptuous,qs,eventemitter3,typedi,dashmap}.json`.

**Result: 53 right of 60**, with 2 new findings (P45, T34). The other misses are P21 (wider, seen again), T32 and R9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| transitions | py (with .pyi stubs) | bd42b38 | 9/10 | **P45** | 0.6s |
| voluptuous | py | 92c6baf | 8/10 | P21 x2 | 0.2s |
| qs | js (CommonJS) | 40fd4f9 | 9/10 | **T34** | 0.3s |
| eventemitter3 | js (CommonJS, prototype) | b0144e9 | 9/10 | T32 | 0.1s |
| typedi | ts | 7c6ac12 | 10/10 | | 0.1s |
| dashmap | rust | 366ce7e | 8/10 | R9 x2 | 8s |

## New findings

- **P45 medium. Python `refs` lose every use in other modules when a `.pyi` stub sits beside the module.** Only the
  import lines are left. transitions ships `core.pyi` next to `core.py`; `refs` of `EventData` at core.py:308 lists
  15 places, all imports, and misses `EventData(...)` at nesting.py:775 and asyncio.py:189, the base class
  `AsyncEventData(EventData)` at asyncio.py:172, and both `assertIsInstance(event_data, EventData)` in tests.
  `def` and `callers` are unaffected (callers of `__init__` finds both constructor calls). Repro: the same package as
  fixture `py-refs-after-import` (refs = 8, right) plus a `core.pyi`, fixture `py-refs-pyi-stub` (refs = 5;
  `pkg/ext.py:4`, `pkg/ext.py:9` and `tests/test_core.py:6` are gone; refs of `make` loses `tests/test_core.py:6`).
- **T34 medium. JavaScript `def` of a CommonJS export stops at the `module.exports = { name: name }` property.**
  qs `def` of `utils.combine` at parse.js:162 answers utils.js:696 (`combine: combine` in the exports object), not
  the function at utils.js:644. `callers` of the function does follow the same path (49 callers, right). This is
  the step after T31: `def` now goes through `require`, then stops one link short. Repro: fixture
  `js-cjs-exports-object` (`def` of `utils.combine` and `utils.compact` land on lines 12 and 13 of the exports
  object; callers of both are right).

## Known findings seen again

- **P21 wider.** voluptuous `callers` of `Schema.extend` (1 of 15) and `Schema._compile_mapping` (2 of 3) miss every
  call in `voluptuous/tests/tests.py`, which imports `Schema` from `voluptuous`, whose `__init__.py` does
  `from voluptuous.schema_builder import *` (no `__all__`).
- **T32.** eventemitter3 `callers` of `EventEmitter.prototype.emit` is 0; the tests call `e.emit(...)` on
  `new EventEmitter()` from `require('../')`.
- **R9.** dashmap defines `determine_shard`, `determine_map` and `shards` inside `cfg_if! { ... }`: `callers` of
  `determine_shard` at lib.rs:441 gives "no enclosing function", and `callers` of `hash_usize` misses lib.rs:397
  (`self.hash_usize(&key)` inside `determine_map`).

## Cases that worked

- transitions: callers through `super(TransitionGraphSupport, self)._change_state(...)`, 54 callers of `listify`
  across the package and its extensions, `def` from `.py` (not the `.pyi`) for a local function, and `sources` of a
  loop iterator.
- qs: callers of `merge` include the two places it is passed as a callback (`mergeOnce(merge, ...)`); calls through
  the callback parameter named `merge` (utils.js:179, 221) are not counted as missing, by our convention.
- typedi: 38 callers of `ContainerInstance.set` through the `Container` constant (`ContainerRegistry.defaultContainer`,
  a `static readonly` field) in src and tests, callers inside arrow callbacks of `forEach`, and decorator files.
- dashmap: 13 callers of `hash_u64` including `self.map.hash_u64` through a struct field, `self.inner.contains_key`
  through `DashSet.inner: DashMap<K, (), S>`.

## Not counted

- The probe cannot ask `callers` from a `class` line (it needs a function); `fx-py-refs-*` q2 asks from `__init__`.
- `js-var-forward-ref` (a function calls `var merge` declared below it) is right: both callers found. It was a
  first guess for qs utils.js:179 before that turned out to be a callback parameter.
