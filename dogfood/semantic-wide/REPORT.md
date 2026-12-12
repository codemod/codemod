# codemod/semantic wide dogfood on dev/2.2.2-semantic-fixes

## Final summary (Dec 12, after wave 59; the dogfood stops here)

**Totals.** 59 waves, about 380 repos (Python, JS/TS, Rust), 3,800 hand-checked answers. Taking each wave on the
newest build it ran on, **3,290 are right (87%)**. Waves 21 to 59 all ran on the current tip **06c07e503**:
**2,069 right of 2,340 (88%)**, 271 wrong. Every older wave that was rerun on 666ca9d44 and 06c07e503 gave the same
answers, so nothing regressed along the way.

**Open findings ranked by wrong answers in waves 21-59 (06c07e503).** Counts come from the per-wave tables; each
finding has its repro in its wave section.

| Rank | ID | What goes wrong | Wrong answers |
|---|---|---|---|
| 1 | T7 | JS/TS `sources` drops a reassignment (`x = ...`, `+=`, `++`, a parameter reassigned, an assignment in a condition) | 88 |
| 2 | T32 | JS methods written as `X.prototype.m = function` have no call edges through `this` or an instance | 30 |
| 3 | R8 | Rust `sources` drops reassignments | 15 |
| 4 | P2 | Python `sources` drops a reassignment in a loop, `try` or branch (P2 loop case 9, other 3) | 12 |
| 5 | T31 | JS `def` stops at a CommonJS `require` instead of the required file | 12 |
| 6 | P21 | Python `callers` misses calls through `from .m import *` and `from . import m; m.g()` | 10 |
| 7 | T33 | TS constructor parameter property's type isn't used for calls through it | 6 |
| 8 | P51 | Python subscripted annotation like `Registry[D]` isn't read as `Registry` | 6 |
| 9 | P57 | Python files under a folder named `build/` or `dist/` are left out of `callers` | 6 |
| 10 | P11, P30, P49, P50 | instance made with `pkg.App()`; `+=` ignored; `__init__.py` importing its own submodule; calls through the instance's own class | 5 each |

The other 30 IDs cost 1 to 4 answers each. Reassignments are the one big theme: T7, R8, P2 and P30 together are
120 of the 271 wrong answers (44%). The call graph's biggest
gap is old-style JavaScript (T32 and T31, 42 answers).

Correction: the wave 57 finding first called P60 is P36 (wave 16, wider in wave 17), seen again. There is no P60.

