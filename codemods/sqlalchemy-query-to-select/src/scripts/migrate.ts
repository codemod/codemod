import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import {
  importBindings,
  scanFile,
  sqlaName,
  sqlaNames,
  type Node,
  type SqlaNames,
} from "./names.ts";
import { FLASK_MEMBERS, resolveProject, type FileNames, type Kind } from "./project.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

// Query methods that end a chain and run the statement.
const TERMINALS = new Set(["all", "first", "one", "one_or_none", "scalar", "count", "get"]);
// Flask-SQLAlchemy's `Query` methods that its `SQLAlchemy()` object has for a `select()` since 3.0.
const FLASK_TERMINALS = new Set(["get_or_404", "first_or_404", "one_or_404", "paginate"]);
// Query methods that `Select` has with the same meaning. `filter` becomes `where`.
const KEPT = new Set([
  "filter",
  "where",
  "filter_by",
  "order_by",
  "group_by",
  "having",
  "limit",
  "offset",
  "slice",
  "distinct",
  "join",
  "outerjoin",
  "select_from",
  "options",
  "execution_options",
  "with_for_update",
]);
// Methods whose positional arguments are SQL expressions, where a string is raw SQL.
const EXPRESSION_ARGS = new Set(["filter", "where", "order_by", "group_by", "having"]);
// Loader options that keep one row per object, so results need no `.unique()`.
const ROW_PRESERVING_LOADERS = new Set([
  "selectinload",
  "subqueryload",
  "lazyload",
  "noload",
  "raiseload",
  "immediateload",
  "defaultload",
  "load_only",
  "defer",
  "undefer",
  "undefer_group",
  "with_expression",
  "selectin_polymorphic",
]);
// SQLAlchemy functions that build a column expression.
const COLUMN_FUNCTIONS = new Set([
  "distinct",
  "literal",
  "literal_column",
  "cast",
  "type_coerce",
  "case",
  "label",
  "null",
  "true",
  "false",
  "and_",
  "or_",
  "not_",
  "extract",
  "tuple_",
]);
const SESSION_CLASSES = new Set(["Session", "scoped_session"]);

interface State {
  edits: Edit[];
  changes: Change[];
  names: SqlaNames;
  project: FileNames;
  /** How the rewritten code names `select` and `func`, or why it can't. */
  refs: Record<"select" | "func", string | { taken: true } | undefined>;
  /** Names to import from `sqlalchemy`. */
  needs: Set<string>;
  /** `{ module, name }` as JSON: `SQLAlchemy()` objects to add to an existing `from` import. */
  flaskImports: Set<string>;
}

interface Link {
  name: string;
  call: Node;
  args: Node;
  /** The text between the previous call and the method name: the dot and any line break. */
  sep: string;
}

const line = (node: Node) => node.range().start.line + 1;
const same = (a: Node | null | undefined, b: Node) =>
  !!a &&
  a.range().start.index === b.range().start.index &&
  a.range().end.index === b.range().end.index;
const insertAt = (index: number, text: string): Edit => ({
  startPos: index,
  endPos: index,
  insertedText: text,
});
const namedChildren = (node: Node | null | undefined) =>
  (node?.children() ?? []).filter((c) => c.isNamed() && c.kind() !== "comment");
const positional = (args: Node) =>
  namedChildren(args).filter((a) => a.kind() !== "keyword_argument");
const keywords = (args: Node) =>
  namedChildren(args)
    .filter((a) => a.kind() === "keyword_argument")
    .map((a) => a.field("name")?.text() ?? "");
const indent = (text: string, by: string) => text.replace(/\n(?=[^\n])/g, `\n${by}`);

function skip(state: State, node: Node, rule: string, reason: string) {
  state.changes.push({ rule, line: line(node), skipped: reason });
}

/** The kind of a name as written (`User`, `models.User`, `db.session`), if the project knows it. */
function kindOfText(text: string, project: FileNames): Kind | undefined {
  if (Object.hasOwn(project.names, text)) return project.names[text];
  const dot = text.lastIndexOf(".");
  if (dot < 0) return undefined;
  const head = text.slice(0, dot);
  const tail = text.slice(dot + 1);
  const module = project.modules[head];
  if (module && Object.hasOwn(module, tail)) return module[tail];
  if (Object.hasOwn(FLASK_MEMBERS, tail) && kindOfText(head, project) === "flask")
    return FLASK_MEMBERS[tail];
  return undefined;
}

function parameterName(parameter: Node): string | undefined {
  if (parameter.kind() === "identifier") return parameter.text();
  const name = parameter.field("name") ?? parameter.child(0);
  return name?.kind() === "identifier" ? name.text() : undefined;
}

