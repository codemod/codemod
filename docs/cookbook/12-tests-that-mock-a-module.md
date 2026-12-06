---
id: 12
title: Which test files mock a module
language: TypeScript (Jest/Vitest)
task: tests
apis: [symbols.importers, ModuleMeta.kind mock, parse, files.read]
---

# Which test files mock `./db` (Jest/Vitest)

**Problem:** before changing `src/db.ts`, list every test that replaces it with a mock: `vi.mock`, `jest.mock`, `jest.doMock`, with relative paths, aliases or `.js` extensions.

**Without:** `grep -rn "mock(.*db"` matches `mockDbRow`, misses `vi.mock("@/db")` and `jest.mock("../../src/db.js")`, and can't tell which `db` each one means when the repo has three.

**With:**

```ts
return await step("tests that mock src/db.ts", () => {
  const db = parse({ path: "src/db.ts", text: files.read("src/db.ts") }).root();
  // importers: every file that names this module; kind tells how (import, export, require, dynamic, mock)
  return (symbols("typescript").importers.get(db) ?? [])
    .filter((edge) => edge.kind === "mock")
    .map((edge) => `${edge.node.getRoot().relativeFilename()}:${edge.site.range().start.line + 1} ${edge.site.text().slice(0, 60)}`);
});
```

**Output:** `["test/orders.test.ts:5 vi.mock(\"@/db\", () => ({ query: vi.fn() }))", "test/legacy/users.spec.js:3 jest.mock(\"../../src/db.js\")"]`.

**Why:** module references are resolved like imports (tsconfig paths, extensions, index files), so every spelling of the path lands on the same file, and `kind: "mock"` separates mocks from plain imports. TS/JS: full; Python reports `mock.patch("pkg.db.x")` / `monkeypatch.setattr` the same way.

**See also:** `symbols(lang).importers` / `imports` (`ModuleMeta`: `kind`, `specifier`, `site`), `symbols(lang).resolveModule`.