> **Update, Dec 12:** wave 2 (15 more repos), wave 3 (8 more), wave 4 (7 more), wave 5 (8 more), wave 6 (8 more),
> wave 7 (6 more), wave 8 (6 more), wave 9 (6 more), wave 10 (6 more), wave 11 (5 more), wave 12 (6 more), wave 13 (6 more), wave 14 (6 more), wave 15 (6 more), wave 16 (6 more), wave 17 (6 more), wave 18 (6 more), wave 19 (6 more), wave 20 (6 more), wave 21 (6 more), wave 22 (6 more), wave 23 (6 more), wave 24 (6 more), wave 25 (6 more), wave 26 (6 more), wave 27 (6 more), wave 28 (6 more), wave 29 (6 more), wave 30 (6 more), wave 31 (6 more), wave 32 (6 more), wave 33 (6 more), wave 34 (6 more), wave 35 (6 more), wave 36 (6 more), wave 37 (6 more), wave 38 (6 more), wave 39 (6 more), wave 40 (6 more), wave 41 (6 more), wave 42 (6 more), wave 43 (6 more), wave 44 (6 more), wave 45 (6 more), wave 46 (6 more), wave 47 (6 more), wave 48 (6 more), wave 49 (6 more), wave 50 (6 more), wave 51 (6 more), wave 52 (6 more), wave 53 (6 more), wave 54 (6 more), wave 55 (6 more), wave 56 (6 more), wave 57 (6 more), wave 58 (6 more), wave 59 (6 more)
> and reruns on newer builds are appended at the end.
> Wave 19 (6 more, on 666ca9d44) is **40 right of 60**, with 4 new Python findings (P38: a nested `def` is not a source of its name; P39: `def` of a function redefined under `if` answers only the first; P40 low; P41: a `-stubs` package sends `def` to an optional C-extension import) and PF6 (memchr runs out of memory on 24b7326 and takes 325s on 666ca9d44). The other misses are P2, T7, T9 and R8.
> Wave 20 (6 more, on 666ca9d44 and 06c07e503) is **50 right of 60**, with 3 new findings (P42: Python `def` of `self.<member>` is empty unless the member is called, so properties, class attributes and passed methods give `[]`; P43: Python `sources` of `self.<attr>` stops at `self`; T30: JavaScript ignores JSDoc types even with `checkJs`). The other misses are P11, T7 and R2.
> Wave 21 (6 more, on 06c07e503) is **58 right of 60** with no new findings; the misses are P31 and T7. It also records cases that work and had no fixture (package.json `imports` maps, `fn.call(this)`, TS overloads, Rust UFCS and `#[cfg]` re-exports).
> Wave 22 (6 harder repos, on 06c07e503) is **45 right of 60**, with 4 new findings (T31: JavaScript `def` stops at a CommonJS `require`; T32: JavaScript methods assigned as `X.prototype.m = function` or `obj.m = function` have no call edges through `this` or an instance, so express scores 1 of 10; T33: calls through a TypeScript constructor parameter property don't use its type; R23 low: Rust `callees` through a generic bound skips the trait method) and P21 wider (a plain module's `from mod import *`). The other misses are P11 and T7.
> Wave 23 (6 more, on 06c07e503) is **51 right of 60**, with 1 new finding (P44: Python `callers`/`callees` ignore a receiver typed by a TypeVar bound, though `def` uses it). T32 is wider (`this` has no type in any object-literal method, TypeScript too, so koa scores 4 of 10), and T33 is narrower (only calls through a parameter property are lost). The other misses are T31, T7, P2 and P19.
> Wave 59 (6 more, on 06c07e503, the last wave) is **44 right of 60** with no new finding: validators, num-integer, htmlparser2, tomli-w, python-statemachine and avvio. The misses are T32 x5 (avvio's prototype methods), T33 x4 (htmlparser2 calls through an interface-typed constructor field), T7 x2, the P2 loop case x2, T31, R23 and R8. Decorators, metaclass `cls.` calls and Rust trait methods all worked. Also corrected: wave 57's "P60" is P36 seen again, not a new finding. See `wave59.md`.

> Wave 58 (6 more, on 06c07e503) is **43 right of 60**: klona, mime-types, cRonstrue, wcwidth, python-ftfy and rust-ini. No new finding. All 17 misses are `sources` answers (T7 11, R8 2, P30 2, P35 and the P2 loop case once each); a fixture shows P35 also covers a variable captured by a `lambda`. See `wave58.md`.

> Wave 57 (6 more, on 06c07e503) is **37 right of 60**: mri, dequal, fast-equals, funcy, python-json-pointer and itoa, with no new finding; P36 again and wider (corrected in wave 59, first reported as a new P60: inside an `if`/`else` branch, a reassignment doesn't replace the earlier value, so `sources` lists both, even right after the reassignment; fixture `fixtures/py-killed-defs`). All 23 misses are `sources` answers (T7 14, R8 3, the P2 loop case 4, P36 2); the 31 `callers`, `callees` and `def` answers are right. See `wave57.md`.

> Wave 56 (6 more, on 06c07e503) is **46 right of 60**: vary, range-parser, rc9, python-multipart, cachecontrol and termcolor. No new finding. All 14 misses are `sources` answers (T7 10, P59 2, P30 and the P2 loop case once each); a fixture shows the loop case also covers nested loops and tuple targets. See `wave56.md`.

> Wave 55 (6 more, on 06c07e503) is **46 right of 60**: proxy-addr, ultrahtml, fontaine, webargs, path and pkg-config-rs. No new finding. All 14 misses are `sources` answers (T7 8, R8 3, P59, P30 and the P2 loop case once each); webargs is a real P59 case. See `wave55.md`.

> Wave 54 (6 more, on 06c07e503) is **52 right of 60** with no new findings. All 8 misses are `sources` dropping a reassignment (T7 x7 in connect and magic-regexp, R8 x1 in xshell); the 8 Python `sources` questions are right, none of them in the P59 shape. See `wave54.md`.

> Wave 53 (6 more, on 06c07e503) is **49 right of 60**, with one new Python finding: P59 (at the top level of a function, an assignment inside a `try` or `with` block doesn't replace an earlier assignment, so `sources` names only the earlier one; quart `finalize_request` misses the returned `response`; fixture `fixtures/py-except-shapes`). All 11 misses are `sources` dropping a reassignment (T7 x6, R8 x4, P2 x1); the 44 `callers`, `callees` and `def` answers are right. See `wave53.md`.

> Wave 52 (6 more, on 06c07e503) is **60 right of 60** (the third clean wave, after 40 and 42), with no new finding. It had only two `sources` queries, so T7 was not exercised. See `wave52.md`.

> Wave 51 (6 more, on 06c07e503) is **55 right of 60**, with one new Python finding: P58 (after a bare annotation `result: T`, the next `result = f()` is dropped from `sources`, `fixtures/py-try-sources`). The rest are T7 in three JS/TS repos and R13 in rustc-hash. See `wave51.md`.

> Wave 50 (6 more, on 06c07e503) is **51 right of 60** with no new finding: T7 six times in three JS/TS repos, P30 once, and P21 twice in sqlite-utils, where `db = sqlite_utils.Database(...)` through a package re-export leaves `db` untyped (`fixtures/py-pkg-reexport`). See `wave50.md`.

> Wave 49 (6 more, on 06c07e503) is **47 right of 60**, with one new finding, **P57**: Python files under a folder named `build/` or `dist/` are left out of `callers`, so pypa/build (package in `src/build/`) scores 4/10. The other misses are T7 x4, P9, P52 and P50. See `wave49.md`.

> Wave 48 (6 more, on 06c07e503) is **46 right of 60**, with one new finding (P56: Python `x[k]` does not take the return type of `__getitem__`) and a wider P21 (`from . import m; m.g()` has no edge). The other misses are T32 x3, T7 x3, T14 x2, P51 x2, P6 and P53. See `wave48.md`.

> Wave 47 (6 more, on 06c07e503) is **54 right of 60**, with one new finding: P55 (Python `isinstance` does not narrow the type). The other misses are T7 x2, T38 x2 and R8. See `wave47.md`.

> Wave 46 (6 more, on 06c07e503) is **56 right of 60**, with one new finding: P54 (Python instance of a nested class has no type). See `wave46.md`.

> Wave 45 (6 more, on 06c07e503) is **49 right of 60**, with three new Python findings: P51 (a subscripted annotation like `Registry[D]` is not read as `Registry`), P52 (`sources` skips assignments inside a `try` body) and P53 (`def` of a call to an imported class with an `__init__` is empty). See `wave45.md`.

> Wave 44 (6 more, on 06c07e503) is **59 right of 60**, with no new finding; the one miss is T7 in serve-static (magicast, serve-static, finalhandler, h11, tinycss2, http). See `wave44.md`.

> Wave 43 (6 more, on 06c07e503) is **54 right of 60**, with one new finding, **T42**: in JavaScript and TypeScript, `export default <expression>` (`export default new Mime(...)._freeze()`, even `export default new C()`) gives the imported binding no type, so method calls on it have no `callers` or `def` (mime 7 of 10). The other misses are T31 x2 and T32 in negotiator. See `wave43.md`.

> Wave 42 (6 more, on 06c07e503) is **60 right of 60**, with no finding (jose, polka, cors, prettytable, mccabe, hyperfine). See `wave42.md`.

> Wave 41 (6 more, on 06c07e503) is **58 right of 60** with no new findings: superjson, apscheduler, environs, destr and indicatif are 10/10; micromatch loses 2 to the known T35. See `wave41.md`.

> Wave 40 (6 more, on 06c07e503) is **60 right of 60**, the first clean wave: node-server (Hono), marked, pyflakes, anyio, similar and nanoid. No new finding and no known one seen. See `wave40.md`.

> Wave 39 (6 more, on 06c07e503) is **55 right of 60**, with one new finding, **T41**: JavaScript and TypeScript getter reads (`this.size`, `this.#cols`) are not call edges, so `callers` of a `get x()` is empty, while Python `@property` reads are found. PF7 from wave 38 is withdrawn. See `wave39.md`.

> Wave 38 (6 more, on 06c07e503) is **54 right of 60**, with one new finding, **P50**: Python calls through `type(self)` / `self.__class__` (often `cls = type(self); cls.m()`) have no call edges; python-semver loses four answers to it. (PF7, a decorator line listed as a caller, was withdrawn in wave 39: it is the usual decorator edge.) See `wave38.md`.

> Wave 37 (6 more, on 06c07e503) is **53 right of 60**, with no new finding: six misses are T32 in multer (prototype-style methods called on `new` instances and through `this`), one is T31 in pino. See `wave37.md`.

> Wave 36 (6 more, on 06c07e503) is **53 right of 60** with one new finding, **P49**: when a Python package's `__init__.py` imports its own submodule (`from pkg import helpers`), calls through `helpers.x()` elsewhere drop out of `callers` and `callees`; sqlparse loses five answers. The other two misses are T34 in ws and node-jsonwebtoken.

> Wave 35 (6 more, on 06c07e503) is **58 right of 60** with one new finding, **P48**: in Python, `callers` misses a call through a parameter annotated with a subscripted generic class (`tree: Tree[_Leaf_T]`), though `def` at that call is right; lark loses one caller. The other miss is T36 in morgan.

> Wave 34 (6 more, on 06c07e503) is **55 right of 60** with one new finding, **T40**: a TypeScript generic call signature (`<D>(x: D): D`) on its own line after another member with no semicolon is a parse error, and functions later in the file are lost; zx's src/core.ts has two, so three zx answers are wrong (fixtures `ts-generic-call-sig-asi`, `-semi`). The other misses are T32 and T36 in superagent.

> Wave 33 (6 more, on 06c07e503) is **56 right of 60** with one new finding, **T39**: in TypeScript a value from a standard generic container (`arr[i]` on a `C[]`, `Map.get()`, `Array.find()`) gets no type, so method calls on it are lost to def, callers and callees (fixture `ts-declare-field-elem`, the small repro T17 lacked). All three magic-string misses are T39; the fourth miss is T32 in send.

> Wave 32 (6 more, on 06c07e503) is **55 right of 60** with one new finding, **P47**: a Python package under `lib/` (pyyaml's `package_dir={'': 'lib'}`) is not a source root, so `import yaml` users are invisible; the same code under `src/` works (fixtures `py-lib-layout-pkg`, `py-src-layout-pkg`). The other misses are T31, P11 and T38, now seen in unimport.

> Wave 31 (6 more, on 06c07e503) is **60 right of 60** on the counted questions. Extra probes on unctx found one new finding, **T38**: when a function's declared return type is an interface, `def` and `refs` of that interface's members are empty, though `callers` finds the calls (fixture `ts-iface-prop-refs`).

> Wave 30 (6 more, on 06c07e503) is **55 right of 60** with no new findings; ejs loses 3 (T32 x2, T35). T35 and T37 are wider: they also hit an ES module that builds a plain object with `u.name = ...` (fixture `js-obj-expando-def`). The other misses are P21 and R9.

> Wave 29 (6 more, on 06c07e503) is **58 right of 60** with no new findings; furl's two misses are P11 and P21.

> Wave 28 (6 more, on 06c07e503) is **57 right of 60** with two new findings from picomatch's CommonJS `exports.name = ...` style: **T36** (`def` of `mod.name` is empty) and **T37** (calls to itself through `exports.name(...)` are missed); the third miss is P9. Fixture `js-cjs-exports-dot`.
> Wave 27 (6 more, on 06c07e503) is **54 right of 60** with no new findings; the misses are T7 (x3, also in plain JavaScript), T28, P11 and P9, and fixtures `py-dotted-ctor` and `py-loop-elem-type` narrow P11 and P9.
> Wave 26 (6 more, on 06c07e503) is **56 right of 60**, with 1 new finding (P46: Python `self()` inside a class is counted as a call to `__init__`, not `__call__`). The other misses are T31, P31 and R9.
> Wave 25 (6 more, on 06c07e503) is **57 right of 60**, the best wave so far, with 1 new finding (T35: JavaScript `def` of a property assigned onto a function, `f.prop = g`, is empty though `callers` finds the call). The other misses are T7 and P33.
> Wave 24 (6 more, on 06c07e503) is **53 right of 60**, with 2 new findings (P45: Python `refs` lose uses in other modules when a `.pyi` stub sits beside the module; T34: JavaScript `def` of a CommonJS export stops at the `module.exports = { name: name }` property). The other misses are P21 (wider), T32 and R9.
> **On 06c07e503 (Dec 12, integration after the recursive-dataflow fix):** every answer of waves 3 to 10, 19 and 20 and the 24 Rust repos as cloned is the same as on 666ca9d44 (153 runs, nothing regressed); memchr peaks at 6.4 GB and takes 313s, as before. See "Reruns on 06c07e503".
> **On 666ca9d44 (Dec 12):** waves 3 to 10 give the same answers as on 24b7326 (482 of 550, nothing regressed, no new
> wrong answers), and regex's peak memory (M1) drops from 11.3 GB to 3.5 GB. See "Reruns of waves 3 to 10 on 666ca9d44".
> On `dev/2.2.2-semantic-fixes-3` at **5023488** (builds with no patch) the 300 wave 1 and 2 answers come to
> **254 right** (wave 1 136, wave 2 118), up from 234 on 81d2c95; wave 3 is **66 right of 80**; 15 of 16 joins
> are right (R1 fixed on axum). Wave 4 (7 more repos, on 5023488) is **56 right of 70**, with 2 new findings
> (P15, R13). Wave 5 (8 more, including a nested Cargo workspace and a TS monorepo linked by
> project references) is **56 right of 80**, with 7 new findings (P16, T13-T16, R14, R15).
> On **`dev/2.2.2-semantic-fixes-4` at 171cd09**, waves 3 to 5 come to **73 of 80, 57 of 70 and 56 of 80**
> (+8 over 5023488, nothing worse; fixes-3 at 552741a: 67, 57, 56). What is left of T11 and R15 is reproduced
> (T18, R15 rest), plus a new R16. Wave 6 (8 more, on fixes-4) is **75 right of 80** with Rust deps fetched,
> with 2 new findings (P17, T17); before `cargo fetch` all 3 new Rust repos lose answers (R14 is wider).
> Wave 7 (6 more, on fixes-4) is **53 right of 60**, with 5 new findings (P18, P19, P20, T19, T20).
> Wave 8 (6 more, on fixes-4) is **55 right of 60**, with 1 new finding (P21) and a low one not reduced (P22).
> Wave 9 (6 more, on fixes-4) is **44 right of 60** with Rust deps fetched, with 5 new findings (P23, T21, T22, R17,
> P22 reduced). Wave 10 (6 more, on the fixes-4 tip **24b7326**) is **50 right of 60**, with 4 new findings (P24, P25,
> P26, T23) and a wider R17. On **24b7326**, waves 3 to 9 come to **73, 58, 70, 77, 53, 55 and 46** (432 of 510, +19
> over 171cd09, nothing worse): P15, P16, T15, T16 and the as-cloned R14 cases are fixed; hyper (R13) is unchanged; one
> new as-cloned finding (R18). Wave 11 (5 more, on 24b7326) is **37 right of 50**, with 5 new findings (P27, P28,
> T24, T25, R20), a wider P21 and R13 narrowed to two small fixtures; T25 alone costs swr 6 of 10.
> Wave 12 (6 more, on 24b7326) is **54 right of 60**, with 1 new finding (P29); the other 5 misses are T7 and R13.
> Wave 13 (6 more, on 24b7326) is **54 right of 60**, with 2 new findings (P30: Python `sources` ignores `+=`; R21: Rust `callees` drops a trait call with no visible impl). T7 also breaks `uses`, and R8 drops every Rust reassignment, not just one in `if`.
> Wave 14 (6 more, on 24b7326) is **49 right of 60**, with 3 new Python findings (P33: a class with a subscripted base like `Base[int]` inherits nothing; P31: callers of an override leave out the base class's `self.` call; P32: `sources` keeps definitions an `if/else` always overwrites, and bare annotations) and a low TS parser warning (T26). Rust `uses` also lists `x = ...` writes as reads (R8).
> Wave 15 (6 more, on 24b7326) is **53 right of 60**, with 2 new Python findings (P34: an annotated assignment in one branch reaches reads in sibling branches; P35: once a nested `def` captures a variable, later plain assignments are dropped). P2 is still open for loops and `try`; the other misses are T7 and R8.
> Wave 16 (6 more, on 24b7326) is **46 right of 60**, with 4 new findings (P36: Python `sources` keeps an assignment a later one in the same `if` body overwrites; T27: a `const` sharing its name with an `interface` resolves to the interface; T28: `def` through `export * as X` is empty; R22: `def` and `sources` are empty in a Rust module behind a non-default cargo feature) and PF5 (typebox `callers` takes about 140s). The other misses are P11, P23, P30, P33 and T7.
> Wave 17 (6 more, on 24b7326) is **51 right of 60**, with 1 new finding (T29: `callers` of a class field that holds an arrow function is empty) and a wider P36 (inside a Python `if` body nothing is overwritten). The other misses are P30, T7, T21, R8 and R22.
> Wave 18 (6 more, on 24b7326) is **51 right of 60**, with 1 new finding (P37: Python `sources` ignores `return` and `raise` inside a branch). The other misses are P11, T7, T20 and R8; event-listener also loses a `callers` answer before `cargo fetch` (R14).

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


---

# Second wave: 15 more repos, and a rerun on dev/2.2.2-semantic-fixes-2

Same method as above: 10 point queries per repo checked by hand against the source, plus a `join` where the repo
has an obvious registration pattern. Rust repos run with default features; Python repos with deps in a `.venv`
(uv). Per-repo hand checks are in `notes/<repo>.md`, raw answers in `logs/` (81d2c95), `logs-fix2/` (03a137a) and `logs-fix3/` (7460b88).

## Right/wrong per build

Every repo and fixture was rerun on `dev/2.2.2-semantic-fixes-2` at **03a137a** and diffed with `compare.py`
(answers sorted, timings ignored). `dev/2.2.2-semantic-fixes-3` came later; its rerun is in "Third build" at the
end of this section (wave 1 136 right, wave 2 118 right).

| Set | 81d2c95 (fixes) | 03a137a (fixes-2) |
|---|---|---|
| Wave 1, 15 repos (150 answers) | 123 right, 22 wrong, 5 gaps | 123 right, 22 wrong, 5 gaps (no answer changed) |
| Wave 2, 15 repos (150 answers) | 111 right, 37 wrong, 2 gaps | 110 right, 38 wrong, 2 gaps |
| Wave 2 joins | 4 of 5 right | 4 of 5 right |
| Fixtures (26 repros + 6 controls) | all repros reproduce | R4 fixed; new regression X1; the rest still reproduce |

What changed on fixes-2:

- **Fixed: R4** (callers on a required trait method declaration). serde q9 now gets the 5 impl-side calls, but is
  still wrong because of R2 (impls.rs:730 sits in a `macro_rules!` body).
- **New regression X1** (typer q4, right on 81d2c95, wrong on 03a137a), below.
- The other four fixes-2 commits (Python factory results, static methods through `self`, property getters,
  descriptor decorators) touch patterns none of these 300 answers or fixtures exercise, so no other answer moved.

| Repo | Lang | Commit | 81d2c95 | 03a137a | 7460b88 | Wall (81d) | Entries | Wrong answers |
|---|---|---|---|---|---|---|---|---|
| click | py | 656c391 | 5/10 | 5/10 | 7/10 | 4.0s | 10 | P1, P2, P5, P6 |
| starlette | py | 3b1f01e | 7/10 + 1 gap | same | same | 1.9s | 0 | P2, P7; join 3 of 241 edges P8 |
| fastapi | py | db70c3c | 6/10 | 6/10 | 7/10 | 5.5s | 43 | P4 ×2, P9, P5+P10 |
| typer | py | 2af372f | 6/10 | **5/10** | 5/10 | 1.0s | 5 | P4, P11, P12, P5; X1 on fixes-2 |
| wagtail bakerydemo | py | b9db427 | 7/10 + 1 gap | same | 8/10 + 1 gap | 0.3s | 6 | P7, P2 |
| immer | ts | b80ac34 | 8/10 | 8/10 | 8/10 | 0.5s | 8 | T6, T7 |
| trpc | ts | a2f63c8 | 8/10 | 8/10 | **10/10** | 1.5s | 436 | T1 ×2 |
| nest | ts | bfebc75 | 9/10 | 9/10 | **10/10** | 30.6s | 286 | T1 |
| taxonomy | tsx | 298a885 | 10/10 | 10/10 | 10/10 | 0.2s | 29 | |
| TanStack query | ts | fa0f5a9 | 9/10 | 9/10 | 9/10 | 2.2s | 129 | T6 |
| clap | rs | 275db34 | 7/10 | 7/10 | 7/10 | 68s | 990 | R3 ×3 |
| serde | rs | 0233d41 | 8/10 | 8/10 | 9/10 | 49s | 706 | R5, R4 (R2 on fixes-2) |
| tracing | rs | 5015184 | 8/10 | 8/10 | 8/10 | 165s | 1675 | R3, one unexplained miss |
| bat | rs | 51f0085 | 0/10 as cloned, 8/10 with one file moved | same | same | 62s | 695 | R7; then build script, R8 |
| tokio | rs | 8c208b1 | 5/10 | 5/10 | 5/10 | 251s | 4039 | R9 ×3, R2 ×2 |

## New wrong answers

### Regression on fixes-2

- **X1 high. Python `callees` returns nothing when the function has a dotted type annotation and a comment in its
  body.** typer `callees` of `get_command` (typer/main.py:1162, `-> _click.Command`, body ends with
  `)  # pragma: no cover`): 81d2c95 gives get_install_completion_arguments, get_group, get_command_from_info;
  03a137a gives 0. `callers` of the same functions still list it. Fixture `py-callees-dotted-ann-comment`:
  `def f() -> json.JSONDecoder:\n    helper()  # note` callees 0 on 03a137a, 1 on 81d2c95; also with a dotted
  parameter annotation or a comment on its own line; `-> int` with a comment, or the dotted annotation without a
  comment, are fine. Likely from the getter-read change (2cd6253), not bisected.

### Rust

- **R3 high (documented cause, undocumented consequences). Procedural macros are not expanded**, and that hides more
  than derives: overview.mdx:361 says proc macros aren't expanded, but not that
  - modules a function-like proc macro declares are never loaded. clap `references` of `ArgMatches::get_one`:
    24 of ~510; tests/builder/*.rs are pulled in by `automod::dir!` and never seen. Same for clap q9
    `callers` of `Arg::new` (270, misses 168 in those test suites).
  - calls of trait methods that a derive implements have no callers. clap `callers` of `Parser::parse`: 1, misses
    54 `Cli::parse()` calls on `#[derive(Parser)]` types.
  - expressions in attribute arguments are invisible. tracing `references` of `Span::current` misses
    `#[instrument(follows_from = [&Span::current()])]`.
  Fixture `rs-proc-macro`: `callers` of `helper` gives `main` only, misses `hidden.rs:2` (module declared by
  `include_hidden!`); `callers` of `Greet::greet` 0, misses main.rs:17 `Cli::greet()` (impl from `#[derive(Greet)]`).
- **R4 medium (fixed in fixes-2). `callers` of a required trait method declaration is empty.** serde `callers` of
  `Serializer::serialize_str` (ser/mod.rs) 0; from an impl it works. Fixture `rs-trait-decl-callers`: decl 0,
  impl `charge`, `charge_dyn`. 03a137a: decl gives both.
- **R5 low. A `#[proc_macro_derive]` entry point is labelled by its function, not the derive.** serde: entry of
  `derive_serialize` (serde_derive/src/lib.rs) is `export serde_derive::derive_serialize`; users write
  `#[derive(Serialize)]`. Fixture `rs-proc-macro`: `gen::derive_greet`, expected derive `Greet`.
- **R7 high. One non-UTF-8 `.rs` file anywhere in the workspace makes every Rust query fail.** bat as cloned: all
  10 queries and entry points error with rust-analyzer's panic `Unable to fetch file text for vfs::FileId(…); this
  is a bug` (in `RaWorkspace::load_conditional_views`), because tests/snapshots/sample.modified.rs holds Latin-1
  bytes. With that one file moved aside bat answers 8/10. Fixture `rs-non-utf8-file` (tests/data/latin1.rs with one
  `\xe9` byte): every query fails. Same on 03a137a.
- **R8 high. Rust `sources` drops an assignment inside `if`** (the Rust twin of P2). bat `sources` of
  `output_type_opt` at src/bin/bat/app.rs:91 gives only :55, misses the assignment at :79 inside `if`. Fixture
  `rs-sources-if-assign`: `let mut out = None; if flag { out = Some(7); } out` sources of `out` = line 2 only.
- **R9 high for macro-heavy crates. A function defined inside a macro call (`cfg_rt! { pub fn spawn … }`) has no
  function node.** tokio `callers` and `entryPoints` of `tokio::spawn` (task/spawn.rs:174): "no enclosing
  function"; `callees` of `Runtime::block_on` misses `SpawnMeta::new_unnamed` (util/trace.rs:35, also inside
  `cfg_rt!`). Much of tokio's public API is written this way. `references` work. Fixture `rs-fn-in-macro-call`:
  `wrap! { pub fn inside() -> u32 { helper() } }` gives callers of `inside` "no enclosing function", `callees` of
  `outside` 0 (expected `inside`), `callers` of `helper` 0, and `inside` is missing from entry points.
- **R2 again** (macro_rules bodies): tokio `callers` of `Builder::new_multi_thread` 114 of 127 and of
  `time::sleep` 191, missing the calls in tests/rt_common.rs and rt_handle_block_on.rs, which sit inside
  `macro_rules! rt_test` bodies; clap `callers` of `Arg::new` misses 2 in the `arg!` macro.
- tracing `callers` of `Span::in_scope`: 81, misses tracing/tests/span.rs:513 and :542 (both right after
  `span.record("baz", &true)`). Cause not isolated, no fixture.
- bat `callers` of `build_matcher_fixed`: 0, the calls are in code written by build.rs. Documented ("Build scripts
  are not run"), counted wrong because a codemod would miss them. Control fixture `rs-include-out-dir`: no crash.

### TypeScript

- **T6 high. Overloaded functions: `references` from the implementation line are empty and entry points drop the
  export.** immer `references` of `freeze` on its implementation (common.ts:288, overload at :287): 0; from :287 it
  works. immer entry points list 8 exports and leave out exactly the overloaded ones (`original`, `current`,
  `freeze`). TanStack query: `entryPoints` on `useQuery` null; 6 of 15 functions exported by @tanstack/react-query
  are missing (useQuery, useInfiniteQuery, useSuspenseQueries, queryOptions, infiniteQueryOptions, mutationOptions).
  Fixture `ts-overload-impl`: refs from the implementation 0, from the overload 3; entry null.
- **T7 high. TS `sources` drops an assignment inside `try` or `if`** (P2 is not Python-only). immer `sources` of
  `result` at core/immerClass.ts:119: only `let result` (:103), misses `result = recipe(proxy)` (:111, in `try`).
  Fixture `ts-sources-try-assign`.
- **T1 again**: trpc `entryPoints` on `getTRPCErrorFromUnknown` null and `httpBatchLink` only under the deep
  subpath; nest `Injectable` only under wildcard subpaths, not `@nestjs/common#Injectable`. All `export *` barrels.

### Python

- **P5 high. A redundant-alias re-export (`from .utils import echo as echo`) is not a reference.** click
  `references` of `get_app_dir`: only the def, misses `__init__.py:73`; same for typer `launch`
  (`__init__.py:24`) and fastapi `APIRouter` (`__init__.py:23`). Plain `from .utils import echo` is found.
  Fixture `py-alias-reexport`: refs of `helper` miss `pkg/__init__.py:1`, refs of `other` (no alias) include it.
- **P6 high. `callers` of a method with `@overload` stubs are empty on the implementation.** click `callers` of
  `Context.invoke` (core.py:872, after stubs at 865/870): 0, expected core.py:941, 1852, 2432, decorators.py:63 and
  tests. From the stub it lists the calls plus a bogus `callback @t.overload` edge. Fixture `py-overload-callers`.
- **P7 medium. `references` of a method miss every `self.m` use**, even calls that `callers` finds. starlette
  `references` of `Router.not_found` misses routing.py:601; bakerydemo `references` of `get_posts` misses
  `self.get_posts(...)` at :224, :243. Fixture `py-method-attr-ref`.
- **P8 low. `join` on a call capture joins the inherited constructor.** starlette `Route("/", PlainTextResponse("…"))`
  joins `responses.py:34 def __init__` (3 of 241 edges). Fixture `py-join-call-capture`: `route("/c", Plain("text"))`
  (Plain inherits Resp's constructor) joins `def __init__`; `Resp("static")` correctly joins nothing.
- **P9 medium. A method call on a loop variable over a list of instances is not a caller.** fastapi `callers` of
  `FastAPI.include_router` misses tests/test_dependency_concurrency.py:740 (`for app in [FastAPI(), FastAPI()]`).
  Fixture `py-loop-receiver`.
- **P10 medium. String annotations are not references.** fastapi `references` of `APIRouter` misses
  `router: "APIRouter"` in routing.py (285, 1386, …). Fixture `py-string-annotation`.
- **P11 high. A method call on an instance made with `pkg.App()` is not a caller.** typer `callers` of
  `Typer.command`: 1, misses ~590 `@app.command()` calls where `app = typer.Typer()`. Fixture
  `py-module-attr-ctor`: `from pkg import App; App().command()` found, `pkg.App()` and `pkg.main.App()` not.
- **P12 medium. `uses` crosses into a sibling branch.** typer `uses` of `click_command` at main.py:1172 also lists
  1192-1194 in the `elif` branch, which only the :1186 assignment reaches; `uses` from :1186 gives a bogus
  `variable/assign get_command` edge. Fixture `py-uses-sibling-branch`.
- **P2 again**: click `sources` of `file` (utils.py:329), starlette `endpoint_handler` (reassigned in `while`),
  bakerydemo `posts` (in `if tag:`).
- **P4 again**: fastapi docs_src routers (`@router.get("/")` with `APIRouter(prefix=…)`) and `Depends(...)`
  dependencies get no entry, typer docs_src commands no `cli` entry, because the framework is first-party in the
  workspace. Controls `py-flask-editable`, `py-typer-cli` (framework installed in `.venv`) find them.
- **P1 again**: click `references` of `echo` miss every `click.echo(` user; `definition` of `click.echo` [].

## Gaps seen in wave 2

- Python has no `test` entry kind (starlette: 0 entry points in the whole repo; Rust has `test`).
- Untyped ORM managers: bakerydemo `page.authors()` on `BlogPage.objects.filter(...).first()` has no caller
  without django-stubs.
- Re-export labels: serde's 706 entries have no `serde::` label (all `serde_core::`, re-exported by
  `macro_rules`); clap entries are `clap_builder::…`, not `clap::…`.
- Rust `sources` has no edge for a `&mut x` out-parameter fill (clap `global_arg_vec`).

## Performance, wave 2

- **PF3 medium. nest `callGraph` takes 27-30s for the first query** (2.3k files); TanStack query, 2.1k files,
  answers in 1.7s, so it's nest-specific (decorators or the class hierarchy), not file count.
- **PF4 medium. Large Rust workspaces: each `callers` query on tokio takes 90-100s** (`new_multi_thread` 99.6s,
  `time::sleep` 92.4s), entry points 93-148s, the whole tokio run 241-251s; tracing's is 165s. The rust-analyzer load (PF2) is part of it.
- Memory: two rust-analyzer runs at once on a 15 GiB box got the tokio run OOM-killed (exit 137). Running one at a
  time is fine.

## Fixtures added in wave 2

| Fixture | Finding | Expected | 81d2c95 | 03a137a |
|---|---|---|---|---|
| py-callees-dotted-ann-comment | X1 | callees of `with_comment` = `helper` | `helper` | **0** |
| py-alias-reexport | P5 | refs of `helper` include `pkg/__init__.py:1` | missing | missing |
| py-overload-callers | P6 | callers of `invoke` (impl) = `run` | 0 | 0 |
| py-method-attr-ref | P7 | refs of `not_found` include `self.not_found()` | def only | def only |
| py-join-call-capture | P8 | `Plain("text")` joins nothing | joins `def __init__` | same |
| py-loop-receiver | P9 | callers of `include` include the loop call | missing | missing |
| py-string-annotation | P10 | refs of `Router` include the string annotation | missing | missing |
| py-module-attr-ctor | P11 | callers of `command` from all three files | `use_from.py` only | same |
| py-uses-sibling-branch | P12 | uses of `cmd`@3 = 4, 5 | also 8, 9 | same |
| ts-overload-impl | T6 | refs of `freeze` from the implementation = 3; entry `export` | 0; null | same |
| ts-sources-try-assign | T7 | sources of `result` include the `try` assignment | missing | missing |
| rs-proc-macro | R3, R5 | callers of `helper` include hidden.rs; `Greet::greet` callers main.rs:17; derive label `Greet` | missing; 0; `gen::derive_greet` | same |
| rs-trait-decl-callers | R4 | decl callers = `charge`, `charge_dyn` | 0 | **fixed** |
| rs-non-utf8-file | R7 | queries answer | rust-analyzer panic | same |
| rs-sources-if-assign | R8 | sources of `out` = lines 2, 4 | line 2 | line 2 |
| rs-fn-in-macro-call | R9 | callers of `inside` = `outside` | "no enclosing function" | same |

Controls (expected to work, and do on both builds): `py-flask-editable`, `py-typer-cli`, `py-module-attr`,
`py-decorator-call-caller`, `rs-include-out-dir`. Run them like the wave-1 fixtures:
`./run.sh fixtures/<name> specs/fx-<name>.json`. `compare.py [--a logs] [--b logs-fix2] <spec>…` diffs two log folders; `qdiff.py <dirA> <dirB> <spec> <q>…` prints
the added and removed answers of one query.

## Third build: dev/2.2.2-semantic-fixes-3

`dev/2.2.2-semantic-fixes-3` appeared on origin at **7460b88** (12 commits on top of fixes-2). Every repo and
fixture was rerun on it, raw answers are in `logs-fix3/`, and every answer that changed was checked by hand again.

**fixes-3 doesn't compile as pushed.** `cargo build --release -p codemod` at 7460b88 fails in `language-python`
with two errors:

- `entry_points/django.rs:411`: `build.host.relative_path(...)`, E0599, the `FlowHost` trait isn't imported there.
- `entry_points/mod.rs:1063`: `self.external_bases(&path, class)`, but 2330147 ("recognize Flask receivers defined
  in the workspace") replaced `external_bases` with `class_names(path, class, include_workspace)`.

The numbers below are from 7460b88 plus a 2-line local patch (`fix3-build.patch`: import
`language_flow::FlowHost` in django.rs, call `self.class_names(&path, class, false)`). The patch was not pushed.

| Set | 81d2c95 (fixes) | 03a137a (fixes-2) | 7460b88 (fixes-3) |
|---|---|---|---|
| Wave 1, 15 repos (150 answers) | 123 right, 22 wrong, 5 gaps | 123, 22, 5 | **136 right, 9 wrong, 5 gaps** |
| Wave 2, 15 repos (150 answers) | 111 right, 37 wrong, 2 gaps | 110, 38, 2 | **118 right, 30 wrong, 2 gaps** |
| Joins (wave 1 + wave 2) | 12 of 14 | 12 of 14 | 12 of 14 (axum smaller, still wrong) |
| All 300 answers | 234 right | 233 right | **254 right** |

Wave 2 counts bat with its one non-UTF-8 file moved aside; as cloned, bat still answers 0/10 on every build (R7).

Per repo on fixes-3, where it moved: requests 7 + 2 gaps, rich 10, flask 8 + 1 gap, hono 10, zod 9, ky 9, anyhow 10,
axum 10 (wave 1); click 7, fastapi 7, bakerydemo 8 + 1 gap, trpc 10, nest 10, serde 9 (wave 2). Every other repo
is unchanged from fixes-2.

### Repros on fixes-3

| Finding | fixes-3 | Evidence |
|---|---|---|
| R1 default `join` crosses into unresolved declarations | **Half fixed.** Fixture right (6 edges). axum 6,586 → 2,804 edges; `connect_info.rs:318` now joins only its own :309. Still wrong: 57 `get($H)` sources in feature-off code (e.g. axum-extra/src/extract/cached.rs:155 behind `#[cfg(feature = "cached")]`) don't resolve either, and still join every same-named `fn` by text (2,644 cross-file edges). | rs-join-default, axum join |
| R2 calls inside `macro_rules!` bodies | **Fixed** where the body is an expression: anyhow q1 0 → 12 (= the 12 literal `anyhow!` invocations), q9 5 → 114; axum q1 2 → 15 (all 13 macro sites); serde q9 5 → 8 (impls.rs 837, 877, 896); fixture right. Still missed when the macro *generates the fn* that holds the call: tokio q9, q10 (`rt_test!` test fns), serde_json q9 (`deserialize_numeric_key!` fns at de.rs:2311). That is R9. | rs-macro-body |
| R3, R5 proc macros | Still (documented: proc macros aren't expanded). clap q9 270 → 297 (+`arg!` sites) but still misses the derive-generated calls. | rs-proc-macro |
| R4 trait declaration callers | Fixed since fixes-2. | rs-trait-decl-callers |
| R7 non-UTF-8 file | Still: bat as cloned and the fixture exit 1, rust-analyzer panic. | rs-non-utf8-file |
| R8 Rust `sources` misses `if` reassignment | Still. | rs-sources-if-assign |
| R9 fns defined inside a macro invocation | Still ("no enclosing function"). tokio 5/10 unchanged. | rs-fn-in-macro-call |
| T1 `export *` | **Fixed.** zod ENTRY 1 → 370, trpc q4, q5, nest q4 right; fixture right. | ts-export-star |
| T2 tsconfig `outDir` | **Fixed** on the fixture and ky q6. ky q5 still null: `createInstance` isn't exported itself, and ky's default export `ky` gets no entry (ENTRY 7, no default). | ts-outdir-ignored |
| T3 wildcard subpath exports | **Fixed** for `"./utils/*": "./dist/utils/*.js"` (hono q6, fixture). Not for a package published from its root (`"./*": "./*.js"`, sources mapped by tsconfig `paths`): zustand `createJSONStorage` (via `zustand/middleware`) still null. | ts-dist-wildcard, ts-export-const-cast q6 |
| T4 namespace-member `definition` | **Fixed.** zod q2 → core/parse.ts:71, q9 → classic/schemas.ts:617 (the first overload signature of `string`). | ts-ns-member |
| T5 conditional return | **Fixed** on the fixture; zustand q1 104 → 76, still about 50 calls of the returned hook (`useBoundStore()` in tests/persistAsync.test.tsx:84, middlewareTypes.test.tsx:133 …). A smaller fixture with the same shape (`create()(2)`, hook called in a nested function) is right, so the zustand case isn't isolated yet. Repo-only. | ts-cond-return, ts-cond-return-curried (control) |
| T6 overloads | Still. Now the main reason zod q5 (`string`, overloaded) is null: zod's other 370 exports are found, the 4 overloaded ones (`string`, `tuple`, `literal`, `function`) are not. | ts-overload-impl |
| T7 TS `sources` in `try` | Still. | ts-sources-try-assign |
| P1 `src/` layout references | **Half fixed.** Fixture refs now include tests/test_util.py:2, 6; click q6 right; requests q1 now has tests/test_utils.py:26, 162, 170, 180. Still missing module-attribute uses: `pkg.util.helper` (fixture :7, def `[]`), requests test_requests.py:688, 695, 716 (`requests.sessions.get_netrc_auth`). | py-src-layout |
| P2 `sources` drops `if` reassignment | **Fixed.** requests q8, rich q8, click q4, bakerydemo q5, fixture. | py-cond-reassign |
| P3 calls through a typed proxy | **Fixed.** flask q2 (`current_app.url_for`), q9. | repo-only |
| P4 first-party Flask/FastAPI routes | **Fixed** for Flask (flask q6, fixture) and FastAPI routes (fastapi q5; ENTRY 43 → 1,950). Still: FastAPI `Depends(...)` dependencies (fastapi q6) and typer commands (typer q5) when the framework is in the workspace. | py-flask-firstparty |
| P5 redundant-alias re-export | Still (click q1, q8; flask q3; typer q9; fastapi q10). | py-alias-reexport |
| P6, P7, P8, P9, P10, P11 | Still. | wave-2 fixtures |
| P12 `uses` into a sibling branch | **Half fixed.** The bogus `variable/assign` edge from :1186 is gone; uses of `cmd`@3 still list 8, 9. | py-uses-sibling-branch |
| X1 callees empty with dotted annotation + comment | Still (regression since fixes-2; typer q4). | py-callees-dotted-ann-comment |

### New on fixes-3

- **T8 medium. An exported `const` whose function is wrapped in parentheses or a cast gets no entry point.**
  zustand `create` (src/react.ts:63, `export const create = (<T>(…) => …) as Create`) and `createStore`
  (vanilla.ts:99) are null, so zustand ENTRY is still 0 after the T1 fix. Fixture `ts-export-const-cast`:
  `export const d = () => 4` → `export zz#d`; `export const c = (() => 3) as F` and `export const e = (() => 5)` → null.
  On 81d2c95/03a137a the fixture was masked by T1.

# Third wave: 8 more repos, and the fixed fixes-3 (5023488)

Same method: 10 questions per repo, each answer checked by hand against the source (rg for every call or
reference, then reading the sites that differ). Notes per question are in `notes/<repo>.md`, raw answers in
`logs-w3/` (7460b88 plus the local build patch) and `logs-fix3b/` (5023488).

**Wave 3: 66 right, 12 wrong, 2 gaps out of 80 answers. Both joins are right.**

| Repo | Lang | Commit | Right | Wall | Entries | Wrong answers |
|---|---|---|---|---|---|---|
| jinja | py | 5ef7011 | 6/10 + 1 gap | 1.7s | 1 | P5, P9 + P13, P9 |
| sqlmodel | py | 57cbdff | 9/10 | 1.4s | 162 | P14 |
| httpie | py | 5b604c3 | 10/10 | 0.3s | 10 | |
| h3 | ts | 13f2211 | 8/10 | 0.5s | 134 | T9, T10 |
| elysia | ts | e212071 | 7/10 | 2.6s | 119 | T11, T11 + T12, T9 |
| ripgrep | rs | 3e85c6c | 10/10 | 53s | 1129 | |
| mdBook | rs | c14af2e | 8/10 | 27s | 409 | R11, R10 |
| thiserror | rs | aa7e816 | 8/10 + 1 gap | 18s | 80 | R5 |

jinja, sqlmodel, httpie, h3 and elysia were checked on 7460b88 (patched) and rerun on 5023488: no answer changed.
ripgrep, mdBook and thiserror were run on 5023488 only. Every new fixture below was also run on 81d2c95 and
03a137a, and every wrong answer reproduces on all four builds, so none of them is a regression. (The R10 controls
`rs-dyn-trait-callers` q1 and `rs-dyn-trait-indexmap` q1 answer 0 on 81d2c95; 03a137a fixed them.)

## dev/2.2.2-semantic-fixes-3 at 5023488

fixes-3 moved to **5023488** (2 commits on 7460b88: "keep Django lookups on external framework bases", "exclude
unresolved Rust names from default joins"). **It now builds with no patch.** `fix3-build.patch` is no longer
needed. Wave 1, wave 2 and every fixture were rerun on it; the result is in "Rerun on 5023488" below.

## New wrong answers

### TypeScript

- **T9 medium. A package importing itself by name doesn't resolve when its export points at build output.**
  h3 `examples/*.mjs` and elysia `example/video.ts` import `"h3"` / `"elysia"`, whose `"."` export is
  `./dist/...`. `definition` answers the local import binding, so `callers` of `serve`, `Elysia` and so on miss
  every example. The same `dist` export works from another workspace package, and a self-import works when the
  export points at `src`. Fixture `ts-self-reference-cond` (also `-dist-flat`; controls `-src-cond`,
  `ts-workspace-dist`, `ts-self-reference`).

  ```ts
  // package.json: { "name": "lib", "exports": { ".": { "node": "./dist/_entries/node.mjs", ... } } }
  // examples/use.mjs
  import { a, serve } from "lib";
  serve(); // definition: examples/use.mjs:1 (the import), expected src/_entries/node.ts:2
  ```

- **T10 medium. A `const` and a `type` with the same name lose the instance type.** h3 has
  `export const H3 = (() => { class H3 { register() {...} } return H3 })() as unknown as {...}` and
  `export type H3 = H3Type`. `const app = new H3(); app.register(...)` resolves to nothing, so `callers` of
  `register` is 0 (7 real calls). Without the type alias the same code works. Fixture `ts-ctor-cast-declare`
  q6/q7 (q1/q5 are the control).

- **T11 high. Untyped callback parameters get no type.** elysia's API is built on
  `.group('/v1', (app) => app.decorate(...))`; the `app` there has the type of the `group` parameter, but the
  call isn't resolved. Only a parameter with a written type works. elysia `callers` of `decorate` misses 4,
  `onError` misses 2. Fixture `ts-callback-param`: 1 of 5 calls found.

  ```ts
  class App { group<R>(p: string, run: (g: App) => R): this; decorate(n: string): App }
  new App().group("/v1", (app) => app.decorate("a"));       // missed
  new App().group("/v1", (app: App) => app.decorate("e"));  // found
  ```

- **T12 medium. Method chains stop resolving after 9 links.** elysia's example app is one
  `new Elysia().onRequest(...).use(...).get(...)...` chain of 26 calls; `definition` of the 10th link and every
  later one is empty, so `callers` of `onError` misses the 26th. Fixture `ts-long-chain`: `new B().m(1)...m(20)`
  gives callers for `.m(1)` to `.m(9)` only.

### Python

- **P13 medium. A generic return typed by a TypeVar is lost.** jinja `make(cls: type[E]) -> E` with
  `E = TypeVar("E", bound="Env")`: `make(Env).from_string(...)` isn't a caller of `Env.from_string`; only the
  annotated `env: Env = make(Env)` case is. jinja q9 (with P9). Fixture `py-typevar-return`.
- **P14 medium. Calls inside `Annotated[...]` aren't callers.** sqlmodel `Annotated[int, Field(...)]`: `references`
  find all 4 `meta(...)` calls, `callers` only the one outside an annotation. sqlmodel q7 misses 5. Fixture
  `py-call-in-annotation`.

### Rust

- **R10 medium, repro only in mdBook.** Two `dyn Preprocessor` calls aren't callers of `Preprocessor::run`:
  `preprocessor.run(...)` over `self.preprocessors.values()` (`IndexMap<String, Box<dyn Preprocessor>>`) in
  mdbook-driver, and `pre.run(...)` in `examples/nop-preprocessor.rs`, where even `definition` of the imported
  `Preprocessor` is empty. The same shapes in a fixture all work (`rs-dyn-trait-indexmap`,
  `rs-dev-dep-example` with `workspace = true` and `[[example]] test = true`), so I couldn't shrink it.
- **R11 low. A trait impl declared inside a function body is left out of a `dyn` call's fan-out.** mdBook
  `callees` of `execute_build_process` lists 3 Renderer impls and misses `TestRenderer` (declared inside
  `MDBook::test_chapter`). Fixture `rs-dyn-trait-callers` q3. (It also misses `Spy` in tests/testsuite, which the
  fixture doesn't reproduce.)
- **R12 medium. A crate in a second, nested Cargo workspace isn't loaded.** axum's `examples/` has its own
  `examples/Cargo.toml` with `[workspace] members = ["*"]`, so none of the 55 example crates is in the root
  workspace. `definition` of `handler` in `examples/hello-world/src/main.rs:12 get(handler)` is empty (the fn is
  10 lines down in the same file) and `callers` of it is 0. Found through the axum join (below). Fixture
  `rs-nested-workspace`: q1 in the root crate resolves, q2/q3 in `examples/hello` answer empty and 0, on 81d2c95,
  03a137a and 5023488.

  ```toml
  # examples/Cargo.toml
  [workspace]
  members = ["*"]
  ```
  ```rust
  // examples/hello/src/main.rs
  fn route(_f: fn()) {}
  fn handler() {}
  fn main() { route(handler); } // definition of handler: [], expected main.rs:2
  ```
- **R5 again**: thiserror's `#[proc_macro_derive(Error)]` is labelled `thiserror_impl::derive_error`.

## Gaps seen in wave 3

- pytest fixture parameters have no type, so `env.get_template(...)` in jinja's tests isn't a caller (jinja q6).
- Constructing a class that has no `__init__` in the workspace gives no `callees` edge (`Plain()`, or a
  `Decimal` subclass). Fixture `py-ctor-no-init`.
- thiserror `callers` of `AsDynError::as_dyn_error` is 0: every call is in code `#[derive(Error)]` generates,
  and derives aren't expanded.

## Fixtures added in wave 3

| Fixture | Finding | Expected | Every build |
|---|---|---|---|
| ts-self-reference-cond, ts-self-reference-dist-flat | T9 | def of `serve` / `a` in examples → src | the local import |
| ts-self-reference-src-cond, ts-workspace-dist, ts-self-reference | T9 controls | src | right |
| ts-ctor-cast-declare | T10 | q6 def, q7 callers of `App3.register` | empty, 0 |
| ts-class-in-iife | control | callers through an IIFE class | right |
| ts-callback-param | T11 | 5 callers | 1 |
| ts-long-chain | T12 | 20 links | 9 |
| py-typevar-return | P13 | 3 callers | 1 |
| py-call-in-annotation | P14 | 3 callers | 1 |
| py-ctor-no-init | gap | `Plain()` and `FromExternal("1")` edges | none |
| rs-dyn-trait-callers | R11 (q3) | 3 impls | 2 |
| rs-dyn-trait-indexmap, rs-dev-dep-example | R10 controls | callers found | right (dyn q1 is 0 on 81d2c95) |
| rs-nested-workspace | R12 | q2 def of `handler` in examples/hello, q3 callers of `route` | empty, 0 |

`sitechain.py` is new: like `siterg.py`, it compares `callers` with rg, but maps each call to the line of its
`.method` token, so calls in long chains compare by line.

## Rerun on 5023488

Wave 1, wave 2 and all 66 earlier fixtures were rerun on 5023488 with no patch (`logs-fix3b/`) and diffed against
7460b88 plus the patch (`logs-fix3/`) with `compare.py`. **No point answer changed.** The only difference is the
axum join, which commit 502348852 targets.

| Set | 81d2c95 | 03a137a | 7460b88 + patch | **5023488** |
|---|---|---|---|---|
| Wave 1 (150 answers) | 123 right | 123 | 136 | **136 right, 9 wrong, 5 gaps** |
| Wave 2 (150 answers) | 111 right | 110 | 118 | **118 right, 30 wrong, 2 gaps** |
| Wave 3 (80 answers) | | | 66 | **66 right, 12 wrong, 2 gaps** |
| Joins (all 3 waves) | | | 14 of 16 | **15 of 16** |

**R1 is fixed on axum.** The join went from 2,804 edges out of 156 sources to **83 edges out of 83 sources**, and I
checked every edge: each `get(f)` joins the `fn f` it names. The 2,644 wrong cross-file edges are gone; the 4 cross-file
edges left are `get(handler.layer(...))`, which join `Handler::layer` (handler/mod.rs:189), the method actually
called. The cost: 73 sources that joined their own same-file handler by text no longer join anything, because
rust-analyzer doesn't resolve them:

- 52 in `examples/`, a separate Cargo workspace (R12 above).
- 15 in `axum-macros/tests/` (trybuild files, not part of any crate).
- 6 in `axum-extra/src/` behind features that are off (e.g. `cached.rs:155`, `#[cfg(feature = "cached")]`).

That is the trade the commit says it makes (an unresolved name joins nothing), so I count the join right; R12 is the
part worth fixing. The one join still wrong is starlette (P8).

bat as cloned still exits 1 on its non-UTF-8 fixture file (R7), as on every earlier build.

# Fourth wave: 7 more repos on 5023488

Binary `dev/2.2.2-semantic-fixes-3` at **5023488**, no patch. Same method: 10 point queries per repo, each checked by
hand with `rg` and reading the code. Python repos have their deps in a `.venv` (`uv pip install -e .`). Rust runs
with default features, one repo at a time. Logs in `logs-w4/`, notes in `notes/`.

**Result: 56 right of 70, 14 wrong; the one join (marshmallow) is right.** 2 new findings (P15, R13); the other
12 wrong answers are known findings showing up in new repos.

| Repo | Lang | Commit | Right | Wrong (finding) | Wall |
|---|---|---|---|---|---|
| marshmallow | Python | 567dfde | 8 | q6 P12, q7 P11 (and a P9 variant) | 1.4s |
| werkzeug | Python | 0f43c6e | 7 | q2 P11, q6 **P15**, q8 P11 | 0.7s |
| uvicorn | Python | f2f6590 | 9 | q9 P2 | 0.6s |
| jotai | TS | cee5763 | 9 | q6 T6 | 0.2s |
| ofetch | TS | 1dbc37f | 9 | q5 T7 | 0.1s |
| hyper | Rust | fca57ce | 5 | q1, q2, q4, q5, q6 **R13** | 31.5s |
| rayon | Rust | 599425d | 9 | q5 R2 | 56.0s |

## New wrong answers

- **P15 medium. `definition` through an attribute set in `__init__` is empty, while `callers` finds the same call.**
  werkzeug `definition` of `adapter.match()` at examples/shortly/shortly.py:110 is empty, though `callers` of
  `MapAdapter.match` lists that very call. Fixture `py-self-attr-def`:

  ```python
  class App:
      def __init__(self):
          self.url_map = Map()
      def run(self):
          adapter = self.url_map.bind()   # definition of bind: empty (expected Map.bind)
          return adapter.match()          # definition of match: empty (expected Adapter.match)

  def plain():
      url_map = Map()
      adapter = url_map.bind()            # definition: Map.bind (right)
  ```

  `callers` of `bind` and `match` both find the `App.run` calls (2 each). Same on 81d2c95, 03a137a and 5023488.

- **R13 high for crates with empty default features. Code behind an off feature is half visible.** hyper has
  `default = []` and declares `client`, `server` and `proto` through its own `cfg_feature!`/`cfg_proto!` macros,
  so most of the crate is off. `callers` of `Error::new_canceled` finds 1 of 10 calls, of `Error::new_incomplete`
  1 of 6; `definition` of `IncomingBody::new_channel` at proto/h1/dispatch.rs:336 is empty; `references` of
  `Error::new_user` finds 1 of 8 (the other 7 are in `#[cfg(feature)]` fns in the same file). Fixture
  `rs-cfg-macro-module` (feature `a` off by default):

  ```rust
  // src/lib.rs
  macro_rules! cfg_a { ($($item:item)*) => { $( #[cfg(feature = "a")] $item )* } }
  pub mod err;
  cfg_a! { mod gated; }          // gated.rs:  crate::err::E::new_x()
  #[cfg(feature = "a")]
  mod gated2;                    // gated2.rs: crate::err::E::new_x()

  // src/err.rs
  impl E {
      pub(crate) fn new_x() -> E { E }
      fn new_user() -> E { E }
      #[cfg(feature = "a")]
      pub(crate) fn new_user_header() -> E { Self::new_user() }
      pub(crate) fn new_user_plain() -> E { Self::new_user() }
  }
  ```

  | Query | Expected | Got |
  |---|---|---|
  | callers of `new_x` | `g` (gated.rs), `h` (gated2.rs) | `h` only: the module declared through the macro is missing |
  | callers of `new_user` | both | both (right) |
  | references of `new_user` | lines 6 and 7 | line 7 only: refs skip the off fn that callers sees |
  | definition of `new_x` in gated.rs and in gated2.rs | err.rs:3 | empty, both |

  Same on all three builds. The engine already looks at inactive `#[cfg]` modules and impls for call candidates
  (`cfg_views.rs`); `references`, `definition` and modules declared inside a macro call don't get the same view.

## Known findings seen again

- **P11** (instance from `pkg.Class()`): marshmallow `callers` of `Field.serialize` 0 (about 170 test calls use
  `fields.Str()` and so on); werkzeug `callers` of `MapAdapter.match` misses about 130 `r.Map()` calls in
  tests/test_routing.py; werkzeug `callers` of `Response.get_data` misses `wrappers.Response()` in test_wrappers.py:787.
- **P9 variant**: marshmallow schema.py:541 `for attr_name, field_obj in self.dump_fields.items(): field_obj.serialize(...)`
  with `dump_fields: dict[str, Field]`. A loop variable over an annotated container gets no type. Fixture
  `py-dict-items-loop`: `for f in fs` with `fs: list[Field]` and `for n, f in fs.items()` with `fs: dict[str, Field]`
  are both missed by `callers`; a `f: Field` parameter is found. `definition` of those same calls does resolve, so
  callers and definition disagree. Same on all three builds.
- **P12**: marshmallow `uses` of `validated_value` at schema.py:1150 also lists 1171, from the sibling `else:` branch.
- **P2**: uvicorn `sources` of `instance` at importer.py:34 misses `instance = getattr(instance, attr_str)` (29) in a
  `for` inside `try`.
- **T7**: ofetch `sources` of `retries` at fetch.ts:59 answers only `let retries;` and misses both assignments in the
  `if`/`else` (52, 54).
- **T6**: jotai entry points drop every overloaded export: 17 of 38 public functions, including `atom`, `useAtom`,
  `useAtomValue`, `useSetAtom`, `selectAtom`, `splitAtom`, `atomWithStorage`. Non-overloaded exports in the same
  files are found, and `dist` to `src` mapping works.
- **R2**: rayon `callers` of `bridge` 64 of 66, missing range.rs:149 and :162 inside `macro_rules! indexed_range_impl`.

## Gaps seen in wave 4 (not counted wrong)

- marshmallow `callers` of `store_error` misses one call on an untyped `@staticmethod` parameter.
- jotai `callees` of `BUILDING_BLOCK_storeGet` has no edge for `readAtomState(...)`, a function value read from
  `buildingBlocks[KEY]`.
- rayon `callees` of `helper` is 291 edges: each trait call on a generic `C: Consumer` lists every impl (39 for
  `consumer.full()`), labelled `type`. Right by design, but large.

## Fixtures added in wave 4

| Fixture | Finding | Expected | 81d2c95 | 03a137a | 5023488 |
|---|---|---|---|---|---|
| py-self-attr-def | P15 | definition of `self.url_map.bind()` and `adapter.match()` | empty | empty | empty |
| py-dict-items-loop | P9 | callers of `serialize` = 3 | 1 | 1 | 1 |
| rs-cfg-macro-module | R13 | callers of `new_x` = 2; refs of `new_user` = 2; definition from gated files | 1; 1; empty | same | same |

# Fifth wave: 8 more repos on 5023488

Binary `dev/2.2.2-semantic-fixes-3` at **5023488**, no patch. Same method as wave 4: 10 point queries per repo,
each checked by hand with `rg` and reading the code. Python repos have their deps in a `.venv`. Rust runs with
default features, one repo at a time, without `cargo fetch` (as in every earlier wave). Logs in `logs-w5/`, notes in
`notes/`. Per Dev's ask, this wave includes a nested Cargo workspace (rustls: the root workspace excludes `fuzz/`,
which is its own workspace) and a TS monorepo linked by tsconfig project references (vscode-languageserver-node).

**Result: 56 right of 80, 24 wrong.** 7 new findings (P16, T13, T14, T15, T16, R14, R15) and T7 turned out wider
than reported. The two monorepo-shape repos account for 12 of the 24.

| Repo | Lang | Commit | Right | Wrong (finding) | Wall |
|---|---|---|---|---|---|
| pluggy | Python | 463c151 | 6 | q1 P11, q4 **P16**, q8 P2, q10 **P16** | 0.4s |
| itsdangerous | Python | 672971d | 8 | q3 X1, q4 **P16** | 0.1s |
| neverthrow | TS | 5ef3a01 | 8 | q3 **T7 (wider)**, q9 **T13 + T14** | 0.2s |
| radash | TS | 4cab190 | 10 | | 0.1s |
| itertools | Rust | e4c0134 | 6 | q3, q5, q9, q10 **R14** (10/10 after `cargo fetch`) | 21s |
| walkdir | Rust | bb6dbca | 10 | | 33s |
| rustls (nested workspace) | Rust | 96b105b | 4 | q1, q2, q3, q4, q7, q9, q10 **R15** | 51s |
| vscode-languageserver-node (project references) | TS | 8d9149c | 4 | q1, q2, q3, q4, q9, q10 **T16** | 0.5s |

## New wrong answers

- **P16 high. Python `definition` of `self.method()` is empty, and so is a method call on an annotated local.**
  pluggy `definition` of `self._verify_hook(...)` at _manager.py:257 and of `hook.has_spec()` (`hook: HookCaller |
  None = getattr(...)`) are empty; itsdangerous `definition` of `self.make_signer(salt).sign(payload)` is empty
  though `make_signer` is annotated `-> Signer`. `callers` finds all of these calls. A parameter annotation works.
  P15 (wave 4, `self.url_map.bind()`) is most likely the same root cause. Fixture `py-self-method-def`:

  ```python
  # e.py
  class E:
      def run(self):
          return self.helper()          # definition of helper: empty (expected E.helper)
      def helper(self):
          return 1

  def plain(e: E):
      return e.helper()                 # definition: E.helper (right)

  # f.py
  def opt(obj, name):
      h: E | None = getattr(obj, name, None)
      if h is not None:
          h.helper()                    # definition: empty (expected E.helper)

  def opt2(h: E | None):
      if h is not None:
          h.helper()                    # definition: E.helper (right)
  ```

  `callers` of `E.helper` = 4 (right). Same on 81d2c95, 03a137a and 5023488.

- **T7 is wider than "inside try or if". TS `sources` drops every plain reassignment, even straight-line code.**
  neverthrow `sources` of `acc` at _internals/utils.ts:46 gives only `let acc = ok([])` (:36) and misses
  `acc = err(result.error)` (:40). Fixture `ts-union-method-def/b.ts` (spec `fx-ts-sources-branch`):

  ```ts
  export function h() {
    let acc = 0
    acc = 2
    return acc      // sources: line 16 (`let acc = 0`); expected line 17 only
  }
  ```

  The `for` and `if` versions give the declaration too. Same on all three builds.

- **T13 medium. TS `definition` of a method on a union-typed receiver is empty.** `callers` handles unions.
- **T14 medium. A TS `for…of` variable gets no element type,** so `definition` and `callers` both miss calls on it.
  neverthrow `definition` of `result.isErr()` at utils.ts:39 (`for (const result of resultList)`, with
  `resultList: readonly Result<T, E>[]` and `Result = Ok | Err`) is empty; expected `Ok.isErr` and `Err.isErr`.
  Fixture `ts-union-method-def/a.ts`:

  ```ts
  export class A { go(): number { return 1 } }
  export class B { go(): number { return 2 } }
  export type U = A | B

  export function one(x: A) { return x.go() }                             // def: A.go (right)
  export function union(x: U) { return x.go() }                           // def: empty (T13)
  export function loop(xs: readonly A[]) { for (const x of xs) { x.go() } }  // def: empty (T14)
  export function loopU(xs: readonly U[]) { for (const x of xs) { x.go() } } // def: empty
  ```

  `callers` of `A.go` = lines 5 and 6, missing 7 and 8; `callers` of `B.go` = line 6, missing 8. Same on all builds.

- **T15 medium. With only `main`/`types` in package.json, entry points don't follow re-exports.** neverthrow has
  `main: dist/index.cjs.js`, `types: dist/index.d.ts`, no `exports`, and src/index.ts is all `export { … } from
  './result'`: ENTRY is 0 (expected 9 functions). 5023488 newly reads `main`/`types` (fixtures `ts-main-cjs`,
  `ts-main-plain`, `ts-main-types` with the function declared in index.ts: right on 5023488, null on the two older
  builds), but `ts-main-reexport` (`export { a } from './lib'`), `ts-main-reexport-star` (`export *`) and
  `ts-main-reexport-local` (import, then `export { a }`) are all null. The same re-export behind an `exports`
  field (`ts-exports-reexport`) is right. Not one of neverthrow's 10 queries, so not counted.

- **R14 high. Rust answers are silently empty inside feature-gated code when the dependencies aren't downloaded,
  even for default features.** itertools gates `kmerge_impl` and `heap` behind `#[cfg(feature = "use_alloc")]`,
  on by default. Without `cargo fetch`, `definition` of `HeadTail::new` and `heapify`, `uses` of `heap` and
  `references` of `KMergeByLt` (4 queries) came back empty; after `cargo fetch` all 4 are right. Cause: the offline
  `cargo metadata` fails, and the fallback in crates/language-rust/src/manifest_graph.rs builds a ProjectJson with
  no cfg features at all. Fixture `rs-cfg-default-offline`:

  ```toml
  [features]
  default = ["a"]
  a = []

  [dependencies]
  no-such-crate-for-codemod-fixture = "1"   # anything not in the local cache
  ```

  ```rust
  // src/lib.rs
  #[cfg(feature = "a")]
  mod gated;           // gated.rs: pub fn g() { let x = helper(); x + 1 }  fn helper() -> u32 { 2 }
  mod plain;           // plain.rs: same shape, not gated
  ```

  `definition` of `helper` in gated.rs, `uses` of `x` and `references` of gated `helper` are empty; the same
  queries in plain.rs are right, and `callers` of `g` is right. Without the bad dependency (`rs-cfg-default-direct`,
  and `rs-cfg-default-chain` with `default = ["b"]`, `b = ["a"]`) all 5 queries are right. Same on all 3 builds.
  Earlier Rust waves ran without `cargo fetch` too, so some earlier Rust misses may be R14; R13 (hyper) is not,
  since hyper's gated code is off by default.

- **R15 high. A nested Cargo workspace (excluded from the root, with its own `[workspace]`) isn't loaded.** rustls'
  root workspace has `exclude = ["fuzz"]`; fuzz/Cargo.toml has `[workspace] members = ["."]` and depends on
  `../rustls` by path. `callers` of `fuzz_deframer`, `fuzz_message`, `fuzz_fragmenter` and `server_verifier`
  miss every call in fuzz/, and `definition` from fuzz/ files (a plain `use rustls::internal::fuzzing::fuzz_deframer`
  included) is empty: 7 of rustls' 10 queries. Fixture `rs-nested-workspace`:

  ```toml
  # Cargo.toml
  [workspace]
  members = ["core"]
  exclude = ["tool"]

  # tool/Cargo.toml
  [dependencies]
  core_lib = { path = "../core" }
  [workspace]
  members = ["."]
  ```

  ```rust
  // tool/src/main.rs
  use core_lib::parse;
  fn main() { let n = parse("hello"); }   // definition of parse: empty; callers of parse miss this call
  ```

  `callers` and `references` of `core_lib::parse` find only the call inside core. Same on all 3 builds.
  `RaWorkspace::load` discovers a single manifest from the target root, so the excluded workspace is never loaded.

- **T16 high for repos linked by project references. Packages linked only by tsconfig `references` don't resolve
  each other's imports.** vscode-languageserver-node has no `workspaces` field; its root tsconfig.json references
  9 packages, and `npm run symlink` links them into node_modules after install. Every import of a sibling package
  (`'vscode-languageserver-protocol/node'`, `'vscode-jsonrpc'`) stops at the import binding: 6 of its 10 queries.
  Fixture `ts-project-refs-refs`:

  ```jsonc
  // tsconfig.json
  { "files": [], "references": [{ "path": "./pkg-a" }, { "path": "./pkg-b" }] }
  // pkg-a/package.json: "name": "pkg-a", "exports": { ".": { "types": "./lib/index.d.ts", ... } }
  // pkg-b/tsconfig.json: "references": [{ "path": "../pkg-a" }]
  ```

  ```ts
  // pkg-b/src/index.ts
  import { hello } from 'pkg-a'
  export function run() { return hello('x') }   // definition of hello: the import line; callers of hello: 0
  ```

  The same files plus `"workspaces": ["pkg-a", "pkg-b"]` in the root package.json (`ts-project-refs-workspaces`)
  are right. Same on all 3 builds.

## Known findings seen again

- **X1**: itsdangerous `callees` of `Serializer.dumps` is 0 (`obj: t.Any` plus a `# type: ignore[...]` comment).
- **P11**: pluggy `callers` of `PluginManager.register` 144 of 147, missing calls in docs/examples.
- **P2**, sharper repro: pluggy `sources` of `hook` at _manager.py:258 answers 240 (killed by the loop) and 251,
  and misses 249 at the top of the loop body. Fixture `py-sources-loop-kill`:

  ```python
  def k(obj):
      h = obj.a            # 20
      for _ in range(3):
          h = obj.b        # 22
      print(h)             # sources: [20]; expected {20, 22} (the loop may not run)

  def f(obj):
      h: int | None = obj.a    # 2
      for _ in range(3):
          h = getattr(obj, "b")  # 4
      if h is None:
          h = 0              # 6
      print(h)               # 5023488: [2, 6]; 81d2c95, 03a137a: [2]; expected {2, 4, 6}
  ```

- **T6**: radash entry points miss its 8 overloaded exports (max, min, sum, zip, all, chain, compose, inRange).

## Gaps seen in wave 5 (not counted wrong)

- itertools `callees` of `kmerge_by`: `into_iter` and `size_hint` on generic `I` list every in-crate impl (53
  `type` edges), as in rayon.
- neverthrow `callees` of `Ok.andThrough`: no edge for `.map` on the result of `f: any`.
- itsdangerous `callers` of `derive_key` / `verify_signature` miss test calls on untyped pytest fixture parameters.
- radash `isArray = Array.isArray` has no entry point.
- walkdir src/dent.rs and src/oldlib.rs aren't modules of the crate; queries there answer 0, which is right.

## Fixtures added in wave 5

| Fixture | Finding | Expected | 81d2c95 | 03a137a | 5023488 |
|---|---|---|---|---|---|
| py-self-method-def | P16 | def of `self.helper()` and of `h.helper()` with `h: E \| None` local | empty, empty | same | same |
| py-sources-loop-kill | P2 | sources in `k` = {20, 22}; in `f` = {2, 4, 6} | [20]; [2] | [20]; [2] | [20]; [2, 6] |
| ts-union-method-def | T13, T14 | def on union and for-of receivers; callers of A.go = 4 | empty; 2 | same | same |
| ts-union-method-def b.ts | T7 | sources of `acc` = the reassignment | declaration only (3 of 3) | same | same |
| ts-main-cjs, ts-main-plain, ts-main-types | (T15 control) | entry `m#a` | null | null | right |
| ts-main-reexport | T15 | entry through `export { a } from` | null | null | null |
| ts-main-reexport-star, ts-main-reexport-local | T15 | entry | null | not run | null |
| ts-exports-reexport, ts-export-alias-twice | controls | entry | right | not run | right |
| rs-cfg-default-direct, rs-cfg-default-chain | R14 controls | 5 queries in gated code | right | right | right |
| rs-cfg-default-offline | R14 | same 5 queries | 3 empty | 3 empty | 3 empty |
| rs-nested-workspace | R15 | callers of `parse` = 2; def from tool/ | 1; empty | same | same |
| ts-project-refs-refs | T16 | def of `hello` in pkg-b; callers = 1 | import line; 0 | same | same |
| ts-project-refs-workspaces | T16 control | same | right | right | right |

# Reruns of waves 3 to 5 on fixes-3 (552741a) and fixes-4 (171cd09)

Same specs and targets as waves 3 to 5, run on three builds from a clean start: **5023488** (the build those waves
were graded on), the head of `dev/2.2.2-semantic-fixes-3` at **552741a**, and the head of
`dev/2.2.2-semantic-fixes-4` at **171cd09** (based on 552741a, 12 commits). Every answer that changed from 5023488
was graded by hand; the fresh 5023488 run matches the logs the earlier waves were graded on. Logs in
`logs-r5023488/`, `logs-r552741a/`, `logs-r171cd09/`.

**Result on fixes-4: wave 3 73 right of 80 (+7), wave 4 57 of 70 (+1), wave 5 56 of 80 (no change).** On fixes-3:
67, 57, 56. No answer got worse on either build.

| Repo | Wave | 5023488 | 552741a | 171cd09 | What changed |
|---|---|---|---|---|---|
| jinja | 3 | 6 | 7 | 7 | q2 refs of `select_autoescape` now include the `__init__.py` re-export (P5) |
| sqlmodel | 3 | 9 | 9 | 10 | q7 callers of `Field` inside `Annotated[...]` (P14) |
| h3 | 3 | 8 | 8 | 10 | q4 def through the package's own name to src (T9); q8 callers of `H3.register` = 7 (T10) |
| elysia | 3 | 7 | 7 | 9 | q9 callers of `onError` (T11 for `new Elysia()` receivers, T12 long chains); q10 def through own name (T9) |
| mdBook | 3 | 8 | 8 | 9 | q2 callees reach the 2 `Renderer` impls declared in a fn body and in tests (R11) |
| httpie, ripgrep, thiserror | 3 | 28 | 28 | 28 | |
| jotai | 4 | 9 | 10 | 10 | q6 overloaded `atom` is an entry point (T6) |
| marshmallow, werkzeug, uvicorn, ofetch, hyper, rayon | 4 | 47 | 47 | 47 | |
| all 8 | 5 | 56 | 56 | 56 | itertools counted before `cargo fetch` as in wave 5 (60 with deps fetched, as rerun) |

Also on fixes-4: jinja q9 gains the `get_spontaneous_environment` caller (P13) but still misses the P9 loop calls;
mdBook q10 gains `pre.run(...)` on a `&dyn Preprocessor` but still misses the `IndexMap` values loop (R10).

Fixtures that now pass on fixes-4: py-typevar-return (P13), py-call-in-annotation (P14), ts-self-reference-cond and
ts-self-reference-dist-flat (T9), ts-ctor-cast-declare q6/q7 (T10), ts-callback-param (T11), ts-long-chain (T12),
rs-nested-workspace (R15). Still failing: rs-cfg-default-offline (R14), ts-main-reexport (T15),
ts-project-refs-refs (T16), ts-union-method-def (T13, T14, T7), py-self-method-def (P16), py-self-attr-def (P15),
py-sources-loop-kill (P2).

## What is left of the fixed findings

- **T11 rest (now T18) medium. A callback parameter still has no type when the receiver's type has type arguments.**
  elysia q2 still misses 2 of 4 (`group.test.ts:230`, `guard.test.ts:191`): there the receiver is
  `new Elysia().decorate(...).state(...)...`, an `Elysia<...>` with arguments. Fixture `ts-callback-block`, src/use.ts:

  ```ts
  const plain = new App();
  plain.group("/v5", (app) => app.decorate("g"));   // fixes-4: right
  const typed: App<{ x: 1 }> = new App();
  typed.group("/v6", (app) => app.decorate("h"));   // fixes-4: def empty, not a caller
  new App().decorate("y").group("/v3", (app) => app.decorate("e"));  // same (decorate returns App<T & {...}>)
  ```

  callers of `decorate`: 3 of 11 on 5023488, 7 of 11 on fixes-4.

- **R15 rest high. A nested workspace whose own dependencies aren't in the local cargo cache is still skipped.**
  On fixes-4, rustls' fuzz/ workspace (which needs libfuzzer-sys) still answers nothing: rustls stays 4/10. After
  `cargo fetch` in fuzz/, the 3 `definition` queries are right (7/10). Fixture `rs-nested-bin`: three nested
  workspaces excluded from the root, each calling `core_lib::parse`; `tool/` (no outside deps) is found on fixes-4,
  `tool2/` and `tool3/` (one dependency on a crate that isn't downloaded) are not: callers = 2 of 4, def from tool2
  or tool3 empty.

- **R16 high (new). `callers` misses a call inside a macro invocation at the top level of a file.** The 4 remaining
  rustls misses after fetching are calls inside libfuzzer's `fuzz_target!(|bytes| fuzz_deframer(bytes));`. `definition`
  and `references` see them; `callers` doesn't. Fixture `rs-macro-caller`, src/lib.rs:

  ```rust
  macro_rules! target {
      (|$x:ident: $t:ty| $body:expr) => {
          pub extern "C" fn run_target(data: *const u8, len: usize) { let $x: $t = /* ... */; $body; }
      };
  }
  target!(|s: &str| parse(s));         // not a caller of parse on 5023488 or fixes-4
  pub fn direct() -> usize { parse("a") }   // found
  ```

# Sixth wave: 8 more repos on fixes-3 and fixes-4

Binaries: `dev/2.2.2-semantic-fixes-3` at **552741a** for the 5 Python and TypeScript repos, then
`dev/2.2.2-semantic-fixes-4` at **171cd09** for all 8 (the 5 give the same answers on both). Same method: 10
point queries per repo, each checked by hand with `rg` and reading the code. Logs in `logs-w6/` (552741a) and
`logs-w6/r171cd09/`, notes in `notes/`.

The 3 Rust repos were first run as cloned, like every earlier wave. In all 3, `cargo metadata --offline` fails
because a bench or CLI member needs crates that aren't downloaded, and between 1 and 5 `definition` and
`references` answers came back empty. They are scored after `cargo fetch` (as itertools was in wave 5), and the
offline result is listed beside them (R14 below).

**Result on fixes-4: 75 right of 80** (Rust after `cargo fetch`; 66 before). 2 new findings (P17, T17).

| Repo | Lang | Commit | Right | Wrong (finding) | Wall |
|---|---|---|---|---|---|
| attrs | Python | d58e3a2 | 9 | q10 P16 | 0.3s |
| black | Python | 6afc958 | 8 | q9 **P17**, q10 P15 | 0.9s |
| structlog | Python | 41cbe4d | 10 | | 0.2s |
| valibot | TS | b9ca45a | 9 | q6 T7 | 2.6s |
| xstate (pnpm workspace) | TS | 6a71496 | 9 | q9 **T17** | 1.5s |
| regex (7-crate workspace) | Rust | fde4946 | 10 | (9 before `cargo fetch`: q2 R14) | 65s |
| nom | Rust | 51c3c4e | 10 | (7 before `cargo fetch`: q2, q4, q8 R14) | 73s |
| crossbeam (crate nested in a member's folder) | Rust | 58a39b3 | 10 | (5 before `cargo fetch`: q1, q2, q3, q9, q10 R14) | 85s |

Worth noting as right: valibot's overloaded `pipe` and `object` are entry points and callers of `pipe` = 473 (the
fixes-3 overload fix, T6, on a big repo); xstate's preconstruct packages map `dist/` exports back to `src/` (52
entries) and callers of `restoreActor` reach 243 calls across 8 packages; crossbeam's `let (tx, rx) = new(cap);
tx.send(..)` resolves through a tuple return (the shape xstate fails on in TS).

## New findings in wave 6

- **P17 medium. `definition` of a class call answers an inherited `__new__` instead of the class, and `callers` of
  that `__new__` is 0.** black linegen.py:617 `Node(syms.atom, ...)` answers blib2to3/pytree.py:67 `Base.__new__`
  instead of `class Node` (217). Same on 81d2c95, 5023488, 552741a and 171cd09. Fixture `py-ctor-new-def`, app.py:

  ```python
  class Base:
      def __new__(cls, *args, **kwds): ...
  class Node(Base):
      def __init__(self, x): ...
  Node(1)      # def -> Base.__new__ (line 2); expected class Node. callers of __new__ = 0
  Plain(1)     # class without __new__: def -> class Plain, right
  ```

- **T17 medium. `definition` and `callers` miss a method call on an element of a tuple or array of xstate's
  `Actor`.** xstate-react useActorRef.ts:198: `const [actorRef, setActorRef] = useIdleActorRef(...)` (returns
  `[Actor<TLogic>, ...]`), then `actorRef.subscribe(...)`: def empty, expected createActor.ts:1267, and callers of
  `Actor.subscribe` (316 found) miss this call and useActor.ts:63. In the repo, `f(): Actor<any>` works while
  `f(): [Actor<any>]`, `f(): Actor<any>[]` and `t[0].subscribe()` don't. Not reproduced small: 6 fixtures under
  `ts-tuple-destructure` and `ts-tuple-cross-package` (local, cross-package, generic and re-exported classes in
  tuples and arrays) all work, so the repro is in-repo:
  `def xstate packages/xstate-react/src/useActorRef.ts:198 subscribe` (spec `xstate.json` q9).

- **R14 wider high. Before `cargo fetch`, Rust repos whose workspace has a member with undownloaded deps lose
  `definition` and `references` far from that member.** 3 of 3 new Rust repos: regex (`.build(&pattern)` in
  src/builders.rs:82), nom (refs of `parse_expr`, def of `map`, uses of `if_inner`, all in examples/), crossbeam (5
  queries, including def of `crossbeam::epoch::pin()` in tests/subcrates.rs). All right after `cargo fetch`.
  Not reproduced small: `rs-offline-example` (examples, tests and an undownloadable dev-dependency) works offline,
  and so did a copy with a workspace member that needs an undownloadable crate. Repro: clone crossbeam at 58a39b3
  with an empty `~/.cargo/registry`, then `def crossbeam/tests/subcrates.rs:24 pin` is empty.

## Fixtures added in wave 6 and with the reruns

| Fixture | Finding | Expected | 5023488 | 552741a | 171cd09 |
|---|---|---|---|---|---|
| py-ctor-new-def | P17 | def of `Node(1)` = class Node; callers of `__new__` = 2 | `__new__`; 0 | same | same |
| ts-tuple-destructure (6 specs), ts-tuple-cross-package | T17 controls | def through tuple and array elements | right | right | right |
| ts-callback-block | T18 | callers of `decorate` = 11 | 3 | not run | 7 |
| rs-nested-bin | R15 rest | callers of `parse` = 4; def from tool/, tool2/, tool3/ | 1; empty x3 | not run | 2; right, empty, empty |
| rs-macro-caller | R16 | callers of `parse` = 2 | 1 | not run | 1 |
| rs-offline-example | R14 control | def from examples/ and tests/ offline | right | not run | right |

# Seventh wave: 6 more repos on fixes-4

Binary: `dev/2.2.2-semantic-fixes-4` at **171cd09**. Same method: 10 point queries per repo, each checked by hand
with `rg` and reading the code. Logs in `logs-w7/`, notes in `notes/`. The 2 Rust repos were run before and after
`cargo fetch` (`logs-w7/offline/` and `logs-w7/`); both gave the same answers this time. Every new fixture was
also run on 5023488, with the same answers as on 171cd09.

**Result: 53 right of 60.** 5 new findings (P18, P19, P20, T19, T20).

| Repo | Lang | Commit | Right | Wrong (finding) | Wall |
|---|---|---|---|---|---|
| tenacity | Python | 72a0d43 | 7 | q3 **P19**, q7 **P18**, q8 **P19** + **P20** | 0.2s |
| cattrs | Python | 150d96f | 10 | | 0.3s |
| superjson | TS | 84d65e8 | 9 | q3 **T19** | 0.1s |
| kysely | TS | 5ebdf05 | 8 | q2, q3 **T20** | 0.5s |
| indexmap | Rust | ddc9390 | 9 | q7 R13 | 36s |
| ureq | Rust | d111acf | 10 | | 38s |

Worth noting as right: kysely has two functions named `createSelectQueryBuilder`; callers of the real one include
parse-utils.ts:20, which calls it through `import { createSelectQueryBuilder as newSelectQueryBuilder }`, and the
other one rightly has 0. indexmap's free fn `update_index` and the `OccupiedEntry::update_index` method stay apart in
both callers and def, and callers of `Core::insert_full` leave out the `IndexMap`/`IndexSet` methods of the same
name. ureq's `def next.handle` picks `MiddlewareNext::handle`, not the blanket `impl Middleware for F`.

## New findings in wave 7

- **P18 medium. A property's return annotation is lost when its body returns an attribute of something untyped.**
  tenacity `_begin_iter` calls `self.iter_state.reset()`; `iter_state` is `@property def iter_state(self) ->
  IterState: ... return self._local.iter_state` (a `threading.local`). `callees` misses `IterState.reset`. Fixture
  `py-attr-type-call`, app.py:

  ```python
  class R3:
      def __init__(self):
          self._local = threading.local()
      @property
      def ls(self) -> DState:
          return self._local.ls
      def go3(self):
          self.ls.reset()     # callees miss DState.reset; with `return DState()` it works
  ```

- **P19 medium. Calling an attribute typed `type[X]` doesn't give an `X`.** tenacity:
  `retry_error_cls: type[RetryError]` is stored on `self` in `__init__`, then `retry_exc =
  self.retry_error_cls(fut); retry_exc.reraise()`: def of `reraise` is empty. Same fixture:

  ```python
  class R:
      def __init__(self, err_cls: type[Err] = Err):
          self.err_cls = err_cls
      def go(self):
          e = self.err_cls()
          e.reraise()          # def empty; expected Err.reraise
          cls: type[Err] = Err
          f = cls()
          f.reraise()          # local `type[X]` works
  ```

- **P20 medium. `callers` ignores the type of an `except X as e` name, though `definition` resolves it.**
  tenacity tests 2013 and 2033 `except tenacity.RetryError as retry_err: retry_err.reraise()` are missing from
  callers of `RetryError.reraise` (0 found). Fixture `py-except-as`:

  ```python
  def f():
      try: ...
      except Err as e:
          e.reraise()          # def -> Err.reraise, right; callers of Err.reraise = 0
  ```

- **T19 medium. Callback parameters get no type when the callback goes to a free function.** The fixes-4 fix for
  callback params covers method calls only. superjson transformer.ts:301, 305, 319 (`(clazz, superJson) =>
  superJson.classRegistry...` passed to `compositeTransformation`) are missing from refs of `classRegistry` (4 of
  7). Fixture `ts-generic-callback`:

  ```ts
  function plain(fn: (v: number, ctx: Ctx) => number) { return fn; }
  plain((v, ctx) => ctx.lookup("e") ?? v);   // def of lookup empty; same with generics
  new Ctx().lookup("f");                     // right
  function named(ctx: Ctx) { return ctx.lookup("g"); }   // right
  ```

- **T20 high for kysely. Methods of an object literal wrapped in a generic call are invisible.** Every kysely
  operation node is `export const XNode: XNodeFactory = freeze<XNodeFactory>({ method(...) {...} })`. Def of
  `SelectQueryNode.cloneWithSelections(...)` from select-query-builder.ts:2247 is empty, and callers of the
  implementation (select-query-node.ts:121) are 0 (rg: 3). Fixture `ts-object-factory`:

  ```ts
  export const Plain = { create(n: number) { return n + 1 } };
  export const Typed: Factory = { create(n) { return n + 2 } };
  export const Frozen: Factory = freeze<Factory>({ create(n) { return n + 3 } });
  export const FrozenInfer = freeze({ create(n: number) { return n + 4 } });
  Plain.create(1);        // def and callers right
  Typed.create(1);        // callers right, def empty
  Frozen.create(1);       // def -> Factory.create (interface), callers of the impl 0
  FrozenInfer.create(1);  // def empty, callers 0
  ```

- **R13 again (indexmap).** refs of `erase_indices` miss the call in `#[cfg(feature = "rayon")] fn par_drain`
  (rayon is off by default), while `callers` of the same fn lists it.

## Fixtures added in wave 7

| Fixture | Finding | Expected | 5023488 | 171cd09 |
|---|---|---|---|---|
| py-attr-type-call | P18, P19 | callees of go3 include DState.reset; def of `e.reraise()` = Err.reraise | missing; empty | same |
| py-except-as | P20 | callers of Err.reraise = 1, Remote.reraise = 1 | 0, 0 | same |
| ts-generic-callback | T19 | def of `ctx.lookup` in 5 callbacks; callers of lookup = 7 | empty x5; 2 | same |
| ts-object-factory | T20 | def of 4 `.create(1)` calls; callers of each impl = 1 | right, empty, interface, empty; 1, 1, 0, 0 | same |

# Eighth wave: 6 more repos on fixes-4

Binary: `dev/2.2.2-semantic-fixes-4` at **171cd09** (still the branch tip at 02:20Z). Same method. Logs in
`logs-w8/` (Rust before `cargo fetch` in `logs-w8/offline/`; same answers both ways), notes in `notes/`.

**Result: 55 right of 60.** 1 new finding (P21), 1 low one not reduced (P22), and P19 again in rq.

| Repo | Lang | Commit | Right | Wrong (finding) | Wall |
|---|---|---|---|---|---|
| rq | Python | b157f6d | 9 | q1 P19 | 0.9s |
| more-itertools | Python | a54fa18 | 6 | q1, q4, q6 **P21**, q7 **P22** | 0.4s |
| ts-pattern | TS | 05e20b6 | 10 | | 0.5s |
| remeda (npm workspace) | TS | 800d4e8 | 10 | | 0.4s |
| bytes | Rust | 67edc2b | 10 | | 24s |
| semver | Rust | 9e60e4c | 10 | | 25s |

Worth noting as right: remeda has two `isDeepEqual` functions (public, and an internal one the public one imports
under another name) and callers keep them apart (103 vs 6). semver's three `parse`, two `matches` and five
`FromStr` impls all resolve to the right type, and callers of the unused `Comparator::matches` is 0. bytes picks the
non-loom `from_static` out of two `#[cfg]` copies. ts-pattern's tests call `isMatching` through `../src`, while the
examples/ folders import the npm release, and only the former are listed.

## New findings in wave 8

- **P21 high for libraries that re-export with `*`. `callers` misses calls made through a package's
  `from .module import *`, though `definition` follows it.** more-itertools' `__init__.py` is `from .more import *`
  and `from .recipes import *`, and the tests call `mi.consume(...)`, `mi.take(...)`, `mi.sliding_window(...)`:
  callers of those three find 3 of 9, 3 of about 28, and 0 of 3. Fixture `py-star-reexport`:

  ```python
  # pkg/__init__.py
  from .a import *            # with `from .a import consume, batched` all 3 calls are found
  # tests/test_a.py
  import pkg as m
  from pkg import consume
  m.consume([1, 2])           # def -> pkg/a.py consume, right; not in callers
  consume([3])                # not in callers either
  ```

  `.pyi` stubs beside the modules make no difference (`py-star-reexport-pyi`).

- **P22 low, not reduced. `definition` of a conditionally defined function lands on its `.pyi` stub.** more-itertools
  `mi.batched(...)` answers recipes.pyi:184; the code is recipes.py:957, a `def batched` under
  `if hexversion >= 0x30D00A2:` with `batched = _batched` in the else. The same shape in the fixture (with
  `sys.version_info`) lands on the `.py`. Repro in-repo: `def tests/test_recipes.py:1099 batched`.

- **P19 again (rq).** `self.queue_class = queue_class if queue_class else Queue` (param `type[Queue] | None`), then
  `queue = self.queue_class(...)`; `queue._enqueue_job(...)` at scheduler.py:275 is missing from callers.

## Fixtures added in wave 8

| Fixture | Finding | Expected | 5023488 | 171cd09 |
|---|---|---|---|---|
| py-star-reexport | P21 | callers of consume = 3, of batched = 1 | 1, 0 | same |
| py-star-reexport-pyi | P21 | same, with `.pyi` stubs | 1, 0 | same |
| py-star-reexport-explicit | P21 control | same, explicit re-export | 3, 1 | same |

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

# Tenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w10/` (Rust before `cargo fetch` in `logs-w10/offline/`), fixtures run on all three builds in `logs-w10/fx/`.

**Result: 50 right of 60.** Rust scored after `cargo fetch` (toml is 5/10 as cloned, R14). 4 new findings
(P24, P25, P26, T23) and a wider R17. The 4 Python/TS repos were also run on 171cd09: same answers except tqdm q10
(P16, fixed in 24b7326), so 171cd09 would score 49.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| dateutil | Python | 261e291 | 7 | q6 **P24**, q9 **P25**, q10 **P26** | 0.5s |
| tqdm | Python | 9cf5a12 | 9 | q6 P25 | 0.3s |
| io-ts | TS | 864a3a2 | 8 | q7 T7, q10 **T23** | 0.4s |
| class-transformer | TS | a2734a5 | 9 | q7 T7 | 0.3s |
| parking_lot | Rust | 85827ff | 8 | q6 R17 (cfg type alias), q7 R8 | 28.7s |
| toml (crates/* workspace) | Rust | bb7cf00 | 9 (5 as cloned) | q7 R8 (as cloned also q1, q2, q3, q9: R14) | 77.9s |

## New findings in wave 10

- **P24 medium. A class nested inside a class is invisible.** dateutil q6: `self._result()` inside `_timelex`'s
  parser. Fixture `py-nested-class-self`, app.py:

  ```python
  class P:
      class R(Base):
          def mark(self): return 1
      def run(self):
          r = self.R(); r.mark()     # callees of run = 0, def of mark empty
          s = P.R(); s.mark()        # same
  ```

  callers of `R.mark` = 0 (expected 2). Same on 5023488, 171cd09 and 24b7326.

- **P25 medium. Calls on a callable instance don't reach `__call__`.** dateutil q9 (`parser.parse` is a `_parser()`
  instance), tqdm q6 (`self._ema_dn(dn)` where `_ema_dn = EMA(...)`). Fixture `py-callable-instance`:

  ```python
  class _Parser:
      def __call__(self, s): return self._parse(s)
  parsestr = _Parser()
  # tests/test_a.py
  parsestr("x")       # def gives __call__ (right), but callers of __call__ = 0
  p = impl._Parser(); p("y")   # also not a caller
  ```

- **P26 medium. A package-level `def __getattr__` (lazy submodules) hides `from top import sub`.** dateutil q10.
  Fixture `py-subpkg-import`:

  ```python
  # src/top/__init__.py
  __all__ = ["sub"]
  def __getattr__(name): return importlib.import_module("." + name, __name__)
  # tests
  from top import sub; sub.helper()   # def empty
  import top.sub; top.sub.helper()    # def right
  ```

  Without the `__getattr__` (fixture `py-subpkg-import-plain`) all 4 defs are right on every build. `callers` of `helper` misses `sub.helper()` in both fixtures (P21).

- **T23 medium. `def` of a property is empty when the object is annotated with an interface.** io-ts q10
  (`PathReporter.report(...)`). Fixture `ts-object-prop-def`:

  ```ts
  export interface Reporter<A> { readonly report: (x: number) => A }
  export const Annotated: Reporter<string> = { report: fold(1) }
  export const Plain = { report: fold(2) }
  Annotated.report(1)   // def empty (expected the `report:` property on that line)
  Plain.report(2)       // right
  ```

  Same on all three builds.

- **R17 wider: a `#[cfg]` type alias fans out to every branch.** parking_lot q6: `GuardMarker::new()` lists both
  `GuardSend::new` and `GuardNoSend::new`. Fixture `rs-cfg-type-alias` (feature `send` off):

  ```rust
  #[cfg(feature = "send")]      type Marker = Send_;
  #[cfg(not(feature = "send"))] type Marker = NoSend;
  pub fn make() -> Marker { Marker::new() }   // callees: NoSend::new and Send_::new (expected only NoSend::new)
  ```

  `def` is right (NoSend::new); callers of `Send_::new` = 1 (expected 0). Same on all three builds.

## Fixtures added in wave 10

| Fixture | Finding | 5023488 | 171cd09 | 24b7326 |
|---|---|---|---|---|
| py-nested-class-self | P24 | fails | fails | fails |
| py-callable-instance | P25 | fails | fails | fails |
| py-subpkg-import | P26 | fails | fails | fails |
| py-subpkg-import-plain | control | right | right | right |
| ts-object-prop-def | T23 | fails | fails | fails |
| rs-cfg-type-alias | R17 | fails | fails | fails |

# Reruns of waves 3 to 9 on the fixes-4 tip (24b7326)

Same specs and targets, run on **24b7326** (head of `dev/2.2.2-semantic-fixes-4`, 7 commits past 171cd09) and, for
Rust, on 171cd09 again with today's cargo cache, so both builds see the same downloaded crates. Rust was run twice per
build: with the cargo cache (how waves 6 to 9 were scored) and "as cloned" with an empty `CARGO_HOME` (how waves 3 to
5 were scored, and the "before `cargo fetch`" numbers in later waves). Every answer that changed was graded by hand.
Logs in `logs-r24b7326/`, `logs-r24b7326-offline/`, `logs-r171cd09-now/` (+ `-now-regex`), `logs-r171cd09-offline/`.

**No answer got worse. 19 more right across waves 3 to 9 (413 → 432 of 510).**

| Wave | Answers | 171cd09 | 24b7326 | What changed |
|---|---|---|---|---|
| 3 | 80 | 73 | 73 | |
| 4 | 70 | 57 | 58 | werkzeug q6 `adapter.match()` def (P15) |
| 5 | 80 | 56 | 70 | vscode-languageserver-node 4 → 10 (T16); pluggy q4, q10 and itsdangerous q4 (P16); itertools as cloned 6 → 10 (R14); rustls as cloned 4 → 5 (R15) |
| 6 | 80 | 75 | 77 | attrs q10 (P16), black q10 (P15). As cloned: crossbeam 4 → 7 (wave 6 said 5; q4 also missed the tests/subcrates.rs call, now counted), nom 7 → 10, regex 9 → 10 |
| 7 | 60 | 53 | 53 | |
| 8 | 60 | 55 | 55 | |
| 9 | 60 | 44 | 46 | arrow q10, loguru q10 (P16). As cloned: chrono 8 → 9, once_cell 6 → 9 |
| 10 | 60 | 49 | 50 | tqdm q10 (P16); Rust part not rerun on 171cd09 |

With the cargo cache, every Rust answer is the same on both builds. The Rust gains are all in the "as cloned" runs.

## The four repos asked about

| Repo | 171cd09 | 24b7326 | Still wrong |
|---|---|---|---|
| vscode-languageserver-node | 4 | **10** | nothing |
| itertools (as cloned) | 6 | **10** | nothing; same as after `cargo fetch` |
| rustls | 4 as cloned, 7 with fuzz deps fetched | 5 as cloned, 7 fetched | q1, q2, q4, q9: calls inside `fuzz_target!(...)` (R16). As cloned also q7, q10 (below) |
| hyper | 5 | 5 | q1, q2, q4, q5, q6 (R13). No commit in 171cd09..24b7326 touches non-default features |

## Fixed findings (fixtures now right on 24b7326, wrong on 171cd09)

- **P15, P16** `py-self-attr-def` and `py-self-method-def`: def of `self.helper()`, `h.helper()` with `h: E | None`,
  `self.url_map.bind()`, `adapter.match()`. `py-self-alias-def` q1 (`a = self; a.helper()`) too; q3 (`self.__class__()`,
  P23) still fails.
- **T15** `ts-main-reexport`, `-local`, `-star`: entry points through a package `types` barrel.
- **T16** `ts-project-refs-refs`: def and callers across tsconfig project references.
- **R14** `rs-cfg-default-offline`: default features kept as cloned.

## New finding

- **R18 medium. As cloned, an optional path dependency turned on through a feature (`"sub/std"`) is dropped.**
  crossbeam as cloned still misses `crossbeam::epoch::pin()` in tests/subcrates.rs (q3 def empty, q4 and q9 one call
  short). The root crate has `std = ["crossbeam-epoch/std", ...]` and `crossbeam-epoch = { path = ..., optional = true }`.
  Fixture `rs-offline-optional-dep`:

  ```toml
  [features]
  default = ["std"]
  std = ["sub/std"]          # this also turns on the optional `sub`
  [dependencies]
  sub = { path = "sub", default-features = false, optional = true }
  itoa = "=1.0.15"           # any crate that isn't downloaded forces the offline fallback
  ```

  ```rust
  // src/lib.rs
  #[cfg(feature = "std")]
  pub use sub as s;
  // tests/t.rs
  root::s::pin();   // as cloned: def empty, not a caller. With itoa downloaded: right. Same on 171cd09.
  ```

- rustls as cloned q7 and q10 (`ClientConfig::builder(...)` and `config.connect(...)` in fuzz/fuzzers/client.rs) stay
  empty, though the fuzz crate depends on `rustls = { path = "../rustls", default-features = false, features = ["std"] }`
  and `builder` is `#[cfg(feature = "std")]`. Two fixtures with that shape (`rs-offline-path-features`,
  `rs-offline-path-features-depfeat`) are right on 24b7326 (wrong on 171cd09), so this isn't reduced yet.

- **M1 medium. regex needs about 11 GB of memory.** Peak RSS of the `codemod workflow run` process on regex (7-crate
  workspace, deps fetched), sampled every 0.5s: 11,271 MB on 24b7326, 11,334 MB on 171cd09. On a 4 vCPU / 15 GB machine,
  running regex next to one other Rust repo got the codemod process killed for lack of memory (exit 137). Not
  reduced; repro: `codemod workflow run` with the regex spec on `rust-lang/regex` fde4946.
  **On 666ca9d44 the peak is 3,537 MB** (same answers); see "M1 on 666ca9d44" further down.

# Eleventh wave: 5 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w11/` (Rust before `cargo fetch` in `logs-w11/offline/`, the Python and TS repos on 171cd09 in
`logs-w11/r171cd09/`), fixture logs in `logs-w11/fx/`. Per-repo notes in `notes/`.

**Result: 37 right of 50.** Both Rust repos give the same answers as cloned and after `cargo fetch`. On 171cd09
the Python and TS answers are the same except cachetools q10 (the P15/P16 fix), so 171cd09 would score 36.
New findings: P27, P28, T24, T25, R20; P21 is wider; R13 is narrowed to two small fixtures.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| cachetools | Python | e1d6511 | 7 | q1 **P27**, q4 **P28**, q8 P21 | 0.3s |
| humanize | Python | 4816b46 | 10 | | 0.1s |
| swr (pnpm workspace, bunchee) | TS | 8148ef0 | 4 | q1, q2, q4, q5, q9, q10 **T25** | 0.2s |
| log | Rust | 38d4dd4 | 6 | q4, q8, q10 R13; q7 **R20** | 25s |
| smallvec | Rust | 163eb43 | 10 | | 137s |

I also asked zustand (already in wave 1) 10 new questions (`specs/zustand-2.json`, `notes/zustand-2.md`). They are
not in the total: 6 of 10, wrong q1 and q6 (T5), q7 (T7), q9 (**T24**). T5 is smaller than in wave 1: all 8 real
calls of `createStoreImpl` are found and the extra direct calls are gone, but 33 bogus `callback` edges remain
wherever a store is passed on (`vi.spyOn(api, 'setState')`, `Object.assign(useBoundStore, api)`).

## New findings in wave 11

- **T25 high for swr. With tsconfig `rootDir: "./"`, package exports under `dist/` don't map back to `src/`.**
  swr's package exports point at `./dist/<name>/index.mjs` (built by bunchee from `src/<name>/index.ts`) and its
  tsconfig has `rootDir: "./"`, `outDir: "./dist"`. The tool maps `dist/index/index.mjs` to `./index/index.ts`,
  which doesn't exist, and doesn't fall back to `src/`. Every test imports `swr`, `swr/infinite` or
  `swr/_internal` by name, so 6 of 10 answers lose their test half and ENTRY is 0. Fixture `ts-dist-src-rootdir`:

  ```jsonc
  // package.json
  { "name": "pkg", "exports": { ".": { "import": { "types": "./dist/index/index.d.mts", "default": "./dist/index/index.mjs" } } } }
  // tsconfig.json
  { "compilerOptions": { "outDir": "./dist", "rootDir": "./" }, "include": ["./src/**/*"] }
  ```

  ```ts
  // src/index/index.ts
  export function hello(n: number) { return n + 1 }
  // test/a.test.ts
  import { hello } from 'pkg'
  export const t = () => hello(1)   // def of hello stops at the import; callers of hello = 0; entry points 0
  ```

  Control `ts-dist-src-norootdir` (same, no rootDir) is right. Same on 5023488, 171cd09 and 24b7326.

- **T24 medium. `def` of a member through `Pick<…>` is empty.** zustand `api.getState()` where
  `api: ReadonlyStoreApi<T>` and `type ReadonlyStoreApi<T> = Pick<StoreApi<T>, 'getState' | …>`.
  Fixture `ts-pick-member-def`:

  ```ts
  export interface Api<T> { get: () => T; set: (v: T) => void }
  type ReadApi<T> = Pick<Api<T>, 'get'>
  export function viaAlias(api: ReadApi<number>) { return api.get() }           // def empty
  export function viaPick(api: Pick<Api<number>, 'get'>) { return api.get() }   // def empty
  export function viaInterface(api: Api<number>) { return api.get() }           // def a.ts:2, right
  ```

  Same on 171cd09.

- **P27 medium. A subscripted generic constructor gives no type.** cachetools q1: `cache = TTLCache[int, int, int](maxsize=2, ttl=…)`
  then `cache.expire()` is not a caller of `TTLCache.expire`. Fixture `py-generic-ctor`: callers of `Box.get` find
  `a = Box(1); a.get()` but not `Box[int](2).get()`, nor `c: Box[int] = Box[int](3); c.get()`.

- **P28 medium. `references` of an instance attribute are empty.** cachetools q4: refs of `self.__ttl` = 0, expected
  581 and 656. Same for a plain `self.value` (fixture `py-generic-ctor` q3, q4). `def` of the attribute is right.

- **P21 wider.** cachetools q8: `import cachetools.keys` then `cachetools.keys.hashkey(0)` (7 calls in
  tests/test_cached.py) are not callers of `keys.hashkey`, though `def` of the same call is right. No star import is
  involved. Fixtures `py-stub-submodule` (with `.pyi` stubs beside the modules) and `py-stub-submodule-nopyi`:
  `pkg/__init__.py` does `from . import keys`, tests do `import pkg.keys; pkg.keys.hashkey(0)`: callers 0, def right.

- **R13 narrowed. In code behind a feature that is off, calls inside macro arguments and references to a type are
  missed; plain calls and method calls are found.** log has `default = []` and its whole `kv` module and most macro
  tests sit behind `kv`. q4: callers of `Key::from_str` finds 5 of 16, missing every call inside `assert_eq!`/`assert!`;
  q8: refs of `MaybeStaticStr` misses the 6 uses in kv/key.rs; q10: callers of `max_level` (reached through the
  `log!` macros) misses the 25 macro calls in `#[cfg(feature = "kv")]` test functions. Fixtures, each with
  `#[cfg(feature = "x")] pub mod m;` and `x` off:

  ```rust
  // rs-call-in-assert-feature, src/m.rs
  pub fn plain() -> u8 { K::mk(1).0 }             // found
  pub fn in_assert_eq() { assert_eq!(1, K::mk(2).0); }   // missed
  ```

  ```rust
  // rs-type-refs-feature-off: enum S in lib.rs, src/m.rs:
  use crate::S;                       // missed by refs of S
  pub struct K { s: S }               // missed
  pub fn mk(n: u8) -> K { K { s: S::A(n) } }   // missed
  pub fn val(k: &K) -> u8 { k.s.get() }        // callers of S::get finds this one
  ```

  Controls without the feature gate (`rs-call-in-assert`, `rs-call-in-assert-fromstr`, `rs-type-refs-feature-on`)
  find everything, macro arguments included.

- **R20 low. A package in a subfolder that isn't a workspace member and has no `[workspace]` of its own isn't
  loaded.** log q7: the only caller of `set_logger` is test_max_level_features/main.rs, a separate package that
  depends on `log` by `path = ".."` (Cargo treats it as its own root). Fixture `rs-nested-package`:

  ```toml
  # tool/Cargo.toml
  [package]
  name = "tool"
  [[bin]]
  name = "tool"
  path = "main.rs"
  [dependencies.rootlib]
  path = ".."
  ```

  `tool/main.rs` calls `rootlib::parse("hello")`: callers of `parse` lists only the in-crate call, and `def` from
  tool/main.rs is empty. Same on 171cd09. (The R15 fix covers nested folders with an explicit `[workspace]`.)

## Passing in wave 11 worth noting

- smallvec q4: callers of `from_elem` reach the 4 `check!([x; n])` sites through two macro layers
  (`check!` → `smallvec!` → `$crate::from_elem`), and q2 keeps `Global.grow(…)` (the Allocator trait) apart from
  `SmallVec::grow`.
- log q1/q2: `Level::from_usize` and `LevelFilter::from_usize` kept apart, `Self::` calls included.
- zustand-2 q8: callers of `persistImpl` go through `export const persist = persistImpl as unknown as Persist`
  (64 of 64).
- swr q6: callers of the overloaded `internalMutate` from its implementation line are right (T6 is not hit here).

# Twelfth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w12/` (Rust with an empty CARGO_HOME in `logs-w12/offline/`, the Python and TS repos on 171cd09 in
`logs-w12/r171cd09/`), fixture logs in `logs-w12/fx/`. Per-repo notes in `notes/`.

**Result: 54 right of 60.** One new finding (P29). The other 5 wrong answers are known: T7 twice and R13 three
times. Both Rust repos give the same answers offline. On 171cd09 the Python and TS answers are identical.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| packaging | Python | 08c75d0 | 10 | | 0.3s |
| filelock | Python | a1408db | 9 | q10 **P29** | 1.6s |
| valtio (tsconfig `paths` to src) | TS | 26d8ca8 | 9 | q2 T7 | 0.2s |
| nanostores (JS with hand-written .d.ts) | TS/JS | 7b86b32 | 9 | q7 T7 | 0.1s |
| petgraph (core trait rewrite) | Rust | 926546c | 8 | q1, q9 R13 | 13s |
| glob | Rust | 057cef2 | 9 | q9 R13 | 23s |

## New finding in wave 12

- **P29 medium. With `if/else` imports of the same name, `callers` and `definition` pick different branches.**
  filelock `_native/_descriptor.py` does `if sys.platform == "win32": from ._windows import lock_fd_nonblocking`
  `else: from ._unix import lock_fd_nonblocking`. `callers` of the `_unix` function misses `_descriptor.py:52, 57`.
  Fixture `py-cond-import`:

  ```python
  # pkg/cond.py
  if sys.platform == "win32":
      from ._a import f
  else:
      from ._b import f

  def use_cond():
      return f(1)   # definition: pkg/_b.py (last branch)
                    # callers of _b.f: misses this line; callers of _a.f: lists it (first branch)
  ```

  Plain `from ._b import f` and `try: from ._b import f / except ImportError: f = None` are both right. Expected:
  the call counts for both branches, or at least for the same one that `definition` picks. Same on 171cd09.

## Known findings seen again

- **T7** (TS `sources` drops reassignments). valtio `sources` of `createSnapshot` at vanilla.ts:360 gives only
  `let createSnapshot = createSnapshotDefault` (:179) and misses `createSnapshot = fn(createSnapshot)` (:437, in
  another function). nanostores (plain JS) `sources` of `stores` at computed/index.js:14 gives the parameter and
  misses `if (!Array.isArray(stores)) stores = [stores]` (:7).
- **R13** (code behind an off feature or cfg: calls inside macro arguments are missed). petgraph-core's
  `utils/testing` sits behind the `test-utils` feature, which nothing enables: `let node = DirectedGraph::node(...)`
  (:568) is found, `assert!(DirectedGraph::node(&graph, last_node).is_none())` (:581) and
  `assert_eq!(DirectedGraph::in_degree(&graph, node), ...)` (:676) are not. glob misses
  `assert!(glob(...)...)` inside a `#[cfg(windows)] fn win()` test helper (lib.rs:1198). Same shape as fixture
  `rs-call-in-assert-feature`.

## Passing, worth noting

- valtio: every test imports `valtio` or `valtio/utils`, mapped by tsconfig `paths` to src and then through two
  `export *` barrels; all callers found (proxy 407, useSnapshot 194).
- nanostores: TS tests import `../index.js`, typed by a hand-written `index.d.ts`; `callers` and `definition` land
  on the JS implementation, not the .d.ts.
- petgraph: trait default methods called as `self.x()`, `G::x(self)` under a `G: DirectedGraph` bound, and
  `<G as DirectedGraph>::x(self)` are all callers; `DirectedGraph::node` and `UndirectedGraph::node` stay apart.
  The optional git dependency doesn't stop loading offline.
- filelock: `definition` through `lock: Final[BaseFileLock]` and through a `TYPE_CHECKING` import plus lazy
  `__getattr__` export.
- packaging: `callers` through `import parse_marker as _parse_marker` leaves the tests' own `_parse_marker` out.
- glob: the `#[cfg(not(windows))]` copy of a nested fn gets its caller.


# Thirteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w13/` (Rust with an empty CARGO_HOME in `logs-w13/offline/`, every repo on 171cd09 in
`logs-w13/r171cd09/`), fixture logs in `logs-w13/fx/`. Per-repo notes in `notes/`.

**Result: 54 right of 60.** Two new findings (P30, R21). Two known findings turned out wider: T7 also breaks `uses`,
and R8 drops every Rust reassignment, not just one inside `if`. Both Rust repos give the same answers offline. On
171cd09 every answer is identical except platformdirs q9 (empty there, right here).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| platformdirs (`if/elif` import chain picks the class) | Python | 35dafa0 | 10 | | 0.3s |
| tomlkit | Python | cb9cb4c | 9 | q9 **P30** | 0.5s |
| defu | TS | 82632b6 | 10 | | 0.1s |
| hookable (two classes with the same method names) | TS | 6815e4f | 9 | q9 T7 (`uses`) | 0.1s |
| rust-url (6-crate workspace) | Rust | ca8e7ca | 8 | q6, q7 R8 (wider) | 29s |
| bitflags | Rust | 8384f6f | 8 | q4 **R21**, q6 R13 | 22s |

## New findings in wave 13

- **P30 high. Python `sources` ignores augmented assignment (`+=`).** tomlkit `sources` of `value` at
  parser.py:984 gives only `value = ""` (:901) and misses the four `value += ...` lines in the loop (948, 965, 988,
  1013). Fixture `py-sources-augassign` (spec `fx-py-sources-augassign`):

  ```python
  def straight(a):
      value = ""
      value += a
      return value    # sources: line 2; expected line 3 only

  def plain(a):
      value = ""
      value = value + a
      return value    # sources: line 9 (right)

  def in_loop(xs):
      value = ""
      for x in xs:
          value += x
      return value    # sources: line 14; expected 14 and 16
  ```

  Plain reassignment and reassignment inside `if` are right (P2 is fixed); only `+=` style is missed, so the answer
  even names an assignment that `+=` already replaced. Same on 171cd09.

- **R21 medium. Rust `callees` of a generic function drops a call to a trait method that has no visible impl.**
  bitflags `callees` of `parser::from_str` misses `<B::Bits>::parse_hex(flag)` (:122). `ParseHex` is implemented only
  inside a `macro_rules!` body, so no concrete impl is visible, and the call vanishes. `callers` of
  `ParseHex::parse_hex` does list that line, so the two answers disagree. Fixture `rs-assoc-type-call`
  (spec `fx-rs-assoc-type-call`):

  ```rust
  pub trait Hex: Sized { fn parse_hex(s: &str) -> Option<Self>; }
  pub trait Fl { type Bits; fn empty() -> Self; }

  pub fn angle<B: Fl>(s: &str) -> Option<B::Bits> where B::Bits: Hex {
      let _e = B::empty();
      <B::Bits>::parse_hex(s)
  }
  // callers of Hex::parse_hex: angle, plain, generic (right)
  // callees of angle: [] ; expected B::empty and parse_hex
  ```

  Adding `impl Fl for X` and `impl Hex for u8` makes `callees` list both (as edges to the impls). Expected: an edge
  to the trait method itself, as `callers` already does. Same on 171cd09.

## Known findings, wider than written

- **T7 also hits `uses`.** hookable `uses` of `_unreg` at hookable.ts:101 lists :111, which only the
  `_unreg = this.hook(...)` at :110 reaches. A reassignment is neither a new definition nor a kill. Fixture
  `ts-uses-kill` (spec `fx-ts-uses-kill`):

  ```ts
  export function straight() {
    let x = 1;
    f(x);
    x = 2;
    g(x);   // uses of `let x = 1` lists this line too; uses of the `x = 2` line is []
  }
  ```

- **R8 drops every Rust reassignment, not just one inside `if`.** rust-url `sources` of `r` at host.rs:333 gives
  `let mut r = 10` (:310) and misses `r = 16` (:313) and `r = 8` (:316); `sources` of `ipv4` at :368 misses
  `ipv4 += ...` in the loop (:366). Fixture `rs-sources-kinds` (spec `fx-rs-sources-kinds`):

  ```rust
  pub fn straight() -> u32 { let mut x = 1; x = 2; x }       // sources: line 2; expected line 3
  pub fn aug(a: u32) -> u32 { let mut y = 0; y += a; y }     // sources: line 7; expected line 8
  pub fn loop_aug(v: &[u32]) -> u32 {
      let mut z = 0;
      for n in v { z += n; }
      z                                                       // sources: line 12; expected 12 and 14
  }
  ```

  With T7 (TS) and P30 (Python `+=`), reassignment is the one dataflow gap left in all three languages.

## Known findings seen again

- **R13** (code behind an off feature: type references are missed). bitflags refs of trait `Flags` miss the 6 in
  `src/external/serde.rs` and `arbitrary.rs` (features `serde`, `arbitrary` off), although `callers` of
  `parser::from_str` does find the plain call at serde.rs:56.

## Passing, worth noting

- platformdirs: `PlatformDirs` comes from an `if/elif/else` import chain; `definition` lands on the shared
  `__init__`, and callers of a base method leave out the `self.` call that goes to a subclass override.
- tomlkit: `callers` of `item` (13 `@overload` stubs, then the implementation) is 121, including calls through
  `from tomlkit.items import item as _item`.
- hookable: `Hookable.removeHook` and `HookableCore.removeHook` stay apart (4 and 1 callers); tests import through an
  `index.ts` re-export barrel.
- defu: callers inside an `arguments_.reduce((p, c) => _defu(...))` arrow; `def` of an `import * as` namespace.
- rust-url: `percent_decode` callers across three workspace crates (11); `Url::set_host` and the free
  `quirks::set_host` stay apart.
- bitflags: 15 test calls of `from_str::<TestFlags>(...)` inside `assert!`/`assert_eq!` in `#[cfg(test)]` modules are
  all found.

# Fourteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w14/` (Rust with an empty CARGO_HOME in `logs-w14/offline/`, every repo on 171cd09 in
`logs-w14/r171cd09/`), fixture logs in `logs-w14/fx/`. Per-repo notes in `notes/`.