const enclosing = (node: Node, kind: string) => node.ancestors().find((a) => a.kind() === kind);

interface Binding {
  /** The parameter that binds the name, when it is one. */
  parameter?: Node;
  /** Values assigned to the name, and `with ... as name` context managers. */
  values: Node[];
  managers: Node[];
}

/** How `identifier` is bound in the nearest function or module scope that binds it. */
function bindingOf(identifier: Node): Binding | undefined {
  const name = identifier.text();
  const root = identifier.getRoot().root();
  const scopes: (Node | undefined)[] = identifier
    .ancestors()
    .filter((a) => a.kind() === "function_definition");
  scopes.push(undefined);
  for (const fn of scopes) {
    const inScope = (node: Node) => {
      const owner = enclosing(node, "function_definition");
      return fn ? !!owner && same(owner, fn) : !owner;
    };
    if (fn) {
      const parameter = namedChildren(fn.field("parameters")).find(
        (p) => parameterName(p) === name,
      );
      if (parameter) return { parameter, values: [], managers: [] };
    }
    const scope = fn ?? root;
    const values = scope
      .findAll({
        rule: {
          kind: "assignment",
          has: { field: "left", kind: "identifier", regex: `^${name}$` },
        },
      })
      .filter(inScope)
      .map((a) => a.field("right"))
      .filter((v): v is Node => !!v);
    const managers = scope
      .findAll({ rule: { kind: "as_pattern", inside: { kind: "with_item" } } })
      .filter((p) => inScope(p) && p.field("alias")?.text() === name)
      .map((p) => p.child(0))
      .filter((v): v is Node => !!v);
    // Any other binding (a loop target, a function parameter of a lambda) is unknown.
    const other = scope
      .findAll({
        rule: {
          kind: "identifier",
          regex: `^${name}$`,
          any: [
            { inside: { kind: "for_statement", field: "left" } },
            { inside: { kind: "for_in_clause", field: "left" } },
            { inside: { kind: "global_statement" } },
            { inside: { kind: "nonlocal_statement" } },
          ],
        },
      })
      .some(inScope);
    if (other) return { values: [], managers: [] };
    if (values.length || managers.length) return { values, managers };
  }
  return undefined;
}

