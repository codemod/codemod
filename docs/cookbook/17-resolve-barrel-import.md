---
id: 17
title: Where an import from a barrel really comes from, then import it directly
language: TypeScript (monorepo)
task: change
apis: [resolveExport, symbols.specifierFor, astEdit.ensureImport, forEachFile]
---

# Where `Button` from `@/ui` really comes from, then a direct import (TS monorepo)

**Problem:** `import { Button } from "@/ui"` goes through two barrels and an `export *`. Find the file that declares it, and rewrite each import to point there.

**Without:** open `ui/index.ts`, follow `export * from "./components"`, open that, follow `export { default as Button } from "./button/Button"`; then `sed` the import path, which breaks lines importing other names from `@/ui` too.

**With:**

```ts
const result = await step(forEachFile({ include: "apps/web/src/**/*.tsx", containing: "@/ui" }, (file) => {
  const root = parse(file).root();
  const imp = root.find({ rule: { kind: "import_statement", has: { field: "source", regex: "^[\"']@/ui[\"']$" } } });
  const spec = imp?.find({ rule: { kind: "import_specifier", has: { field: "name", regex: "^Button$" } } });
  if (!spec) return;
  const decl = resolveExport(root, "@/ui", "Button");   // follows barrels and export *
  if (!decl) return { path: file.path, error: "does not resolve" };
  const direct = symbols("typescript").specifierFor(file, decl.root, { like: "@/ui" }); // "@/ui/button/Button"
  // drop Button from the barrel import (or the whole import if it was alone), then add the direct one
  const others = imp.findAll({ rule: { kind: "import_specifier" } }).filter((s) => !s.equals(spec));
  // (removing one specifier leaves its comma; @jssg/utils' retargetImport handles that cleanly)
  const edits = [others.length ? spec.replace("") : imp.replace("")];
  const { edit } = astEdit.ensureImport(root, { from: direct, name: decl.exportName === "default" ? "default" : "Button", as: "Button" });
  if (edit) edits.push(edit);
  file.write(root.commitEdits(edits));
  return { path: file.path, from: direct, declaredIn: decl.root.relativeFilename() };
}));
return result.outputs;
```

**Output:** `[{ path: "apps/web/src/pages/checkout.tsx", from: "@/ui/button/Button", declaredIn: "packages/ui/src/button/Button.tsx" }, …]`.

**Why:** `resolveExport` answers "where does this name land" through any number of barrels, and `specifierFor` builds an import path the repo's own resolver accepts, in the style you ask for. TS/JS only. Removing one specifier cleanly (the comma) is the fiddly part; `@jssg/utils` has `retargetImport` for exactly this.

**See also:** `resolveExport`, `symbols(lang).specifierFor`, `astEdit.ensureImport`, `SgNode.equals`, `@jssg/utils` imports helpers.
