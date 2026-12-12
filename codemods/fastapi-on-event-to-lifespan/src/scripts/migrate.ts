import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { importAsynccontextmanager } from "./imports.ts";
import {
  bindings,
  enclosingFunction,
  end,
  imports,
  registrationAttributes,
  same,
  start,
  type Binding,
  type Node,
} from "./names.ts";
import type { ProjectInfo } from "./project.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

const MOVED = "startup/shutdown handler moved into lifespan";
const APP = "app event handler";
const ROUTER = "router event handler";
const OTHER = "event handler on an object from elsewhere";

interface Handler {
  event: "startup" | "shutdown";
  name: string;
  isAsync: boolean;
  /** The decorator or `add_event_handler` statement to remove. */
  remove: Node;
  /** Registration order: handlers run in the order they were added. */
  order: number[];
}

const HANDLER_ATTRIBUTES = new Set(["on_event", "add_event_handler", "on_startup", "on_shutdown"]);

const lineOf = (node: Node) => node.range().start.line + 1;
const EVENT = /^[uU]?(['"])(startup|shutdown)\1$/;

/** The event a `"startup"` / `"shutdown"` argument names, if it is that literal. */
function eventOf(node: Node | undefined): Handler["event"] | undefined {
  if (node?.kind() !== "string") return undefined;
  return EVENT.exec(node.text())?.[2] as Handler["event"] | undefined;
}

const args = (call: Node) =>
  call
    .field("arguments")
    ?.children()
    .filter((c) => c.isNamed() && c.kind() !== "comment") ?? [];

const isAsync = (fn: Node) => fn.text().startsWith("async");

/** Whether `fn` (a function or lambda) binds `name` itself, as a parameter or by assignment. */
function binds(fn: Node, name: string): boolean {
  const parameters = fn.field("parameters");
  if (parameters?.findAll({ rule: { kind: "identifier" } }).some((p) => p.text() === name))
    return true;
  return fn
    .findAll({ rule: { kind: "assignment" } })
    .some((a) => a.field("left")?.text() === name && same(enclosingFunction(a), fn));
}

/** Whether a use of `app.name` at `node` refers to this binding rather than a shadowing one. */
function refersTo(node: Node, app: Binding): boolean {
  let fn = enclosingFunction(node);
  while (fn && !same(fn, app.scope)) {
    if (binds(fn, app.name)) return false;
    fn = enclosingFunction(fn);
  }
  return same(fn, app.scope);
}

/** The whole lines `node` sits on, when nothing else shares them but a trailing comment. */
function lineRange(text: string, node: Node): [number, number] | undefined {
  const lineStart = text.lastIndexOf("\n", start(node) - 1) + 1;
  const newline = text.indexOf("\n", end(node));
  const lineEnd = newline === -1 ? text.length : newline + 1;
  if (text.slice(lineStart, start(node)).trim()) return undefined;
  const rest = text.slice(end(node), lineEnd).trim();
  if (rest && !rest.startsWith("#")) return undefined;
  return [lineStart, lineEnd];
}

/** Where removing a statement should stop, taking the blank lines after it when it had some before. */
function blankAfter(text: string, from: number, to: number): number {
  if (!/(^|\n)[ \t]*\n$/.test(text.slice(0, from))) return to;
  let next = to;
  while (next < text.length) {
    const newline = text.indexOf("\n", next);
    if (newline === -1 || text.slice(next, newline).trim()) break;
    next = newline + 1;
  }
  return next;
}

interface State {
  text: string;
  root: Node;
  edits: Edit[];
  changes: Change[];
  /** Registration attributes already reported or rewritten. */
  handled: Set<number>;
  /** `contextlib.asynccontextmanager` when the module already imports contextlib. */
  decorator: string;
  usesDecorator: boolean;
  lifespanTaken: boolean;
}

/** The app's handlers in registration order, or why they can't be moved. */
function collect(app: Binding, state: State, uses: Node[]): Handler[] | string {
  const container = app.statement.parent();
  const handlers: Handler[] = [];
  for (const attribute of uses) {
    const method = attribute.field("attribute")!.text();
    const object = attribute.field("object")!;
    if (object.text() !== app.name)
      return `\`${object.text()}.${method}\` changes the app's handlers in a way the codemod doesn't follow`;
    if (method !== "on_event" && method !== "add_event_handler")
      return `\`${app.name}.${method}\` is used directly`;
    const call = attribute.parent();
    if (call?.kind() !== "call" || !same(call.field("function"), attribute))
      return `\`${app.name}.${method}\` is passed around rather than called`;
    const [first, second, ...extra] = args(call);
    const event = eventOf(first);
    if (!event || extra.length)
      return `a handler is registered for an event that isn't a "startup" or "shutdown" literal`;

    if (method === "on_event") {
      const decorator = call.parent();
      const definition = decorator?.parent();
      const fn = definition?.field("definition");
      if (
        second ||
        decorator?.kind() !== "decorator" ||
        definition?.kind() !== "decorated_definition"
      )
        return `\`${app.name}.on_event\` is called outside a decorator`;
      if (!same(definition.parent(), container))
        return "a handler is registered inside a condition, loop or function";
      if (fn?.kind() !== "function_definition")
        return "`on_event` decorates something other than a function";
      const decorators = definition.children().filter((c) => c.kind() === "decorator");
      const registers = new RegExp(`^@\\s*${app.name}\\s*\\.\\s*on_event\\s*\\(`);
      const others = decorators.filter((d) => !registers.test(d.text()));
      if (others.length)
        return `\`${fn.field("name")?.text()}\` has other decorators, so whether the registered handler is async can't be told`;
      handlers.push({
        event,
        name: fn.field("name")!.text(),
        isAsync: isAsync(fn),
        remove: decorator,
        // Decorators apply bottom-up.
        order: [start(definition), -decorators.findIndex((d) => same(d, decorator))],
      });
    } else {
      const statement = call.parent();
      if (statement?.kind() !== "expression_statement" || !same(statement.parent(), container))
        return "a handler is registered inside a condition, loop or function";
      if (second?.kind() !== "identifier")
        return "`add_event_handler` gets something other than a function name, so whether it is async can't be told";
      const fn = findFunction(state.root, container!, second.text());
      if (!fn)
        return `\`${second.text()}\` isn't a plain function defined in this module, so whether it is async can't be told`;
      handlers.push({
        event,
        name: second.text(),
        isAsync: isAsync(fn),
        remove: statement,
        order: [start(statement), 0],
      });
    }
  }
  return handlers.sort((a, b) => a.order[0]! - b.order[0]! || a.order[1]! - b.order[1]!);
}

/** An undecorated `def name` beside the app or at module level. */
function findFunction(root: Node, container: Node, name: string): Node | undefined {
  for (const scope of [container, root]) {
    const fn = scope
      .children()
      .find((c) => c.kind() === "function_definition" && c.field("name")?.text() === name);
    if (fn) return fn;
  }
  return undefined;
}

/** Why the constructor call rules out adding `lifespan=`, if it does. */
function constructorProblem(call: Node): string | undefined {
  for (const arg of args(call)) {
    if (arg.kind() === "dictionary_splat" || arg.kind() === "list_splat")
      return "the app's arguments are unpacked from `*`/`**`, which may already set a lifespan";
    const name = arg.kind() === "keyword_argument" ? arg.field("name")?.text() : undefined;
    if (name === "lifespan")
      return "the app already has `lifespan=`, which makes FastAPI ignore on_event handlers";
    if (name === "on_startup" || name === "on_shutdown")
      return `the app already has \`${name}=\`; merge it into a lifespan by hand`;
  }
  return undefined;
}

function lifespanText(app: Binding, handlers: Handler[], state: State, indent: string): string {
  const call = (h: Handler) => `${h.isAsync ? "await " : ""}${h.name}()`;
  const startup = handlers.filter((h) => h.event === "startup");
  const shutdown = handlers.filter((h) => h.event === "shutdown");
  const lines = [
    `@${state.decorator}`,
    `async def lifespan(app: ${app.call.field("function")!.text()}):`,
  ];
  lines.push(...startup.map((h) => `    ${call(h)}`));
  if (shutdown.length) {
    // FastAPI ran shutdown handlers from the lifespan's `__aexit__`, so they ran even when the
    // server was cancelled while serving.
    lines.push(
      "    try:",
      "        yield",
      "    finally:",
      ...shutdown.map((h) => `        ${call(h)}`),
    );
  } else lines.push("    yield");
  return lines.map((l) => indent + l).join("\n") + "\n";
}

/** Where the lifespan goes: above the app statement and any comment lines directly above it. */
function insertionPoint(text: string, statement: Node): number {
  let point = text.lastIndexOf("\n", start(statement) - 1) + 1;
  while (point > 0) {
    const previous = text.lastIndexOf("\n", point - 2) + 1;
    if (!text.slice(previous, point).trim().startsWith("#")) break;
    point = previous;
  }
  return point;
}

function addKeyword(text: string, call: Node): Edit {
  const list = call.field("arguments")!;
  const all = args(call);
  const last = all[all.length - 1];
  if (!last)
    return {
      startPos: start(list) + 1,
      endPos: start(list) + 1,
      insertedText: "lifespan=lifespan",
    };
  if (!list.text().includes("\n"))
    return { startPos: end(last), endPos: end(last), insertedText: ", lifespan=lifespan" };
  const lineStart = text.lastIndexOf("\n", start(last)) + 1;
  const indent = /^\s*/.exec(text.slice(lineStart))![0];
  const comma = /^\s*,/.exec(text.slice(end(last)));
  if (comma) {
    const at = end(last) + comma[0].length;
    return { startPos: at, endPos: at, insertedText: `\n${indent}lifespan=lifespan,` };
  }
  return { startPos: end(last), endPos: end(last), insertedText: `,\n${indent}lifespan=lifespan` };
}

function migrateApp(app: Binding, state: State, project: ProjectInfo | undefined) {
  const { root, text } = state;
  const touches = (a: Node) => {
    const object = a.field("object")?.text();
    const name = a.field("attribute")?.text() ?? "";
    if (object === app.name) return HANDLER_ATTRIBUTES.has(name);
    return (
      object === `${app.name}.router` &&
      (HANDLER_ATTRIBUTES.has(name) || name === "lifespan_context")
    );
  };
  const uses = root
    .findAll({ rule: { kind: "attribute" } })
    .filter((a) => touches(a) && refersTo(a, app));
  const registrations = uses.filter((a) =>
    /^(on_event|add_event_handler)$/.test(a.field("attribute")!.text()),
  );
  if (!registrations.length) return;
  for (const r of registrations) state.handled.add(start(r));

  const skip = (reason: string) => {
    for (const r of registrations)
      state.changes.push({ rule: APP, line: lineOf(r), skipped: reason });
  };
  const assigned = root
    .findAll({ rule: { kind: "assignment" } })
    .filter((a) => a.field("left")?.text() === app.name && same(enclosingFunction(a), app.scope));
  if (assigned.length > 1) return skip(`\`${app.name}\` is assigned more than once in this scope`);
  const problem = constructorProblem(app.call);
  if (problem) return skip(problem);
  const elsewhere = app.scope === null ? project?.registeredElsewhere[app.name] : undefined;
  if (elsewhere?.length)
    return skip(
      `${elsewhere.join(", ")} also registers handlers on this app; they would stop running once it has a lifespan`,
    );
  if (state.lifespanTaken) return skip("the name `lifespan` is already used in this module");
  const handlers = collect(app, state, uses);
  if (typeof handlers === "string") return skip(handlers);

  for (const h of handlers) {
    const range = lineRange(text, h.remove);
    if (!range) return skip("a registration shares its line with other code");
  }
  // Registrations on consecutive lines go as one block, so the blank lines around them collapse.
  const removed: [number, number][] = [];
  for (const h of [...handlers].sort((a, b) => start(a.remove) - start(b.remove))) {
    const [from, to] = lineRange(text, h.remove)!;
    const last = removed[removed.length - 1];
    if (last && last[1] === from) last[1] = to;
    else removed.push([from, to]);
    state.changes.push({ rule: MOVED, line: lineOf(h.remove) });
  }
  for (const [from, to] of removed)
    state.edits.push({ startPos: from, endPos: blankAfter(text, from, to), insertedText: "" });

  const point = insertionPoint(text, app.statement);
  const indent = /^[ \t]*/.exec(text.slice(point))![0];
  const blankLines = app.scope === null ? 2 : 1;
  const before = text.slice(0, point);
  const existing = /\n*$/.exec(before)![0].length - 1;
  const opensBlock = /:\s*(#.*)?\n\s*$/.test(before) || before.trim() === "";
  const lead = opensBlock ? "" : "\n".repeat(Math.max(0, blankLines - Math.max(0, existing)));
  // The inserted text ends with the statement's indent, so it replaces the original one.
  state.edits.push({
    startPos: point,
    endPos: point + indent.length,
    insertedText:
      lead + lifespanText(app, handlers, state, indent) + "\n".repeat(blankLines) + indent,
  });
  state.edits.push(addKeyword(text, app.call));
  state.usesDecorator = true;
  state.lifespanTaken = true;

  const mounted = root
    .findAll({ rule: { kind: "call" } })
    .some(
      (c) =>
        /(\.mount|Mount)$/.test(c.field("function")?.text() ?? "") &&
        args(c).some(
          (a) => (a.kind() === "keyword_argument" ? a.field("value") : a)?.text() === app.name,
        ),
    );
  if (mounted)
    state.changes.push({
      rule: APP,
      line: lineOf(app.statement),
      skipped:
        "the app is mounted inside another app, where neither its lifespan nor its on_event handlers run",
    });
}

export function migrate(file: WorkflowFile, project?: ProjectInfo): Change[] | undefined {
  if (!/on_event|add_event_handler/.test(file.text)) return;
  let root = parse<Python>(file).root();
  const imported = imports(root);
  const contextlib = imported.some((i) => i.local === "contextlib" && i.module === "contextlib");
  const fromContextlib = imported.some(
    (i) => i.local === "asynccontextmanager" && i.module === "contextlib",
  );
  const state: State = {
    text: root.text(),
    root,
    edits: [],
    changes: [],
    handled: new Set(),
    decorator:
      contextlib && !fromContextlib ? "contextlib.asynccontextmanager" : "asynccontextmanager",
    usesDecorator: false,
    lifespanTaken: root
      .findAll({ rule: { kind: "identifier" } })
      .some((i) => i.text() === "lifespan"),
  };
  const local = bindings(root, imported);
  for (const app of local.filter((b) => b.kind === "app")) migrateApp(app, state, project);

  for (const { attribute, object, method } of registrationAttributes(root)) {
    if (state.handled.has(start(attribute))) continue;
    const line = lineOf(attribute);
    const router = local.find((b) => b.kind === "router" && b.name === object.text());
    if (router)
      state.changes.push({
        rule: ROUTER,
        line,
        skipped: `\`${object.text()}.${method}\` is on an APIRouter: give the router its own \`lifespan=\` by hand (include_router keeps running these on FastAPI 0.112.2+, earlier versions drop them once the app has a lifespan)`,
      });
    else
      state.changes.push({
        rule: OTHER,
        line,
        skipped: project?.onOtherApps[line]
          ? `\`${object.text()}.${method}\` registers on the app in ${project.onOtherApps[line]}, so that app keeps on_event`
          : `\`${object.text()}.${method}\` is on an object the codemod can't trace to a \`FastAPI()\` call in this module`,
      });
  }

  if (state.edits.length) {
    root = root.edited(state.edits);
    if (state.usesDecorator && state.decorator === "asynccontextmanager" && !fromContextlib) {
      const edit = importAsynccontextmanager(root);
      if (edit) root = root.edited([edit]);
    }
  }
  if (root.text() !== file.text) file.write(root.text());
  return state.changes.length ? state.changes : undefined;
}

/** The transform on its own, without other modules' registrations. The workflow passes those. */
const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
