# true-myth 653275d (TS, 8k lines) — 10/10 on 24b7326

Tests import `true-myth/maybe`, which tsconfig `paths` maps to `./src/*.ts`; every query through it resolves.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | free function `or` (maybe.ts:870) | 6 `maybe.or(...)` in test/maybe.test.ts 244-249 | ✓ (not `.or` methods, not Task's `or`) |
| q2 | callers | method `MaybeImpl.or` (228) | maybe.ts:874 `m.or(...)` on `m: Maybe<T>`, test 1000, 1001, 1267 | ✓ (Result/Task `.or` left out) |
| q3 | callers | isJust (461) | test 790, 800 | ✓ (the `isJust` getter is separate) |
| q4 | callers | fromJSON (1078) | 4 test calls | ✓ |
| q5 | callees | map impl (600) | curry1, plus the `op` arrow as a callback | ✓ |
| q6 | def | `maybe.just` (test:14) | maybe.ts:452 `export const just = MaybeImpl.just` | ✓ |
| q7 | def | default import `Maybe` (test:15) | maybe.ts:1871 the value `Maybe` (not the type alias of the same name) | ✓ |
| q8 | callers | unwrapOr impl (934, after 2 overloads) | 4 test calls | ✓ |
| q9 | sources | justAnswer (test:246) | 240 | ✓ |
| q10 | uses | op (604) | 605 | ✓ |

ENTRY: 109 exports. ✓
