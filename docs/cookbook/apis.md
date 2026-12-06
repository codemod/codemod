# Worked examples by API

Two or three short examples per API. Each `## ` section is one API; each `### ` is one example. The recipes
(`01-…` to `25-…`) show the APIs combined on a whole problem.

## forEachFile

`forEachFile(selector, callback)` runs `callback(file)` on every selected file, in parallel; wrap it in `step(...)`
and read `.outputs` (one entry per file the callback returned something for). Git-ignored files are skipped.
Captured variables arrive as frozen JSON copies: return values instead of pushing into an outer array.

### Text search with line numbers

```ts
const hits = await step(forEachFile({ include: "**/*.py", containing: "CSRF_COOKIE" }, (file) =>
  file.text.split("\n").flatMap((line, i) => (line.includes("CSRF_COOKIE") ? [`${file.path}:${i + 1}: ${line.trim()}`] : [])),
));
return hits.outputs.flat(); // ["django/conf/global_settings.py:556: CSRF_COOKIE_NAME = \"csrftoken\"", …]
```

### Structural match, compact rows

```ts
const found = await step(forEachFile({ include: "src/**/*.{ts,tsx}", containing: "useEffect" }, (file) => {
  const calls = parse(file).root().findAll({ rule: { pattern: "useEffect($FN)" } }); // no dependency array
  return calls.length ? calls.map((c) => `${file.path}:${c.range().start.line + 1}`) : undefined;
}));
return found.outputs.flat();
```

### Fold into one answer with a reducer

```ts
const { reduced } = await step(forEachFile(
  "packages/*/src/**/*.ts",
  (file) => (file.text.match(/\bTODO\b/g) ?? []).length || undefined,
  (counts, n, path) => ({ ...counts, [path.split("/")[1]]: (counts[path.split("/")[1]] ?? 0) + n }),
  {} as Record<string, number>,
));
return reduced; // { web: 12, api: 3 }
```

## symbols

`symbols(lang)` has `definition`, `references`, `imports`, `importers`, `resolveModule` and `specifierFor`. Lookups
take a node (the name, not the whole declaration) inside a step or callback.

### Every reference to a declaration

```ts
return await step("refs of fetchUser", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name"); // leave `export` out of patterns
  return (symbols("typescript").references.get(name) ?? []).map(({ node }) => `${node.getRoot().relativeFilename()}:${node.range().start.line + 1}`);
});
```

### Go to definition from a use, across modules (Python)

```ts
return await step("where is CsrfViewMiddleware defined", () => {
  const path = "django/views/decorators/csrf.py";
  const use = parse({ path, text: files.read(path) }).root().find({ rule: { kind: "identifier", regex: "^CsrfViewMiddleware$" } });
  const def = symbols("python").definition.get(use)?.[0];
  return def && `${def.node.getRoot().relativeFilename()}:${def.node.range().start.line + 1}`; // "django/middleware/csrf.py:165"
});
```

### Resolve a specifier the way the repo does

```ts
return await step(() => symbols("typescript").resolveModule("apps/web/src/app.tsx", "@/components")); // ".../components/index.ts"
```

## callGraph

`callGraph(lang).callers` / `.callees`: resolved calls only, with `site` (the call) and `via` (direct, method, jsx, …).

### Who calls a function

```ts
return await step("callers of helper", () => {
  const root = parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root();
  const fn = root.find("function helper($$$) { $$$ }").field("name");
  return (callGraph("typescript").callers.get(fn) ?? []).map((e) => `${e.node.field("name")?.text()} at ${e.site.getRoot().relativeFilename()}:${e.site.range().start.line + 1}`);
});
```

### Everything a function can reach

```ts
return await step("reachable from main", async () => {
  const root = parse({ path: "src/main.ts", text: files.read("src/main.ts") }).root();
  const reached = await crawl(callGraph("typescript").callees, root.find("function main($$$) { $$$ }"));
  return [...reached.keys()].map((fn) => fn.field("name")?.text()).filter(Boolean);
});
```

## dataflow and crawl

`dataflow(lang)` gives one-hop lookups (`sources`, `uses`, `calls`, `returns`); `crawl(lookups, start)` follows them
and returns a map from each reached node to the hop that reached it (`.from`).

### Can a value reach a sink

```ts
return await step("token → console.log?", async () => {
  const root = parse({ path: "src/debug.ts", text: files.read("src/debug.ts") }).root();
  const source = root.find("process.env.API_TOKEN");
  const sinks = root.findAll("console.log($$$ARGS)").flatMap((c) => c.getMultipleMatches("ARGS"));
  const { uses, calls } = dataflow("typescript");
  const reached = await crawl([uses, calls], source);
  return sinks.some((arg) => reached.has(arg));
});
```

### Where a parameter comes from, one hop back

