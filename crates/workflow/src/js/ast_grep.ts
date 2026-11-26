// The `codemod/ast-grep` module of the engine's QuickJS contexts, in the
// workflow body and in TypeScript workflows' isolates: the native module
// (`parse`, `kind`, the roots and nodes), which this module imports by its
// own name and gets as the runtime has it, and `astGrep`, the rule handler
// `forEachFile` runs on each selected file.
//
// `jssgTransform` is codemod 1.x's, and 2.0 workflows do not have it: it has
// no declaration in 2.0's `codemod/ast-grep`, and here it always throws. It
// is still exported, so 1.x code that imports it loads. A 1.x transform
// `jssgFile` or `jssgWouldChange` (`codemod/compat`, js/jssg_compat.ts) runs
// is loaded apart from workflow code, with the files it imports, and gets
// the native module itself (build.rs, `compat_entry`); its `jssgTransform`
// runs only while the adapter holds the callback's file
// (tasks/for_each_file.rs). workflow.yaml runs and `codemod jssg run` give
// transforms the native module too.

import * as native from "codemod/ast-grep";

export * from "codemod/ast-grep";
export { astGrep } from "codemod-internal:orchestrator";

/** Why `jssgTransform` throws in workflow code. */
const REMOVED =
  "jssgTransform() was removed in codemod 2.0: in a workflow, change each file from its own forEachFile callback (file.write(), file.rename()), or create files with codemod/files. It still runs inside a 1.x transform: under codemod jssg run, in a workflow.yaml js-ast-grep step, or called with jssgFile from codemod/compat";

export function jssgTransform(
  _transform: unknown,
  _path: string,
  _language: string,
): Promise<unknown> {
  throw new Error(REMOVED);
}

export default { ...(native.default as object), jssgTransform };
