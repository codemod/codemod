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
