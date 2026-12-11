import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { rebuildImports } from "./imports.ts";
import {
  EXCEPTIONS,
  FUNCTIONS,
  HTTPX_CODES,
  isReference,
  normalize,
  requestsNames,
  requestsPath,
  TARGETS,
  type Node,
  type RequestsNames,
} from "./names.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
  /** The whole file was left as it is because of this. */
  blocks?: boolean;
}

// Test helpers that patch requests itself; they don't see httpx calls.
const MOCK_LIBRARIES =
  /^(responses|requests_mock|betamax|httmock|requests_toolbelt|requests_oauthlib|requests_cache|requests_futures)(\.|$)/;

// Positional parameters after `url`, in the order requests takes them.
const MODULE_POSITIONAL: Record<string, string[]> = {
  get: ["url", "params"],
  head: ["url"],
  options: ["url"],
  delete: ["url"],
  post: ["url", "data", "json"],
  put: ["url", "data"],
  patch: ["url", "data"],
  request: ["method", "url"],
};
const CLIENT_POSITIONAL: Record<string, string[]> = {
  ...MODULE_POSITIONAL,
  get: ["url"],
  request: [
    "method",
    "url",
    "params",
    "data",
    "headers",
    "cookies",
    "files",
    "auth",
    "timeout",
    "allow_redirects",
    "proxies",
    "hooks",
    "stream",
    "verify",
    "cert",
    "json",
  ],
};
// httpx's get/head/options/delete take no body; those calls go through request().
const NO_BODY = new Set(["get", "head", "options", "delete"]);
const BODY = new Set(["data", "json", "files"]);
const SAME_OPTIONS = new Set(["params", "headers", "cookies", "auth", "json", "files", "timeout"]);

// Client attributes that work the same on httpx.Client.
const CLIENT_SAME = new Set([
  ...FUNCTIONS,
  "close",
  "headers",
  "auth",
  "cookies",
  "params",
  "timeout",
  "__enter__",
  "__exit__",
]);
// Session attributes httpx only takes when the client is created.
const CLIENT_OPTIONS = new Set(["verify", "cert", "proxies", "trust_env", "max_redirects"]);

// Response attributes httpx doesn't have.
const RESPONSE_MISSING: Record<string, string> = {
  apparent_encoding: "no-apparent-encoding",
  raw: "no-raw-stream",
  is_permanent_redirect: "no-is-permanent-redirect",
  next: "no-next-request",
  connection: "no-connection",
};

interface State {
  names: RequestsNames;
  edits: Edit[];
  changes: Change[];
  blockers: Change[];
  /** The file imports the requests module, so new names are written `httpx.X`. */
  moduleStyle: boolean;
  /** httpx names the rewritten code uses by their bare name. */
  needs: Set<string>;
  /** The rewritten code uses `httpx.X`. */
  needsModule: boolean;
  clients: Map<number, Set<string>>;
  responses: Map<number, Set<string>>;
  /** Exception names bound by `except ... as e` and whether that error has a response. */
  errors: Map<number, Map<string, boolean>>;
  root: Node;
}

const line = (node: Node) => node.range().start.line + 1;
const start = (node: Node) => node.range().start.index;
const end = (node: Node) => node.range().end.index;
const insertAt = (index: number, text: string): Edit => ({
  startPos: index,
  endPos: index,
  insertedText: text,
});
const replaceRange = (from: number, to: number, text: string): Edit => ({
  startPos: from,
  endPos: to,
  insertedText: text,
});
/** The name after `as` in `with x as y` and `except E as e`. */
const asTarget = (pattern: Node) =>
  pattern.children().find((c) => (c.kind() as string) === "as_pattern_target");
const namedChildren = (node: Node | null | undefined) =>
  (node?.children() ?? []).filter((c) => c.isNamed() && c.kind() !== "comment");

function block(state: State, node: Node, rule: string, reason: string) {
  state.blockers.push({ rule, line: line(node), skipped: reason, blocks: true });
}
function review(state: State, node: Node, rule: string, reason: string) {
  state.changes.push({ rule, line: line(node), skipped: reason });
}
function done(state: State, node: Node, rule: string) {
  state.changes.push({ rule, line: line(node) });
}

/** How the rewritten code names an httpx export. */
function ref(state: State, name: string): string {
  // A bare name that a requests import also binds would be renamed with it.
  if (state.moduleStyle || state.names.local.has(name)) {
    state.needsModule = true;
    return `httpx.${name}`;
  }
  state.needs.add(name);
  return name;
}

function pathOf(node: Node | null | undefined, state: State): string | undefined {
  const path = requestsPath(node, state.names);
  return path ? normalize(path) : undefined;
}

// --- Scopes --------------------------------------------------------------------------------

function scopeOf(node: Node, root: Node): Node {
  return (
    node.ancestors().find((a) => a.kind() === "function_definition" || a.kind() === "lambda") ??
    root
  );
}
function classOf(node: Node): Node | undefined {
  return node.ancestors().find((a) => a.kind() === "class_definition");
}

