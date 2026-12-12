# Seventeenth wave: 6 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w17/` (Rust with an empty CARGO_HOME in `logs-w17/offline/`, every repo on 171cd09 in
`logs-w17/r171cd09/`), fixture logs in `logs-w17/fx/`. Per-repo notes in `notes/`.

**Result: 51 right of 60.** One new TS finding (T29), and P36 turns out to be wider than wave 16 said. The other
misses are known: P30, T7, T21, R8 and R22 (wave 16's feature-gated module bug, seen again in slab). Both Rust repos
give the same answers offline, and 171cd09 gives the same answers as 24b7326 on all 6 repos.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| sortedcontainers | Python | 3ac3586 | 10 | | 0.3s |
| glom | Python | fd70d30 | 8 | q6 P30, q8 **P36** | 0.2s |
| node-lru-cache | TS | d8a9a5b | 8 | q7 T7, q10 **T29** | 0.2s |
| p-queue | TS | 7f272ab | 7 | q6 T7; q9, q10 T21 | 0.1s |
| humantime | Rust | 997ff56 | 9 | q6 R8 | 19s |
| slab | Rust | 0b67407 | 9 | q10 R22 | 14s |

## New findings in wave 17

- **T29 medium. `callers` of a class field that holds an arrow function is empty.** node-lru-cache keeps
  `#updateItemAge: (index: Index) => void = () => {}` and swaps it at runtime; `callers` of the field gives 0 instead
  of its 3 calls. Fixture `ts-field-arrow-callers` (same on both binaries):

  ```ts
  export class C {
    #pf: (n: number) => number = n => n   // callers: 0   expected run()
    pub: (n: number) => number = n => n   // callers: 0   expected run(), outside()
    arrow = (n: number) => n + 1          // callers: 0   expected run(), outside()
    #pm(n: number) { return n }           // callers: run()  right
    run() { this.#pf(1); this.pub(2); this.arrow(3); this.#pm(4) }
  }
  export function outside(c: C) { c.pub(5); c.arrow(6) }
  ```

  `def` of `this.#pf` and `c.pub` finds the field, and `callees` of `run` lists all four calls. Public and private
  fields fail the same way.

- **P36 is wider: inside an `if` body nothing is overwritten.** glom `sources` of `op` at core.py:1657 lists 1569
  from the loop above, though `op, arg = t_path[-2:]` at 1654 always runs first in the same `if root is A:` body.
  Fixture `py-sources-if-read` (same on both binaries):

  ```python
  def p(t):
      op = 0          # line 6
      if t:
          op = 2      # line 8
          use(op)     # sources: 6, 8   expected 8
      return op       # sources: 6, 8   right
  ```

  Tuple assignment (`op, arg = 1, 2`) and a nested `if` before the assignment give the same wrong answer.

## Known findings seen again

- **T21.** p-queue `export default class PQueue` merges with `export default interface PQueue` (for typed event
  listeners), so `callers` of `onIdle` is 0 (about 100 test calls) and `def` of `queue.add` is empty. The wave 12
  fixture `ts-class-interface-merge` still fails on 24b7326.
- **R22.** slab loads `serde.rs` behind the optional `serde` feature; `def` of `builder.build()` there is empty,
  while `callers` of `Builder::pair` finds the call in the same file.
- **T7.** lru-cache misses `noUpdateTTL = false`; p-queue misses `isStarted = this.#startNextTask()` in a `do` body.
- **P30.** glom misses `fetch_till -= 2`. **R8.** humantime misses `nsec %= 1_000_000_000`.

## What worked well

- sortedcontainers keeps `SortedList._expand` and `SortedKeyList._expand` apart, follows `_pos, _delete =
  self._pos, self._delete` aliases, and finds a benchmark subclass's `super()._expand(pos)`.
- glom `callers` of `arg_val` and `_assign_op` include calls inside lambdas; `sources` of `pae` finds all 4
  assignments in `except` blocks.
- lru-cache and p-queue resolve every `#private` method, including `c.#moveToTail(...)` on a parameter and calls
  inside nested arrows.
- humantime's own `OverflowOp` trait on `u64` is kept apart from `std::ops`: `callers` of `div` finds all 9
  `n.mul(x)?.div(d)?` chains.
