---
id: 4
title: Which Spring endpoints exist and which service each one calls
language: Java
task: understand
apis: [forEachFile, parse, findAll, reducer]
---

# Endpoints and the service each one hits (Java/Spring)

**Problem:** list every HTTP endpoint (method, path) and the service methods its handler calls.

**Without:** `grep -rn "@GetMapping\|@PostMapping"` gives annotation lines without the class-level `@RequestMapping("/api/orders")` prefix, without the handler body, and without which injected `*Service` it calls; you open every controller.

**With:**

```ts
const { reduced } = await step(forEachFile(
  { include: "src/main/java/**/*Controller.java", containing: "Mapping" },
  (file) => {
    const root = parse(file).root();
    const cls = root.find({ rule: { kind: "class_declaration" } });
    // @RequestMapping("/api/orders") on the class is the prefix
    const prefix = cls?.find({ rule: { kind: "annotation", has: { field: "name", regex: "^RequestMapping$" } } })
      ?.field("arguments")?.text().match(/"([^"]*)"/)?.[1] ?? "";
    return root.findAll({ rule: {
      kind: "method_declaration",
      has: { kind: "modifiers", has: { kind: "annotation", has: { field: "name", regex: "^(Get|Post|Put|Patch|Delete)Mapping$" } } },
    } }).map((m) => {
      const ann = m.find({ rule: { kind: "annotation", has: { field: "name", regex: "Mapping$" } } });
      return {
        endpoint: `${ann.field("name").text().replace("Mapping", "").toUpperCase()} ${prefix}${ann.field("arguments")?.text().match(/"([^"]*)"/)?.[1] ?? ""}`,
        handler: `${cls.field("name").text()}.${m.field("name").text()}:${m.range().start.line + 1}`,
        // calls on fields whose name ends in Service: orderService.place(...)
        services: [...new Set(m.findAll({ rule: { kind: "method_invocation", has: { field: "object", regex: "Service$" } } })
          .map((c) => `${c.field("object").text()}.${c.field("name").text()}`))],
      };
    });
  },
  (all, rows) => [...all, ...rows],
  [] as { endpoint: string; handler: string; services: string[] }[],
));
return reduced;
```

**Output:** `[{ endpoint: "POST /api/orders", handler: "OrderController.create:37", services: ["orderService.place", "auditService.record"] }, …]`.

**Why:** annotations, the class prefix and the handler body are read together per controller, so the table comes out in one call. Java: structural match only, no cross-file references yet; a service reached through a local variable or a helper method is not listed.

**See also:** `forEachFile` (reducer), `parse`, `SgNode.find` / `findAll` with `kind` and `has` rules.
