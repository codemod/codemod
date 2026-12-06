---
id: 15
title: Can I delete this export, or this file
language: TypeScript (library)
task: check
apis: [publicSpecifiers, symbols.references, symbols.importers, hasTopLevelEffects]
---

# Can I delete this export or file? (TS library)

**Problem:** `src/format/legacy.ts` looks dead. Is any export of it used inside the repo, is it part of the package's public API, and does importing it do anything?

**Without:** `grep -rn "legacy"` finds the word in comments and other files; it can't tell you the file is reachable as `@acme/format/legacy` through `package.json#exports`, or that importing it registers a global plugin.

**With:**

```ts
return await step("is src/format/legacy.ts deletable?", () => {
  const path = "src/format/legacy.ts";
  const root = parse({ path, text: files.read(path) }).root();
  const { references, importers } = symbols("typescript");
  const exports = root.findAll({ rule: { kind: "export_statement", has: { field: "declaration", stopBy: "neighbor" } } })
    .map((e) => e.field("declaration").field("name") ?? e.field("declaration").find({ rule: { kind: "variable_declarator" } })?.field("name"))
    .filter(Boolean);
  const used = exports.map((name) => ({
    name: name.text(),
    uses: (references.get(name) ?? []).filter(({ node }) => node.getRoot().filename() !== root.filename()).length,
  }));
  return {
    public: publicSpecifiers(root),            // e.g. ["@acme/format/legacy"]: other packages may import it
    importedBy: (importers.get(root) ?? []).map((e) => e.node.getRoot().relativeFilename()),
    sideEffects: hasTopLevelEffects(root),     // importing it runs code (registers, patches, …)
    exports: used,
  };
});
```

**Output:** `{ public: [], importedBy: ["test/legacy.test.ts"], sideEffects: false, exports: [{ name: "formatLegacy", uses: 0 }] }`: only its own test imports it, so file and test can go.

**Why:** three questions grep can't answer in one place: in-repo uses through any import path, the package's published entry points, and import-time effects. TS/JS only; for Python check `importers` and `__all__` by hand.

**See also:** `publicSpecifiers`, `hasTopLevelEffects`, `symbols(lang).references` / `importers`, `repo.refs`.
