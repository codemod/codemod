
## Lookup tools (no code needed)
Plain arguments, compact answers (`path:line: text`, 50 per page, `offset` for more), each ending with the same query written for `execute`:
- `definition({ symbol })`: where a name is declared; at a use (`symbol: "src/app.ts:42"` or `"pkg/views.py:4:Name"`), follows the import to the declaration.
- `references({ symbol })`: every use across files, through imports, aliases and re-exports; same-name locals elsewhere are not mixed in.
- `callers({ symbol })`: call sites of a function or class, with the calling function.
- `grep({ pattern, glob?, regex? })`: fast text search, skipping git-ignored files.
- `outline({ file })`: the declarations in a file with their lines, instead of reading it whole.
JS/TS and Python get semantic answers; each answer says when it is single-file or partial. Inside `execute` the same queries are `repo.def/refs/callers/grep/outline`, so you can combine them with your own code in one call.
