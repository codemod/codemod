# pathe (TS) @ bc7477a: 6/10 on 666ca9d44

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | cwd _path.ts:90 | resolve 109 | right |
| q2 | callers | normalizeString 148 | 41, 125, test callback at index.spec.ts:56 | right |
| q3 | def | normalizeWindowsPath at 34 | _internal.ts:2 | right |
| q4 | sources | resolvedPath at 138 | 101 | WRONG, T7: only 125 (`resolvedPath = normalizeString(...)`) reaches 138 |
| q5 | sources | resolvedAbsolute at 134 | 102 | WRONG, T7: misses 117 in the loop |
| q6 | sources | path at 63 | param 28 | WRONG, T7: misses 41, 50, 53 |
| q7 | callees | join 66 | normalize 87 | right |
| q8 | def | matchGlob at 313 | _glob.ts:479 | right |
| q9 | sources | resolvedUNC at 130 | 106 | WRONG, T7: misses 118 in the loop |
| q10 | def | posix in index.ts:27 (`return posix` in a Proxy handler, before the declaration) | index.ts:34 | right (needs `nth: 1`; the first `posix` on the line is the string `"posix"`, a probe issue) |

Entry points 17 exported functions. Right.
