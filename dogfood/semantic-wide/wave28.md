# Twenty-eighth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w28/`; change-case q6 rerun with a
corrected line in `logs-w28b/` (line 40 names `capitalCase` twice, so the query hit the local `const`; line 38 holds
`changeCase.camelCase` alone); fixture run in `logs-w28fx/`. Specs in
`specs/{picomatch,change-case,citty,parsel,w3lib,termcolor}.json`.

**Result: 57 right of 60**, with two new findings (T36, T37), both from picomatch's `exports.name = ...` style. The
third miss is P9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| picomatch | js (CommonJS) | 9fab7bf | 8/10 | T36, T37 | 0.2s |
| change-case | ts (monorepo) | 9d5505c | 10/10 | | 0.1s |
| citty | ts | 3e342fe | 10/10 | | 0.1s |
| parsel | py | f458edd | 9/10 | P9 | 0.2s |
| w3lib | py | 54f6222 | 10/10 | | 0.1s |
| termcolor | rust | d672e7b | 10/10 | | 16s |

## New findings

- **T36 medium. JavaScript `def` of `mod.name` is empty when the module exports with `exports.name = ...`.**
  picomatch's lib/utils.js is all `exports.removePrefix = (input, state = {}) => {...}` lines, and parse.js uses
  `const utils = require('./utils')`. `def` of `utils.removePrefix` at parse.js:1424 is empty. `callers` of the same
  functions do follow the path (q3, q8: `utils.escapeLast(...)` and `utils.wrapOutput(...)` are found). T31 stops
  at the `require` line, T34 stops at a `module.exports = { name: name }` property, T35 is empty for `f.prop = g`;
  this is the `exports.name =` / `module.exports.name =` form, and it is empty even when the right-hand side is a
  named function. Repro: fixture `js-cjs-exports-dot`, q1, q4, q5:

  ```js
  // lib/u.js
  exports.isObj = v => v !== null && typeof v === 'object';       // :2
  exports.last = (s, i) => { if (i > 0) return exports.last(s, i - 1); return exports.isObj(s); };
  function named(x) { return x; }                                   // :7
  exports.named = named;
  module.exports.plain = function plain(y) { return module.exports.plain(y); };
  // lib/main.js
  const u = require('./u');
  function run(a) { u.isObj(a); u.last(a, 1); u.plain(a); return u.named(a); }
  // def of u.isObj, u.last, u.named: all [] (expected u.js:2, :3, :7)
  ```

- **T37 medium. A CommonJS module's calls to itself through `exports.name(...)` are not call edges.** picomatch
  `callers` of `escapeLast` (utils.js:36) lists the 3 calls in parse.js but misses the recursive
  `exports.escapeLast(input, char, idx - 1)` at utils.js:39. In the same fixture, `callers` of `last` lists only
  main.js:5 and misses u.js:4 (`exports.last(...)`), `callers` of `isObj` misses u.js:5 (`exports.isObj(s)`), and
  `callers` of `plain` misses `module.exports.plain(y)` on u.js:9. Calls from other files through `require` are all
  found (q2, q3, q6, q7). This matters for any rename or "is this still used" codemod on older Node packages, where
  helpers often call each other as `exports.x()`.

## Known findings seen again

- **P9.** parsel `callers` of `Selector._warn_if_nested` (selector.py:750) finds :747 but misses :240 in
  `SelectorList.xpath`: `for sel in self: if sel._warn_if_nested(...)`, where `SelectorList(list[_SelectorType])`
  and `_SelectorType` is bound to `Selector`. The loop variable has no type.

## Cases that worked (no fixture)

- picomatch `callers` of `scan` (31): the `lib/picomatch.js` wrapper and `const scan = require('../lib/scan')` in
  test/ and bench/; `callers` of `compileRe` through `picomatch.compileRe(...)`, a
  property assigned onto the exported arrow function (compare T35, which is about `def`).
- change-case `def` of `changeCase.camelCase` through `import * as changeCase` (keys.ts:38), which T4 once broke;
  `callers` of `split` includes `splitFn(...)` where `splitFn = options.split ?? (… ? splitSeparateNumbers : split)`.
- citty `def` of `renderUsage` from the tests through the `src/index.ts` barrel, and `new CLIError(...)` listed as a
  constructor callee of `runCommand`.
- parsel `callers` of `_jsonpath_backend` lists the `@lru_cache` decorator edge, the call in `_compile_jsonpath` and
  the call from the tests.
- w3lib `callees` of `canonicalize_url`: all 8 helpers imported from the private `_url` module, including two calls
  to `_safe_url_split` inside `try`/`except`.
- termcolor `callers` of `should_attempt_color` in both the `cfg(windows)` and `cfg(not(windows))` versions of the
  same method, and `parse_number`, a `fn` nested inside another `fn`.
