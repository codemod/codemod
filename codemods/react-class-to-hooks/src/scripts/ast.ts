import type { SgNode } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";

export type Node = SgNode<TSX>;

export interface Change {
  rule: string;
  line: number;
  /** Why it was left for a person to finish. */
  skipped?: string;
  /** Converted, but worth a look: what to check. */
  check?: string;
}

export const named = (node: Node | null | undefined): Node[] =>
  node ? node.children().filter((c) => c.isNamed() && c.kind() !== "comment") : [];

export const line = (node: Node): number => node.range().start.line + 1;

export const unquote = (node: Node | null | undefined): string | null =>
  node && node.kind() === "string" ? node.text().slice(1, -1) : null;

/** Nodes that give `this` and `arguments` a meaning of their own. */
const OWN_THIS = new Set([
  "function_expression",
  "function_declaration",
  "generator_function",
  "generator_function_declaration",
  "method_definition",
  "class",
  "class_declaration",
]);

/** Nodes that start a function whose body runs later than the code around it. */
export const FUNCTIONS = new Set([...OWN_THIS, "arrow_function"]);

/** Whether `node` sees the same `this` as `scope`: no non-arrow function or class in between. */
export function sameThis(node: Node, scope: Node): boolean {
  for (const a of node.ancestors()) {
    if (a.id() === scope.id()) return true;
    if (OWN_THIS.has(a.kind())) return false;
  }
  return false;
}

/** Whether `node` sits in a function nested in `scope`, so it runs later than `scope`'s own code. */
export function deferred(node: Node, scope: Node): boolean {
  for (const a of node.ancestors()) {
    if (a.id() === scope.id()) return false;
    if (FUNCTIONS.has(a.kind())) return true;
  }
  return false;
}

/** The whitespace that starts the line `node` starts on. */
export const indentOf = (node: Node): string => {
  const lineText = node.getRoot().root().text().split("\n")[node.range().start.line] ?? "";
  return lineText.match(/^[ \t]*/)?.[0] ?? "";
};

/** Remove `unit` from the start of every line that has it. */
export const dedent = (text: string, unit: string): string =>
  text
    .split("\n")
    .map((l) => (unit && l.startsWith(unit) ? l.slice(unit.length) : l))
    .join("\n");

/** Add `unit` to the start of every line that isn't empty. */
export const indent = (text: string, unit: string): string => text.replace(/^(?=[^\n])/gm, unit);

export const PRIMITIVE = new Set([
  "string",
  "number",
  "true",
  "false",
  "null",
  "undefined",
  "regex",
]);

/** A value whose identity doesn't matter: the same on every evaluation. */
export function isPrimitive(node: Node): boolean {
  const kind = node.kind();
  if (PRIMITIVE.has(kind)) return true;
  if (kind === "identifier" && node.text() === "undefined") return true;
  if (kind === "template_string") return !node.find({ rule: { kind: "template_substitution" } });
  if (kind === "unary_expression") {
    const arg = node.field("argument");
    return !!arg && arg.kind() === "number";
  }
  return false;
}

/** Identifiers a value refers to (not property names). */
export const IDENTIFIER_KINDS = [
  "identifier",
  "shorthand_property_identifier",
  "shorthand_property_identifier_pattern",
] as const;

const JSX_TAGS = new Set([
  "jsx_opening_element",
  "jsx_closing_element",
  "jsx_self_closing_element",
]);

/** `<div>` names an element, not a variable. */
const intrinsicTag = (node: Node): boolean =>
  JSX_TAGS.has(node.parent()?.kind() ?? "") && /^[a-z]/.test(node.text());

export function identifiers(node: Node): Node[] {
  const own = (IDENTIFIER_KINDS as readonly string[]).includes(node.kind()) ? [node] : [];
  return [
    ...own,
    ...node.findAll({ rule: { any: IDENTIFIER_KINDS.map((kind) => ({ kind })) } }),
  ].filter((n) => !intrinsicTag(n));
}

/** A modifier keyword (`static`, `async`, `get`, `*`) before a class member's name. */
export function hasModifier(member: Node, word: string): boolean {
  const name = member.field("name") ?? member.field("property");
  const end = name ? name.range().start.index : member.range().end.index;
  return member
    .children()
    .some((c) => c.range().start.index < end && !c.isNamed() && c.text() === word);
}

/** `this.<name>` with `this` as the object. */
export function thisMember(node: Node | null | undefined): string | null {
  if (!node || node.kind() !== "member_expression") return null;
  const object = node.field("object");
  const property = node.field("property");
  if (object?.kind() !== "this" || property?.kind() !== "property_identifier") return null;
  return property.text();
}

/** Comments directly before `node`, with no other node between. */
export function leadingComments(node: Node): Node[] {
  const comments: Node[] = [];
  let prev = node.prev();
  while (prev && prev.kind() === "comment") {
    comments.unshift(prev);
    prev = prev.prev();
  }
  // A comment on the same line as the previous member belongs to that member.
  if (comments.length && prev && comments[0]!.range().start.line === prev.range().end.line)
    comments.shift();
  return comments;
}

/** Nodes of a kind that only some of the grammars have (`type_identifier`, `jsx_attribute`). */
export function findKind(node: Node, kind: string): Node[] {
  try {
    return node.findAll({ rule: { kind } } as never);
  } catch {
    return [];
  }
}
