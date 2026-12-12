# swr (vercel/swr 8148ef0), fixes-4 tip 24b7326: 4/10

swr's package.json maps `swr`, `swr/infinite`, `swr/_internal` … to `./dist/<name>/index.mjs`, built by bunchee
from `src/<name>/index.ts`. tsconfig has `"rootDir": "./"`, `"outDir": "./dist"`. Tests import the package by name
(jest maps the names to src with moduleNameMapper).

| q | api | query | result |
|---|---|---|---|
| q1 | callers | stableHash (_internal/utils/hash.ts:25) | ✗ **T25**. 3 of 4: misses test/unit/serialize.test.ts:13 (`import { stableHash } from 'swr/_internal'`) |
| q2 | callers | serialize (_internal/utils/serialize.ts:6) | ✗ **T25**. 11 of 14: misses the 3 test calls that import it from `swr/_internal` |
| q3 | callers | createCacheHelper (helper.ts:18) | ✓ 9 of 9 (multi-line generic calls) |
| q4 | def | useSWRInfinite in test/use-swr-infinite.test.tsx:20 | ✗ **T25**. Stops at the import (`kind=local`); expected src/infinite/index.ts:354 |
| q5 | def | useSWR in test/use-swr-key.test.tsx:14 | ✗ **T25**. Stops at the import; expected src/index/use-swr.ts:1051 |
| q6 | callers | internalMutate (mutate.ts:41, overloaded) | ✓ 2 of 2 (cache.ts:86, use-swr.ts:751); `.bind` at cache.ts:56 is a reference |
| q7 | callees | serialize | ✓ isFunction, stableHash (`key()` on the union-typed parameter is not resolvable) |
| q8 | refs | isFunction (shared.ts:14) | ✓ 19, same as rg less a comment |
| q9 | def | unstable_serialize in test/use-swr-infinite.test.tsx:757 | ✗ **T25**. Stops at the import from `swr/infinite` |
| q10 | callers | preload (preload.ts:25) | ✗ **T25**. 0; every call is in tests or examples importing from `swr` |

ENTRY 0 (T25 too).

**T25 new, high for swr.** When tsconfig sets `rootDir: "./"` and `outDir: "./dist"`, a package export
`./dist/index/index.mjs` maps to `./index/index.ts`, which doesn't exist, and nothing falls back to
`src/index/index.ts`. Without rootDir the same package resolves. Same on 171cd09 and 5023488.
Fixtures `ts-dist-src-rootdir` (fails) and `ts-dist-src-norootdir` (control, right):

```jsonc
// package.json
{ "name": "pkg", "exports": { ".": { "import": { "types": "./dist/index/index.d.mts", "default": "./dist/index/index.mjs" } } } }
// tsconfig.json
{ "compilerOptions": { "outDir": "./dist", "rootDir": "./" }, "include": ["./src/**/*"] }
```

`src/index/index.ts` exports `hello`; `test/a.test.ts` does `import { hello } from 'pkg'` and calls it.
`def` of `hello` stops at the import, callers of `hello` is 0, entry points 0.
