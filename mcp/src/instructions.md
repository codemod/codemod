Codemod: semantic code search and multi-file edits on a local repo. You write a short TypeScript program; it runs against the repo and returns JSON plus one diff per changed file.

## Start here, before grep
Make codemod your first move, not grep, when the task is:
- renaming or moving a symbol;
- changing a function's signature or an API across its callers;
- "who calls / uses / imports X?";
- "can data from A reach B?" (a secret into a log, input into a query);
- a multi-file edit you want to review as one diff before writing;
- testing an edit before touching the repo.
Why not grep first: it misses uses through aliased imports (`import { a as b }`), re-exports and barrel files; it over-matches unrelated locals, properties and strings that share the name; and it can't see types, calls or where a value flows. `symbols`, `callGraph` and `dataflow` can.
grep and read are still right for one known file, and for prose, config and other non-code text.

## How to call
- In Code Mode, inside `execute`: `await tools.codemod.execute({ target, code })`. `await tools.codemod.search({ query })` finds API signatures and more examples (call it even if the catalog doesn't list it). Without Code Mode: the tools `execute` and `search`.
- `target`: the repo's absolute path. `code`: the body of an async `main(ctx)`. `return` compact JSON (counts, paths, lines), not whole files.
- Default is a dry run: nothing is written; you get `output` and `diff`. Re-run with `apply: true` to write. `sandbox: true` writes to a throwaway copy and runs commands there. `allow: ["shell"]` permits `repo.sh` (also `"network"`, `"ai"`).
- Bound without imports: `step`, `forEachFile`, `commitChanges`, `parse`, `symbols`, `callGraph`, `dataflow`, `crawl`, `files.read`, `files.list`, and helpers `repo.read/grep/defs/edit/write/sh/git.status/git.diff`. Reads and lookups go inside `step(() => ...)`.

## Examples (they run as written; change names and paths)
(a) Every reference to a symbol, through aliases, re-exports and barrels:
```ts
return await step("references of fetchUser", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  return (symbols("typescript").references.get(name) ?? []).map(({ node }) => ({
    file: node.getRoot().filename().replace(ctx.target + "/", ""),
    line: node.range().start.line + 1,
    kind: node.kind() === "identifier" ? node.parent().kind() : node.kind(), // call_expression, import_specifier, ...
    text: node.parent().text().slice(0, 80),
  }));
});
```
(b) Rename. Run it as a dry run, read `diff`, then run it again with `apply: true`:
```ts
return await step("rename fetchUser -> loadUser", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  const targets = (symbols("typescript").references.get(name) ?? [])
    .map(({ node }) => (node.kind().endsWith("_specifier") ? node.field("name") : node)) // import/export { fetchUser as x }
    .filter((node) => node.text() === "fetchUser"); // calls through an alias say `x`: keep them
  commitChanges([name.replace("loadUser"), ...targets.map((node) => node.replace("loadUser"))]);
  return { renamed: targets.length + 1 };
});
```
(c) Positional arguments to an options object, at the declaration and every call site:
```ts
return await step("fetchUser(id, withPosts, retries) -> fetchUser({ ... })", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const fn = root.find("function fetchUser($$$) { $$$ }");
  const params = fn.field("parameters").children().filter((p) => p.isNamed());
  const names = params.map((p) => p.field("pattern").text());
  const edits = [fn.field("parameters").replace(`({ ${names.join(", ")} }: { ${params.map((p) => p.text()).join("; ")} })`)];
  const skipped = [];
  for (const { node } of symbols("typescript").references.get(fn.field("name")) ?? []) {
    const call = node.parent();
    if (call.kind() !== "call_expression") continue; // imports and re-exports
    const args = call.field("arguments").children().filter((a) => a.isNamed());
    if (args.length !== names.length) { skipped.push(`${call.getRoot().filename()}:${call.range().start.line + 1}`); continue; }
    edits.push(call.field("arguments").replace(`({ ${names.map((n, i) => `${n}: ${args[i].text()}`).join(", ")} })`));
  }
  commitChanges(edits);
  return { callsMigrated: edits.length - 1, skipped };
});
```
(d) Test that edit before writing it: call with `sandbox: true, allow: ["shell"]`:
```ts
const summary = await step(/* (c)'s step, unchanged */);
const test = await repo.sh("npm test", { timeout: "5m" }); // or "pnpm exec tsc --noEmit"
return { summary, exitCode: test.exitCode, tail: test.stdout.slice(-1500) };
```
(e) Can a value reach a sink?
```ts
return await step("does API_TOKEN reach console.log?", async () => {
  const root = parse({ path: "src/debug.ts", text: files.read("src/debug.ts") }).root();
  const source = root.find("process.env.API_TOKEN");
  const sinks = root.findAll("console.log($$$ARGS)").flatMap((call) => call.getMultipleMatches("ARGS"));
  const { uses, calls } = dataflow("typescript");
  const reached = await crawl([uses, calls], source);
  const hit = sinks.find((arg) => reached.has(arg));
  const path = [];
  for (let n = hit; n; n = reached.get(n)?.from) path.unshift(`${n.range().start.line + 1}: ${n.text()}`);
  return { reaches: Boolean(hit), path };
});
```

## Gotchas
- Patterns are complete nodes in the file's grammar (.ts → typescript, .tsx → tsx). Leave `export` out: `function f($$$) { $$$ }` also matches exported functions, while an `export ...` pattern matches the export statement, whose name field is null. `repo.defs(name)` finds declarations without a pattern.
- Large results come back summarized with a `resultId`: page with `execute({ resultId, part: "diff" | "output" | "logs", offset })` and follow `next`.
