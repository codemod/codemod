import type { SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

import type { ScannedAssign, ScannedClass, ScannedFile, ScannedImport } from "./project.ts";
import { columnPythonType, mappedPythonType } from "./types.ts";

export type Node = SgNode<Python>;

const isSqlaModule = (module: string) => /^sqlalchemy(\.|$)/.test(module);

// Submodules imported as `from sqlalchemy import orm`, used as `orm.Column`.
const SUBMODULES = new Set(["orm", "sql", "ext", "schema", "types", "dialects", "declarative"]);

export interface SqlaNames {
  /** Local name -> SQLAlchemy name, for `from sqlalchemy... import X [as Y]`. */
  local: Map<string, string>;
  /** Local names that stand for a SQLAlchemy module: `sa`, `sqlalchemy`, `orm`. */
  modules: Set<string>;
}

export function sqlaNames(root: Node): SqlaNames {
  const names: SqlaNames = { local: new Map(), modules: new Set() };
  for (const binding of importBindings(root)) {
    if (!isSqlaModule(binding.module)) continue;
    if (binding.name === null) names.modules.add(binding.local);
    else if (/^sqlalchemy(\.(ext|dialects))?$/.test(binding.module) && SUBMODULES.has(binding.name))
      names.modules.add(binding.local);
    else if (/^sqlalchemy\.dialects$/.test(binding.module)) names.modules.add(binding.local);
    else names.local.set(binding.local, binding.name);
  }
  return names;
}

/** The SQLAlchemy name `node` refers to (`Column`, `sa.Column`, `sa.orm.relationship`), if any. */
export function sqlaName(node: Node | null | undefined, names: SqlaNames): string | undefined {
  if (!node) return undefined;
  if (node.kind() === "identifier") return names.local.get(node.text());
  if (node.kind() !== "attribute") return undefined;
  let root: Node | null = node;
  while (root?.kind() === "attribute") root = root.field("object");
  return root?.kind() === "identifier" && names.modules.has(root.text())
    ? node.field("attribute")?.text()
    : undefined;
}

/** The SQLAlchemy function a call calls, if any. */
export const sqlaCall = (node: Node | null | undefined, names: SqlaNames) =>
  node?.kind() === "call" ? sqlaName(node.field("function"), names) : undefined;

export const namedChildren = (node: Node | null | undefined) =>
  (node?.children() ?? []).filter((c) => c.isNamed() && c.kind() !== "comment");

export const keywordArgs = (args: Node | null | undefined) =>
  new Map(
    namedChildren(args)
      .filter((a) => a.kind() === "keyword_argument")
      .map((a) => [a.field("name")?.text() ?? "", a.field("value")!] as const),
  );

export const positionalArgs = (args: Node | null | undefined) =>
  namedChildren(args).filter(
    (a) =>
      a.kind() !== "keyword_argument" &&
      a.kind() !== "list_splat" &&
      a.kind() !== "dictionary_splat",
  );

export const stringValue = (node: Node | null | undefined): string | undefined => {
  if (node?.kind() !== "string") return undefined;
  if (node.children().some((c) => c.kind() === "interpolation")) return undefined;
  return node.text().replace(/^[rRuUbB]*(["']{1,3})([\s\S]*)\1$/, "$2");
};

export const isTypeChecking = (statement: Node) =>
  statement.kind() === "if_statement" &&
  /^(\w+\.)?TYPE_CHECKING$/.test(statement.field("condition")?.text() ?? "");

/**
 * Module-level statements as they run: with `if TYPE_CHECKING: ... else: ...`, the `else` branch,
 * and the bodies of other module-level `if` and `try` statements.
 */
export function runtimeStatements(root: Node): Node[] {
  const expand = (statement: Node): Node[] => {
    if (isTypeChecking(statement)) {
      const otherwise = statement.children().find((c) => c.kind() === "else_clause");
      return (otherwise?.field("body")?.children() ?? []).flatMap(expand);
    }
    if (statement.kind() === "if_statement" || statement.kind() === "try_statement") {
      const blocks = [
        statement.field("consequence") ?? statement.field("body"),
        ...statement
          .children()
          .filter((c) => /^(elif|else|except|finally)_clause$/.test(c.kind()))
          .map((c) => c.field("consequence") ?? c.field("body") ?? c.children().at(-1)),
      ];
      return blocks.flatMap((b) => (b?.kind() === "block" ? b.children().flatMap(expand) : []));
    }
    return [statement];
  };
  return root.children().flatMap(expand);
}

/** The class a `class` statement or decorated class defines. */
export const classOf = (statement: Node) =>
  statement.kind() === "class_definition"
    ? statement
    : statement.kind() === "decorated_definition" &&
        statement.field("definition")?.kind() === "class_definition"
      ? statement.field("definition")
      : null;

export function decorators(classNode: Node): Node[] {
  const parent = classNode.parent();
  if (parent?.kind() !== "decorated_definition") return [];
  return parent.children().filter((c) => c.kind() === "decorator");
}

/** The expression after `@`: `as_declarative()` for `@as_declarative()`. */
export const decoratorExpression = (decorator: Node) =>
  decorator.children().find((c) => c.isNamed() && c.kind() !== "comment");

/** The base classes a class names, without keywords such as `metaclass=`. */
export const baseNodes = (classNode: Node) =>
  namedChildren(classNode.field("superclasses")).filter((b) => b.kind() !== "keyword_argument");

/** Whether a class is a declarative base itself: `DeclarativeBase` or `@as_declarative`. */
export function isBaseClass(classNode: Node, names: SqlaNames): boolean {
  for (const base of baseNodes(classNode)) {
    const canonical = sqlaName(base, names);
    if (canonical === "DeclarativeBase" || canonical === "DeclarativeBaseNoMeta") return true;
  }
  return decorators(classNode).some((d) => {
    const expression = decoratorExpression(d);
    const fn = expression?.kind() === "call" ? expression.field("function") : expression;
    return sqlaName(fn, names) === "as_declarative";
  });
}

const BASE_CALLS = new Set(["declarative_base"]);

function scanClass(classNode: Node, names: SqlaNames): ScannedClass | undefined {
  const name = classNode.field("name")?.text();
  if (!name) return undefined;
  const bases: string[] = isBaseClass(classNode, names) ? ["@base"] : [];
  for (const base of baseNodes(classNode)) {
    const target = base.kind() === "subscript" ? base.field("value") : base;
    if (target && /^[\w.]+$/.test(target.text())) bases.push(target.text());
  }
  const body = namedChildren(classNode.field("body"));
  const abstract = body.some((statement) => /^__abstract__\s*=\s*True\b/.test(statement.text()));
  let tablename: string | undefined;
  const columns: Record<string, string> = {};
  for (const statement of body) {
    const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
    if (assignment?.kind() !== "assignment") continue;
    const left = assignment.field("left");
    if (left?.kind() !== "identifier") continue;
    const right = assignment.field("right");
    if (left.text() === "__tablename__") tablename = stringValue(right);
    const call = sqlaCall(right, names);
    if (call !== "Column" && call !== "mapped_column") continue;
    // The database name: the attribute's, or a string given first.
    const first = positionalArgs(right!.field("arguments"))[0];
    const column = stringValue(first) ?? left.text();
    const annotation = assignment.field("type");
    const python = annotation
      ? mappedPythonType(annotation)
      : call === "Column"
        ? columnPythonType(right!, names)
        : undefined;
    if (python) columns[column] = python;
  }
  // Classes without bases matter only as mixins whose columns a table gets.
  if (!bases.length && !Object.keys(columns).length) return undefined;
  return {
    name,
    bases,
    abstract,
    ...(tablename !== undefined && { tablename }),
    ...(Object.keys(columns).length && { columns }),
  };
}

/** Each module-level class and assignment that can be a declarative base or mapped class. */
export function scanFile(root: Node, path: string): ScannedFile {
  const names = sqlaNames(root);
  const classes: ScannedClass[] = [];
  const assigns: ScannedAssign[] = [];
  for (const statement of runtimeStatements(root)) {
    const classNode = classOf(statement);
    if (classNode) {
      const scanned = scanClass(classNode, names);
      if (scanned) classes.push(scanned);
      continue;
    }
    if (statement.kind() !== "expression_statement") continue;
    const assignment = statement.child(0);
    if (assignment?.kind() !== "assignment") continue;
    const left = assignment.field("left");
    if (left?.kind() !== "identifier") continue;
    const right = assignment.field("right");
    const call = sqlaCall(right, names);
    if (call && BASE_CALLS.has(call)) assigns.push({ name: left.text(), value: "@base" });
    else if (
      right?.kind() === "call" &&
      right.field("function")?.kind() === "attribute" &&
      right.field("function")?.field("attribute")?.text() === "generate_base"
    )
      assigns.push({ name: left.text(), value: "@base" });
    else if (right && /^[\w.]+$/.test(right.text()) && right.kind() !== "integer")
      assigns.push({ name: left.text(), value: right.text() });
  }
  return { path, classes, assigns, imports: importBindings(root) };
}

export function importBindings(root: Node): ScannedImport[] {
  const bindings: ScannedImport[] = [];
  for (const statement of root.findAll({
    rule: { any: [{ kind: "import_from_statement" }, { kind: "import_statement" }] },
  }))
    bindings.push(...statementBindings(statement));
  return bindings;
}

export function statementBindings(statement: Node): ScannedImport[] {
  const bindings: ScannedImport[] = [];
  const moduleNode = statement.field("module_name");
  for (const imported of statement.children()) {
    if (imported.range().start.index === moduleNode?.range().start.index) continue;
    const name =
      imported.kind() === "aliased_import"
        ? imported.field("name")?.text()
        : imported.kind() === "dotted_name"
          ? imported.text()
          : undefined;
    if (!name) continue;
    const alias =
      imported.kind() === "aliased_import" ? imported.field("alias")?.text() : undefined;
    if (moduleNode) bindings.push({ local: alias ?? name, module: moduleNode.text(), name });
    // `import a.b` binds `a`.
    else bindings.push({ local: alias ?? name.split(".")[0]!, module: name, name: null });
  }
  return bindings;
}
