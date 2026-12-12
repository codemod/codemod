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