/** `Session`, `Optional[Session]`, `Session | None` and their quoted forms. */
function annotatedSession(type: Node | null | undefined, state: State): boolean {
  if (!type) return false;
  const text = type.text().replace(/["'\s]/g, "");
  const match = /^(?:Optional\[([\w.]+)\]|Union\[([\w.]+),None\]|([\w.]+)\|None|([\w.]+))$/.exec(
    text,
  );
  const name = match?.slice(1).find(Boolean);
  if (!name) return false;
  const [first, ...rest] = name.split(".");
  const canonical = rest.length
    ? state.names.modules.has(first!)
      ? rest.at(-1)
      : undefined
    : state.names.local.get(name);
  return SESSION_CLASSES.has(canonical ?? "") || kindOfText(name, state.project) === "session";
}

/** Whether `node` is known to evaluate to a Session. */
function isSession(node: Node | null | undefined, state: State, depth = 0): boolean {
  if (!node || depth > 4) return false;
  const kind = node.kind();
  if (kind === "identifier" || kind === "attribute") {
    if (kindOfText(node.text(), state.project) === "session") return true;
  }
  if (kind === "identifier") {
    const binding = bindingOf(node);
    if (!binding) return false;
    if (binding.parameter) return annotatedSession(binding.parameter.field("type"), state);
    return (
      binding.values.every((v) => isSession(v, state, depth + 1)) &&
      binding.managers.every((m) => isSession(m, state, depth + 1) || beginsSession(m, state))
    );
  }
  if (kind === "attribute" && node.field("object")?.text() === "self") {
    const cls = enclosing(node, "class_definition");
    if (!cls) return false;
    const values = cls
      .findAll({ rule: { kind: "assignment" } })
      .filter((a) => a.field("left")?.text() === node.text())
      .map((a) => a.field("right"));
    return values.length > 0 && values.every((v) => isSession(v, state, depth + 1));
  }
  if (kind === "call") {
    const fn = node.field("function");
    if (SESSION_CLASSES.has(sqlaName(fn, state.names) ?? "")) return true;
    return !!fn && isFactory(fn, state);
  }
  return false;
}

function isFactory(node: Node, state: State): boolean {
  if (kindOfText(node.text(), state.project) === "factory") return true;
  if (node.kind() !== "identifier") return false;
  const binding = bindingOf(node);
  return (
    !!binding &&
    !binding.parameter &&
    binding.values.length > 0 &&
    binding.values.every(
      (v) => v.kind() === "call" && sqlaName(v.field("function"), state.names) === "sessionmaker",
    )
  );
}

/** `with Factory.begin() as session:` */
function beginsSession(manager: Node, state: State): boolean {
  const fn = manager.kind() === "call" ? manager.field("function") : undefined;
  const object = fn?.kind() === "attribute" ? fn.field("object") : undefined;
  return fn?.field("attribute")?.text() === "begin" && !!object && isFactory(object, state);
}

/** Whether `node` names a mapped class or an `aliased()` one. */
function isEntity(node: Node | null | undefined, state: State, depth = 0): boolean {
  if (!node || depth > 4) return false;
  const kind = node.kind();
  if ((kind === "identifier" || kind === "attribute") && /^[\w.]+$/.test(node.text())) {
    if (kindOfText(node.text(), state.project) === "entity") return true;
  }
  if (kind === "call") {
    return (
      sqlaName(node.field("function"), state.names) === "aliased" &&
      isEntity(positional(node.field("arguments")!)[0], state, depth + 1)
    );
  }
  if (kind === "identifier") {
    const binding = bindingOf(node);
    return (
      !!binding &&
      !binding.parameter &&
      !binding.managers.length &&
      binding.values.length > 0 &&
      binding.values.every((v) => v.kind() === "call" && isEntity(v, state, depth + 1))
    );
  }
  return false;
}

/** `func`, `sa.func`, or Flask-SQLAlchemy's `db.func`. */
function isFunc(node: Node | null | undefined, state: State): boolean {
  if (sqlaName(node, state.names) === "func") return true;
  return (
    node?.kind() === "attribute" &&
    node.field("attribute")?.text() === "func" &&
    kindOfText(node.field("object")?.text() ?? "", state.project) === "flask"
  );
}

/** Whether `node` is a column expression: `User.name`, `func.count(...)`, `User.name.label("n")`. */
function isColumn(node: Node | null | undefined, state: State): boolean {
  if (!node) return false;
  if (node.kind() === "attribute") {
    const object = node.field("object");
    // `subquery.c.name`: a column of a table or subquery.
    if (object?.kind() === "attribute" && /^(c|columns)$/.test(object.field("attribute")!.text()))
      return true;
    return isEntity(object, state) || isColumn(object, state);
  }
  if (node.kind() === "call") {
    const fn = node.field("function");
    if (COLUMN_FUNCTIONS.has(sqlaName(fn, state.names) ?? "")) return true;
    if (fn?.kind() !== "attribute") return false;
    const object = fn.field("object");
    return isFunc(object, state) || isColumn(object, state);
  }
  return false;
}

/** The first function a loader option calls: `joinedload` for `joinedload(A.b).joinedload(B.c)`. */
function loaderName(option: Node, state: State): string | undefined {
  let node: Node | null | undefined = option;
  while (node?.kind() === "call") {
    const fn: Node | null = node.field("function");
    if (fn?.kind() === "attribute" && fn.field("object")?.kind() === "call")
      node = fn.field("object");
    else return sqlaName(fn, state.names);
  }
  return undefined;
}

/** The reason the chain can't move to `select()`, if any. */
function chainProblem(links: Link[], state: State): string | undefined {
  for (const link of links) {
    if (!KEPT.has(link.name)) return `.${link.name}()`;
    const args = positional(link.args);
    if (
      (EXPRESSION_ARGS.has(link.name) || link.name === "join" || link.name === "outerjoin") &&
      args.some((a) => a.kind() === "string" || a.kind() === "concatenated_string")
    )
      return "string-sql";
    if (link.name === "join" || link.name === "outerjoin") {
      if (keywords(link.args).some((k) => k !== "isouter" && k !== "full")) return "join-keywords";
      if (args.some((a) => a.kind() === "tuple" || a.kind() === "list_splat")) return "join-path";
      // `join(User.orders, Order.items)`: 1.x's chained relationship path, not target and ON.
      if (args.length > 2 || (args.length === 2 && isColumn(args[0], state))) return "join-path";
    }
  }
  return undefined;
}

/** Whether 2.0 needs `.unique()` to return what the legacy Query, which de-duplicates objects, did. */
function needsUnique(links: Link[], entities: Node[], state: State): boolean {
  const selected = new Set(entities.map((e) => e.text()));
  const eager = state.project.joinedEager ?? [];
  // `relationship(..., lazy="joined")` on the class itself joins a collection into every query.
  if (
    entities.some((e) => {
      const named = e.kind() === "call" ? positional(e.field("arguments")!)[0] : e;
      return !!named && eager.includes(named.text());
    })
  )
    return true;
  for (const link of links) {
    if (["join", "outerjoin", "select_from"].includes(link.name)) return true;
    if (link.name === "options") {
      const loaders = positional(link.args).map((o) => loaderName(o, state));
      if (loaders.some((l) => !ROW_PRESERVING_LOADERS.has(l ?? ""))) return true;
    }
    if (!EXPRESSION_ARGS.has(link.name)) continue;
    // A filter on another class's columns joins its table, which can repeat rows.
    const mentioned = link.args.findAll({
      rule: { any: [{ kind: "identifier" }, { kind: "attribute" }] },
    });
    if (mentioned.some((m) => !selected.has(m.text()) && isEntity(m, state))) return true;
  }
  return false;
}

/** Whether the file uses `name` as a variable anywhere, so a new import of it could clash. */
function isTaken(root: Node, name: string): boolean {
  return root.findAll({ rule: { kind: "identifier", regex: `^${name}$` } }).some((n) => {
    const parent = n.parent();
    if (parent?.kind() === "attribute" && same(parent.field("attribute"), n)) return false;
    return !(parent?.kind() === "keyword_argument" && same(parent.field("name"), n));
  });
}

/** How the rewritten code refers to a `sqlalchemy` name. */
function nameRef(root: Node, names: SqlaNames, name: "select" | "func", star: boolean) {
  for (const [local, canonical] of names.local) if (canonical === name) return local;
  if (star) return name;
  if (isTaken(root, name)) return { taken: true as const };
  return undefined;
}

/**
 * How `name` is bound where `at` is: at module level, by an import in an enclosing function, or
 * otherwise (a parameter, an assignment in a function), which may not be the object the project
 * scan found.
 */
function scopeOf(at: Node, name: string): "module" | "import" | "other" | undefined {
  const root = at.getRoot().root();
  const scopes: (Node | undefined)[] = at
    .ancestors()
    .filter((a) => a.kind() === "function_definition");
  scopes.push(undefined);
  const binds = (node: Node) =>
    node.kind() === "import_from_statement" || node.kind() === "import_statement"
      ? importBindings(node).some((b) => b.local === name)
      : node.field("left")?.text() === name || node.field("alias")?.text() === name;
  for (const fn of scopes) {
    if (fn && namedChildren(fn.field("parameters")).some((p) => parameterName(p) === name))
      return "other";
    const found = (fn ?? root)
      .findAll({
        rule: {
          any: [
            { kind: "import_from_statement" },
            { kind: "import_statement" },
            { kind: "assignment" },
            { kind: "for_statement" },
            { kind: "as_pattern" },
          ],
        },
      })
      .filter((node) => {
        // Bindings in this scope, not in a nested function or a class body.
        const owner = node
          .ancestors()
          .find((a) => a.kind() === "function_definition" || a.kind() === "class_definition");
        return (fn ? !!owner && same(owner, fn) : !owner) && binds(node);
      });
    if (!found.length) continue;
    if (!fn) return "module";
    return found.every((n) => n.kind().startsWith("import")) ? "import" : "other";
  }
  return undefined;
}

/** The name for a model's `SQLAlchemy()` object at `at`, and the import it needs, if any. */
function flaskRef(
  at: Node,
  owner: string,
  state: State,
): { name: string; module?: string } | undefined {
  const flask = state.project.flask!;
  const prefer = (a: string, b: string) =>
    Number(a !== "db") - Number(b !== "db") || a.length - b.length || a.localeCompare(b);
  const visible = Object.keys(flask.owners)
    .filter((n) => flask.owners[n] === owner && kindOfText(n, state.project) === "flask")
    .filter((n) => {
      const scope = scopeOf(at, n.split(".")[0]!);
      return scope === "module" || scope === "import";
    })
    .sort(prefer);
  // `db`, then a new `db` import, then `module.db`.
  const plain = visible.find((n) => !n.includes("."));
  if (plain) return { name: plain };
  // Import it from a module the file already imports from, the model's own import first.
  const root = at.getRoot().root();
  const model = at.field("object")!.text().split(".")[0]!;
  const statements = root
    .children()
    .filter(
      (s) =>
        s.kind() === "import_from_statement" &&
        !s.children().some((c) => c.kind() === "wildcard_import"),
    )
    .sort(
      (a, b) =>
        Number(!importEntries(a).some((e) => (e.alias ?? e.name) === model)) -
        Number(!importEntries(b).some((e) => (e.alias ?? e.name) === model)),
    );
  for (const statement of statements) {
    const exported = flask.exports[moduleOf(statement)] ?? {};
    const name = Object.keys(exported)
      .filter((n) => exported[n] === owner)
      .sort(prefer)
      .find((n) => !isTaken(root, n));
    if (name) return { name, module: moduleOf(statement) };
  }
  return visible[0] ? { name: visible[0] } : undefined;
}

/** The `select()` form of a `Model.query` chain, or why it stays. */
function modelQuery(attribute: Node, state: State): Conversion | string | undefined {
  const object = attribute.field("object");
  if (!object) return undefined;
  if (object.text() === "cls" || object.text() === "self") {
    const cls = enclosing(attribute, "class_definition");
    const kind = kindOfText(cls?.field("name")?.text() ?? "", state.project);
    return kind === "entity" || kind === "base" ? "query-on-cls-or-self" : undefined;
  }
  if (!isEntity(object, state)) return undefined;
  const flask = state.project.flask;
  const owner = flask?.owners[object.text()];
  if (!flask || !owner) return "model-not-flask-sqlalchemy";
  if (flask.custom.includes(object.text())) return "custom-query-class";
  const db = flaskRef(attribute, owner, state);
  if (!db) return "db-not-in-scope";
  const result = convert(
    {
      node: attribute,
      session: `${db.name}.session`,
      args: `(${object.text()})`,
      items: [object],
      kinds: ["entity"],
      flask: db.name,
    },
    state,
  );
  if (typeof result === "object" && db.module) result.needs = { module: db.module, name: db.name };
  return result;
}

function ref(state: State, name: "select" | "func"): string {
  const known = state.refs[name];
  if (typeof known === "string") return known;
  state.needs.add(name);
  return name;
}

interface Conversion {
  node: Node;
  text: string;
  rule: string;
  /** A name the conversion uses that the file has to import: `db` from the module of its models. */
  needs?: { module: string; name: string };
}

/** Where a chain starts: a `session.query(...)` call, or Flask-SQLAlchemy's `Model.query`. */
interface Source {
  node: Node;
  /** The session the statement runs on, as written. */
  session: string;
  /** The arguments of `select`, with their parentheses. */
  args: string;
  items: Node[];
  kinds: ("entity" | "column" | undefined)[];
  /** For `Model.query`: the model's `SQLAlchemy()` object as written. */
  flask?: string;
}

function sessionQuery(queryCall: Node, state: State): Source | string | undefined {
  const fn = queryCall.field("function")!;
  const receiver = fn.field("object")!;
  const queryArgs = queryCall.field("arguments")!;
  const items = namedChildren(queryArgs);
  const known = isSession(receiver, state);
  const kinds = items.map((item) =>
    item.kind() === "keyword_argument" || item.kind() === "list_splat"
      ? undefined
      : isEntity(item, state)
        ? "entity"
        : isColumn(item, state)
          ? "column"
          : undefined,
  );
  if (!known) return kinds.some(Boolean) ? "receiver-not-known-session" : undefined;
  if (!items.length || kinds.some((k) => !k)) return "entity-not-known";
  return { node: queryCall, session: receiver.text(), args: queryArgs.text(), items, kinds };
}

/**
 * A `Query` 404 method's arguments for the `SQLAlchemy()` helper, where `description` is keyword
 * only: `(ident, "Missing")` becomes `ident, description="Missing"`.
 */
function helperArgs(args: Node, leading: number): string[] | undefined {
  const given = positional(args);
  if (given.length > leading + 1) return undefined;
  const named = namedChildren(args)
    .filter((a) => a.kind() === "keyword_argument")
    .map((a) => a.text());
  const description = given[leading];
  return [
    ...given.slice(0, leading).map((a) => a.text()),
    ...(description ? [`description=${description.text()}`] : []),
    ...named,
  ];
}

/** The `select()` form of one query chain, or why it stays. */
function convert(source: Source, state: State): Conversion | string | undefined {
  const { items, kinds, flask } = source;
  const prefix = flask ? "Model." : "";
  const links: Link[] = [];
  let terminal: Link | undefined;
  let node = source.node;
  for (;;) {
    const attribute = node.parent();
    if (attribute?.kind() !== "attribute" || !same(attribute.field("object"), node)) break;
    const member = attribute.field("attribute")!;
    const call = attribute.parent();
    if (call?.kind() !== "call" || !same(call.field("function"), attribute))
      return `.${member.text()}`;
    const objectText = node.text();
    const attributeText = attribute.text();
    const link: Link = {
      name: member.text(),
      call,
      args: call.field("arguments")!,
      sep: attributeText.slice(objectText.length, attributeText.length - member.text().length),
    };
    if (TERMINALS.has(link.name) || (flask && FLASK_TERMINALS.has(link.name))) {
      terminal = link;
      break;
    }
    links.push(link);
    node = call;
  }
  const end = terminal?.call ?? node;
  const problem = chainProblem(links, state);
  if (problem) return problem;

  const entities = items.filter((_, i) => kinds[i] === "entity");
  const single = items.length === 1 && entities.length === 1;
  const recv = source.session;
  if (terminal?.name === "get" || terminal?.name === "get_or_404") {
    if (links.length) return `.${terminal.name}()-after-other-methods`;
    if (!single || kindOfText(items[0]!.text(), state.project) !== "entity")
      return `.${terminal.name}()-on-aliased-or-columns`;
    const entity = items[0]!.text();
    if (terminal.name === "get") {
      const key = terminal.args.text().slice(1, -1);
      return { node: end, text: `${recv}.get(${entity}, ${key})`, rule: `${prefix}query.get` };
    }
    // `Query.get_or_404(ident, description)` is `db.get_or_404(Model, ident, description=...)`.
    const args = helperArgs(terminal.args, 1);
    if (!args || !positional(terminal.args).length) return "get_or_404-arguments";
    const text = `${flask}.get_or_404(${[entity, ...args].join(", ")})`;
    return { node: end, text, rule: "Model.query.get_or_404" };
  }
  if (!terminal) {
    const parent = end.parent();
    const iterated =
      (parent?.kind() === "for_statement" || parent?.kind() === "for_in_clause") &&
      same(parent.field("right"), end);
    if (!iterated)
      return parent?.kind() === "subscript" && same(parent.field("value"), end)
        ? "query-indexed"
        : "query-kept";
  }

  if (typeof state.refs.select === "object") return "name-select-taken";
  if (terminal?.name === "count" && typeof state.refs.func === "object") return "name-func-taken";

  const broken = [...links.map((l) => l.sep), terminal?.sep ?? ""].find((s) => s.includes("\n"));
  // A chain split over lines becomes a block: `session.scalars(` / the select / `)`.
  const multiline = !!broken && !/"""|'''/.test(end.text());
  const base = broken ? (/\n([ \t]*)[^\n]*$/.exec(broken)?.[1] ?? "") : "";
  const dot = multiline ? `\n${base}.` : ".";

  let body = `${ref(state, "select")}${source.args}`;
  for (const link of links)
    body += `${link.sep}${link.name === "filter" ? "where" : link.name}${link.args.text()}`;
  const last = links.at(-1);
  const first = terminal?.name === "first" || terminal?.name === "first_or_404";
  if (first && !(last?.name === "limit" && last.args.text() === "(1)")) body += `${dot}limit(1)`;

  const wrap = (method: string, inner: string, owner = recv, tail: string[] = []) =>
    multiline
      ? `${owner}.${method}(\n${base}    ${[indent(inner, "    "), ...tail].join(`,\n${base}    `)}\n${base})`
      : `${owner}.${method}(${[inner, ...tail].join(", ")})`;

  if (terminal?.name === "count") {
    const counter = `${ref(state, "select")}(${ref(state, "func")}.count()).select_from(`;
    const inner = multiline
      ? `${counter}\n${base}    ${indent(body, "    ")}\n${base}    .subquery()\n${base})`
      : `${counter}${body}.subquery())`;
    return { node: end, text: wrap("scalar", inner), rule: `${prefix}query.count` };
  }

  const unique = entities.length > 0 && needsUnique(links, entities, state);
  if (flask && terminal && FLASK_TERMINALS.has(terminal.name)) {
    // `db.paginate()` applies `.unique()` itself and `db.first_or_404()` reads one row, but
    // `db.one_or_404()` reads every row, which fails when joined eager loading needs `.unique()`.
    if (unique && terminal.name === "one_or_404") return ".one_or_404()-needs-unique";
    let tail: string[] | undefined;
    if (terminal.name === "paginate")
      tail = positional(terminal.args).length
        ? undefined
        : namedChildren(terminal.args).map((a) => a.text());
    else tail = helperArgs(terminal.args, 0);
    if (!tail) return `${terminal.name}-arguments`;
    return {
      node: end,
      text: wrap(terminal.name, body, flask, tail),
      rule: `Model.query.${terminal.name}`,
    };
  }
  let result = wrap(single ? "scalars" : "execute", body);
  if (unique) result += `${terminal?.sep ?? "."}unique()`;
  if (terminal) {
    const name =
      terminal.name === "scalar" ? (single ? "one_or_none" : "scalar_one_or_none") : terminal.name;
    result += `${terminal.sep}${name}${terminal.args.text()}`;
  }
  const rule = terminal ? `query.${terminal.name}` : "query iteration";
  return { node: end, text: result, rule: `${prefix}${rule}` };
}

function queries(root: Node, state: State) {
  const conversions: Conversion[] = [];
  const calls = root.findAll({
    rule: {
      kind: "call",
      has: { field: "function", kind: "attribute", has: { field: "attribute", regex: "^query$" } },
    },
  });
  for (const call of calls) {
    const source = sessionQuery(call, state);
    const result = typeof source === "object" ? convert(source, state) : source;
    if (typeof result === "string") skip(state, call, "session.query", result);
    else if (result) conversions.push(result);
  }
  // Flask-SQLAlchemy's `Model.query`: `db.session.query(Model)` under another name.
  const properties = root.findAll({
    rule: { kind: "attribute", has: { field: "attribute", regex: "^query$" } },
  });
  for (const attribute of properties) {
    const parent = attribute.parent();
    if (parent?.kind() === "call" && same(parent.field("function"), attribute)) continue;
    const result = modelQuery(attribute, state);
    if (typeof result === "string") skip(state, attribute, "Model.query", result);
    else if (result) conversions.push(result);
  }
  // A converted query inside another one's arguments: convert the inner one only.
  const inside = (a: Node, b: Node) =>
    !same(a, b) &&
    a.range().start.index >= b.range().start.index &&
    a.range().end.index <= b.range().end.index;
  for (const conversion of conversions) {
    if (conversions.some((other) => inside(other.node, conversion.node))) {
      const rule = conversion.rule.startsWith("Model.") ? "Model.query" : "session.query";
      skip(state, conversion.node, rule, "nested-query");
      continue;
    }
    state.edits.push(conversion.node.replace(conversion.text));
    state.changes.push({ rule: conversion.rule, line: line(conversion.node) });
    if (conversion.needs) state.flaskImports.add(JSON.stringify(conversion.needs));
  }
}

interface ImportEntry {
  name: string;
  alias?: string;
}

const entryText = (e: ImportEntry) => (e.alias ? `${e.name} as ${e.alias}` : e.name);

function importEntries(statement: Node): ImportEntry[] {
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
function compareEntries(a: ImportEntry, b: ImportEntry): number {
  const rank = (name: string) => (/^[A-Z0-9_]+$/.test(name) ? 0 : /^[A-Z]/.test(name) ? 1 : 2);
  return rank(a.name) - rank(b.name) || a.name.toLowerCase().localeCompare(b.name.toLowerCase());
}

function isSorted(entries: ImportEntry[]): boolean {
  return entries.every((entry, i) => i === 0 || compareEntries(entries[i - 1]!, entry) <= 0);
}

function importText(module: string, entries: ImportEntry[], multiline: boolean): string {
  const oneLine = `from ${module} import ${entries.map(entryText).join(", ")}`;
  if (!multiline && oneLine.length <= 88) return oneLine;
  return `from ${module} import (\n${entries.map((e) => `    ${entryText(e)},\n`).join("")})`;
}

const moduleOf = (s: Node) => s.field("module_name")?.text() ?? "";

function fromImports(root: Node, module: string): Node[] {
  return root
    .children()
    .filter((s) => s.kind() === "import_from_statement" && moduleOf(s) === module);
}

// Standard-library modules a file commonly imports above third-party ones.
const STDLIB = new Set(
  (
    "__future__ abc argparse ast asyncio base64 bisect builtins calendar collections contextlib " +
    "contextvars copy csv dataclasses datetime decimal enum errno functools gettext glob gzip " +
    "hashlib heapq hmac html http importlib inspect io ipaddress itertools json logging math " +
    "mimetypes multiprocessing numbers operator os pathlib pickle platform pprint queue random re " +
    "secrets shutil signal socket sqlite3 string struct subprocess sys tempfile textwrap threading " +
    "time timeit traceback types typing unicodedata unittest urllib uuid warnings weakref xml zipfile zoneinfo"
  ).split(" "),
);

const IMPORTS = ["import_statement", "import_from_statement", "future_import_statement"];

/** The module an import statement names: `a.b` for `from a.b import c` and `import a.b`. */
function importedModule(statement: Node): string {
  if (statement.kind() === "import_statement")
    return (statement.field("name")?.field("name") ?? statement.field("name"))?.text() ?? "";
  return moduleOf(statement);
}

/**
 * Where a new `from sqlalchemy import ...` goes: before `from sqlalchemy.orm ...`, else before the
 * project's own imports, else after the imports.
 */
function newImport(root: Node, text: string, local: ReadonlySet<string>): Edit | undefined {
  const statements = root.children().filter((s) => s.isNamed());
  const imports = statements.filter((s) => IMPORTS.includes(s.kind()));
  const submodule = imports.find(
    (s) => s.kind() === "import_from_statement" && moduleOf(s).startsWith("sqlalchemy."),
  );
  if (submodule) return insertAt(submodule.range().start.index, `${text}\n`);
  const ownIndex = imports.findIndex((s) => {
    const module = importedModule(s);
    return module.startsWith(".") || local.has(module.split(".")[0]!);
  });
  const own = imports[ownIndex];
  if (own) {
    const previous = imports[ownIndex - 1];
    if (!previous) return insertAt(own.range().start.index, `${text}\n\n`);
    const separate = own.range().start.line > previous.range().end.line + 1;
    if (!separate) return insertAt(own.range().start.index, `${text}\n`);
    // Join the section above the project's imports unless it is the standard library's.
    return STDLIB.has(importedModule(previous).split(".")[0]!)
      ? insertAt(previous.range().end.index, `\n\n${text}`)
      : insertAt(previous.range().end.index, `\n${text}`);
  }
  const last = imports.at(-1);
  if (last) return insertAt(last.range().end.index, `\n${text}`);
  const first = statements.find((s) => s.kind() !== "comment");
  if (!first) return undefined;
  if (first.kind() === "expression_statement" && first.child(0)?.kind() === "string")
    return insertAt(first.range().end.index, `\n\n${text}`);
  return insertAt(first.range().start.index, `${text}\n\n`);
}

/** `from module import a, b` with `names` added, in order if the names were in order. */
function addEntries(statement: Node, names: readonly string[]): Edit {
  const original = importEntries(statement);
  const entries = [...original, ...names.map((name) => ({ name }))];
  if (isSorted(original)) entries.sort(compareEntries);
  return statement.replace(
    importText(moduleOf(statement), entries, statement.text().includes("\n")),
  );
}

/** Adds `db` to the `from ... import Model` lines the rewritten `Model.query` code needs it from. */
function flaskImports(root: Node, state: State): Edit[] {
  const byModule = new Map<string, Set<string>>();
  for (const json of state.flaskImports) {
    const { module, name } = JSON.parse(json) as { module: string; name: string };
    if (!byModule.has(module)) byModule.set(module, new Set());
    byModule.get(module)!.add(name);
  }
  const edits: Edit[] = [];
  for (const [module, names] of byModule) {
    const statement = fromImports(root, module).find(
      (s) => !s.children().some((c) => c.kind() === "wildcard_import"),
    );
    if (!statement) continue;
    const present = new Set(importEntries(statement).map((e) => e.alias ?? e.name));
    const missing = [...names].filter((n) => !present.has(n)).sort();
    if (missing.length) edits.push(addEntries(statement, missing));
  }
  return edits;
}

/** Adds the `sqlalchemy` names the rewritten code uses to the file's imports. */
function imports(root: Node, state: State, local: ReadonlySet<string>): Edit[] {
  const used = new Set(
    root
      .findAll({
        rule: {
          kind: "identifier",
          not: {
            inside: {
              any: [{ kind: "import_from_statement" }, { kind: "import_statement" }],
              stopBy: "end",
            },
          },
        },
      })
      .map((n) => n.text()),
  );
  const missing = [...state.needs].filter((n) => used.has(n)).sort();
  if (!missing.length) return [];
  const existing = fromImports(root, "sqlalchemy").find(
    (s) => !s.children().some((c) => c.kind() === "wildcard_import"),
  );
  if (existing) return [addEntries(existing, missing)];
  const edit = newImport(
    root,
    importText(
      "sqlalchemy",
      missing.map((name) => ({ name })),
      false,
    ),
    local,
  );
  return edit ? [edit] : [];
}

export function migrate(
  file: WorkflowFile,
  project?: FileNames,
  local: readonly string[] = [],
): Change[] | undefined {
  if (!/\.query\b/.test(file.text)) return;
  let root = parse<Python>(file).root();
  const names = sqlaNames(root);
  const known = project ??
    resolveProject([scanFile(root, file.path)])[file.path] ?? { names: {}, modules: {} };
  const star = fromImports(root, "sqlalchemy").some((s) =>
    s.children().some((c) => c.kind() === "wildcard_import"),
  );
  // With only `import sqlalchemy as sa`, write `sa.select` rather than adding an import.
  const qualify =
    !star && !fromImports(root, "sqlalchemy").length && names.sqlalchemy
      ? names.sqlalchemy
      : undefined;
  const refFor = (name: "select" | "func") => {
    const found = nameRef(root, names, name, star);
    if (found) return found;
    return qualify ? `${qualify}.${name}` : undefined;
  };
  const refs = { select: refFor("select"), func: refFor("func") };
  const state: State = {
    edits: [],
    changes: [],
    names,
    project: known,
    refs,
    needs: new Set(),
    flaskImports: new Set(),
  };

  queries(root, state);
  if (state.edits.length) root = root.edited(state.edits);
  const importEdits = [...imports(root, state, new Set(local)), ...flaskImports(root, state)];
  if (importEdits.length) root = root.edited(importEdits);

  if (root.text() !== file.text) file.write(root.text());
  return state.changes.length ? state.changes : undefined;
}

/** The transform on its own, finding mapped classes and sessions in the file only. */
const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
