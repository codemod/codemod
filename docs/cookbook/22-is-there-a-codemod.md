---
id: 22
title: Is there already a codemod for this
language: any
task: reuse
apis: [codemod search, api_docs, workflow codemod()]
---

# Is there already a codemod for X?

**Problem:** before writing a migration (React 18 → 19, Jest → Vitest, `moment` → `date-fns`), check whether a published, tested codemod already does it.

**Without:** search the web and npm, find three half-maintained scripts with different conventions, and read each one's source to see what it covers.

**With:**

```bash
# From a terminal: the Codemod registry, ranked by match.
npx codemod@next search "jest to vitest"
# → @codemod/jest-to-vitest  Migrates Jest tests, mocks and config to Vitest  (official)
```

```ts
// From an agent: api_docs searches the registry too (proposed), so the answer comes with how to run it.
//   api_docs({ query: "codemod for jest to vitest" })
// Then run it as a step of your own workflow, dry run first:
const result = await step(codemod("@codemod/jest-to-vitest", { params: { include: "src/**/*.test.ts" } }));
return result.output;
```

**Output:** the registry entry (name, description, whether it's official), then the codemod's own output and a diff from the dry run.

**Why:** a published codemod already handles the edge cases its authors hit, has tests, and is one step in your workflow (`codemod(name)` from `codemod/workflow`). `codemod search` ships in the CLI; registry results inside `api_docs` are **proposed**.

**See also:** `codemod(source, { params })` in `codemod/workflow`, recipe 23, recipe 25.
