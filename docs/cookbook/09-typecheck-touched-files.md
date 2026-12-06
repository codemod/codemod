---
id: 9
title: Typecheck only the files an edit touched
language: any
task: check
apis: [languageServer.diagnostics (proposed), languageServer.format, commitChanges, repo.sh, sandbox]
proposed: partly (languageServer().diagnostics)
---

# After an edit, typecheck only the touched files (any language)

**Problem:** a migration touched 12 files in a 4,000-file repo; check just those for type errors before writing.

**Without:** `tsc --noEmit` (or `mypy .`) on the whole repo takes minutes and mixes your errors with the repo's existing ones; you diff the two outputs by hand.

**With:**

```ts
// The edit, as a step that reports the files it wrote:
const migrated = await step(forEachFile({ include: "src/**/*.ts", containing: "oldCall(" }, (file) => {
  file.write(file.text.replaceAll("oldCall(", "newCall("));
  return file.path;
}));
const touched = migrated.outputs;

// Proposed API (not in 2.1 yet): diagnostics from the language's server, for these files only.
const diags = await step(languageServer("typescript").diagnostics(touched));
// → [{ path: "src/a.ts", line: 12, severity: "error", message: "Expected 2 arguments, but got 1." }]

// Today: run the checker in a throwaway copy (execute with sandbox: true, allow: ["shell"]).
const check = await repo.sh(`npx tsc --noEmit -p . 2>&1 | grep -E "^(${touched.join("|")})\\(" || true`);
await step("format", languageServer("typescript").format(touched)); // exists in 2.1: the repo's formatter on these files
return { touched: touched.length, errors: check.stdout.trim().split("\n").filter(Boolean) };
```

**Output:** `{ touched: 12, errors: ["src/a.ts(12,5): error TS2554: Expected 2 arguments, but got 1."] }`.

**Why:** the check is scoped to what you changed, so its output is about your edit. `languageServer(lang).format(paths)` ships in 2.1; `diagnostics(paths)` is the proposed next method on the same object. For Python, `repo.sh("pyright " + touched.join(" "))` or `mypy` on the same list does the job today.

**See also:** `languageServer(lang).format`, proposed `languageServer(lang).diagnostics`, `repo.sh`, execute's `sandbox: true`.
