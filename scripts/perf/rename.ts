import type { SgRoot } from "codemod/ast-grep";

export function rename(root: SgRoot, from: string, to: string) {
  const node = root.root();
  const edits = node
    .findAll({ rule: { pattern: `assert.${from}` } })
    .map((match) => match.replace(`assert.${to}`));
  return edits.length ? node.commitEdits(edits) : null;
}

export default function first(root: SgRoot) {
  return rename(root, "sameValue", "benchmarkSameValue");
}
