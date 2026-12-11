# zustand @e76346b (ts/tsx, no node_modules) WALL 0.32s queries 146 entry 61
q1 callers createImpl (react.ts:53): WRONG 104 callers; right ones are react.ts:64 and curried `create<T>()(init)` sites, but ~60 are calls of the *returned* hook (`useBoundStore()`, `useStore(sel)`, tests/basic.test.tsx:57 ...). Cause: `create = (s) => s ? createImpl(s) : createImpl` makes every create(...) result "maybe createImpl"
q9 callers createStoreImpl: WRONG 41, same cause; false "callback" callers like tests/devtools.test.tsx:473 `vi.spyOn(api, 'setState')`, react.ts:58 `Object.assign(useBoundStore, api)`, middlewareTypes.test.tsx:84 `expect(testSubtyping)`
q2 callees createStoreImpl ✓ (createState param unknown; setState/getState passed as callbacks)
q3 refs createStore ✓ 191 (local shadow `const createStore = () =>` in persist tests correctly excluded)
q4 def createStore (react.ts:54) ✓ vanilla.ts:99; q10 def useStore ✓ react.ts:17
q5/q6 entry → null WRONG. ENTRY 0. Not the export map (a fixture with zustand's exact exports maps fine): src/index.ts is `export * from './vanilla.ts'; export * from './react.ts'`, and `export *` is not followed (same as zod).
q7 sources nextState@73 ✓ 69; q8 uses listener ✓ 89, 91
join `$S.setState(...)` anchor fn -> `const $S = create(...)` ✓ 21 edges, same-file pairs