/** Names a function binds itself: parameters and assignment targets. */
function binds(fn: Node, name: string): boolean {
  if (fn.kind() === "module") return false;
  const params = fn.field("parameters");
  for (const p of namedChildren(params)) {
    const id = p.kind() === "identifier" ? p : p.find({ rule: { kind: "identifier" } });
    if (id?.text() === name) return true;
  }
  return fn
    .findAll({
      rule: { kind: "assignment", has: { field: "left", kind: "identifier", regex: `^${name}$` } },
    })
    .some((a) => scopeOf(a, fn) === fn || scopeOf(a, fn).range().start.index === start(fn));
}

/** The key a receiver is recorded under: `name` in its function, `self.x` in its class. */
function receiverKey(receiver: Node, state: State): { scope: number; key: string } | undefined {
  if (receiver.kind() === "identifier") {
    return { scope: start(scopeOf(receiver, state.root)), key: receiver.text() };
  }
  if (receiver.kind() === "attribute") {
    const object = receiver.field("object");
    if (object?.kind() === "identifier" && (object.text() === "self" || object.text() === "cls")) {
      const cls = classOf(receiver);
      if (cls) return { scope: start(cls), key: `self.${receiver.field("attribute")?.text()}` };
    }
  }
  return undefined;
}

function remember(map: Map<number, Set<string>>, receiver: Node, state: State) {
  const k = receiverKey(receiver, state);
  if (!k) return;
  if (!map.has(k.scope)) map.set(k.scope, new Set());
  map.get(k.scope)!.add(k.key);
}

function known(map: Map<number, Set<string>>, receiver: Node, state: State): boolean {
  const k = receiverKey(receiver, state);
  if (!k) return false;
  if (map.get(k.scope)?.has(k.key)) return true;
  if (receiver.kind() !== "identifier") return false;
  // A module-level name, unless the function binds its own.
  const fn = scopeOf(receiver, state.root);
  if (fn.kind() === "module") return false;
  if (binds(fn, k.key)) return false;
  const outer = scopeOf(fn, state.root);
  return map.get(start(outer))?.has(k.key) ?? false;
}

/** The target a value is assigned to: `x = value`, `x = y or value`, `with value as x`. */
function assignedTo(value: Node): Node | undefined {
  let node = value;
  let parent = node.parent();
  while (
    parent &&
    (parent.kind() === "boolean_operator" ||
      parent.kind() === "conditional_expression" ||
      parent.kind() === "parenthesized_expression")
  ) {
    node = parent;
    parent = node.parent();
  }
  if (!parent) return undefined;
  if (
    parent.kind() === "assignment" &&
    parent.field("right") &&
    start(parent.field("right")!) === start(node)
  ) {
    return parent.field("left") ?? undefined;
  }
  if (parent.kind() === "as_pattern") return asTarget(parent)?.child(0) ?? undefined;
  return undefined;
}

function annotationMentions(type: Node | null | undefined, path: string, state: State): boolean {
  if (!type) return false;
  const nodes = [
    type,
    ...type.findAll({ rule: { any: [{ kind: "attribute" }, { kind: "identifier" }] } }),
  ];
  return nodes.some((n) => pathOf(n, state) === path);
}

// --- What the file holds -------------------------------------------------------------------

interface CallInfo {
  call: Node;
  method: string;
  /** `requests.get(...)`, `get(...)` imported from requests, or `session.get(...)`. */
  style: "module" | "imported" | "client";
  /** `with ... as r` around the call, for streamed responses. */
  withItem?: Node;
}

function isSessionConstructor(call: Node, state: State): boolean {
  const path = pathOf(call.field("function"), state);
  return path === "requests.Session" || path === "requests.session";
}

function collectClients(state: State) {
  const { root } = state;
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (!isSessionConstructor(call, state)) continue;
    const target = assignedTo(call);
    if (target) remember(state.clients, target, state);
  }
  // Parameters and attributes annotated as a Session.
  for (const p of root.findAll({
    rule: { any: [{ kind: "typed_parameter" }, { kind: "typed_default_parameter" }] },
  })) {
    const type = p.field("type") ?? p.find({ rule: { kind: "type" } });
    if (!annotationMentions(type, "requests.Session", state)) continue;
    const id = p.children().find((c) => c.kind() === "identifier");
    if (id) remember(state.clients, id, state);
  }
  for (const a of root.findAll({
    rule: { kind: "assignment", has: { field: "type", kind: "type" } },
  })) {
    if (annotationMentions(a.field("type"), "requests.Session", state) && a.field("left")) {
      remember(state.clients, a.field("left")!, state);
      // `session: requests.Session` in a class body is `self.session` in its methods.
      const left = a.field("left")!;
      const cls = classOf(a);
      if (left.kind() === "identifier" && cls && scopeOf(a, root) === root) {
        if (!state.clients.has(start(cls))) state.clients.set(start(cls), new Set());
        state.clients.get(start(cls))!.add(`self.${left.text()}`);
      }
    }
  }
}

