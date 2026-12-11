# codemod/semantic wide dogfood on dev/2.2.2-semantic-fixes

Binary: `cargo build --release -p codemod` at **81d2c95** (branch `dev/2.2.2-semantic-fixes`, prints `codemod 2.2.0`).
Run on Dec 11, 2026, Linux, 4 vCPU. 15 repos pinned to a commit: 5 TypeScript, 5 Python (deps installed in a
`.venv` with uv), 5 Rust. Every repo answered 10 point queries across `symbols` (definition, references),
`callGraph` (callers, callees), `entryPoints`, `dataflow` (sources, uses), `crawl`, plus one `join`. Each of the
150 answers was checked by hand against the source (`rg` plus reading the code).

**Result: 123 of 150 answers right, 22 wrong, 5 gaps; 8 of 9 joins right.** Every wrong answer has a one-line repro
below, grouped by language and severity; 20 of the 22 also reproduce in a small fixture under `fixtures/` on 81d2c95.

Severity: **high** = silently wrong on a common pattern, a codemod acting on it would edit or skip the wrong code;
**medium** = wrong on a narrower but real pattern; **low** = rare setup or cosmetic.

## Wrong answers

### Rust

- **R1 high. Default `join` crosses into declarations that don't resolve.** axum `join` from `get($H)` to
  `fn $H` (no `by`): 6,586 edges from 160 matches; 55 of a 60-edge sample go to another file. Example:
  `axum/src/extract/connect_info.rs:318 get(handler)` should join only `connect_info.rs:309`, also got
  `axum/src/extract/ws.rs:1199`, `axum-extra/src/extract/json_deserializer.rs:233`,
  `axum-macros/tests/debug_handler/fail/duplicate_args.rs:4` and every other `fn handler`. `definition` on the
  same `handler` resolves correctly to :309. Cause: the target `fn handler` sits in a `#[cfg(feature)]` module
  or a file outside the module tree (trybuild fixtures), so it doesn't resolve, and the documented fallback
  ("where either doesn't, the text is equal") joins a resolved capture to every unresolved same-named one.
  joins.mdx:74 promises "two files that each register their own `handler` don't get crossed".
  Fixture `rs-join-default`: expected 6 edges, got 10 (a.rs and b.rs `get(handler)` also join `gated.rs:1`, `orphan.rs:2`).
- **R2 high. Call graph and references miss calls written inside `macro_rules!` bodies** (the macro-argument half
  of W1 is fixed; the body half is not).
  - anyhow `callers` of `__private::format_err` (src/lib.rs:684): expected `tests/test_source.rs:29 anyhow!("oh no!")`,
    `tests/test_ensure.rs:480`, got 0.
  - anyhow `callers` of `Error::msg`: got the 5 plain calls, missed the expansions of src/macros.rs:132, 221, 243
    and src/ensure.rs:915.
  - axum `callers` of `Router::into_inner` (axum/src/routing/mod.rs:166): expected 13 (incl. 11 methods using
    `map_inner!`/`tap_inner!`, whose bodies call it at mod.rs:125, 137), got 2 (mod.rs:221, 349).
  - serde_json `callers` of `Deserializer::peek_error` (src/de.rs:248): 70 of 72; missed de.rs:1495
    (`check_recursion!` body) and de.rs:2311 (`deserialize_numeric_key!` body).
  - Fixture `rs-macro-body`: `callers` of `helper` expected `via_macro` and `direct`, got `direct` only;
    `references` miss lib.rs:7 too.

### TypeScript

- **T1 high. `export * from` re-exports are not followed for entry points.** zod: `entryPoints` finds 1 export
  for the whole package (`toZod`, the one `export { … } from`). `string` (packages/zod/src/v4/classic/schemas.ts:619)
  and `_string` (core/api.ts:70) got null, expected `export`. Every barrel in zod is `export * from`. zustand: `entryPoints` = 0 for the same reason (src/index.ts is
  `export * from './vanilla.ts'` and `'./react.ts'`); `create` (src/react.ts:63) and `createJSONStorage`
  (src/middleware/persist.ts:31) got null, expected `export`.
  Fixture `ts-export-star`: `a` (via `export *`) null, `b` (via `export { b } from`) `export lib#b`.
- **T2 high. Package exports map to sources by a fixed folder-name guess; tsconfig `rootDir`/`outDir` is never read.**
  ky: `entryPoints` = 0 for the package; `createInstance` (source/index.ts) and `replaceOption` null, expected
  `export`. package.json points at `./distribution/index.js`, sources are `./source/`. The mapping in
  crates/language-javascript/src/workspace_packages.rs:258 (`source_twin`) only knows
  `dist|lib|build|out|esm|cjs|es|module|types` -> `src/`. Fixture `ts-outdir-ignored`: `rootDir: ./source`,
  `outDir: ./distribution` in tsconfig.json, `k` got null, expected `export lib#k`.
