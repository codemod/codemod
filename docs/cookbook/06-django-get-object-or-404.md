---
id: 6
title: Model.objects.get to get_object_or_404 in Django views only
language: Python
task: change
apis: [forEachFile, parse, getMatch, commitEdits, file.write]
---

# `Model.objects.get(...)` → `get_object_or_404(...)` in views only (Django)

**Problem:** in view modules, replace `Model.objects.get(**lookup)` with `get_object_or_404(Model, **lookup)`, add the import, and leave calls that already handle `DoesNotExist` alone.

**Without:** `sed 's/\(\w*\)\.objects\.get(/get_object_or_404(\1, /'` also rewrites models, managers and management commands, breaks calls inside `try: … except Model.DoesNotExist`, and never adds the import.

**With:**

```ts
const result = await step(forEachFile(
  { include: ["**/views.py", "**/views/*.py"], containing: ".objects.get(" },
  (file) => {
    const root = parse(file).root();
    const calls = root.findAll({ rule: {
      pattern: "$MODEL.objects.get($$$ARGS)",
      // already handled: inside a try whose except names DoesNotExist
      not: { inside: { kind: "try_statement", has: { kind: "except_clause", regex: "DoesNotExist" }, stopBy: "end" } },
    } });
    if (!calls.length) return;
    const edits = calls.map((call) =>
      call.replace(`get_object_or_404(${call.getMatch("MODEL").text()}, ${call.getMultipleMatches("ARGS").filter((a) => a.isNamed()).map((a) => a.text()).join(", ")})`));
    let text = root.commitEdits(edits);
    if (!/^from django\.shortcuts import .*get_object_or_404/m.test(text)) text = `from django.shortcuts import get_object_or_404\n${text}`;
    file.write(text);
    return { path: file.path, replaced: calls.length };
  },
));
return result.outputs;
```

**Output:** `[{ path: "shop/views.py", replaced: 4 }, { path: "blog/views/post.py", replaced: 2 }]`, plus the diff.

**Why:** the pattern matches the call structurally (any model, any arguments), the file filter keeps it to views, and the `not inside try` rule skips calls whose `DoesNotExist` is already handled. Python: structural here, no types needed. Run your formatter (isort/ruff) afterwards to place the import.

**See also:** `forEachFile` (globs, `containing`), patterns with `$VAR` / `$$$ARGS`, `getMatch`, `commitEdits`, `file.write`.
