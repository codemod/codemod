# ohash (TS) @ 764b0a3: 7/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | hash hash.ts:12 | test/hash.test.ts:7 | right (bundle.test.ts calls are inside template strings) |
| q2 | callers | Serializer.serialize 109 (class returned by an IIFE) | 8 | right (rg 8) |
| q3 | callers | compareStrings 60 | 99, 106, 164 (sort callback) | right |
| q4 | sources | content at 212 | 204 | WRONG, T7: misses 208 inside `if` |
| q5 | callers | $object 203 | 122, 159 | right |
| q6 | callees | serializeObjectEntries 188 | sort arrow callback, serialize x2 | right |
| q7 | sources | tieBreaker at 87 | 65 | WRONG, T7: misses 81 (inside loop and if) |
| q8 | def | digest in hash.ts:13 (`from "ohash/crypto"`) | the import binding hash.ts:2 | WRONG, T9: self-import whose export points at dist (conditions node/default) |
| q9 | callers | isEqual is-equal.ts:8 | utils.test.ts:17 | right |
| q10 | callers | serializeBuiltInType 176 | 136, 152 | right |

Entry points 6 (both crypto digests under ohash/crypto, hash, serialize, diff, isEqual). Right.
