---
"@codemod.com/jssg-types": minor
---

Mirrors `codemod/compat` as `@codemod.com/jssg-types/compat`: `jssgFile` and `jssgWouldChange`, which upgraded workflows use to run codemod 1.x jssg transforms. The `codemod` package declares 1.x's `jssgTransform` only in `codemod/compat` now; this package keeps declaring it on `codemod:ast-grep` for existing transforms.
