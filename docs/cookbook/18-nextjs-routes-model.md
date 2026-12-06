---
id: 18
title: Next.js pages and routes, server vs client, and how each loads data
language: TypeScript (Next.js 16)
task: understand
apis: [framework model (proposed), entryPoints, forEachFile]
proposed: true
---

# Pages and routes, server vs client, data loading (Next.js 16)

**Problem:** list every page and route handler of a Next.js 16 app with its URL, whether it renders on the server or the client, and how it loads data.

**Without:** walk `app/` by hand, translate folder names (`(group)`, `[id]`, `@slot`) into URLs, grep for `"use client"`, then read each page for `fetch`, server actions or a data library.

**With:**

```ts
// Proposed: a framework model package that knows Next.js's file conventions.
import nextjs from "@codemod-models/nextjs";

return await step("Next.js routes", () =>
  nextjs.routes().map((r) => ({
    url: r.url,                       // "/shop/[slug]"
    file: r.file,                     // "app/(shop)/shop/[slug]/page.tsx"
    kind: r.kind,                     // page | layout | route-handler | server-action
    renders: r.client ? "client" : "server",
    data: r.dataSources.map((d) => d.kind), // fetch | server-action | db | none
  })),
);

// Today, without the model: the entry points by rule, plus "use client" per file.
const routes = await step(forEachFile({ include: "app/**/{page,route,layout}.{ts,tsx}" }, (file) => ({
  file: file.path,
  url: "/" + file.path.replace(/^app\//, "").replace(/\/?(page|route|layout)\.tsx?$/, "").replace(/\([^)]+\)\/?/g, ""),
  renders: /^\s*["']use client["']/.test(file.text) ? "client" : "server",
  fetches: /\bfetch\(/.test(file.text),
})));
return routes.outputs;
```

**Output:** `[{ url: "/shop/[slug]", file: "app/(shop)/shop/[slug]/page.tsx", kind: "page", renders: "server", data: ["fetch", "db"] }, …]`.

**Why:** a framework's routing lives in file names and conventions, not in calls, so a model of the framework is what turns files into routes. The `@codemod-models/nextjs` package and its `routes()` are **proposed**; the fallback below it uses only `forEachFile` and gets URLs and the client/server split right for the common cases.

**See also:** `entryPoints(lang, { rules })` (route handlers as entry points), `forEachFile`, recipe 14.
