// `codemod/ast-edit` runs in the codemod engine only for now: its edits need
// the engine's `commitEdits`, which places an edit inside a copied node in
// the copy.
const message =
  "codemod/ast-edit runs in the codemod engine (`codemod workflow run`); Node.js and Bun don't have it yet";

function unavailable(): never {
  throw new Error(message);
}

export const code = unavailable;
export const builders = unavailable;
export const replace = unavailable;
export const remove = unavailable;
export const insertBefore = unavailable;
export const insertAfter = unavailable;
export const ensureImport = unavailable;
export const freshName = unavailable;
