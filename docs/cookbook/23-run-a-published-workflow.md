---
id: 23
title: Run a published workflow instead of reinventing it
language: any
task: reuse
apis: [npx codemod@next, workflow codemod()]
---

# Run a published workflow (`@codemod/pqc-audit`)

**Problem:** you need a post-quantum crypto audit of the repo: every RSA/ECC use with its risk, as a report.

**Without:** write the rules yourself (recipe 20) for each language and library, decide what counts as at-risk, and format a report; then maintain it.

**With:**

```bash
# Run it on the current repo; it is read-only and writes a report.
npx codemod@next @codemod/pqc-audit --target .
```

```ts
// Or as one step of a larger workflow (the audit, then your own follow-up on its output):
const audit = await step(codemod("@codemod/pqc-audit"));
const rsa = (audit.output as { findings: { algorithm: string; path: string }[] }).findings.filter((f) => f.algorithm === "RSA");
return { total: rsa.length, files: [...new Set(rsa.map((f) => f.path))] };
```

**Output:** the audit's report (findings with algorithm, key size, file and line, and a risk level), and in the workflow version, your own summary of it.

**Why:** a published workflow is versioned, tested and shared, and `codemod(name)` makes it a step whose output your code can use. Running a registry package from inside `execute` needs network access (`allow: ["network"]`).

**See also:** `codemod(source, { params })`, recipe 20, recipe 22, recipe 25.
