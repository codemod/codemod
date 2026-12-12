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
