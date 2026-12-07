# workflow upgrade: 2.0 -> 2.1 fixtures

One directory per case. `before/` is a package as written; `codemod workflow upgrade`
runs on a copy of it. Every file in `after/` must then match exactly (files not in
`after/`, such as a workflow.ts the YAML upgrade generates, are not compared), and
every line of `todos.txt` must appear in the command's output.
`nothing.txt` marks a case the upgrade leaves alone ("Nothing to upgrade").

Run by `upgrade_2_1_fixtures` in `crates/cli/tests/workflow_e2e.rs`.

- `2.0-workflow`: a workflow.ts for 2.0 (package.json pins codemod ^2.0.3): module
  moves, `commitEdits` keeps first-wins, `semanticAnalysis` and `include: []` go, and
  TODOs for `definition()` / `references()`, a returned SgNode, a removed type, a
  list that may be empty, and the dependency.
- `2.1-workflow`: the same calls in a 2.1 package (codemod ^2.1.0): left alone.
- `1.x-transform`: a workflow.yaml package whose jssg transform calls
  `commitEdits`: converted, and the transform keeps 1.x's first-wins.
