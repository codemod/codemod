// `codemod/semantic` inside steps and callbacks of TypeScript workflows, and
// the files they import: the native module, and `languageServer` and
// `apiDiff`, which only start steps from the workflow body, so calling them
// here says so. Importing them still works, for helpers the body and
// callbacks share.

import * as native from "codemod/semantic";

export * from "codemod/semantic";

export function languageServer(): never {
  throw new Error(
    "languageServer() can only be called in the workflow body, not inside a step or forEachFile callback",
  );
}

export function apiDiff(): never {
  throw new Error(
    "apiDiff() can only be called in the workflow body, not inside a step or forEachFile callback",
  );
}

export function timeline(): never {
  throw new Error(
    "timeline() can only be called in the workflow body, not inside a step or forEachFile callback",
  );
}

export default { ...(native as { default?: object }).default, languageServer, apiDiff, timeline };
