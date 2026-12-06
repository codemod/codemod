
## Working on a task in this repo
These tools answer "where is it, who uses it, what does it touch" faster and more exactly than grep and reading files:
- `grep({ pattern, glob? })`: your first search. Fast, ignore-aware, `path:line: text`.
- `definition({ symbol })`: jump from a name (or `file:line`) to its declaration, following imports.
- `references({ symbol })` and `callers({ symbol })`: before you change a function, class, setting or signature, list every place that depends on it, across files and through aliases, so the fix covers all of them.
- `outline({ file })`: a file's classes, functions and methods with lines; then read only the part you need.
Answers are capped at 50 lines with `offset` for more, and say when they are single-file or partial. JS/TS and Python get semantic answers; other languages: use `grep` and `execute` with `forEachFile`.
For a question these don't cover (several conditions, a structural pattern, a multi-file edit), write it once with `execute`: each answer ends with the equivalent `execute` code to start from. Edit with your own editing tools, or with `execute` when the same change goes in many places.
