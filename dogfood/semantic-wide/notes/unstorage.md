# unstorage (TS) @ 5781aae: 7/10, same on 171cd09

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | getMount closure storage.ts:152 | 9 (249 ... 574) | right (method getMount at 572 correctly not counted) |
| q2 | callers | normalizeKey utils.ts:106 | 10 | right; drivers' own normalizeKey not mixed in; tracing.ts:133 is the fn-ref convention |
| q3 | def | getTypedItem at 271 | 93 | right |
| q4 | callees | getTypedItem | 9 | right |
| q5 | sources | value at storage.ts:85 | 71 (param) only | WRONG, T7: misses `value = new TextDecoder()...` at 81 |
| q6 | callers | stringify _utils.ts:38 | 8 | right (incl. recursion at 48) |
| q7 | sources | batch at storage.ts:240 | 231 only | WRONG, T7: misses `batch = {...}` at 233 |
| q8 | def | storage.removeItem at 357 | empty | WRONG, T20 (Typed case): `const storage: Storage = { async removeItem(){} }`; callers of 414 are right (357, 399, 593, 594, tests) |
| q9 | callers | asyncCall _utils.ts:11 | 19 | right (rg 19) |
| q10 | refs | context storage.ts:126 | 38 | right (rg 39 incl. decl) |

Repros:
- q5: `CODEMOD_BIN=... ./run.sh unstorage` q5; or fixture ts-union-method-def b.ts, spec fx-ts-sources-branch (T7).
- q8: fixture ts-object-factory `Typed.create(1)` (T20).
Wall 0.1s.
