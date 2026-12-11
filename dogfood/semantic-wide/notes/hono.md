# hono @292f746 (ts, no node_modules) WALL 1.9s queries 804 entry 603 (166 export entries)
q1 callers #handleError ✓ 3 (373, closure 382, IIFE 399)
q2 callees #dispatch ✓ 14 incl. both getPath/getPathNoStrict for `this.getPath`, notFoundHandler default, compose, Context ctor
q3 refs getPath ✓ 61; rg extras are option keys, abstract methods, strings. DX: TS refs omit the declaration itself (url.ts:109) while Python refs include it
q4 def getPath (hono-base.ts:181) ✓ utils/url.ts:109
q5 entry basicAuth ✓ export hono/basic-auth#basicAuth
q6 entry getPath: WRONG null. package.json exports `"./utils/*": {"default":"./dist/utils/*.js"}` → hono/utils/url#getPath; wildcard subpath export not expanded (no src/utils/* entries at all except via other named subpaths)
q7 reach requestUser ✓ 117 edges (verifyUser, onAuthSuccess, timingSafeEqual -> buffer.ts -> crypto.ts)
q8 sources path@354 ✓ 353
q9 callers basicAuth ✓ 26/26
q10 def auth ✓ utils/basic-auth.ts:9
join c.set($K) anchor function -> c.get($K) by text ✓ 132 edges (first try with `$C.set` joined Headers/Map .get across the repo: my spec, not codemod)
