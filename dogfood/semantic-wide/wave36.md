# Thirty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w36/`; fixture runs in
`logs-w36fx/`. Specs in `specs/{ws,tsup,sqlparse,hyperlink,node-jsonwebtoken,hexyl}.json`.

**Result: 53 right of 60**, with one new finding, **P49**: in Python, when a package's `__init__.py` imports
its own submodule (`from pkg import helpers`), every `from pkg import helpers` elsewhere stops resolving, so
calls through `helpers.x()` drop out of `callers` and `callees`. sqlparse does this for `formatter`, `sql`,
`engine` and others, and loses five answers. The other two misses are T34 (`def` stops at a
`module.exports = { name }` property) in ws and node-jsonwebtoken.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| ws | js (CommonJS) | 56d7ea9 | 9/10 | T34 | 0.3s |
| tsup | ts | 198479b | 10/10 | | 0.1s |
| sqlparse | py | 7d5bbe3 | 5/10 | **P49** x5 | 0.2s |
| hyperlink | py | 978f2e6 | 10/10 | | 0.2s |
| node-jsonwebtoken | js (CommonJS) | b924272 | 9/10 | T34 | 0.1s |
| hexyl | rust | 6ecc29b | 10/10 | | 10s |

## New findings

| ID | Repro |
|---|---|
| P49 | `fixtures/py-pkg-init-submodule-reexport` (`pkg/__init__.py` is `from pkg import helpers`): `callers pkg/helpers.py:1 work` gives 0, expected pkg/use.py:5 (`run`); `callees pkg/use.py:4 run` gives 0, expected `work`. `def pkg/use.py:5 work` is right. `fixtures/py-pkg-init-submodule-plain` is the same with an empty `__init__.py`, and all three answers are right |

- **P49 high for packages that re-export submodules. A package that imports its own submodule hides that
  submodule from everyone else.** sqlparse/__init__.py has `from sqlparse import cli, engine, filters, formatter,
  sql, tokens`, and sqlparse/engine/__init__.py has `from sqlparse.engine import grouping`. After that:
  - q2, q3: `callers` of `formatter.build_filter_stack` and `formatter.validate_options` are empty (expected
    sqlparse/__init__.py:58 and :57, plus cli.py:199 for the second).
  - q8: `callees` of `sqlparse.format` is empty; all four calls go through `engine.`, `formatter.` or `filters.`.
  - q10: `callers` of `grouping.group` is empty (expected engine/filter_stack.py:41, `grouping.group(stmt)`).
  - q7: `callers` of `TokenList.token_first` finds the `self.` call but not tests/test_tokenize.py:107,
    `sql.TokenList([]).token_first()`.

  `lexer`, which sqlparse/__init__.py does not import, works from the same files (q5 finds all 15 `tokenize`
  calls), and `def` still lands on the right function. The name in `__init__.py` probably resolves to itself
  (a cycle) instead of to the submodule file. Re-exporting submodules from `__init__.py` is common in Python
  libraries, so this can hide most cross-module calls in a package.

## Known findings seen again

- **T34.** ws q9: `def` of `subprotocol.parse` at lib/websocket-server.js:292 answers lib/subprotocol.js:62,
  the shorthand `module.exports = { parse }`, instead of `function parse` (:12). `callees` of `handleUpgrade`
  resolves the same call to :12 (q8).
- **T34.** node-jsonwebtoken q9: `def` of `jwt.verify` at test/jwt.malicious.tests.js:24 answers index.js:3,
  the `verify: require('./verify')` property, instead of verify.js:21. `callers` of decode.js's exported function
  finds all 20 `jwt.decode(...)` test calls through the same index.js object (q7).

## Cases that worked (no fixture)

- ws: `this.createError(...)` (19 sites in `Receiver`) and `this.dequeue()` inside arrow callbacks are found;
  `process.nextTick(emitClose, this)` is reported as a callback.
- tsup: `slash` callers across 7 files including `files.map(slash)`; method calls on a typed
  `pluginContainer: PluginContainer` parameter; `logger.*` calls on an object returned by `createLogger()`.
- hyperlink: calls inside generator expressions are attributed to the enclosing method; `callees` of
  `URL.click` lists `@property` getters as well as calls.
- node-jsonwebtoken: `module.exports = function (...)` in lib/ files works for `callers` from both sign.js and
  verify.js; `JsonWebTokenError.call(this, ...)` in the subclasses is found.
- hexyl: calls inside a test-only `macro_rules!` are found and reported at each macro use (`success!`,
  `error!`, 39 sites); `self.` methods on `Printer` resolve across a 600-line impl.
