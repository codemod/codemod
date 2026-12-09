/** The parts of a node `sameNode` compares. */
export interface NodeLike {
  range(): { start: { index: number }; end: { index: number } };
  kind(): string;
  getRoot(): { filename(): string };
}

/**
 * Whether two nodes are the same node. CLIs before `node.equals()` (2.1) have
 * no such method: compare the file, the range and the kind.
 */
export function sameNode(a: NodeLike, b: NodeLike): boolean {
  const withEquals = a as unknown as { equals?(other: NodeLike): boolean };
  if (typeof withEquals.equals === "function") return withEquals.equals(b);
  const at = (node: NodeLike) => {
    const { start, end } = node.range();
    return `${node.getRoot().filename()}:${start.index}-${end.index}:${node.kind()}`;
  };
  return at(a) === at(b);
}
