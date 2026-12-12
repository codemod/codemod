
# Ninth wave: 6 more repos on fixes-4

Binary: `dev/2.2.2-semantic-fixes-4` at **171cd09**. Same method. Logs in `logs-w9/` (Rust before `cargo fetch` in
`logs-w9/offline/`, run with an empty `CARGO_HOME`), notes in `notes/`.

**Result: 44 right of 60** (Rust after `cargo fetch`; 41 before). 4 new findings (T21, T22, P23, R17), P22 now
reduced to a fixture, and 8 known ones seen again.

| Repo | Lang | Commit | Right | Wrong (finding) | Wall |
|---|---|---|---|---|---|
| loguru | Python | 0c9c814 | 7 | q5 P22, q7 P2, q10 P16 | 0.3s |
| arrow | Python | 2224255 | 6 | q4 P11, q5 P1, q6 **P23**, q10 P16 | 0.4s |
| yup | TS | ff31eee | 5 | q1, q2, q3, q9 **T21**, q7 T7 | 0.2s |
| superstruct | TS | e414c8a | 8 | q2, q9 T14 + **T22** | 0.1s |
| chrono | Rust | 99a1d56 | 9 | q7 R8 (8 before `cargo fetch`: q10 R14) | 73s |
| once_cell | Rust | 80fe900 | 9 | q6 **R17** (6 before `cargo fetch`: q1, q5, q6, q7 R14) | 28s |

Worth noting as right: loguru's level methods take their receiver as `__self` and callers still finds all 9, plus
the call inside a nested class through a closure variable `logger = self`. superstruct's `Struct#validate` method
calls a free function also named `validate`, and the two are kept apart. chrono has 6 functions or methods named
`parse`, and callers of the free one lists exactly its 12 calls; `uses` of a parameter stops at the `let` that
shadows it. once_cell's `sync` and `unsync` modules each define `OnceCell::get_or_try_init` and `Lazy::force`, and
every answer picks the right one.

## New findings in wave 9

- **T21 high for yup. A class that also has an interface of the same name loses its methods.** yup declares every
  schema twice, `export default class StringSchema ... {}` and `export default interface StringSchema ... {}`
  (declaration merging, to give methods precise return types). Callers of `StringSchema.min` = 0, `def` of
  `string().min(5)` is empty, and `this.runTests(...)` / `super._cast(...)` inside the subclasses are missing from
  callers of `Schema.runTests` / `Schema._cast`. Fixture `ts-class-interface-merge`:

  ```ts
  export default class Str extends Base { min(n: number) { return this } }
  export default interface Str extends Base { req(): Str }   // without this line, all 3 calls are found
  // test/a.ts
  str().min(1); new Str().min(2);                            // callers of min: 0; def: empty
  ```

- **T22 medium. A receiver typed by a constrained type parameter has no type.** `function f<A extends S<any>>(x: A)
  { x.check() }`: def empty, not in callers. `x: S<any>` and a type alias work. superstruct's `union` hits it
  together with T14 (`for (const S of Structs)` with `Structs: [A, ...B]`). Fixture `ts-generic-constraint`.

- **P23 low. `self.__class__(...)` is not a constructor call.** arrow `callees` of `span` misses
  `self.__class__(*values, tzinfo=self.tzinfo)`, and in the fixture `c = self.__class__(); c.helper()` is missing
  from callers of helper. Fixture `py-self-alias-def` (q3, q6).

- **R17 low. Calls into a `#[path]` module chosen by `#[cfg]` fan out to every alternative.** once_cell picks its
  backend with `#[cfg(...)] #[path = "imp_std.rs"] mod imp;` (and `imp_pl.rs`, `imp_cs.rs`). `definition` of
  `self.0.initialize(f)` picks imp_std alone, right, but `callees` lists `initialize` and `is_initialized` in all
  three, and callers of each backend's method list the same call. Fixture `rs-cfg-path-mod`:

  ```rust
  #[cfg(feature = "fast")]      #[path = "imp_fast.rs"] mod imp;
  #[cfg(not(feature = "fast"))] #[path = "imp_slow.rs"] mod imp;
  impl Cell { pub fn run(&self) -> u32 { self.0.step() } }   // callees: both step()s; def: imp_slow only
  ```

- **P22 reduced. When a package has `__init__.pyi`, `definition` goes to the stub; `callers` uses the code.** loguru
  ships `loguru/__init__.pyi` with its own `class Logger`. `def` of `logger.bind(...)` in the tests answers
  `__init__.pyi:311`, while callers of the real `_logger.py:1503` lists that same call. Fixture `py-pyi-stub`:

  ```python
  # pkg/__init__.py:  logger = _Logger()       pkg/__init__.pyi:  class Logger: def bind(self, **kw) -> Logger: ...
  from pkg import logger
  logger.bind(a=1)    # def -> pkg/__init__.pyi:2 (pkg/_impl.py:2 once the .pyi is removed); callers of _impl.bind: found
  ```

## Known findings seen again

- **P16 wider**: def is empty on `a = self; a.helper()` too (arrow `floor = self`, then `floor.shift(...)`), and on
  `self.catch()` in loguru. Callers finds both. Fixture `py-self-alias-def` q1.
- **P2 (try variant)**: loguru `sources` of `level_no` misses the assignment in `except (KeyError, TypeError):`.
  Fixture `py-sources-except` (3 queries, each missing the `except` assignment).
- **P11**: arrow `arw = arrow.Arrow(2013, ...)` with `from arrow import arrow`: about 140 test calls of `shift` missed.
- **P1 rest**: arrow `def` of `arrow.api.get()` (a submodule reached through the package) is empty.
- **T7** (yup `value` reassigned inside `if (!strict)`), **T14** (superstruct), **R8** (chrono `day = day_max` in `if`),
  **R14** (chrono and once_cell before `cargo fetch`: the `sync` module and a `#[cfg(feature = "alloc")]` test import).

## Fixtures added in wave 9

| Fixture | Finding | Expected | 5023488 | 171cd09 |
|---|---|---|---|---|
| ts-class-interface-merge | T21 | callers of min = 3; def of the 3 calls = str.ts:10 | 0; empty | same |
| ts-class-interface-nomerge | T21 control | same without the interface | 3; right | same |
| ts-generic-constraint | T22, T14 | def of `x.check` = a.ts:2 in all 9 functions | right for `S<any>` and alias only | same |
| py-self-alias-def | P16, P23 | def of `a.helper`, `c.helper`; callers include line 14; callees include `self.__class__()` | empty; no; no | same |
| py-pyi-stub | P22 | def of `logger.bind` = pkg/_impl.py:2 | pkg/__init__.pyi:2 | same |
| py-sources-except | P2 | sources include the `except` assignment | missing | same |
| rs-cfg-path-mod | R17 | callees of run = imp_slow step only | both | same |