**Result: 49 right of 60.** Three new Python findings (P31, P32, P33), one low TS parser warning (T26). R8 is wider
again: Rust `uses` lists `x = ...` writes as reads. P6 and P26 seen again. Both Rust repos give the same answers
offline. On 171cd09 every answer is identical except tabulate q7 (empty there, right here).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| pathspec | Python | 74b1b13 | 4 | q1, q2 P6; q3 **P31**; q5 **P33**; q6 **P32**; q7 P26 | 0.4s |
| tabulate (one 2.9k-line module) | Python | 268615a | 9 | q6 **P32** | 0.4s |
| ufo | TS | f06c800 | 10 | | 0.1s |
| fp-ts (123 files, 58k lines) | TS | c0a6472 | 10 | (T26 warning only) | 0.7s |
| either | Rust | 1e4326d | 9 | q7 R8 | 14s |
| heck | Rust | 1facf09 | 7 | q5, q6, q7 R8 (wider) | 11s |

## New findings in wave 14

- **P33 high. A Python class whose base is subscripted (`Base[int]`) inherits nothing for resolution.**
  pathspec `callees` of `GitIgnoreSpec.from_lines` misses `super().from_lines(...)` (:147) because the class is
  `GitIgnoreSpec(PathSpec[GitIgnoreSpecPattern])`. Generic bases are common in typed code. Fixture `py-generic-base`
  (spec `fx-py-generic-base`):

  ```python
  class Base(Generic[T]):
      def run(self): return 1
      @classmethod
      def make(cls): return cls()
      def only(self): return 2

  class Sub(Base[int]):
      def run(self): return super().run()        # callees: []  (expected Base.run)
      @classmethod
      def make(cls): return super().make()       # callees: []  (expected Base.make)

  class Plain(Base):
      def run(self): return super().run()        # callees: Base.run (right)

  s = Sub(); s.only(); Plain().only()
  # callers of Base.only: only Plain().only(); s.only() is missing
  # callers of Base.run: only Plain's super().run()
  ```

  `super()` in a classmethod with a plain base works (control fixture `py-super-classmethod`). Same on 171cd09.

