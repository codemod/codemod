---
"codemod": patch
---

`SgRoot` and `SgNode` are now one implementation for the CLI's runtime and for Node.js and Bun, so the two hosts behave the same and give the same errors for bad arguments (for example `expected a string, got number`). In the CLI's runtime, the classes are named `SgRoot` and `SgNode`, and `references()` lists only the files and nodes it found, without gaps.
