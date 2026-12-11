# cjs-to-esm

Moves a Node.js package from CommonJS to ES modules. `require` calls become `import` declarations, `module.exports` and `exports.x` become `export` forms, relative specifiers get the file extension Node's ESM resolver needs, and the package gets `"type": "module"`. Code ESM can't express the same way is kept working through `createRequire` or by keeping the file as `.cjs`, and listed in the workflow output.

```js
// before: lib/index.js
"use strict";

const fs = require("node:fs");
const path = require("node:path");
const { slugify } = require("./util");
const defaults = require("./defaults.json");

function greet(name) {
  return `${defaults.greeting}, ${slugify(name)}`;
}

function template() {
  return fs.readFileSync(path.join(__dirname, "template.txt"), "utf8");
}

function loadLocale(locale) {
  return require(`./locales/${locale}`);
}

module.exports = { greet, template, loadLocale };

// after: lib/index.js (and package.json gets "type": "module")
import fs from "node:fs";
import path from "node:path";
import { slugify } from "./util.js";
import defaults from "./defaults.json" with { type: "json" };
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);

function greet(name) {
  return `${defaults.greeting}, ${slugify(name)}`;
}

function template() {
  return fs.readFileSync(path.join(import.meta.dirname, "template.txt"), "utf8");
}

function loadLocale(locale) {
  return require(`./locales/${locale}`);
}

export default { greet, template, loadLocale };
export { greet, template, loadLocale };
```

## What it handles

- `const x = require("m")` becomes `import x from "m"`. A relative module that the run converts to named exports only is imported as a namespace (`import * as x`).
- Destructuring: `const { a, b: c } = require("node:fs")` becomes `import { a, b as c }` for Node builtins and for local modules that export those names. For other packages it imports the default and destructures it on the next line, because a CommonJS package's names may not be visible to ESM's static analysis. `const a = require("m").a` follows the same rules.
- `require("m");` on its own becomes `import "m";`. A require inside a larger top-level statement is imported under a new name that takes its place.
- Relative specifiers are resolved on disk the way CommonJS does it: `./x` becomes `./x.js` (or `.json`, `.cjs`), a directory becomes `./dir/index.js`, and a directory's `package.json` `main` is followed.
- JSON requires become `import x from "./x.json" with { type: "json" }`.
- `module.exports = X` becomes `export default X`. `const X = module.exports = {...}` and `exports = module.exports = X` are handled. When the exported value is an object literal, its shorthand and `key: binding` properties also become named exports, so `import { parse } from "pkg"` keeps working.
- `module.exports.x = …` after (or as a copy before) `module.exports = X` becomes a named export. Later reads and writes of `module.exports` point at the exported binding.
- `exports.x = …` / `module.exports.x = …` with no reassignment become `export const x = …`, or `export { y as x }` when the value is a top-level name. Reads of `exports.x` use the local name.
- `__dirname` and `__filename` become `import.meta.dirname` and `import.meta.filename` (Node 20.11+), unless the file declares those names itself.
- A leading `"use strict"` is removed; ES modules are always strict.
- Requires that can't be hoisted stay as `require` through `const require = createRequire(import.meta.url)`. Their relative specifiers still get the new file name, and `.default` is added where the target now has a default export, since `require(esm)` returns the module namespace.
- `package.json`: when files in the package were converted, `"type": "module"` is set (after `main`, or in place of `"commonjs"`), and `main`, `bin` and `exports` entries pointing at files renamed to `.cjs` are updated.

Files that already use `import`/`export`/`import.meta`, `.cjs` files, packages that already have `"type": "module"`, and files with no `package.json` above them are not converted. `node_modules`, `dist`, `build`, `coverage` and `*.min.js` are skipped. Running it twice changes nothing.

## What it leaves for review

These are listed under `leftForReview` in the workflow output, with a reason:

- `require` inside a function, in a condition or ternary, or after top-level code that runs first (`require-in-function`, `conditional-require`, `require-after-code`). Hoisting these to `import` would change when the module loads, so they stay through `createRequire`. The usual fix is a top-level `import` or `await import()`.
- `require` with a computed specifier (`dynamic-require`). It keeps working through `createRequire`, but if it loads a file the run converted, it now gets the module namespace and may need `.default`.
- `require.resolve`, `require.cache` and other `require.*` properties (`kept-through-createRequire`). They keep their CommonJS meaning. `import.meta.resolve` is not used, because it returns a `file:` URL rather than a path.
- Files that must stay CommonJS are renamed to `.cjs` and reported with the reason: `require.main === module` (the ESM test, `import.meta.main`, needs Node 24.2+), other `module.*` uses, `module` or `exports` used as values (UMD wrappers), a file that declares its own `require`/`module`/`exports`, top-level `this`, computed or chained exports, `exports.x` assigned inside code, `module.exports` reassigned more than once or inside code, and `exports.x` mixed with a `module.exports` reassignment.
- Tool config files (`.*rc.js`, `*.conf.js`, `Gruntfile.js`) are renamed to `.cjs`, since those tools load them with `require`.
- Named exports whose name is already taken by a top-level binding (`name-taken`).
- `package.json` `exports` with a `require` condition (`require-condition-now-loads-esm`), or a `main` that CommonJS consumers load: on Node 20.19+/22.12+ `require()` of the package now returns the module namespace, so `require("pkg")` callers that expected the default value need `.default`. This is a breaking change for CommonJS consumers.
- Extensionless `bin` files, and `.js` files the run didn't convert (in `dist`, `build`, and so on) that now load as ES modules under `"type": "module"`.

## What it doesn't touch

- Strings that name files. Build scripts, `spawn` arguments and `--require` flags that name a file renamed to `.cjs`, or that edit source text expecting `require(...)`, need updating by hand.
- Import order. `import` declarations are hoisted, so a top-level require that the run moved into an import now loads before any code that came between imports. Requires after such code are left in place for that reason.
- Build setup: bundler formats, ESM wrappers such as `gen-esm-wrapper`, and dual-package `exports` maps.
- TypeScript, and `.mjs` files.

The community registry package `commonjs-to-esm` 1.3.3 (owner `techflare641`, not an official package) also does this conversion. This one is separate: it resolves relative specifiers from the files on disk, knows what each local module will export before rewriting its importers, updates `package.json`, and reports what it can't convert instead of guessing.

## Validation

Run on two real CommonJS libraries, with their test suites before and after:

| Project | Files changed | Rewritten | Left for review | Tests before | Tests after |
| --- | --- | --- | --- | --- | --- |
| koa 3.3.0 (`b217a69`) | 92 | 460 (343 `require`, 85 `"use strict"`, 14 `module.exports =`, 9 `createRequire`, 5 `__dirname`, 3 requires in `.cjs` files, `type`) | 27 (19 requires in functions, 3 dynamic requires, 2 `require.resolve`, 2 files kept as `.cjs`, 1 `exports` require condition) | `node --test`: 577 passed | 565 passed, 12 failed |
| dotenv 18.0.10 (`4c54504`) | 19 | 81 (56 `require`, 15 `__dirname`, 4 `module.exports =`, 3 requires in `.cjs` files, 1 `createRequire`, 1 `"use strict"`, `type`) | 4 (2 requires in functions, `cli.js` kept as `.cjs`, 1 `exports` require condition) | tap: 1427 passed, 1 skipped | 1424 passed, 3 failed, 1 skipped |

On koa, all 12 failures are in `tests/bench/index.test.js`, the benchmark harness. It names `tests/bench/index.js` and `tests/utils/http` in strings after both files were renamed to `.cjs` (they use `require.main === module`), and those `.cjs` files load converted modules through computed `require` calls, which now return the namespace. The library's own tests all pass.

On dotenv, `scripts/build.js` builds `dist/` from the sources before the tests run, so two lines of it were changed by hand: the `cli.js` entry point became `cli.cjs`, and the text it replaces in `config.js` became the new `import` line. The 3 failures are one test that preloads the source with `node -r ./config.js` under tap's module hooks; on Node 22, `require()` of an ES module fails while async loader hooks are registered. Without tap the same command works.

A second run on both converted projects changed no files.

## Development

```bash
pnpm install --ignore-workspace
pnpm test          # fixtures, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l javascript src/scripts/convert.ts tests/fixtures/callback
```

`tests/fixtures/workflow` run the whole workflow, including the `package.json` step. `tests/fixtures/callback` run the conversion callback alone, so their `package.json` files stay as they were; the callback maps the target's modules itself from the files as they stand, so a module the callback converted earlier in the same run counts as an ES module there.

## License

MIT