- **P31 medium. `callers` of an overriding method leaves out the base class's `self.`/`this.` calls.**
  pathspec `callers` of `GitIgnoreSpec._make_backend` is empty, though `PathSpec.__init__` (:95) and `__iadd__`
  (:148) call `self._make_backend(...)`, which runs the override for every GitIgnoreSpec. Same in TypeScript.
  Fixtures `py-override-self` and `ts-override-self`:

  ```python
  class Base:
      def run(self): return self.hook(1)
      def hook(self, x): return x

  class Sub(Base):
      def hook(self, x): return x + 1     # callers: []   (expected Base.run via self.hook)

  Sub().run()
  ```

  ```ts
  class Base { run() { return this.hook(1); } hook(x: number) { return x; } }
  class Sub extends Base { override hook(x: number) { return x + 1; } }   // callers: []
  ```

  The base method's callers do list `self.hook(1)`. This may be a deliberate "static dispatch only" choice; if so it
  should be documented, because a rename codemod on the override would miss the call that actually runs it.

- **P32 medium. Python `sources` lists definitions that an `if/else` overwrites on every path, and bare annotations.**
  tabulate `sources` of `indent` at :2832 gives the if/else in the loop (2827, 2829, right) and also 2809 and 2811,
  which that if/else always overwrites. pathspec `sources` of `use_factory` lists the bare annotation
  `use_factory: Callable[...]` (:126), which binds nothing. Fixture `py-sources-bare-annot`:

  ```python
  def f(flag):
      x: int            # line 2
      if flag: x = 1
      else:    x = 2
      return x          # sources: 2, 4, 6; expected 4 and 6

  def h(flag):
      z = 0             # line 17
      if flag: z = 1
      else:    z = 2
      return z          # sources: 17, 19, 21; expected 19 and 21
  ```

  Straight-line `y: int; y = 3; return y` is right (only `y = 3`). Same on 171cd09.

- **T26 low. Valid TypeScript gets a "syntax errors" warning.** fp-ts warns for Option.ts, OptionT.ts, These.ts and
  internal.ts, which compile with tsc. The parser reads a generic call signature on a new line inside an object type
  as type arguments for the line above:

  ```ts
  export const pick: {
    <A>(a: A): (b: A) => A
    <A>(a: A, b: A): A        // ERROR node here; with `;` after each member, no error
  } = (a: any, b?: any) => a
  ```

  All answers on fp-ts and the fixture `ts-call-sig-newline` were still right, so only the warning (and any pattern
  that matches inside such a type) is affected. This style is used across fp-ts and Effect.

## Known findings, wider than written

- **R8: Rust `uses` lists the target of `x = ...` as a read.** heck `uses` of `first_word` lists the three
  `first_word = false` writes (128, 138, 153) as reads; `sources` of `mode` and `init` inside the loop give only the
  `let` and miss every reassignment. Fixture `rs-uses-assign`:

  ```rust
  let mut seen = false;          // 2
  for n in v {
      if !seen { seen = true; }  // 4, 5
      if *n > 3 { return seen; } // 8
  }
  seen                           // 11
  // uses(seen@2)    -> 4, 5, 8, 11   (5 is the write)
  // sources(seen@11) -> 2 only        (misses 5)
  ```

## Known findings seen again

- **P6** (`@overload` stubs: callers of the implementation are empty). pathspec q1, q2: `PathSpec.from_lines` after
  4 stubs gives only the decorator edge; from the first stub it lists 160 calls.
- **P26** (package `def __getattr__` hides `from pkg import sub`). pathspec `def` of `util.lookup_pattern` is empty,
  while `callers` of `lookup_pattern` lists the call.

## Passing, worth noting

- fp-ts: `Option.isNone` (29 callers) and `internal.isNone` (21) stay apart, though both are called as `_.isNone`
  and `_` names a different module in each file. `sources` of an inner `const o` in a loop picks the shadowing
  declaration, not the outer one.
- either: callers of `Read::read for Either` type `reader` through `if c { Left(..) } else { Right(..) }`; calls inside
  `map_both!` / `for_both!` arguments are found.
- ufo: `hasProtocol` the function and `$URL.hasProtocol` the getter stay apart.
- tabulate: `self._len` resolves to the `@staticmethod`.


# Fifteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w15/` (Rust with an empty CARGO_HOME in `logs-w15/offline/`, every repo on 171cd09 in
`logs-w15/r171cd09/`), fixture logs in `logs-w15/fx/`. Per-repo notes in `notes/`.

**Result: 53 right of 60.** Two new Python findings (P34, P35). The other 5 misses are known: P2 (loop and `try`
cases are still open), T7 and R8. Both Rust repos give the same answers offline. On 171cd09 every answer is
identical except tinydb q10 (empty there, right here: the P16 fix).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| tinydb | Python | a8307cb | 9 | q7 **P34** + **P35** | 0.2s |
| boltons (iterutils) | Python | d31d821 | 8 | q5, q6 P2 (assignments in a loop body and in `try`/`except`) | 0.3s |
| true-myth | TS | 653275d | 10 | | 0.2s |
| TanStack store | TS | 154dd7d | 9 | q9 T7 | 0.2s |
| strsim-rs | Rust | dacc84c | 8 | q6, q7 R8 | 13s |
| textwrap | Rust | 07fdbbb | 9 | q8 R8 (`idx += len`) | 39s |

## New findings in wave 15

- **P34 medium-high. A Python annotated assignment in one branch reaches reads in sibling branches.**
  tinydb `sources` of `updated_ids` in the `elif` arm (table.py:548) gives `updated_ids: list[int] = []` from the
  `if` arm (504) instead of 525. `uses` of the annotated name also lists reads in the other branches.
- **P35 high. Once a nested `def` captures a variable, later plain assignments to it are dropped from `sources`.**

  Fixture `py-sources-annassign` (spec `fx-py-sources-annassign`, same on both binaries):

  ```python
  def f(a, b):
      if a:
          ids: list[int] = []       # line 3
          ids.append(1)
          return ids                # sources: 3        (right)
      elif b:
          ids = []                  # line 7
          ids.append(2)
          return ids                # sources: 3, 7     (expected 7)          P34
      else:
          ids = [3]                 # line 11
          return ids                # sources: 3, 11    (expected 11)         P34

  def m(a):
      ids = [0]                     # line 50
      if a:
          ids = []                  # line 52
          def up():
              ids.append(2)
          up()
      return ids                    # sources: 50       (expected 50, 52)     P35
  ```

  Without the nested `up()` (function `n`) the same code gives 62 and 64, which is right. `uses` of `ids` at line 3
  lists 4, 5, 8, 9 and 12 (expected 4, 5).

## Known findings seen again

- **P2 is still open for loops and `try`.** boltons `sources` of `cur` at iterutils.py:1437 gives only `cur = root`
  (1415) and misses `cur = cur[seg]` at 1419 (inside `try` in a `for`) and 1427 (inside `except`). The old fixtures
  `py-sources-loop-kill` q1/q3 and `py-sources-except` are still wrong on 24b7326, so the wave 13 note that P2 was
  fixed holds only for plain `if` cases.
- **T7.** TanStack store `sources` of `currentInvocation` at atom.ts:119 gives only `let currentInvocation: symbol`
  (113) and misses `currentInvocation = invocation` at 116 inside the `createAtom` arrow. New fixture
  `ts-sources-closure-let` shows it is plain T7, not a closure bug: `let v: number; if (flag) v = 1; else v = 2;
  return v` also gives only the `let` line.
- **R8.** strsim `sources` of `temp` and `t` in `damerau_levenshtein_impl` give only the `let mut` lines; textwrap
  misses `idx += len`. Every Rust reassignment is still dropped.

## What worked well

- Same-named items kept apart: strsim's two `get`/`get_mut` impls and `HashMap::get`; textwrap's free
  `break_words` vs the `Options::break_words` builder (14 callers); TanStack store's two `flush` functions;
  true-myth's free `or` vs `MaybeImpl.or`.
- textwrap `def` of `split_words` on the line after `let split_words = split_words(...)` resolves to the local.
- TanStack store `callers` of `shallow` follow `export * from '@tanstack/store'` into the preact and vue packages (33).


# Sixteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w16/` (Rust with an empty CARGO_HOME in `logs-w16/offline/`, every repo on 171cd09 in
`logs-w16/r171cd09/`), fixture logs in `logs-w16/fx/`. Per-repo notes in `notes/`.

**Result: 46 right of 60.** Four new findings (P36, T27, T28, R22) and one slow repo (PF5). The other misses are
known: P11, P23, P30, P33 and T7. Both Rust repos give the same answers offline. On 171cd09 every answer is the same
except camino q1, where 171cd09 misses one caller that 24b7326 finds.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| schedule | Python | 82a43db | 7 | q4 P11, q6 **P36**, q7 P30 | 0.4s |
| bidict | Python | 6e4b00f | 6 | q1, q2, q3 P33; q10 P33 + P23 | 0.2s |
| purify-ts | TS | d440252 | 6 | q3 T7; q5, q7, q10 **T27** | 0.2s |
| typebox | TS | 2446448 | 9 | q4 **T28** | 141s (**PF5**) |
| camino | Rust | 86ed283 | 10 | | 38s |
| tinyvec | Rust | 02b0c97 | 8 | q5, q9 **R22** | 25s |

The `# WALL` line at the end of `logs-w16/typebox.log` (0.01s, exit 1) is a second run that the lock refused; the
answers above it come from the first run, which took about 141s.

## New findings in wave 16

- **P36 medium. Python `sources` keeps an assignment that a later one in the same `if` body always overwrites.**
  schedule `sources` of `next_run` at __init__.py:748 gives 736, 744 and 746, but 744 is always replaced by 746.
  Fixture `py-sources-if-straight` (same on both binaries):

  ```python
  def f(a):
      x = 0          # line 2
      if a:
          x = 1      # line 4  (dead: always overwritten by line 5)
          x = 2      # line 5
      return x       # sources: 2, 4, 5   expected 2, 5
  ```

  Straight-line code without the `if` is right.

- **T27 high for this style of code. A `const` that shares its name with an `interface` resolves to the interface.**
  purify declares `export interface Either<L, R>` and `export const Either: EitherTypeRef = { encase, ... }`.
  `callers` of `Either.encase` is 0, `callees` of `oneOf` is 0, and `def` of `Either` gives the interface at line 7
  instead of the const at 100. Fixture `ts-const-interface-same-name`:

  ```ts
  export interface Box { v: number }
  export const Box: BoxRef = { twice }
  Box.twice(1)       // callers of twice: 0     def of Box: the interface
  export const Plain = { twice }
  Plain.twice(1)     // found (control)
  ```

- **T28 medium. `def` through an `export * as X` re-export is empty, while `callers` finds the same call.**
  typebox `def` of `G.IsMultipleOf` (with `import { Guard as G }` and `export * as Guard from './guard.ts'`) is
  empty. Fixture `ts-export-star-as-def`: `def` through `G` or `G as H` is empty; `import * as N` works.

- **R22 high for crates with features. `def` and `sources` are empty in a module behind a non-default cargo
  feature, while `callers` and `callees` cover it.** tinyvec loads `TinyVec` with
  `#[cfg(feature = "alloc")] mod tinyvec;` and `alloc` is not a default feature. Fixture `rs-cfg-feature-mod`:

  ```rust
  #[cfg(feature = "alloc")] mod gated;   // gated.rs and open.rs are identical:
  mod open;                              // pub fn run(b: &mut Bag) -> u32 { let x = b; x.add(1) }
  ```

  | query | gated.rs | open.rs |
  |---|---|---|
  | def of `add` | empty | `Bag::add` |
  | sources of `x` | empty | `let x = b` |

  `callers` of `Bag::add` finds both sites and `callees` of `gated::run` finds `add`. Deleting the `#[cfg]` line in
  a copy of tinyvec makes both tinyvec misses right. Fixture `rs-match-ref-binding` is a control: `let arr = match
  self { A(v) => return ..., B(a) => a }`, a nested `fn` item and `assert!` before the `let` all answer right.

- **PF5. typebox `callers` takes about 140s per query** (same on 171cd09). Other APIs answer in under 10ms on the
  same repo. typebox has 1375 .ts files and about 100k lines; TanStack query (2.1k files) answers `callers` in under
  2s.

## Known findings seen again

- **P33 dominates bidict.** Every class there has a subscripted generic base, so subclass links are cut: `_dedup`,
  `_write` and `_init_from` miss their calls from subclasses, and `_update` also misses `self.__class__(other)`
  (P23).
- **P11.** schedule `callers` of `Scheduler.every` misses the test's `scheduler = schedule.Scheduler()` instance.
- **P30.** schedule `sources` of `next_run` misses `next_run += period` at 731 and 734.
- **T7.** purify `sources` of `receivedString` gives only the declaration and drops the `switch`-case assignments.

## What worked well

- camino `callers` of `Utf8Path::as_str` follows `Deref` from `Utf8PathBuf` and `Cow<Utf8Path>` (8 callers,
  including an example binary that 171cd09 misses).
- tinyvec keeps `ArrayVec::try_push` apart from `Vec::push`, and finds the call to a nested `fn` item.
- schedule `callers` of the module-level `every` finds all 201 calls, matching an AST count.
- typebox answers 9 of 10 on a 100k-line repo, including calls through `export * as` namespaces.


# Seventeenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w17/` (Rust with an empty CARGO_HOME in `logs-w17/offline/`, every repo on 171cd09 in
`logs-w17/r171cd09/`), fixture logs in `logs-w17/fx/`. Per-repo notes in `notes/`.

**Result: 51 right of 60.** One new TS finding (T29), and P36 turns out to be wider than wave 16 said. The other
misses are known: P30, T7, T21, R8 and R22 (wave 16's feature-gated module bug, seen again in slab). Both Rust repos
give the same answers offline, and 171cd09 gives the same answers as 24b7326 on all 6 repos.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| sortedcontainers | Python | 3ac3586 | 10 | | 0.3s |
| glom | Python | fd70d30 | 8 | q6 P30, q8 **P36** | 0.2s |
| node-lru-cache | TS | d8a9a5b | 8 | q7 T7, q10 **T29** | 0.2s |
| p-queue | TS | 7f272ab | 7 | q6 T7; q9, q10 T21 | 0.1s |
| humantime | Rust | 997ff56 | 9 | q6 R8 | 19s |
| slab | Rust | 0b67407 | 9 | q10 R22 | 14s |

## New findings in wave 17

- **T29 medium. `callers` of a class field that holds an arrow function is empty.** node-lru-cache keeps
  `#updateItemAge: (index: Index) => void = () => {}` and swaps it at runtime; `callers` of the field gives 0 instead
  of its 3 calls. Fixture `ts-field-arrow-callers` (same on both binaries):

  ```ts
  export class C {
    #pf: (n: number) => number = n => n   // callers: 0   expected run()
    pub: (n: number) => number = n => n   // callers: 0   expected run(), outside()
    arrow = (n: number) => n + 1          // callers: 0   expected run(), outside()
    #pm(n: number) { return n }           // callers: run()  right
    run() { this.#pf(1); this.pub(2); this.arrow(3); this.#pm(4) }
  }
  export function outside(c: C) { c.pub(5); c.arrow(6) }
  ```

  `def` of `this.#pf` and `c.pub` finds the field, and `callees` of `run` lists all four calls. Public and private
  fields fail the same way.

- **P36 is wider: inside an `if` body nothing is overwritten.** glom `sources` of `op` at core.py:1657 lists 1569
  from the loop above, though `op, arg = t_path[-2:]` at 1654 always runs first in the same `if root is A:` body.
  Fixture `py-sources-if-read` (same on both binaries):

  ```python
  def p(t):
      op = 0          # line 6
      if t:
          op = 2      # line 8
          use(op)     # sources: 6, 8   expected 8
      return op       # sources: 6, 8   right
  ```

  Tuple assignment (`op, arg = 1, 2`) and a nested `if` before the assignment give the same wrong answer.

## Known findings seen again

- **T21.** p-queue `export default class PQueue` merges with `export default interface PQueue` (for typed event
  listeners), so `callers` of `onIdle` is 0 (about 100 test calls) and `def` of `queue.add` is empty. The wave 12
  fixture `ts-class-interface-merge` still fails on 24b7326.
- **R22.** slab loads `serde.rs` behind the optional `serde` feature; `def` of `builder.build()` there is empty,
  while `callers` of `Builder::pair` finds the call in the same file.
- **T7.** lru-cache misses `noUpdateTTL = false`; p-queue misses `isStarted = this.#startNextTask()` in a `do` body.
- **P30.** glom misses `fetch_till -= 2`. **R8.** humantime misses `nsec %= 1_000_000_000`.

## What worked well

- sortedcontainers keeps `SortedList._expand` and `SortedKeyList._expand` apart, follows `_pos, _delete =
  self._pos, self._delete` aliases, and finds a benchmark subclass's `super()._expand(pos)`.
- glom `callers` of `arg_val` and `_assign_op` include calls inside lambdas; `sources` of `pae` finds all 4
  assignments in `except` blocks.
- lru-cache and p-queue resolve every `#private` method, including `c.#moveToTail(...)` on a parameter and calls
  inside nested arrows.
- humantime's own `OverflowOp` trait on `u64` is kept apart from `std::ops`: `callers` of `div` finds all 9
  `n.mul(x)?.div(d)?` chains.

# Eighteenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w18/` (Rust after `cargo fetch`; before the fetch in `logs-w18/prefetch/`, with an empty CARGO_HOME
in `logs-w18/offline/`), every repo on 171cd09 in `logs-w18/r171cd09/`, fixture logs in `logs-w18/fx/`. Per-repo
notes in `notes/`. fixes-4 is still at 24b732697.

**Result: 51 right of 60.** One new Python finding (P37). The other misses are known: P11, T7, T20, R8, and R14
before `cargo fetch`. 171cd09 gives the same answers as 24b7326 on all 6 repos.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| python-dotenv | Python | 4fbc6ff | 10 | | 0.2s |
| parse | Python | 490e86c | 8 | q6 **P37**, q10 P11 | 0.2s |
| consola | TS | c47faac | 9 | q7 T7 | 0.1s |
| unstorage | TS | 5781aae | 7 | q5, q7 T7; q8 T20 | 0.1s |
| httparse | Rust | 226f30c | 8 | q5, q6 R8 | 30s |
| event-listener | Rust | 77004ac | 9 | q1 R8 (q3 R14 before `cargo fetch` and offline) | 46s |

## New finding in wave 18

- **P37 medium. Python `sources` ignores `return` and `raise` inside a branch.** parse `sources` of `group` at
  parse.py:698 lists 692 and 696, but 692 is followed by `return` at 694, so only 696 can reach 698.
  Fixture `py-sources-return-branch` (same on both binaries):

  ```python
  def f(a):
      if a:
          g = 1          # line 7
          return g
      else:
          g = 2          # line 10
      return use(g)      # sources: 7, 10   expected 10
  ```

  `g = 0` before the `if` (gives 15, 17, expected 15), a nested `if`, and `raise` in place of `return` all fail the
  same way.

## Known findings seen again

- **T7.** consola `sources` of `line` at reporters/fancy.ts:133 gives only `let line;` (113) and misses 119, 124
  and 130. unstorage `sources` of `value` at storage.ts:85 misses `value = new TextDecoder()...` at 81, and of
  `batch` at 240 misses `batch = {...}` at 233.
- **T20 (typed object literal).** unstorage builds its API as `const storage: Storage = { async removeItem() {...} }`.
  `def` of `storage.removeItem(key)` at storage.ts:357 is empty, while `callers` of the method finds 357, 399, 593,
  594 and the tests. This is the `Typed.create(1)` case of fixture `ts-object-factory`.
- **P11.** parse `callers` of `Parser.parse` misses 4 test calls on `parser = parse.Parser(...)`.
- **R8.** Rust `sources` drops every reassignment, compound ones too: httparse `size *= RADIX; size += ...`,
  `seen_obs_text = true` inside a loop, and event-listener `n -= self.notified` / `n -= 1`.
- **R14.** event-listener has no Cargo.lock. Before `cargo fetch` (and offline), `callers` of
  `InnerListener::wait_with_parker` is 0: the struct is declared inside `pin_project_lite::pin_project! {}`, and
  without the dependency's source every method of its impl loses callers and `def`, with no warning. Entry points go
  from 48 to 50 after the fetch. Controls that rule out other causes, all right on both binaries:
  `rs-pin-self` (Pin receivers), `rs-call-in-closure-arg` (calls in closures passed to `try_with`/`map`),
  `rs-struct-in-macro` (struct inside a local `macro_rules!`), `rs-pin-project-struct` (generic struct with a
  `PinnedDrop` impl inside `pin_project!`, deps fetched).

## Repros (one line each)

| Query | Repro |
|---|---|
| parse q6 | `./run.sh fx-py-sources-return-branch fx/py-sources-return-branch` (q1-q4) |
| parse q10 | fixture `py-module-attr-ctor` (P11) |
| consola q7, unstorage q5, q7 | `./run.sh fx-ts-sources-branch fx/ts-union-method-def` (T7) |
| unstorage q8 | fixture `ts-object-factory`, `Typed.create(1)` (T20) |
| httparse q5, q6; event-listener q1 | fixture `rs-sources-if-assign` (R8) |
| event-listener q3 before fetch | `CARGO_HOME=/tmp/emptycargo CARGO_NET_OFFLINE=true ./run.sh rust-event-listener event-listener` (R14) |

# Reruns of waves 3 to 10 on 666ca9d44 (dev/2.2.2-integration)

Binary: `cargo build --release -p codemod` at **666ca9d44** (merge of `dev/2.2.2-review2-fixes` into
`dev/2.2.2-integration`, prints `codemod 2.2.2`), compared with the fixes-4 tip **24b7326**. Same specs, same targets.

**Result: nothing regressed and there are no new wrong answers.** Every answer of every query is the same as on
24b7326: all 109 wave 3 to 10 runs with Rust deps fetched, all 23 Rust runs as cloned (empty `CARGO_HOME`, offline),
and regex (run on its own under measurement, below). So the counts are the 24b7326 counts:

| Wave | Repos | Right on 666ca9d44 | Right on 24b7326 |
|---|---|---|---|
| 3 | 8 | 73 of 80 | 73 |
| 4 | 7 | 58 of 70 | 58 |
| 5 | 8 | 70 of 80 | 70 |
| 6 | 8 | 77 of 80 | 77 |
| 7 | 6 | 53 of 60 | 53 |
| 8 | 6 | 55 of 60 | 55 |
| 9 | 6 | 46 of 60 | 46 |
| 10 | 6 | 50 of 60 | 50 |
| **3 to 10** | 55 | **482 of 550** | 482 |

