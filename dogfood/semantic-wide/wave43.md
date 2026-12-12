# Forty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w43/`; fixture runs in
`logs-w43fx/`. Specs in `specs/{mime,html-entities,negotiator,docopt,cachelib,lscolors}.json`.

**Result: 54 right of 60**, with one new finding, **T42**: in JavaScript and TypeScript, a module whose
default export is an expression (`export default new Mime(...)._freeze()`, even `export default new C()`)
gives the importer's binding no type, so method calls on it have no edges. That costs mime 3 answers. The
other 3 misses are known: T31 twice and T32 once, all in negotiator.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| mime | ts | ddc25d2 | 7/10 | **T42** x3 | 0.1s |
| html-entities | ts | 9ee63a1 | 10/10 | | 0.1s |
| negotiator | js (CJS) | 14b0a7b | 7/10 | T31 x2, T32 | 0.1s |
| docopt | py | 8fea867 | 10/10 | | 0.2s |
| cachelib | py | e40b2e3 | 10/10 | | 0.2s |
| lscolors | rust | d080abd | 10/10 | | 21s |

## New findings

| ID | Repro |
|---|---|
| T42 | `fixtures/ts-default-export-expr` (use.ts): `def use.ts:7 get` (`a.get`, where a.ts is `export default new C().freeze()`), `def use.ts:10 get` (b.ts: `export default new C()`) and `def use.ts:13 get` (c.ts: `export default new C().freezeTyped()`, return type `this`) are empty, expected C.ts:2; `callers C.ts:2 get` misses all three. The same object through `export const named = new C()` or `const inst = new C(); export default inst` works (:21, :24), and so does a local `new C().freeze()` (:17). `fixtures/js-default-export-expr` shows the same in plain JavaScript. |

- **T42 medium. A default export that is an expression has no type on the import side.** mime q1 and q2:
  `callers` of `Mime#getType` (src/Mime.ts:73) and `Mime#getExtension` (:94) are 0, expected
  src/mime_cli.ts:80 and :71 (`mime.getType(file)`, `mime.getExtension(mimeType)`), where `mime` is the
  default import of src/index.ts, `export default new Mime(standardTypes, otherTypes)._freeze()`. q5:
  `def` of `getType` at mime_cli.ts:80 is empty. `export default <expression>` is the usual way to ship a
  ready-made instance (mime, axios-style clients, loggers), so every method call on such an import is missed.

## Known findings seen again

- **T31 x2 (negotiator q7, q8).** `def` of `preferredCharsets` at index.js:44 stops at
  `var preferredCharsets = require('./lib/charset')` (index.js:11), expected lib/charset.js:98. `def` of
  `parseAcceptHeader` at lib/mediaType.js:28 stops at its `require('./accept')` (:12), expected
  lib/accept.js:23. `callers` across the same requires works (q1, q5).
- **T32 (negotiator q10).** `callers` of `Negotiator.prototype.charsets` (index.js:43) is 0, expected
  index.js:39 (`this.charsets(available)` inside `Negotiator.prototype.charset`).

## Notes on judging

- mime: the tests import `../dist/src/...`, which is not built, so test call sites are not required.
- docopt q8: `child.fix_identities(uniq)` (docopt.py:55) is on an element of the untyped `self.children`
  list, so it is not required.
- cachelib q5: the test call `cache._get_filename(k)` is on a pytest fixture with no annotation; not required.
- prettytable-style decorator lines (`@staticmethod` in cachelib q4) are accepted callback edges.

## Cases that worked (no fixture)

- cachelib q8: `callers` of `BaseCache._normalize_timeout` lists the explicit `BaseCache._normalize_timeout(self, ...)`
  calls and `self._normalize_timeout(...)` in subclasses that don't override it (dynamodb, mongodb, uwsgi,
  googlecloudstorage), and leaves out `self._normalize_timeout` in FileSystemCache, MemcachedCache and
  RedisCache, which override it. q9: `def` of that explicit call lands on base.py:66.
- html-entities q2, q9: `import {encode} from '../src'` (a directory import) resolves to src/index.ts.
- html-entities q8: `refs` of `namedReferences` across the module, index.ts and the test import.
- negotiator q1: `callers` of `parseAccept` includes the call through the renamed `parseAcceptHeader` require.
- lscolors q6: `callers` of the trait method `Colorable::metadata` finds `file.metadata()` on a generic
  `F: Colorable`; q7 `callees` of `style_for` lists both `file_name` impls (DirEntry and the local
  `PathWithMetadata`).
- docopt q6: `callees` of `parse_expr` lists the `Required(...)`/`Either(...)` constructors.
