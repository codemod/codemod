// `codemod/ai` inside steps and callbacks, and the files they import: `ask`
// and its question builders work here; `agent` only starts a step from the
// workflow body, so calling it here says so. Importing it still works, for
// helpers the body and callbacks share.

export { ask, choice, list, number, yesNo } from "codemod-internal:ask";

export function agent(): never {
  throw new Error(
    "agent() can only be called in the workflow body, not inside a step or forEachFile callback",
  );
}
