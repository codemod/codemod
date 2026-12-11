# @jssg/utils

## 0.2.0

### Minor Changes

- 73f11af: The binding helpers (`importBindingOf`, `resolveDefinition`, `resolvesToFactory`, `renameReferences`) answer through `symbols(lang).definition` and `.references`, since the `definition()` and `references()` node methods are gone. On a CLI that still has the node methods they use those. `resolveDefinition` now follows an import through re-exports to the declaration, not one hop.

## 0.1.0

### Minor Changes

- 652c16d: Import types from the `codemod` package (`codemod/main`, `codemod/langs/*`) instead of `@codemod.com/jssg-types`. `codemod` is an optional peer dependency: projects that use these utils already depend on the `codemod` CLI, which brings the types.

## 0.0.11

### Patch Changes

- 484da52: Fix JavaScript import helpers so namespace imports stay visible, aliases can be targeted, nested `require()` calls are not insertion points, and type-only bindings are distinct from values. `removeImport` / `updateImport` always return a flat `Edit[]`. Type-only namespace defaults promote like type-only defaults. Destructured dynamic `{ default: alias }` can be removed by alias.

## 0.0.10

### Patch Changes

- b0a81ce: add updateImport utility function

## 0.0.9

### Patch Changes

- fe3790d: handle JavaScript dynamic imports on addImport, getImport, getAllImports, and removeImport
- 77ea4c6: Add Java helper modules for import ownership checks, import cleanup, visible declaration lookup, safe type replacement, method invocation receiver handling, and anonymous class method inspection.

## 0.0.8

### Patch Changes

- 6685a46: Add XML AST node types and XML element helpers for tag lookup, attribute reads, and indentation.

## 0.0.7

### Patch Changes

- d726755: Fix addImport formatting output by preserving comma placement and existing trailing comma style for both single-line and multiline imports.

## 0.0.6

### Patch Changes

- 0de89a6: Fix removeImport to preserve default and namespace imports after removing all specifiers

## 0.0.5

### Patch Changes

- 17ae1e3: Fix import statement placement issue

## 0.0.4

### Patch Changes

- 2b2aba2: Ability to remove side-effect-only imports

## 0.0.3

### Patch Changes

- 2f17ff4: Introduce `getAllImports` utility

## 0.0.2

### Patch Changes

- 3438f6d: Change the license to Apache-2.0
