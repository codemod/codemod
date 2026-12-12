# Fiftieth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w50/` (db0 q3 rerun with the
right line in `logs-w50b/`, fixture in `logs-w50fx/`). Specs in
`specs/{cookie-parser,db0,pkg-types,pyproject-hooks,sqlite-utils,getopts}.json`.

**Result: 51 right of 60**, with no new finding. Most misses are T7 again (six of nine, in all three JS/TS repos).
sqlite-utils adds one P30 and two misses from P21: `import sqlite_utils; db = sqlite_utils.Database(path)` leaves
`db` untyped, so method calls on it get no edge. `fixtures/py-pkg-reexport` shows it.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| cookie-parser | js (CJS) | 1f2a3a2 | 7/10 | T7 x3 | 0.1s |
| db0 | ts | 61c6624 | 9/10 | T7 | 0.2s |
| pkg-types | ts | 9be578d | 8/10 | T7 x2 | 0.1s |
| pyproject-hooks | py | 184c9f5 | 10/10 | | 0.2s |
| sqlite-utils | py | 024097b | 7/10 | P21 x2, P30 | 0.7s |
| getopts | rust | a8dba8a | 10/10 | | 9.8s |

## New findings

None.

## Known findings seen again

- **T7 (cookie-parser q6, q7, q9; db0 q8; pkg-types q4, q5).** `var key; var val` then `key = cookies[i]` and
  `val = JSONCookie(obj[key])` in a loop (index.js:105-110): `sources` of `val` gives only the `var`. Same for
  `dec` and `key` in `signedCookies` (index.js:165-173). In db0 `withTracing`, `let tracingChannel` then two
  assignments in `try`/`catch` (tracing.ts:101-109): only the `let`. In pkg-types `readPackage`, `let parsed`
  then four branch assignments (utils.ts:76-90), and in `findFile`, `let root` then `root = 0` (resolve/utils.ts:48,
  :50): only the `let`.
- **P21 (sqlite-utils q3, q4).** `callers` of `Table.count_where` misses `db[table].count_where(...)` (cli.py:3381)
  and `callers` of `Table.populate_fts` misses `db.table(table).populate_fts(column)` (cli.py:849). In both
  `db = sqlite_utils.Database(...)` (cli.py:3341, :845), with `import sqlite_utils` and
  `from .db import Database` in `sqlite_utils/__init__.py`. Repro `fixtures/py-pkg-reexport`: `pkg/__init__.py`
  re-exports `Db` from `pkg/core.py`; in `s.py`, `db = pkg.Db(); db.table(path).fill()` gives no edges (`callees`
  of `via_module` is empty), while `from pkg import Db; db = Db(); db.table(path).fill()` gives both. `def` of
  `pkg.Db` does go to `core.py:1`. q3 would also need P56 (`db[table]` through `Database.__getitem__`).
- **P30 (sqlite-utils q9).** In `Queryable.rows_where`, `sources` of `sql` at db.py:2190 gives only the first
  assignment (:2177) and misses the five `sql += ...` lines (:2179-2189).

## Notes on judging

- getopts q1 and q10: chained builder calls spread over lines (`Options::new()\n.optflag(...)\n.optflag(...)`)
  are reported at the line where the chain starts (tests/mod.rs:564 twice for :566 and :568). All call sites are
  there. Calls in `///` and `//!` doc examples (lib.rs:75, :80, :213, :216) are left out, which is right.
- db0 q3 (`callers` of the local arrow `checkDisposed`) lists `Error.captureStackTrace?.(err, checkDisposed)` as an
  argument edge, as usual.
- pyproject-hooks q10: `subprocess_runner` in `_impl.py:188` is in a docstring and is not listed; right.

## Cases that worked (no fixture)

- pyproject-hooks: `write_json`, `read_json` and `HookMissing` exist with the same name in `_impl.py` and
  `_in_process/_in_process.py`; `callers` and `def` keep the two apart.
- cookie-parser: `module.exports.JSONCookie = JSONCookie` then `cookieParser.JSONCookie(...)` in the tests is
  found (13 callers), as is `cookieParser.signedCookie(...)` (15).
- db0: `callers` of `createDatabase` gives all 57 calls (55 tests, 2 examples). In pkg-types, `callers` of
  `findFile` includes the calls inside object-literal arrows (packagejson/utils.ts:188-191).
- getopts: `callers` of the local trait method `UnicodeWidthStr::width` on `str` (lib.rs:129) finds the five uses,
  two of them on one line (:1272), and `Name::from_str` is told apart from `str::from`.
