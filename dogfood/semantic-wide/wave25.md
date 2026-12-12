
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
