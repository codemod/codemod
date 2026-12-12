# consola c47faac (TS, 3k lines) — 9/10 on 24b7326; 171cd09 same

Three wrappers named `createConsola` (src/index.ts, browser.ts, basic.ts) each call the core
`createConsola` in consola.ts through `import { createConsola as _createConsola }`.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `Consola._wrapStream` (263) | 259, 260 | right |
| q2 | callers | `Consola._logFn` (353) | 349 | right (314 calls it on an element of `queue: any[]`: dynamic, not counted) |
| q3 | callers | `Consola._log` (451) | 405, 412 (inside the `resolveLog` arrow) | right |
| q4 | callers | core `createConsola` (consola.ts 505) | index 27, browser 16, basic 24 | right (through the `_createConsola` alias, kept apart from the 3 wrappers) |
| q5 | def | `_createConsola` at browser 16 | consola.ts 505 | right |
| q6 | callers | `_normalizeLogLevel` (460) | 46, 102, 363 | right |
| q7 | sources | `line` at reporters/fancy.ts:133 | 113 `let line;` | **wrong (T7)**: misses `line = ...` at 119 and `line += ...` at 124 and 130 |
| q8 | callees | `withTag` | `withDefaults` | right |
| q9 | def | `this.withDefaults` at 167 | 150 | right |
| q10 | callers | index.ts `createConsola` wrapper (17) | index 60, examples (json.ts through `from "consola"`, no-width, utils ×2), test ×3 | right |
