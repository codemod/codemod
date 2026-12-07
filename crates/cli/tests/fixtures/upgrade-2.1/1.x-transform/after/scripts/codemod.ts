import type { SgRoot } from "codemod:ast-grep";
import type TS from "codemod:ast-grep/langs/typescript";

export default function transform(root: SgRoot<TS>) {
  const node = root.root();
  const edits = node.findAll({ rule: { pattern: "var $A = $B" } }).map((n) => n.replace("let"));
  return edits.length > 0 ? node.commitEdits(edits, { overlaps: "first-wins" }) : null;
}