Logs: `logs-r666ca9d/` (deps fetched) and `logs-r666ca9d-offline/` (Rust as cloned), compared with `alldiff.py`
against `logs-r24b7326/` + `logs-w10/` (and the `-offline` pairs). The one difference `alldiff.py` printed, toml q5
and q7, is a stale base log: `logs-w10/toml.log` was made before q5 and q7 were corrected in the spec. Against the
corrected spec's log (`toml-fix`, both builds, deps fetched and as cloned) they are the same.

## M1 on 666ca9d44: regex peak memory drops from 11.3 GB to 3.5 GB

Exact command (`mem/run-regex.sh`; `specs/regex.json` is the wave 3 spec, `targets/regex` is `rust-lang/regex`
fde4946 with deps fetched):

```bash
cd probe   # the semantic probe workflow
SPEC=$(python3 -c "import json,sys;print(json.dumps(json.load(open(sys.argv[1]))))" specs/regex.json)
python3 mem/measure.py mem/r666-full.json mem/r666-full.log -- \
  ./codemod-666ca9d workflow run -w src/workflow.ts -t targets/regex --param "spec=$SPEC" \
  --no-interactive --allow-dirty --disable-analytics
```

`/usr/bin/time` is not on this machine (and not in apt here), so `mem/measure.py` gets the same number it prints as
"Maximum resident set size": `wait4()`'s `ru_maxrss` for the codemod process. It also reads `/proc/<pid>/status`
for every process in the tree every 0.2s, which is how memory is split by process. Both builds were run the same
way, one at a time, nothing else running.

| Run | 24b7326 peak | 666ca9d44 peak | 24b7326 wall | 666ca9d44 wall |
|---|---|---|---|---|
| Full spec (10 queries + entry points) | **11,321 MB** | **3,537 MB** | 113s | 97s |
| Entry points only (no queries) | 5,864 MB | 2,022 MB | 69s | 63s |
| q10 only (`callers` of `meta::Builder::build`, a whole-workspace walk) | 5,756 MB | 3,427 MB | 43s | 69s |
| q3 only (`def` of `escape`) | 750 MB | 749 MB | 5s | 4s |

Answers are the same on both builds in all four runs.

**Which provider holds the memory: the in-process Rust provider (rust-analyzer linked as the `ra_ap_*` crates),
inside the `codemod` process.** There is no separate rust-analyzer process: `language-rust` loads the workspace with
`ra_ap_load_cargo` in-process, with no proc-macro server and no `cargo check`
(`crates/language-rust/src/workspace.rs`). How I told them apart: `wait4` for the `codemod` process equals the
sampled peak of the whole process tree on every run (11,321 = 11,321; 3,537 = 3,537), and the only children are
short `cargo metadata`, `rustc -vV` and `cargo rustc -Z` calls at 15 to 28 MB each. The JS side of the workflow is
small: the `def`-only run, which loads the same workflow and runtime, peaks at about 750 MB.

Where it goes, from the 0.2s timeline:

- **24b7326** grows the whole run and never gives anything back: 5,857 MB at the end of the point queries (39s),
  11,319 MB at the end of the entry points (73s more).
- **666ca9d44** climbs to 3,454 MB in the first 24s (the first whole-workspace walk), then drops to about 1.3 GB and
  saw-tooths between 1.2 and 2.0 GB for the rest of the run, ending at 1,618 MB after the entry points.

That shape matches `e0549098a` ("Rust conditional views one at a time, not all at once"): a cfg-gated same-name
item gets its own rust-analyzer database, and 24b7326 kept the main one plus every view at once; 666ca9d44 loads
one view, keeps only the call answers, drops it and gives the memory back before the next (with `2a46fb9a1` and
`41ca09e55` returning freed memory to the system). This is read from the timeline and the commit messages; there is
no log line that counts views, so the number of views regex has is not measured.

The cost moved to time on whole-workspace walks: q10 alone takes 69s instead of 43s, and the full spec's point
queries take 67s instead of 39s, while its entry points take 29s instead of 73s. On a 15 GB machine regex now fits
next to another Rust repo. M1 is down to **3.5 GB peak**; still worth keeping an eye on for bigger workspaces.

Files: `mem/` (`measure.py`, `run-regex.sh`, one `.json` with the peak, per-process peaks, timeline and memory at
every output line, and one `.log` per run), `specs/regex-mem-def.json`, `regex-mem-entry.json`,
`regex-mem-callers.json`.

# Nineteenth wave: 6 more repos on 666ca9d44

Binary: **666ca9d44** (`dev/2.2.2-integration`). All six repos and the fixtures were also run on 24b7326, except
memchr there (killed, below): every answer is the same. Logs in `logs-w19/` (24b7326 in `logs-w19/r24b7326/`),
fixtures in `logs-w19/fx/`, per-repo notes in `notes/`. Rust deps fetched before the runs.

**Result: 40 right of 60.** New findings: P38, P39, P40, P41, PF6. The other misses are P2, T7, T9 and R8.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| toolz | py | 451af60 | 6/10 | P38, P39, P40, P2 | 0.2s |
| wrapt | py | 71835a8 | 4/10 | P2 x5 (loop, for target, try in if, except), P41 | 0.4s |
| ohash | ts | 764b0a3 | 7/10 | T7 x2, T9 | 0.1s |
| pathe | ts | bc7477a | 6/10 | T7 x4 | 0.2s |
| memchr | rust | 9a17961 | 8/10 | R8 x2 | 313s |
| rust-base64 | rust | 0695a61 | 9/10 | R8 | 66s |

New findings:

- **P38 medium. A nested `def` is not a source of its name.** toolz `memoize` rebinds its `key` parameter with
  `def key(args, kwargs):` in `if`/`elif`/`else`; `sources` of `key` at `k = key(args, kwargs)` answers only the
  parameter. Fixture `py-def-rebind` q1:
  ```python
  def run(key=None):
      if key is None:
          def key(a):
              return a
      return key(1)        # sources of key: got line 1 only, expected 1 and 3
  ```
  Control q2 (`def helper` then `helper = len`) is right.
- **P39 medium. `def` of a function redefined under `if` answers only the first definition.** toolz
  `_check_sigspec` is defined at module level and again under `if PYPY:`; `def` from a call answers 917 only.
  `callers` of either definition finds the call, so the two APIs disagree. Fixture `py-cond-redef`:
  ```python
  def g(): return 1
  if FLAG:
      def g(): return 2
  def h(): return g()      # def of g: got line 1 only, expected both
  ```
- **P40 low. A property made by a custom decorator is treated as a method reference.** toolz `curry.func` is
  `@instanceproperty` (a function returning a `property` subclass); `callees` of `_should_curry` lists
  `callback func` at every call that passes the local `func = self.func`. With plain `@property` the same code is
  right (`py-prop-callback`). Fixture `py-custom-prop`.
