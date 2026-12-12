# Eleventh wave: 5 more repos on the fixes-4 tip (24b7326)

Logs in `logs-w11/` (Rust before `cargo fetch` in `logs-w11/offline/`, the Python and TS repos on 171cd09 in
`logs-w11/r171cd09/`), fixture logs in `logs-w11/fx/`. Per-repo notes in `notes/`.

**Result: 37 right of 50.** Both Rust repos give the same answers as cloned and after `cargo fetch`. On 171cd09
the Python and TS answers are the same except cachetools q10 (the P15/P16 fix), so 171cd09 would score 36.
New findings: P27, P28, T24, T25, R20; P21 is wider; R13 is narrowed to two small fixtures.

| Repo | Lang | Commit | Right | Wrong | Wall |
|---|---|---|---|---|---|
| cachetools | Python | e1d6511 | 7 | q1 **P27**, q4 **P28**, q8 P21 | 0.3s |
| humanize | Python | 4816b46 | 10 | | 0.1s |
| swr (pnpm workspace, bunchee) | TS | 8148ef0 | 4 | q1, q2, q4, q5, q9, q10 **T25** | 0.2s |
| log | Rust | 38d4dd4 | 6 | q4, q8, q10 R13; q7 **R20** | 25s |
| smallvec | Rust | 163eb43 | 10 | | 137s |

I also asked zustand (already in wave 1) 10 new questions (`specs/zustand-2.json`, `notes/zustand-2.md`). They are
not in the total: 6 of 10, wrong q1 and q6 (T5), q7 (T7), q9 (**T24**). T5 is smaller than in wave 1: all 8 real
calls of `createStoreImpl` are found and the extra direct calls are gone, but 33 bogus `callback` edges remain
wherever a store is passed on (`vi.spyOn(api, 'setState')`, `Object.assign(useBoundStore, api)`).

## New findings in wave 11

- **T25 high for swr. With tsconfig `rootDir: "./"`, package exports under `dist/` don't map back to `src/`.**
  swr's package exports point at `./dist/<name>/index.mjs` (built by bunchee from `src/<name>/index.ts`) and its
  tsconfig has `rootDir: "./"`, `outDir: "./dist"`. The tool maps `dist/index/index.mjs` to `./index/index.ts`,
  which doesn't exist, and doesn't fall back to `src/`. Every test imports `swr`, `swr/infinite` or
  `swr/_internal` by name, so 6 of 10 answers lose their test half and ENTRY is 0. Fixture `ts-dist-src-rootdir`:

  ```jsonc
  // package.json
  { "name": "pkg", "exports": { ".": { "import": { "types": "./dist/index/index.d.mts", "default": "./dist/index/index.mjs" } } } }
  // tsconfig.json
  { "compilerOptions": { "outDir": "./dist", "rootDir": "./" }, "include": ["./src/**/*"] }
  ```

  ```ts
  // src/index/index.ts
  export function hello(n: number) { return n + 1 }
  // test/a.test.ts
  import { hello } from 'pkg'
  export const t = () => hello(1)   // def of hello stops at the import; callers of hello = 0; entry points 0
  ```

  Control `ts-dist-src-norootdir` (same, no rootDir) is right. Same on 5023488, 171cd09 and 24b7326.

- **T24 medium. `def` of a member through `Pick<…>` is empty.** zustand `api.getState()` where
  `api: ReadonlyStoreApi<T>` and `type ReadonlyStoreApi<T> = Pick<StoreApi<T>, 'getState' | …>`.
  Fixture `ts-pick-member-def`:

  ```ts
  export interface Api<T> { get: () => T; set: (v: T) => void }
  type ReadApi<T> = Pick<Api<T>, 'get'>
  export function viaAlias(api: ReadApi<number>) { return api.get() }           // def empty
  export function viaPick(api: Pick<Api<number>, 'get'>) { return api.get() }   // def empty
  export function viaInterface(api: Api<number>) { return api.get() }           // def a.ts:2, right
  ```

  Same on 171cd09.

