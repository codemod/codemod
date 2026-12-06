---
id: 7
title: Bump actions/checkout in every GitHub Actions workflow
language: YAML
task: change
apis: [forEachFile, file.write]
---

# `actions/checkout@v2` → `@v4` in all workflows (GitHub Actions YAML)

**Problem:** every workflow and composite action that uses `actions/checkout@v2` (or `@v3`) moves to `@v4`, and you get one reviewable diff.

**Without:** `sed -i 's/checkout@v2/checkout@v4/' .github/workflows/*.yml` skips `.yaml` files and composite actions under `.github/actions/`, and also rewrites `my-org/checkout@v2` and commented-out lines.

**With:**

```ts
const result = await step(forEachFile(
  { include: [".github/workflows/*.{yml,yaml}", ".github/actions/**/action.{yml,yaml}"], containing: "actions/checkout@" },
  (file) => {
    // only `uses: actions/checkout@v2|v3`, not other owners, not comments
    const re = /^(\s*-?\s*uses:\s*["']?)actions\/checkout@v[23](["']?\s*(#.*)?)$/gm;
    const count = [...file.text.matchAll(re)].length;
    if (!count) return;
    file.write(file.text.replace(re, "$1actions/checkout@v4$2"));
    return { path: file.path, count };
  },
));
return result.outputs;
```

**Output:** `[{ path: ".github/workflows/ci.yml", count: 3 }, { path: ".github/actions/setup/action.yml", count: 1 }]`, and a dry-run diff per file.

**Why:** `execute` works on config, not only code: the same file walk, dry run and per-file diff apply to YAML, JSON or Markdown. It is a text edit anchored on the `uses:` key, which is enough here; parse the YAML only when the structure matters.

**See also:** `forEachFile` (several globs, `containing`), `file.text`, `file.write`, `repo.edit` for a one-off exact replacement.