- **P41 medium for packages that ship a `-stubs` package. With `pkg-stubs/` present, `def` of a name imported twice
  stops at the second import.** wrapt's `__wrapt__.py` imports `CallableObjectProxy` from `.wrappers`, then again
  from the C extension `._wrappers` inside `if ...: try:`; with `src/wrapt-stubs/__init__.pyi` in the repo, `def`
  of `CallableObjectProxy` in decorators.py answers the `._wrappers` import line, not wrappers.py:805. Without
  the stubs package, or without the second import, it is right. Fixture `py-ext-fallback` (also
  `py-wrapt-min`, wrapt's own files).
- **PF6 medium. memchr: 24b7326 runs out of memory; 666ca9d44 finishes but takes 5 minutes.** On a 15 GB machine
  24b7326 was killed (exit -9) at 13,601 MB after 84s, still answering the 10 point queries. 666ca9d44 finishes
  with the same answers in 325s at a 6,348 MB peak: the first `callers` takes 197s, the first `sources` 47s,
  entry points 112s. memchr is 16k lines but has x86_64, aarch64 and wasm32 code behind 183 `#[cfg]` lines,
  so conditional views are the likely cost (not measured per view). Repro:
  `mem/run-target.sh <codemod> rust-memchr memchr <tag>` on `BurntSushi/memchr` 9a17961 after `cargo fetch`.

Old findings seen again: P2 is wide in wrapt (a `for x in` target, an assignment in a loop body, in `try` inside
`if`, in `except`; fixture `py-for-target`), T7 in ohash and pathe (pathe q4: `x = f(x)` straight after the
declaration is dropped), T9 (ohash imports itself as `ohash/crypto`, which points at `dist`), R8 (memchr and
rust-base64: `x = x.add(1)` in a loop and `len += ...` in `if`).

Harness note: pathe q10 first picked the string `"posix"` on the line instead of the identifier; the spec now
sets `nth: 1`, and the answer is right.

# Twentieth wave: 6 more repos on 666ca9d44 and 06c07e503

Binaries: **666ca9d44** and **06c07e503** (`dev/2.2.2-integration` after the "faster dataflow on recursive code"
merge). Every answer is the same on both builds. Logs in `logs-w20/r666/` (666ca9d44), `logs-r06c07e5/` (06c07e503) and `logs-w20/` (fixtures), per-repo
notes in `notes/`. Rust deps fetched before the runs.

**Result: 50 right of 60.** New findings: P42, P43, T30. The other misses are P11, T7 and R2.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| jmespath | py | 2812594 | 6/10 | P11, P42 x2, P43 | 0.3s |
| inflect | py | 2084a52 | 9/10 | P42 | 0.4s |
| dayjs | js | 86949ca | 9/10 | T7 | 0.7s |
| commander.js | js (checkJs) | 1000d99 | 8/10 | T30, T7 | 0.5s |
| fastrand | rust | 3ec0158 | 8/10 | R2 x2 | 36s |
| byteorder | rust | 26fab70 | 10/10 | | 28s |

New findings:

- **P42 high. Python `def` of `self.<member>` is empty unless the member is called.** P16 fixed `self.method()`;
  a property, a class attribute, a bound method that is passed rather than called, and an instance attribute all
  still give `[]` through `self`, while the same names on a local `e = Engine()` resolve. `refs` of a property
  also skips its `self.args` reads. jmespath `def` of `self._CACHE` (class attribute) and of `self.default_visit`
  (passed to `getattr` as a default); inflect `def` of `self._number_args` (a `@property` with a setter).
  Fixture `py-self-member-def`:
  ```python
  class Engine:
      CACHE = {}
      def __init__(self, fast=False):
          if fast:
              self.impl = "fast"
          else:
              self.impl = "slow"
      @property
      def args(self): ...
      def fallback(self): ...
      def use(self):
          a = self.args          # def: []   expected the property (q1)
          c = self.CACHE         # def: []   expected CACHE = {} (q2)
          f = getattr(self, "x", self.fallback)   # def: []  (q3)
          i = self.impl          # def: []   (q4)
  def outside():
      e = Engine()
      return e.args, e.CACHE, e.fallback, e.impl   # all four resolve (q5-q8)
  ```
  Two smaller misses on the same fixture: `def` of `e.impl` answers only the first of the two branch writes
  (like P39), and `refs` of the `args` property (q10) lists the getter, the setter and `e.args` but not `self.args`.
- **P43 medium. Python `sources` of `self.<attr>` stops at `self`.** jmespath `self._functions` is set in
  `__init__` by `if/else` (121, 123); `sources` at the read (171) answers `this/property/boundary self`. Same
  fixture q9 (`sources` of `self.impl`: expected lines 6 and 8).
- **T30 medium. JavaScript ignores JSDoc types.** `@param`, `@returns` and `@type` give no type, even with
  `checkJs` in tsconfig; only types inferred from code work. commander `callees` of `_dispatchSubcommand` misses
  `subCommand._prepareForParse()`, where `subCommand = this._findCommand(...)` and `_findCommand` is documented
  `@return {Command | undefined}`. Fixture `js-jsdoc-return` (ESM, `checkJs`):
  ```js
  /** @return {Command} */
  first() { return this.commands[0]; }
  dispatch() { const one = this.first(); one.prepare(); }   // callers of prepare: none
  /** @param {Command} c */
  function viaParam(c) { c.prepare(); }                     // not a caller either
  /** @type {Command} */
  const top = makeIt();                                      // makeIt returns JSON.parse(...)
  top.prepare();                                             // not a caller either
  ```
  commander's own help.js gets `cmd._getHelpCommand()` right only because `cmd` is `this` at the one call site.

Known findings seen again: P11 (jmespath `lexer.Lexer().tokenize(...)`, a class reached as a module attribute), T7
(dayjs `l` and commander `parsedValue`, both reassigned inside `if`), R2 (fastrand `gen_mod_u64` is only called
as `self.$mod(...)` inside `macro_rules! rng_integer`, and one `with_rng` call sits in `macro_rules! integer`).

Worth noting as right: dayjs `callers` of `wrapper` and `parseLocale` follow the aliases `Utils.w = wrapper` and
`dayjs.locale = parseLocale`, which adds 70 test calls; fastrand `def` of `random_seed` picks the one of three
`#[cfg]` versions that is active; byteorder `callees` of the trait default `read_int` lists both `read_uint` impls.

# Reruns on 06c07e503 (dev/2.2.2-integration, Dec 12)

`dev/2.2.2-integration` moved from 666ca9d44 to **06c07e503**, which merges `dev/2.2.2-dataflow-blowup` ("resolve
each call once per one-hop query when summarizing", crates/language-flow). Built with
`cargo build --release -p codemod` (prints `codemod 2.2.2`) and reran, one at a time:

| Set | Runs | Compared with | Result |
|---|---|---|---|
| Waves 3 to 10 and their fixtures, with the cargo cache (`rerun-666-all-list.txt`) | 109 | 666ca9d44 | all the same |
| Wave 19 repos and fixtures (memchr below) | 12 | 666ca9d44 | all the same |
| Wave 20 repos and fixtures | 8 | 666ca9d44 | all the same |
| Rust repos as cloned, empty `CARGO_HOME` and offline | 24 | 666ca9d44 | all the same |
| memchr, memory measured (`mem/run-target.sh`) | 1 | 666ca9d44 | same answers; 6,384 MB peak (6,348 before), 313s (325s) |

Nothing regressed and no answer changed, so the counts stay as reported for 666ca9d44. Total wall time over the
129 cached runs went from 982s to 903s, nearly all of it Rust project loading, which varies by about 20% between runs
here; I wouldn't read a speedup into it. Logs in `logs-r06c07e5/` and `logs-r06c07e5-offline/`; the run list is
`rerun-06c-list.txt`; compared with `alldiff.py logs-r06c07e5 logs-r666ca9d logs-w19 logs-w19/fx logs-w20/r666 logs-w20`.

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

# Twenty-second wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip at the time of the run). Logs in `logs-w22/`, fixture
runs in `logs-w22fx/`. Specs in `specs/{blinker,peewee,express,tsyringe,hashbrown,slotmap}.json`. This wave picked
harder code on purpose: dynamic Python, CommonJS with prototypes, a TS DI container, generic-heavy Rust.

**Result: 45 right of 60**, with 4 new findings (T31, T32, T33, R23) and P21 wider. Express alone is 1 of 10.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| blinker | py | c336405 | 8/10 | P11 x2 | 0.2s |
| peewee | py | ec789e8 | 9/10 | P21 (wider) | 2.2s |
| express | js (CommonJS) | 43fca52 | 1/10 | **T32** x6, **T31** x2, T7 | 0.2s |
| tsyringe | ts | 7822233 | 8/10 | **T33** x2 | 0.5s |
| hashbrown | rust | b904f42 | 10/10 | | 56s |
| slotmap | rust | eccedef | 9/10 | **R23** | 26s |

## New findings

- **T31 medium. JavaScript `def` stops at a CommonJS `require` binding.** express `def` of `View` at
  application.js:134 answers `var View = require('./view')` (:18), and `def` of `compileETag` at :365 answers
  `var compileETag = require('./utils').compileETag` (:21). The call graph does follow `require`: callers of
  `function View` list `new View(...)` in another file, and callees list `View` as a callback. Fixture
  `js-proto-cjs` q6, q7 (expected lib/utils.js:2 and lib/view.js:4).

- **T32 high for older Node code. JavaScript methods assigned as properties have no call edges through `this` or an
  instance.** `View.prototype.lookup = function lookup(name) {...}`: callers of `lookup` miss both
  `this.lookup(name)` in the constructor and `new View('a').lookup('b')` in another file, callees of `lookup`
  miss `this.resolve(...)`, and `def` of `v.lookup` is empty. On an object (`var app = module.exports = {};
  app.setup = function setup() {...}`) the direct `app.setup()` is found but `this.setup()` inside
  `app.init` is not. Express is written this way throughout: callers of `enabled`, `defaultConfiguration`,
  `lookup`, `resolve` are all 0, and callees of `enable` and `defaultConfiguration` miss every `this.set(...)`.
  Fixture `js-proto-cjs` q1 to q5, q8:

  ```js
  function View(name) { this.path = this.lookup(name); }       // not a caller of lookup
  View.prototype.lookup = function lookup(name) { return this.resolve('/', name); };  // no callees
  View.prototype.resolve = function resolve(dir, file) { return dir + file; };
  ```

- **T33 medium. The type of a TypeScript constructor parameter property is not used for calls through it.** tsyringe
  `constructor(private parent?: InternalDependencyContainer)`: callers of `getRegistration` miss
  `this.parent.getRegistration(token)` (dependency-container.ts:499) and callers of `isRegistered` miss
  `this.parent.isRegistered(token, true)` (:394). The same call through a declared field is found. `def` of `this.parent` itself is right (the
  parameter). Fixture `ts-param-property`: `def` of `this.parent.get()` and `this.peer.get()` is empty,
  `this.other.get()` works.

- **R23 low. Rust `callees` of a call on a generic bound lists only the impls written out in the crate, never the
  trait method.** slotmap `callees` of `SlotMap::remove` misses `key.data()` (`K: Key`), because every `Key` impl
  is made by `new_key_type!`. `callers` of `Key::data` does find the call. Fixture `rs-impl-bound-method`: with no
  impl, or with only a `macro_rules!` impl, `callees` of `remove` is 0; with one plain impl it lists that impl.

- **P21 is wider: a plain module's `from mod import *` loses callers too, not only a package re-export.** peewee's
  tests do `from peewee import *` (`chunked` is in `__all__`); callers of `chunked` find 4 of 13 and miss the 9 test
  calls in tests/db_tests.py and tests/models.py. `def` from the test is right. Fixture `py-star-module-all`:
  callers of `chunked` 0, while `quote` imported by name is found.

## Known findings seen again

- **P11.** blinker `callers` of `Signal.send` miss about 24 calls in tests/test_signals.py on `sig = blinker.Signal()`,
  and `callers` of `Namespace.signal` miss tests/test_signals.py:207-209 (`ns = blinker.Namespace()`).
  Repro: `fixtures/py-module-attr-ctor`.
- **T7 in JavaScript.** express `sources` of `view` at application.js:574 gives only `var view;` (:527) and misses
  `view = cache[name]` (:545) and `view = new View(...)` (:552).

## Cases that worked

- Python callers of a name bound to a `lambda` (peewee `is_model`, all 16 sites in 2 files).
- Python `sources` that skips an annotation-only line correctly enough (blinker `sender_id` lists the two `if`
  branches; it also lists the bare `sender_id: c.Hashable`, harmless).
- TS DI container: callers through `this.interceptors.preResolution.getAll(...)`, 17 `isRegistered` test calls on
  `container.createChildContainer()` results, refs across `instanceof` and type positions.
- hashbrown: closures passed to `find_or_find_insert_index` listed as callees, `def` into raw.rs through
  `self.table`, callers inside a `ScopeGuard` closure.
- slotmap: `def` of `DefaultKey` lands on the `new_key_type!` invocation; callers through `self.sm.remove_from_slot`.

## Harness note

The probe could not pick a function written as `X.prototype.m = function m() {}` or `name = lambda ...` and
answered "no enclosing function" for those queries. I fixed the probe (`probe/src/workflow.ts`: a property assigned
a function, and `lambda`, now count) and reran express, peewee and the fixtures; the numbers above are from the rerun.

## Repros (one line each)

| Finding | Repro |
|---|---|
| T31 | `fixtures/js-proto-cjs`: `def lib/app.js:12 compile` gives lib/app.js:3, expected lib/utils.js:2 |
| T32 | `fixtures/js-proto-cjs`: `callers lib/view.js:9 lookup` is 0, expected lib/view.js:6 and lib/app.js:17 |
| T33 | `fixtures/ts-param-property`: `def a.ts:8 get` (`this.parent.get()`) is empty, expected a.ts:6 |
| R23 | `fixtures/rs-impl-bound-method`: `callees src/lib.rs:20 remove2` is 0, expected `Plain::data2` (src/lib.rs:6) |
| P21 wider | `fixtures/py-star-module-all`: `callers mod.py:4 chunked` is 0, expected tests/test_star.py:5 |

# Twenty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w23/`, fixture runs in `logs-w22fx/`.
Specs in `specs/{invoke,schema,koa,axios,class-validator,lru-rs}.json`.

**Result: 51 right of 60**, with 1 new finding (P44). T32 turns out wider than wave 22 said: `this` has no type
in any object-literal method, in TypeScript too. The other misses are T31, T7, P2 and P19.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| invoke | py | 6a71e68 | 9/10 | P19 | 0.4s |
| schema | py | 310a123 | 8/10 | **P44**, P2 | 0.2s |
| koa | js (CommonJS) | cac592c | 4/10 | T32 x4, T31, T7 | 0.1s |
| axios | js (ESM) | 26fd9fd | 10/10 | | 0.5s |
| class-validator | ts | 2e1a5c2 | 10/10 | | 0.3s |
| lru-rs | rust | ada9aaf | 10/10 | | 20s |

## New finding

- **P44 medium. Python `callers` and `callees` ignore a receiver typed by a TypeVar bound, though `def` uses it.**
  schema `And.validate` iterates `for sub_schema in self._build_schemas()` (`-> List[TSchema]`,
  `TSchema = TypeVar("TSchema", bound="Schema")`), so `sub_schema.validate(...)` is `Schema.validate`; `callees` of
  `And.validate` lists only `_build_schemas`. Fixture `py-typevar-bound-plain`:

  ```python
  T = TypeVar("T", bound=Schema)
  def plain(x: T) -> None:
      x.validate(1)      # def -> Schema.validate, right; not in callers of Schema.validate, callees of plain is 0
  ```

  When the TypeVar comes back from a method of a `Generic[TSchema]` class (`self.one().validate()` or the loop
  above), even `def` is empty (fixture `py-typevar-bound-iter` q2, q3); that part is P13.

## Known findings, wider or seen again

- **T32 is wider: `this` has no type in any object-literal method, JavaScript or TypeScript.** koa's response.js and
  context.js are `module.exports = { remove(field) {...}, set(field) { this.remove(...) } }`: callers of `remove`,
  `redirect` and context `toJSON` are 0 (9 + 2 + 1 calls through `this`), and callees of `back` is 0. Fixture
  `js-object-literal-this`: callers of `remove` is 0 in response.js (CommonJS) and in esm.mjs; in lit.ts (the same
  code as TypeScript) callers finds only `proto.remove(field)` and `def` of `this.remove` is empty. TypeScript gives
  `this` the object literal's type here.
- **T31 again.** koa `def` of `isStream` at application.js:347 answers the local `require('./is-stream.js')` (:22).
- **T7 in JavaScript again.** koa `sources` of `stream` at application.js:349 gives only `let stream` (:343) and
  misses the three `else if` assignments (:345, :346, :347).
- **P2 (loop).** schema `sources` of `data` at :162 gives the parameter only, not `data = sub_schema.validate(...)` in
  the `for` body (:161). Repro: `fixtures/py-sources-loop-kill`.
- **P19.** invoke `callers` of `Loader.load` misses program.py:716 `loader.load(coll_name)`, where
  `loader = self.loader_class(...)` and `self.loader_class = loader_class or FilesystemLoader`.

## T33 narrowed

class-validator `def` of `this.validatorOptions` (a `private validatorOptions?` constructor parameter) lands on the
parameter, right. Rerunning `ts-param-property` with that query shows the same: `def` of `this.parent` is right, and
only calls through it (`this.parent.get()`) are lost. Wave 22's text is updated to say so.

## Cases that worked

- axios (ESM JavaScript): 104 callers of `mergeConfig` across lib and tests, callers through
  `const merge = mergeMap[prop] || mergeDeepProperties; merge(...)`, callees through an arrow passed as an argument.
- class-validator: TypeScript overloads (`validate`, `validateSync` both reach `coreValidate`), callers of
  `registerDecorator` from sample and test decorators, callees inside `Promise.all(...).then(() => ...)`.
- invoke: callers through `map(self.transform, ...)` and `map(coll.transform, ...)` (as `callback`), string
  annotations (`runner: "Runner"` gives `Runner.run`).
- lru-rs: `LruCache::construct` from 6 constructors, 16 callers of `KeyWrapper::from_ref` in `Borrow` impls and
  generic methods, a shadowed `let node_ref` in `sources`.

## Repros (one line each)

| Finding | Repro |
|---|---|
| P44 | `fixtures/py-typevar-bound-plain`: `callers m.py:5 validate` lists only m.py:17, expected m.py:13 too |
| T32 (object literal) | `fixtures/js-object-literal-this`: `callers response.js:3 remove` is 0, expected response.js:8 |

# Twenty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w24/`, fixture runs in `logs-w24fx/` and
`logs-w24fx2/`. Specs in `specs/{transitions,voluptuous,qs,eventemitter3,typedi,dashmap}.json`.

**Result: 53 right of 60**, with 2 new findings (P45, T34). The other misses are P21 (wider, seen again), T32 and R9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| transitions | py (with .pyi stubs) | bd42b38 | 9/10 | **P45** | 0.6s |
| voluptuous | py | 92c6baf | 8/10 | P21 x2 | 0.2s |
| qs | js (CommonJS) | 40fd4f9 | 9/10 | **T34** | 0.3s |
| eventemitter3 | js (CommonJS, prototype) | b0144e9 | 9/10 | T32 | 0.1s |
| typedi | ts | 7c6ac12 | 10/10 | | 0.1s |
| dashmap | rust | 366ce7e | 8/10 | R9 x2 | 8s |

## New findings

- **P45 medium. Python `refs` lose every use in other modules when a `.pyi` stub sits beside the module.** Only the
  import lines are left. transitions ships `core.pyi` next to `core.py`; `refs` of `EventData` at core.py:308 lists
  15 places, all imports, and misses `EventData(...)` at nesting.py:775 and asyncio.py:189, the base class
  `AsyncEventData(EventData)` at asyncio.py:172, and both `assertIsInstance(event_data, EventData)` in tests.
  `def` and `callers` are unaffected (callers of `__init__` finds both constructor calls). Repro: the same package as
  fixture `py-refs-after-import` (refs = 8, right) plus a `core.pyi`, fixture `py-refs-pyi-stub` (refs = 5;
  `pkg/ext.py:4`, `pkg/ext.py:9` and `tests/test_core.py:6` are gone; refs of `make` loses `tests/test_core.py:6`).
- **T34 medium. JavaScript `def` of a CommonJS export stops at the `module.exports = { name: name }` property.**
  qs `def` of `utils.combine` at parse.js:162 answers utils.js:696 (`combine: combine` in the exports object), not
  the function at utils.js:644. `callers` of the function does follow the same path (49 callers, right). This is
  the step after T31: `def` now goes through `require`, then stops one link short. Repro: fixture
  `js-cjs-exports-object` (`def` of `utils.combine` and `utils.compact` land on lines 12 and 13 of the exports
  object; callers of both are right).

## Known findings seen again

- **P21 wider.** voluptuous `callers` of `Schema.extend` (1 of 15) and `Schema._compile_mapping` (2 of 3) miss every
  call in `voluptuous/tests/tests.py`, which imports `Schema` from `voluptuous`, whose `__init__.py` does
  `from voluptuous.schema_builder import *` (no `__all__`).
- **T32.** eventemitter3 `callers` of `EventEmitter.prototype.emit` is 0; the tests call `e.emit(...)` on
  `new EventEmitter()` from `require('../')`.
- **R9.** dashmap defines `determine_shard`, `determine_map` and `shards` inside `cfg_if! { ... }`: `callers` of
  `determine_shard` at lib.rs:441 gives "no enclosing function", and `callers` of `hash_usize` misses lib.rs:397
  (`self.hash_usize(&key)` inside `determine_map`).

## Cases that worked

- transitions: callers through `super(TransitionGraphSupport, self)._change_state(...)`, 54 callers of `listify`
  across the package and its extensions, `def` from `.py` (not the `.pyi`) for a local function, and `sources` of a
  loop iterator.
- qs: callers of `merge` include the two places it is passed as a callback (`mergeOnce(merge, ...)`); calls through
  the callback parameter named `merge` (utils.js:179, 221) are not counted as missing, by our convention.
- typedi: 38 callers of `ContainerInstance.set` through the `Container` constant (`ContainerRegistry.defaultContainer`,
  a `static readonly` field) in src and tests, callers inside arrow callbacks of `forEach`, and decorator files.
- dashmap: 13 callers of `hash_u64` including `self.map.hash_u64` through a struct field, `self.inner.contains_key`
  through `DashSet.inner: DashMap<K, (), S>`.

## Not counted

- The probe cannot ask `callers` from a `class` line (it needs a function); `fx-py-refs-*` q2 asks from `__init__`.
- `js-var-forward-ref` (a function calls `var merge` declared below it) is right: both callers found. It was a
  first guess for qs utils.js:179 before that turned out to be a callback parameter.

# Twenty-fifth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w25/`; aho-corasick rerun with q8 on the
right line in `logs-w25b/`; fixture run in `logs-w25fx/`. Specs in
`specs/{yargs-parser,path-to-regexp,debug,mistune,cerberus,aho-corasick}.json`.

**Result: 57 right of 60**, the best wave so far, with 1 new finding (T35). The other misses are T7 and P33.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| yargs-parser | ts | 495259f | 10/10 | | 0.2s |
| path-to-regexp | ts | fa86f57 | 9/10 | T7 | 0.1s |
| debug | js (CommonJS) | 666dbc5 | 9/10 | **T35** | 0.1s |
| mistune | py | f7ec702 | 9/10 | P33 | 0.2s |
| cerberus | py | 83f5dad | 10/10 | | 0.1s |
| aho-corasick | rust | 6c0abf5 | 10/10 | | 50s |

## New finding

- **T35 medium. JavaScript `def` of a property assigned onto a function (`f.prop = g`) is empty, though `callers`
  finds the same call.** debug builds its API as `createDebug.coerce = coerce; createDebug.enable = enable; ...`
  inside `setup`. `def` of `createDebug.coerce` at common.js:82 is empty, while `callers` of `function coerce` lists
  that exact call, and callers of `enable` find all 13 calls, in src and in the tests through
  `require('./src')` and two more `module.exports = require(...)` hops. T32 already says `def` of an instance
  method (`v.lookup`) is empty; this is the case with no `this` and no instance. Repro: fixture
  `js-fn-expando-def`:

  ```js
  function make(x) { return make.helper(x); }     // def of make.helper: empty; callers of helper: this call
  make.helper = function helper(x) { return x + 1; };
  make.twice = twice;                              // same for a named function assigned later
  ```

## Known findings seen again

- **T7.** path-to-regexp `sources` of `path` at index.ts:166 (read inside the nested `writePath`) gives only
  `let path = ""` (:160) and misses `path += chars[index++]` (:184), `path += char` (:242) and `path = ""` (:168).
- **P33.** mistune `class BlockParser(Parser[BlockState])`: `callees` of `BlockParser.parse` miss
  `self.compile_sc(rules)` and `self.parse_method(m, state)`, both defined on `Parser(Generic[ST])`.

## Cases that worked

- yargs-parser: 24 to 44 callers each of nested functions inside a 1300-line method, an overloaded nested function
  (`checkAllAliases`, 5 overload signatures, 44 callers), callers inside `forEach` callbacks.
- debug: callers of functions reached only as properties of a function (`createDebug.enable(...)`), across three
  `module.exports = require(...)` hops into the tests. That is the T32 shape working when there is no `this`.
- cerberus: name-mangled private methods (`self.__normalize_mapping`, `self.__validate_logical`, 4 to 12 callers
  each), all right; a class built by a metaclass call (`Validator = InspectedValidator('Validator', ...)`) did not
  get in the way.
- mistune: a string annotation (`block: "BlockParser"`) in a plugin gives the caller of `extract_block_quote`.
- aho-corasick: `self.aut.try_find(...)` on an `Arc<dyn AcAutomaton>` resolves to the `impl Automaton for
  Arc<dyn AcAutomaton>` method (:2758), callers through typed builder fields (`self.dfa`, `self.nfa_contiguous`),
  and `def` of `nfa.patterns_len()` lands on the trait impl for the noncontiguous NFA.

## Not counted

- aho-corasick q8 first asked one line too low (2223) and got "no node"; rerun on :2222 is right (`logs-w25b/`).
- qs-style calls through a parameter that holds a function are not required, by our convention.

# Twenty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w26/`; fixture run in `logs-w26fx/`.
Specs in `specs/{node-semver,JSON-Patch,got,jsonschema,wtforms,async-channel}.json`.

**Result: 56 right of 60**, with 1 new finding (P46). The other misses are T31, P31 and R9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| node-semver | js (CommonJS) | b37b033 | 9/10 | T31 | 0.2s |
| JSON-Patch | ts | 73fc967 | 10/10 | | 0.1s |
| got | ts | 25cb4bf | 10/10 | | 0.7s |
| jsonschema | py | c17aa66 | 10/10 | | 0.3s |
| wtforms | py | 0b12826 | 8/10 | **P46**, P31 | 0.2s |
| async-channel | rust | d9842d6 | 9/10 | R9 | 11s |

## New finding

- **P46 medium. Python `self()` inside a class is counted as a constructor call.** wtforms `Label.__str__` and
  `Label.__html__` both `return self()`, which runs `Label.__call__`. `callers` of `Label.__init__` (core.py:467)
  lists both as `constructor` calls, and `callers` of `__call__` stays empty. P25 already says calls on a callable
  instance don't reach `__call__`; this is the other half: `self(...)` is sent to `__init__` instead, so a rename
  of the constructor's parameters would touch two calls that never pass them. Repro: fixture
  `py-self-call-ctor`:

  ```python
  class Label:
      def __init__(self, text): self.text = text
      def __str__(self): return self()             # callers of __init__ list this; callees of __str__ = __init__
      def render(self): return self(prefix="> ")   # same
      def __call__(self, prefix=""): return prefix + self.text   # callers: [] (expected :6, :9, use.py:6)
  ```

## Known findings seen again

- **T31.** node-semver `def` of `compare` at functions/gt.js:4 answers the local `const compare = require('./compare')`
  (:3), not `const compare = (a, b, loose) => ...` in functions/compare.js:4. `callers` of the function follows the
  same `require` (12 calls in 10 files, plus the tests). Wave 24 saw `def` go through `require` for a member
  (`utils.combine`); a bare name bound to the whole export still stops at the binding.
- **P31.** wtforms `callers` of `SelectField.pre_validate` (choices.py:486) is empty; `Field.validate` calls
  `self.pre_validate(form)` (core.py:246), which runs the override for every SelectField.
- **R9.** async-channel `callers` of `Channel::close` (lib.rs:95) gives 3 of 4: it misses `this.channel.close()` at
  :610 in `impl PinnedDrop for Receiver<T>`, which sits inside the `pin_project_lite::pin_project!` macro call.

## Cases that worked (no fixture)

- TypeScript imports written with a `.js` extension (`from './helpers.js'`) resolve to the `.ts` file (JSON-Patch,
  got), including a renamed default import (`import timedOut from './timed-out.js'`).
- Functions written as object-literal properties of a dispatch table (`objOps = { add: function (...) {...} }`) are
  found as the enclosing functions of their calls (JSON-Patch q1, q8).
- A function passed through `externalValidator || validator` and called as `validateFunction(...)` is listed as a
  callee (JSON-Patch q4).
- Rust calls through `Arc<Channel<T>>` (`self.channel.close()`), through a `pin_project` projection
  (`this.sender.try_send(msg)`) and through `Pin<&mut Self>` (`self.try_recv()`) all resolve.
- Python module-attribute calls in tests (`validators.validator_for(...)`, `validators.create(...)`) and
  `from mod import (a, b)` lists resolve in full (jsonschema q1, q3, q10).

# Twenty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w27/`; reruns with corrected lines in
`logs-w27b/` (minimist q8, q10), `logs-w27c/` (scule q10) and `logs-w27d/` (cssselect q2); fixture runs in
`logs-w27fx/` and `logs-w27fx2/`. Specs in
`specs/{minimist,scule,fast-glob,python-markdown,cssselect,thread_local-rs}.json`.

**Result: 54 right of 60**, with no new findings. The misses are T7 (x3), T28, P11 and P9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| minimist | js (CommonJS) | ecfdaea | 8/10 | T7 x2 | 0.1s |
| scule | ts | 5bc6804 | 9/10 | T7 | 0.1s |
| fast-glob | ts | bfe4a68 | 9/10 | T28 | 0.1s |
| Python-Markdown | py | 748c156 | 9/10 | P11 | 0.3s |
| cssselect | py | 38ee1a5 | 9/10 | P9 | 0.2s |
| thread_local | rust | 69fb050 | 10/10 | | 9s |

## Known findings seen again

- **T7 (also plain JavaScript).** minimist `sources` of `args` at index.js:153 gives only the parameter (:23) and
  misses `args = args.slice(0, args.indexOf('--'))` (:150); `sources` of `notFlags` at :265 gives only
  `var notFlags = []` (:146) and misses `notFlags = args.slice(...)` (:149). Both assignments sit in one `if`. scule
  `sources` of `buff` at index.ts:78 gives only `let buff = ""` (:38) and misses the four reassignments in the loop
  (:48, :58, :66, :73).
- **T28.** fast-glob `def` of `utils.pattern.isDynamicPattern` at index.ts:107 is empty. `utils/index.ts` does
  `export * as pattern from './pattern.js'`. `callers` of the function finds this call and 98 more.
- **P11.** Python-Markdown `callers` of `Registry.get_index_for_name` misses the 4 calls in tests/test_apis.py, where
  `r = markdown.util.Registry()`. Fixture `py-dotted-ctor` shows it is the module-attribute constructor, not the
  `Generic[_T]` base: `from pkg.util import Plain, Reg; Plain().get()` and `Reg().get()` are found;
  `util.Plain().get()` (after `from . import util`), `pkg.util.Plain().get()` and `util.Reg().get()` are not.
- **P9.** cssselect `callers` of `XPathExpr.add_name_test` misses xpath.py:403, `for e in (self.xpath(s) for s in
  selector_list): e.add_name_test()`, where `xpath` returns `XPathExpr`. Fixture `py-loop-elem-type`: only
  `e = self.make(s); e.tag()` is found; `for e in` over a generator expression, a list comprehension and a method
  returning `list[Expr]` all lose the type.

## Cases that worked (no fixture)

- Calls inside nested `forEach(function (x) {...})` callbacks in one big CommonJS function (minimist q1, 15 of 15),
  and a function passed by name to `.filter(isBooleanKey)` listed as a caller.
- TS overloads: `def` of `splitByCase` answers the first overload signature, and callers of the implementation
  signature find all calls (scule).
- 99 callers through `utils.pattern.*` (`export * as`) and `import * as util from './pattern'` in the spec files
  (fast-glob q1).
- Python `self.md.is_block_level(...)` where `self.md` is set from an annotated `md: Markdown` parameter, in 5 files
  (Python-Markdown q8, 9 of 9); `@staticmethod` called as `self._check_of_type_element(...)` (cssselect q2).
- Rust `def` of `thread_id::get()` lands inside a `cfg_if!` block (thread_id.rs:172), and `callers` of
  `ThreadLocal::get_or_try` follows `self.inner.get_or_try(...)` from the `CachedThreadLocal` wrapper.


# Twenty-eighth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w28/`; change-case q6 rerun with a
corrected line in `logs-w28b/` (line 40 names `capitalCase` twice, so the query hit the local `const`; line 38 holds
`changeCase.camelCase` alone); fixture run in `logs-w28fx/`. Specs in
`specs/{picomatch,change-case,citty,parsel,w3lib,termcolor}.json`.

**Result: 57 right of 60**, with two new findings (T36, T37), both from picomatch's `exports.name = ...` style. The
third miss is P9.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| picomatch | js (CommonJS) | 9fab7bf | 8/10 | T36, T37 | 0.2s |
| change-case | ts (monorepo) | 9d5505c | 10/10 | | 0.1s |
| citty | ts | 3e342fe | 10/10 | | 0.1s |
| parsel | py | f458edd | 9/10 | P9 | 0.2s |
| w3lib | py | 54f6222 | 10/10 | | 0.1s |
| termcolor | rust | d672e7b | 10/10 | | 16s |

## New findings

- **T36 medium. JavaScript `def` of `mod.name` is empty when the module exports with `exports.name = ...`.**
  picomatch's lib/utils.js is all `exports.removePrefix = (input, state = {}) => {...}` lines, and parse.js uses
  `const utils = require('./utils')`. `def` of `utils.removePrefix` at parse.js:1424 is empty. `callers` of the same
  functions do follow the path (q3, q8: `utils.escapeLast(...)` and `utils.wrapOutput(...)` are found). T31 stops
  at the `require` line, T34 stops at a `module.exports = { name: name }` property, T35 is empty for `f.prop = g`;
  this is the `exports.name =` / `module.exports.name =` form, and it is empty even when the right-hand side is a
  named function. Repro: fixture `js-cjs-exports-dot`, q1, q4, q5:

  ```js
  // lib/u.js
  exports.isObj = v => v !== null && typeof v === 'object';       // :2
  exports.last = (s, i) => { if (i > 0) return exports.last(s, i - 1); return exports.isObj(s); };
  function named(x) { return x; }                                   // :7
  exports.named = named;
  module.exports.plain = function plain(y) { return module.exports.plain(y); };
  // lib/main.js
  const u = require('./u');
  function run(a) { u.isObj(a); u.last(a, 1); u.plain(a); return u.named(a); }
  // def of u.isObj, u.last, u.named: all [] (expected u.js:2, :3, :7)
  ```

- **T37 medium. A CommonJS module's calls to itself through `exports.name(...)` are not call edges.** picomatch
  `callers` of `escapeLast` (utils.js:36) lists the 3 calls in parse.js but misses the recursive
  `exports.escapeLast(input, char, idx - 1)` at utils.js:39. In the same fixture, `callers` of `last` lists only
  main.js:5 and misses u.js:4 (`exports.last(...)`), `callers` of `isObj` misses u.js:5 (`exports.isObj(s)`), and
  `callers` of `plain` misses `module.exports.plain(y)` on u.js:9. Calls from other files through `require` are all
  found (q2, q3, q6, q7). This matters for any rename or "is this still used" codemod on older Node packages, where
  helpers often call each other as `exports.x()`.

## Known findings seen again

- **P9.** parsel `callers` of `Selector._warn_if_nested` (selector.py:750) finds :747 but misses :240 in
  `SelectorList.xpath`: `for sel in self: if sel._warn_if_nested(...)`, where `SelectorList(list[_SelectorType])`
  and `_SelectorType` is bound to `Selector`. The loop variable has no type.

## Cases that worked (no fixture)

- picomatch `callers` of `scan` (31): the `lib/picomatch.js` wrapper and `const scan = require('../lib/scan')` in
  test/ and bench/; `callers` of `compileRe` through `picomatch.compileRe(...)`, a
  property assigned onto the exported arrow function (compare T35, which is about `def`).
- change-case `def` of `changeCase.camelCase` through `import * as changeCase` (keys.ts:38), which T4 once broke;
  `callers` of `split` includes `splitFn(...)` where `splitFn = options.split ?? (… ? splitSeparateNumbers : split)`.
- citty `def` of `renderUsage` from the tests through the `src/index.ts` barrel, and `new CLIError(...)` listed as a
  constructor callee of `runCommand`.
- parsel `callers` of `_jsonpath_backend` lists the `@lru_cache` decorator edge, the call in `_compile_jsonpath` and
  the call from the tests.
- w3lib `callees` of `canonicalize_url`: all 8 helpers imported from the private `_url` module, including two calls
  to `_safe_url_split` inside `try`/`except`.
- termcolor `callers` of `should_attempt_color` in both the `cfg(windows)` and `cfg(not(windows))` versions of the
  same method, and `parse_number`, a `fn` nested inside another `fn`.

# Twenty-ninth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w29/`. Specs in
`specs/{emittery,radix3,knitwork,furl,colorama,same-file}.json`.

**Result: 58 right of 60**, with no new findings. Both misses are in furl's tests and are known: P11 and P21.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| emittery | js + d.ts | 0132644 | 10/10 | | 0.3s |
| radix3 (rou3 code) | ts | c3bdbf5 | 10/10 | | 0.6s |
| knitwork | ts | a95f4d4 | 10/10 | | 0.1s |
| furl | py | bb77c48 | 8/10 | P11, P21 | 0.2s |
| colorama | py | 841634e | 10/10 | | 0.2s |
| same-file | rust | 01cad29 | 10/10 | | 18s |

## New findings

None.

## Known findings seen again

- **P11.** `callers` of `Fragment.remove` (furl/furl.py:1251) gives only furl.py:1814. It misses
  tests/test_furl.py:1020, 1023, 1025 and 1028, where the instance comes from `f = furl.Fragment(...)` after
  `import furl`.
- **P21.** `callers` of `is_valid_port` (furl/furl.py:131) gives only furl.py:1473. It misses tests/test_furl.py:2287
  and 2289, `furl.is_valid_port(port)`, because furl/__init__.py re-exports with `from .furl import *`.

## Cases that worked (no fixture)

- emittery: callers of the private `#emitMetaEvent` method; callers that span test/index.js and index.test-d.ts (36 =
  34 test + 2 type-test sites).
- knitwork: `genString` has 14 callers, including calls inside template literals.
- colorama: `AnsiToWin32(orig_stdout).reset_all()` resolves to `AnsiToWin32.reset_all` and leaves out
  `WinTerm.reset_all`; `def` of `enable_vt_processing` goes to winterm.py:178.
- furl: `callees` of `Path.load` lists `quacks_like_a_path_with_segments`, `is_iterable_but_not_string` (common.py:23)
  and `_segments_from_path`.
- same-file: `callers` of the Unix `Handle::from_file` find `Handle::from_file(...)` inside the module and
  `imp::Handle::from_file(file)` in lib.rs; `self.0.dev()` and `self.0.as_file()` resolve through the tuple-struct
  field to the platform `Handle`; `callers` of `is_same_file` include the example binary's function-value use.

# Thirtieth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w30/`; ejs q6 and q9 rerun in
`logs-w30b/` (spec `specs/ejs-b.json`), because those methods are written `key: function () {...}` and the probe
has to point at the `function` token, not the key; fixture run in `logs-w30fx/`. Specs in
`specs/{deepmerge,mlly,python-slugify,pathvalidate,unicase,ejs}.json`. kleur was cloned and dropped: every
function in it is made by one `init()` factory, so it has nothing to check.

**Result: 55 right of 60**, with no new findings. ejs loses 3 (T32 twice, T35), and a fixture shows T35 and T37
are wider than reported: they also hit an ES module that builds a plain object with `u.name = ...`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| deepmerge | js (CommonJS) | d774850 | 10/10 | | 0.1s |
| mlly | ts | beece9b | 10/10 | | 0.1s |
| python-slugify | py | 1993bc3 | 9/10 | P21 | 0.3s |
| pathvalidate | py | 1ca0a50 | 10/10 | | 0.2s |
| unicase | rust | 1e739ff | 9/10 | R9 | 10s |
| ejs | js (ESM) | f40249b | 7/10 | T32 x2, T35 | 0.1s |

## New findings

None. One known finding is wider:

- **T35 and T37 are wider: they also hit an ES module that builds a plain object with `u.name = ...`.** ejs's
  lib/esm/utils.js is `const utils = {}; utils.escapeRegExpChars = function (string) {...}; ... export default
  utils`, and ejs.js does `import utils from './utils.js'`. `def` of `utils.escapeRegExpChars` at ejs.js:566 is
  empty, though `callees` of `includeFile` does follow `utils.shallowCopy(...)` to utils.js:133. The fixture also
  shows that calls through the object inside its own module are not call edges, while the same calls from another
  module are. An object literal (`const v = { esc: function () {} }`) works for both. Repro: fixture
  `js-obj-expando-def`:

  ```js
  // lib/u.js
  const u = {};
  u.esc = function (s) { return s + '!'; };
  function named(x) { return x; }
  u.named = named;
  export function local() { return u.esc('a') + u.named('b'); }   // def of u.esc, u.named: empty; not callers
  export function local2() { const r = u.esc('c'); return r; }     // not a caller either
  export default u;
  // lib/main.js
  import u from './u.js';
  export function run(a) { return u.esc(a) + u.named(a); }        // def: empty; callers: found
  // lib/plain.js
  const v = { esc: function (s) { return s; } };
  export function local3() { return v.esc('d'); }                  // def and callers: right
  ```

## Known findings seen again

- **T32 (x2).** ejs builds `Template.prototype = { createRegex: function () {...}, scanLine: function (line) {...} }`.
  `callers` of `createRegex` misses `this.createRegex()` in the `Template` constructor (ejs.js:522), and `callers` of
  `scanLine` misses `self.scanLine(line)` (ejs.js:762, `self = this`). Both are 0.
- **T35 (wider, above).** ejs `def` of `utils.escapeRegExpChars` at ejs.js:566 is empty.
- **P21.** python-slugify: `callers` of `smart_truncate` (slugify/_legacy.py:68) finds only `_legacy.py:162`. It
  misses 12 calls in tests/test_release.py, tests/test_legacy.py and tools/check_algorithms.py, which do
  `from slugify import smart_truncate`; slugify/__init__.py is `from .slugify import *`, and slugify.py re-exports
  the name from `._legacy` through `__all__`.
- **R9.** unicase: `callers` of `UniCase::unicode` (src/lib.rs:148) finds the three test calls but misses
  `UniCase::unicode(s.$by())` at lib.rs:245, inside the `fn from` that the `from_impl!` macro generates.

## Cases that worked (no fixture)

- deepmerge: `callers` of `deepmerge` finds all 60 calls, including the tests' `merge(...)` through `require('../')`
  and `getMergeFunction(key, options)(...)`, a call through the function it returns; `callees` of `deepmerge` follows
  `options.arrayMerge(...)` to `defaultArrayMerge`, which is assigned on the line above.
- mlly: `callers` of `fileURLToPath` and `findExports` reach the tests through `export * from` in src/index.ts, and a
  fixture that imports the package by its own name (`from "mlly"`).
- python-slugify: `callers` of slugify.py's `_decode_entities` leaves out the same-named function in `_legacy.py`.
- pathvalidate: `callers` of the name-mangled `__validate_win_filename` is right; `callees` of
  `FileNameSanitizer.sanitize` resolves `self._null_value_handler(e)` to the default `NullValueHandler` method set in
  the base `__init__`.
- unicase: `callers` of the test helper `hash` leaves out `Hash::hash` and ascii.rs's own `hash`; `callers` of
  `UniCase::is_ascii` leaves out `str::is_ascii` and a bench function named `is_ascii`; `flat_map(lookup)` counts as a
  callback edge.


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


# Thirty-second wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w32/`; unimport q6 rerun in
`logs-w32b/` (spec `specs/unimport-b.json`), because the first probe was one line off and landed on the
`getMetadata` arrow; fixture runs in `logs-w32fx/`. Specs in
`specs/{cac,body-parser,pyyaml,simplejson,fixedbitset,unimport}.json`.

**Result: 55 right of 60**, with one new finding, **P47**: a Python package kept under `lib/` (pyyaml's
`package_dir={'': 'lib'}`) is not treated as a source root, so every `import yaml` user is invisible. The same
layout under `src/` works. The other misses are T31, P11 and T38, the last one now seen in a real repo.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| cac | ts | 16499bf | 10/10 | | 0.1s |
| body-parser | js (CommonJS) | ce0ae13 | 9/10 | T31 | 0.1s |
| pyyaml | py | 29d7735 | 8/10 | **P47** x2 | 0.2s |
| simplejson | py | ea9a302 | 9/10 | P11 | 0.2s |
| fixedbitset | rust | c2aa9b7 | 10/10 | | 11s |
| unimport | ts | 2c8e185 | 9/10 | T38 | 0.1s |

## New findings

| ID | Repro |
|---|---|
| P47 | `fixtures/py-lib-layout-pkg`: `callers lib/mypkg/__init__.py:1 load` gives only :6 (the package's own call), expected also tests/test_a.py:6 and :10; `def tests/test_a.py:6 load` (`mypkg.load`) is empty, expected lib/mypkg/__init__.py:1 |

- **P47 medium-high for `lib/` layouts. Only `src/` is guessed as a Python source root; `setup.py`
  `package_dir` is not read.** pyyaml keeps its package in `lib/yaml/` and says so with
  `package_dir={'': 'lib'}`. `callers` of `yaml.load` (lib/yaml/__init__.py:74) gives only the three
  in-package calls (`full_load`, `safe_load`, `unsafe_load`) and misses tests/test_dump_load.py:11, 15 and about
  15 calls in tests/legacy_tests; `callers` of `yaml.dump` (:248) is 0 against more than 15 test calls. The
  control fixture `py-src-layout-pkg` is the same code under `src/`, and there `callers` gives all 3 and `def` of
  `mypkg.load` resolves, so the folder name is the whole difference.

## Known findings seen again

- **T38 (in a real repo).** unimport q7: `def` of `unimport.generateTypeDeclarations()` at
  test/dts-disable-import.test.ts:23 is empty, because `createUnimport()` is declared to return the `Unimport`
  interface. `refs` of the interface member (src/types.ts:129) is 0 too. `callers` of the implementing arrow
  (src/context.ts:103) finds all 14 calls, including ones through a destructured `const { generateTypeDeclarations }`.
- **T31.** body-parser q7: `def` of `passthrough` at lib/types/text.js:34 answers the destructured
  `const { normalizeOptions, passthrough } = require('../utils')` (:15), not lib/utils.js:83.
- **P11.** simplejson q9: `callers` of `JSONEncoder.iterencode` (encoder.py:361) misses
  simplejson/tests/test_iterable.py:11, `json.JSONEncoder(**kw).iterencode(obj)` with `import simplejson as json`.

## Cases that worked (no fixture)

- cac: a private method `mri` that calls the imported function `mri` was kept apart: callers of the function give
  only cac.ts:283, callers of the method give the three `this.mri(...)` calls. `globalCommand.hasOption()` and
  `this.globalCommand.outputHelp()` resolve through the `GlobalCommand extends Command` subclass.
- body-parser: callers of `json` (lib/types/json.js:48) find all 13 test calls through `bodyParser.json()`, where
  index.js does `exports.json = require('./lib/types/json')`. That is the shape T36 breaks for `def`.
- pyyaml: self-calls inside the `Reader` and `Composer` mixins are complete.
- simplejson: closures nested in `_make_iterencode` that call each other (including a sibling defined later) are
  complete, and passing `_iterencode_dict` as an argument is reported as an edge.
- fixedbitset: `Self::` and `FixedBitSet::` associated calls, and trait impls (`bitand`, `bitor`, `bitxor`) as
  callers. The `benches/` crate is a separate package that is not in a workspace, so its one
  `grow_and_insert` call is not expected.

# Thirty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w33/` and `logs-w33b/`
(magic-string); magic-string q9 rerun in `logs-w33c/` (spec `specs/magic-string-b.json`), because the first
probe was one line off; fixture runs in `logs-w33fx/`. Specs in
`specs/{tinyglobby,send,markdown-it-py,bleach,rust-hex,magic-string}.json`.

**Result: 56 right of 60**, with one new finding, **T39**: in TypeScript a value taken out of a standard
generic container (an index into `C[]`, `Map<K, C>.get()`, `Array.find()`) gets no type, so method calls on it
are lost to `def`, `callers` and `callees`. All three magic-string misses are T39. The fourth miss is T32.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| tinyglobby | ts | d9f76e1 | 10/10 | | 0.1s |
| send | js (CommonJS) | 4d246b3 | 9/10 | T32 | 0.1s |
| markdown-it-py | py | d504583 | 10/10 | | 0.2s |
| bleach | py | f0355a7 | 10/10 | | 0.3s |
| rust-hex | rust | e25a870 | 10/10 | | 9.7s |
| magic-string | ts | 5dcd2bc | 7/10 | **T39** x3 | 1.1s |

## New findings

| ID | Repro |
|---|---|
| T39 | `fixtures/ts-declare-field-elem`: `def c.ts:5 edit` (`arr[i].edit()` with `const arr: Chunk[]`) is empty, expected a.ts:2; `def b.ts:16 edit` (`this.m.get(i)!.edit()` with `m: Map<number, Chunk>`) is empty, expected a.ts:2. Controls `def b.ts:10 edit` (`new Chunk().edit()`) and `def b.ts:11 edit` (`this.one.edit()`, field `one: Chunk`) resolve |

- **T39 medium. Values from standard generic containers get no type.** magic-string keeps its chunks in
  `byStart: Map<number, Chunk>` and its bundle sources in `sources: BundleSource[]`. So `def` of `chunk.edit` at
  MagicString.ts:925 (`chunk` from `this.byStart.get(start)`) is empty, `callees` of `remove` misses that
  `chunk.edit` call, and `callers` of `trimEndAborted` misses Bundle.ts:517, `source.content.trimEndAborted()` with
  `const source = this.sources[i]`. In the fixture, `callers` of `Chunk.edit` (a.ts:2) finds only the two
  control calls out of 15: every call through an array index (local, plain field or `declare` field), `Map.get`
  (with or without `!` or a narrowing `if`) and `arr.find()` is missing. This is the small repro T17 lacked:
  T17 is the xstate case of the same gap. A `for…of` over the same array (c.ts:12) is still T14.

## Known findings seen again

- **T32.** send q6: `callers` of `SendStream.prototype.error` (index.js:165) is 0; all its calls are
  `this.error(...)` inside other `SendStream.prototype` methods.

## Cases that worked (no fixture)

- tinyglobby: `callers` of the overloaded `globSync` implementation finds all 10 calls, matching grep, across
  the overload signatures.
- send: `callers` of the exported `send` factory finds all 27 test calls; `def` of `SendStream` resolves to
  index.js:93 through the CommonJS export.
- markdown-it-py: `callers` of `Ruler.enable` finds all 17 calls; `validateLink` is found through `state.md`;
  `callees` of `MarkdownIt.parse` gives `StateCore` and `self.core.process`.
- bleach: calls through `from bleach import html5lib_shim` and `html5lib_shim.match_entity(...)` across three
  modules are complete, and `self.` method calls in the linkifier filter are complete.
- rust-hex: trait impls of `FromHex::from_hex` are found as callers through the generic `decode` and the serde
  visitors; closures in `benches/` (a target of the same package) are reported as callers of `encode`/`decode`.
- magic-string: `_split` has 13 callers and all 13 were found (the 14th grep hit is a comment).

# Thirty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w34/`; fixture runs in
`logs-w34fx/`. Specs in `specs/{chokidar,zx,tldextract,backoff,superagent,rust-shlex}.json`.

**Result: 55 right of 60**, with one new finding, **T40**: a generic call signature (`<D>(x: D): D`) inside
a type literal or interface, on its own line after another member with no semicolon, is a parse error, and
everything after it in the file can lose its functions. zx's `src/core.ts` has two of these, so three zx
answers are wrong. The other two misses are T32 and T36 in superagent.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| chokidar | ts | 21f5a56 | 10/10 | | 0.3s |
| zx | ts | 3b04a6a | 7/10 | **T40** x3 | 3.3s |
| tldextract | py | bf7922f | 10/10 | | 0.2s |
| backoff | py | d82b23c | 10/10 | | 0.1s |
| superagent | js (CommonJS) | d26bf6a | 8/10 | T32, T36 | 0.2s |
| rust-shlex | rust | 653936e | 10/10 | | 23s |

## New findings

| ID | Repro |
|---|---|
| T40 | `fixtures/ts-generic-call-sig-asi`: `callers a.ts:11 setShell` gives "no enclosing function", expected a.ts:9 (`useBash`); `callers a.ts:15 helper` gives the same error, expected a.ts:12. The run warns "1 file has syntax errors". `fixtures/ts-generic-call-sig-semi` is the same file with `;` after the first two call signatures, and both answers are right |

- **T40 medium (whole-file damage when it hits). A generic call signature after another member without a
  semicolon does not parse.** TypeScript allows

  ```ts
  type PipeMethod = {
    (file: string): PromisifiedStream
    <D extends Writable>(dest: D): PromisifiedStream<D>
  }
  ```

  but the parser seems to read `PromisifiedStream\n<D extends Writable>` as one generic type and fails. zx's
  src/core.ts has this twice (the `Shell` interface at :183-184 and `PipeMethod` at :251-254); adding `;` at the
  ends of those lines makes the file parse cleanly. With the error, `callers` of `setShell` (:1012) gives "no
  enclosing function" (it has 3 callers, the `useBash`/`usePwsh`/`usePowerShell` arrows); `callers` of
  `parseDuration` puts the call at :486 inside a block starting at :418 instead of `ProcessPromise.timeout`
  (:482); and `callees` of `nothrow` (src/index.ts:38) answers a node at core.ts:418 instead of
  `ProcessPromise.nothrow` (:467). The entry list also shows `cd` and `resolveDefaults` as `ERROR` nodes. This is
  probably in the tree-sitter TypeScript grammar, so the fix may need a grammar patch or a pre-pass; the
  workflow's own warning is the only sign today.

## Known findings seen again

- **T32.** superagent q8: `callees` of `Request.prototype.request` (src/node/index.js:913) finds all plain
  calls (`withDefaultProtocol`, `preserveDotSegments`, `utils.normalizeHostname`, `hasOwn`, `disposeNodeRequest`)
  but none of the `this.` calls (`this._finalizeQueryString()`, `this.set(...)`, `this.auth(...)`).
- **T36.** superagent q9: `def` of `utils.parseLinks` at src/response-base.js:65 (`const utils = require('./utils')`,
  `exports.parseLinks = (value) => ...`) is empty. `callers` through `utils.cleanHeader(...)` work (q3).

## Cases that worked (no fixture)

- chokidar: test calls on `watcher` from a local `cwatch()` helper and from `chokidar.FSWatcher` find all 10
  `unwatch` and all 5 `getWatched` calls across two test files; `callees` of `add` reports its callbacks.
- zx: tests that import `../build/...` (not built) are left out, which is expected; tests that import
  `../src/...` are found (`formatCmd`, `transformMarkdown`).
- tldextract: calls through `tldextract.suffix_list.find_first_response(...)` and through `cache` parameters
  annotated `DiskCache` are found; `def` through `self._get_tld_extractor(session).suffix_index` follows the
  declared return type.
- backoff: calls inside nested `retry` closures are attributed to them; `def` of `_sync.retry_predicate` and
  `backoff.on_exception` (through the package `__init__`) resolve.
- rust-shlex: calls through the `Deref` newtype (`self.inner.quote`) resolve to the bytes-level method, and
  recursion (`unquoted_ok` calling itself) is reported.

# Thirty-fifth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w35/`; fixture runs in
`logs-w35fx/`. Specs in `specs/{execa,croner,morgan,lark,markupsafe,env_logger}.json`.

**Result: 58 right of 60**, with one new finding, **P48**: in Python, `callers` misses a call through a
parameter whose annotation is a subscripted generic class (`tree: Tree[_Leaf_T]`), though `def` of the same
call is right. The other miss is T36 in morgan.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| execa | js (ESM) | 6f856d5 | 10/10 | | 0.7s |
| croner | ts | e4fb041 | 10/10 | | 0.2s |
| morgan | js (CommonJS) | b1272e7 | 9/10 | T36 | 0.1s |
| lark | py | 70bc2f7 | 9/10 | **P48** | 0.6s |
| markupsafe | py | 4e11127 | 10/10 | | 0.2s |
| env_logger | rust | 81832d4 | 10/10 | | 20.5s |

## New findings

| ID | Repro |
|---|---|
| P48 | `fixtures/py-generic-param-sub`: `callers pkg/tree.py:7 walk` gives 0, expected pkg/use.py:8 (`visit`, where `tree: Tree[T]`). `def pkg/use.py:8 walk` is right (pkg/tree.py:7). `fixtures/py-generic-param-plain` is the same with `tree: Tree`, and `callers` finds the call |

- **P48 medium. A subscripted generic annotation hides calls from `callers`.** lark q10: `callers` of
  `Tree.iter_subtrees_topdown` (lark/tree.py:152) finds tests/test_trees.py:62 but not lark/visitors.py:374,
  `for subtree in tree.iter_subtrees_topdown()` inside `visit_topdown(self, tree: Tree[_Leaf_T])`. q9 asked
  `def` at that same call and got tree.py:152, so the type is known in one direction only: the reverse index
  for `callers` seems to skip receivers typed `Class[...]`. Generic classes are common in typed Python
  (`Tree[T]`, `list[Foo]` aside), so this can drop many call sites in typed libraries.

## Known findings seen again

- **T36.** morgan q9: `def` of `morgan.compile` at test/morgan.js:1864 (`var morgan = require('..')`,
  index.js:18 `module.exports.compile = compile`) is empty. `callers` of `compile` finds the same call (q5).

## Cases that worked (no fixture)

- execa: ESM calls across `lib/` find every caller; `callees` of `normalizeOptions` gives all 18 first-party
  calls in its body; `def` of `safeNormalizeFileUrl` lands on lib/arguments/file-url.js:4.
- croner: method calls on `this` and on typed fields inside the `Cron` class are found (`getOnce`, 11 sites),
  and `callees` lists the four `describe*` helpers.
- morgan: `compile` callers include the test's `morgan.compile(...)` and the `.bind(morgan, ...)` references;
  `getip` is also reported as a callback passed to `morgan.token`.
- lark: module functions in `lark/utils.py` called with lambdas (`classify`, `classify_bool`, `bfs`) find all
  callers across `lark/parsers/`.
- markupsafe: `Markup.escape` (a classmethod) finds every `self.escape(...)` in `Markup` and none of the
  same-named attributes on other classes; `def` of `_escape_inner` lands on the `_speedups.pyi` stub, which is
  the first import branch.
- env_logger: workspace crate `env_filter` resolves from the root crate (`self.filter.filter_module` → 
  crates/env_filter/src/filter.rs:77); all 25 `parse_spec` and 19 `try_parse` callers are found.

# Thirty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w36/`; fixture runs in
`logs-w36fx/`. Specs in `specs/{ws,tsup,sqlparse,hyperlink,node-jsonwebtoken,hexyl}.json`.

**Result: 53 right of 60**, with one new finding, **P49**: in Python, when a package's `__init__.py` imports
its own submodule (`from pkg import helpers`), every `from pkg import helpers` elsewhere stops resolving, so
calls through `helpers.x()` drop out of `callers` and `callees`. sqlparse does this for `formatter`, `sql`,
`engine` and others, and loses five answers. The other two misses are T34 (`def` stops at a
`module.exports = { name }` property) in ws and node-jsonwebtoken.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| ws | js (CommonJS) | 56d7ea9 | 9/10 | T34 | 0.3s |
| tsup | ts | 198479b | 10/10 | | 0.1s |
| sqlparse | py | 7d5bbe3 | 5/10 | **P49** x5 | 0.2s |
| hyperlink | py | 978f2e6 | 10/10 | | 0.2s |
| node-jsonwebtoken | js (CommonJS) | b924272 | 9/10 | T34 | 0.1s |
| hexyl | rust | 6ecc29b | 10/10 | | 10s |

## New findings

| ID | Repro |
|---|---|
| P49 | `fixtures/py-pkg-init-submodule-reexport` (`pkg/__init__.py` is `from pkg import helpers`): `callers pkg/helpers.py:1 work` gives 0, expected pkg/use.py:5 (`run`); `callees pkg/use.py:4 run` gives 0, expected `work`. `def pkg/use.py:5 work` is right. `fixtures/py-pkg-init-submodule-plain` is the same with an empty `__init__.py`, and all three answers are right |

- **P49 high for packages that re-export submodules. A package that imports its own submodule hides that
  submodule from everyone else.** sqlparse/__init__.py has `from sqlparse import cli, engine, filters, formatter,
  sql, tokens`, and sqlparse/engine/__init__.py has `from sqlparse.engine import grouping`. After that:
  - q2, q3: `callers` of `formatter.build_filter_stack` and `formatter.validate_options` are empty (expected
    sqlparse/__init__.py:58 and :57, plus cli.py:199 for the second).
  - q8: `callees` of `sqlparse.format` is empty; all four calls go through `engine.`, `formatter.` or `filters.`.
  - q10: `callers` of `grouping.group` is empty (expected engine/filter_stack.py:41, `grouping.group(stmt)`).
  - q7: `callers` of `TokenList.token_first` finds the `self.` call but not tests/test_tokenize.py:107,
    `sql.TokenList([]).token_first()`.

  `lexer`, which sqlparse/__init__.py does not import, works from the same files (q5 finds all 15 `tokenize`
  calls), and `def` still lands on the right function. The name in `__init__.py` probably resolves to itself
  (a cycle) instead of to the submodule file. Re-exporting submodules from `__init__.py` is common in Python
  libraries, so this can hide most cross-module calls in a package.

## Known findings seen again

- **T34.** ws q9: `def` of `subprotocol.parse` at lib/websocket-server.js:292 answers lib/subprotocol.js:62,
  the shorthand `module.exports = { parse }`, instead of `function parse` (:12). `callees` of `handleUpgrade`
  resolves the same call to :12 (q8).
- **T34.** node-jsonwebtoken q9: `def` of `jwt.verify` at test/jwt.malicious.tests.js:24 answers index.js:3,
  the `verify: require('./verify')` property, instead of verify.js:21. `callers` of decode.js's exported function
  finds all 20 `jwt.decode(...)` test calls through the same index.js object (q7).

## Cases that worked (no fixture)

- ws: `this.createError(...)` (19 sites in `Receiver`) and `this.dequeue()` inside arrow callbacks are found;
  `process.nextTick(emitClose, this)` is reported as a callback.
- tsup: `slash` callers across 7 files including `files.map(slash)`; method calls on a typed
  `pluginContainer: PluginContainer` parameter; `logger.*` calls on an object returned by `createLogger()`.
- hyperlink: calls inside generator expressions are attributed to the enclosing method; `callees` of
  `URL.click` lists `@property` getters as well as calls.
- node-jsonwebtoken: `module.exports = function (...)` in lib/ files works for `callers` from both sign.js and
  verify.js; `JsonWebTokenError.call(this, ...)` in the subclasses is found.
- hexyl: calls inside a test-only `macro_rules!` are found and reported at each macro use (`success!`,
  `error!`, 39 sites); `self.` methods on `Printer` resolve across a 600-line impl.

# Thirty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w37/`. Specs in
`specs/{pino,piscina,yarl,isort,multer,rust-csv}.json`. No fixtures this wave.

**Result: 53 right of 60**, with no new finding. Six of the seven misses are in multer, which is written in
the older prototype style that T32 covers (`Counter.prototype.isZero = function ...`, called on
`new Counter()` instances and through `this.`). The seventh is T31 in pino.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| pino | js (CommonJS) | 8faeddc | 9/10 | T31 | 0.2s |
| piscina | ts | 8d961ea | 10/10 | | 0.1s |
| yarl | py | ec7381c | 10/10 | | 0.5s |
| isort | py | 09dcdcb | 10/10 | | 0.3s |
| multer | js (CommonJS) | 2c380d0 | 4/10 | T32 x5, T31 | 0.1s |
| rust-csv | rust | 05612e8 | 10/10 | | 13s |

## New findings

None.

## Known findings seen again

- **T32 (x5, multer).** `lib/counter.js` and `lib/file-appender.js` define methods as
  `X.prototype.m = function ...`; `lib/make-middleware.js` calls them on `var pendingWrites = new Counter()`
  and `appender = new FileAppender(...)`.
  - q2, q3: `callers` of `FileAppender.prototype.insertPlaceholder` / `removePlaceholder` are 0 (expected
    make-middleware.js:356 and eight `appender.removePlaceholder(...)` sites).
  - q4: `callers` of `Counter.prototype.increment` is 0 (expected make-middleware.js:382).
  - q5: `callers` of `Counter.prototype.isZero` is 0 (expected counter.js:23 `this.isZero()` and
    make-middleware.js:186).
  - q10: `callers` of `Multer.prototype._makeMiddleware` is 0 (expected index.js:168, 180, 191, 200, all
    `this._makeMiddleware(...)`).
- **T31 (pino q9, multer q9).** `def` stops at the destructured or plain `require` binding:
  pino `assertLevelComparison` answers pino.js:11; multer `removeUploadedFiles` answers
  test/error-handling.js:8.

Spec note: multer q8 (`index.js:236 multer`) and q10 (`index.js:108 function`) named a token the runner could
not pick on its first two tries; its third try resolved to the enclosing function (`multer` at 236:1 and the
function expression at 108:36), and those answers are judged.

## Cases that worked (no fixture)

- rust-csv q2: `callers` of `ByteRecord::clone_truncated` finds reader.rs:2121 and :2158 (the byte-record
  iterators) and string_record.rs:618, and correctly leaves out reader.rs:2045 and :2082, where `self.rec` is a
  `StringRecord` and the call goes to `StringRecord::clone_truncated`.
- multer q8: `callees` of `multer` finds both `new Multer(...)` constructor calls.
- piscina: tests import `../dist/...`, which isn't built, so test call sites were not required.
- yarl and isort: Python callers across modules, including `self.` and module-qualified calls, all right.

# Thirty-eighth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w38/`; fixture run and the
py-semver rerun (q9 spec fixed) in `logs-w38fx/`. Specs in
`specs/{dotenv,minimatch,fuse,py-semver,pexpect,tempfile}.json`.

**Result: 54 right of 60**, with one new finding, **P50**: in Python, calls through the instance's class
(`cls = type(self); cls.m()`, `type(self).m()`, `self.__class__.m()`) have no call edges, though
`self.m()` to the same method works. python-semver uses `cls = type(self)` in most of its `Version` methods
and loses four answers. The other two misses are known: T34 and T31 in dotenv.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| dotenv | js (CommonJS) | 4c54504 | 8/10 | T34, T31 | 0.1s |
| minimatch | ts | f3eda4b | 10/10 | | 0.2s |
| Fuse.js | ts | fb7076f | 10/10 | | 2.2s |
| python-semver | py | 011d37a | 6/10 | **P50** x4 | 0.2s |
| pexpect | py | fc8f062 | 10/10 | | 0.2s |
| tempfile | rust | 57a1a34 | 10/10 | | 18s |

## New findings

| ID | Repro |
|---|---|
| P50 | `fixtures/py-type-self-cls`: `callers pkg/ver.py:3 bump` finds only `self.bump(...)` at :21, expected also :12 (`cls = type(self); cls.bump(...)`) and :15 (`type(self).bump(1)`); `callers pkg/ver.py:7 check` misses :12 and :18 (`self.__class__.check(2)`); `callees` of `via_local`, `via_direct` and `via_dunder` are all 0. |
| PF7 | **Withdrawn in wave 39**: a decorator applies itself to the function, so this is the same argument-passing edge this report already accepts for decorators. Original note: same fixture: `callers` of a `@staticmethod` or `@classmethod` function lists its own decorator line (`decorator @staticmethod @pkg/ver.py:2:5`) as a caller. Low: an extra, wrong edge on every such method. |

- **P50 medium. In Python, calls through the instance's own class are missed.** `type(self)` and
  `self.__class__` are the usual way to call a classmethod or staticmethod (or build a new instance) so
  that subclasses get their own version. python-semver does `cls = type(self)` at the top of most `Version`
  methods:
  - q3: `callers` of `_increment_prerelease` gives only the PF7 decorator line (expected version.py:490,
    `cls._increment_prerelease(...)`).
  - q4: `callers` of `_validate_identifiers` misses version.py:500, :532, :646.
  - q6: `callers` of `Version.parse` finds 18 call sites, including `cls.parse` in the classmethod
    `is_valid`, but misses version.py:560, `cls.parse(other)` in `compare` after `cls = type(self)`.
  - q10: `callees` of `compare` misses that same `cls.parse(other)`.

  Treating `type(self)` and `self.__class__` as the class of `self` would fix all four.

## Known findings seen again

- **T34 (dotenv q8).** `def` of `dotenv.populate` in cli.js answers lib/main.js:401, the `populate`
  shorthand inside `const DotenvModule = { configDotenv, config, parse, populate }`, not `function populate`
  at :362. `callers` of `populate` goes through it fine (q3 finds all 15).
- **T31 (dotenv q9).** `def` of `optionsFromEnv` stops at lib/main.js:6,
  `const { parseBoolean, optionsFromEnv } = require('./config-options')`.

Spec note: python-semver q9 first asked `def` of `cmd_bump` on `_deprecated.py:399`, whose first `cmd_bump`
is the left-hand name, so the answer (itself) was right but useless. The rerun asks `def` of
`cli.cmd_nextver` on :405 and gets cli.py:74, through `from . import cli`.

## Cases that worked (no fixture)

- minimatch: private `#slashSplit` and `#expandBraces` methods are found as callees and callers; `def` of
  `assertValidPattern` lands on the typed arrow const in assert-valid-pattern.ts.
- Fuse.js: `this._x()` calls in a TS class, and both the default and the named export of computeScore.ts.
- pexpect: `exp.expect_loop(...)` goes to `Expecter.expect_loop`, not to `SpawnBase.expect_loop` of the
  same name, because `exp = Expecter(...)`.
- tempfile: `callers` of `util::create_helper` leaves out `src/file/imp/windows.rs`, which is only built on
  Windows (`#[cfg_attr(windows, path = "windows.rs")]`), so that is right for a Linux build.
- dotenv: `callers` of `populate` and `parse` find the calls through `DotenvModule.x` and
  `dotenv = require('./lib/main')`, including all tests.

# Thirty-ninth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w39/`; fixture runs, the
humansize rerun (q7 and q8 specs fixed) and one extra pyparsing check in `logs-w39fx/`. Specs in
`specs/{cookie,ora,uuid,httpcore,pyparsing,humansize}.json`.

**Result: 55 right of 60**, with one new finding, **T41**: in JavaScript and TypeScript, reading a getter
(`this.size`, `this.#cols`) is not a call edge, so `callers` of any `get x()` is empty. Python already counts
`@property` reads, so the two languages disagree. The other misses are known: P21 twice and P9 in
pyparsing, R21 in humansize.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| cookie | ts | a437ef0 | 10/10 | | 0.1s |
| ora | js (ESM) | 413994c | 9/10 | **T41** | 0.2s |
| uuid | ts | 4337511 | 10/10 | | 0.1s |
| httpcore | py | 10a6582 | 10/10 | | 0.2s |
| pyparsing | py | 2b41a32 | 7/10 | P21 x2, P9 | 1.1s |
| humansize | rust | be4ac44 | 9/10 | R21 | 9s |

## New findings

| ID | Repro |
|---|---|
| T41 | `fixtures/js-getter-read` (a.js): `callers a.js:3 #cols` and `callers a.js:6 size` are 0, expected `area` (:10, `this.#cols * this.size`) and `use` (:16, `box.size`); `callees a.js:9 area` is 0. `fixtures/py-getter-read`, the same shape with `@property`, gets both readers. |

- **T41 medium. JavaScript and TypeScript getters have no callers.** ora q9: `callers` of the private
  getter `get #columns()` (index.js:337) is 0, expected index.js:228, :355 and :655 (`this.#columns`).
  Getters are common in classes (ora has 16), and a refactor that changes one needs to find every read.

PF7 from wave 38 is withdrawn: a decorator line listed as a caller (`@staticmethod`, `@property`,
`@lru_cache(...)`) is the same argument-passing edge this report already accepts for decorators.

## Known findings seen again

- **P21 (pyparsing q3, q7).** pyparsing/core.py has `from .exceptions import *`, and exceptions.py imports
  `col`, `lineno` and `line` from `.util`; helpers.py has `from .core import *`.
  - q3: `callers` of `util.lineno` finds exceptions.py:152 but not core.py:375, and not tools/ (`pp.lineno`).
  - q7: `callees` of `_makeTags` (helpers.py:672) lists only the 4 `.set_parse_action(...)` calls and none of
    the `Suppress(...)`, `Word(...)`, `Group(...)` and similar constructor calls, which all come through the
    star import.
  - Extra check (logs-w39fx/pyparsing-col.log): `callers` of `util.col` finds actions.py and exceptions.py, which
    import it by name, and none of the calls in core.py or helpers.py. So the f-string at core.py:375 is not
    the cause.
- **P9 (pyparsing q9).** `callers` of `ParserElement.try_parse` misses core.py:4751 and :5124,
  `for e in self.exprs: e.try_parse(...)` with `self.exprs: list[ParserElement]`.
- **R21 (humansize q7, rerun).** `callees` of `ISizeFormatter::fmt` misses `self.value.to_f64()` (`T: ToF64`); the
  only `ToF64` impls come from a `macro_rules!` (`impl_to_f64!`).

Spec notes: humansize q7 first asked `callees` of `FormatSize::format_size` in impl_style.rs, a module behind
the `impl_style` feature, which is off by default, so 0 is right there. That also explains why `callers` of
`ISizeFormatter::new` and `SizeFormatter::new` (q3, q4) leave out impl_style.rs, which is correct. q8 was on the
wrong line (23, a `}`); the rerun on 22 is right.

## Cases that worked (no fixture)

- cookie: `const dec = options?.decode ?? defaultDecode; dec(...)` resolves to `defaultDecode` as a callee.
- ora: private methods (`#internalWrite`, `#buildOutputLine`, `#clearDisplay`) through `this.`, and
  `spinner.stopAndPersist` in `oraPromise`, where `spinner = ora(options)`.
- uuid: functions with TypeScript overload signatures (`v1`, `v7`) resolve to the implementation; `callers` of
  `unsafeStringify` finds all 8 versions.
- httpcore: `self._pool._close_connections(...)` in `PoolByteStream`, where `self._pool` comes from an
  `AsyncConnectionPool`-annotated parameter; calls in both `_async` and `_sync` copies.
- pyparsing: `self_skip_ignorables = self._skipIgnorables` then `self_skip_ignorables(...)` is a caller.

# Fortieth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w40/`. Specs in
`specs/{node-server,marked,pyflakes,anyio,similar,nanoid}.json`.

**Result: 60 right of 60**, the first clean wave. No new finding, and no known finding showed up either:
none of the six repos uses CJS `require`, prototype methods, star imports or `type(self)`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| node-server (Hono) | ts | 3c19634 | 10/10 | | 0.2s |
| marked | ts | 3917476 | 10/10 | | 1.6s |
| pyflakes | py | 5324946 | 10/10 | | 0.2s |
| anyio | py | ab0a88f | 10/10 | | 0.8s |
| similar | rust | bf4c758 | 10/10 | | 27s |
| nanoid | js (ESM) | ca08cb0 | 10/10 | | 0.1s |

## New findings

None.

## Known findings seen again

None.

## Notes on judging

- **node-server q3** (`callees listener.ts:225 responseViaCache`): besides the 7 local helpers, it lists
  `outgoing.writeHead()` and `outgoing.end()` resolved to `MockServerResponse` in test/listener.test.ts:994
  and :999. That is a real runtime target: the test passes `new MockServerResponse() as unknown as
  ServerResponse` into the listener. A throwaway fixture confirmed the edge appears only when such a cast
  object is passed in, not by name alone (deleting the caller made it disappear), so it is not a bug. Node's
  own `ServerResponse.writeHead` is external and not required.
- **similar q6** (`callers common.rs:130 diff_ratio`) also lists text/inline.rs:863, which sits behind the
  non-default `inline` feature. It is a real caller; earlier waves saw feature-gated code left out, so the
  analyzer's feature set is not the same in every repo. Counted right.
- **nanoid q9** (`sources non-secure/index.js:26 urlAlphabet`) stops at the import on line 3, which is how
  `sources` treats module imports everywhere. Counted right.
- **marked q4** (`callees helpers.ts:349 expandBlockquoteTabs`) gives only `lines.map(...)`; the
  `splitBlockquoteLine` call is inside the map callback, which by convention belongs to the callback.
- **anyio q4** (`callers _eventloop.py:122 current_time`) finds all 7 source callers, including
  to_interpreter.py through the `from . import current_time` re-export, plus 6 test callers, and rightly
  leaves out _core/_tasks.py, where `current_time` is a local bound to `get_async_backend().current_time`.
- The "no node ... on line N (0 candidates)" lines in nanoid's log are the runner's later tries after the
  first answer succeeded; the first answer is the one judged.

## Cases that worked (no fixture)

- node-server: `callers` across arrow callbacks (`.catch((e) => handleResponseError(e, outgoing))`) and
  47 callers of `createAdaptorServer`, most in tests.
- marked: free functions in helpers.ts called from class methods in Tokenizer.ts, Lexer.ts and Renderer.ts;
  `this.blockTokens()` / `this.inlineTokens()` from `lex`.
- pyflakes: `modReporter._makeDefaultReporter()` through a module alias; recursive `self.getCommonAncestor`.
- anyio: `context.run(set_current_async_library, ...)` and `_runner_stack.callback(reset_current_async_library, ...)`
  as argument edges; `def` through the package's `__init__` re-export.
- similar: `state.sip_round()` on `let mut state = *self`; `crate::algorithms::utils::folded_multiply(...)`
  by full path; `ContentHasher::new` inside `Default::default`.
- nanoid: a function passed as a value (`customRandom(alphabet, defaultSize, random)`) shows as a callback edge
  and as `refs`.

# Forty-first wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w41/`. Specs in
`specs/{superjson,micromatch,apscheduler,environs,destr,indicatif}.json`.

**Result: 58 right of 60**, with no new finding. Both misses are the known T35 in micromatch, whose whole API
is built as `micromatch.name = (...) => ...` on an exported function.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| superjson | ts | 84d65e8 | 10/10 | | 0.2s |
| micromatch | js (CJS) | 8bd704e | 8/10 | T35 x2 | 0.6s |
| apscheduler | py | a37e6c9 | 10/10 | | 0.4s |
| environs | py | 0ab445e | 10/10 | | 0.2s |
| destr | ts | 541b6f9 | 10/10 | | 0.1s |
| indicatif | rust | 440cddd | 10/10 | | 17s |

## New findings

None.

## Known findings seen again

- **T35 x2.** micromatch q7: `def` of `micromatch.braces` at index.js:465 is empty, expected index.js:451
  (`micromatch.braces = (pattern, options) => {`). q8: `def` of `micromatch.isMatch` at index.js:212 is
  empty, expected index.js:128. `callers` of the same two properties work (q3: 5 sites including index.js:465;
  q4: 4,373, mostly tests through `const mm = require('..')`), so only `def` is missing, as T35 describes.

## Notes on judging

- **superjson q1** (`callers plainer.ts:313 walk`) gives only plainer.ts:386 and :448, and rightly leaves out
  accessDeep.ts:111 and :126, which call accessDeep's own `walk`.
- **environs q2** (`callers _get_from_environ`) also finds the two calls inside the nested `def method(self, ...)`
  closures that `_field2method` and `_func2method` build (lines 125 and 169), where `self` is untyped. That is
  more than the convention asks.
- **indicatif q1** (`callers state.rs:46 BarState::finish_using_style`) finds all 9 sites, including the six
  through `self.state()`, which returns a `MutexGuard<BarState>`. It does not mix it up with
  `ProgressBar::finish_using_style` (progress_bar.rs:419), a different method of the same name.
- **micromatch:** for every query the runner's first try errors with "no node ... (0 candidates)", and the
  fallback finds the token. The answers judged are the fallback's.

## Cases that worked (no fixture)

- superjson: same-named local functions in two modules kept apart; `walkRoot` and
  `generateReferentialEqualityAnnotations` as callees of the `serialize` method.
- micromatch: 638 callers of the exported function, nearly all from tests through `require('..')`.
- apscheduler: callers inside f-strings (`timezone_repr`), inside list comprehensions in methods, and
  `pytest.raises(error, callable_from_ref, input)` as an argument edge.
- destr: `JSON.parse(value, jsonParseTransform)` as a callback edge; `sources` of a parameter and of a local.
- indicatif: `Self::with_draw_target` and `ProgressBar::with_draw_target` kept apart from
  `MultiProgress::with_draw_target`; 20 callers of `new_spinner` across examples and tests.

# Forty-second wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w42/`. Specs in
`specs/{jose,polka,cors,prettytable,mccabe,hyperfine}.json`.

**Result: 60 right of 60**, with no new finding.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| jose | ts | 58bb92a | 10/10 | | 0.3s |
| polka | js (CJS) | c36cf8b | 10/10 | | 0.1s |
| cors | js (CJS, IIFE) | 5317ebe | 10/10 | | 0.1s |
| prettytable | py | a2aae1c | 10/10 | | 0.3s |
| mccabe | py | 7f9921b | 10/10 | | 0.1s |
| hyperfine | rust | c516152 | 10/10 | | 17s |

## New findings

None.

## Known findings seen again

None.

## Notes on judging

- polka q10: `def` of `parser` at packages/polka/index.js:32 stops at `const parser = require('@polka/url')` (:4).
  The specifier is a lerna workspace package and the repo has no `node_modules` (no `lerna bootstrap`), so
  it is an unresolved package, not T31. Counted right.
- jose q10: `def` of `checkModulusLength` at jws_sign.ts:93 lands on key.ts:217 (right place) but is labelled
  `kind=external`. Counted right; the label is cosmetic.
- prettytable q1 and q4 list the `@lru_cache` decorator as a callback caller of `_get_size` and
  `_str_block_width`. Decorator edges are OK by our convention.
- prettytable q6 (`callees` of `_compute_widths`) lists property getters (`field_names`, `max_width`, ...)
  as callees. Correct.
- hyperfine q10: two of the three `time_overhead` call sites sit in closures, so the closure is the caller.

## Cases that worked (no fixture)

- cors q10: `callers` of `middlewareWrapper`, exported with `module.exports = middlewareWrapper` inside an
  IIFE, finds all 48 test call sites through `cors = require('../lib')`.
- cors q6: `cors(...)` called inside two nested callbacks is attributed to the inner callback.
- polka q9: `callers` of `Polka#use` finds 24 sites through the `polka()` factory, including chained
  `.use(...).use(...)`.
- prettytable q8: `from_csv` called in tests/conftest.py through the `from prettytable import from_csv`
  re-export in `__init__.py`.
- mccabe q7: `self.graph.connect(...)` resolves to `PathGraph.connect` though `self.graph` starts as `None`
  and is assigned `PathGraph(...)` in other methods.
- hyperfine q6: `def` of `add_exporter(...)` at export/mod.rs:86 goes to the local closure of the same name
  (:80), not the `ExportManager::add_exporter` method.
- hyperfine q10: `callers` of the `Executor::time_overhead` trait declaration finds calls through
  `self.executor` (a trait object).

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

# Forty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w44/`. Specs in
`specs/{magicast,serve-static,finalhandler,h11,tinycss2,http}.json`.

**Result: 59 right of 60**, with no new finding. The one miss is the known T7 in serve-static.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| magicast | ts | e388851 | 10/10 | | 0.4s |
| serve-static | js (CJS) | 6e3606f | 9/10 | T7 | 0.1s |
| finalhandler | js (CJS) | 17a4350 | 10/10 | | 0.1s |
| h11 | py | 62c5068 | 10/10 | | 0.2s |
| tinycss2 | py | 2cab270 | 10/10 | | 0.1s |
| http | rust | e8e7ef1 | 10/10 | | 42s |

## New findings

None.

## Known findings seen again

- **T7 (serve-static q7).** `sources` of `path` at index.js:95 (`send(req, path, opts)`) answers only
  `var path = parseUrl(req).pathname` (:87) and misses the reassignment `path = ''` (:91, inside an `if`).

## Notes on judging

- finalhandler: every helper is called from the anonymous `function (err)` that `finalhandler` returns
  (index.js:78), so that function is the expected caller, and `createHtmlDocument` is called from the nested
  `write` inside `send`.
- tinycss2 q8: `node._serialize_to(write)` (serializer.py:122) calls the node method, not the module
  function, so leaving it out is right.

## Cases that worked (no fixture)

- http q3 and q4: `callers` of `Authority::from_shared` and `PathAndQuery::from_shared`, two associated
  functions with the same name, keep their call sites apart across uri/mod.rs, authority.rs and path.rs.
- http q10: `callers` of `Authority::port` finds `a.port()` inside the closure `|a| a.port()` in
  `self.authority().and_then(...)` (uri/mod.rs:638).
- h11 q5: `self._cstate.process_error(role)` resolves through an attribute assigned `ConnectionState()` in
  `__init__`; q8 lists 9 callees of `_process_event`, including `self._cstate.*` methods in another file.
- finalhandler q8: `callers` of the nested `write` lists the direct call and `onFinished(req, write)` as a
  callback edge.
- magicast q6: `callers` of `detectCodeFormat` includes test call sites inside nested `it(...)` callbacks.
- serve-static q6: `callers` of `serveStatic` (`module.exports = serveStatic`) finds test.js through
  `require('..')`, including `serveStatic.bind(...)`.

# Forty-fifth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w45/` (router q8 rerun in
`logs-w45b/`, fixtures in `logs-w45fx*/`). Specs in
`specs/{rou3,accepts,router,referencing,parsimonious,console}.json`.

**Result: 49 right of 60**, with three new Python findings (P51, P52, P53). Most misses are in
referencing, whose types are all generic (`Registry[D]`).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| rou3 | ts | c3bdbf5 | 9/10 | T7 | 0.6s |
| accepts | js (CJS) | 19db02a | 8/10 | T7, T32 | 0.1s |
| router | js (CJS) | d4f4d86 | 8/10 | T31, T7 | 0.1s |
| referencing | py | da335d1 | 5/10 | P51 x4, P52 | 0.3s |
| parsimonious | py | eb79639 | 9/10 | P53 | 0.2s |
| console | rust | 1532683 | 10/10 | | 16s |

## New findings

| ID | Repro |
|---|---|
| P51 | `fixtures/py-generic-ret`: `def step(self) -> Box[D]: return evolve(self)` (evolve from an uninstalled package), then `a = Box().step(); a.done()` gives no callee for `a.done()`. With `-> Box` it works, and with `-> Box[D]: return self` it works. A class attribute `box: Box[D]` is lost the same way (`self.box.done()` has no edge; `plain_box: Box` works). So a subscripted annotation `X[T]` is never read as `X`; on a return the type only survives when the body can be inferred. |
| P52 | `fixtures/py-try-src/t.py`: `x = a()`, then `try: x = a() + 2` / `except ValueError: raise`, then `print(x)`: `sources` of `x` gives only the first `x = a()` (line 12), which is dead there. Same inside `try`/`else`. A reassignment in straight code or inside an `if` is followed. |
| P53 | `fixtures/py-raise-def`: `from errs import Sub, Base` where `Base` defines `__init__` and `Sub(Base)` doesn't; `def` of `Sub` in `raise Sub(x)` or `e = Sub(x)` is empty, and so is `Base(x)` and `errs.Sub(x)`. Bare `raise Sub` works, an imported class with no `__init__` anywhere works, and in the same file the call resolves (to the class, or for a subclass to the parent's `__init__`). |

- **P51 is the most visible.** referencing's `Registry` methods are all annotated `-> Registry[D]` and return
  `evolve(...)` from attrs, so any chain like `Registry().with_resources([...]).crawl()` or `registry = self.crawl();
  registry.with_resource(...)` loses its edges, and so do the attrs fields `_registry: Registry[D]` and
  `registry: Registry[D]`. It hit 4 of referencing's 10 queries. Generic classes are common in typed Python
  (attrs, pydantic, SQLAlchemy `Mapped[...]`).
- **P52** gives a wrong answer, not just a short one: it names an assignment that the try body overwrote.
- **P53** hits every `raise SomeError(...)` where the exception class comes from another module and inherits an
  `__init__`, which is the usual shape for library exceptions.

## Known findings seen again

- **T7 (rou3 q7).** `sources` of `path` at find.ts:46 answers only the parameter (:22) and misses
  `path = normalizePath(path)` (:26) and `path = path.slice(0, -1)` (:31).
- **T7 (accepts q4).** `sources` of `types` at index.js:105 answers `var types = types_` (:85) and misses
  `types = new Array(arguments.length)` (:89).
- **T7 (router q8).** `sources` of `done` at index.js:236 answers `let done = restore(...)` (:172) and misses
  `done = wrap(done, ...)` (:180). The first try at :180 named the write target, so it was asked again at a read.
- **T32 (accepts q9).** `callers` of `Accepts.prototype.types` is empty; the tests call `accept.types(...)` on
  `accepts(req)`.
- **T31 (router q5).** `def` of `callParam` at index.js:697 stops at `const callParam = require('./lib/param')`
  (:15), although `callees` of `paramCallback` (q9) resolves the same call to lib/param.js:16.

## Notes on judging

- referencing q3 (`callees` of `get_or_retrieve`) lists only `self.crawl()`; it misses
  `registry.with_resource(uri, resource)` (P51). `registry._retrieve(uri)` calls an attrs field holding a
  callable, so leaving it out is right. q4 (`lookup`) misses `self._registry.get_or_retrieve(uri)` and
  `retrieved.registry.anchor(...)` through the fields typed `Registry[D]` (P51); `retrieved.value.*` is a TypeVar
  and not required.
- referencing q1 (`callers` of `crawl`) finds 4 sites; the tests have 13 more on registries built with
  `.with_resources(...)` or `.with_resource(...)`. q10 (`callers` of `with_resource`) finds 30 but misses the
  chained `.with_resource(...).with_resource(...)` (test_core.py:61) and `.crawl().with_resource(...)` (:564).
- referencing q6 is P52: `resource` at _core.py:432 (in the `else:` of the `try`) comes from
  `registry._retrieve(uri)` (:423), not from :418.
- parsimonious q5: `self._uncached_match(...)` in `match_core` is defined only on subclasses, so it isn't
  required.
- router q4: `invokeWithTrace`'s other calls (`handlePromise`, `recordThrown`, `publishEnd`) sit inside the
  callback passed to `runStores`, so they belong to that callback.

## Cases that worked (no fixture)

- console q6: `def` of `move_cursor_up(self, n)` at term.rs:439 follows two glob re-exports
  (`pub(crate) use crate::unix_term::*`, then `pub(crate) use crate::common_term::*`) to common_term.rs:26.
- console q7: `def` of `self.write_through(...)` picks the cfg variant that is on for this platform (term.rs:546).
- accepts q7: `callers` of the constructor `Accepts` finds `new Accepts(req)` and all 32 `accepts(req)` test
  calls through `require('..')` and `module.exports = Accepts`.
- router q1: `callers` of `recordError` reaches index.js through the destructured
  `const { recordError, ... } = require('./lib/tracing')` and `exports.recordError = recordError`.
- rou3 q6: `refs` of `normalizePath` lists all 18 uses across src and tests, and skips the string in an
  `it("normalizePath() ...")` title and the unrelated `normalizePathHelper`.
- parsimonious q2: `callers` of `is_callable` includes `is_callable(v)` inside a dict comprehension in
  `Grammar.__init__`.

# Forty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w46/` (fixtures in
`logs-w46fx*/`). Specs in `specs/{unplugin,type-is,on-finished,dataclasses-json,pyrsistent,bstr}.json`.

