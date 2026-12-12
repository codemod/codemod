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
