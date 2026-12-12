# Thirty-first wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w31/`. Two questions were rerun
because the first probe landed outside a function: xmltodict q10 on `__init__` instead of the class name
(`logs-w31b/`, spec `specs/xmltodict-b.json`), and unctx q5 on the `tryUse` arrow at src/index.ts:127 instead of
the interface member (`logs-w31c/`, spec `specs/unctx-b.json`). Extra unctx probes are in `logs-w31d/`
(`specs/unctx-c.json`), and the fixture run is in `logs-w31fx/`. Specs in
`specs/{node-fetch,c12,xmltodict,Box,rust-glob,unctx}.json`.

**Result: 60 right of 60** on the counted questions. Two extra probes on unctx found one new finding, **T38**:
when a function's declared return type is an interface, `def` and `refs` of that interface's members come back
empty, though `callers` of the implementing arrow finds every call.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| node-fetch | js (ESM) | 8b3320d | 10/10 | | 0.2s |
| c12 | ts | 43fe2fa | 10/10 | | 0.1s |
| xmltodict | py | 78383af | 10/10 | | 0.2s |
| Box | py | faddb38 | 10/10 | | 0.3s |
| rust-glob | rust | 057cef2 | 10/10 | | 20s |
| unctx | ts | 6586739 | 10/10 | | 0.1s |

## New findings

| ID | Repro |
|---|---|
| T38 | `fixtures/ts-iface-prop-refs`: `def main.ts:5 tryUse` (`c.tryUse()` where `make(): Ctx`) is empty, expected ctx.ts:2 or ctx.ts:8; `refs ctx.ts:2 tryUse` is 0, expected main.ts:5 |

Same fixture, to show the edges: the method form `get()` behaves the same (`def main.ts:6 get` empty, `refs ctx.ts:3
get` 0), and `refs` on the object-literal property at ctx.ts:8 is 0 too. Without the declared return type
(`makePlain()`), `def main.ts:8 tryUse` gives ctx.ts:19 and `refs ctx.ts:19 tryUse` gives main.ts:8, so the
interface annotation is what breaks it. `callers` of both the arrow (ctx.ts:8) and `get` (ctx.ts:11) find their
calls in main.ts, so call resolution follows the interface and `def`/`refs` don't.

In unctx this is the main API: every `useX()` returned by `createContext()` is typed `UseContext<T>`, so `def`
of `ctx.use()`, `ctx.tryUse()`, `ctx.set()` and friends is empty, and `refs` of those members is 0 against 13
real calls of `tryUse` alone.

## Known findings seen again

None.

## Cases that worked (no fixture)

- c12: two functions named `interpolate` (an outer one and one nested inside another) and two `tryResolve`
  functions were told apart correctly for callers and def.
- Box: `.pyi` stubs next to the modules didn't confuse callers; calls through a module alias
  (`converters._exists`, `converters._from_yaml`) were found; `from_file` and `converters._to_json` were told apart.
- xmltodict: callers of `_DictSAXHandler.__init__` gives the construction at xmltodict.py:364.
- rust-glob: functions duplicated under `#[cfg]` didn't double up; callees of `fill_todo` include `as_str`,
  `from_path` and `matches_with`.
- unctx: callers of the outer `restore` (src/index.ts:240) gives line 248 and skips the loop variable's call at 242,
  and also follows `const [__temp, __restore] = executeAsync(...)` into the test that calls `__restore()`. callers
  of `createContext` gives all 22 call sites, including `create<...>()` after
  `const { createContext: create } = await import(...)`. callers of the interface-typed `tryUse` arrow gives all 13
  `context.tryUse()` calls in the tests.
