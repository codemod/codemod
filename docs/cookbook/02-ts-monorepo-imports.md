---
id: 2
title: Which packages of a TS monorepo import lodash, and which functions
language: TypeScript
task: find
apis: [forEachFile, reducer, parse, symbols.importers]
---

# Which packages import `lodash`, and which functions (TS monorepo)

**Problem:** for each package under `packages/`, list the lodash functions it uses.

**Without:** `grep -rn "from 'lodash'"` misses `import get from "lodash/get"` deep imports and double quotes vs single quotes, counts `export { debounce } from "lodash"` re-exports as uses, and gives you lines to tally by hand per package.

**With:**

```ts
const { reduced } = await step(forEachFile(
  { include: "packages/*/src/**/*.{ts,tsx}", containing: "lodash" },
  (file) => {
    const root = parse(file).root();
    // import … from "lodash" | "lodash/get", and export … from them (re-exports)
    const stmts = root.findAll({ rule: {
      any: [{ kind: "import_statement" }, { kind: "export_statement" }],
      has: { field: "source", regex: "^[\"']lodash(/[\\w.]+)?[\"']$" },
    } });
    const names = stmts.flatMap((s) => {
      const spec = s.field("source").text().slice(1, -1);
      if (spec !== "lodash") return [spec.slice("lodash/".length)]; // deep import: the path names the function
      return s.findAll({ rule: { any: [{ kind: "import_specifier" }, { kind: "export_specifier" }] } })
        .map((n) => n.field("name").text());
    });
    return names.length ? names : undefined;
  },
  // fold per package: packages/<name>/...
  (acc, names, path) => {
    const pkg = path.split("/")[1];
    return { ...acc, [pkg]: [...new Set([...(acc[pkg] ?? []), ...names])].sort() };
  },
  {} as Record<string, string[]>,
));
return reduced;
```

**Output:** `{ "web": ["debounce", "get", "groupBy"], "api": ["get"], "ui": ["throttle"] }`.

**Why:** the import statement's `source` field is matched structurally, so quoting and deep paths don't matter, and the reducer gives one answer per package instead of hits. A path alias that wraps lodash (`@acme/utils/lodash`) shows up as its own module: follow it with `symbols("typescript").importers` to add its importers.

**See also:** `forEachFile` (selector with `containing`, reducer), `parse`, `symbols(lang).importers`.
