---
id: 1
title: Every real call of a function in a Python package
language: Python
task: find
apis: [repo.callers, symbols.references, forEachFile, parse]
---

# Every real call of `slugify` (Python package)

**Problem:** list every place the package really calls `myapp.text.slugify`, including calls through `from .text import slugify as slug`.

**Without:** `grep -rn "slugify("` misses every `slug(...)` call made through the alias, and it reports `vendor/awesome_slugify/__init__.py`, whose own `def slugify` is a different function, plus every comment and docstring that mentions the name.

**With:**

```ts
// Name the declaration you mean ("file:line:name"), so the vendored slugify is not mixed in.
const calls = await repo.callers("myapp/text.py:12:slugify");
return calls.map((c) => `${c.path}:${c.line} in ${c.caller}: ${c.text}`);

// The same with the public 2.1 API:
const found = await step(forEachFile({ include: "myapp/text.py" }, (file) => {
  const root = parse(file).root();
  const fn = root.find({ rule: { kind: "function_definition", has: { field: "name", regex: "^slugify$" } } });
  return (symbols("python").references.get(fn.field("name")) ?? [])
    .filter(({ node }) => node.parent()?.kind() === "call") // slug(...) counts: same symbol
    .map(({ node }) => `${node.getRoot().relativeFilename()}:${node.range().start.line + 1}`);
}));
return found.outputs.flat();
```

**Output:** `["myapp/views.py:40 in post_detail: slug(title)", "myapp/models.py:88 in Post.save: slugify(self.title)", …]`, with no `vendor/` rows.

**Why:** references follow the import binding, so an alias is the same symbol and a same-named function elsewhere is not. Python support is partial: imports between modules of the target resolve (through ty), but calls through `getattr`, untyped receivers or monkeypatching are not found; grep for the name once afterwards if that matters.

**See also:** `repo.callers`, `repo.refs`, `symbols(lang).references`, `forEachFile`, `parse`.
