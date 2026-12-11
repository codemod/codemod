# elysia @e212071 (TypeScript, no install) on fixes-3 — 7/10. WALL 2.7s, ENTRY 119 (137 export labels)
q1 callers mergeDeep ✓ 24 (all rg hits)
q2 callers Elysia.decorate ✗ 68 found, 4 missed. All 4 are `app.decorate(...)` on an untyped callback param: test/path/group.test.ts:26/230 (`.group('/v1', (app) => ...)`), test/path/guard.test.ts:47/191 (`.guard({}, (app) => ...)`). T11, fixture ts-callback-param. (test/types/async-modules.ts and test/types/index.ts hits are in `.use(async (app) =>` and commented code: async-modules 50/132/214 are the same T11.) Chains are compared by the line of the `.decorate` token (sitechain.py)
q3 entry status ✓ elysia#status, elysia/error#status
q4 callees mergeHook ✓ 15: mergeResponse, mergeDeep, mergeObjectArray ×10, fnToContainer ×2, the find callback
q5 def status in test/core/handle-error.test.ts:146 ✓ the destructured `({ status })` param on line 145, not the import
q6 refs NotFoundError ✓ 19 (rg's other hits are strings and generated code)
q7 callers checksum ✓ 7 (misses are commented-out code in manifest.ts)
q8 uses h@430 in checksum ✓ 432 and 434 (both reads; the loop can run zero times)
q9 callers Elysia.onError ✗ 66 found. Missed: handle-error.test.ts:110/131 (`group` callback param, T11) and example/http.ts:112, the 26th link of one `new Elysia()...` chain (T12: links after the 9th resolve to nothing; def of `.post` at http.ts:41, the 10th link, is empty). Fixture ts-long-chain. src/utils.ts:838 is another class's onError, so leaving it out is right
q10 def Elysia in example/video.ts ✗ T9: answers the local import; example imports "elysia" (own name), "." import → ./dist/index.mjs
