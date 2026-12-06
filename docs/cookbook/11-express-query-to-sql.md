---
id: 11
title: Does request input reach a SQL string
language: TypeScript (Node/Express)
task: dataflow
apis: [dataflow, crawl, forEachFile, parse]
---

# Does `req.query` reach a SQL string? (Node/Express)

**Problem:** find route handlers where a value from `req.query` can end up in the SQL text of `db.query(...)`, across helper functions.

**Without:** `grep -rn "req.query"` and `grep -rn "db.query("` give two lists; connecting them means reading every handler and every helper it passes the value to, and string building (`"… WHERE id = " + id`) hides the link.

**With:**

```ts
const found = await step(forEachFile({ include: "src/routes/**/*.ts", containing: "req.query" }, async (file) => {
  const root = parse(file).root();
  const { uses, calls } = dataflow("typescript");
  const hits = [];
  for (const source of root.findAll({ rule: { pattern: "req.query" } })) {
    // forward along assignments, string building and into called functions
    const reached = await crawl([uses, calls], source);
    for (const [node] of reached) {
      // a reached node inside the first argument of some db.query(...), in any file
      const call = node.ancestors().find((a) => a.kind() === "call_expression" && /\.query$/.test(a.field("function")?.text() ?? ""));
      if (!call || !call.field("arguments").child(1)?.contains(node)) continue;
      const path = [];
      for (let n = node; n; n = reached.get(n)?.from) path.unshift(`${n.getRoot().relativeFilename()}:${n.range().start.line + 1} ${n.text().slice(0, 40)}`);
      hits.push({ sink: `${call.getRoot().relativeFilename()}:${call.range().start.line + 1}`, path });
      break;
    }
  }
  return hits.length ? hits : undefined;
}));
return found.outputs.flat();
```

**Output:** `[{ sink: "src/db/orders.ts:22", path: ["src/routes/orders.ts:9 req.query", "src/routes/orders.ts:9 status", "src/db/orders.ts:18 status", "src/db/orders.ts:22 \"… status = '\" + status"] }]`.

**Why:** `crawl` follows the value through variables, string concatenation and into helper functions, and the path shows each hop, so a reviewer can check it. TS/JS: semantic dataflow across files; a parameterized query (`db.query(sql, [status])`) is not reported because the value goes to the second argument. Python has `dataflow("python")` too, with less coverage.

**See also:** `dataflow(lang)` (`uses`, `calls`), `crawl`, `SgNode.contains`, `SgNode.ancestors`.
