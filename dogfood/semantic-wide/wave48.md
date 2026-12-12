# Forty-eighth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w48/` (fixtures in
`logs-w48fx*/`). Specs in `specs/{cookie-es,cookies,tinybench,iniconfig,multidict,bytemuck}.json`.

**Result: 46 right of 60**, with one new Python finding (P56: `x[k]` does not take the return type of
`__getitem__`) and a wider P21 (a call through a module imported with `from . import m` has no edge). Most misses
are known: T32 in the old-style JavaScript of cookies, T14 and T7 in tinybench, P51 and P6 in multidict.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| cookie-es | ts | f89ede8 | 9/10 | T7 | 0.1s |
| cookies | js (CJS) | 6e35de1 | 6/10 | T32 x3, T7 | 0.1s |
| tinybench | ts | a81d335 | 7/10 | T14 x2, T7 | 0.3s |
| iniconfig | py | 9ca67e3 | 7/10 | P21, P56, P53 | 0.1s |
| multidict | py | c2f7384 | 7/10 | P51 x2, P6 | 0.4s |
| bytemuck | rust | ea36161 | 10/10 | | 17s |

## New findings

| ID | Repro |
|---|---|
| P56 | `fixtures/py-modattr-sub/s.py`: `class C: def __getitem__(self, k: str) -> W`, then `c = C(); c["x"].lineof()` and `w = c["y"]; w.lineof()`: neither is a caller of `W.lineof` and `callees` of `use` leaves both out. The control `c.get("x").lineof()` with `def get(self, k: str) -> W` is found. |

- **P56** is medium. Any container-like class (config objects, registries, ORM rows, `MultiDict`) loses every
  method call made on an item read with `[...]`. In iniconfig it hides `config["section"].lineof("value")` in the
  tests (q3).

## Known findings seen again

- **P21 wider (iniconfig q1).** `callers` of `parse_ini_data` is empty; both calls are `_parse.parse_ini_data(...)`
  after `from . import _parse` (__init__.py:117, :170). `fixtures/py-modattr-sub/pkg` shows it is the plainest
  form: `from . import m; m.g()` in `pkg/__init__.py` and `from pkg import m; m.g()` in another module are not
  callers of `m.g`, and `callees` of the calling function is empty, though `def` of `m.g()` is right. Earlier
  waves saw this only for `import pkg.keys; pkg.keys.hashkey()` (P21) and `util.Plain().get()` (P11).
- **P53 (iniconfig q6).** `def` of `ParseError` in `raise ParseError(path, lineno, ...)` (_parse.py:57) is empty;
  it comes from `from .exceptions import ParseError` and defines `__init__`. `callees` of the same function does
  resolve these three calls to `ParseError.__init__`.
- **P51 (multidict q1, q3).** `_ViewBase.__init__(self, md: "MultiDict[_V]")` stores `self._md = md`, so the nine
  `self._md._keys.iter_hash(...)` calls in the view classes are not callers of `_HtKeys.iter_hash` (11 of 20
  found), and the six `self._md._identity(...)` calls are not callers of `_identity`.
- **P6 (multidict q10).** `callers` of `MultiDict.getone` on the implementation (:1006, after two `@overload`
  stubs) lists only its `@_locked` decorator; `self.getone(key)` (:1023) and `self.getone(key, default)` (:1034)
  resolve to the first stub. The existing `fixtures/py-overload-callers` covers it; a quick check showed a
  module-level overloaded function does get its callers on the implementation, so only methods are hit.
- **T32 (cookies q3, q5, q10).** `cookie = new Cookie(...)` then `cookie.toString()` is missing from `callees` of
  `Cookies.prototype.set`; `this.toString()` is missing from `callees` of `Cookie.prototype.toHeader` (empty);
  `callers` of `Cookies.prototype.get` is empty (it misses `this.get(sigName)` and every `cookies.get(...)` in the
  tests).
- **T14 (tinybench q4, q10).** `for (const task of this.#tasks.values()) { task.run() }` with
  `#tasks: Map<string, Task>`: `callers` of `Task.run` finds 1 test call and misses both calls in `Bench.run`.
  `fixtures/ts-map-values` shows the same for a plain `const arr: Task[]` and `for (const y of arr)`.
- **T7 (cookie-es q5, cookies q6, tinybench q9).** `sources` of `index` in the `do { } while` loop answers only
  `let index = 0` (parse.ts:38) and misses the three `index = ...` lines; `sources` of `value` at index.js:116
  answers the `var` and misses `value = match[1]` and `value = value.slice(1, -1)`; `sources` of `values` at
  bench.ts:333 misses `values = await Promise.all(...)` (:326).

## Notes on judging

- tinybench q2 (`callees` of `Task.run`) leaves out `this.#bench.setup(...)` and `this.#bench.teardown(...)`;
  `setup` and `teardown` are function-typed properties of the `BenchLike` interface, so they are not required.
- multidict q4 (`callees` of `add`) leaves out `_Entry(...)`, a dataclass with no written `__init__`, as in wave 47.
- multidict q3 also lists four `identity_func(key)` calls, where `identity_func = self._identity`; a fair extra.
- cookie-es q8 to q10: the only lines not found are `describe("serialize(...)")` titles, bench group names and
  calls to the other `cookie` package.

## Cases that worked (no fixture)

- bytemuck: `from_bytes`, `try_from_bytes` and `something_went_wrong` exist in lib.rs, checked.rs and internal.rs.
  `def` of `internal::from_bytes(s)` goes to internal.rs, `def` of `try_from_bytes(s)` inside checked.rs goes to
  checked.rs, and `callers` of `checked::from_bytes` finds only the six `checked::from_bytes::<...>(...)` test
  calls, while `callers` of the crate-root `from_bytes` finds the five calls after `use bytemuck::*` plus
  `bytemuck::from_bytes(...)` in transparent.rs.
- cookie-es q2: `callees` of `parse` resolves `dec(...)`, where `const dec = options?.decode || decode`, to the
  local `decode`, and `options.filter(key)` to the `CookieParseOptions` member.
- cookie-es q9: `callers` of the overloaded `serialize` finds all 74 calls, through `import { serialize } from
  "../src"` (a directory import) and `cookieEs.serialize(...)` after `import * as cookieEs`.
- cookies q7: `callers` of `Cookies` includes `Cookies(req, res, {...})` without `new` and `new Cookies(...)` inside
  `Cookies.connect`.
- iniconfig q5: `callees` of `SectionWrapper.get` resolves `self.config.get(...)` through `config: Final["IniConfig"]`.
- iniconfig q2: `callees` of `parse_ini_data` resolves `raise ParseError(...)` to `ParseError.__init__` in another
  module (unlike `def`, see P53).
