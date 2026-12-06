---
id: 14
title: Entry points, and which ones reach a function
language: TypeScript (Express)
task: understand
apis: [entryPoints, callGraph.callers, crawl]
---

# Entry points, and which ones reach `chargeCard` (TS/Express)

**Problem:** list the app's entry points (HTTP routes, CLI commands, the package's exported API) and say which of them can end up calling `chargeCard()`.

**Without:** grep for `app.get(`/`router.post(` and `program.command(`, then grep for callers of `chargeCard`, their callers, and so on by hand until the chains meet; any hop through an alias or a method breaks the chain.

**With:**

```ts
return await step("entry points that reach chargeCard", async () => {
  const path = "src/billing/charge.ts";
  const root = parse({ path, text: files.read(path) }).root();
  const target = root.find("async function chargeCard($$$) { $$$ }");
  // exported API comes for free; routes and CLI commands are rules
  const outside = entryPoints("typescript", { rules: [
    { files: "src/routes/**/*.ts", exports: ["default"], kind: "http" },
    { files: "src/cli/commands/*.ts", exports: ["run"], kind: "cli" },
  ] });
  // walk backwards from chargeCard through every caller
  const upstream = await crawl(callGraph("typescript").callers, target);
  const reaching = [];
  for (const [fn] of upstream) {
    for (const why of outside.get(fn) ?? []) reaching.push(`${why.kind} ${why.label} (${fn.getRoot().relativeFilename()}:${fn.range().start.line + 1})`);
  }
  return { entryPoints: outside.size, reaching };
});
```

**Output:** `{ entryPoints: 57, reaching: ["http POST src/routes/checkout.ts", "cli src/cli/commands/retry-failed.ts", "export @acme/billing#settleInvoice"] }`.

**Why:** `entryPoints` names everything the outside world calls, and crawling `callers` from the function collects every function that can reach it, so the intersection is the answer, with aliases and method calls resolved. TS/JS: semantic call graph; Python entry points come from decorator rules (`decorators: ["app.route"]`) with a thinner call graph.

**See also:** `entryPoints(lang, { rules })`, `crawl`, `callGraph(lang).callers` / `callees`, `repo.callers`.
