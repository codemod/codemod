---
id: 13
title: Promises nobody awaits
language: TypeScript
task: check
apis: [types.typeOf, forEachFile, parse]
---

# Promises nobody awaits (TS)

**Problem:** find calls whose result is a `Promise` but which stand alone as a statement: not awaited, returned, assigned, `.then`-ed or passed on.

**Without:** `grep -rn "save(\|send("` and guessing which functions are async; the lint rule (`no-floating-promises`) needs a typed ESLint setup the repo may not have.

**With:**

```ts
const found = await step(forEachFile({ include: "src/**/*.{ts,tsx}", exclude: "**/*.test.ts" }, (file) => {
  const root = parse(file).root();
  const { typeOf } = types("typescript"); // the TypeScript checker's type of an expression
  const floating = root
    .findAll({ rule: { kind: "expression_statement", has: { kind: "call_expression", stopBy: "neighbor" } } })
    .map((stmt) => stmt.child(0))
    .filter((call) => /^Promise</.test(typeOf.get(call) ?? "")); // unknown types are skipped, not guessed
  return floating.length
    ? floating.map((call) => `${file.path}:${call.range().start.line + 1} ${call.text().slice(0, 60)}`)
    : undefined;
}));
return found.outputs.flat();
```

**Output:** `["src/jobs/sync.ts:41 repo.save(user)", "src/http/cache.ts:12 redis.del(key)"]`.

**Why:** the structural rule finds bare call statements and the checker decides which ones return a promise, so plain `log(x)` calls drop out. TS/JS: types come from the TypeScript checker; a call whose type the checker can't work out is left out rather than reported. `void promise` and `.catch(...)` statements don't match the rule, on purpose.

**See also:** `types(lang).typeOf`, `forEachFile` (`exclude`), `kind` + `has` rules.
