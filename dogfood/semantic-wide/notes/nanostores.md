# nanostores (7b86b32) on 24b7326: 9/10
JS implementation (`index.js`) with hand-written `index.d.ts` beside it; TS tests import `../index.js`. Calls typed through the .d.ts are tied back to the JS functions.
q1 callers atom ✓ 142 (rg extra: .d.ts JSDoc examples). q2 callers drainQueue ✓ 2. q3 def `atom` in atom/index.test.ts ✓ atom/index.js:60 (the JS, not the .d.ts). q4 callers computedStore ✓ 2. q5 callees onMount ✓ on + its 2 closure args. q6 callers on ✓ 5. q8 callers listenKeys ✓ 25. q9 callers onMount ✓ 43. q10 def onMount from computed/index.js ✓ lifecycle/index.js:119.
q7 sources `stores` at computed/index.js:14 ✗ T7: only the parameter (:6), misses `if (!Array.isArray(stores)) stores = [stores]` (:7).
ENTRY 26 exports ✓.
