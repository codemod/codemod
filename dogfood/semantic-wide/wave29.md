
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