**Result: 56 right of 60**, with one new Python finding (P54): an instance of a class defined inside another
class has no type, so no method call on it gets an edge.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| unplugin | ts | 8b76beb | 10/10 | | 0.2s |
| type-is | ts | 74fc347 | 10/10 | | 0.1s |
| on-finished | js (CJS) | 00ed69c | 9/10 | T7 | 0.1s |
| dataclasses-json | py | dc63902 | 10/10 | | 0.2s |
| pyrsistent | py | 0c0b7ae | 7/10 | P54 x3 | 0.3s |
| bstr | rust | cb7e1d4 | 10/10 | | 18s |

## New findings

| ID | Repro |
|---|---|
| P54 | `fixtures/py-nested-class/k.py`: `class Outer3:` with a nested `class Inner3: def poke(self)`, then in a free function `d = Outer3.Inner3(); d.poke()` and `Outer3.Inner3().poke()`: `callees` of `f` is empty and `callers` of `poke` is empty. `n.py` shows the same for `self.Inner(self)`, `Outer.Inner(self)` and a method that returns either. `m.py` is the control: the same code with a module-level class gets every edge, including `self.via_self().poke()`. |

- **P54** hits the "evolver" or "builder" pattern, where a class keeps its helper class nested inside it.
  In pyrsistent, `PMap.evolver()` returns `self._Evolver(self)`, so `self.evolver().set(...)`,
  `evolver.set(...)` and `.persistent()` have no edges (q4, q5, q8). The same shape is common for `Meta`,
  `Config` and builder classes.

## Known findings seen again

- **T7 (on-finished q9).** `sources` of `attached` at index.js:151 answers `var attached = msg.__onFinished`
  (:143) and misses `attached = msg.__onFinished = createListener(msg)` (:147).

## Notes on judging

- pyrsistent q4 (`callees` of `update_with`) lists only `self.evolver()`; it misses `evolver.set(...)` (:350) and
  `evolver.persistent()` (:352). `evolver[key]` is a dunder and not required. q5 (`callees` of `PMap.set`) misses
  the chained `.set(key, val).persistent()` on the evolver. q8 (`callers` of `_Evolver.set`) finds only the
  three calls inside `_Evolver` and misses :291 and :350.
- pyrsistent q1 (`callers` of `_get_bucket`) adds the `@staticmethod` decorator edge, which is fine.
- unplugin q8 is `callees` of the nested `apply` function, and its answer stays inside that function.

## Cases that worked (no fixture)

- unplugin: the same-named `createBuildContext`, `normalizeMessage`, `guessLoader` and `unwrapLoader` in
  `bun/`, `esbuild/`, `rspack/` and `webpack/` are kept apart in every answer.
- type-is: counts checked against grep (`normalize` 13, `match` 19, `hasBody` 8, `is` 47, `contentType` 10).
- on-finished q1: `callers` of `isFinished` follows `module.exports.isFinished = isFinished` and finds all 19
  `onFinished.isFinished(...)` test calls.
- dataclasses-json q8: `sources` of `xs` gives all five assignments in an `if`/`elif` chain (:305 to :315).
- bstr q8: `def` follows the `crate::unicode` re-export; q7 resolves `scalar::inv_memrchr` to scalar.rs:61.

# Forty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w47/` (perfect-debounce q2 asked
again at the right line in `logs-w47b/`, fixtures in `logs-w47fx/`). Specs in
`specs/{listhen,content-disposition,perfect-debounce,itemadapter,typeguard,fst}.json`.

**Result: 54 right of 60**, with one new Python finding (P55): `isinstance(x, C)` does not give `x` the type `C`
inside the branch. The other misses are known (T7 twice, T38 twice, R8).

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| listhen | ts | 2466b69 | 9/10 | T7 | 0.1s |
| content-disposition | ts | 01734c2 | 9/10 | T7 | 0.1s |
| perfect-debounce | ts | 430686f | 8/10 | T38 x2 | 0.1s |
| itemadapter | py | bab5cc7 | 9/10 | P55 | 0.1s |
| typeguard | py | 0322f44 | 10/10 | | 0.3s |
| fst | rust | 5907b47 | 9/10 | R8 | 17s |

## New findings

| ID | Repro |
|---|---|
| P55 | `fixtures/py-dc-ctor/u.py`: `def f(obj: object):` then `if isinstance(obj, Plain): obj.bump()`: `callers` of `Plain.bump` is empty and `callees` of `f` leaves out `obj.bump()`. The same with `isinstance(obj, cls)` in a classmethod: `callers` of `Holder.h` is empty. |

- **P55** is medium. `isinstance` checks are the usual way to branch on a type in Python, and every method call
  inside such a branch on a value typed `object`, `Any` or a union loses its edge. In itemadapter it hides
  `obj.asdict()` in `ItemAdapter._asdict` (q6).

## Known findings seen again

- **T7 (listhen q6).** `sources` of `https` at listen.ts:125 answers `let https = false` (:120) and misses
  `https = await resolveCertificate(httpsOptions)` (:124), the line just above the read.
- **T7 (content-disposition q8).** `sources` of `result` at index.ts:509 answers `let result = type` (:475) and
  misses the three `result += ...` lines (:486, :492, :505).
- **T38 (perfect-debounce q7, q10).** `def` of `debounced.cancel()` and `debounced.isPending()` in the tests is
  empty. `debounce()` returns `DebouncedReturn`, a type alias that intersects a function type with
  `{ cancel: () => void; ... }`. `fixtures/ts-intersect-prop` shows that the interface, plain object type and
  intersection forms all give an empty `def`, though `callees` of the caller does list the arrow functions
  assigned to `cancel`.
- **R8 (fst q8).** `sources` of `addr` at raw/build.rs:269 answers `let mut addr = NONE_ADDRESS` (:261) and
  misses `addr = self.compile(&node)?` (:268).

## Notes on judging

- itemadapter q8 (`callees` of `ItemAdapter.get_json_schema`) lists `cls._get_adapter_class(...)` and resolves
  `adapter_class.get_json_schema(...)` to `AdapterInterface.get_json_schema` through the return annotation
  `type[AdapterInterface]`. It leaves out `_JsonSchemaState(...)`, a dataclass with no written `__init__`.
  `fixtures/py-dc-ctor` shows that `callees` never lists a call to a dataclass, local or imported, while `def` of
  the class name works. Since there is no `__init__` in the source to point at, this is not counted as wrong.
- itemadapter q3 (`callees` of `ItemAdapter.__init__`) lists only `_find_adapter_class`; the other calls go
  through loop variables or a variable holding a class.
- typeguard q2 and q6: `def` of `evaluate_forwardref` (three definitions under `sys.version_info` branches) and
  of the overloaded `check_type` answer the first definition, which is fine.
- fst q7 (`callers` of `Builder::memory`) leaves out two calls inside `macro_rules!` bodies in raw/tests.rs.

## Cases that worked (no fixture)

- listhen q2: `callers` of `generateCACert` finds all 12 test calls through `_private.generateCACert(...)`, where
  `_private` is an exported object literal holding the function.
- listhen q9: `def` of `createDevServer` in cli.ts follows `export { createDevServer } from "./dev"` in
  server/index.ts to dev.ts:49.
- typeguard q8: `callees` of `check_return_type_internal` resolves `exc.append_path_element(...)`, where `exc`
  comes from `except TypeCheckError as exc`.
- typeguard q9: `sources` of `annotation` answers both the parameter and the reassignment inside `try`.
- fst q3: `callees` of `compile` resolves `cell.insert(...)`, where `cell` is bound by
  `if let RegistryEntry::NotFound(cell) = entry`, to registry.rs:124.
- perfect-debounce q1: `callers` of the closure `applyFn` lists all four calls, each under the inner callback it
  sits in.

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

# Fifty-third wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w53/` (flask-sqlalchemy rerun with a
new q7 in `logs-w53b/`; fixture runs in `logs-w53c/` and `logs-w53d/`; real-code checks for P59 in `logs-w53e/`). Specs in `specs/{serve-index,changelogen,unbuild,flask-sqlalchemy,stamina,rustc-demangle}.json`.

**Result: 49 right of 60**, with one new Python finding (P59: at the top level of a function, an assignment inside
a `try` or `with` block does not replace an earlier assignment, so `sources` after the block names only the earlier
one, which the block usually overwrites). None of the 60 questions hit P59; I found it while working out why flask-sqlalchemy's `except`
assignments were found when `fixtures/py-sources-except` still fails. This wave asks 16 `sources` questions (2 or more per repo, most on
variables that are reassigned), and all 11 misses are `sources` answers that leave out a reassignment: T7 six times
(JS and TS), R8 four times (Rust) and P2 once (Python loop). The 44 `callers`, `callees` and `def` answers are all
right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| serve-index | js (CJS) | fc0c0ab | 8/10 | q6 T7, q7 T7 | 0.2s |
| changelogen | ts | 3717bb3 | 8/10 | q6 T7, q7 T7 | 0.1s |
| unbuild | ts | cf1c303 | 8/10 | q7 T7, q8 T7 | 0.1s |
| flask-sqlalchemy | py | 80ac6ef | 10/10 | | 0.2s |
| stamina | py | cec3d12 | 9/10 | q6 P2 | 0.2s |
| rustc-demangle | rust | 811b2bc | 6/10 | q4-q7 R8 | 12s |

## New findings

| ID | Repro |
|---|---|
| P59 | `fixtures/py-except-shapes`, `init_with`: `x = None` (app.py:64), `with lock:` / `x = table[key]` (:66), `return x` (:67). `sources` of `x` at :67 gives only :64, which can never reach :67. Expected :66. |

- **P59 high.** At the top level of a function body, an assignment inside a `try` body or a `with` body is dropped
  from `sources` when the variable was already assigned (or is a parameter) before the block. The answer is then
  only the earlier assignment, which the block always replaces. The fixture (spec `fx-py-except-shapes`, 11
  queries, `logs-w53d/`) narrows it:

  | Function | Shape | `sources` at the read | Expected |
  |---|---|---|---|
  | `plain` | `try: x = ...` / `except: x = 0` | :3 | :3, :5 (P2, as in `py-sources-except`) |
  | `nested_in_if` | `x = None`, then the same `try` inside `if cond:` | :10, :13, :15 | right |
  | `from_param` | param `x`, the `try` inside `if x is None:` | :19, :22, :24 | right |
  | `param_no_if` | param `x`, the `try` at top level | :28 (param) | :30, :32 |
  | `init_first` | `x = None`, the `try` at top level | :37 | :39, :41 |
  | `init_pass` | `x = None`, `try: x = ...` / `except: pass` | :46 | :46, :48 |
  | `init_finally` | `x = None`, `try: x = ...` / `finally:` | :55 | :57 |
  | `init_with` | `x = None`, `with lock: x = ...` | :64 | :66 |
  | `with_in_if` | `x = None`, the `with` inside `if cond:` | :71, :74 | right |
  | `with_no_init` | `with lock: x = ...`, no earlier `x` | :80 | right |
  | `with_then_plain` | as `init_with`, then `y = x` | :85 | :87 |

  So the same block inside an `if` is right, and with no earlier assignment it is right; only a top-level block
  after an earlier assignment loses its assignments. Real code (`logs-w53e/`, specs `*-p59.json`):
  - quart `sources` of `response` at app.py:1638 (`return response` in `finalize_request`) gives only
    `response = await self.make_response(result)` (:1626) and misses
    `response = await self.process_response(ctx, response)` (:1628) in the `try`, the value actually returned.
  - databases `sources` of `instance` at importer.py:35 gives only `instance = module` (:25) and misses
    `instance = getattr(instance, attr_str)` (:28) in the `for` inside the `try`.
  - sqlite-utils `sources` of `result` at db.py:4766 gives :4714, :4723 and :4746 and misses
    `result = self.db.execute(query, params)` (:4718), inside `try` inside `for` inside `with self.db.atomic():`.

  It looks like the same cause as the P2 loop case (`fixtures/py-sources-loop-kill` q1-q3: the first assignment in
  a `for` body is dropped the same way when the variable was assigned before the loop), now shown for `try` and
  `with`, which are not loops. P58 (an assignment after a bare annotation is dropped) may be related too. I gave
  it its own ID because `with` blocks are everywhere in Python and the answer here is not just short but names a
  value that can never reach the read.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 6 times:
  - serve-index `sources` of `iconName` at index.js:486 gives `var iconName = icon.fileName` (:469), which the loop
    above ends with; the right answer is `iconName = list[i]` (:485) on the line before. `sources` of `style` at
    :489 gives `var style = ''` (:460) and misses `style += ...` (:486).
  - changelogen `sources` of `hasMajor` at semver.ts:33 gives the destructuring `let` (:20) and misses
    `hasMajor = true` (:24). `sources` of `type` at :64 gives :47 and misses `type = "minor"` (:55) and
    `type = "patch"` (:57).
  - unbuild `sources` of `relativeInput` at build.ts:221 gives :215 and misses :219 (inside `if`). `sources` of
    `entry` at :328 gives :320 and misses `entry = {...}` (:322).