- **P27 medium. A subscripted generic constructor gives no type.** cachetools q1: `cache = TTLCache[int, int, int](maxsize=2, ttl=…)`
  then `cache.expire()` is not a caller of `TTLCache.expire`. Fixture `py-generic-ctor`: callers of `Box.get` find
  `a = Box(1); a.get()` but not `Box[int](2).get()`, nor `c: Box[int] = Box[int](3); c.get()`.

- **P28 medium. `references` of an instance attribute are empty.** cachetools q4: refs of `self.__ttl` = 0, expected
  581 and 656. Same for a plain `self.value` (fixture `py-generic-ctor` q3, q4). `def` of the attribute is right.

- **P21 wider.** cachetools q8: `import cachetools.keys` then `cachetools.keys.hashkey(0)` (7 calls in
  tests/test_cached.py) are not callers of `keys.hashkey`, though `def` of the same call is right. No star import is
  involved. Fixtures `py-stub-submodule` (with `.pyi` stubs beside the modules) and `py-stub-submodule-nopyi`:
  `pkg/__init__.py` does `from . import keys`, tests do `import pkg.keys; pkg.keys.hashkey(0)`: callers 0, def right.

- **R13 narrowed. In code behind a feature that is off, calls inside macro arguments and references to a type are
  missed; plain calls and method calls are found.** log has `default = []` and its whole `kv` module and most macro
  tests sit behind `kv`. q4: callers of `Key::from_str` finds 5 of 16, missing every call inside `assert_eq!`/`assert!`;
  q8: refs of `MaybeStaticStr` misses the 6 uses in kv/key.rs; q10: callers of `max_level` (reached through the
  `log!` macros) misses the 25 macro calls in `#[cfg(feature = "kv")]` test functions. Fixtures, each with
  `#[cfg(feature = "x")] pub mod m;` and `x` off:

  ```rust
  // rs-call-in-assert-feature, src/m.rs
  pub fn plain() -> u8 { K::mk(1).0 }             // found
  pub fn in_assert_eq() { assert_eq!(1, K::mk(2).0); }   // missed
  ```

  ```rust
  // rs-type-refs-feature-off: enum S in lib.rs, src/m.rs:
  use crate::S;                       // missed by refs of S
  pub struct K { s: S }               // missed
  pub fn mk(n: u8) -> K { K { s: S::A(n) } }   // missed
  pub fn val(k: &K) -> u8 { k.s.get() }        // callers of S::get finds this one
  ```

  Controls without the feature gate (`rs-call-in-assert`, `rs-call-in-assert-fromstr`, `rs-type-refs-feature-on`)
  find everything, macro arguments included.

- **R20 low. A package in a subfolder that isn't a workspace member and has no `[workspace]` of its own isn't
  loaded.** log q7: the only caller of `set_logger` is test_max_level_features/main.rs, a separate package that
  depends on `log` by `path = ".."` (Cargo treats it as its own root). Fixture `rs-nested-package`:

  ```toml
  # tool/Cargo.toml
  [package]
  name = "tool"
  [[bin]]
  name = "tool"
  path = "main.rs"
  [dependencies.rootlib]
  path = ".."
  ```

  `tool/main.rs` calls `rootlib::parse("hello")`: callers of `parse` lists only the in-crate call, and `def` from
  tool/main.rs is empty. Same on 171cd09. (The R15 fix covers nested folders with an explicit `[workspace]`.)

## Passing in wave 11 worth noting

- smallvec q4: callers of `from_elem` reach the 4 `check!([x; n])` sites through two macro layers
  (`check!` → `smallvec!` → `$crate::from_elem`), and q2 keeps `Global.grow(…)` (the Allocator trait) apart from
  `SmallVec::grow`.
- log q1/q2: `Level::from_usize` and `LevelFilter::from_usize` kept apart, `Self::` calls included.
- zustand-2 q8: callers of `persistImpl` go through `export const persist = persistImpl as unknown as Persist`
  (64 of 64).
- swr q6: callers of the overloaded `internalMutate` from its implementation line are right (T6 is not hit here).
