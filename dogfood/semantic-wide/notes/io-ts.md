# io-ts 864a3a2 (TS, no node_modules, fp-ts unresolved) on 24b7326 — 8/10

| q | api | at | answer | verdict |
|---|---|---|---|---|
| q1 | callers | Type.decode | 198; 195 of the 196 real calls in files that use `src/index` (`T.decode`, `t.string.decode`, `clone(T).decode`) | right; misses `codec.decode` with `codec: t.Any` (interface extending the class) |
| q2 | callers | Type.pipe | 6 of 6 | right |
| q3 | callers | `literal` | 86 of 86 `t.literal` (other modules' `literal` kept apart) | right |
| q4 | def | `t.string.decode(NaN)` (`string: StringC`, `interface StringC extends StringType`) | index.ts:209 | right |
| q5 | callers | getFunctionName | 2 of 2 | right |
| q6 | callees | Type.pipe | `new Type(...)`; the rest are calls to function-typed fields and fp-ts | right |
| q7 | sources | `changed` at the return | 402 only; misses `changed = true` (if), `changed = changed \|\| ...` (else, nested else) | wrong, T7 |
| q8 | uses | `let k` | all reads, also after `k = vk` | right |
| q9 | callers | Decoder `struct` | every `_.struct`/`D.struct` of Decoder; Codec/TaskDecoder/Schema `struct` kept apart | right |
| q10 | def | `PathReporter.report(...)` with `PathReporter: Reporter<...> = { report: fold(...) }` | empty | wrong, **T23** |

- T23: def of a property through a const annotated with an interface is empty: neither the interface member nor the
  object literal. Without the annotation it goes to the literal. Fixture ts-object-prop-def q1 (q2-q4 controls). Same on 5023488.