/** Calls the codemod converts: requests' functions and methods on a known client. */
function requestCalls(state: State): CallInfo[] {
  const calls: CallInfo[] = [];
  for (const call of state.root.findAll({ rule: { kind: "call" } })) {
    const fn = call.field("function");
    if (!fn) continue;
    const path = pathOf(fn, state);
    let info: CallInfo | undefined;
    if (path && path.startsWith("requests.") && FUNCTIONS.has(path.slice(9))) {
      info = {
        call,
        method: path.slice(9),
        style: fn.kind() === "identifier" ? "imported" : "module",
      };
    } else if (fn.kind() === "attribute" && FUNCTIONS.has(fn.field("attribute")?.text() ?? "")) {
      const receiver = fn.field("object")!;
      if (known(state.clients, receiver, state)) {
        info = { call, method: fn.field("attribute")!.text(), style: "client" };
      } else if (receiver.kind() === "call" && isSessionConstructor(receiver, state)) {
        info = { call, method: fn.field("attribute")!.text(), style: "client" };
      }
    }
    if (!info) continue;
    const parent = call.parent();
    if (parent?.kind() === "as_pattern") info.withItem = parent;
    calls.push(info);
  }
  return calls;
}

function collectResponses(state: State, calls: CallInfo[]) {
  for (const { call } of calls) {
    const target = assignedTo(call);
    if (target) remember(state.responses, target, state);
  }
  for (const p of state.root.findAll({
    rule: { any: [{ kind: "typed_parameter" }, { kind: "typed_default_parameter" }] },
  })) {
    const type = p.field("type") ?? p.find({ rule: { kind: "type" } });
    if (!annotationMentions(type, "requests.Response", state)) continue;
    const id = p.children().find((c) => c.kind() === "identifier");
    if (id) remember(state.responses, id, state);
  }
  for (const clause of state.root.findAll({ rule: { kind: "except_clause" } })) {
    const pattern = clause.children().find((c) => c.kind() === "as_pattern");
    if (!pattern) continue;
    const name = asTarget(pattern)?.text();
    const caught = pattern.child(0);
    if (!name || !caught) continue;
    const types = caught.kind() === "tuple" ? namedChildren(caught) : [caught];
    const paths = types.map((t) => pathOf(t, state)).filter((p): p is string => !!p);
    if (!paths.length) continue;
    const fn = start(scopeOf(clause, state.root));
    if (!state.errors.has(fn)) state.errors.set(fn, new Map());
    // Only HTTPStatusError is sure to carry a response in httpx.
    state.errors
      .get(fn)!
      .set(name, paths.length === types.length && paths.every((p) => p === "requests.HTTPError"));
  }
}

function isResponse(receiver: Node, state: State, calls: Set<number>): boolean {
  if (receiver.kind() === "call") return calls.has(start(receiver));
  if (known(state.responses, receiver, state)) return true;
  // `e.response` on an HTTPStatusError.
  if (receiver.kind() === "attribute" && receiver.field("attribute")?.text() === "response") {
    const object = receiver.field("object");
    if (object?.kind() === "identifier") {
      return state.errors.get(start(scopeOf(receiver, state.root)))?.get(object.text()) === true;
    }
  }
  return false;
}

// --- Checks that keep the whole file as it is ---------------------------------------------

function literalBool(node: Node | null | undefined): boolean | undefined {
  if (node?.kind() === "true") return true;
  if (node?.kind() === "false") return false;
  return undefined;
}

function keyword(call: Node, name: string): Node | undefined {
  return namedChildren(call.field("arguments")).find(
    (a) => a.kind() === "keyword_argument" && a.field("name")?.text() === name,
  );
}

/** Uses of requests names the codemod can't carry over. */
function checkNames(state: State) {
  const { root, names } = state;
  if (names.local.has("*")) block(state, root, "import", "star-import");
  const locals = new Set([...names.local.keys(), ...names.modules.keys()]);
  for (const id of root.findAll({ rule: { kind: "identifier" } })) {
    if (!locals.has(id.text()) || !isReference(id)) continue;
    if (
      id
        .ancestors()
        .some((a) => a.kind() === "import_statement" || a.kind() === "import_from_statement")
    )
      continue;
    // The longest chain of attributes on this name.
    let node = id;
    while (
      node.parent()?.kind() === "attribute" &&
      start(node.parent()!.field("object")!) === start(node)
    ) {
      node = node.parent()!;
    }
    let mapped: Node | undefined;
    for (let n: Node | null = node; n; n = n === id ? null : n.field("object")) {
      const path = pathOf(n, state);
      if (path && TARGETS[path]) {
        mapped = n;
        break;
      }
    }
    if (!mapped) {
      const path = pathOf(node, state) ?? id.text();
      if (names.modules.has(id.text()) && node === id)
        block(state, id, path, "module-used-as-value");
      else block(state, node, path, "no-httpx-equivalent");
      continue;
    }
    const path = pathOf(mapped, state)!;
    const parent = mapped.parent();
    const called = parent?.kind() === "call" && start(parent.field("function")!) === start(mapped);
    if (path === "requests.codes") {
      const attribute =
        parent?.kind() === "attribute" ? parent.field("attribute")?.text() : undefined;
      if (!attribute || !HTTPX_CODES.has(attribute.toUpperCase()))
        block(state, mapped, path, "status-code-name-not-in-httpx");
    } else if (FUNCTIONS.has(path.slice(9))) {
      if (!called) block(state, mapped, path, "function-used-as-value");
    } else if (path === "requests.Session" || path === "requests.session") {
      if (called && namedChildren(parent!.field("arguments")).length)
        block(state, mapped, path, "session-arguments");
      if (parent?.kind() === "argument_list" && parent.parent()?.kind() === "class_definition")
        block(state, mapped, path, "subclass");
    } else if (path === "requests.Response") {
      if (called) block(state, mapped, path, "response-constructed");
      if (parent?.kind() === "argument_list" && parent.parent()?.kind() === "class_definition")
        block(state, mapped, path, "subclass");
    } else if (EXCEPTIONS.has(path)) {
      // httpx.HTTPStatusError needs the request and response; the others take a message.
      if (called && path === "requests.HTTPError")
        block(state, mapped, path, "status-error-constructed");
    }
  }
}

