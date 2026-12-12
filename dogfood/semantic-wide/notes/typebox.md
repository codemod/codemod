# typebox 2446448 (TS, 708 src files / 1375 .ts files with tests, ~100k lines) — 9/10 on 24b7326; 171cd09 same

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | guard.ts `IsMultipleOf` (114) | engine/multipleOf.ts:46 (`G.IsMultipleOf` via `import { Guard as G }` of `export * as Guard`) + 15 test calls via `import Guard from 'typebox/guard'` | right (16) |
| q2 | callers | schema/types/multipleOf.ts `IsMultipleOf` (47) | schema.ts 169, 232, 297, 365 + 5 tests | right (kept apart from the guard one) |
| q3 | callers | `CheckMultipleOf` | multipleOf.ts:52, schema.ts:297 | right |
| q4 | def | `IsMultipleOf` in `G.IsMultipleOf` (multipleOf.ts:46) | empty | **wrong, T28**: expected guard.ts:114; `callers` (q1) finds this same call |
| q5 | def | `Schema.IsMultipleOf` at schema.ts:232 | types/multipleOf.ts:47 | right |
| q6 | callers | diff.ts `FromValue` (generator) | 80, 97, 118, 154 | right |
| q7 | callers | `CreateUpdate` | 60, 95, 121, 129 | right |
| q8 | callees | `FromValue` | FromTypedArray, FromArray, FromObject, FromUnknown, GlobalsGuard.IsTypeArray, Guard.IsArray, Guard.IsObject | right |
| q9 | uses | `predicate` (113) | 116 | right |
| q10 | sources | `leftKeys` at 85 | 63 | right |

ENTRY: 529 functions (802 export paths).

**Slow (PF5):** the 4 `callers` queries take 138 s on 24b7326 and 140 s on 171cd09 (wall 141 s); `def`, `uses`,
`sources` and `callees` answer in under 10 ms. TanStack query (2.1k files) answers callers in under 2 s, and fp-ts
(58k lines) in 0.5 s, so it is not file count alone. typebox is mostly heavy type-level code.

Fixture ts-export-star-as-def (same on both binaries): `index.ts: export * as G from './g.ts'`;
`import { G } from './index.ts'; G.f()` and `import { G as H } ...; H.f()` give empty `def` of `f`, while
`import * as N from './g.ts'; N.f()` gives g.ts:1. `callers` of `f` finds all three calls.
