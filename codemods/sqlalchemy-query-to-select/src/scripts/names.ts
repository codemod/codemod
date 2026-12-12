import type { SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

import type { ScannedAssign, ScannedClass, ScannedFile, ScannedImport } from "./project.ts";

export type Node = SgNode<Python>;

const isSqlaModule = (module: string) =>
  /^(sqlalchemy|flask_sqlalchemy)(\.|$)/.test(module) || module === "flask.ext.sqlalchemy";

// Submodules imported as `from sqlalchemy import orm`, used as `orm.Session`.
const SUBMODULES = new Set(["orm", "sql", "future", "ext", "schema", "engine"]);

export interface SqlaNames {
  /** Local name -> SQLAlchemy or Flask-SQLAlchemy name, for `from sqlalchemy... import X [as Y]`. */
  local: Map<string, string>;
  /** Local names that stand for a SQLAlchemy module: `sa`, `sqlalchemy`, `orm`. */
  modules: Set<string>;
  /** The local name of the top-level `sqlalchemy` package, when the file imports it. */
  sqlalchemy?: string;
}

export function sqlaNames(root: Node): SqlaNames {
  const names: SqlaNames = { local: new Map(), modules: new Set() };
  for (const binding of importBindings(root)) {
    if (!isSqlaModule(binding.module)) continue;
    if (binding.name === null) {
      names.modules.add(binding.local);
      // `import sqlalchemy [as sa]`, or `import sqlalchemy.orm`, which binds `sqlalchemy`.
      if (binding.module === "sqlalchemy" || binding.local === "sqlalchemy")
        names.sqlalchemy ??= binding.local;
    } else if (binding.module === "sqlalchemy" && SUBMODULES.has(binding.name))
      names.modules.add(binding.local);
    else names.local.set(binding.local, binding.name);
  }
  return names;
}

/** The SQLAlchemy name `node` refers to (`Session`, `orm.Session`, `sa.orm.Session`), if any. */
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

const MARKER_CALLS: Record<string, string> = {
  declarative_base: "@base",
  sessionmaker: "@factory",
  Session: "@session",
  scoped_session: "@session",
  SQLAlchemy: "@flask",
};

const hasKeyword = (call: Node, name: string) =>
  (call.field("arguments")?.children() ?? []).some(
    (a) => a.kind() === "keyword_argument" && a.field("name")?.text() === name,
  );

/** A value's marker or dotted name for the project scan, if it can matter. */
export function scannedValue(
  value: Node | null | undefined,
  names: SqlaNames,
): Omit<ScannedAssign, "name"> | undefined {
  if (!value) return undefined;
  if (value.kind() === "call") {
    const fn = value.field("function");
    const marker = MARKER_CALLS[sqlaName(fn, names) ?? ""];
    if (marker === "@flask" && hasKeyword(value, "query_class"))
      return { value: marker, call: true, customQuery: true };
    if (marker) return { value: marker, call: true };
    if (fn?.kind() === "attribute" && fn.field("attribute")?.text() === "generate_base")
      return { value: "@base", call: true };
    if (fn && /^[\w.]+$/.test(fn.text())) return { value: fn.text(), call: true };
    return undefined;
  }
  return /^[\w.]+$/.test(value.text()) && value.kind() !== "integer"
    ? { value: value.text(), call: false }
    : undefined;
}

/** `lazy="joined"` or `lazy=False`: loaded with a join, so a collection repeats rows. */
const joinsEagerly = (call: Node) =>
  (call.field("arguments")?.children() ?? []).some(
    (a) =>
      a.kind() === "keyword_argument" &&
      a.field("name")?.text() === "lazy" &&
      /^(["'])joined\1$|^False$/.test(a.field("value")?.text() ?? ""),
  );

/** Relationships the class loads with joins, and classes its joined `backref()`s add one to. */
function joinedLoads(body: Node): { own: boolean; backrefs: string[] } {
  let own = false;
  const backrefs: string[] = [];
  const relationships = body.findAll({
    rule: { kind: "call", has: { field: "function", regex: "^([\\w.]+\\.)?relationship$" } },
  });
  for (const call of relationships) {
    if (joinsEagerly(call)) own = true;
    const backref = call.find({
      rule: { kind: "call", has: { field: "function", regex: "^([\\w.]+\\.)?backref$" } },
    });
    const target = call
      .field("arguments")
      ?.children()
      .find((a) => a.isNamed());
    if (backref && joinsEagerly(backref) && target && target.kind() !== "keyword_argument")
      backrefs.push(
        target
          .text()
          .replace(/^["']|["']$/g, "")
          .split(".")
          .at(-1)!,
      );
  }
  return { own, backrefs };
}

function decorators(classNode: Node): Node[] {
  const parent = classNode.parent();
  if (parent?.kind() !== "decorated_definition") return [];
  return parent.children().filter((c) => c.kind() === "decorator");
}

function scanClass(classNode: Node, names: SqlaNames): ScannedClass | undefined {
  const name = classNode.field("name")?.text();
  if (!name) return undefined;
  const bases: string[] = [];
  for (const base of classNode.field("superclasses")?.children() ?? []) {
    if (!base.isNamed() || base.kind() === "keyword_argument" || base.kind() === "comment")
      continue;
    const target = base.kind() === "subscript" ? base.field("value") : base;
    if (!target) continue;
    const canonical = sqlaName(target, names);
    if (canonical === "DeclarativeBase" || canonical === "DeclarativeBaseNoMeta")
      bases.push("@base");
    else if (/^[\w.]+$/.test(target.text())) bases.push(target.text());
  }
  for (const decorator of decorators(classNode)) {
    const expression = decorator.child(1) ?? decorator.children().at(-1);
    const fn = expression?.kind() === "call" ? expression.field("function") : expression;
    if (sqlaName(fn, names) === "as_declarative") bases.push("@base");
  }
  if (!bases.length) return undefined;
  const body = classNode.field("body")?.children() ?? [];
  const abstract = body.some((statement) => /^__abstract__\s*=\s*True\b/.test(statement.text()));
  // Flask-SQLAlchemy's `Model.query` builds this class instead of its own `Query`.
  const customQuery = body.some((statement) => /^query_class\s*=/.test(statement.text()));
  const joined = joinedLoads(classNode.field("body") ?? classNode);
  return {
    name,
    bases,
    abstract,
    ...(customQuery && { customQuery }),
    ...(joined.own && { joinedEager: true }),
    ...(joined.backrefs.length && { joinedBackrefs: joined.backrefs }),
  };
}

const isTypeChecking = (statement: Node) =>
  statement.kind() === "if_statement" &&
  /^(\w+\.)?TYPE_CHECKING$/.test(statement.field("condition")?.text() ?? "");

/** Whether `node` is in the `if TYPE_CHECKING:` branch, which doesn't run. */
function typeCheckingOnly(statement: Node, node: Node): boolean {
  const branch = statement.field("consequence");
  return (
    !!branch &&
    node.range().start.index >= branch.range().start.index &&
    node.range().end.index <= branch.range().end.index
  );
}

/**
 * Module-level statements as they run: with `if TYPE_CHECKING: ... else: ...`, the `else` branch,
 * which often binds the base that type checkers see as a class.
 */
function runtimeStatements(root: Node): Node[] {
  return root.children().flatMap((statement) => {
    if (!isTypeChecking(statement)) return [statement];
    const otherwise = statement.children().find((c) => c.kind() === "else_clause");
    return otherwise?.field("body")?.children() ?? [];
  });
}

/** Each module-level class and assignment that can be a mapped class, base, session or factory. */
export function scanFile(root: Node, path: string): ScannedFile {
  const names = sqlaNames(root);
  const classes = root
    .findAll({ rule: { kind: "class_definition" } })
    .filter((c) => !c.ancestors().some((a) => isTypeChecking(a) && typeCheckingOnly(a, c)))
    .map((c) => scanClass(c, names))
    .filter((c): c is ScannedClass => !!c);
  const assigns: ScannedAssign[] = [];
  for (const statement of runtimeStatements(root)) {
    if (statement.kind() !== "expression_statement") continue;
    const assignment = statement.child(0);
    if (assignment?.kind() !== "assignment") continue;
    const left = assignment.field("left");
    if (left?.kind() !== "identifier") continue;
    const value = scannedValue(assignment.field("right"), names);
    if (value) assigns.push({ name: left.text(), ...value });
  }
  return { path, classes, assigns, imports: importBindings(root) };
}

export function importBindings(root: Node): ScannedImport[] {
  const bindings: ScannedImport[] = [];
  for (const statement of root.findAll({
    rule: { any: [{ kind: "import_from_statement" }, { kind: "import_statement" }] },
  })) {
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
  }
  return bindings;
}
