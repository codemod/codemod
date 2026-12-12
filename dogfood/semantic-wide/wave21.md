# Twenty-first wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip at 09:50Z Dec 12). Logs in `logs-w21/`. Rust deps
fetched before the runs. Specs in `specs/{tomli,pyee,chalk,ajv,arrayvec,ryu}.json`.

**Result: 58 right of 60.** No new findings. The two misses are P31 and T7, both already reported.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| tomli | py | 43a86ad | 10/10 | | 0.2s |
| pyee | py | 3ce201a | 9/10 | P31 | 0.1s |
| chalk | js | 7211001 | 10/10 | | 0.1s |
| ajv | ts | f177fe3 | 9/10 | T7 | 0.2s |
| arrayvec | rust | f1a5753 | 10/10 | | 22s |
| ryu | rust | 75f9e70 | 10/10 | | 31s |

The misses:

- **P31 again.** pyee `callees` of `EventEmitter._call_handlers` (base.py:203) lists only the base `_emit_run`. The
  `self._emit_run(...)` call runs the override in `AsyncIOEventEmitter`, `TrioEventEmitter`, `TwistedEventEmitter`
  and `ExecutorEventEmitter` (4 classes) for every subclass instance. Repro: `fixtures/py-override-self`.
- **T7 again.** ajv `sources` of `baseId` at core.ts:723 gives the parameter (:702) only, not the reassignment
  `baseId = normalizeId(id || baseId)` at :717. Repro: `fixtures/ts-union-method-def/b.ts` (spec `fx-ts-sources-branch`).

Cases that worked and are worth keeping as regression checks (none of these had a fixture before):

- JavaScript `def` through a package.json `imports` map: chalk `import ansiStyles from '#ansi-styles'` resolves to
  `source/vendor/ansi-styles/index.js:259`.
- TypeScript `callers`/`callees` through `fn.call(this, ...)`: ajv `addRule.call(this, kwd)` (3 sites) and the
  constructor's 13 callees, 6 of them `.call(this)`.
- TypeScript `callers` of an overloaded function (ajv `optimizeExpr`, 6 sites) and of a base method called from a
  subclass file (ajv `_addSchema` from jtd.ts).
- Python `callees` through a local that holds one of two functions (tomli `parse_escapes = a if multiline else b`,
  both listed) and through `out.flags.is_(...)` where `out: Output` and `Output.flags = Flags()`.
- Python `def` of a class constant through the class name (tomli `Flags.EXPLICIT_NEST`), unlike P42's `self.` case.
- Rust UFCS trait calls (`ArrayVecImpl::push(self, x)`), trait default methods calling `self.try_push`, re-exports
  under `#[cfg]` (`d2s::DOUBLE_POW5_SPLIT`), and generic `F: Float` calls to both `Sealed` impls (ryu `format`).

Cosmetic (DX notes already listed): chalk callers name a top-level call or an arrow by its source text; Python
labels module-level functions `method` in tomli `callers` of `get_or_create_nest`; JS `refs` omit the declaration.
Spec note: arrayvec q6 first matched the local `let len`; rerun with `nth: 1` hit `self.len()` and gave the trait
declaration (arrayvec_impl.rs:12), right.
