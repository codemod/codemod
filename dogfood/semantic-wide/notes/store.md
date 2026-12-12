# TanStack/store 154dd7d (ts) — 9/10 on 24b7326; 171cd09 same

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | atom.ts `flush` | 76, 126, 138, 297 | right (signal.ts `flush` kept apart) |
| q2 | callers | signal.ts `flush` | 103, 221, 322 | right |
| q3 | callers | compare.ts `getOwnKeys` | 122, 123 | right |
| q4 | callers | `shallow` | 33 (17 preact + 16 vue, through `export *` in each framework index) | right |
| q5 | callers | `purgeDeps` | 60, 259, 324, 355 | right |
| q6 | def | `propagate` at 124 | atom.ts:46 destructure | right |
| q7 | callees | `batch` | atom's `flush` | right |
| q8 | callers | `toObserver` | atom.ts 188, store.ts 56, 84 | right |
| q9 | sources | `currentInvocation` at atom.ts:119 | 113 (`let currentInvocation: symbol`) | **wrong, T7**: misses `currentInvocation = invocation` at 116 |
| q10 | def | `createAtom` from vue-store test:18 | atom.ts:151 | right |

ENTRY: 48 exports.

Fixture ts-sources-closure-let (both binaries same): `let v: number; if (flag) v = 1 else v = 2; return v`
gives only the `let` line, so q9 is T7 (TS drops reassignments), not a new closure bug.
