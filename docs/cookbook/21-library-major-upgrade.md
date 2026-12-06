---
id: 21
title: Which of my calls change in a library's next major
language: TypeScript, Python
task: migrate
apis: [dependencies().installed, semver.major, library API-diff model (proposed), symbols.imports]
proposed: true
---

# A library v4 → v5: which of my calls change

**Problem:** the repo is on `zod` 3 (or `pydantic` 1); before upgrading to the next major, list the call sites of the APIs that change or go away.

**Without:** read the changelog and migration guide, then grep for each renamed or removed method; methods called on values (`schema.nonempty()`) are impossible to grep reliably, and you don't know which installed version each workspace package actually has.

**With:**

```ts
const plan = await step("zod: what changes in the next major", async () => {
  const deps = dependencies();
  const installed = deps.installed("zod");                 // ["3.23.8"]: real, from the lockfile
  const from = semver.major(installed.at(-1));             // 3
  // Proposed: the library's model ships the API diff between majors.
  const { default: zod } = await import("@codemod-models/zod");
  const diff = zod.apiDiff({ from, to: from + 1 });        // [{ api: "ZodString.nonempty", change: "removed", use: "min(1)" }, …]
  const changed = new Set(diff.map((d) => d.api));
  return { from, changed: [...changed] };
});
// Then find the uses: calls whose receiver the checker types as one of the changed APIs.
const uses = await step(forEachFile({ include: "src/**/*.ts", containing: "zod" }, (file) => {
  const root = parse(file).root();
  const { typeOf } = types("typescript");
  return root.findAll({ rule: { pattern: "$OBJ.$METHOD($$$)" } })
    .filter((call) => plan.changed.includes(`${(typeOf.get(call.getMatch("OBJ")) ?? "").replace(/<.*/, "")}.${call.getMatch("METHOD").text()}`))
    .map((call) => `${file.path}:${call.range().start.line + 1} ${call.text().slice(0, 60)}`);
}));
return { ...plan, uses: uses.outputs.flat() };
```

**Output:** `{ from: 3, changed: ["ZodString.nonempty", "ZodObject.strict"], uses: ["src/forms/signup.ts:18 email.nonempty()", …] }`.

**Why:** the installed version comes from the lockfile, the list of changes comes from the library's model, and types connect method calls on values to the API that changed. `dependencies()` and `semver` ship in 2.1; the library API-diff model and importing a model package from `execute` are **proposed**.

**See also:** `dependencies().installed`, `semver.major`, `types(lang).typeOf`, recipe 22 (an upgrade codemod may already exist).
