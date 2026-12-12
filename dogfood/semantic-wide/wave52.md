# Fifty-second wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w52/` (http-errors q8 rerun with the
right line in `logs-w52b/`). Specs in `specs/{http-errors,ipx,giget,databases,svcs,unicode-bidi}.json`.

**Result: 60 right of 60**, the third clean wave after 40 and 42. No new finding. One caveat on the mix: only two of the 60 are
`sources` queries (http-errors `name`, svcs `rs`), and the JS/TS one is a `var` with no reassignment, so T7 was not
exercised this time. The other 58 are `callers`, `callees` and `def`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| http-errors | js (CJS) | 814207e | 10/10 | | 0.1s |
| ipx | ts | c573e7f | 10/10 | | 0.1s |
| giget | ts | 6c7b1ab | 10/10 | | 0.1s |
| databases (encode) | py | ae3fb16 | 10/10 | | 0.3s |
| svcs | py | 39bafc7 | 10/10 | | 0.2s |
| unicode-bidi | rust | 9a8c7b0 | 10/10 | | 18s |

## New findings

None.

## Notes on judging

- databases q6 (`callees` of `Database.connect`) leaves out `self._backend.connect()` (core.py:112). `_backend` is
  `backend_cls(...)`, where `backend_cls = import_from_string(...)` is untyped and only an `assert issubclass(...)`
  says it is a `DatabaseBackend`. Not required, like other untyped receivers.
- databases q1 and q8 list the `@staticmethod` decorator edge, as usual.
- svcs q3 and q6 leave out the test calls on the `registry` and `container` pytest fixtures (untyped parameters).
  svcs q8 (`sources` of `rs` at core.py:830) also lists :818, which returns before :830; an imprecise extra.
- ipx q7 (`callers` of `parseIPXURL`) also lists `parseURL(event.req.url)` (server.ts:161), where
  `const parseURL = opts.parseURL || parseIPXURL`; fair. ipx q6 finds 16 calls, including the
  `getEnv<T>(...)` calls a plain grep for `getEnv(` misses.
- giget q7 (`callees` of `_cloneAndTar`) sends `status.update(...)` and `status.done()` to both object literals
  `_createStatus` can return (git.ts:257 and :268), which is right for a union.
- http-errors q2 (`callers` of `createError`) has all 31 test calls, the `Error.captureStackTrace(err, createError)`
  argument edge and a module-level `Object.keys(createError)` in scripts/.

## Cases that worked (no fixture)

- svcs: `callers` of `_takes_container` and `_full_name` find the test calls written as
  `svcs._core._takes_container(...)` through `import svcs`, a module-attribute chain that P21 misses in other
  shapes.
- databases: `callers` of `Transaction.start` finds `transaction.start()` in a test where
  `async with Database(url) as database:` then `transaction = database.transaction()`, so the type flows through
  `__aenter__ -> "Database"` and a string return annotation. `callers` of `DatabaseURL.replace` gets all 15 calls
  and none of the `str.replace` calls in the backends.
- unicode-bidi: `callers` of `compute_initial_info`, `para_direction` and `visual_runs_for_line` include the calls in
  utf16.rs, which imports them with `use crate::{...}`, and leave out the names inside `flame::start("...")` strings.
  `callers` of `prepare::removed_by_x9` include the function passed by name in the tests (prepare.rs:529, :532).
- giget: `callers` of `_gitSpawn` are the two arrow constants `gitExec`/`gitExecIn`, and `callees` of `_cloneAndTar`
  goes through those constants to the calls.
- http-errors: `callees` of the `forEachCode` callback in `populateConstructorExports` is exact.
