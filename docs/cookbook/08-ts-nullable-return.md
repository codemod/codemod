---
id: 8
title: What breaks if a function can return null
language: TypeScript
task: check
apis: [callGraph.callers, dataflow.uses, types.typeOf, languageServer.diagnostics (proposed)]
proposed: partly (languageServer().diagnostics)
---

# What breaks if `getUser()` can return `null` (TS backend)

**Problem:** before changing `getUser(id): Promise<User>` to `Promise<User | null>`, find every caller that uses the result without a null check.

**Without:** `grep -rn "getUser("` lists call sites, then you open each one to see what happens to the result two lines later; calls through `import { getUser as fetchUser }` and wrappers are missed.

**With:**

```ts
return await step("getUser callers that dereference the result", () => {
  const path = "src/users/repo.ts";
  const root = parse({ path, text: files.read(path) }).root();
  const fn = root.find("async function getUser($$$) { $$$ }").field("name");
  const { uses } = dataflow("typescript");
  const risky = [];
  for (const { node: caller, site } of callGraph("typescript").callers.get(fn) ?? []) {
    // where the call's value goes, one hop: `const u = await getUser(id)` → u's uses
    const value = site.parent()?.kind() === "await_expression" ? site.parent() : site;
    for (const { node: use } of uses.get(value) ?? []) {
      const parent = use.parent();
      const deref = parent?.kind() === "member_expression" && !parent.text().includes("?.");
      if (deref) risky.push(`${use.getRoot().relativeFilename()}:${use.range().start.line + 1} in ${caller.field("name")?.text() ?? "?"}: ${parent.text()}`);
    }
  }
  return risky;
});
// Then, after the edit, check only the touched files:
// await step(languageServer("typescript").diagnostics(touchedFiles))   // proposed API (not in 2.1 yet)
// today: execute with sandbox: true, allow: ["shell"] and repo.sh("npx tsc --noEmit -p .")
```

**Output:** `["src/routes/me.ts:14 in meHandler: user.email", "src/jobs/digest.ts:31 in sendDigest: u.prefs", …]`.

**Why:** the call graph gives the real callers (aliases included) and one dataflow hop follows the returned value into the variable that holds it, so only dereferences without `?.` are listed. TS/JS: semantic call graph and dataflow; `types("typescript").typeOf` can confirm a variable's type when the name alone isn't enough.

**See also:** `callGraph(lang).callers`, `dataflow(lang).uses`, `types(lang).typeOf`, `repo.callers`, `languageServer` (proposed `diagnostics`).
