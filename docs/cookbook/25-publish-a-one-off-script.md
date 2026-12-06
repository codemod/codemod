---
id: 25
title: Turn a one-off execute script into a published workflow
language: any
task: reuse
apis: [execute emitWorkflow, codemod init, codemod publish]
---

# Turn a one-off `execute` script into a published workflow

**Problem:** the migration you just ran through `execute` worked; the other 14 repos need it too.

**Without:** paste the code into a gist and tell everyone to adapt it; each copy drifts, and nobody knows which version ran where.

**With:**

```ts
// 1. Ask execute for the workflow file it generated from your code.
//    execute({ target, code, emitWorkflow: true })  → result.workflow_ts
```

```bash
# 2. Make a package around it and drop the file in.
npx codemod@next init my-migration          # scaffolds codemod.yaml, workflow.ts and tests/
cp workflow.ts my-migration/workflow.ts      # the emitted file; `repo.*` helpers are inlined in it
# 3. Add an input/expected fixture under tests/ and run them.
cd my-migration && npx codemod@next workflow run -w workflow.ts --target ../some-repo --dry-run
# 4. Publish to the registry (needs `codemod login`).
npx codemod@next publish
# Everyone else:
npx codemod@next @your-scope/my-migration --target .
```

**Output:** a versioned package on the registry that anyone can run, or use as a step with `codemod("@your-scope/my-migration")`.

**Why:** an `execute` call is already a workflow body, so the same code becomes a package with tests, a version and a name. The emitted file includes the `repo.*` helpers inline; replace them with runtime APIs as those ship.

**See also:** `execute({ emitWorkflow: true })`, `codemod init`, `codemod publish`, `codemod(source)`, recipe 22.
