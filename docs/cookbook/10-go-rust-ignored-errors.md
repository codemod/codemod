---
id: 10
title: Ignored errors in Go and unwrap() in Rust, outside tests
language: Go, Rust
task: structural
apis: [forEachFile, astGrep rules, findings]
---

# Ignored `err` (Go) and `.unwrap()` (Rust) outside tests

**Problem:** find `x, _ := call()` and `_ = call()` in Go, and `.unwrap()` in Rust, skipping test code.

**Without:** `grep -rn ", _ :="` also hits `for _, v := range` and map lookups (`v, _ := m[k]`), misses `_ = f.Close()`, and can't tell a `#[cfg(test)] mod tests` block from production Rust.

**With:**

```ts
const rules = [
  { id: "go-ignored-err", language: "go", rule: { any: [
      { pattern: "$X, _ := $CALL($$$)" },   // a call's error dropped; not range, not map index
      { pattern: "_ = $CALL($$$)" },
  ] } },
  { id: "rust-unwrap", language: "rust", rule: {
      pattern: "$E.unwrap()",
      not: { inside: { kind: "mod_item", has: { field: "name", regex: "^tests?$" }, stopBy: "end" } },
  } },
];
const result = await step(forEachFile(
  { include: ["**/*.go", "**/*.rs"], exclude: ["**/*_test.go", "**/tests/**", "**/vendor/**"] },
  astGrep(rules, { findings: true }),
));
return { byRule: result.matchesByRule, sample: result.findings?.records.slice(0, 20).map((r) => `${r.path} [${r.rule}]`) };
```

**Output:** `{ byRule: { "go-ignored-err": { matched: 17 }, "rust-unwrap": { matched: 42 } }, sample: ["cmd/server/main.go [go-ignored-err]", …] }`.

**Why:** patterns match the syntax, so `for _, v := range` and `v, _ := m[k]` (no call) don't match, and the rules run in the engine with no JavaScript per file, which is fast on big repos. Go and Rust: structural only, no cross-file references or types yet.

**See also:** `forEachFile(selector, astGrep(rules, { findings: true }))`, ast-grep rules (`pattern`, `not`, `inside`), `repo.astSearch`.
