import type { Edit } from "codemod/ast-grep";
import {
  FUNCTIONS,
  isReference,
  normalize,
  requestsNames,
  requestsPath,
  TARGETS,
  type Node,
  type RequestsNames,
  type Target,
} from "./names.ts";

interface Imported {
  name: string;
  alias?: string;
}

const lastSegment = (path: string) => path.slice(path.lastIndexOf(".") + 1);
const start = (node: Node) => node.range().start.index;
const end = (node: Node) => node.range().end.index;

function target(node: Node, names: RequestsNames): Target | undefined {
  const path = requestsPath(node, names);
  return path ? TARGETS[normalize(path)] : undefined;
}

/** The node to replace for a reference: the longest attribute chain on it that names a requests export. */
function mappedChain(id: Node, names: RequestsNames): { node: Node; target: Target } | undefined {
  let node = id;
  while (
    node.parent()?.kind() === "attribute" &&
    start(node.parent()!.field("object")!) === start(node)
  ) {
    node = node.parent()!;
  }
  for (let n: Node | null = node; n; n = n === id ? null : n.field("object")) {
    const t = target(n, names);
    if (t) return { node: n, target: t };
  }
  return undefined;
}

function formatFrom(module: string, imported: Imported[], indent: string, sorted: boolean): string {
  const unique = new Map<string, Imported>();
  for (const i of imported) unique.set(i.alias ? `${i.name} as ${i.alias}` : i.name, i);
  const parts = [...unique.keys()];
  if (sorted) parts.sort((a, b) => a.localeCompare(b));
  const line = `from ${module} import ${parts.join(", ")}`;
  if (indent.length + line.length <= 88) return line;
  return `from ${module} import (\n${parts.map((p) => `${indent}    ${p},`).join("\n")}\n${indent})`;
}

function isSorted(statement: Node): boolean {
  const names = statement
    .children()
    .filter((c) => c.kind() === "dotted_name" || c.kind() === "aliased_import")
    .slice(1)
    .map((c) => c.text());
  return names.every((n, i) => i === 0 || names[i - 1]!.localeCompare(n) <= 0);
}

/**
 * Renames requests references to their httpx names and replaces the requests imports.
 * `needs` are httpx names the earlier pass wrote bare; `needsModule` says it wrote `httpx.X`.
 */