function checkCalls(state: State, calls: CallInfo[]) {
  for (const info of calls) {
    const { call, method, style } = info;
    const args = namedChildren(call.field("arguments"));
    const order = (style === "client" ? CLIENT_POSITIONAL : MODULE_POSITIONAL)[method]!;
    let positional = 0;
    for (const arg of args) {
      if (arg.kind() === "list_splat") block(state, arg, `${method}()`, "positional-splat");
      if (
        arg.kind() !== "keyword_argument" &&
        arg.kind() !== "dictionary_splat" &&
        arg.kind() !== "list_splat"
      ) {
        positional++;
        if (positional > order.length)
          block(state, arg, `${method}()`, "too-many-positional-arguments");
      }
    }
    const named = (name: string) => {
      const index = order.indexOf(name);
      const positionalArgs = args.filter(
        (a) => !["keyword_argument", "dictionary_splat", "list_splat"].includes(a.kind()),
      );
      if (index >= 0 && positionalArgs[index])
        return positionalArgs[index]!.kind() === "keyword_argument"
          ? positionalArgs[index]!.field("value")
          : positionalArgs[index];
      return keyword(call, name)?.field("value");
    };
    for (const arg of args) {
      if (arg.kind() !== "keyword_argument") continue;
      const name = arg.field("name")!.text();
      if (
        [
          "url",
          "method",
          "params",
          "headers",
          "cookies",
          "auth",
          "json",
          "files",
          "data",
          "timeout",
          "allow_redirects",
          "stream",
          "verify",
          "cert",
          "proxies",
        ].includes(name)
      )
        continue;
      block(state, arg, `${method}()`, `option-${name}`);
    }
    if (named("hooks")) block(state, call, `${method}()`, "hooks");
    if (style === "client") {
      for (const option of ["verify", "cert", "proxies"]) {
        if (named(option)) block(state, call, `${method}()`, `per-request-${option}`);
      }
    } else {
      if (named("cert")) block(state, call, `${method}()`, "per-request-cert");
      const proxies = named("proxies");
      if (proxies && proxyValue(proxies) === undefined)
        block(state, proxies, `${method}()`, "proxies-by-scheme");
    }
    const hasBody = [...BODY].some((b) => named(b));
    if (style === "imported" && NO_BODY.has(method) && hasBody)
      block(state, call, `${method}()`, "body-on-imported-function");
    const stream = named("stream");
    if (stream && literalBool(stream) !== false) {
      if (literalBool(stream) !== true) block(state, stream, `${method}()`, "stream-not-literal");
      else if (!info.withItem) block(state, call, `${method}()`, "stream-outside-with");
      else if (style === "imported")
        block(state, call, `${method}()`, "stream-on-imported-function");
      else checkStreamBody(state, info);
    } else if (info.withItem) {
      block(state, call, `${method}()`, "response-as-context-manager");
    }
  }
}

/** httpx streams can't be read with `.content`, `.text` or `.json()` until `.read()` is called. */
function checkStreamBody(state: State, info: CallInfo) {
  const name = asTarget(info.withItem!)?.text();
  const withStatement = info.withItem!.ancestors().find((a) => a.kind() === "with_statement");
  const body = withStatement?.field("body");
  if (!name || !body) return;
  for (const attr of body.findAll({
    rule: { kind: "attribute", has: { field: "object", kind: "identifier", regex: `^${name}$` } },
  })) {
    if (["content", "text", "json"].includes(attr.field("attribute")?.text() ?? "")) {
      block(state, attr, "stream=True", "stream-read-whole");
    }
  }
}

