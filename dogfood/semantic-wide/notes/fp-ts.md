# fp-ts c0a6472 (TypeScript, 123 src files) — 10/10 on 24b7326 (same on 171cd09)

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | Option.isNone (Option.ts:803) | 29: 27 in-file calls + test/Option.ts:418,419 (`_` = Option) | ✓ (rg: same 29; internal.isNone calls correctly not mixed in) |
| q2 | callers | internal.isNone (internal.ts:15) | 21: `_.isNone` in Array, FromEither, Map×2, ReadonlyArray, ReadonlyMap×4, ReadonlyRecord, Record, TaskOption×2, These×7, internal:161 | ✓ (rg: same 21) |
| q3 | callers | Option.fromPredicate impl (170, 3 overloads above) | 6: dtslint/Option.ts 94,96,100; OptionT.ts:299; test/Option.ts 366,371 | ✓ (other `_.fromPredicate` are other modules) |
| q4 | callees | separate (586) | isNone, separated, getLeft, getRight | ✓ |
| q5 | callers | getLeft (187) | Compactable:184 (`_map(getLeft)` callback edge), Filterable:459, Option:587, test 465,466 | ✓ |
| q6 | def | `_.isNone` in These.ts:378 | internal.ts:15 | ✓ |
| q7 | def | `O.fromPredicate` in OptionT.ts:299 | Option.ts:167 (first overload) | ✓ |
| q8 | sources | inner `o` at 1306 | 1305 (shadowing const in loop, not outer 1299) | ✓ |
| q9 | uses | `out` (1303) | 1309 push, 1311 return | ✓ |
| q10 | callers | getRefinement (1386) | test/Option.ts 447, 453 | ✓ |

ENTRY: 0 (library, no bin/main) — fine.

Not counted: the run warns "4 files have syntax errors" for Option.ts, OptionT.ts, These.ts, internal.ts.
These files compile with tsc. The parser misreads newline-separated generic call signatures in an
object type (`{ <A>(a: A): X \n <A, B>(...): Y }`) as type arguments on the previous line. Answers
were unaffected here; T26 (low). Fixture: fx/ts-call-sig-newline (answers right, warning fires).