- **T3 medium. Wildcard subpath exports are not expanded.** hono `entryPoints` on `getPath`
  (src/utils/url.ts:109): expected `export hono/utils/url#getPath` from `"./utils/*": "./dist/utils/*.js"`, got null.
  (excalidraw's `./*` works because its condition points at source.) Fixture `ts-dist-wildcard`: `u` null,
  `x` (plain `./x`) found.
- **T4 medium. `definition` of a namespace-import member returns nothing.** zod `definition` of `_safeParse` in
  `core._safeParse` (packages/zod/src/v4/classic/parse.ts:27): expected core/parse.ts:71, got []. Same for `z.string`
  at classic/tests/string.test.ts:6 (`import * as z from "zod/v4"`): expected classic/schemas.ts:619, got [].
  `references` from the declaration do list both sites (asymmetric). Fixture `ts-ns-member`: `m.foo()` def [],
  `foo()` def a.ts:1.
- **T5 medium. Callers of a function returned by a conditional include every call of the result.** zustand
  `callers` of `createImpl` (src/react.ts:53): 104, about 60 are calls of the returned hook, e.g.
  tests/basic.test.tsx:57 `useBoundStore()`, because `create = (s) => s ? createImpl(s) : createImpl`. `callers`
  of `createStoreImpl` (src/vanilla.ts) also lists `callback` edges that aren't calls of it:
  tests/devtools.test.tsx:473 `vi.spyOn(api, 'setState')`, src/react.ts:58 `Object.assign(useBoundStore, api)`,
  tests/middlewareTypes.test.tsx:84 `expect(testSubtyping)`. Fixture `ts-cond-return`: `callers` of `impl`
  expected a.ts:5 only, also got a.ts:8 `useThing()` and a.ts:17 `Object.assign(useThing, api)` as callback.

### Python

- **P1 high. In a `src/` layout, references from the declaration miss every absolute-import user** (flat layouts
  are fine: httpx, rich, fastapi-template all right).
  - requests `references` of `get_netrc_auth` (src/requests/utils.py:231): missed tests/test_utils.py:26, 162, 170,
    180 and tests/test_requests.py:688, 695, 716. `definition` from tests/test_utils.py:162 does resolve to utils.py:231.
  - requests `references` from tests/test_utils.py:162: got 162, 170, 180; missed the import at :26 and the declaration.
  - requests `definition` of `get_netrc_auth` in `requests.sessions.get_netrc_auth` (tests/test_requests.py:688): got [], expected utils.py:231.
  - flask `references` of `current_app` (src/flask/globals.py:44): 45 relative-import users only; missed
    src/flask/__init__.py:9 (`from .globals import current_app as current_app`), examples/tutorial/flaskr/db.py:5, 16, 37,
    tests/test_cli.py:17 and the `flask.current_app` uses in tests.
  - Fixture `py-src-layout`: refs of `helper` (src/pkg/util.py:1) miss tests/test_util.py:2, 6, 7; refs from
    tests/test_util.py:6 give only :6; `definition` of `pkg.util.helper` (:7) gives [], expected util.py:1.
- **P2 high. `dataflow.sources` drops a reassignment inside an `if`.** requests `sources` of `verify` at
  src/requests/sessions.py:865: expected the parameter (:836) and the reassignment (:856-860), got the parameter only.
  rich `sources` of `width` at rich/console.py:688: expected parameter (:627) and `width = int(columns) - …` (:681,
  inside `if width is None:`), got the parameter only. Fixture `py-cond-reassign`: sources of `x` at app.py:8
  expected app.py:5 and app.py:7, got app.py:5.
- **P3 medium. Calls through a typed proxy object are not callers.** flask `callers` of `Flask.url_for`
  (src/flask/app.py): got the jinja callback at app.py:493, missed src/flask/helpers.py:244
  `current_app.url_for(...)`. `callers` of `Flask.make_response` missed helpers.py:197
  `current_app.make_response(args)`. `current_app` is `FlaskProxy` (subclass of `ProxyMixin[Flask], Flask`) in
  globals.py. Repo-only repro.
- **P4 low. Flask routes are not `http` entry points when Flask itself is in the workspace.** flask repo:
  `entryPoints` has 0 `http` (examples/tutorial/flaskr/blog.py:16 `@bp.route("/")`, __init__.py:26
  `@app.route("/hello")`, tests). The same app with Flask installed from PyPI, or editable from the flask repo,
  gets both routes. Fixture `py-flask-firstparty` (a stub `flask` package in src/): 0 entries; fixture
  `py-flask-routes` (needs `uv venv && uv pip install flask`): `GET /` and `POST /login`.

## Gaps (not wrong by the docs, but a codemod would trip on them)

- **Python library public API has no `export` entry points.** requests `api.get`, `sessions.session`, flask
  `helpers.url_for`, httpx `_api.get` all null; only `main`, `script`, `cli`, `task` kinds exist for a library. A
  dead-code codemod on a Python library sees its whole public API as unreached.
- **Rust function passed as a value into a constructor is not a callback caller.** just `callers` of `env_var`
  (src/function.rs) = 0; its only use is `"env_var" => ValueUnary(env_var)` at function.rs:88. In fd, the same
  value use inside `.map(sanitize_for_term)` and `.or_else(default_path_separator)` is reported, so only the
  enum-constructor argument is missed.

## Performance

| Repo | Lang | Commit | Wall | Queries | Entry points | Join | Entries |
|---|---|---|---|---|---|---|---|
| requests | py | 76dfda3 | 0.32s | 0.19s | 0.05s | 146 edges, 53ms | 1 |
| flask | py | 49943b5 | 0.45s | 0.18s | 0.06s | 9, 155ms | 18 |
| httpx | py | e347fb5 | 0.39s | 0.22s | 0.07s | 72, 84ms | 2 |
| rich | py | 3a109cc | 0.80s | 0.35s | 0.18s | 64, 251ms | 63 |
| full-stack-fastapi-template (backend/) | py | a79cf1c | 0.29s | 0.16s | 0.03s | 8, 74ms | 27 |
| hono | ts | 292f746 | 1.9s | 0.80s | 0.60s | 132, 493ms | 166 |
| zod | ts | 9758cb6 | 17.7s | 17.4s | 0.26s | - | 1 |
| ky | ts | 1feef4d | 0.42s | 0.32s | 0.08s | - | 0 |
| zustand | ts | e76346b | 0.32s | 0.19s | 0.04s | 21, 59ms | 0 |
| excalidraw | tsx | 1a5b7f4 | 3.6s | 1.6s | 0.54s | 170, 1.4s | 1239 |
| fd | rs | 5c8c805 | 40.3s | 19.1s | 21.0s | - | 200 |
| anyhow | rs | d31ea48 | 25.6s | 11.8s | 13.8s | - | 151 |
| just | rs | c03e634 | 62.4s | 27.0s | 35.2s | - | 2166 |
| axum | rs | 7b4c83c | 90.4s | 28.8s | 42.3s | 6586, 16.4s | 867 |
| serde_json | rs | fb0e084 | 39.4s | 17.5s | 21.8s | - | 684 |

TS repos ran without `node_modules`. Python and TypeScript stay under 4s except zod.

- **PF1 high. TS `callers` rebuilds its index per file.** zod `callers` of `string` (classic/schemas.ts:619) 17.0s;
  a second `callers` query in the same file 3ms; the next one in another file (core/api.ts:70) 16.6s again. So a
  `forEachFile` codemod that asks `callers` in N files pays ~17s N times on zod. Repo-only repro.
- **PF2 (earlier P1, still there). Each Rust step pays its own rust-analyzer load**, 12-21s on these repos, landing
  on the first query of the step (fd: q1 17.0s, q6 12.3s; axum first `callers` 26s). Two steps (queries, entry
  points) mean two loads.

## DX notes

- TS `references` omit the declaration; Python includes it (earlier D2, now seen for TS too: hono `getPath`).
- A top-level call site reports the call itself as the caller node (zod `method z.string() @bench/compile-matrix.ts:21`),
  not the module, so grouping callers by function needs a special case.
- Python `main` kind is noisy for libraries with demo blocks: rich has 63 functions flagged `main` because about 30
  modules end in `if __name__ == "__main__":`. Working as designed.

## Earlier findings on this branch

Prior repros from `semantic-dogfood-py-rs` (Dec 10 on 73f11af, rerun on 2.2.1) rerun with 81d2c95:

| Finding | Status on 81d2c95 | Evidence |
|---|---|---|
| W1 Rust call graph misses calls in macros | **Half fixed.** Calls inside macro arguments now found (rs-macro-calls `detail` callers now `run` and `plain`; serde_json `tri!(to_vec(value))` found). Calls inside `macro_rules!` bodies still missed (`enabled` callers []; R2 above). | rs-macro-calls, R2 |
| W2 Rust refs miss `use … as` | **Fixed.** rs-refs-alias now lists `deliver`, `d` and their uses. | rs-refs-alias |
| W3 FastAPI `APIRouter` subclass routes | **Fixed.** `on_user` now `http GET /b`. | py-fastapi-subclass-router |
| W4 Rust `pub use` re-export entry points | **Fixed.** `unescape` now `export macrocalls::unescape`. | rs-macro-calls |
| W5 `join` anchor for Rust | **Fixed.** `function_item@5 -> token`. | rs-join-anchor |
| W6 Rust dataflow misses `{raw}` captures | Still reproduces (only line 3). | rs-dataflow-format-capture |
| W7 Python `typeOf` gives the enclosing signature | Still reproduces (`11:email` = `(self, **options -> str`). | py-types-odd |
| W8 Python `typeOf` gives `Never` in reachable code | Still reproduces (lines 21, 22, 33). | py-types-odd |
| W9 Rust `typeOf` gives `{unknown}`, `()` | Still reproduces. | rs-types-cfg |
| W10 outside-workspace definitions | Still reproduces (`auth_login` `kind: local`, node is the `aliased_import`; `td` defs []). | py-import-unresolved |
| N1 Python `typeOf` ignores the annotation | Still reproduces (`pet` = `Dog`, `name` = null / `MappedColumn[Any]`). | py-types-declared |
| P1 Rust rust-analyzer load per run | Still there (PF2). | timings above |
| P2 10,000-step crawl limit | Not rerun (mealie not in this set). | |
| D1 data-flow noise | Not rerun. | |
| D2 refs omit the declaration in Rust | Still (rs-refs-alias lists `lib.rs:2:15 send_mail`, the `pub use`, not mail.rs). Also TS. | rs-refs-alias, hono |
| D3 Python import refs land on `dotted_name` | Still (`app/views.py:1:22 dotted_name timedelta`). | py-import-unresolved |
| D4 standalone `workflow.ts` hint names `workflow upgrade` | Still. The run also prints "From 2.3, packages without an engine marker run on the latest engine". | dx-standalone-workflow |
| D5 "Experimental: symbols(lang).definition" on join-only runs | Still. | dx-standalone-workflow |
| G1 docs say `npx codemod@next` | **Fixed** (no `codemod@next` left under docs/community/jssg/semantic). | `rg` |
| G2 overview.mdx says ruff | Still (overview.mdx:82). | |
| G3 no Rust macro notes in call-graph/data-flow docs | Still. | |
| G4 entry-points.mdx mostly JS | Partly: Python `decorators` rule documented; kinds per language still not listed. | |
| G5 Python/Rust specifics for stdlib defs, refs incl. declaration | Still. | |
| G6 `anchor: "function"` node kinds per language | Still not listed (W5 itself fixed). | |
| G7 docs say installed packages are not looked into | Still (overview.mdx:322). | |

## Rerun

```sh
# from this folder; CODEMOD_BIN defaults to `codemod` on PATH
export CODEMOD_BIN=/path/to/codemod/target/release/codemod
./run.sh fixtures/rs-join-default specs/fx-rs-join-default.json   # writes logs/fx-rs-join-default.log
python3 show.py logs/fx-rs-join-default.log
grep '^J ' logs/fx-rs-join-default.log                            # join edges
# fixtures/py-flask-routes is the control for P4: needs `uv venv && uv pip install flask` in it first
```

| Fixture | Finding | Expected | Got on 81d2c95 |
|---|---|---|---|
| rs-join-default | R1 | 6 join edges, each `get(f)` to its own `f` | 10: a.rs:8 and b.rs:8 also join gated.rs:1 and orphan.rs:2 |
| rs-macro-body | R2 | callers of `helper`: `via_macro`, `direct` | `direct` |
| ts-export-star | T1 | `a` and `b` both `export` | `a` null |
| ts-outdir-ignored | T2 | `k` `export lib#k` | null, 0 entries |
| ts-dist-wildcard | T3 | `u` an `export` entry | null (`x` found) |
| ts-ns-member | T4 | def of `foo` in `m.foo()` = a.ts:1 | [] |
| ts-cond-return | T5 | callers of `impl` = a.ts:5 | also a.ts:8 `useThing()`, a.ts:17 callback |
| py-src-layout | P1 | refs of `helper` include tests/test_util.py:2, 6, 7; def at :7 = util.py:1 | none of the test uses; def [] |
| py-cond-reassign | P2 | sources of `x` at :8 = :5, :7 | :5 |
| py-flask-firstparty | P4 | `index` `http GET /` | null, 0 entries |
| py-flask-routes | P4 control | both routes `http` | both `http` |

`probe/` is the workflow (engine 2.2) that answers the point queries in a spec. `specs/<repo>.json` are the exact
queries used on each repo, `logs/` the raw answers, `notes/` the hand-check per repo. Real-repo specs expect the
repo checked out at the commit in the table (`./run.sh <checkout> specs/<repo>.json`); for Python, a `.venv` in the
target root made with `uv venv && uv sync` (or `uv pip install -e .`). full-stack-fastapi-template runs on `backend/`.
