# zustand, second query set (e76346b, fixes-4 tip 24b7326)

zustand was already in wave 1 (specs/zustand.json, unchanged). This is a second set of 10 queries
(specs/zustand-2.json), run on 24b7326. It is reported apart from the wave-11 totals. **6/10.**

| q | api | query | result |
|---|---|---|---|
| q1 | callers | createStoreImpl (vanilla.ts:60) | ✗ **T5**. All 8 real calls found (vanilla.ts:100 and 7 curried `createStore<…>()(…)` in tests), plus 33 bogus `callback` edges wherever a store `api` is passed on: `vi.spyOn(api, 'setState')`, `Object.assign(useBoundStore, api)`, `expect(testSubtyping)`. The wave-1 extra direct calls of the returned hook are gone. |
| q2 | callers | createStore (vanilla.ts:99) | ✓ 182 of 182 (README mentions and local `createStore` helpers in persist tests excluded) |
| q3 | callers | useStore (react.ts:26) | ✓ 1 (react.ts:56). The other `useStore(` calls are local names. On the overload line 17 the query errors with "no enclosing function". |
| q4 | def | create in tests/basic.test.tsx:24 | ✓ react.ts:63 |
| q5 | def | createStore in tests/vanilla/basic.test.ts:15 | ✓ vanilla.ts:99 |
| q6 | callees | createImpl (react.ts:53) | ✗ **T5**. createStore ✓, `useBoundStore` passed to Object.assign is a fine extra, but it also lists createStoreImpl as a callback at `Object.assign(useBoundStore, api)`. |
| q7 | sources | state at vanilla.ts:83 | ✗ **T7**. Only `let state` (:63); misses `state = …` at :75 and `state = createState(…)` at :95. |
| q8 | callers | persistImpl (persist.ts:176) | ✓ 64 of 64, through `export const persist = persistImpl as unknown as Persist`. (Asked on line 401 the query errors with "no enclosing function".) |
| q9 | def | getState in `api.getState()` (react.ts:32) | ✗ **T24 new**. `api: ReadonlyStoreApi<TState>` where `type ReadonlyStoreApi<T> = Pick<StoreApi<T>, 'getState' | …>`. Expected vanilla.ts:11, got nothing. |
| q10 | refs | StoreApi (vanilla.ts:9) | ✓ 54, same as rg |

ENTRY 10 (export 21).

T24 fixture `ts-pick-member-def`: `def` of `api.get()` is empty when `api` is `Pick<Api<number>, 'get'>`,
with or without a type alias, and right (`a.ts:2`) when `api` is `Api<number>`. Same on 171cd09.