/** A Session's assignments right after it's made, which httpx takes as Client arguments. */
function foldedOptions(constructor: Node): { statements: Node[]; options: string[] } {
  const result = { statements: [] as Node[], options: [] as string[] };
  const target = assignedTo(constructor);
  if (!target) return result;
  let statement: Node | null;
  let following: Node[];
  const withStatement =
    constructor.parent()?.kind() === "as_pattern"
      ? constructor.ancestors().find((a) => a.kind() === "with_statement")
      : undefined;
  if (withStatement) {
    following = namedChildren(withStatement.field("body"));
  } else {
    statement = constructor.ancestors().find((a) => a.kind() === "expression_statement") ?? null;
    following = [];
    for (let s = statement?.next(); s; s = s.next()) if (s.isNamed()) following.push(s);
  }
  for (const s of following) {
    const assignment = s.kind() === "expression_statement" ? s.child(0) : undefined;
    const left = assignment?.kind() === "assignment" ? assignment.field("left") : undefined;
    const call = s.kind() === "expression_statement" ? s.child(0) : undefined;
    const receiverOf = (n: Node | null | undefined) =>
      n?.kind() === "attribute" ? n.field("object") : undefined;
    const onTarget = (n: Node | null | undefined) => n?.text() === target.text();
    if (left && left.kind() === "attribute" && onTarget(receiverOf(left))) {
      const attribute = left.field("attribute")!.text();
      if (CLIENT_OPTIONS.has(attribute)) {
        const value = assignment!.field("right")!;
        if (attribute === "proxies") {
          const proxy = proxyValue(value);
          if (proxy === undefined) break;
          result.options.push(`proxy=${proxy}`);
        } else result.options.push(`${attribute}=${value.text()}`);
        result.statements.push(s);
        continue;
      }
      if (CLIENT_SAME.has(attribute)) continue;
      break;
    }
    // `session.headers.update(...)` and the like keep working on httpx.Client.
    if (call?.kind() === "call" && onTarget(receiverOf(receiverOf(call.field("function")))))
      continue;
    break;
  }
  return result;
}

