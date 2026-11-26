// The `codemod/ast-grep` module of the engine's QuickJS contexts, in the
// workflow body and in TypeScript workflows' isolates: the native module
// (`parse`, `kind`, the roots and nodes), which this module imports by its
// own name and gets as the runtime has it, and `astGrep`, the rule handler
// `forEachFile` runs on each selected file.
//
// `jssgTransform` is codemod 1.x's, and 2.0 workflows do not have it: it has
// no declaration in 2.0's `codemod/ast-grep`. It is still exported, so a 1.x
// transform that imports it loads, but it only runs while `jssgFile` or
// `jssgWouldChange` (`codemod/compat`, js/jssg_compat.ts) runs such a
// transform. Anywhere else it throws. workflow.yaml runs and
// `codemod jssg run` give transforms the native module itself.

import * as native from "codemod/ast-grep";

export * from "codemod/ast-grep";
export { astGrep } from "codemod-internal:orchestrator";

/** Set by js/jssg_compat.ts while it runs a 1.x transform. */
const LEGACY = Symbol.for("codemod.jssgCompat.running");

/** Why `jssgTransform` throws outside a 1.x transform. */
const REMOVED =
  "jssgTransform() was removed in codemod 2.0: in a workflow, change each file from its own forEachFile callback (file.write(), file.rename()), or create files with codemod/files. It still runs inside a 1.x transform: under codemod jssg run, in a workflow.yaml js-ast-grep step, or called with jssgFile from codemod/compat";

type NativeTransform = (transform: unknown, path: string, language: string) => Promise<unknown>;

export function jssgTransform(
  transform: unknown,
  path: string,
  language: string,
): Promise<unknown> {
  const running = (globalThis as Record<symbol, number | undefined>)[LEGACY] ?? 0;
  const run = (native as unknown as { jssgTransform?: NativeTransform }).jssgTransform;
  if (running <= 0 || run === undefined) throw new Error(REMOVED);
  return run(transform, path, language);
}

export default { ...(native.default as object), jssgTransform };
