---
id: 16
title: Where an object is changed after it is created
language: JavaScript
task: understand
apis: [mutations, forEachFile, parse]
---

# Where `config` is mutated after creation (JS)

**Problem:** `const config = loadConfig()` is treated as read-only, but a bug says otherwise. Find every place that changes it or the object it holds, including through aliases and callbacks.

**Without:** `grep -n "config\." server.js` lists every read too; `const opts = config; opts.port = 0` and `Object.assign(config, overrides)` hide the writes, and a write inside a callback that runs later looks like it happens in order.

**With:**

```ts
const found = await step(forEachFile({ include: "src/server.js" }, (file) => {
  const root = parse(file).root();
  const decl = root.find({ rule: { kind: "variable_declarator", has: { field: "name", regex: "^config$" } } });
  return mutations(decl.field("name")).map((m) => ({
    line: m.node.range().start.line + 1,
    kind: m.kind,               // reassign | update | property-write | delete | method-call | escape
    name: m.name,               // the property or method: "port", "push"
    confidence: m.confidence,   // definite | likely | maybe
    viaAlias: m.viaAlias,       // through `const opts = config`
    deferred: m.deferred,       // inside a callback: runs when it is called
    text: m.node.text().slice(0, 60),
  }));
}));
return found.outputs[0];
```

**Output:** `[{ line: 31, kind: "property-write", name: "port", confidence: "definite", viaAlias: true, deferred: false, text: "opts.port = 0" }, { line: 58, kind: "escape", name: null, confidence: "maybe", deferred: true, text: "Object.assign(config, overrides)" }]`.

**Why:** `mutations` tracks the value, not the name, so writes through aliases count and reads don't, and `confidence` separates a write in the syntax from a call that might mutate. JS/TS only, and within one file; `escape` rows are where the value leaves the file's view (passed to a function).

**See also:** `mutations(node, { after })`, `dataflow(lang)`, `repo.refs`.
