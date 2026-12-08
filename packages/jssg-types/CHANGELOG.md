# @codemod.com/jssg-types

## 1.7.0

### Minor Changes

- 652c16d: Mirrors `codemod:ai`, the experimental AI module of workflows: `agent` (no longer on `codemod:workflow`), and `ask` with its question builders `yesNo`, `choice`, `number` and `list`. `codemod:workflow` no longer declares `installSkill`: skill packages keep the `install-skill` step of workflow.yaml.
- 652c16d: Mirrors `codemod/compat` as `@codemod.com/jssg-types/compat`: `jssgFile` and `jssgWouldChange`, which upgraded workflows use to run codemod 1.x jssg transforms. The `codemod` package declares 1.x's `jssgTransform` only in `codemod/compat` now; this package keeps declaring it on `codemod:ast-grep` for existing transforms.
- 652c16d: The type declarations now ship with the `codemod` package, the CLI itself (`npm install codemod`, then `"types": ["codemod"]`, or import from `codemod/main` and `codemod/langs/*`), so they are versioned with the CLI. This package mirrors them, so existing imports keep working.

  New in the declarations: types for authoring `workflow.ts`: `step` (including async function steps), `forEachFile` (async callbacks, optional selector, `concurrency`, `metrics` in the result), the tasks (`jssg`, `shell`, `shard`, `astGrep`, `codemod`, `approval`, `branch`, `commit`, `pullRequest`) and `WorkflowContext`. Step results are typed and read-only, and values that are not JSON (a `Set`, a `Map`, a `Date`, a function) are type errors where a step result or callback return value must be JSON.

  `parse` in `codemod/ast-grep` also accepts a file (`parse(file)`, `parse(file, { language })`) and text with options (`parse(text, { language })`), next to the existing `parse(lang, text)`. `MetricAtom` is now declared correctly inside the `codemod/metrics` module.

## 1.6.3

### Patch Changes

- 2c17368: Add types for the engine-owned `codemod:llm` runtime module.

## 1.6.2

### Patch Changes

- 2e5eade: Add TOML language node types and `codemod:ast-grep/langs/toml` module declarations.

## 1.6.1

### Patch Changes

- 6685a46: Add XML AST node types and XML element helpers for tag lookup, attribute reads, and indentation.

## 1.6.0

### Minor Changes

- 41218f1: Add relativeFilename to SgRoot

## 1.5.2

### Patch Changes

- 19a39ca: Rename Transform type to Codemod

## 1.5.1

### Patch Changes

- 85fce65: Add dry run to TransformOptions

## 1.5.0

### Minor Changes

- 2e21a93: codemod:workflow types

## 1.4.1

### Patch Changes

- 2ae0c3e: Improve types using references instead of hacky imports

## 1.4.0

### Minor Changes

- ceaa003: feat: new jssgTransform type and SgRoot.rename() API

## 1.3.2

### Patch Changes

- 693d420: Add metrics types to jssg-types

## 1.3.1

### Patch Changes

- f3810c3: Add metrics API types to jssg-types

## 1.0.7

### Patch Changes

- be28e51: feat: add parse and parseAsync to jssg-types

## 1.0.6

### Patch Changes

- 76d1179: Add JSON to jssg-types

## 1.0.5

### Patch Changes

- b70e102: Add YAML grammar

## 1.0.4

### Patch Changes

- a5293bb: Export all types from ast-grep napi types

## 1.0.3

### Patch Changes

- f5750be: Fix jssg-types included files in npm package

## 1.0.2

### Patch Changes

- d19d714: Fix jssg types module resolution

## 1.0.1

### Patch Changes

- 331a085: Initial release
