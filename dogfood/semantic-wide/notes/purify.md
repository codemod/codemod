# purify-ts d440252 (TS, 2.8k lines + tests) — 6/10 on 24b7326; 171cd09 same

purify declares each type twice: `export interface Either<L, R>` and `export const Either: EitherTypeRef = { of, encase, ... }`
(same for `Codec`, `Maybe`, ...). The tool resolves the value name to the interface, so every `Either.encase(...)` /
`Codec.custom(...)` call is lost (new T27). Three of the four misses come from that.

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | def | `Left` at Codec.ts:125 | Either.ts:456 `const left` (exported as `Left`) | right (not the `class Left` at 303) |
| q2 | callers | `reportError` (37) | all 12 | right |
| q3 | sources | `receivedString` at 71 | 38 only | **wrong, T7**: misses the 6 `receivedString = ...` in the `switch` cases |
| q4 | callers | `optional` (252) | all 8 in Codec.test.ts | right |
| q5 | callers | `Either.encase` (Either.ts:126) | 0 | **wrong, T27**: misses Codec.ts:328, Either.test.ts 46, 50 |
| q6 | callers | `parseError` (705) | 25 | right |
| q7 | callees | `oneOf` (304) | 0 | **wrong, T27**: misses `Codec.custom(...)` |
| q8 | uses | `errors` (309) | 316, 321 | right |
| q9 | callers | `lazy` (461) | test 599, 768 | right |
| q10 | def | `Either` in `Either.encase` at Codec.ts:328 | Either.ts:7 `interface Either` | **wrong, T27**: expected the `const Either` at 100 |

ENTRY: 22 exported arrow functions (each under 3 export paths). Fine.

Fixture ts-const-interface-same-name (same on both binaries): `export interface Box`, `export const Box: BoxRef = { twice() }`.
`Box.twice(1)` has 0 callers and empty `def`; `def` of `Box` is the interface. Control `Plain = { twice() }` (no interface)
finds all 3 callers; `Typed: BoxRef = {...}` (annotated, no same-name interface) finds its caller but `def` is empty (T23).
