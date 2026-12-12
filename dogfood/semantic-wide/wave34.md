# Thirty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w34/`; fixture runs in
`logs-w34fx/`. Specs in `specs/{chokidar,zx,tldextract,backoff,superagent,rust-shlex}.json`.

**Result: 55 right of 60**, with one new finding, **T40**: a generic call signature (`<D>(x: D): D`) inside
a type literal or interface, on its own line after another member with no semicolon, is a parse error, and
everything after it in the file can lose its functions. zx's `src/core.ts` has two of these, so three zx
answers are wrong. The other two misses are T32 and T36 in superagent.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| chokidar | ts | 21f5a56 | 10/10 | | 0.3s |
| zx | ts | 3b04a6a | 7/10 | **T40** x3 | 3.3s |
| tldextract | py | bf7922f | 10/10 | | 0.2s |
| backoff | py | d82b23c | 10/10 | | 0.1s |
| superagent | js (CommonJS) | d26bf6a | 8/10 | T32, T36 | 0.2s |
| rust-shlex | rust | 653936e | 10/10 | | 23s |

## New findings

| ID | Repro |
|---|---|
| T40 | `fixtures/ts-generic-call-sig-asi`: `callers a.ts:11 setShell` gives "no enclosing function", expected a.ts:9 (`useBash`); `callers a.ts:15 helper` gives the same error, expected a.ts:12. The run warns "1 file has syntax errors". `fixtures/ts-generic-call-sig-semi` is the same file with `;` after the first two call signatures, and both answers are right |

- **T40 medium (whole-file damage when it hits). A generic call signature after another member without a
  semicolon does not parse.** TypeScript allows

  ```ts
  type PipeMethod = {
    (file: string): PromisifiedStream
    <D extends Writable>(dest: D): PromisifiedStream<D>
  }
  ```

  but the parser seems to read `PromisifiedStream\n<D extends Writable>` as one generic type and fails. zx's
  src/core.ts has this twice (the `Shell` interface at :183-184 and `PipeMethod` at :251-254); adding `;` at the
  ends of those lines makes the file parse cleanly. With the error, `callers` of `setShell` (:1012) gives "no
  enclosing function" (it has 3 callers, the `useBash`/`usePwsh`/`usePowerShell` arrows); `callers` of
  `parseDuration` puts the call at :486 inside a block starting at :418 instead of `ProcessPromise.timeout`
  (:482); and `callees` of `nothrow` (src/index.ts:38) answers a node at core.ts:418 instead of
  `ProcessPromise.nothrow` (:467). The entry list also shows `cd` and `resolveDefaults` as `ERROR` nodes. This is
  probably in the tree-sitter TypeScript grammar, so the fix may need a grammar patch or a pre-pass; the
  workflow's own warning is the only sign today.

## Known findings seen again

- **T32.** superagent q8: `callees` of `Request.prototype.request` (src/node/index.js:913) finds all plain
  calls (`withDefaultProtocol`, `preserveDotSegments`, `utils.normalizeHostname`, `hasOwn`, `disposeNodeRequest`)
  but none of the `this.` calls (`this._finalizeQueryString()`, `this.set(...)`, `this.auth(...)`).
- **T36.** superagent q9: `def` of `utils.parseLinks` at src/response-base.js:65 (`const utils = require('./utils')`,
  `exports.parseLinks = (value) => ...`) is empty. `callers` through `utils.cleanHeader(...)` work (q3).

## Cases that worked (no fixture)

- chokidar: test calls on `watcher` from a local `cwatch()` helper and from `chokidar.FSWatcher` find all 10
  `unwatch` and all 5 `getWatched` calls across two test files; `callees` of `add` reports its callbacks.
- zx: tests that import `../build/...` (not built) are left out, which is expected; tests that import
  `../src/...` are found (`formatCmd`, `transformMarkdown`).
- tldextract: calls through `tldextract.suffix_list.find_first_response(...)` and through `cache` parameters
  annotated `DiskCache` are found; `def` through `self._get_tld_extractor(session).suffix_index` follows the
  declared return type.
- backoff: calls inside nested `retry` closures are attributed to them; `def` of `_sync.retry_predicate` and
  `backoff.on_exception` (through the package `__init__`) resolve.
- rust-shlex: calls through the `Deref` newtype (`self.inner.quote`) resolve to the bytes-level method, and
  recursion (`unquoted_ok` calling itself) is reported.
