
## One-line helpers (inside `execute`)
Thin wrappers over `forEachFile` and `symbols`, one step each; await them at the top level. Rows are `{ path, line, text, … }`.
```ts
return await repo.grep("csrf_token", { glob: "**/*.py" });   // text (regex: true for a regular expression); ignore-aware
return await repo.def("CsrfViewMiddleware");                  // where a name is declared (JS/TS, Python)
return await repo.refs("CsrfViewMiddleware");                 // every reference across files, through imports and aliases
return await repo.callers("constant_time_compare");           // call sites, with the calling function
return await repo.outline("django/middleware/csrf.py");       // declarations in a file, with lines
```
A name or a position: `repo.def("src/app.ts:42")`, `repo.refs("pkg/views.py:4:CsrfViewMiddleware")` (`file:line[:col|:name]`). The array's `.meta` says what was searched and when an answer is single-file or partial. Several in one call: `const [d, r] = await Promise.all([repo.def("X"), repo.refs("X")])`. Also `repo.read(path, { offset, limit })`, `repo.list(glob)`, `repo.astSearch(pattern)`, `repo.edit(path, old, new)`, `repo.write`, `repo.sh(cmd)` (sandbox/apply + `allow: ["shell"]`), `repo.git.status()`, `repo.git.diff()`.
