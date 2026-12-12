import type { Edit, SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

export type Node = SgNode<Python>;

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

export const line = (node: Node) => node.range().start.line + 1;

export const insertAt = (index: number, text: string): Edit => ({
  startPos: index,
  endPos: index,
  insertedText: text,
});

export const namedChildren = (node: Node | null) =>
  (node?.children() ?? []).filter((c) => c.isNamed() && c.kind() !== "comment");

export interface ImportEntry {
  name: string;
  alias?: string;
}

export const entryText = (e: ImportEntry) => (e.alias ? `${e.name} as ${e.alias}` : e.name);
export const localName = (e: ImportEntry) => e.alias ?? e.name;

export function importEntries(statement: Node): ImportEntry[] {
  const moduleStart = statement.field("module_name")?.range().start.index;
  return statement
    .children()
    .filter(
      (c) =>
        (c.kind() === "dotted_name" || c.kind() === "aliased_import") &&
        c.range().start.index !== moduleStart,
    )
    .map((c) =>
      c.kind() === "aliased_import"
        ? { name: c.field("name")!.text(), alias: c.field("alias")!.text() }
        : { name: c.text() },
    );
}

// isort's and ruff's default order inside one import: CONSTANTS, then Classes, then functions.
export function compareEntries(a: ImportEntry, b: ImportEntry): number {
  const rank = (name: string) => (/^[A-Z0-9_]+$/.test(name) ? 0 : /^[A-Z]/.test(name) ? 1 : 2);
  return rank(a.name) - rank(b.name) || a.name.toLowerCase().localeCompare(b.name.toLowerCase());
}

export function isSorted(entries: ImportEntry[]): boolean {
  return entries.every((entry, i) => i === 0 || compareEntries(entries[i - 1]!, entry) <= 0);
}

export function importText(module: string, entries: ImportEntry[], multiline: boolean): string {
  const oneLine = `from ${module} import ${entries.map(entryText).join(", ")}`;
  if (!multiline && oneLine.length <= 88) return oneLine;
  return `from ${module} import (\n${entries.map((e) => `    ${entryText(e)},\n`).join("")})`;
}

/** Module-level `from <module> import ...` statements, in file order. */
export function fromImports(root: Node, module: string): Node[] {
  return root
    .children()
    .filter(
      (s) => s.kind() === "import_from_statement" && s.field("module_name")?.text() === module,
    );
}

/** The names a module is reachable through: `from django.utils import translation`, `import django.utils.translation as t`. */
export function moduleRefs(root: Node, module: string): Set<string> {
  const refs = new Set<string>();
  const dot = module.lastIndexOf(".");
  const parent = module.slice(0, dot);
  const last = module.slice(dot + 1);
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    if (statement.field("module_name")?.text() !== parent) continue;
    for (const entry of importEntries(statement))
      if (entry.name === last) refs.add(localName(entry));
  }
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const child of namedChildren(statement)) {
      if (child.kind() === "aliased_import") {
        if (child.field("name")!.text() === module) refs.add(child.field("alias")!.text());
      } else if (module === child.text() || module.startsWith(`${child.text()}.`)) {
        // `import django` alone doesn't load submodules, but some other import usually has.
        refs.add(module);
      }
    }
  }
  return refs;
}

const PATTERN_PARENTS = new Set([
  "pattern_list",
  "tuple_pattern",
  "list_pattern",
  "tuple",
  "list",
  "parenthesized_expression",
  "list_splat_pattern",
]);

/** Whether this identifier binds its name rather than reading it. */
export function isBinding(id: Node): boolean {
  const parent = id.parent();
  if (!parent || inImport(id)) return false;
  const kind = parent.kind();
  if (kind === "function_definition" || kind === "class_definition") {
    return parent.field("name")?.range().start.index === id.range().start.index;
  }
  if (
    [
      "parameters",
      "lambda_parameters",
      "typed_parameter",
      "list_splat_pattern",
      "dictionary_splat_pattern",
      "global_statement",
      "nonlocal_statement",
    ].includes(kind)
  ) {
    return true;
  }
  if (kind === "default_parameter" || kind === "typed_default_parameter") {
    return parent.field("name")?.range().start.index === id.range().start.index;
  }
  if (kind === "named_expression") {
    return parent.field("name")?.range().start.index === id.range().start.index;
  }
  if (kind === "as_pattern_target" || kind === "as_pattern") return kind === "as_pattern_target";
  let node: Node = id;
  let up = parent;
  while (PATTERN_PARENTS.has(up.kind()) && up.parent()) {
    node = up;
    up = up.parent()!;
  }
  if (
    ["assignment", "augmented_assignment", "for_statement", "for_in_clause"].includes(up.kind())
  ) {
    return up.field("left")?.range().start.index === node.range().start.index;
  }
  return false;
}

const IMPORTS = new Set(["import_statement", "import_from_statement", "future_import_statement"]);

export function inImport(id: Node): boolean {
  return id.ancestors().some((a) => IMPORTS.has(a.kind()));
}

/** What each import in the file binds: `import a.b` binds `a`, `from m import x as y` binds `y`. */
export function importBindings(root: Node): { local: string; source: string; statement: Node }[] {
  const out: { local: string; source: string; statement: Node }[] = [];
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const child of namedChildren(statement)) {
      if (child.kind() === "aliased_import") {
        out.push({
          local: child.field("alias")!.text(),
          source: child.field("name")!.text(),
          statement,
        });
      } else
        out.push({
          local: child.text().split(".")[0]!,
          source: child.text().split(".")[0]!,
          statement,
        });
    }
  }
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const module = statement.field("module_name")?.text() ?? "";
    for (const entry of importEntries(statement)) {
      out.push({ local: localName(entry), source: `${module}:${entry.name}`, statement });
    }
  }
  return out;
}

/** Identifiers that read a name: not attribute names, keyword argument names or import parts. */
export function references(root: Node, name: string): Node[] {
  return root.findAll({ rule: { kind: "identifier", regex: `^${name}$` } }).filter((id) => {
    const parent = id.parent();
    if (!parent) return false;
    if (
      parent.kind() === "attribute" &&
      parent.field("attribute")?.range().start.index === id.range().start.index
    )
      return false;
    if (
      parent.kind() === "keyword_argument" &&
      parent.field("name")?.range().start.index === id.range().start.index
    )
      return false;
    return !inImport(id) && !isBinding(id);
  });
}

/** Identifiers that bind a name anywhere in the file, imports included. */
export function bindings(root: Node, name: string): Node[] {
  return root.findAll({ rule: { kind: "identifier", regex: `^${name}$` } }).filter(isBinding);
}
