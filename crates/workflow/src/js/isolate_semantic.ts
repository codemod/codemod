// `codemod/semantic` inside steps and callbacks of TypeScript workflows, and
// the files they import: the native module, and `languageServer`, which
// only starts steps from the workflow body, so calling it here says so.
// Importing it still works, for helpers the body and callbacks share.

import * as native from "codemod/semantic";

export * from "codemod/semantic";

export function languageServer(): never {
  throw new Error(
    "languageServer() can only be called in the workflow body, not inside a step or forEachFile callback",
  );
}

export default { ...(native as { default?: object }).default, languageServer };
