// `codemod/ast-edit` (experimental), over `codemod-internal:ast-edit`, which
// has no way of its own to grammars and trees.

import { host, language, textId } from "codemod-internal:engine";
import { install } from "codemod-internal:ast-edit";

type Of = Parameters<typeof textId>[0];

const made = install({
  grammar: (name) => host("grammar.data", "grammar", name),
  debug: (message) => host("debug", message),
  language: (node) => language(node as Of),
  rootId: (node) => textId(node as Of),
});

export const { code, replace, remove, insertBefore, insertAfter, ensureImport, freshName } = made;
export default { code, replace, remove, insertBefore, insertAfter, ensureImport, freshName };
