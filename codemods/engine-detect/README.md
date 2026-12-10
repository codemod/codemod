# engine-detect

Codemod 2.3 runs packages without an engine marker on the latest engine. This
codemod finds the packages in a repository that rely on 2.1-only behavior and
adds `engine: "2.1"` to their `codemod.yaml`, with a comment that names why.
Packages that already name an engine are left as they are.

```bash
codemod workflow run -w codemods/engine-detect/src/workflow.ts --target path/to/repo
codemod workflow run -w codemods/engine-detect/src/workflow.ts --target path/to/repo --param lean=latest
```

It reads each package's `codemod.yaml`, its `workflow.yaml` or `workflow.ts`,
the transforms they name and the files those import (workspace packages
included), and looks for:

| Check                        | 2.1 compatibility mode               | 2.2                          | Decided from source |
| ---------------------------- | ------------------------------------ | ---------------------------- | ------------------- |
| `node.definition()`, `references()` | available                     | throws                       | yes                 |
| `codemod:metrics`            | available                            | removed                      | yes                 |
| `semanticAnalysis`, `semantic_analysis` | scopes lookups             | ignored, lookups see the workspace | no            |
| lookups with no workspace request | stay in the node's file         | see the workspace            | no                  |
| `commitEdits` with edits that can overlap | keeps the first          | throws                       | no                  |
| text written with new syntax errors | written                       | the file fails               | no                  |

Checks that can't be decided from source are findings with `certain: false`.
`lean` says how they count: `pin` (default) keeps the package on 2.1, which
costs only the newer engine's behavior when it is wrong; `latest` leaves it
unmarked, which fails its runs when it is wrong.

The workflow's output lists each package's verdict and findings.

```bash
CODEMOD_BINARY=path/to/codemod node --test "tests/**/*.test.ts"
```