/** The one proxy a `proxies` dict sends everything through, if it does. */
function proxyValue(value: Node): string | undefined {
  if (value.kind() !== "dictionary") return undefined;
  const values = namedChildren(value).map((pair) => pair.field("value")?.text());
  const keys = namedChildren(value).map((pair) => pair.field("key")?.text().replace(/['"]/g, ""));
  if (!values.length || values.some((v) => v === undefined || v !== values[0])) return undefined;
  if (!keys.every((k) => k === "http" || k === "https")) return undefined;
  return values[0];
}

function checkClients(state: State) {
  const folded = new Set<number>();
  for (const call of state.root.findAll({ rule: { kind: "call" } })) {
    if (!isSessionConstructor(call, state)) continue;
    for (const s of foldedOptions(call).statements) folded.add(start(s));
  }
  for (const attr of state.root.findAll({ rule: { kind: "attribute" } })) {
    const receiver = attr.field("object");
    if (!receiver || !known(state.clients, receiver, state)) continue;
    const name = attr.field("attribute")!.text();
    if (CLIENT_SAME.has(name)) continue;
    const statement = attr.ancestors().find((a) => a.kind() === "expression_statement");
    if (statement && folded.has(start(statement))) continue;
    block(
      state,
      attr,
      `Session.${name}`,
      CLIENT_OPTIONS.has(name) ? "client-option-set-later" : "no-httpx-equivalent",
    );
  }
  // A client passed somewhere else can be used in ways this file doesn't show; that's fine.
}

// --- Rewrites ------------------------------------------------------------------------------

/** Text to add `extra` keyword arguments to a call's argument list. */
function appendArguments(argumentList: Node, extra: string[], text: string): Edit | undefined {
  if (!extra.length) return undefined;
  const args = namedChildren(argumentList);
  const last = args.at(-1);
  if (!last) return insertAt(start(argumentList) + 1, extra.join(", "));
  const after = text.slice(end(last), end(argumentList) - 1);
  if (after.includes(",") && after.includes("\n")) {
    const lineStart = text.lastIndexOf("\n", start(last) - 1) + 1;
    const indent = text.slice(lineStart, start(last));
    const comma = end(last) + after.indexOf(",") + 1;
    return insertAt(comma, extra.map((e) => `\n${indent}${e},`).join(""));
  }
  return insertAt(end(last), `, ${extra.join(", ")}`);
}

function removeArgument(arg: Node): Edit {
  for (let n = arg.next(); n; n = n.next()) {
    if (n.isNamed() && n.kind() !== "comment") return replaceRange(start(arg), start(n), "");
  }
  // The last argument goes with the comma before it.
  let from = start(arg);
  for (let p = arg.prev(); p; p = p.prev()) {
    if (p.text() === ",") {
      from = start(p);
      break;
    }
    if (p.isNamed()) break;
  }
  return replaceRange(from, end(arg), "");
}

function isRaw(value: Node): boolean {
  const kind = value.kind();
  if (
    kind === "string" ||
    kind === "concatenated_string" ||
    (kind === "binary_operator" && namedChildren(value).some((c) => c.kind() === "string"))
  )
    return true;
  if (kind === "call") {
    const fn = value.field("function")?.text() ?? "";
    return /(^|\.)dumps$|\.encode$|^bytes$|^str$/.test(fn);
  }
  return false;
}

function convertCall(state: State, info: CallInfo, text: string) {
  const { call, method, style } = info;
  const argumentList = call.field("arguments")!;
  const args = namedChildren(argumentList);
  const order = (style === "client" ? CLIENT_POSITIONAL : MODULE_POSITIONAL)[method]!;
  const kept = new Set(["url", "method"]);
  const present = new Set<string>();
  let positional = 0;
  let hasSplat = false;
  const fn = call.field("function")!;
  done(state, call, `${style === "client" ? "Session" : "requests"}.${method}()`);
  const streaming =
    !!info.withItem && literalBool(keywordValue(call, "stream", order, args)) === true;
  const hasBody = args.some((a) => {
    const name =
      a.kind() === "keyword_argument"
        ? a.field("name")!.text()
        : order[args.filter((x) => x.kind() !== "keyword_argument").indexOf(a)];
    return name !== undefined && BODY.has(name);
  });
  // httpx.get() takes no body, and a stream is opened with httpx.stream("GET", ...).
  const newMethod = streaming ? "stream" : NO_BODY.has(method) && hasBody ? "request" : method;
  if (newMethod !== method) {
    state.edits.push(
      fn.kind() === "attribute" ? fn.field("attribute")!.replace(newMethod) : fn.replace(newMethod),
    );
    if (method !== "request")
      state.edits.push(insertAt(start(argumentList) + 1, `"${method.toUpperCase()}", `));
    done(state, call, streaming ? "stream=True" : `${method}() with a body`);
  }

  for (const arg of args) {
    if (arg.kind() === "dictionary_splat") {
      hasSplat = true;
      continue;
    }
    let name: string;
    let value: Node;
    if (arg.kind() === "keyword_argument") {
      name = arg.field("name")!.text();
      value = arg.field("value")!;
    } else {
      name = order[positional++]!;
      value = arg;
    }
    present.add(name);
    const isPositional = arg.kind() !== "keyword_argument";
    const rename = (to: string) => {
      if (isPositional) state.edits.push(insertAt(start(arg), `${to}=`));
      else if (to !== name) state.edits.push(arg.field("name")!.replace(to));
    };
    if (kept.has(name)) continue;
    if (name === "allow_redirects") {
      rename("follow_redirects");
      done(state, arg, "allow_redirects");
    } else if (name === "data") {
      if (isRaw(value)) {
        rename("content");
        done(state, arg, "data= raw body");
      } else rename("data");
    } else if (name === "stream") {
      state.edits.push(removeArgument(arg));
    } else if (name === "proxies") {
      state.edits.push(arg.replace(`proxy=${proxyValue(value)}`));
      done(state, arg, "proxies");
    } else if (
      name === "timeout" &&
      value.kind() === "tuple" &&
      namedChildren(value).length === 2
    ) {
      const [connect, read] = namedChildren(value);
      if (isPositional) state.edits.push(insertAt(start(arg), "timeout="));
      state.edits.push(
        value.replace(`${ref(state, "Timeout")}(${read!.text()}, connect=${connect!.text()})`),
      );
      done(state, arg, "timeout tuple");
    } else if (
      name === "timeout" &&
      (value.kind() === "identifier" || value.kind() === "attribute") &&
      assignsPair(state.root, value.text())
    ) {
      // httpx takes a number or httpx.Timeout, not a (connect, read) pair, and the name may hold either.
      const v = value.text();
      if (isPositional) state.edits.push(insertAt(start(arg), "timeout="));
      state.edits.push(
        value.replace(
          `${ref(state, "Timeout")}(${v}[1], connect=${v}[0]) if isinstance(${v}, tuple) else ${v}`,
        ),
      );
      done(state, arg, "timeout pair in a variable");
    } else if (SAME_OPTIONS.has(name) || name === "verify") {
      rename(name);
    }
  }

  // requests follows redirects and waits forever by default; httpx doesn't and has a 5 s timeout.
  const defaults: string[] = [];
  const methodText =
    method === "request"
      ? namedChildren(argumentList)[0]?.text().replace(/['"]/g, "").toLowerCase()
      : method;
  if (style !== "client") {
    if (!present.has("allow_redirects") && methodText !== "head")
      defaults.push("follow_redirects=True");
    if (!present.has("timeout")) defaults.push("timeout=None");
  } else if (methodText === "head" && !present.has("allow_redirects")) {
    defaults.push("follow_redirects=False");
  }
  if (defaults.length && hasSplat) {
    const splat = args.find((a) => a.kind() === "dictionary_splat")!;
    const inner = namedChildren(splat)[0]!;
    const merged = defaults.map((d) => {
      const [k, v] = d.split("=");
      return `"${k}": ${v}`;
    });
    state.edits.push(splat.replace(`**{${merged.join(", ")}, **${inner.text()}}`));
    review(state, splat, `${method}()`, "kwargs-passed-through");
  } else {
    const edit = appendArguments(argumentList, defaults, text);
    if (edit) state.edits.push(edit);
  }
}

/** Whether the file assigns a two-item tuple to `name` (`TIMEOUT` or `self.timeout`). */
function assignsPair(root: Node, name: string): boolean {
  return root.findAll({ rule: { kind: "assignment" } }).some((a) => {
    if (a.field("left")?.text() !== name) return false;
    const right = a.field("right");
    return right?.kind() === "tuple" && namedChildren(right).length === 2;
  });
}

function keywordValue(call: Node, name: string, order: string[], args: Node[]): Node | undefined {
  const index = order.indexOf(name);
  const positional = args.filter(
    (a) => a.kind() !== "keyword_argument" && a.kind() !== "dictionary_splat",
  );
  if (index >= 0 && positional[index]) return positional[index];
  return keyword(call, name)?.field("value") ?? undefined;
}

function convertClients(state: State, text: string) {
  for (const call of state.root.findAll({ rule: { kind: "call" } })) {
    if (!isSessionConstructor(call, state)) continue;
    const { statements, options } = foldedOptions(call);
    const args = ["follow_redirects=True", "timeout=None", ...options];
    state.edits.push(insertAt(start(call.field("arguments")!) + 1, args.join(", ")));
    for (const s of statements) {
      const lineStart = text.lastIndexOf("\n", start(s) - 1) + 1;
      const stop = text[end(s)] === "\n" ? end(s) + 1 : end(s);
      state.edits.push(replaceRange(lineStart, stop, ""));
    }
    done(state, call, "Session()");
  }
}

const NO_PARENS = new Set([
  "if_statement",
  "elif_clause",
  "while_statement",
  "boolean_operator",
  "assert_statement",
  "return_statement",
  "assignment",
  "keyword_argument",
  "argument_list",
  "expression_statement",
]);

function convertResponses(state: State, calls: CallInfo[]) {
  const callStarts = new Set(calls.map((c) => start(c.call)));
  for (const attr of state.root.findAll({ rule: { kind: "attribute" } })) {
    const receiver = attr.field("object")!;
    const name = attr.field("attribute")!.text();
    const sure = isResponse(receiver, state, callStarts);
    if (!sure) {
      if (
        name === "iter_content" ||
        name === "apparent_encoding" ||
        (name === "ok" && state.names.statements.length)
      ) {
        review(state, attr, `.${name}`, "maybe-a-response");
      }
      if (name === "response" && receiver.kind() === "identifier") {
        const error = state.errors.get(start(scopeOf(attr, state.root)))?.get(receiver.text());
        if (error === false)
          block(state, attr, "e.response", "only-HTTPStatusError-has-a-response");
      }
      continue;
    }
    const nameNode = attr.field("attribute")!;
    const parent = attr.parent();
    if (name === "ok") {
      if (parent?.kind() === "not_operator") {
        state.edits.push(replaceRange(start(parent), start(attr), ""));
        state.edits.push(nameNode.replace("is_error"));
      } else if (
        parent &&
        NO_PARENS.has(parent.kind()) &&
        !(parent.kind() === "assignment" && start(parent.field("left")!) === start(attr))
      ) {
        state.edits.push(insertAt(start(attr), "not "));
        state.edits.push(nameNode.replace("is_error"));
      } else {
        state.edits.push(insertAt(start(attr), "(not "));
        state.edits.push(nameNode.replace("is_error"));
        state.edits.push(insertAt(end(attr), ")"));
      }
      done(state, attr, ".ok");
    } else if (name === "reason") {
      state.edits.push(nameNode.replace("reason_phrase"));
      done(state, attr, ".reason");
    } else if (name === "url") {
      const inStr =
        parent?.kind() === "argument_list" &&
        parent.parent()?.field("function")?.text() === "str" &&
        namedChildren(parent).length === 1;
      const target =
        parent?.kind() === "assignment" && start(parent.field("left")!) === start(attr);
      if (inStr || target || parent?.kind() === "interpolation") continue;
      state.edits.push(insertAt(start(attr), "str("));
      state.edits.push(insertAt(end(attr), ")"));
      done(state, attr, ".url");
    } else if (name === "iter_content" && parent?.kind() === "call") {
      const decode = keyword(parent, "decode_unicode");
      const decodeValue = literalBool(decode?.field("value"));
      if (decode && decodeValue === undefined) {
        review(state, attr, ".iter_content()", "decode_unicode-not-literal");
        continue;
      }
      state.edits.push(nameNode.replace(decodeValue ? "iter_text" : "iter_bytes"));
      if (decode) state.edits.push(removeArgument(decode));
      done(state, attr, ".iter_content()");
    } else if (name === "iter_lines" && parent?.kind() === "call") {
      const args = namedChildren(parent.field("arguments"));
      const decode = keyword(parent, "decode_unicode");
      if (args.length === 1 && decode && literalBool(decode.field("value")) === true) {
        state.edits.push(removeArgument(decode));
        done(state, attr, ".iter_lines()");
      } else review(state, attr, ".iter_lines()", "httpx-yields-str-lines");
    } else if (RESPONSE_MISSING[name]) {
      block(state, attr, `.${name}`, RESPONSE_MISSING[name]!);
    }
  }
}

/** Calls on objects this file can't identify that pass requests-only options. */
function unknownReceivers(state: State, calls: CallInfo[]) {
  const callStarts = new Set(calls.map((c) => start(c.call)));
  for (const call of state.root.findAll({ rule: { kind: "call" } })) {
    if (callStarts.has(start(call))) continue;
    const fn = call.field("function");
    if (fn?.kind() !== "attribute" || !FUNCTIONS.has(fn.field("attribute")?.text() ?? "")) continue;
    const options = ["allow_redirects", "stream", "verify", "proxies", "hooks", "cert"].filter(
      (o) => keyword(call, o),
    );
    if (options.length)
      review(
        state,
        call,
        `${fn.field("attribute")!.text()}()`,
        `unknown-client-with-${options[0]}`,
      );
  }
}

/** `mock.patch("pkg.mod.requests.get")` and `monkeypatch.setattr(mod.requests, ...)` keep pointing at requests. */
function mockTargets(state: State) {
  for (const attr of state.root.findAll({ rule: { kind: "attribute" } })) {
    if (attr.field("attribute")?.text() !== "requests") continue;
    if (pathOf(attr.field("object"), state)) continue;
    review(state, attr, "mock target", "patches-requests");
  }
  for (const s of state.root.findAll({ rule: { kind: "string" } })) {
    const content = s.text().slice(1, -1);
    if (
      /(^|\.)requests\.[A-Za-z_]/.test(content) &&
      /patch/.test(s.parent()?.parent()?.text().slice(0, 40) ?? "")
    ) {
      review(state, s, "mock target", "patches-requests");
    }
  }
}

// --- Driver --------------------------------------------------------------------------------

/** Merges zero-width inserts that share a position, and folds an insert into a replace that starts there. */
function mergeEdits(list: Edit[]): Edit[] {
  const sorted = [...list].sort(
    (a, b) => a.startPos - b.startPos || a.endPos - a.startPos - (b.endPos - b.startPos),
  );
  const result: Edit[] = [];
  for (const edit of sorted) {
    const last = result.at(-1);
    if (last && last.startPos === edit.startPos && last.endPos === last.startPos) {
      result[result.length - 1] = {
        startPos: last.startPos,
        endPos: edit.endPos,
        insertedText: last.insertedText + edit.insertedText,
      };
      continue;
    }
    if (last && edit.startPos < last.endPos)
      throw new Error(`overlapping edits at ${edit.startPos}`);
    result.push(edit);
  }
  return result;
}

/** Moves one file to httpx. With `write` false it only reports what it would do. */
export function migrate(file: WorkflowFile, write = true): Change[] | undefined {
  const hasRequests = /\brequests\b/.test(file.text);
  const mentionsResponseOnly = /iter_content|apparent_encoding/.test(file.text);
  if (!hasRequests && !mentionsResponseOnly) return;
  let root = parse<Python>(file).root();
  const names = requestsNames(root);
  const state: State = {
    names,
    edits: [],
    changes: [],
    blockers: [],
    moduleStyle: [...names.modules.keys()].length > 0,
    needs: new Set(),
    needsModule: false,
    clients: new Map(),
    responses: new Map(),
    errors: new Map(),
    root,
  };

  if (!names.statements.length) {
    // No requests import: only point out response code that may come from a converted module.
    for (const attr of root.findAll({ rule: { kind: "attribute" } })) {
      const name = attr.field("attribute")?.text();
      if (name === "iter_content" || name === "apparent_encoding")
        review(state, attr, `.${name}`, "maybe-a-response");
    }
    mockTargets(state);
    return state.changes.length ? state.changes : undefined;
  }

  for (const statement of root.findAll({
    rule: { any: [{ kind: "import_statement" }, { kind: "import_from_statement" }] },
  })) {
    const modules =
      statement.kind() === "import_from_statement"
        ? [statement.field("module_name")?.text() ?? ""]
        : namedChildren(statement).map((c) =>
            c.kind() === "aliased_import" ? (c.field("name")?.text() ?? "") : c.text(),
          );
    const mock = modules.find((m) => MOCK_LIBRARIES.test(m));
    if (mock) block(state, statement, mock, "test-double-for-requests");
  }

  collectClients(state);
  const calls = requestCalls(state);
  collectResponses(state, calls);
  checkNames(state);
  checkCalls(state, calls);
  checkClients(state);
  if (state.blockers.length) return state.blockers;

  const text = file.text;
  for (const info of calls) convertCall(state, info, text);
  convertClients(state, text);
  convertResponses(state, calls);
  // httpx responses and errors lack these attributes, so the file would fail where it uses them.
  if (state.blockers.length) return state.blockers;
  unknownReceivers(state, calls);
  mockTargets(state);

  try {
    if (state.edits.length) root = root.edited(mergeEdits(state.edits));
  } catch (error) {
    return [{ rule: "file", line: 1, skipped: `internal-${String(error)}`, blocks: true }];
  }
  root = rebuildImports(root, state.needs, state.needsModule, (path, node) => {
    // Session and Response are counted where they're used as clients and responses.
    if (!/^requests\.(Session|session|stream)$/.test(path))
      state.changes.push({ rule: path, line: line(node) });
  });
  if (write && root.text() !== file.text) file.write(root.text());
  return state.changes.length ? state.changes : undefined;
}

const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
