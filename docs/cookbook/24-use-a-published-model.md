---
id: 24
title: Use a published model inside execute
language: TypeScript, Python
task: reuse
apis: [registry model packages (proposed), entryPoints, callGraph]
proposed: true
---

# Use a published model inside `execute`

**Problem:** your Express app wraps routes in its own `registerRoute(router, spec)` helper, so the call graph doesn't know those handlers are entry points. Someone already published a model for that pattern; use it in your query.

**Without:** hand-write an entry-point rule per helper (recipe 14), or read every `registerRoute` call and list the handlers yourself.

**With:**

```ts
// Proposed: importing a model package from the registry inside execute (needs allow: ["network"]).
import expressModel from "@codemod-models/express";

return await step("routes and what they reach", async () => {
  const routes = entryPoints("typescript", { rules: expressModel.entryPointRules({ helpers: ["registerRoute"] }) });
  const out = [];
  for (const [handler, why] of routes) {
    const reached = await crawl(callGraph("typescript").callees, handler);
    out.push({ route: why[0].label, handler: handler.getRoot().relativeFilename(), calls: reached.size });
  }
  return out;
});
```

**Output:** `[{ route: "POST /orders", handler: "src/routes/orders.ts", calls: 23 }, …]`.

**Why:** a model packages framework knowledge (which functions are routes, which calls cross a queue) as rules and facts that the semantic queries use, so one import extends `entryPoints`, `callGraph` and dataflow for your stack. Model packages exist as an engine concept (`dev/model-toolkit`); publishing them to the registry and importing them from `execute` are **proposed**.

**See also:** `entryPoints(lang, { rules })`, `crawl`, recipes 14, 18, 19.
