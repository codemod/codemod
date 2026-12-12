# node-lru-cache d8a9a5b (TS, one 3.4k-line class) — 8/10 on 24b7326; 171cd09 same

`LRUCache` uses `#private` methods, and swaps some behavior by assigning arrow functions to `#private` fields
(`#updateItemAge: (index: Index) => void = () => {}`, reassigned in `#initializeTTLTracking`).

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `#evict` (2459) | 1840 (closure in `#initializeSizeTracking`), 2334, 2439 | right |
| q2 | callers | `#moveToTail` (3292) | 1413 `c.#moveToTail(...)` on a parameter, 2352, 3059, 3280 | right |
| q3 | callers | `#delete` (3325) | all 8, including 3 inside closures in `#backgroundFetch` | right |
| q4 | callers | `#connect` (3287) | 3306, 3311 | right |
| q5 | def | `this.#updateItemAge(index)` at 2546 | field 1780 | right |
| q6 | callers | `#isValidIndex` (1954) | 1891, 1922 | right |
| q7 | sources | `noUpdateTTL` at 2416 | 2306 (destructured `let`) | **wrong (T7)**: misses `noUpdateTTL = false` at 2345 |
| q8 | sources | `index` at 2352 (else branch) | 2328 | right (the `if` branch's assignment doesn't reach) |
| q9 | def | `#peek` at 2577 | 2583 | right |
| q10 | callers | field `#updateItemAge` (1780) | empty | **wrong (T29)**: expected 2546, 3061, 3282 |

## T29: `callers` of a class field that holds an arrow function is empty

Fixture `ts-field-arrow-callers` (same on both binaries):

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

`def` of `this.#pf` and `c.pub` finds the field, and `callees` of `run` lists all four calls. Only `callers` from the
field misses them, public or private.
