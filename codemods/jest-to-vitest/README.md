# jest-to-vitest

Moves Jest test files to Vitest: `jest.*` calls become `vi.*`, test globals get an explicit `vitest` import, `@jest/globals` imports become `vitest` imports, and Jest-only types and docblocks get their Vitest names. Anything without a safe one-to-one replacement is left in place and listed in the workflow output.

```ts
// before
import { getUser } from "./api";

jest.mock("./api", () => ({
  ...jest.requireActual("./api"),
  getUser: jest.fn(),
}));

describe("profile", () => {
  beforeEach(() => jest.useFakeTimers("modern"));
  it.failing("shows the avatar", () => {
    const spy: jest.SpyInstance<string, [number]> = jest.spyOn(format, "date");
    expect(getUser).toHaveBeenCalled();
  });
});

// after
import { getUser } from "./api";
import { beforeEach, describe, expect, it, vi, type MockInstance } from "vitest";

vi.mock("./api", async () => ({
  ...await vi.importActual("./api"),
  getUser: vi.fn(),
}));

describe("profile", () => {
  beforeEach(() => vi.useFakeTimers());
  it.fails("shows the avatar", () => {
    const spy: MockInstance<(...args: [number]) => string> = vi.spyOn(format, "date");
    expect(getUser).toHaveBeenCalled();
  });
});
```

## What it handles

- `jest.<name>` calls that exist on `vi` with the same meaning: `fn`, `spyOn`, `mock`, `doMock`, `unmock`, `doUnmock`, `mocked`, `isMockFunction`, the `clear`/`reset`/`restoreAllMocks` family, `resetModules`, and the timer controls (`advanceTimersByTime`, `runAllTimers`, `setSystemTime` and the rest).
- `jest.requireActual(m)` and `jest.requireMock(m)` become `await vi.importActual(m)` / `await vi.importMock(m)`, including the generic `jest.requireActual<typeof import("m")>("m")` form. The enclosing callback of `vi.mock`, `it`, `test` or a hook is made `async`.
- `jest.setTimeout(n)` becomes `vi.setConfig({ testTimeout: n })`.
- `jest.useFakeTimers()` and `jest.useFakeTimers("modern")` become `vi.useFakeTimers()`; `{ now }` is kept.
- Globals: a file that uses `describe`, `it`, `test`, `expect`, hooks or `vi` gets one `import { ... } from "vitest"`, merged into an existing `vitest` import when there is one. Names the file already binds (imports, functions, variables) are not imported.
- `import { ... } from "@jest/globals"` becomes the same import from `vitest`, without `jest` and with `vi` only when it is used.
- Focus and skip aliases: `fit`, `fdescribe`, `ftest`, `xit`, `xdescribe`, `xtest` become `.only` / `.skip`. `it.failing` / `test.failing` become `.fails`.
- `@jest-environment` docblocks become `@vitest-environment` with the Vitest name (`node`, `jsdom`, `happy-dom`, `edge-runtime`). Vitest silently ignores unknown environment names, so this one matters.
- Types in `.ts`/`.tsx`/`.mts`/`.cts` files: `jest.Mock`, `jest.MockInstance` and `jest.SpyInstance<R, A>` from `@types/jest` become `Mock` / `MockInstance<(...args: A) => R>`; `jest.Mocked*` keep their names; `jest.It`/`Describe`/`Expect` become `typeof it` and so on. Types imported from `@jest/globals` keep their type arguments. Type names are added to the import as `type X`.

Files are picked up when they mention `jest` or sit in a test path (`__tests__`, `__mocks__`, `test(s)/`, `*.test.*`, `*.spec.*`, `setup*`). `node_modules`, build output, `.d.ts` files and `jest.config.*` are skipped. Running it twice changes nothing.

## What it leaves for review

These stay as they are and are listed under `leftForReview` in the workflow output, with the line:

- `jest.isolateModules`, `isolateModulesAsync`, `retryTimes`, `createMockFromModule`, automock controls, `setMock`, `replaceProperty` and other Jest APIs with no Vitest equivalent of the same meaning (`no-vitest-equivalent`). Unknown `jest.*` members are reported as `unknown-jest-api`.
- `jest.requireActual` inside a plain synchronous function, where adding `await` would change the function's signature.
- Legacy fake timers (`useFakeTimers("legacy")`, `{ legacyFakeTimers: true }`) and other fake timer options.
- `require()` inside a function body. Jest sends it through its own resolver, transform and mocks; Vitest's `require` is Node's, so lazy requires of TS files or mocked modules break. The fix is usually `await import()`.
- Tests that take a `done` callback. Vitest supports them only in a deprecated form; rewrite them to return a promise.
- `@jest-environment` values it doesn't know.
- Files that bind their own `jest`, alias it, or import `@jest/globals` as a default or namespace import are skipped with a reason.

## What it doesn't touch

Configuration and dependencies are out of scope. After running it you still need to:

- Replace `jest.config.*` with a `vitest.config.*` (environment, setup files, path aliases from `moduleNameMapper`).
- Swap `jest`, `ts-jest`/`babel-jest`, `@types/jest` and `jest-environment-*` for `vitest` and the environment package you use (`jsdom`, `happy-dom`, `@edge-runtime/vm`).
- For Testing Library without `globals: true`: add `afterEach(cleanup)` and `globalThis.IS_REACT_ACT_ENVIRONMENT = true` to the setup file, and use `@testing-library/jest-dom/vitest`. Its `waitFor` looks for a global `jest` to advance fake timers, so tests that mix the two need a small shim.
- Check mock factories: Vitest hoists `vi.mock` like Jest, but a factory must return every export the test uses, and default exports need a `default` key.

## Validation

Run on two real projects, with their suites before and after:

| Project | Files changed | Rewritten | Left for review | Tests after |
| --- | --- | --- | --- | --- |
| swr (main) | 39 | 98 `jest.fn`, 9 `spyOn`, 3 `requireActual`, 3 environment docblocks, 1 `it.failing`, 13 others | 3 `isolateModulesAsync`, 4 lazy `require` | Vitest 3: 383 passed, 14 failed, 5 skipped. Jest before: 397 passed, 5 skipped |
| zod (v3) | 59 | 59 `@jest/globals` imports | none | Vitest: 545 passed in 59 files, with the repo's `@jest/globals` alias removed. Jest before: 544 passed in 58 suites |

On swr, 13 of the 14 failures are lines the codemod reported: 7 tests that use `isolateModulesAsync` and 6 that call `require` inside `beforeEach`. The last one, a cache test in `use-swr-local-mutation`, counts one more mutation call under the hand-written Vitest setup; no Jest API is involved. A second run on both projects changed no files.

## Development

```bash
pnpm install
pnpm test          # fixtures, plus a second run on each expected output
pnpm check-types
pnpm validate
npx codemod jssg test --callback -l tsx src/scripts/jest-to-vitest.ts tests/fixtures
```

`@jssg/utils` 0.1.0 is not used: the published package ships TypeScript sources that fail type checking here and can't load in the Node test host, so the import helpers live in the script.

## License

MIT
