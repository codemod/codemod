---
id: 19
title: Every place TLS verification is turned off
language: TypeScript, Python
task: security
apis: [security-facts model (proposed), forEachFile, astGrep rules]
proposed: true
---

# Every place TLS verification is off (axios, requests, Node https)

**Problem:** find every HTTP client call or agent that disables certificate checks, in JS/TS and Python, including when the flag comes from a variable.

**Without:** `grep -rn "rejectUnauthorized\|verify=False"` misses `const insecure = { rejectUnauthorized: false }` passed three lines later, `NODE_TLS_REJECT_UNAUTHORIZED=0`, `session.verify = False`, and reports the tests that disable it on purpose.

**With:**

```ts
// Proposed: library models that describe each client's TLS options, joined with dataflow.
import securityFacts from "@codemod-models/security-facts";

return await step("TLS verification off", () =>
  securityFacts.tlsVerificationDisabled({ exclude: ["**/test/**", "**/*_test.py"] }).map((f) => ({
    at: `${f.path}:${f.line}`,
    library: f.library,      // axios | node:https | undici | requests | httpx | urllib3
    how: f.how,              // "rejectUnauthorized: false via const insecure (line 12)"
  })),
);

// Today: structural rules per library, run in the engine.
const rules = [
  { id: "node-agent", language: "typescript", rule: { pattern: "rejectUnauthorized: false" } },
  { id: "node-env", language: "typescript", rule: { pattern: "process.env.NODE_TLS_REJECT_UNAUTHORIZED = $V" } },
  { id: "requests", language: "python", rule: { any: [{ pattern: "$F($$$, verify=False, $$$)" }, { pattern: "$S.verify = False" }] } },
  { id: "urllib3", language: "python", rule: { pattern: "urllib3.disable_warnings($$$)" } },
];
const result = await step(forEachFile({ include: ["**/*.{ts,js,py}"], exclude: ["**/test/**", "**/tests/**"] }, astGrep(rules, { findings: true })));
return result.findings?.records.map((r) => `${r.path} [${r.rule}]`);
```

**Output:** `["src/clients/partner.ts:12 axios via httpsAgent { rejectUnauthorized: false }", "etl/fetch.py:40 requests verify=False"]`.

**Why:** "TLS is off" is a fact about a library's options, so a model per library (which option, which value, how it reaches the call) is the precise answer, and dataflow connects a flag set in one place to the call that uses it. The `@codemod-models/security-facts` package is **proposed**; the rule-based fallback runs today and finds the literal cases.

**See also:** `forEachFile(…, astGrep(rules, { findings: true }))`, `dataflow` + `crawl` (recipe 11), recipe 20.
