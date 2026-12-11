# TanStack query (fa0f5a9) — 9/10

pnpm monorepo, 28 packages, 2,107 .ts/.tsx files, no node_modules. WALL 2.2 s (queries 1.7 s, entry 0.5 s).

| q | api | target | result | verdict |
|---|---|---|---|---|
| q1 | callers | query-core utils.ts:323 hashKey | 34 across query-core, persist-client-core, react/preact tests; matches every rg call site (rest are comments/imports) | ✓ |
| q2 | callers | query.ts:961 #dispatch (private method) | 8, incl. 3 inside retryer callbacks | ✓ |
| q3 | callers | queryClient.ts:655 fetchQuery | 58: core, cross-package tests, v5 codemod fixtures, vue `super.fetchQuery`; excludes vue override callers, v4 fixtures (old `react-query`), eslint test strings | ✓ |
| q4 | def | react-query useQuery.ts:296 useBaseQuery | useBaseQuery.ts:38 | ✓ |
| q5 | callees | useQuery impl :295 | useBaseQuery | ✓ |
| q6 | refs | utils.ts:392 replaceEqualDeep (overload signature) | 68; only misses are comments/strings | ✓ |
| q7 | entry | hashKey | `@tanstack/query-core#hashKey` | ✓ |
| q8 | entry | react-query useQuery.ts:295 | null | ✗ T6 |
| q9 | uses | queryClient.ts:670 defaultedOptions | 673, 674, 677, 680, 682 | ✓ |
| q10 | sources | query@682 | 677 build(...) | ✓ |

T6 reconfirmed, bigger than immer: every overloaded export is dropped from entryPoints. In @tanstack/react-query 6 of 15 exported functions are missing
(useQuery, useInfiniteQuery, useSuspenseQueries, queryOptions, infiniteQueryOptions, mutationOptions), all overloaded; the 9 single-signature ones are listed.
Same pattern in preact/solid/vue packages.

Perf note: 2.1k files answered in 1.7 s here vs nest's 2.3k files at 30 s, so PF3 is something nest-specific (decorators / class hierarchy), not file count.