- **R8** (Rust `sources` drops every reassignment), 4 times in rustc-demangle:
  - `suffix` at lib.rs:146 gives `let mut suffix = ""` (:93) and misses :96, :101, :129 and :137.
  - `style` at :144 gives :94 and misses `style = None` (:138).
  - `len` at legacy.rs:92 gives `let mut len = 0usize` (:81) and misses `len = len.checked_mul(...)...` (:83).
  - `c` at legacy.rs:76 (`while c != 'E'`) gives :75 and misses :87 and :93 inside the loop.
- **P2** (loop variant, as in `fixtures/py-sources-loop-kill`): stamina `sources` of `item` at _core.py:1047
  (`to_send = yield item`, top of a `while True` loop) gives only :1041 (before the loop) and misses the three
  assignments in the loop body (:1053 in `except`, :1059 and :1061 in `else`).

## Notes on judging

- flask-sqlalchemy q7 was first asked at pagination.py:87 for `total`, but the first `total` on that line is the
  attribute in `self.total: int | None = total`, so the question was about the wrong name. I replaced it with
  `sources` of `page` at :138 (`logs-w53b/`): the param (:93) and four reassignments (:101 in `try`, :106 in
  `except`, :118, :130), all found.
- flask-sqlalchemy `sources` of `per_page` at :138 finds all six, including `per_page = 20` (:115) inside
  `except (TypeError, ValueError):`. That `try` sits inside `if per_page is None:`, and inside an `if` the `except`
  case works. `fixtures/py-sources-except` (top-level `try`) still misses its `except` assignments on 06c07e503
  (`logs-w53c/`), and `fixtures/py-sources-loop-kill` q1-q3 are still wrong (q4, straight-line, is right).
- flask-sqlalchemy q1 (`callers` of `_make_metadata`) also finds the two calls through `cls.__fsa__` in model.py
  (:85, :117), a receiver I didn't require.
- flask-sqlalchemy q9 lists the `@staticmethod` decorator line as a caller of `_prepare_page_args`, as usual.
- stamina q8 (`callees` of `_jittered_backoff_for_rcs`) also lists the `CONFIG.testing` property getter twice; fair.
- unbuild q10 and rustc-demangle q10 (`def`) point at the right function but label it `kind=external`; cosmetic.
- changelogen q3 and rustc-demangle q2 put the caller in the arrow or closure the call sits in (`.map((commit) =>
  ...)`, `s.chars().all(|c| ...)`), which is how nested callbacks are counted.

## Cases that worked (no fixture)

- serve-index q4: `fileList.sort(fileSort)` three times, as argument edges.
- serve-index q1: `iconLookup` called from inside a callback (:284) and from `iconStyle` (:468).
- unbuild q1-q3: 10, 6 and 11 callers across src and tests, with no misses.
- stamina q10: `def` of `retry_ctx.with_name(...)` inside a nested generator, where `retry_ctx` comes from a
  `classmethod` in the enclosing function, goes to `_RetryContextIterator.with_name` (:636).
- rustc-demangle q8: `legacy::demangle` and `v0::demangle`, two functions with the same name in sibling modules,
  each resolved to its own file.

# Fifty-fourth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w54/`. Specs in
`specs/{connect,confbox,magic-regexp,flask-wtf,tablib,xshell}.json`.

**Result: 52 right of 60.** No new finding. All 8 misses are `sources` answers that leave out a reassignment:
T7 seven times (JS and TS) and R8 once (Rust). The 8 Python `sources` questions are all right, and each one fits
what P59 (wave 53) predicts: the reassignments sit inside an `if`, or the variable had no earlier value. The
`callers`, `callees` and `def` answers are all right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| connect (senchalabs) | js (CJS) | 98ab0c4 | 6/10 | q4-q7 T7 | 0.1s |
| confbox | ts | 199e223 | 10/10 | | 0.1s |
| magic-regexp | ts | 3de9978 | 7/10 | q5, q6, q9 T7 | 0.3s |
| flask-wtf | py | a69cdab | 10/10 | | 0.1s |
| tablib | py | b5181e1 | 10/10 | | 0.2s |
| xshell | rust | 52f71ba | 9/10 | q8 R8 | 45s |

## New findings

None.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 7 times:
  - connect `proto.use` (index.js): `sources` of `handle` at :106 gives `var handle = fn` (:77) and misses :82, :90
    and :97; `sources` of `path` at :106 gives :78 and misses :83 and :102.
  - connect `call`: `sources` of `error` at :248 gives `var error = err` (:227) and misses `error = e` (:244) in the
    `catch`.
  - connect `proto.handle`: `sources` of `removed` at :173 (inside the nested `next` function) gives
    `var removed = ''` (:122) from the outer function and misses `removed = route` (:172) on the line before. The
    answer names a value that can't reach :173.
  - magic-regexp converter.ts: `sources` of `result` at :528 gives :517 and misses `result = chain(...)` (:525)
    in the loop; `result` at :404 gives :395 and misses :401 and :403; `current` at :236 gives :226 and misses
    `current = current.left` (:233) in the `while`.
- **R8** (Rust `sources` drops every reassignment): xshell `sources` of `sleep_ms` at exec.rs:62 gives
  `let mut sleep_ms = 1` (:50) and misses `sleep_ms = std::cmp::min(...)` (:63) at the end of the loop.

## Notes on judging

- P59 check: flask-wtf `sources` of `token` at csrf.py:63 finds both `token = s.dumps(...)` (:58, in `try`) and
  :61 (in `except`); that `try` sits inside `if field_name not in g:`. tablib `sources` of `fmt_title` at core.py:951
  finds :940 and :944; :944 is inside an `if` inside `try` inside `for`. flask-wtf `sources` of `token` at :116
  (top-level `try`, no earlier `token`) is right too. None of these is the P59 shape.
- tablib q2 (`callers` of `insert_col`) leaves out two test calls on `data`, a `global` set in `setUp` by
  `data = tablib.Dataset()`. That is P21 (`import pkg; x = pkg.Cls()` leaves `x` untyped) plus a global; not
  required. tablib q3 does find the 11 `tablib.detect_format(...)` test calls, which go through the module
  attribute but need no receiver type.
- flask-wtf q2 finds all 21 calls of `generate_csrf`, including `pytest.raises(RuntimeError, generate_csrf)` as an
  argument edge. The other grep hits are docstrings and `app.jinja_env.globals[...] = generate_csrf` (no call).
- confbox q10 (`def`) points at the right function with `kind=external`; cosmetic.
- connect q3 (`callers` of the inner `next`) lists `next()` (:186) in `proto.handle`, the two recursive calls and the
  `call(..., next)` argument edge.

## Cases that worked (no fixture)

- confbox q9: `confbox.parseJSON(...)` through `import * as confbox from "../src"` and an `export *` re-export,
  5 of 5.
- tablib q9: `callers` of `Row.insert` gives only the two `self.insert` calls in `Row`, not the four
  `self.insert` calls in `Dataset`, which has its own `insert`.
- xshell q1: `callers` of `Shell::path` gives all 13 `sh.path(...)` and `self.path(...)` calls, and none of the
  `entry.path()` (std) or `TempDir::path` calls.
- magic-regexp q1: all 17 calls of `chain`, across 7 functions.

# Fifty-fifth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w55/`. Specs in
`specs/{proxy-addr,ultrahtml,fontaine,webargs,path,pkg-config-rs}.json`.

**Result: 46 right of 60.** No new finding. All 14 misses are `sources` answers that leave out a reassignment:
T7 eight times (JS and TS), R8 three times (Rust), and P59, P30 and the P2 loop case once each (Python). Only 2 of
the 16 `sources` questions are right. The 44 `callers`, `callees` and `def` answers are all right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| proxy-addr (jshttp) | js (CJS) | a11ad82 | 7/10 | q5-q7 T7 | 0.1s |
| ultrahtml | ts | 815c67c | 8/10 | q6, q7 T7 | 0.1s |
| fontaine | ts | 6e55b24 | 7/10 | q6-q8 T7 | 0.2s |
| webargs | py | 0ed0843 | 9/10 | q5 P59 | 0.2s |
| path (jaraco) | py | 828c691 | 8/10 | q7 P30, q8 P2 loop | 0.2s |
| pkg-config-rs | rust | 259e020 | 7/10 | q6-q8 R8 | 10s |

## New findings

None.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 8 times:
  - proxy-addr `parseipNotation` (index.js): `sources` of `range` at :195 gives `var range = ...` (:177) and misses
    :182, :184, :186 and :188. The `if`/`else if`/`else` chain overwrites :177 on every path, so the answer is a
    value that never reaches :195. `sources` of `ip` at :195 gives :166 and misses `ip = ip.toIPv4Address()` (:170).
  - proxy-addr `alladdrs`: `sources` of `trust` at :69 gives the parameter (:55) and misses `trust = compile(trust)`
    (:65).
  - ultrahtml `splitAttrs` (src/index.ts): `sources` of `currentKey` at :193 gives `let currentKey: string |
    undefined` (:134), a declaration with no value, and misses :145, :156 and :191. `sources` of `closeIndex` at
    :177 gives :169 and misses `closeIndex = str.indexOf(...)` (:175) in the `while`.
  - fontaine `parseCssValue` (css.ts): `sources` of `raw` at :152 gives `let raw: string` (:140), again a
    declaration with no value, and misses `raw = value` (:143) and `raw = value.value` (:148).
  - fontaine transform.ts: `sources` of `prelude` at :195 gives :179 and misses `prelude = parsed` (:188, in a
    `try` inside an `if`).
  - fontaine `readVariationWidths` (metrics.ts): `sources` of `widths` at :298 gives :286 and misses
    `widths = buffer.then(...)` (:292).
- **R8** (Rust `sources` drops every reassignment), 3 times, all in pkg-config-rs src/lib.rs: `sources` of `word` at
  :1119 gives `let mut word = Vec::new()` (:1098) and misses `word = Vec::new()` (:1112); `escaped` at :1104 gives
  :1100 and misses :1105 and :1108; `pop` at :1039 gives :1036 and misses :1040 and :1045.
- **P59** (Python: assignment in a top-level `try` dropped when the variable had an earlier value): webargs
  `Parser.parse` (core.py): `sources` of `data` at :452 gives :430 (the tuple unpack from `_prepare_for_parse`) and
  misses `data = self._process_location_data(...)` (:437) in the `try`. The `except` branch always raises, so only
  :437 reaches :452. This is the case wave 53 predicted for webargs.
- **P30** (Python `+=`-style augmented assignment ignored): path masks.py `simple`: `sources` of `mask` at :141 gives
  :123 and misses `mask ^= 0o777` (:129, inside an `if`).
- **P2 loop case** (Python: assignment inside a top-level loop dropped): path `_parts_iter` (__init__.py):
  `sources` of `loc` at :477 gives `loc = self` (:470) and misses `loc, child = prev.splitpath()` (:473) in the
  `while`.

## Notes on judging

- When T7 drops every assignment and only a bare declaration is left (`let raw: string`, `let currentKey: string |
  undefined`), the answer is a line that gives the variable no value at all. Same cause as T7, so no new ID; worth
  knowing because the wrong answer looks plausible.
- webargs `sources` of `schema` at core.py:338 finds all four branch assignments (:327, :329, :332, :335), and
  `location_data` at :389 finds the parameter and :375. Both reassignments sit inside an `if`, so P59 does not apply.
- proxy-addr: the log has an extra "no node" row for every question. The probe matches files by suffix, so
  `benchmark/index.js` also matched `index.js`. The second row for each question is the real answer for the root
  `index.js`.
- pkg-config-rs q2 (`callers` of `is_static_available`) gives 948 and the two calls in the Linux test, not the four
  in `system_library_mac_test`, which is `#[cfg(target_os = "macos")]`. cfg variant; tolerated.
- pkg-config-rs q9 (`callees` of `Config::run`) finds `targeted_env_var`, `command` and `cmd.output()` as the local
  `WrappedCommand::output` (:223); the second `self.command(...)` call sits in the `or_else` closure and belongs to
  it.
- webargs q4 (`callers` of `parse_json`) gives all 5 parser calls through `core.parse_json` and 5 test calls.

## Cases that worked (no fixture)

- webargs q3: all 7 `core.is_json(...)` calls across 7 parser modules, through `from webargs import core`, plus 4
  test calls.
- fontaine q3: all 7 calls of `parseCssValue` across css.ts, postcss.ts and transform.ts, including the ones inside
  callbacks passed to `walk`.
- ultrahtml q5: `callers` of `renderSync` includes the two `(child) => renderSync(child)` arrows as their own
  callers, `transformSync` and the one test call.
- pkg-config-rs q4: all 7 `self.targeted_env_var(...)` calls across three methods.

# Fifty-sixth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w56/` (repos) and `logs-w56b/`
(one fixture). Specs in `specs/{vary,range-parser,rc9,python-multipart,cachecontrol,rust-termcolor}.json` and
`specs/fx-py-nested-while.json`.

**Result: 46 right of 60.** No new finding. All 14 misses are `sources` answers that leave out a reassignment:
T7 ten times (TS), P59 twice, P30 once and the P2 loop case once (Python). 5 of the 19 `sources` questions are
right. The 41 `callers`, `callees` and `def` answers are all right. vary and range-parser have moved from JS to
TypeScript upstream, so this wave has no plain JS repo.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| vary (jshttp) | ts | d31197c | 7/10 | q5-q7 T7 | 0.1s |
| range-parser (jshttp) | ts | a493aad | 6/10 | q5-q8 T7 | 0.1s |
| rc9 | ts | b95fe6a | 7/10 | q6-q8 T7 | 0.1s |
| python-multipart | py | 55054bf | 8/10 | q5 P59, q7 P2 loop | 0.2s |
| cachecontrol | py | f713a57 | 8/10 | q5 P59, q8 P30 | 0.2s |
| termcolor (BurntSushi) | rust | d672e7b | 10/10 | | 19s |

## New findings

None.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 10 times:
  - vary src/index.ts `append`: `sources` of `wildcard` at :41 gives :27 and misses `wildcard = true` (:34);
    `result` at :41 gives :28 and misses :37 (both in the loop).
  - vary `parse`: `sources` of `start` at :91 gives `let start = 0` (:73) and misses `start++` (:80) and
    `start = end + 1` (:92).
  - range-parser src/index.ts `parse`: `sources` of `start` at :150 gives `let start = NaN` (:114), which both
    branches overwrite, and misses :129 and :132; `hasRange` at :167 gives :73 and misses :101; `parsePos`:
    `value` at :183 gives :176 and misses :180; `combineRanges`: `j` at :215 gives :202 and misses `++j` (:208).
  - rc9 src/index.ts: `sources` of `options` at :102 gives the parameter and misses
    `options = withDefaults(options)` (:101); same at :205 (misses :203); `config` at :222 gives the parameter and
    misses `config = unflatten(...)` (:220).
- **P59** (Python: assignment in a top-level `try` dropped when the variable had an earlier value), twice:
  - python-multipart multipart.py `QuerystringParser.write`: `sources` of `l` at :870 gives `l = 0` (:864) and
    misses `l = self._internal_write(...)` (:866) in the `try`. With `try`/`finally`, :864 can't reach :870 (an
    exception propagates past it), so the answer is only the dead value.
  - cachecontrol controller.py `cached_request`: `sources` of `keep_response` at :211 gives `keep_response = False`
    (:200) and misses :204 in the `try`. Same `try`/`finally` shape.
- **P30** (Python augmented assignment ignored): cachecontrol `_is_fresh`: `sources` of `current_age` at :282 gives
  :233 and misses `current_age += min_fresh` (:278).
- **P2 loop case** (Python: assignment inside a loop dropped when the variable had an earlier value):
  python-multipart `_parseparam`: `sources` of `end` at :211 gives :202 and :210 and misses
  `end, ind = ind, s.find(...)` (:208) in the inner `while`. That loop sits inside another loop and the target is a
  tuple, so I checked with a fixture (`fixtures/py-nested-while`, 6 queries): the loop assignment is dropped in all
  six shapes (top-level or nested `while`, plain or tuple target, with or without `break`, and a `for` inside a
  `while`). Same cause as the P2 loop case.

## Notes on judging

- P59 contrast: cachecontrol `sources` of `date_tuple` at :214, assigned only inside the same `try` (no earlier
  value), is right (:203).
- python-multipart q3 and q4: the two `_internal_write` methods (`QuerystringParser` :872 and `MultipartParser`
  :1142) each get only their own `self._internal_write(...)` call (:866 and :1136).
- cachecontrol q3 (`callers` of `_cache_set`) leaves out a test call on `cc`, a pytest fixture parameter; untyped
  receiver, not required. q4 (`parse_uri`) gives :69; the other grep hit (:41) is in its docstring.
- termcolor q3 (`callers` of `Ansi::write_str`) lists the 8 direct calls, the test call, and the 16
  `write_intense!`/`write_normal!` macro invocations in `write_color` whose bodies call `self.write_str`. Listing the
  invocation sites is fine.
- termcolor q1 (`should_attempt_color`) includes both `cfg(windows)` and `cfg(not(windows))` versions of `create`;
  tolerated.
- vary q2-q4 also find the bench file's calls through local aliases (`const _parse = parse`, then `_parse(header)`).

## Cases that worked (no fixture)

- range-parser q10: all 69 calls of `parse` across the spec and bench files.
- python-multipart q2: all 26 calls of `parse_options_header`, including the fuzz harness and a call inside a
  nested callback in `FormParser.__init__` (:1858).
- cachecontrol q9: `self.cache.delete(...)` resolves to both `BaseCache.delete` and `DictCache.delete` through the
  typed attribute.
- termcolor q8: `set_color` callees are `self.reset()`, the five `write_str` calls and two `write_color` calls,
  all on `Ansi<W>` rather than the other `WriteColor` impls in the file.

# Fifty-seventh wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w57/` (repos) and `logs-w57b/`
(one fixture). Specs in `specs/{mri,dequal,fast-equals,funcy,python-json-pointer,itoa}.json` and
`specs/fx-py-killed-defs.json`.

**Result: 37 right of 60**, with no new finding (first reported here as a new P36; it is P36 from wave 16, seen again and wider): inside an `if` or `else` branch, a reassignment
does not replace the value the variable had before, so `sources` lists both, even for a read right after the
reassignment in the same branch. All 23 misses are `sources` answers: T7 fourteen times, R8 three times, the P2
loop case four times and P36 twice. 6 of the 29 `sources` questions are right. The 31 `callers`, `callees` and
`def` answers are all right.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| mri (lukeed) | js | 62b9ce4 | 5/10 | q5-q9 T7 | 0.1s |
| dequal (lukeed) | js | 37c21f6 | 5/10 | q5-q8, q10 T7 | 0.1s |
| fast-equals | ts | 85e3598 | 6/10 | q5-q8 T7 | 0.1s |
| funcy | py | 5c7f525 | 7/10 | q5, q7 P2 loop; q8 **P36** | 0.2s |
| python-json-pointer | py | 72e81d8 | 7/10 | q6, q7 P2 loop; q9 **P36** | 0.1s |
| itoa (dtolnay) | rust | 9339ca9 | 7/10 | q5-q7 R8 | 29s |

## New findings

None. Corrected in wave 59: the case below was first reported as a new finding P36, but it is P36
(wave 16, already wider in wave 17).

- **P36 again, wider. Python `sources`: a reassignment inside an `if`/`else` branch does not replace the earlier value.**
  funcy seqs.py `distinct`: the `else:` branch runs `key = make_func(key)` (:250) and then, in a loop,
  `k = key(item)` (:252). `sources` of `key` at :252 gives :250 and also the parameter (:240), which :250 has
  already replaced. python-json-pointer jsonpointer.py `set`: `sources` of `part` at :240 gives :236 and :238
  (right) and also :224 and :225 (the loop target and the loop body), which :236 always replaces after the loop.
  Fixture `fixtures/py-killed-defs` (spec `fx-py-killed-defs`, 9 queries):

  ```python
  def g(key, flag):
      if flag:
          key = str(key)
          print(key)        # sources: param (48) and 50; expected 50

  def k(parts, create):
      part = None           # line 66
      if create:
          part = "w"        # 68
          part = "x"        # 69
      else:
          part = "y"        # 71
      print(part)           # sources: 66, 68, 69, 71; expected 69 and 71
  ```

  Repro: `./run.sh fx-py-killed-defs fx/py-killed-defs` (q7 and q9 are the two cases above).

  The same happens in `else:` (q1, q2, q6), with or without an early `return` in the other branch. Straight-line
  code is right: `key = str(key)` then a loop over `print(key)` gives only the assignment (q5), and `x = 0`, a
  loop that sets `x`, then `x = 2` gives only `x = 2` (q4). So only assignments inside a branch fail to replace
  earlier ones. P32 (an `if/else` that overwrites on every path still lets the older value through) is probably
  the same cause seen from after the branch; this case is worse because the wrong value shows up inside the branch too,
  right after the reassignment.

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 14 times:
  - mri src/index.js: `sources` of `arr` at :93, `name` at :80 and `val` at :96 each give the bare `var`
    declaration (:19) and miss :91, :79 and :90. `args` at :65 and `opts` at :27 give the parameters and miss
    `args = args || []` (:16) and `opts = opts || {}` (:17).
  - dequal src/index.js: `tmp` at :34 and :49 give the `var` (:10) and miss :29/:31 and :44/:46; `len` at :21
    misses `(len=foo.length)` (:18) and `len--` (:19); `ctor` at :14 misses `(ctor=foo.constructor)` in the `if`
    condition (:13); `foo` at :66 gives the parameter and misses `foo = new Uint8Array(foo)` (:57).
  - fast-equals src/equals.ts: `end` at :690 misses `end = length` (:685); `hasMatch` at :303 misses :296;
    `aResult` at :289 gives the bare `let aResult` (:263) and misses the assignment in the `while` condition
    (:268); `index` at :293 misses `index++` (:307).
- **R8** (Rust `sources` drops reassignments), 3 times: itoa src/lib.rs `enc_16lsd`: `remain` at :421 and :437
  give `let mut remain = n` (:416) and miss `remain /= 1_00_00` (:422); `fmt`: `offset` at :408 gives :346 and
  misses `offset -= 4` (:366), `offset -= 2` (:386) and `offset -= 1` (:400).
- **P2 loop case** (Python: assignment inside a loop dropped when the variable had an earlier value), 4 times:
  funcy `_cut_iter`: `pool` at :370 gives :367 and misses `pool = pool[step:]` (:371); `_reductions`: `last` at
  :502 gives `last = acc` (:499), which :501 always replaces, and misses `last = f(last, x)` (:501).
  python-json-pointer `resolve`: `doc` at :204 gives only the parameter and misses `doc = self.walk(doc, part)`
  (:197, in a `try` in the loop); `to_last`: `doc` at :189 misses :187 the same way.

## Notes on judging

- fast-equals q4 (`callers` of `getStrictProperties`) also lists three calls of `getOwnKeys`, which is
  `Reflect.ownKeys || getStrictProperties` (utils.ts:186). Counted as alias calls; right.
- dequal q2 and q3 list `assert.type(dequal, 'function')` in the tests as a call site (an argument edge), and keep
  the two copies of `dequal` (index.js and lite.js) apart, each with its own test file.
- python-json-pointer q2 and q3 list the `@classmethod` / `@staticmethod` decorator line as an extra site;
  tolerated. q1 leaves out test calls on objects built in the tests; not required.
- funcy q10: the four `take` calls resolve to seqs.py:51 (not the .pyi), which is fine.
- itoa q1 lists the four direct `divmod100` calls; the macro bodies at :285 and :302 are not listed, which is fine.

## Cases that worked (no fixture)

- funcy q6: `sources` of `pool` at :384, after the loop, gives all four assignments (:367, :371, :376, :382).
- python-json-pointer q5: `set` callees are all seven method calls on `self`, including `to_last` in the `else:`.
- python-json-pointer q8: `parent` at :240 gives :223, :235 and :238, all three right.
- itoa q9: `fmt` callees are the two `div_rem_1e16`, the two turbofish `enc_16lsd::<{ ... }>` calls and the two
  `divmod100` calls.

# Fifty-eighth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w58/` (repos), `logs-w58b/` (python-ftfy
q3 asked again at a read, plus a fixture) and `logs-w58c/` (the fixture with one more case). Specs in
`specs/{klona,mime-types,cRonstrue,wcwidth,python-ftfy,rust-ini}.json` and `specs/fx-py-lambda-capture.json`.

**Result: 43 right of 60.** No new finding. All 17 misses are `sources` answers that leave out a reassignment:
T7 eleven times (JS/TS), R8 twice, P30 twice, P35 once and the P2 loop case once (Python). 13 of the 30 `sources`
questions are right. The 30 `callers`, `callees` and `def` answers are all right, including a call through
`module.exports = function mimeScore` and `require('./mimeScore')`.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| klona (lukeed) | js | e563341 | 4/10 | q4-q8, q10 T7 | 0.1s |
| mime-types (jshttp) | js | 3a1187e | 9/10 | q5 T7 | 0.1s |
| cRonstrue | ts | 09b351c | 6/10 | q4, q7-q9 T7 | 0.3s |
| wcwidth | py | e7bee81 | 7/10 | q3 P35; q5, q6 P30 | 0.7s |
| python-ftfy | py | 42add4d | 9/10 | q6 P2 loop | 0.1s |
| rust-ini | rust | a0aa25c | 8/10 | q5, q6 R8 | 19s |

## New findings

None. wcwidth q3 looked new, but a fixture shows it is P35 (below).

## Known findings seen again

- **T7** (JS/TS `sources` drops a reassignment), 11 times:
  - klona src/full.js `klona`: `sources` of `tmp` at :41 gives only the bare `var` (:11) and misses the nine branch
    assignments (:14-:38); `k` at :48 misses `k=list[i]` inside the `if` condition (:47); `list` at :47 misses the
    `for` header assignment (:46). src/index.js: `tmp` at :29 misses :8 and :15, `tmp` at :63 misses :61, `k` at
    :35 misses `k = x.length` (:33) and `k--` (:34). All give the `var` at :4 or :11.
  - mime-types index.js `contentType`: `sources` of `mime` at :97 gives :85 and misses `mime += '; charset=' ...`
    (:94).
  - cRonstrue src/cronParser.ts `parse`: `parsed` at :58 gives the bare `let parsed` (:43) and misses :53 and :55.
    src/expressionDescriptor.ts `formatTime`: `hour` at :744 misses `hour -= 12` (:732) and `hour = 12` (:735);
    `period` at :750 misses :730. `transformVerbosity`: `description` at :768 gives the parameter and misses the
    five `description = description.replace(...)` lines (:757-:760, :764).
- **R8** (Rust `sources` drops reassignments), twice: rust-ini src/lib.rs `Parser::parse`: `curkey` at :1439 gives
  `let mut curkey` (:1397) and misses :1447, :1512 and :1535; `cursec` at :1418 gives :1398 and misses
  `cursec = Some(sec)` (:1417), one line above the read.
- **P30** (Python augmented assignment ignored), twice: wcwidth wcwidth/_wcswidth.py `_scan_zwj_cluster_end`:
  `idx` at :58 gives `idx = start + 1` (:38) and misses the four `idx += 1` (:41, :46, :52, :55); `wcswidth`:
  `total_width` at :199 gives :105 and misses `total_width -= 1` (:152) and `total_width += ...` (:178, :198).
- **P35** (once a nested function captures a variable, its reassignments are dropped): wcwidth `wcswidth`:
  `ambiguous_width = _clamp_ambiguous_width(ambiguous_width)` (:100), then
  `_wcwidth = wcwidth if ambiguous_width == 1 else lambda c: wcwidth(c, 'auto', ambiguous_width)` (:102).
  `sources` of `ambiguous_width` at :102 gives only the parameter. Fixture `fixtures/py-lambda-capture` (spec
  `fx-py-lambda-capture`, 7 queries): a `lambda` or a nested `def` that captures the variable makes `sources`
  give only its first value (the parameter, or the first `v = 1`) at every read, in the outer function and inside
  the lambda (q1, q3, q4, q6, q7). Without the capture (q2), or with a single assignment (q5), it is right. So P35
  also covers `lambda`, and a parameter counts as the first value. Repro:
  `./run.sh fx-py-lambda-capture fx/py-lambda-capture`.
- **P2 loop case**: python-ftfy ftfy/__init__.py `fix_text`: `pos` at :349 gives `pos = 0` (:347) and misses
  `pos = textbreak` (:360) at the end of the `while`.

## Notes on judging

- python-ftfy q3 first asked at :342, `config = _config_from_kwargs(config, kwargs)`. The probe takes the first
  `config` on the line, which is the assignment target, and the answer (the call) is right for that. I asked again
  at the read on :383: it gives :378 and :381 (the `if` branch), which is right.
- rust-ini q3 (`callers` of `parse_str_until`) gives 5 of the 7 grep hits. The other two (:1661, :1679) are in
  `parse_section`, inside a `cfg_if! { ... }` block; macro bodies are not required.
- klona q2 and q3 list the `x.forEach(function ...)` and `suites.X(klona)` test sites as callback edges; fine.
- cRonstrue q3 (`parse` callees) also lists the two `hasWildcardItem(...)` calls through a local arrow const; fine.

## Cases that worked (no fixture)

- mime-types q3 and q4: `callers` and `callees` cross the CommonJS boundary from `index.js` to
  `module.exports = function mimeScore` in mimeScore.js.
- mime-types q1 and q2: calls inside the `forEachMimeType` callback are credited to that inner function.
- cRonstrue q10: `RangeValidator.stepRange(part)` (a static call on an imported default-export class, inside an
  arrow callback) is found from rangeValidator.ts.
- python-ftfy q4: `config` at :358 gives :342 and :357. Here the loop assignment sits in an `if` inside the loop,
  and it is kept, unlike the P2 loop case.
- wcwidth q9: all five `_clamp_ambiguous_width` calls across four modules.

# Fifty-ninth wave: 6 more repos on 06c07e503

Binary: **06c07e503** (`dev/2.2.2-integration`, still the tip). Logs in `logs-w59/` (all six repos) and
`logs-w59b/` (validators and tomli-w asked again with the right file paths, htmlparser2 with q1 and q8 asked as
`refs`). Specs in `specs/{validators,num-integer,htmlparser2,tomli-w,python-statemachine,avvio}.json`. This is the
last wave: the dogfood stops here.

**Result: 44 right of 60.** No new finding. Per the new plan, only 2 questions per repo ask `sources`; the rest
ask `callers`, `callees`, `def` and `refs` on new shapes: decorators, metaclass `cls.` calls, CommonJS prototype
methods, a TypeScript class reached through an interface-typed constructor field, and Rust trait default methods.
The misses are T32 five times, T33 four times, T7 twice, T31 once, R23 once, R8 once and the P2 loop case twice.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| validators | py | 22786cc | 10/10 | none | 0.2s |
| num-integer | rust | 765fd9b | 8/10 | q3 R23; q10 R8 | 3.9s |
| htmlparser2 | ts | 133f4c6 | 6/10 | q1, q2, q6, q8 T33 | 0.1s |
| tomli-w | py | 1210bb6 | 9/10 | q10 P2 loop | 0.1s |
| python-statemachine | py | ec5d817 | 9/10 | q9 P2 loop | 0.5s |
| avvio | js | 974de71 | 2/10 | q1-q4, q6 T32; q7 T31; q9, q10 T7 | 0.1s |

## New findings

None.

## Known findings seen again

- **T32** (JavaScript `X.prototype.m = function` methods have no call edges through `this`), 5 times, in avvio
  index.js: `callers` of `Boot.prototype._addPlugin` (:177), `_loadPlugin` (:411) and `_trackPluginLoading` (:382)
  are all 0 (expected `this._addPlugin(...)` at :154 and :294, `this._loadPlugin(...)` at :100 and :419,
  `this._trackPluginLoading(...)` at :98 and :201). `callers` of `TimeTree.prototype.start` finds the 49 test calls
  on `tree = new TimeTree()` but misses the one real call, `this.pluginTree.start(...)` (index.js:385). `callees`
  of `_addPlugin` finds `validatePlugin`, `isBundledOrTypescriptPlugin`, `new Plugin(...)` and `enqueue`, and misses
  `this._trackPluginLoading(plugin)` (:201).
- **T33** (a TypeScript constructor parameter property's type is not used for calls through it), 4 times, in
  htmlparser2: `Tokenizer` takes `private readonly cbs: Callbacks` (src/Tokenizer.ts:227) and calls
  `this.cbs.ontext(...)`; `Parser implements Callbacks`. `callers` of `Parser.ontext` (src/Parser.ts:536) is 0,
  `def` of `this.cbs.ontext` at Tokenizer.ts:244 is empty, and `refs` of the interface members `ontext` (:129) and
  `onopentagname` (:126) are empty (not even the declaration). Calls between `Parser` methods through `this` are
  all right (q3-q5, 17 sites).
- **T7** (JS/TS `sources` drops a reassignment), twice, in avvio `_addPlugin`: `pluginFn` at :181 gives the
  parameter and misses `pluginFn = pluginFn.default` (:179); `timeout` at :200 gives :191 and misses :197.
- **T31** (JavaScript `def` stops at a CommonJS `require`): avvio `def` of `validatePlugin` at index.js:181 answers
  the destructured `const { validatePlugin } = require('./lib/validate-plugin')` (:21), not lib/validate-plugin.js:11.
- **R23** (Rust `callees` through a generic bound skips the trait method): num-integer `callees` of the `Integer`
  trait's default method `gcd_lcm` (src/lib.rs:140), whose body is `(self.gcd(other), self.lcm(other))`, is empty.
  The other direction works: `callers` of `lcm` lists the call at :141 inside `gcd_lcm`.
- **R8** (Rust `sources` drops reassignments): num-integer src/roots.rs `sources` of `xn` at :181 gives :176 and
  misses `xn = f(x)` in both loops (:179 and :183).
- **P2 loop case**, twice: tomli-w `gen_table_chunks`: `yielded` at :91 gives :70, :82 and :86 and misses
  `yielded = True` (:94) from an earlier pass of the same loop. python-statemachine factory.py: `owners` at :192
  gives the `for` target (:184) and misses `owners = [...]` (:186), which always replaces it before the read.

## Notes on judging

- validators and tomli-w first gave no answers at all: their code is under `src/`, and my spec gave the file as
  `validators/card.py`. With `src/validators/card.py` (logs-w59b) every question answers. That was my mistake, not
  the tool's.
- htmlparser2 q1 and q8 were first asked as `callers` of an interface method signature; the probe can't pick a
  signature as a function, so I asked `refs` instead.
- num-integer `callers` of `lcm` also lists 9 calls in a test helper; they are real calls, so the answer counts as
  right.

## Cases that worked

- Python decorators: `callers` of `validator` lists all 54 `@validator` sites across the package, and `callers`
  of `card_number` includes the decorator site and the 8 card-type wrappers.
- Python metaclass methods: every `cls.add_state(...)`, `cls.add_event(...)` and `cls._check_*()` call inside
  `StateMachineMetaclass` is found (q1-q6, q10), and `refs` of the metaclass finds all 7 uses across 4 files.
- Rust traits: `def` through a trait method call and `refs` of the `Average` trait across two files are right.
- tomli-w: every `callers`, `callees` and `def` answer is right, including 30 `tomli_w.dumps(...)` calls through
  the package import.
