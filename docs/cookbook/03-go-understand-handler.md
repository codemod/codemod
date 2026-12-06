---
id: 3
title: What a Go file does and calls, without reading all of it
language: Go
task: understand
apis: [forEachFile, parse, findAll]
---

# What `handler.go` does and calls (Go service)

**Problem:** get the shape of an 800-line `internal/api/handler.go`: its functions and methods, and what each one calls.

**Without:** reading the file top to bottom, or `grep -n "^func"`, which gives signatures but not what each function calls, so you still read every body.

**With:**

```ts
const shape = await step(forEachFile({ include: "internal/api/handler.go" }, (file) => {
  const root = parse(file).root();
  return root.findAll({ rule: { any: [{ kind: "function_declaration" }, { kind: "method_declaration" }] } }).map((fn) => ({
    name: fn.field("name").text(),
    receiver: fn.field("receiver")?.text() ?? null,   // (h *Handler) for methods
    line: fn.range().start.line + 1,
    lines: fn.range().end.line - fn.range().start.line + 1,
    calls: [...new Set(fn.findAll({ rule: { kind: "call_expression" } }).map((c) => c.field("function").text()))],
  }));
}));
return shape.outputs[0];
```

**Output:** `[{ name: "CreateOrder", receiver: "(h *Handler)", line: 42, lines: 61, calls: ["h.decode", "h.store.Insert", "h.events.Publish", "writeJSON"] }, …]`.

**Why:** one call gives the outline and each function's outgoing calls, so you read only the two functions that matter. Go: structural match only, no cross-file references yet; `calls` are the callee expressions as written (`h.store.Insert`), not resolved targets. For JS/TS and Python, `repo.outline(path)` gives the outline directly.

**See also:** `forEachFile`, `parse`, `SgNode.findAll`, `SgNode.field`, `repo.outline` (JS/TS, Python).
