# zod 9758cb6 (17.6s; nearly all in 2 callers queries)
q1 refs core._safeParse ✓ 4 | q3 callers classic string ✓ 2759 (spot-checked bench/tests/treeshake importing zod, zod/v4; no mini sites) | q4 callees ✓ | q7 sources ✓ | q8 callers core._string ✓ classic+mini | q10 uses ✓
q2 def `core._safeParse` at classic/parse.ts:27 (namespace-import member, `import * as core from "../core/index.js"`) -> []. WRONG: expected core/parse.ts:71. refs from the definition do find this site (asymmetric).
q9 def `z.string` at classic/tests/string.test.ts:6 (`import * as z from "zod/v4"`) -> []. WRONG: expected classic/schemas.ts:619. Same cause.
q5 entry classic string -> null, q6 core _string -> null. WRONG: package.json exports "." -> src/index.ts chain is all `export * from`; ENTRY found 1 export (toZod via `export { toZod } from`). `export *` re-exports not followed.
PERF: callers 17s for first query in a file, 3ms repeat same file, 17s again in another file -> caller index rebuilt per file callback (not workspace-cached).
DX: top-level call sites report the call itself as caller node (`method z.string() @compile-matrix.ts:21:28`), not the module.
