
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
