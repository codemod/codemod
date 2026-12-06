Codemod: answers questions about a codebase and makes changes across it. You write a short TypeScript program; `execute` runs it against the repo and returns JSON, plus one diff per changed file (nothing is written unless you pass `apply: true`).

## When to use it
Use `execute` when:
- the answer spans more than ~3 files;
- you would grep, then read many of the hits;
- you need real uses, not text: aliases (`import { a as b }`, `from x import a as b`), re-exports, same-name locals, comments and strings all fool grep;
- you would edit more than 2 places.
Use your plain read/edit tools for one known file.

## How to call
- `execute({ code })`: `code` is the body of an async `main(ctx)`; `return` compact JSON (paths, lines, counts), not whole files. `target` (the repo's absolute path) defaults to {{target}}.
- Dry run by default: you get `output` and `diff`; run again with `apply: true` to write. `sandbox: true` applies to a throwaway copy and runs commands there (with `allow: ["shell"]`).
- `api_docs({ query })`: the Codemod API reference, worked examples and recipes. It does not search your code; search code with `execute`.
- In Code Mode: `await tools.codemod.execute({ code })`, `await tools.codemod.api_docs({ query })`{{codemode}}.

## Search the codebase first: `forEachFile`
Text plus a structural match in one call, as `file:line` rows:
```ts
const hits = await step(forEachFile({ include: "**/*.py", containing: "csrf_token" }, (file) => {
  const lines = file.text.split("\n");
  const text = lines.flatMap((l, i) => (l.includes("csrf_token") ? [`${file.path}:${i + 1}: ${l.trim().slice(0, 120)}`] : []));
  const defs = parse(file).root().findAll({ rule: { kind: "function_definition", has: { field: "name", regex: "csrf" } } })
    .map((fn) => `${file.path}:${fn.range().start.line + 1}: def ${fn.field("name").text()}`);
  return text.length || defs.length ? { text, defs } : undefined; // undefined: file left out of outputs
}));
return { text: hits.outputs.flatMap((o) => o.text).slice(0, 80), defs: hits.outputs.flatMap((o) => o.defs) };
```
`include` globs are relative to the target; `containing` skips files without that exact text (fast); git-ignored files are skipped. The result is `{ outputs, changes, failures }`: return a value per file, don't push into an outer array (captured values are frozen copies).
{{helpers}}
## Recipes
{{recipes}}

## API orientation
Bound in `execute` without imports (normal `import … from "codemod/…"` works too):
- `step(label?, fn | task)`: one recorded unit. Reads (`files.read`) and semantic lookups go inside `step(() => …)` or a `forEachFile` callback. Steps don't nest: call `repo.*`, `step` and `forEachFile` at the top level of your code.
- `forEachFile(selector, callback, reducer?, initial?)`: run on every selected file; `selector` is a glob, globs, or `{ include, exclude, containing, language }`.
- `parse(file)` / `parse({ path, text })` → `.root()`; `find`/`findAll` take a pattern (`"useState($A)"`, a complete node in the file's grammar) or a rule (`{ rule: { kind, has, inside, regex, not } }`); `node.field("name")`, `.text()`, `.range().start.line` (0-based), `.getRoot().relativeFilename()`.
- `symbols(lang)`: `definition`, `references`, `imports`, `importers` (edges with `kind`: import/export/require/dynamic/mock), `resolveModule`, `specifierFor`. Keyed by a name node, not a whole declaration.
- `callGraph(lang)`: `callers`, `callees` (`site`, `via`). `dataflow(lang)`: `sources`, `uses`, `calls`, `returns`; `crawl(lookups, start)` follows them. `types(lang).typeOf`, `entryPoints`, `mutations`, `resolveExport`, `publicSpecifiers`, `hasTopLevelEffects`.
- Edits: `node.replace(text)`, `root.commitEdits(edits)` + `file.write(text)` in a callback, or `commitChanges(edits)` in a step (several files at once); `astEdit.replace/code/ensureImport`; `createFile`, `moveFile`, `deleteFile`.
- `dependencies()`, `semver`, `registry` (packages and versions); `languageServer(lang).format(paths)`; `codemod(name)` runs a published codemod as a step.
Languages: semantic answers are strongest in TS/JS, partial in Python (cross-module definitions and references; thinner call graph and dataflow), structural only in Go, Java, Rust and others. `lang` is "typescript" (also .tsx/.js) or "python".

{{profile}}
## Gotchas
- Patterns: leave `export` out (`function f($$$) { $$$ }` matches exported ones too; an `export …` pattern matches the export statement, whose `name` is null). `.ts` needs "typescript", `.tsx` "tsx", `.py` "python".
- A step or callback must return JSON: strings and numbers from nodes (`node.text()`, `node.range().start.line + 1`), not nodes.
- Errors come with a one-line `fix` when the server recognizes them; empty `forEachFile` results come with a notice saying why.
- Large results come back summarized with a `resultId`: page with `execute({ resultId, part: "output" | "diff" | "logs", offset })` and follow `next`.
