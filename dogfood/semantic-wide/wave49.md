# Forty-ninth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w49/` (antfu-utils q4 rerun with the
right line in `logs-w49b/`, fixtures in `logs-w49fx*/`). Specs in
`specs/{untyped,antfu-utils,compression,pypa-build,pydantic-settings,unicode-width}.json`.

**Result: 47 right of 60**, with one new Python finding that matters a lot for one kind of repo. **P57**: Python
files under a folder named `build/` or `dist/` are left out of `callers`, so a package that lives in `src/build/`
(pypa/build itself) gets almost no callers. The other misses are known: T7 in all three JS/TS repos, P9, P50 and
P52 in pydantic-settings.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| untyped | ts | 8823284 | 9/10 | T7 | 0.1s |
| antfu-utils | ts | 91f8cf7 | 9/10 | T7 | 0.1s |
| compression | js (CJS) | 0f97074 | 8/10 | T7 x2 | 0.1s |
| pypa-build | py | acd4701 | 4/10 | P57 x6 | 0.2s |
| pydantic-settings | py | d70bba1 | 7/10 | P9, P52, P50 | 0.6s |
| unicode-width | rust | f8c8b20 | 10/10 | | 11s |

## New findings

| ID | Repro |
|---|---|
| P57 | `fixtures/dir-skip`: six packages `build/`, `dist/`, `target/`, `out/`, `vendor/`, `lib/`, each with `m.py` holding `def f_X(): ...` and `def g_X(): return f_X()`, and `s.py` calling all six. `callers` of `f_build` and `f_dist` lists only the call in `s.py` and misses `g_build`/`g_dist` in the same file; the other four list both. `def` and `callees` (from `s.py`) still reach `build/m.py` and `dist/m.py`. The same layout in TypeScript (`fixtures/dir-skip-ts`) is fine. |

- **P57** is high for the repos it hits. Call sites in any Python file under a `build/` or `dist/` folder are never
  indexed for `callers`, at any depth. pypa/build keeps its whole package in `src/build/`, so `callers` of
  `ProjectBuilder._call_backend`, `prepare`, `_handle_backend`, `from_isolated_env` and
  `DefaultIsolatedEnv.install` are all empty, and `callers` of `_find_executable_and_scripts` finds the two test
  calls but not `env.py:377` and `:474`. Test files that use `build.ProjectBuilder(...)` lose their calls too,
  since `build/__init__.py` is never read for re-exports. It is not the repo's `.gitignore` (it only ignores
  `build/lib/` and un-ignores `src/build`), so it looks like a fixed folder list in the Python caller walk.

## Known findings seen again

- **T7 (untyped q5, antfu-utils q6, compression q5, q6).** `let type: string` then three `type = ...` branches
  (dts.ts:121-127): `sources` of `type` at :129 is only the `let`. Same for `let batch` and its two `batch = ...`
  in `PInstance.promise` (p.ts:19-27), `var method = negotiator.encoding(...)` then `method = enforceEncoding`
  (index.js:212, :216), and `var threshold = bytes.parse(...)` then `threshold = 1024` (index.js:74, :78).
- **P9 and P55 (pydantic-settings q1).** `callees` of `BaseSettings._settings_build_values` leaves out
  `source._set_current_state(state)` and `source._set_settings_sources_data(states)`, where
  `for source in sources` runs over `sources: tuple[PydanticBaseSettingsSource, ...]` and the calls sit under
  `isinstance(source, PydanticBaseSettingsSource)`. `fixtures/py-loop-try` shows the loop variable has no type for
  `tuple[S, ...]` or `list[S]`, with or without the `isinstance`.
- **P52 (pydantic-settings q6).** In `PydanticBaseEnvSettingsSource.__call__`, `sources` of `field_value` at
  base.py:751 gives :725, :741 and :743 and misses `field_value = self.prepare_field_value(...)` (:732), the
  assignment inside the second `try`. `fixtures/py-loop-try` `sources_try` repeats it: with two `try` blocks that
  each assign `x`, the second assignment is dropped and the dead first one is kept.
- **P50 (pydantic-settings q8).** `callers` of `_settings_build_values` misses
  `__pydantic_self__.__class__._settings_build_values(...)` in `__init__` (main.py:293). It does find
  `base_settings_cls._settings_build_values(...)` (:939, `type[BaseSettings]`) and the subclass call in the tests.
  The fixture shows `self.__class__.k()` is missed as well.

## Notes on judging

- compression q1 and q10 list `_on.call(res, ...)` as a call to the replacement `res.on` (:142) and
  `_end.call(this, ...)` as a call from `end` to itself (:115), though `_on` and `_end` hold the original
  `res.on`/`res.end` saved before the replacement. Counted as imprecise extras, not wrong answers.
- compression q1 resolves `filter(req, res)`, where `var filter = opts.filter || shouldCompress`, to
  `shouldCompress`; fair.
- antfu-utils q8 (`callees` of `deepMerge`) leaves out the recursive `deepMerge(target[key], source[key])` at
  object.ts:101 because it sits inside the `forEach` callback, which is that callback's call.
- pydantic-settings q8 also lists the `@classmethod` decorator edge, as usual.

## Cases that worked (no fixture)

- unicode-width: `callers` of `UnicodeWidthChar::width` (for `char`) and of `UnicodeWidthStr::width` (for `str`)
  split all 300 test and bench calls correctly, including calls written inside the `assert_width!` macro in the
  tests and `c.width()` next to `s.width()` on the same line (tests.rs:240). `def` of `lookup_width`, re-exported
  with `pub(crate) use gen::lookup_width` from a module loaded through `#[path = "gen/lookup.rs"]`, goes to the
  right file.
- antfu-utils: `callers` of `p` finds all seven calls through `import { p as P } from './p'`, and `callers` of
  `PInstance.map` includes `p.map(...).map(...)`, where the second receiver is the return type of the first.
- untyped q1 and q10: `callees` of `_resolveSchema` lists `node.$resolve(...)` and the call inside its callback;
  `callers` of `resolveSchema` finds the loader call and all 17 test calls.
- pypa-build q7: `sources` of `outdir` right after `outdir = os.path.abspath(outdir)` gives that line only, which
  is right.
