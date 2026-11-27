// `codemod/compat` on Node.js and Bun: `jssgFile` and `jssgWouldChange`, which
// run a codemod 1.x jssg transform from a `forEachFile` callback. For migrating
// 1.x packages only; see types/compat.d.ts. The module is the engine's
// (crates/workflow/src/js/jssg_compat.ts), copied in by scripts/build.mjs, and
// the same one `codemod-internal:jssg-compat` resolves to (modules.mts).
// `jssgTransform` does not run on this host (ast-grep.mts).

export { jssgFile, jssgWouldChange } from "./jssg-compat.mts";
