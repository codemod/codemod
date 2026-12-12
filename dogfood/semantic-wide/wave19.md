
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