export function rebuildImports(
  root: Node,
  needs: Set<string>,
  needsModule: boolean,
  renamed: (path: string, node: Node) => void,
): Node {
  const names = requestsNames(root);
  if (!names.statements.length) return root;
  const text = root.text();
  const edits: Edit[] = [];
  let useModule = needsModule || names.modules.size > 0;
  let useJson = false;
  const fromHttpx: Imported[] = [...needs].map((name) => ({ name }));
  const fromJson: Imported[] = [];

  // Identifiers in the file that aren't requests bindings, to avoid renaming into a clash.
  const taken = new Set<string>();
  for (const id of root.findAll({ rule: { kind: "identifier" } })) {
    if (!names.local.has(id.text()) && !names.modules.has(id.text())) taken.add(id.text());
  }

  const imports = new Map<string, Imported & { module: Target["module"] }>();
  for (const [local, path] of names.local) {
    const t = TARGETS[normalize(path)];
    if (!t) continue;
    const original = lastSegment(path);
    let imported: Imported;
    if (local !== original || taken.has(t.name))
      imported = { name: t.name, alias: local === t.name ? undefined : local };
    else imported = { name: t.name };
    imports.set(local, { ...imported, module: t.module });
    (t.module === "json" ? fromJson : fromHttpx).push(imported);
  }

  const inImport = (n: Node) =>
    n
      .ancestors()
      .some((a) => a.kind() === "import_statement" || a.kind() === "import_from_statement");
  for (const id of root.findAll({ rule: { kind: "identifier" } })) {
    if (!isReference(id) || inImport(id)) continue;
    if (names.modules.has(id.text())) {
      const mapped = mappedChain(id, names);
      if (!mapped) continue;
      if (!FUNCTIONS.has(mapped.target.name))
        renamed(normalize(requestsPath(mapped.node, names)!), mapped.node);
      if (mapped.target.module === "json") useJson = true;
      else useModule = true;
      edits.push({
        startPos: start(mapped.node),
        endPos: end(mapped.node),
        insertedText: `${mapped.target.module}.${mapped.target.name}`,
      });
    } else if (imports.has(id.text())) {
      const imported = imports.get(id.text())!;
      const path = normalize(names.local.get(id.text())!);
      if (!FUNCTIONS.has(path.slice(9))) renamed(path, id);
      const local = imported.alias ?? imported.name;
      if (local !== id.text())
        edits.push({ startPos: start(id), endPos: end(id), insertedText: local });
    }
  }

  // String annotations such as "requests.Response".
  for (const str of root.findAll({ rule: { kind: "string", inside: { kind: "type" } } })) {
    const quote = str.text()[0]!;
    const content = str.text().slice(1, -1);
    if (!/^\w+(\.\w+)*$/.test(content) || !str.text().endsWith(quote)) continue;
    const [head, ...rest] = content.split(".");
    const base = names.modules.get(head!) ?? names.local.get(head!);
    const t = base ? TARGETS[normalize([base, ...rest].join("."))] : undefined;
    if (!t) continue;
    let replacement: string;
    if (names.modules.has(head!)) {
      replacement = `${t.module}.${t.name}`;
      if (t.module === "json") useJson = true;
      else useModule = true;
    } else {
      const imported = imports.get(head!);
      if (!imported || rest.length) continue;
      replacement = imported.alias ?? imported.name;
    }
    edits.push({ startPos: start(str) + 1, endPos: end(str) - 1, insertedText: replacement });
  }

  // The first top-level requests import takes the new imports; the other top-level ones go.
  const topLevel = names.statements.filter((s) => s.parent()?.kind() === "module");
  const first = (topLevel.length ? topLevel : names.statements).sort(
    (a, b) => start(a) - start(b),
  )[0]!;
  const sorted = names.statements.every((s) => s.kind() !== "import_from_statement" || isSorted(s));
  for (const statement of names.statements) {
    const lineStart = text.lastIndexOf("\n", start(statement) - 1) + 1;
    const indent = text.slice(lineStart, start(statement));
    let replacement: string | undefined;
    if (statement === first) {
      const lines: string[] = [];
      if (useJson && !/^import json$/m.test(text)) lines.push("import json");
      if (useModule && !/^import httpx$/m.test(text)) lines.push("import httpx");
      if (fromHttpx.length) lines.push(formatFrom("httpx", fromHttpx, indent, sorted));
      if (fromJson.length) lines.push(formatFrom("json", fromJson, indent, sorted));
      replacement = lines.join(`\n${indent}`);
    } else if (statement.parent()?.kind() !== "module") {
      // A function-level import stays where it is, in httpx form.
      replacement = statement.kind() === "import_statement" ? "import httpx" : undefined;
      if (replacement === undefined) {
        const own: Imported[] = [];
        for (const [local, path] of names.local) {
          if (statement.text().includes(lastSegment(path)) && imports.has(local))
            own.push(imports.get(local)!);
        }
        replacement = own.length ? formatFrom("httpx", own, indent, sorted) : "";
      }
    }
    // Keep other modules of `import os, requests`.
    if (statement.kind() === "import_statement") {
      const others = statement
        .children()
        .filter(
          (c) =>
            (c.kind() === "dotted_name" || c.kind() === "aliased_import") &&
            !/^requests(\.|\s|$)/.test(c.text()),
        )
        .map((c) => c.text());
      if (others.length)
        replacement = [`import ${others.join(", ")}`, replacement]
          .filter(Boolean)
          .join(`\n${indent}`);
    }
    if (replacement)
      edits.push({ startPos: start(statement), endPos: end(statement), insertedText: replacement });
    else {
      const stop = text[end(statement)] === "\n" ? end(statement) + 1 : end(statement);
      edits.push({ startPos: lineStart, endPos: stop, insertedText: "" });
    }
  }
  return root.edited(edits.sort((a, b) => a.startPos - b.startPos));
}
