# p-queue 7f272ab (TS, 1.3k-line class + tests) — 7/10 on 24b7326; 171cd09 same

`PQueue` is `export default class PQueue ... extends EventTarget`, merged with `export default interface PQueue`
(index.ts:1299) that only types its event listeners. Every internal method is `#private`.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `#next` (393) | 730 (inside a `queueMicrotask` arrow) | right |
| q2 | callers | `#emit` (227) | all 12 | right |
| q3 | callers | `#tryToStartAnother` (500) | 603, 765 | right |
| q4 | callers | `#processQueue` (601) | 400, 594, 609, 754, 763 | right |
| q5 | def | getter `this.#isRateLimitedNow` at 1194 | 253 | right |
| q6 | sources | `isStarted` at 507 | 502 `let isStarted: boolean \| undefined;` | **wrong (T7)**: misses `isStarted = this.#startNextTask()` at 504 in the `do` body |
| q7 | callees | `#startNextTask` | 8 private calls + `this.#queue.dequeue()` → `PriorityQueue.dequeue` (the type parameter's default) | right |
| q8 | callers | `PriorityQueue.enqueue` (58) | 56: index.ts 736, priority-queue.ts 104, bench, every test site | right |
| q9 | callers | `PQueue.onIdle` (1018) | 0 | **wrong (T21)**: about 100 test sites like `const queue = new PQueue(); await queue.onIdle()` |
| q10 | def | `queue.add` in test/basic.ts:17 | empty | **wrong (T21)**: expected 863 |

q9 and q10 match T21 (a class merged with an interface of the same name loses its methods). The wave 12 fixture
`ts-class-interface-merge` still fails the same way on 24b7326.
