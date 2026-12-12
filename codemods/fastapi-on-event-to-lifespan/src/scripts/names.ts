import type { SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

export type Node = SgNode<Python>;

export const start = (node: Node) => node.range().start.index;
export const end = (node: Node) => node.range().end.index;
export const same = (a: Node | null | undefined, b: Node | null | undefined) =>
  a === b || (!!a && !!b && start(a) === start(b) && end(a) === end(b));

export type Constructor = "app" | "router";

// Where the constructors are importable from, and what each builds.
const CONSTRUCTORS: Record<string, Record<string, Constructor>> = {
  fastapi: { FastAPI: "app", APIRouter: "router" },
  "fastapi.applications": { FastAPI: "app" },
  "fastapi.routing": { APIRouter: "router" },
  starlette: {},
  "starlette.applications": { Starlette: "app" },
  "starlette.routing": { Router: "router" },
};

export interface Import {
  readonly local: string;
  readonly module: string;
  /** Null for `import a.b [as c]`. */
  readonly name: string | null;
}

/** Every module-level or nested import binding in the file. */
export function imports(root: Node): Import[] {
  const found: Import[] = [];
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const moduleNode = statement.field("module_name");
    const module = moduleNode?.text() ?? "";
    for (const child of statement.children()) {
      if (same(child, moduleNode)) continue;
      if (child.kind() === "dotted_name")
        found.push({ local: child.text(), module, name: child.text() });
      if (child.kind() === "aliased_import") {
        const name = child.field("name")?.text();
        const alias = child.field("alias")?.text();
        if (name && alias) found.push({ local: alias, module, name });
      }
    }
  }
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const child of statement.children()) {
      if (child.kind() === "dotted_name")
        found.push({ local: child.text().split(".")[0]!, module: child.text(), name: null });
      if (child.kind() === "aliased_import") {
        const module = child.field("name")?.text();
        const alias = child.field("alias")?.text();
        if (module && alias) found.push({ local: alias, module, name: null });
      }
    }
  }
  return found;
}

/** What a call's callee constructs (`FastAPI`, `fastapi.FastAPI`, an alias), if it's one we know. */
export function constructorKind(
  callee: Node | null,
  bindings: readonly Import[],
): Constructor | undefined {
  if (!callee) return undefined;
  if (callee.kind() === "identifier") {
    const b = bindings.find((i) => i.local === callee.text() && i.name !== null);
    return b ? CONSTRUCTORS[b.module]?.[b.name!] : undefined;
  }
  if (callee.kind() === "attribute") {
    const object = callee.field("object")?.text() ?? "";
    const attribute = callee.field("attribute")?.text() ?? "";
    for (const b of bindings) {
      if (b.name !== null || (object !== b.local && !object.startsWith(`${b.local}.`))) continue;
      // `import a.b` binds `a` to the package `a`; `import a.b as c` binds `c` to `a.b`.
      const target = b.local === b.module.split(".")[0] ? b.local : b.module;
      const kind = CONSTRUCTORS[target + object.slice(b.local.length)]?.[attribute];
      if (kind) return kind;
    }
  }
  return undefined;
}

export interface Binding {
  readonly name: string;
  readonly kind: Constructor;
  /** The `name = FastAPI(...)` statement. */
  readonly statement: Node;
  readonly call: Node;
  /** The function the binding is local to, or null at module level. */
  readonly scope: Node | null;
}

export const enclosingFunction = (node: Node): Node | null =>
  node.ancestors().find((a) => a.kind() === "function_definition" || a.kind() === "lambda") ?? null;

/** `name = FastAPI(...)` / `APIRouter(...)` assignments that are a statement of their own. */
export function bindings(root: Node, imported: readonly Import[]): Binding[] {
  const found: Binding[] = [];
  for (const assignment of root.findAll({ rule: { kind: "assignment" } })) {
    const left = assignment.field("left");
    const right = assignment.field("right");
    if (left?.kind() !== "identifier" || right?.kind() !== "call") continue;
    const statement = assignment.parent();
    if (statement?.kind() !== "expression_statement") continue;
    const kind = constructorKind(right.field("function"), imported);
    if (!kind) continue;
    found.push({
      name: left.text(),
      kind,
      statement,
      call: right,
      scope: enclosingFunction(assignment),
    });
  }
  return found;
}

export const EVENT_METHODS = new Set(["on_event", "add_event_handler"]);

/** `X.on_event` / `X.add_event_handler` attribute nodes, with the object they're called on. */
export function registrationAttributes(
  root: Node,
): { attribute: Node; object: Node; method: string }[] {
  const found = [];
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    const method = attribute.field("attribute")?.text() ?? "";
    const object = attribute.field("object");
    if (!object || !EVENT_METHODS.has(method)) continue;
    found.push({ attribute, object, method });
  }
  return found;
}
