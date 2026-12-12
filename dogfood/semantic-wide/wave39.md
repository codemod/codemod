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