```ts
return await step(() => {
  const root = parse({ path: "src/db.ts", text: files.read("src/db.ts") }).root();
  const sql = root.find("function run($SQL) { $$$ }").getMatch("SQL");
  return (dataflow("typescript").sources.get(sql) ?? []).map((e) => `${e.kind} ${e.name ?? ""} ${e.node.getRoot().relativeFilename()}:${e.node.range().start.line + 1}`);
});
```

## astEdit

`codemod/ast-edit` builds edits: `replace(node, code(...))`, `insertBefore`, `insertAfter`, `remove`, and
`ensureImport(root, { from, name })`, which returns the local name to use and the edit (or null when already imported).

### Replace calls and add the import they need

```ts
return await step(forEachFile("src/**/*.ts", (file) => {
  const root = parse(file).root();
  const calls = root.findAll({ rule: { pattern: "console.log($$$ARGS)" } });
  if (!calls.length) return;
  const { name, edit } = astEdit.ensureImport(root, { from: "./logger", name: "logger" });
  const edits = calls.map((c) => astEdit.replace(c, astEdit.code(`${name}.info($$$ARGS)`)));
  if (edit) edits.push(edit);
  file.write(root.commitEdits(edits));
  return file.path;
}));
```

### Edits in several files from one step

```ts
return await step("rename fetchUser → loadUser", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  const uses = (symbols("typescript").references.get(name) ?? [])
    .map(({ node }) => (node.kind().endsWith("_specifier") ? node.field("name") : node))
    .filter((n) => n.text() === "fetchUser"); // calls through an alias keep the alias
  commitChanges([name.replace("loadUser"), ...uses.map((n) => n.replace("loadUser"))]);
  return uses.length + 1;
});
```

## files

`files.read`, `files.exists`, `files.list` inside a step; `createFile`, `moveFile`, `deleteFile` as changes for
`commitChanges`. In a `forEachFile` callback, `file.text` and `file.write(text)`.

### Read a few files in one step

```ts
return await step(() => ["package.json", "tsconfig.json"].map((p) => ({ p, exists: files.exists(p), size: files.exists(p) ? files.read(p).length : 0 })));
```

### Move a file and fix nothing else (yet)

```ts
return await step(() => commitChanges([moveFile("src/utils/date.ts", "src/lib/date.ts")]));
// then repo.refs / symbols().importers to rewrite the imports that pointed at it
```

## languageServer

`languageServer(lang)` is the language's tooling, as steps of the workflow body. `format(paths)` ships in 2.1;
`diagnostics(paths)` is **proposed**.

### Format only what you wrote

```ts
const written = await step(forEachFile("src/**/*.ts", (file) => { /* … edits … */ return file.path; }));
await step("format", languageServer("typescript").format(written.outputs));
```

### Diagnostics for touched files (proposed)

```ts
const diags = await step(languageServer("typescript").diagnostics(["src/a.ts", "src/b.ts"])); // proposed
return diags.filter((d) => d.severity === "error");
```

## module refs

`symbols(lang).imports` and `.importers` are keyed by a file's root node; each edge has `kind` (`import`, `export`,
`require`, `dynamic`, `mock`), `specifier` and `site`.

### Who imports this file, and how

```ts
return await step(() => {
  const root = parse({ path: "src/db.ts", text: files.read("src/db.ts") }).root();
  return (symbols("typescript").importers.get(root) ?? []).map((e) => `${e.kind} ${e.node.getRoot().relativeFilename()} (${e.specifier})`);
});
```

### What a file imports from the workspace

```ts
return await step(() => {
  const root = parse({ path: "src/app.ts", text: files.read("src/app.ts") }).root();
  return (symbols("typescript").imports.get(root) ?? []).map((e) => e.node.getRoot().relativeFilename());
});
```

## repo helpers

Inside the MCP's `execute` only (proposed as runtime APIs): thin wrappers over `forEachFile` and `symbols`, each one
step, each returning rows of `{ path, line, text, … }`. Await them at the top level, not inside `step(() => …)`.

### Text search, definition, references

```ts
const hits = await repo.grep("CsrfViewMiddleware", { glob: "**/*.py" });           // forEachFile + containing
const def = await repo.def("CsrfViewMiddleware");                                  // declarations by name (JS/TS, Python)
const refs = await repo.refs("CsrfViewMiddleware");                                // semantic, across files
return { hits: hits.length, def: def[0], refs: refs.length, notes: refs.meta.notes };
```

### Callers and an outline

```ts
const calls = await repo.callers("constant_time_compare");                         // references in call position + calling function
const shape = await repo.outline("django/middleware/csrf.py");                     // declarations with lines
return { calls: calls.map((c) => `${c.path}:${c.line} ${c.caller}`), shape: shape.map((d) => `${d.line} ${d.name}`) };
```

### At a position, not a name

```ts
return await repo.def("src/components/views/rooms/RoomHeader.tsx:576");            // follows the import to the declaration
// "file:line:name" picks a name on a busy line: repo.refs("django/views/decorators/csrf.py:4:CsrfViewMiddleware")
```
