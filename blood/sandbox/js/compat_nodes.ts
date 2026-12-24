// 2.1's `node.definition()` and `node.references()`, with its results, for
// its compatibility mode. They answer for a file that the step changed too.

import { host, language } from "codemod-internal:engine";
import { maybeFlag } from "codemod-internal:arguments";
import type { Node, Root } from "codemod-internal:keys";
import { type Edge, type FoundDefinition, isObject, readDefinition } from "codemod-internal:lookup";

/** One entry for each file. */
export function references(node: Node): { root: Root; nodes: Node[] }[] {
  const files = host("semantic.references", node, false) as [Root, Node[]][];
  return files.map(([root, nodes]) => ({ root, nodes }));
}

export function definition(node: Node, options?: unknown): Edge | object | null {
  const given = isObject(options) ? options : {};
  const external = maybeFlag(given.resolveExternal) ?? true;
  const found = ask(node, external, maybeFlag(given.follow) ?? false);
  const definition = readDefinition(found);
  if (!definition || !/^python$/i.test(language(node))) return definition;

  // 2.1 did not resolve a Python module itself (`from . import security`), so
  // its name stopped at the import in this file, and `security.ALGORITHM` had
  // no definition.
  if (found![4] && definition.kind === "import") {
    // Of a module outside the workspace.
    definition.kind = "local";
    return definition;
  }
  if (!isModule(found)) {
    const parent = node.parent();
    const object = parent?.is("attribute") ? parent.field("object") : null;
    const attribute = parent?.field("attribute");
    if (!object || !attribute || !sameRange(attribute, node)) return definition;
    if (!object.is("identifier") || !importedName(node, object.text())) return definition;
    return isModule(ask(object, true, false)) ? null : definition;
  }
  const binding = importedName(node, node.text());
  return binding ? { node: binding, root: node.getRoot(), kind: "local" } : definition;
}

const ask = (node: Node, external: boolean, follow: boolean): FoundDefinition =>
  host("semantic.definition", node, external, follow, false);

/**
 * Whether 2.1 did not resolve a definition: it is in another file, and a
 * module itself or an import there (a module that is exported again).
 */
function isModule(found: FoundDefinition): boolean {
  if (!found || !found[0] || found[4]) return false;
  return found[0].parent() === null || found[2] === "import";
}

function sameRange(a: Node, b: Node): boolean {
  const [one, other] = [a.range(), b.range()];
  return one.start.index === other.start.index && one.end.index === other.end.index;
}

/**
 * The identifier that an import in the node's file binds `name` with, which
 * is not in the module part of `from x import y`.
 */
function importedName(node: Node, name: string): Node | undefined {
  const all = node
    .getRoot()
    .root()
    .findAll({ rule: { kind: "identifier" } });
  return all.find(
    (candidate) =>
      candidate.text() === name &&
      candidate.ancestors().some((statement) => {
        if (statement.is("import_statement")) return true;
        if (!statement.is("import_from_statement")) return false;
        return !statement.field("module_name")?.contains(candidate);
      }),
  );
}
