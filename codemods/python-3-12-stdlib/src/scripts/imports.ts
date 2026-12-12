import type { Edit, SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

export type Node = SgNode<Python>;

export interface ImportEntry {
  name: string;
  alias?: string;
}

export const line = (node: Node) => node.range().start.line + 1;

const entryText = (e: ImportEntry) => (e.alias ? `${e.name} as ${e.alias}` : e.name);

/** The names a `from x import ...` statement imports. */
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

export const localName = (e: ImportEntry) => e.alias ?? e.name;

// isort's and ruff's default order inside one import: CONSTANTS, then Classes, then functions.
function compareEntries(a: ImportEntry, b: ImportEntry): number {
  const rank = (name: string) => (/^[A-Z0-9_]+$/.test(name) ? 0 : /^[A-Z]/.test(name) ? 1 : 2);
  return rank(a.name) - rank(b.name) || a.name.toLowerCase().localeCompare(b.name.toLowerCase());
}

export const sortEntries = (entries: ImportEntry[]) => [...entries].sort(compareEntries);

const isSorted = (entries: ImportEntry[]) =>
  entries.every((entry, i) => i === 0 || compareEntries(entries[i - 1]!, entry) <= 0);

function importText(module: string, entries: ImportEntry[], multiline: boolean, indent: string) {
  const oneLine = `from ${module} import ${entries.map(entryText).join(", ")}`;
  if (!multiline && indent.length + oneLine.length <= 88) return oneLine;
  return `from ${module} import (\n${entries.map((e) => `${indent}    ${entryText(e)},\n`).join("")}${indent})`;
}

const indentOf = (statement: Node) => " ".repeat(statement.range().start.column);

/** Rewrites a `from` import to hold `entries` (from `module`), keeping its shape and order. */
export function rewriteFromImport(statement: Node, module: string, entries: ImportEntry[]): Edit {
  const original = importEntries(statement);
  const sorted = isSorted(original) ? [...entries].sort(compareEntries) : entries;
  return statement.replace(
    importText(module, sorted, statement.text().includes("\n"), indentOf(statement)),
  );
}

/** Removes a statement with its line, and one of two blank lines around it. */
export function removeStatement(statement: Node): Edit {
  const parent = statement.parent();
  const siblings = parent?.children().filter((c) => c.isNamed() && c.kind() !== "comment") ?? [];
  if (parent?.kind() === "block" && siblings.length === 1) return statement.replace("pass");
  const range = statement.range();
  const text = statement.getRoot().source();
  let end = range.end.index;
  // A comment after the statement on its line goes with it.
  end += /^[ \t]*#[^\n]*/.exec(text.slice(end))?.[0].length ?? 0;
  if (text[end] === "\n") end += 1;
  let start = range.start.index;
  while (start > 0 && (text[start - 1] === " " || text[start - 1] === "\t")) start -= 1;
  // At the top of the file, the blank lines after it go too.
  if (start === 0) while (text[end] === "\n") end += 1;
  const blankBefore = text.slice(0, start).endsWith("\n\n");
  if (blankBefore && (end >= text.length || text[end] === "\n")) start -= 1;
  return { startPos: start, endPos: end, insertedText: "" };
}

const insertAt = (index: number, text: string): Edit => ({
  startPos: index,
  endPos: index,
  insertedText: text,
});

const STDLIB =
  /^(abc|argparse|ast|asyncio|base64|collections|contextlib|copy|csv|dataclasses|datetime|enum|functools|glob|hashlib|importlib|inspect|io|itertools|json|logging|math|os|pathlib|platform|random|re|shlex|shutil|signal|socket|subprocess|sys|sysconfig|tempfile|textwrap|threading|time|traceback|typing|unittest|urllib|uuid|warnings|weakref)(\.|$)/;

const moduleOf = (s: Node) =>
  s.kind() === "import_from_statement"
    ? (s.field("module_name")?.text() ?? "")
    : (s
        .children()
        .find((c) => c.kind() === "dotted_name" || c.kind() === "aliased_import")
        ?.text() ?? "");

/** Top-level imports in runs not broken by a blank line or other code. */
function importBlocks(root: Node): Node[][] {
  const source = root.getRoot().source();
  const statements = root.children().filter((s) => s.isNamed());
  const blocks: Node[][] = [];
  let current: Node[] = [];
  for (const s of statements) {
    const isImport =
      (s.kind() === "import_statement" || s.kind() === "import_from_statement") &&
      !s.text().startsWith("from .");
    const prev = current.at(-1);
    const gap = prev ? source.slice(prev.range().end.index, s.range().start.index) : "";
    if (!isImport || (prev && /\n\s*\n/.test(gap))) {
      if (current.length) blocks.push(current);
      current = [];
    }
    if (isImport) current.push(s);
  }
  if (current.length) blocks.push(current);
  return blocks;
}

function lastImportOrDocstring(root: Node): Node | undefined {
  const statements = root.children().filter((s) => s.isNamed() && s.kind() !== "comment");
  const imports = statements.filter(
    (s) => s.kind() === "import_statement" || s.kind() === "import_from_statement",
  );
  if (imports.length) return imports.at(-1);
  const first = statements[0];
  if (first?.kind() === "expression_statement" && first.child(0)?.kind() === "string") return first;
  return undefined;
}

/**
 * Adds `import module` or `from module import names` in sorted place among the file's
 * standard-library imports. `text` is the whole statement.
 */
export function insertImport(root: Node, text: string, module: string): Edit {
  const blocks = importBlocks(root);
  const block = blocks.find((b) => b.some((s) => STDLIB.test(moduleOf(s)))) ?? blocks[0];
  if (!block) {
    const anchor = lastImportOrDocstring(root);
    if (anchor) return insertAt(anchor.range().end.index, `\n\n${text}`);
    const first = root.children().find((s) => s.isNamed() && s.kind() !== "comment");
    return insertAt(first?.range().start.index ?? 0, `${text}\n\n`);
  }
  const isFrom = text.startsWith("from ");
  const key = module.toLowerCase();
  // isort puts `import x` before `from x import y` in a section.
  const after = block.find((s) =>
    isFrom
      ? s.kind() === "import_from_statement" && moduleOf(s).toLowerCase() > key
      : s.kind() === "import_from_statement" || moduleOf(s).toLowerCase() > key,
  );
  if (after) return insertAt(after.range().start.index, `${text}\n`);
  return insertAt(block.at(-1)!.range().end.index, `\n${text}`);
}

/**
 * Adds a module-level helper after the last top-level import, with two blank lines on
 * each side as PEP 8 asks.
 */
export function insertHelper(root: Node, code: string): Edit {
  const source = root.getRoot().source();
  const anchor = lastImportOrDocstring(root);
  const at = anchor ? anchor.range().end.index : 0;
  const following = /^\n*/.exec(source.slice(at))![0].length;
  const rest = source.slice(at + following);
  if (!anchor) return insertAt(0, `${code}\n${rest ? "\n\n" : ""}`);
  return insertAt(at, `\n\n\n${code}${rest ? "\n".repeat(Math.max(0, 3 - following)) : ""}`);
}

/** Every name the file binds or refers to, so new names don't collide. */
export function namesIn(root: Node): Set<string> {
  return new Set(root.findAll({ rule: { kind: "identifier" } }).map((id) => id.text()));
}

/** Local names bound by `import module` (or `import module as alias`) at any level. */
export function moduleAliases(root: Node, module: string): Set<string> {
  const aliases = new Set<string>();
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const child of statement.children()) {
      if (child.kind() === "dotted_name" && child.text() === module) aliases.add(module);
      if (child.kind() === "aliased_import" && child.field("name")?.text() === module) {
        aliases.add(child.field("alias")!.text());
      }
    }
  }
  return aliases;
}

/** `from module import ...` statements anywhere in the file. */
export function fromImports(root: Node, module: string): Node[] {
  return root
    .findAll({ rule: { kind: "import_from_statement" } })
    .filter((s) => s.field("module_name")?.text() === module);
}

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
  /** How the rewrite changes behaviour, where it isn't an exact replacement. */
  changes?: string;
  /** A package the new code imports that the project may not depend on yet. */
  needs?: string;
}
