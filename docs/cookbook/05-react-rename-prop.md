---
id: 5
title: Rename a prop on one React component only
language: TypeScript (TSX)
task: change
apis: [symbols.references, parse, files.read, commitChanges, step]
---

# Rename the prop `kind` → `variant` on `<Button>` only (React TSX)

**Problem:** `<Button kind="primary">` becomes `<Button variant="primary">` everywhere, including where `Button` is imported under another name, and nothing else changes.

**Without:** `sed -i 's/kind=/variant=/'` rewrites `<Badge kind=…>`, `<Toast kind=…>` and every other `kind` prop, and misses `<PrimaryButton kind=…>` where `Button` was imported `as PrimaryButton`.

**With:**

```ts
// Dry run first: read the diff, then run again with apply: true.
return await step("Button: kind -> variant", () => {
  const path = "src/components/Button.tsx";
  const root = parse({ path, text: files.read(path) }).root();
  const button = root.find("function Button($$$) { $$$ }").field("name"); // no `export` in the pattern
  const edits = [];
  for (const { node } of symbols("typescript").references.get(button) ?? []) {
    const el = node.parent(); // <Button …> or <Button …/>; also <PrimaryButton …> through an alias
    if (!/^jsx_(opening|self_closing)_element$/.test(el?.kind() ?? "")) continue;
    for (const attr of el.findAll({ rule: { kind: "jsx_attribute", has: { kind: "property_identifier", regex: "^kind$" } } }))
      edits.push(attr.child(0).replace("variant"));
  }
  // the component's own side: `kind` in its props type and in its destructuring
  for (const n of root.findAll({ rule: { any: [
    { kind: "property_signature", has: { field: "name", regex: "^kind$" } },
    { kind: "shorthand_property_identifier_pattern", regex: "^kind$" },
  ] } }))
    edits.push((n.field?.("name") ?? n).replace("variant"));
  commitChanges(edits);
  return { edited: edits.length };
});
```

**Output:** `{ edited: 14 }` and one diff per changed file; `<Badge kind>` and other components are untouched.

**Why:** the JSX elements come from the references of `Button`'s declaration, so aliases are included and other components are not. TS/JS: full semantic references (imports, aliases, re-exports, barrels). Spread props (`<Button {...props}>`) can still carry `kind`: grep for `kind:` near `Button` callers once afterwards.

**See also:** `symbols(lang).references`, `parse`, `files.read`, `SgNode.replace`, `commitChanges`, `repo.refs`.
