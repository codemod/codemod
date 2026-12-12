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
