
# Thirtieth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w30/`; ejs q6 and q9 rerun in
`logs-w30b/` (spec `specs/ejs-b.json`), because those methods are written `key: function () {...}` and the probe
has to point at the `function` token, not the key; fixture run in `logs-w30fx/`. Specs in
`specs/{deepmerge,mlly,python-slugify,pathvalidate,unicase,ejs}.json`. kleur was cloned and dropped: every
function in it is made by one `init()` factory, so it has nothing to check.

**Result: 55 right of 60**, with no new findings. ejs loses 3 (T32 twice, T35), and a fixture shows T35 and T37
are wider than reported: they also hit an ES module that builds a plain object with `u.name = ...`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| deepmerge | js (CommonJS) | d774850 | 10/10 | | 0.1s |
| mlly | ts | beece9b | 10/10 | | 0.1s |
| python-slugify | py | 1993bc3 | 9/10 | P21 | 0.3s |
| pathvalidate | py | 1ca0a50 | 10/10 | | 0.2s |
| unicase | rust | 1e739ff | 9/10 | R9 | 10s |
| ejs | js (ESM) | f40249b | 7/10 | T32 x2, T35 | 0.1s |

## New findings

None. One known finding is wider:

- **T35 and T37 are wider: they also hit an ES module that builds a plain object with `u.name = ...`.** ejs's
  lib/esm/utils.js is `const utils = {}; utils.escapeRegExpChars = function (string) {...}; ... export default
  utils`, and ejs.js does `import utils from './utils.js'`. `def` of `utils.escapeRegExpChars` at ejs.js:566 is
  empty, though `callees` of `includeFile` does follow `utils.shallowCopy(...)` to utils.js:133. The fixture also
  shows that calls through the object inside its own module are not call edges, while the same calls from another
  module are. An object literal (`const v = { esc: function () {} }`) works for both. Repro: fixture
  `js-obj-expando-def`:

  ```js
  // lib/u.js
  const u = {};
  u.esc = function (s) { return s + '!'; };
  function named(x) { return x; }
  u.named = named;
  export function local() { return u.esc('a') + u.named('b'); }   // def of u.esc, u.named: empty; not callers
  export function local2() { const r = u.esc('c'); return r; }     // not a caller either
  export default u;
  // lib/main.js
  import u from './u.js';
  export function run(a) { return u.esc(a) + u.named(a); }        // def: empty; callers: found
  // lib/plain.js
  const v = { esc: function (s) { return s; } };
  export function local3() { return v.esc('d'); }                  // def and callers: right
  ```

## Known findings seen again

- **T32 (x2).** ejs builds `Template.prototype = { createRegex: function () {...}, scanLine: function (line) {...} }`.
  `callers` of `createRegex` misses `this.createRegex()` in the `Template` constructor (ejs.js:522), and `callers` of
  `scanLine` misses `self.scanLine(line)` (ejs.js:762, `self = this`). Both are 0.
- **T35 (wider, above).** ejs `def` of `utils.escapeRegExpChars` at ejs.js:566 is empty.
- **P21.** python-slugify: `callers` of `smart_truncate` (slugify/_legacy.py:68) finds only `_legacy.py:162`. It
  misses 12 calls in tests/test_release.py, tests/test_legacy.py and tools/check_algorithms.py, which do
  `from slugify import smart_truncate`; slugify/__init__.py is `from .slugify import *`, and slugify.py re-exports
  the name from `._legacy` through `__all__`.
- **R9.** unicase: `callers` of `UniCase::unicode` (src/lib.rs:148) finds the three test calls but misses
  `UniCase::unicode(s.$by())` at lib.rs:245, inside the `fn from` that the `from_impl!` macro generates.

## Cases that worked (no fixture)

- deepmerge: `callers` of `deepmerge` finds all 60 calls, including the tests' `merge(...)` through `require('../')`
  and `getMergeFunction(key, options)(...)`, a call through the function it returns; `callees` of `deepmerge` follows
  `options.arrayMerge(...)` to `defaultArrayMerge`, which is assigned on the line above.
- mlly: `callers` of `fileURLToPath` and `findExports` reach the tests through `export * from` in src/index.ts, and a
  fixture that imports the package by its own name (`from "mlly"`).
- python-slugify: `callers` of slugify.py's `_decode_entities` leaves out the same-named function in `_legacy.py`.
- pathvalidate: `callers` of the name-mangled `__validate_win_filename` is right; `callees` of
  `FileNameSanitizer.sanitize` resolves `self._null_value_handler(e)` to the default `NullValueHandler` method set in
  the base `__init__`.
- unicase: `callers` of the test helper `hash` leaves out `Hash::hash` and ascii.rs's own `hash`; `callers` of
  `UniCase::is_ascii` leaves out `str::is_ascii` and a bench function named `is_ascii`; `flat_map(lookup)` counts as a
  callback edge.
