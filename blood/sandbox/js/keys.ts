// Nodes and their keys. Across steps, a node is its `node.key()`, so wherever
// an analysis takes a node it takes the key too.

import { host, SgNode, SgRoot } from "codemod-internal:engine";

export type Key = string;
export type Root = SgRoot;
export type Node = SgNode;

const NODE = SgNode;
const ROOT = SgRoot.prototype;

export const isNode = (value: unknown): value is Node =>
  typeof value === "object" && value !== null && Object.prototype.isPrototypeOf.call(NODE, value);

export const isRoot = (value: unknown): value is Root =>
  typeof value === "object" && value !== null && Object.prototype.isPrototypeOf.call(ROOT, value);

interface Parts {
  file: string;
  start: number;
  end: number;
  kind: string;
}

/** `file:start-end:kind`; a file may have colons of its own. */
export function parseKey(key: Key): Parts | null {
  const parts = /^(.*):(\d+)-(\d+):([^:]*)$/s.exec(key);
  return parts && { file: parts[1], start: +parts[2], end: +parts[3], kind: parts[4] };
}

const notKey = (key: Key, what: string) =>
  new TypeError(`${what}: "${key}" is not a node or a node.key() (file:start-end:kind)`);

export function keyOf(node: unknown, what: string): Key {
  if (typeof node === "string") {
    if (!parseKey(node)) throw notKey(node, what);
    return node;
  }
  return expected(node, what).key();
}

function expected(value: unknown, what: string): Node {
  if (isNode(value)) return value;
  throw new TypeError(
    `${what}: expected an SgNode. For a flow step or an edge, pass its \`.node\`.`,
  );
}

/** A node, or the one that a key names in this step's files. */
export function asNode(value: unknown, what: string): Node {
  return typeof value === "string" ? new Nodes().resolve(value, what) : expected(value, what);
}

/** Turns keys back into nodes, parsing each file once. */
export class Nodes {
  readonly #roots = new Map<string, Root | null>();

  resolve(key: Key, what: string): Node {
    const parts = parseKey(key);
    if (!parts) throw notKey(key, what);
    let root = this.#roots.get(parts.file);
    if (root === undefined) {
      // A key names a file of the target: another is never read.
      if (!host("semantic.inside", parts.file)) {
        throw new TypeError(`${what}: no node for "${key}": the file is outside the target`);
      }
      root = host("semantic.open", parts.file) as Root | null;
      this.#roots.set(parts.file, root);
    }
    const node =
      root && (host("semantic.at", root, parts.start, parts.end, parts.kind) as Node | null);
    if (node) return node;
    const why = root
      ? "the file changed after the step that made the key"
      : "the file can't be read";
    throw new TypeError(`${what}: no node for "${key}" in this step's files: ${why}`);
  }

  /** A node as it is, or the one a key names; null for something else. */
  node(value: unknown, what: string): Node | null {
    if (typeof value === "string") return this.resolve(value, what);
    return isNode(value) ? value : null;
  }
}
