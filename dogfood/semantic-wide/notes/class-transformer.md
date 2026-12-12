# class-transformer a2734a5 (TS, decorators, no node_modules) on 24b7326 — 9/10

| q | api | at | answer | verdict |
|---|---|---|---|---|
| q1 | callers | TransformOperationExecutor.transform | 10 of 10 (`executor = new ...` x6, `this.transform` x4) | right |
| q2 | callers | isCircular | 2 of 2 (one inside a forEach arrow) | right |
| q3 | callers | `plainToInstance` (overloaded export) | 93, all real calls incl. `plainToInstance<User, ...>(...)` | right |
| q4 | def | `classTransformer.plainToInstance` (module const `new ClassTransformer()`) | ClassTransformer.ts:58 (first overload) | right |
| q5 | callers | decorator factory `Expose` | 88, every `@Expose()` in code; the rest are in `it('...')` strings and README | right |
| q6 | callees | `plainToInstance` | ClassTransformer.plainToInstance | right |
| q7 | sources | `finalValue` at 344 | 311 (`let finalValue;`) only; misses 7 assignments in if/else branches | wrong, T7 |
| q8 | uses | keys | 167 | right |
| q9 | callers | checkVersion | 2 of 2, both inside arrow callbacks | right |
| q10 | def | `this.getKeys` (private) | :429 | right |
