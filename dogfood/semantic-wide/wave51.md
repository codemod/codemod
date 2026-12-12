# Fifty-first wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w51/` (extra rustc-hash `def` checks in
`logs-w51b/`, fixture in `logs-w51fx/`). Specs in
`specs/{session,jiti,p-map,quart,wheel,rustc-hash}.json`, plus `specs/rustc-hash-def.json`.

**Result: 55 right of 60**, with one new Python finding. **P58**: after a bare
annotation `result: T`, the next plain assignment `result = f()` is dropped from `sources`, and the annotation, which
binds nothing, is given instead. The other misses are known: T7 in all three JS/TS repos and R13 in rustc-hash.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| session (express-session) | js (CJS) | 30e5f8a | 9/10 | T7 | 0.2s |
| jiti | ts | fd3bb28 | 9/10 | T7 | 0.1s |
| p-map | js (ESM) | 0efc93a | 9/10 | T7 | 0.2s |
| quart | py | 29d339c | 9/10 | P58 + P2 | 0.3s |
| wheel | py | f5ccd6d | 10/10 | | 0.2s |
| rustc-hash | rust | 0aa2672 | 9/10 | R13 | 16s |

## New findings

| ID | Repro |
|---|---|
| P58 | `fixtures/py-try-sources`, `ann_only`: `result: int \| None` (s.py:44), `result = pre()` (:45), `return result` (:46). `sources` of `result` at :46 gives only :44 and misses :45. |

- **P58** is medium. It is related to P32 (a bare annotation is listed as a source) but worse: here the real
  assignment that follows the annotation is lost, so the answer has no value-producing source at all. quart writes
  this pattern in `full_dispatch_request` and `full_dispatch_websocket` (`result: ResponseReturnValue | ... | None`
  then `result = await self.preprocess_request(ctx)`), and typed Python code often declares a variable this way
  before a `try`.

## Known findings seen again

- **T7 (session q6, jiti q8, p-map q8).** `var raw; var val;` then six `val = ...` in `getcookie`
  (index.js:587-632): `sources` of `val` at the `return val` (:640) is only the `var`. In jiti `jitiResolve`,
  `let parentURL = ...` then `parentURL = join(...)` (resolve.ts:46, :48): `sources` at :60 is only :46. In p-map,
  `let nextItem;` then `nextItem = await pull();` inside `try` (index.js:180, :182): only :180.
- **P58 and P2 (quart q3).** In `Quart.full_dispatch_request`, `sources` of `result` at the `return` (app.py:1511)
  gives the bare annotation (:1505) and `result = await self.dispatch_request(ctx)` (:1508). It misses
  `result = await self.preprocess_request(ctx)` (:1506, P58) and `result = await self.handle_user_exception(...)` in
  the `except` (:1510, P2). `fixtures/py-try-sources` splits them: `plain` and `no_if` (no annotation) keep the `try`
  assignments and drop only the `except` one (P2); `ann_only` (no `try`) drops the assignment after the annotation
  (P58); `annotated` reproduces quart exactly.
- **R13 (rustc-hash q9).** `def` of `with_seed` in `FxHasher::with_seed(self.seed)` (random_state.rs:50) is empty.
  `random_state.rs` is behind `#[cfg(feature = "rand")]`, which is off by default and pulls an optional dependency.
  `callers` of `FxHasher::with_seed` does list that call, and `def` of the same call in `seeded_state.rs:37` (default
  feature) goes to lib.rs:85, as do `def` of `with_seed`, `hash_bytes` and `write_u64` elsewhere
  (`logs-w51b/`). `def` of `FxHasher` on that line is empty too.

## Notes on judging

- rustc-hash q1 (`callers` of `FxHasher::add_to_hash`) gives 7 of 10 calls; the other 3 (lib.rs:128, :135, :138) sit
  under `#[cfg(target_pointer_width = "32")]`, which is off on this 64-bit machine. Counted right, as before for
  target cfg variants.
- quart q2 (`callees` of `full_dispatch_request`) lists `self.ensure_async` passed as `_sync_wrapper=` as an argument
  edge to the first `ensure_async` overload (app.py:1149), as usual. q4 lists the `@cache` decorator edge.
- jiti q10 (`def` of `getCache` at a call site) labels the right location `kind=external`; cosmetic.
- p-map q6 (`callers` of `trySpawn`) leaves out index.js:469, which is inside a comment; right.

## Cases that worked (no fixture)

- wheel: `callers` of `WheelFile.write_files` finds all 4 calls through `with WheelFile(...) as wf:`, where the type
  comes from `ZipFile.__enter__` returning `Self`. `callers` of `_metadata.safe_name` keeps apart the second
  `safe_name` defined in `_bdist_wheel.py`. `callees` of `convert` dispatches `source.generate_contents()` on a
  `source: ConvertSource` annotation to all three overrides and the abstract method, and follows
  `EggDirectorySource(path)` to the inherited `EggFileSource.__init__`.
- session: `callers` of `getSession` finds the three `getSession.call(this, sessionId)` calls in memory.js.
- p-map: `callers` of the local arrow `settleIfFinished` and of the nested `function trySpawn` inside an async
  generator are exact, and `callers` of `pMapSettled` gets all 38 test.js calls and the 21 in `index.test-d.ts`.
- quart: `callers` of `Quart.handle_request` gives `self.app.handle_request(...)` (asgi.py:104, `self.app: Quart`)
  and the two test calls, and leaves out `self.handle_request(...)` at asgi.py:56, which is
  `ASGIHTTPConnection.handle_request`.
- rustc-hash: `callers` of `FxHasher::with_seed` and of `FxSeededState::with_seed` keep the two apart, and `callers`
  of `build_hasher` on `FxSeededState` finds both calls on each `assert_eq!` line.
