import type { SgNode } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";

export type Node = SgNode<TSX>;

/** The clients this codemod moves to v3. */
export type Kind = "s3" | "dynamodb" | "doc";

/** What a v2 name or expression stands for. */
export type Ref =
  | { t: "sdk" }
  | { t: "service"; name: string }
  | { t: "doc" }
  | { t: "converter" }
  | { t: "config" };

/** A statement or declarator that brings a v2 name into the file. */
export interface V2Binding {
  local: string;
  ref: Ref;
  /** The import statement, or the variable declarator of a `require`. */
  node: Node;
  /** `alias` is a declarator that destructures or renames another v2 name. */
  style: "esm" | "cjs" | "alias";
}

const SOURCES: Record<string, Ref> = {
  "aws-sdk": { t: "sdk" },
  "aws-sdk/global": { t: "sdk" },
  "aws-sdk/clients/s3": { t: "service", name: "S3" },
  "aws-sdk/clients/dynamodb": { t: "service", name: "DynamoDB" },
};

export const namedChildren = (node: Node | null | undefined): Node[] =>
  node ? node.children().filter((c) => c.isNamed() && c.kind() !== "comment") : [];

export const unquote = (node: Node | null | undefined): string | null =>
  node && (node.kind() === "string" || node.kind() === "template_string")
    ? node.text().slice(1, -1)
    : null;

export function member(ref: Ref | null, name: string): Ref | null {
  if (!ref) return null;
  if (ref.t === "sdk") {
    if (name === "config") return { t: "config" };
    return /^[A-Z]/.test(name) ? { t: "service", name } : null;
  }
  if (ref.t === "service" && ref.name === "DynamoDB") {
    if (name === "DocumentClient") return { t: "doc" };
    if (name === "Converter") return { t: "converter" };
  }
  return null;
}

export function kindOf(ref: Ref | null): Kind | null {
  if (ref?.t === "doc") return "doc";
  if (ref?.t !== "service") return null;
  if (ref.name === "S3") return "s3";
  if (ref.name === "DynamoDB") return "dynamodb";
  return null;
}

export function requireSource(node: Node | null | undefined): string | null {
  if (node?.kind() !== "call_expression") return null;
  if (node.field("function")?.text() !== "require") return null;
  const args = namedChildren(node.field("arguments"));
  return args.length === 1 ? unquote(args[0]) : null;
}

/** The v2 names bound at the top of the file: imports, requires and destructuring of them. */
export function v2Bindings(root: Node): { names: Map<string, Ref>; bindings: V2Binding[] } {
  const names = new Map<string, Ref>();
  const bindings: V2Binding[] = [];
  const bind = (local: string, ref: Ref | null, node: Node, style: V2Binding["style"]) => {
    if (!ref) return;
    names.set(local, ref);
    bindings.push({ local, ref, node, style });
  };

  for (const statement of root.children()) {
    if (statement.kind() === "import_statement") {
      const source = unquote(statement.field("source"));
      const require = statement.children().find((c) => c.kind() === "import_require_clause");
      if (require) {
        const ref = SOURCES[unquote(require.field("source")) ?? ""];
        const local = require.children().find((c) => c.kind() === "identifier");
        if (ref && local) bind(local.text(), ref, statement, "esm");
        continue;
      }
      const ref = source ? SOURCES[source] : undefined;
      if (!ref) continue;
      const clause = statement.children().find((c) => c.kind() === "import_clause");
      for (const part of namedChildren(clause)) {
        if (part.kind() === "identifier") bind(part.text(), ref, statement, "esm");
        else if (part.kind() === "namespace_import") {
          const local = part.children().find((c) => c.kind() === "identifier");
          if (local) bind(local.text(), ref, statement, "esm");
        } else if (part.kind() === "named_imports") {
          for (const spec of part.children().filter((c) => c.kind() === "import_specifier")) {
            const imported = spec.field("name")!.text();
            const local = spec.field("alias")?.text() ?? imported;
            bind(local, member(ref, imported), statement, "esm");
          }
        }
      }
      continue;
    }
    if (statement.kind() !== "lexical_declaration" && statement.kind() !== "variable_declaration")
      continue;
    for (const declarator of statement.children()) {
      if (declarator.kind() !== "variable_declarator") continue;
      const ref = refOf(declarator.field("value"), names);
      if (!ref) continue;
      const fromRequire = isRequireChain(declarator.field("value"));
      bindPattern(declarator.field("name"), ref, (local, r) =>
        bind(local, r, declarator, fromRequire ? "cjs" : "alias"),
      );
    }
  }
  return { names, bindings };
}

function isRequireChain(node: Node | null | undefined): boolean {
  while (node?.kind() === "member_expression") node = node.field("object");
  return requireSource(node) !== null;
}

function bindPattern(
  pattern: Node | null | undefined,
  ref: Ref,
  bind: (local: string, ref: Ref) => void,
) {
  if (!pattern) return;
  if (pattern.kind() === "identifier") bind(pattern.text(), ref);
  else if (pattern.kind() === "object_pattern") {
    for (const part of namedChildren(pattern)) {
      if (part.kind() === "shorthand_property_identifier_pattern") {
        const r = member(ref, part.text());
        if (r) bind(part.text(), r);
      } else if (part.kind() === "pair_pattern") {
        const r = member(ref, part.field("key")!.text());
        const value = part.field("value");
        if (r && value?.kind() === "identifier") bind(value.text(), r);
      }
    }
  }
}

/** What a v2 expression refers to: `AWS`, `AWS.S3`, `require("aws-sdk").DynamoDB.DocumentClient`. */
export function refOf(node: Node | null | undefined, names: Map<string, Ref>): Ref | null {
  if (!node) return null;
  switch (node.kind()) {
    case "identifier":
      return names.get(node.text()) ?? null;
    case "parenthesized_expression":
      return refOf(namedChildren(node)[0], names);
    case "member_expression": {
      const property = node.field("property");
      if (!property || property.kind() !== "property_identifier") return null;
      return member(refOf(node.field("object"), names), property.text());
    }
    case "call_expression": {
      const source = requireSource(node);
      return source ? (SOURCES[source] ?? null) : null;
    }
    default:
      return null;
  }
}

/** The same for a dotted type name, such as `AWS.DynamoDB.DocumentClient` or `S3.Types`. */
export function refOfPath(path: string[], names: Map<string, Ref>): Ref | null {
  let ref = names.get(path[0]!) ?? null;
  for (const name of path.slice(1)) {
    if (name === "Types" && (ref?.t === "service" || ref?.t === "doc")) continue;
    ref = member(ref, name);
  }
  return ref;
}

/**
 * Nodes of any of `kinds`, in source order. JavaScript and TypeScript name some nodes differently
 * (`field_definition`, `public_field_definition`), and a rule with a kind the grammar lacks throws.
 */
export function findKinds(root: Node, kinds: string[]): Node[] {
  const found: Node[] = [];
  for (const kind of kinds) {
    try {
      found.push(...root.findAll({ rule: { kind: kind as never } }));
    } catch {
      // Not a node of this file's grammar.
    }
  }
  return found.sort((a, b) => a.range().start.index - b.range().start.index);
}
