import { parse } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";
import type { FileCallback } from "codemod/workflow";
import { type Clients, constructed, findClients, keyOf } from "./clients.ts";
import { DYNAMODB_OPERATIONS, S3_OPERATIONS } from "./operations.ts";
import { type Rewrite, type Sub, render } from "./render.ts";
import {
  type Kind,
  type Node,
  type Ref,
  type V2Binding,
  findKinds,
  kindOf,
  namedChildren,
  refOf,
  refOfPath,
  unquote,
  v2Bindings,
} from "./v2.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why it was left for a person to finish. */
  skipped?: string;
}

const PACKAGES = {
  s3: "@aws-sdk/client-s3",
  dynamodb: "@aws-sdk/client-dynamodb",
  doc: "@aws-sdk/lib-dynamodb",
  storage: "@aws-sdk/lib-storage",
  presigner: "@aws-sdk/s3-request-presigner",
  util: "@aws-sdk/util-dynamodb",
} as const;
const PACKAGE_ORDER: string[] = Object.values(PACKAGES);

const CLIENT_CLASS: Record<Kind, string> = {
  s3: "S3Client",
  dynamodb: "DynamoDBClient",
  doc: "DynamoDBDocumentClient",
};
const SERVICE: Record<Kind, string> = { s3: "S3", dynamodb: "DynamoDB", doc: "DocumentClient" };

const DOC_COMMANDS: Record<string, string> = {
  get: "Get",
  put: "Put",
  update: "Update",
  delete: "Delete",
  query: "Query",
  scan: "Scan",
  batchGet: "BatchGet",
  batchWrite: "BatchWrite",
  transactGet: "TransactGet",
  transactWrite: "TransactWrite",
};

// Commands that both @aws-sdk/client-dynamodb and @aws-sdk/lib-dynamodb export.
const SHARED_DYNAMODB_COMMANDS = new Set([
  "Query",
  "Scan",
  "ExecuteStatement",
  "BatchExecuteStatement",
  "ExecuteTransaction",
]);

// DocumentClient types and their lib-dynamodb names.
const DOC_TYPES: Record<string, string> = {
  GetItemInput: "GetCommandInput",
  GetItemOutput: "GetCommandOutput",
  PutItemInput: "PutCommandInput",
  PutItemOutput: "PutCommandOutput",
  UpdateItemInput: "UpdateCommandInput",
  UpdateItemOutput: "UpdateCommandOutput",
  DeleteItemInput: "DeleteCommandInput",
  DeleteItemOutput: "DeleteCommandOutput",
  QueryInput: "QueryCommandInput",
  QueryOutput: "QueryCommandOutput",
  ScanInput: "ScanCommandInput",
  ScanOutput: "ScanCommandOutput",
  BatchGetItemInput: "BatchGetCommandInput",
  BatchGetItemOutput: "BatchGetCommandOutput",
  BatchWriteItemInput: "BatchWriteCommandInput",
  BatchWriteItemOutput: "BatchWriteCommandOutput",
  TransactGetItemsInput: "TransactGetCommandInput",
  TransactGetItemsOutput: "TransactGetCommandOutput",
  TransactWriteItemsInput: "TransactWriteCommandInput",
  TransactWriteItemsOutput: "TransactWriteCommandOutput",
};
// v2 declares these as maps of `any`.
const DOC_PLAIN_TYPES: Record<string, string> = {
  AttributeMap: "Record<string, any>",
  Key: "Record<string, any>",
  PutItemInputAttributeMap: "Record<string, any>",
  ItemList: "Record<string, any>[]",
};

// Client options that keep their name and meaning in v3.
const SAME_CONFIG = new Set([
  "region",
  "endpoint",
  "credentials",
  "useAccelerateEndpoint",
  "customUserAgent",
  "endpointDiscoveryEnabled",
]);
const RENAMED_CONFIG: Record<string, string> = {
  s3ForcePathStyle: "forcePathStyle",
  sslEnabled: "tls",
  useDualstack: "useDualstackEndpoint",
  s3UseArnRegion: "useArnRegion",
};
const CREDENTIAL_KEYS = ["accessKeyId", "secretAccessKey", "sessionToken"];

// v2's DocumentClient drops undefined values and turns class instances into maps; v3 throws on both by default.
const V2_MARSHALL_OPTIONS = "convertClassInstanceToMap: true, removeUndefinedValues: true";

const FUNCTIONS = new Set([
  "arrow_function",
  "function_expression",
  "function",
  "function_declaration",
  "method_definition",
  "generator_function",
  "generator_function_declaration",
]);

interface State {
  source: string;
  rewrites: Rewrite[];
  changes: Change[];
  /** Package → imported name → local name and whether only types use it. */
  needs: Map<string, Map<string, { local: string; typeOnly: boolean }>>;
  names: Map<string, Ref>;
  clients: Clients;
  /** The file uses both DynamoDB clients, so low-level commands that share a name get a prefix. */
  aliasLowLevel: boolean;
  typescript: boolean;
  reportedErrors: Set<number>;
}

const line = (node: Node) => node.range().start.line + 1;
const span = (node: Node) => ({ start: node.range().start.index, end: node.range().end.index });
const upperFirst = (s: string) => s[0]!.toUpperCase() + s.slice(1);

function skip(state: State, node: Node, rule: string, reason: string) {
  state.changes.push({ rule, line: line(node), skipped: reason });
}

function rewrite(
  state: State,
  node: Node | { start: number; end: number },
  build: (sub: Sub) => string,
) {
  const range = "range" in node ? span(node) : node;
  state.rewrites.push({ ...range, build });
}

function need(
  state: State,
  pkg: string,
  name: string,
  options: { typeOnly?: boolean; local?: string } = {},
) {
  const names = state.needs.get(pkg) ?? new Map();
  state.needs.set(pkg, names);
  const known = names.get(name);
  const typeOnly = (known?.typeOnly ?? true) && (options.typeOnly ?? false);
  names.set(name, { local: options.local ?? name, typeOnly });
  return options.local ?? name;
}

/** The command class for a v2 operation, imported where it comes from. */
function command(state: State, kind: Kind, op: string): string | null {
  if (kind === "doc") {
    const base = DOC_COMMANDS[op];
    return base ? need(state, PACKAGES.doc, `${base}Command`) : null;
  }
  const operations = kind === "s3" ? S3_OPERATIONS : DYNAMODB_OPERATIONS;
  if (!operations.has(op)) return null;
  const base = upperFirst(op);
  const name = `${base}Command`;
  if (kind === "dynamodb" && state.aliasLowLevel && SHARED_DYNAMODB_COMMANDS.has(base)) {
    return need(state, PACKAGES.dynamodb, name, { local: `DynamoDB${name}` });
  }
  return need(state, PACKAGES[kind], name);
}

function enclosingFunction(node: Node): Node | null {
  return node.ancestors().find((a) => FUNCTIONS.has(a.kind())) ?? null;
}

const sameFunction = (a: Node, b: Node) =>
  (enclosingFunction(a)?.id() ?? -1) === (enclosingFunction(b)?.id() ?? -1);

const isFunction = (node: Node | undefined) =>
  !!node &&
  (node.kind() === "arrow_function" ||
    node.kind() === "function_expression" ||
    node.kind() === "function");

/** `await x` in a place where the result is then read as an object needs parentheses. */
function awaited(node: Node, text: string): string {
  const parent = node.parent();
  const operand =
    (parent?.kind() === "member_expression" && parent.field("object")?.id() === node.id()) ||
    (parent?.kind() === "subscript_expression" && parent.field("object")?.id() === node.id()) ||
    (parent?.kind() === "call_expression" && parent.field("function")?.id() === node.id());
  return operand ? `(await ${text})` : `await ${text}`;
}

type Form =
  | { type: "promise"; target: Node }
  | { type: "callback"; callback: Node | null }
  | { type: "skip"; reason: string };

/** How a v2 call is used: through `.promise()`, with a callback, or as a request object. */
function formOf(call: Node, args: Node[]): Form {
  const parent = call.parent();
  if (parent?.kind() === "member_expression" && parent.field("object")?.id() === call.id()) {
    const property = parent.field("property")?.text();
    const outer = parent.parent();
    if (
      property === "promise" &&
      outer?.kind() === "call_expression" &&
      outer.field("function")?.id() === parent.id() &&
      namedChildren(outer.field("arguments")).length === 0
    ) {
      return { type: "promise", target: outer };
    }
    if (property === "createReadStream")
      return { type: "skip", reason: "read-stream-is-the-v3-body" };
    return { type: "skip", reason: "request-object" };
  }
  // The call's value is not used: a statement, or the body of an arrow function such as a promise executor.
  const unused =
    parent?.kind() === "expression_statement" ||
    (parent?.kind() === "arrow_function" && parent.field("body")?.id() === call.id());
  if (unused) {
    const last = args.at(-1);
    if (args.length === 2 || (args.length === 1 && isFunction(last)))
      return { type: "callback", callback: last ?? null };
    return { type: "skip", reason: "never-sent" };
  }
  return { type: "skip", reason: "request-object" };
}

/** Errors read as `err.code` or `err.statusCode` around a rewritten call: v3 errors use `name` and `$metadata`. */
function errorReads(state: State, call: Node, callback: Node | null) {
  const report = (body: Node | null | undefined, param: Node | null | undefined) => {
    if (!body || param?.kind() !== "identifier") return;
    for (const read of body.findAll({ rule: { kind: "member_expression" } })) {
      const property = read.field("property")?.text();
      if (read.field("object")?.text() !== param.text()) continue;
      if (property !== "code" && property !== "statusCode") continue;
      if (state.reportedErrors.has(read.range().start.index)) continue;
      state.reportedErrors.add(read.range().start.index);
      skip(
        state,
        read,
        `error.${property}`,
        property === "code" ? "v3-errors-use-name" : "v3-errors-use-metadata",
      );
    }
  };
  if (callback) {
    const params = callback.field("parameters" as never) as Node | null;
    const first = params ? namedChildren(params)[0] : callback.field("parameter" as never);
    report(
      callback.field("body" as never),
      first?.kind() === "required_parameter" ? first.field("pattern") : first,
    );
    return;
  }
  const at = call.range().start.index;
  const tries = call.ancestors().filter((a) => a.kind() === "try_statement");
  const inside = tries.find((t) => {
    const body = t.field("body");
    return body && body.range().start.index <= at && at < body.range().end.index;
  });
  const handler = inside?.field("handler");
  if (handler) report(handler.field("body"), handler.field("parameter"));
  const parent = call.parent();
  if (parent?.kind() === "member_expression" && parent.field("property")?.text() === "catch") {
    const catcher = namedChildren(parent.parent()?.field("arguments"))[0];
    if (isFunction(catcher)) errorReads(state, catcher!, catcher!);
  }
}

/** `data.Body.toString()` after `const data = await s3.getObject(p).promise()`. */
function bodyUses(state: State, target: Node) {
  const report = (node: Node) => skip(state, node, "S3.getObject Body", "body-is-a-stream");
  const outer = target.parent();
  if (outer?.kind() !== "await_expression") return report(target);
  const holder = outer.parent();
  const scope = enclosingFunction(outer) ?? outer.getRoot().root();
  const after = outer.range().end.index;

  const readBody = (body: Node) => {
    let value = body;
    if (value.parent()?.kind() === "non_null_expression") value = value.parent()!;
    const member = value.parent();
    const call = member?.parent();
    if (
      member?.kind() === "member_expression" &&
      member.field("object")?.id() === value.id() &&
      member.field("property")?.text() === "toString" &&
      call?.kind() === "call_expression" &&
      call.field("function")?.id() === member.id() &&
      sameFunction(call, outer)
    ) {
      const optional = member.children().some((c) => c.kind() === "optional_chain") ? "?." : ".";
      rewrite(state, call, (sub) =>
        awaited(
          call,
          `${sub(span(value))}${optional}transformToString${sub(span(call.field("arguments")!))}`,
        ),
      );
      state.changes.push({ rule: "S3.getObject Body.toString()", line: line(call) });
    } else report(body);
  };

  if (holder?.kind() === "parenthesized_expression") {
    const body = holder.parent();
    if (body?.kind() === "member_expression" && body.field("property")?.text() === "Body")
      return readBody(body);
    return report(target);
  }
  const name =
    holder?.kind() === "variable_declarator"
      ? holder.field("name")
      : holder?.kind() === "assignment_expression"
        ? holder.field("left")
        : null;
  if (name?.kind() === "identifier") {
    for (const read of scope.findAll({ rule: { kind: "member_expression" } })) {
      if (read.range().start.index < after) continue;
      if (read.field("object")?.text() !== name.text() || read.field("property")?.text() !== "Body")
        continue;
      if (read.field("object")?.kind() !== "identifier") continue;
      readBody(read);
    }
    return;
  }
  if (name?.kind() === "object_pattern") {
    let local: string | null = null;
    for (const part of namedChildren(name)) {
      if (part.kind() === "shorthand_property_identifier_pattern" && part.text() === "Body")
        local = "Body";
      if (part.kind() === "pair_pattern" && part.field("key")?.text() === "Body") {
        local = part.field("value")?.kind() === "identifier" ? part.field("value")!.text() : null;
        if (!local) return report(part);
      }
    }
    if (!local) return;
    for (const use of scope.findAll({ rule: { kind: "identifier", regex: `^${local}$` } })) {
      if (use.range().start.index < after) continue;
      readBody(use);
    }
    return;
  }
  report(target);
}

/** Removes one item of a comma-separated list (object, pattern or import list), with its comma. */
function removeItem(state: State, item: Node, items: Node[]) {
  const i = items.findIndex((x) => x.id() === item.id());
  const next = items[i + 1];
  const previous = items[i - 1];
  if (next) rewrite(state, { start: span(item).start, end: span(next).start }, () => "");
  else if (previous) rewrite(state, { start: span(previous).end, end: span(item).end }, () => "");
  else rewrite(state, item, () => "");
}

const keyName = (item: Node): string | null => {
  if (item.kind() === "shorthand_property_identifier") return item.text();
  if (item.kind() !== "pair") return null;
  const key = item.field("key");
  return key?.kind() === "property_identifier" ? key.text() : unquote(key);
};
const valueOf = (item: Node): Node | null => (item.kind() === "pair" ? item.field("value") : item);

/**
 * Rewrites the options of a v2 client in place. Returns the DocumentClient options it took out,
 * and whether any option is left.
 */
function clientOptions(state: State, object: Node, kind: Kind, rule: string) {
  const items = namedChildren(object);
  const doc: { marshall: string[]; unmarshall: string[]; service: Node | null } = {
    marshall: [],
    unmarshall: [],
    service: null,
  };
  let removed = 0;
  const remove = (item: Node) => {
    removeItem(state, item, items);
    removed++;
  };
  const credentials = items.filter((item) => CREDENTIAL_KEYS.includes(keyName(item) ?? ""));
  const hasCredentials = items.some((item) => keyName(item) === "credentials");

  for (const item of items) {
    if (item.kind() === "spread_element") {
      skip(state, item, rule, "options-spread");
      continue;
    }
    const key = keyName(item);
    const value = valueOf(item);
    if (!key || !value) {
      skip(state, item, rule, "option-not-a-property");
      continue;
    }
    if (kind === "doc" && key === "convertEmptyValues") {
      doc.marshall.push(`convertEmptyValues: ${value.text()}`);
      remove(item);
    } else if (kind === "doc" && key === "wrapNumbers") {
      doc.unmarshall.push(`wrapNumbers: ${value.text()}`);
      remove(item);
    } else if (kind === "doc" && key === "service") {
      doc.service = value;
      remove(item);
    } else if (key === "params") {
      skip(state, item, rule, "bound-params");
    } else if (key === "apiVersion") {
      remove(item);
    } else if (key === "signatureVersion" && /^["'`]v4["'`]$/.test(value.text())) {
      remove(item);
    } else if (key === "maxRetries") {
      const n = value.kind() === "number" ? Number(value.text()) : null;
      rewrite(state, item, (sub) =>
        n !== null && Number.isInteger(n)
          ? `maxAttempts: ${n + 1}`
          : `maxAttempts: ${value.kind() === "identifier" || value.kind() === "member_expression" ? sub(span(value)) : `(${sub(span(value))})`} + 1`,
      );
    } else if (RENAMED_CONFIG[key]) {
      const renamed = RENAMED_CONFIG[key]!;
      rewrite(state, item.kind() === "pair" ? item.field("key")! : item, () =>
        item.kind() === "pair" ? renamed : `${renamed}: ${key}`,
      );
    } else if (CREDENTIAL_KEYS.includes(key) && !hasCredentials) {
      if (item.id() === credentials[0]!.id()) {
        rewrite(state, item, (sub) => {
          const pairs = credentials.map((c) => {
            const v = valueOf(c)!;
            return c.kind() === "shorthand_property_identifier"
              ? c.text()
              : `${keyName(c)}: ${sub(span(v))}`;
          });
          return `credentials: { ${pairs.join(", ")} }`;
        });
        // The other credential keys are folded into this one.
        for (const other of credentials.slice(1)) {
          const i = items.findIndex((x) => x.id() === other.id());
          const prev = items[i - 1]!;
          rewrite(state, { start: span(prev).end, end: span(other).end }, () => "");
        }
        removed += credentials.length - 1;
      }
    } else if (SAME_CONFIG.has(key)) {
      if (value.kind() === "new_expression") skip(state, value, rule, `${key}-object`);
    } else if (key === "logger" && value.text() === "console") {
      // v3 calls console.debug/info/warn/error, which console has.
    } else {
      skip(state, item, rule, `option:${key}`);
    }
  }
  const comments = object.children().some((c) => c.kind() === "comment");
  return { doc, empty: removed === items.length && !comments };
}

/**
 * Options built in a variable with a `params` key: v2 adds those parameters to every call, v3 has
 * no such option, so each call needs them written out.
 */
function bindsParams(options: Node): boolean {
  if (options.kind() !== "identifier") return false;
  const scope = enclosingFunction(options) ?? options.getRoot().root();
  return scope.findAll({ rule: { kind: "variable_declarator" } }).some((declarator) => {
    const value = declarator.field("value");
    return (
      declarator.field("name")?.text() === options.text() &&
      value?.kind() === "object" &&
      namedChildren(value).some((item) => keyName(item) === "params")
    );
  });
}

function constructor(state: State, node: Node, kind: Kind) {
  const rule = `new ${SERVICE[kind]}`;
  const args = namedChildren(node.field("arguments"));
  const options = args[0];
  let doc = { marshall: [] as string[], unmarshall: [] as string[], service: null as Node | null };
  let empty = !options;
  if (args.length > 1) return skip(state, node, rule, "extra-arguments");
  if (options?.kind() === "object") {
    const result = clientOptions(state, options, kind, rule);
    doc = result.doc;
    empty = result.empty;
  } else if (options) {
    skip(state, options, rule, bindsParams(options) ? "bound-params" : "options-not-checked");
  }
  const clientClass = need(
    state,
    kind === "s3" ? PACKAGES.s3 : PACKAGES.dynamodb,
    kind === "s3" ? "S3Client" : "DynamoDBClient",
  );
  state.changes.push({ rule, line: line(node) });
  if (kind !== "doc") {
    rewrite(state, node, (sub) => `new ${clientClass}(${empty ? "" : sub(span(options!))})`);
    return;
  }
  const from = need(state, PACKAGES.doc, "DynamoDBDocumentClient");
  const marshall = [V2_MARSHALL_OPTIONS, ...doc.marshall].join(", ");
  const unmarshall = doc.unmarshall.length > 0;
  const lineStart = state.source.lastIndexOf("\n", span(node).start) + 1;
  const indent = /^[ \t]*/.exec(state.source.slice(lineStart))![0];
  rewrite(state, node, (sub) => {
    const client = doc.service
      ? sub(span(doc.service))
      : `new ${clientClass}(${empty ? "" : sub(span(options!))})`;
    const settings = [`marshallOptions: { ${marshall} },`];
    if (unmarshall) settings.push(`unmarshallOptions: { ${doc.unmarshall.join(", ")} },`);
    return `${from}.from(${client}, {\n${settings.map((o) => `${indent}  ${o}`).join("\n")}\n${indent}})`;
  });
}

/** Types such as `AWS.S3`, `DocumentClient.QueryInput` or `S3.Types.GetObjectRequest`. */
function types(state: State, root: Node) {
  const report = (node: Node, name: string) => skip(state, node, `type ${name}`, "no-v3-type");
  for (const node of findKinds(root, ["type_identifier", "nested_type_identifier"])) {
    if (node.parent()?.kind() === "nested_type_identifier") continue;
    const path = node
      .text()
      .split(".")
      .map((s) => s.trim());
    const ref = refOfPath(path, state.names);
    const kind = kindOf(ref);
    if (kind) {
      const name = need(
        state,
        kind === "s3" ? PACKAGES.s3 : kind === "dynamodb" ? PACKAGES.dynamodb : PACKAGES.doc,
        CLIENT_CLASS[kind],
      );
      rewrite(state, node, () => name);
      state.changes.push({ rule: "types", line: line(node) });
      continue;
    }
    if (path.length < 2) continue;
    const owner = refOfPath(path.slice(0, -1), state.names);
    const ownerKind = kindOf(owner);
    const last = path.at(-1)!;
    if (!ownerKind) {
      if (owner?.t === "sdk" && (last === "AWSError" || last === "Request" || last === "Response"))
        report(node, path.join("."));
      continue;
    }
    const mapped = modelType(state, ownerKind, last);
    if (!mapped) {
      report(node, path.join("."));
      continue;
    }
    rewrite(state, node, () => mapped);
    state.changes.push({ rule: "types", line: line(node) });
  }
}

function modelType(state: State, kind: Kind, name: string): string | null {
  if (kind === "doc") {
    if (DOC_PLAIN_TYPES[name]) return DOC_PLAIN_TYPES[name]!;
    const mapped = DOC_TYPES[name];
    return mapped ? need(state, PACKAGES.doc, mapped, { typeOnly: true }) : null;
  }
  const pkg = PACKAGES[kind];
  if (name === "ClientConfiguration") {
    return need(state, pkg, kind === "s3" ? "S3ClientConfig" : "DynamoDBClientConfig", {
      typeOnly: true,
    });
  }
  if (kind === "dynamodb" && name === "AttributeValue")
    return need(state, pkg, "AttributeValue", { typeOnly: true });
  if (kind === "dynamodb" && (name === "AttributeMap" || name === "Key")) {
    return `Record<string, ${need(state, pkg, "AttributeValue", { typeOnly: true })}>`;
  }
  const match = /^(\w+?)(Request|Input|Output)$/.exec(name);
  if (!match) return null;
  const operations = kind === "s3" ? S3_OPERATIONS : DYNAMODB_OPERATIONS;
  const base = match[1]!;
  if (!operations.has(base[0]!.toLowerCase() + base.slice(1))) return null;
  const suffix = match[2] === "Output" ? "CommandOutput" : "CommandInput";
  const typeName = `${base}${suffix}`;
  if (kind === "dynamodb" && state.aliasLowLevel && SHARED_DYNAMODB_COMMANDS.has(base)) {
    return need(state, pkg, typeName, { typeOnly: true, local: `DynamoDB${typeName}` });
  }
  return need(state, pkg, typeName, { typeOnly: true });
}

function receiverKind(state: State, receiver: Node | null): Kind | null {
  if (!receiver) return null;
  const made = constructed(receiver, state.names);
  if (made) return made;
  const key = keyOf(receiver);
  return key ? (state.clients.get(key) ?? null) : null;
}

const ALL_OPERATIONS = new Set([
  ...S3_OPERATIONS,
  ...DYNAMODB_OPERATIONS,
  ...Object.keys(DOC_COMMANDS),
  "upload",
  "getSignedUrlPromise",
]);

function clientCall(state: State, call: Node, receiver: Node, op: string, kind: Kind) {
  const rule = `${SERVICE[kind]}.${op}`;
  const args = namedChildren(call.field("arguments"));
  const form = formOf(call, args);

  if (kind === "doc" && op === "createSet") {
    if (args.length !== 1) return skip(state, call, rule, "set-options");
    rewrite(state, call, (sub) => `new Set(${sub(span(args[0]!))})`);
    state.changes.push({ rule, line: line(call) });
    return;
  }
  if (kind === "s3" && op === "upload") {
    if (form.type !== "promise")
      return skip(
        state,
        call,
        rule,
        form.type === "callback" ? "upload-callback" : "upload-events",
      );
    if (args.length < 1 || args.length > 2) return skip(state, call, rule, "upload-arguments");
    const upload = need(state, PACKAGES.storage, "Upload");
    const options = args[1];
    rewrite(state, form.target, (sub) => {
      let extra = "";
      if (options?.kind() === "object") {
        const inner = sub({ start: span(options).start + 1, end: span(options).end - 1 })
          .trim()
          .replace(/,$/, "");
        if (inner) extra = `, ${inner}`;
      } else if (options) extra = `, ...${sub(span(options))}`;
      return `new ${upload}({ client: ${sub(span(receiver))}, params: ${sub(span(args[0]!))}${extra} }).done()`;
    });
    state.changes.push({ rule, line: line(call) });
    errorReads(state, form.target, null);
    return;
  }
  if (kind === "s3" && op === "getSignedUrlPromise") {
    const operation = unquote(args[0]);
    const params = args[1];
    const cmd = operation ? command(state, "s3", operation) : null;
    if (!cmd) return skip(state, call, rule, "presign-operation-not-a-literal");
    if (params && params.kind() !== "object")
      return skip(state, call, rule, "presign-params-not-literal");
    const items = namedChildren(params);
    const expires = items.find((i) => keyName(i) === "Expires");
    if (expires) removeItem(state, expires, items);
    const presign = need(state, PACKAGES.presigner, "getSignedUrl");
    rewrite(state, call, (sub) => {
      const input = params ? sub(span(params)) : "{}";
      const expiry = expires ? `, { expiresIn: ${sub(span(valueOf(expires)!))} }` : "";
      return `${presign}(${sub(span(receiver))}, new ${cmd}(${input === "{  }" ? "{}" : input})${expiry})`;
    });
    state.changes.push({ rule, line: line(call) });
    return;
  }
  if (kind === "s3" && op === "getSignedUrl")
    return skip(state, call, rule, "presigning-is-async-in-v3");
  if (kind === "s3" && op === "createPresignedPost")
    return skip(state, call, rule, "presigned-post");
  if (op === "waitFor") return skip(state, call, rule, "waiters");

  if (form.type === "skip") {
    if (!ALL_OPERATIONS.has(op) && !(kind === "doc" && DOC_COMMANDS[op]))
      return skip(state, call, rule, "no-v3-command");
    return skip(state, call, rule, form.reason);
  }
  const cmd = command(state, kind, op);
  if (!cmd) return skip(state, call, rule, "no-v3-command");

  if (form.type === "promise") {
    if (args.length > 1) return skip(state, call, rule, "extra-arguments");
    rewrite(
      state,
      form.target,
      (sub) => `${sub(span(receiver))}.send(new ${cmd}(${args[0] ? sub(span(args[0])) : "{}"}))`,
    );
    if (kind === "s3" && op === "getObject") bodyUses(state, form.target);
    errorReads(state, form.target, null);
  } else {
    const params = args.length === 2 ? args[0] : null;
    rewrite(
      state,
      call,
      (sub) =>
        `${sub(span(receiver))}.send(new ${cmd}(${params ? sub(span(params)) : "{}"}), ${sub(span(form.callback!))})`,
    );
    if (kind === "s3" && op === "getObject" && /\.Body\b/.test(form.callback!.text())) {
      skip(state, call, "S3.getObject Body", "body-is-a-stream");
    }
    if (isFunction(form.callback!)) errorReads(state, call, form.callback);
  }
  state.changes.push({ rule, line: line(call) });
}

function converterCall(state: State, call: Node, op: string) {
  const rule = `DynamoDB.Converter.${op}`;
  const args = namedChildren(call.field("arguments"));
  if ((op !== "marshall" && op !== "unmarshall") || args.length !== 1) {
    return skip(
      state,
      call,
      rule,
      op === "marshall" || op === "unmarshall" ? "converter-options" : "no-v3-function",
    );
  }
  const fn = need(state, PACKAGES.util, op);
  rewrite(state, call, (sub) =>
    op === "marshall"
      ? `${fn}(${sub(span(args[0]!))}, { ${V2_MARSHALL_OPTIONS} })`
      : `${fn}(${sub(span(args[0]!))})`,
  );
  state.changes.push({ rule, line: line(call) });
}

/** Names declared in the file, to avoid importing a name that is already taken. */
function declaredNames(root: Node, v3: Set<string>): Set<string> {
  const names = new Set<string>();
  for (const node of findKinds(root, [
    "variable_declarator",
    "function_declaration",
    "class_declaration",
    "import_specifier",
    "import_clause",
  ])) {
    if (node.kind() === "import_specifier" || node.kind() === "import_clause") {
      const statement = node.ancestors().find((a) => a.kind() === "import_statement");
      const source = unquote(statement?.field("source"));
      if (source && (v3.has(source) || source.startsWith("aws-sdk"))) continue;
      if (node.kind() === "import_specifier")
        names.add((node.field("alias") ?? node.field("name"))!.text());
      else
        for (const id of node.children().filter((c) => c.kind() === "identifier"))
          names.add(id.text());
      continue;
    }
    const name = node.field("name" as never) as Node | null;
    if (name?.kind() === "identifier" || name?.kind() === "type_identifier") names.add(name.text());
    if (name?.kind() === "object_pattern") {
      const value = node.field("value" as never) as Node | null;
      if (value && /require\(\s*["'](@aws-sdk\/|aws-sdk)/.test(value.text())) continue;
      for (const id of findKinds(name, ["shorthand_property_identifier_pattern", "identifier"])) {
        names.add(id.text());
      }
    }
  }
  return names;
}

function languageOf(path: string): string {
  if (path.endsWith(".tsx")) return "tsx";
  if (/\.[cm]?ts$/.test(path)) return "typescript";
  return "javascript";
}

/** References to `name` outside `except`. */
function referenced(root: Node, name: string, except: Node): boolean {
  const from = except.range().start.index;
  const to = except.range().end.index;
  return findKinds(root, ["identifier", "type_identifier", "shorthand_property_identifier"])
    .filter((n) => n.text() === name)
    .some((n) => n.range().start.index < from || n.range().start.index >= to);
}

function statementOf(binding: V2Binding): Node {
  if (binding.node.kind() !== "variable_declarator") return binding.node;
  return binding.node.parent()!;
}

/** Rewrites the imports of the migrated text: v2 names no longer used go, v3 names come in. */
function imports(state: State, text: string, language: string, path: string): string {
  const root = parse<TSX>(language, text).root();
  const { bindings } = v2Bindings(root);
  const rewrites: Rewrite[] = [];
  const edit = (node: Node | { start: number; end: number }, build: () => string) =>
    rewrites.push({ ...("range" in node ? span(node) : node), build });

  const v2Statements = [
    ...new Map(bindings.map((b) => [statementOf(b).id(), statementOf(b)])).values(),
  ];
  const removed = new Set<number>();
  for (const statement of v2Statements) {
    const own = bindings.filter((b) => statementOf(b).id() === statement.id());
    const unused = own.filter((b) => !referenced(root, b.local, statement));
    if (
      unused.length === own.length &&
      own.every(
        (b) =>
          b.node.kind() !== "variable_declarator" ||
          statement.children().filter((c) => c.kind() === "variable_declarator").length === 1,
      )
    ) {
      removed.add(statement.id());
      continue;
    }
    // Drop the names no longer used from an import list or a destructuring.
    for (const binding of unused) {
      const list = statement.find({
        rule: {
          any: [
            { kind: "import_specifier", has: { kind: "identifier", regex: `^${binding.local}$` } },
            { kind: "shorthand_property_identifier_pattern", regex: `^${binding.local}$` },
            { kind: "pair_pattern", has: { field: "value", regex: `^${binding.local}$` } },
          ],
        },
      });
      const parent = list?.parent();
      if (list && parent) {
        const items = namedChildren(parent);
        if (items.length > unused.length) {
          const i = items.findIndex((x) => x.id() === list.id());
          const next = items[i + 1];
          const previous = items[i - 1];
          if (next) edit({ start: span(list).start, end: span(next).start }, () => "");
          else if (previous) edit({ start: span(previous).end, end: span(list).end }, () => "");
        }
      }
    }
  }
  for (const node of findKinds(root, ["member_expression", "identifier"])) {
    // Report what still needs aws-sdk v2.
    const object = node.kind() === "member_expression" ? node.field("object") : node;
    if (object?.kind() !== "identifier") continue;
    const binding = bindings.find((b) => b.local === object.text());
    if (!binding || (node.kind() === "identifier" && node.parent()?.kind() === "member_expression"))
      continue;
    const statement = statementOf(binding);
    if (
      node.range().start.index >= statement.range().start.index &&
      node.range().end.index <= statement.range().end.index
    )
      continue;
    if (
      node.kind() === "member_expression" &&
      node.parent()?.kind() === "member_expression" &&
      node.parent()!.field("object")?.id() === node.id() &&
      binding.ref.t !== "sdk"
    )
      continue;
    const name =
      node.kind() === "member_expression"
        ? `${object.text()}.${node.field("property")?.text()}`
        : object.text();
    if (state.changes.some((c) => c.rule === name && c.skipped === "still-on-v2")) continue;
    state.changes.push({ rule: name, line: line(node), skipped: "still-on-v2" });
  }

  // The new imports, in the file's style.
  const anchor = v2Statements[0];
  // The new imports follow the file's own: its first import or require sets the style.
  const importLike = (c: Node) =>
    c.kind() === "import_statement" ||
    ((c.kind() === "lexical_declaration" || c.kind() === "variable_declaration") &&
      /\brequire\(/.test(c.text()));
  const model = anchor ?? root.children().find(importLike);
  const cjs = anchor
    ? bindings.find((b) => statementOf(b).id() === anchor.id())!.style === "cjs"
    : model
      ? model.kind() !== "import_statement"
      : !/\.(mjs|[cm]?tsx?)$/.test(path) && !/^\s*(import|export)\s/m.test(text);
  const quote = model?.find({ rule: { kind: "string" } })?.text()[0] === "'" ? "'" : '"';
  const semicolon = model ? model.text().trimEnd().endsWith(";") : true;
  const end = semicolon ? ";" : "";

  const lines: string[] = [];
  for (const pkg of PACKAGE_ORDER) {
    const names = state.needs.get(pkg);
    if (!names?.size) continue;
    // Merge into an import of the same package that is already there.
    const existing = root
      .children()
      .find(
        (c) =>
          c.kind() === "import_statement" &&
          unquote(c.field("source")) === pkg &&
          c.find({ rule: { kind: "named_imports" } }),
      );
    const specs = [...names.entries()]
      .map(([imported, { local, typeOnly }]) => ({ imported, local, typeOnly }))
      .sort((a, b) => Number(a.typeOnly) - Number(b.typeOnly) || a.local.localeCompare(b.local));
    if (existing) {
      const list = existing.find({ rule: { kind: "named_imports" } })!;
      const have = new Set(
        namedChildren(list).map((s) => (s.field("alias") ?? s.field("name"))!.text()),
      );
      const add = specs.filter((s) => !have.has(s.local));
      if (add.length) {
        const last = namedChildren(list).at(-1)!;
        edit({ start: span(last).end, end: span(last).end }, () =>
          add.map((s) => `, ${esmSpec(s)}`).join(""),
        );
      }
      continue;
    }
    if (cjs) {
      const values = specs.filter((s) => !s.typeOnly);
      const typeSpecs = specs.filter((s) => s.typeOnly);
      if (values.length) {
        lines.push(
          block(
            "const {",
            values.map((s) => (s.local === s.imported ? s.imported : `${s.imported}: ${s.local}`)),
            `} = require(${quote}${pkg}${quote})${end}`,
          ),
        );
      }
      if (typeSpecs.length)
        lines.push(
          block(
            "import type {",
            typeSpecs.map((s) => esmSpec({ ...s, typeOnly: false })),
            `} from ${quote}${pkg}${quote}${end}`,
          ),
        );
    } else {
      lines.push(block("import {", specs.map(esmSpec), `} from ${quote}${pkg}${quote}${end}`));
    }
  }

  const removedStatements = v2Statements.filter((s) => removed.has(s.id()));
  for (const statement of removedStatements) {
    if (statement.id() === anchor?.id() && lines.length) {
      const replacement = lines.join("\n");
      edit(statement, () => replacement);
      lines.length = 0;
      continue;
    }
    // The statement and the line break after it.
    const after = text.slice(span(statement).end).match(/^[ \t]*\r?\n/)?.[0].length ?? 0;
    edit({ start: span(statement).start, end: span(statement).end + after }, () => "");
  }
  if (lines.length) {
    const kept = v2Statements.filter((s) => !removed.has(s.id())).at(-1);
    const top = root
      .children()
      .filter(
        (c) =>
          c.kind() === "import_statement" ||
          (c.kind() !== "comment" && /^(const|let|var)\s[^=]*=\s*require\(/.test(c.text())),
      );
    const after = kept ?? top.at(-1);
    if (after)
      edit({ start: span(after).end, end: span(after).end }, () => `\n${lines.join("\n")}`);
    else {
      const first = root
        .children()
        .find(
          (c) =>
            c.kind() !== "comment" &&
            c.kind() !== "hash_bang_line" &&
            !(c.kind() === "expression_statement" && c.child(0)?.kind() === "string"),
        );
      const at = first ? span(first).start : text.length;
      edit({ start: at, end: at }, () => `${lines.join("\n")}\n\n`);
    }
  }
  return render(text, rewrites);
}

const esmSpec = (s: { imported: string; local: string; typeOnly: boolean }) =>
  `${s.typeOnly ? "type " : ""}${s.imported}${s.local === s.imported ? "" : ` as ${s.local}`}`;

/** One line when it fits in 80 characters, otherwise one name per line. */
function block(open: string, items: string[], close: string): string {
  const oneLine = `${open} ${items.join(", ")} ${close}`;
  if (oneLine.length <= 80) return oneLine;
  return `${open}\n${items.map((i) => `  ${i},`).join("\n")}\n${close}`;
}

export function migrate(
  file: { path: string; text: string; write(text: string): void },
  imported?: Record<string, Kind>,
): Change[] | undefined {
  const text = file.text;
  const mentionsSdk = text.includes("aws-sdk");
  const hasImported = !!imported && Object.keys(imported).length > 0;
  if (!mentionsSdk && !hasImported && !text.includes(".promise()")) return;

  const language = languageOf(file.path);
  const root = parse<TSX>(language, text).root();
  const { names } = v2Bindings(root);
  const clients = findClients(root, names, imported);
  const kinds = new Set(clients.values());
  for (const node of root.findAll({ rule: { kind: "new_expression" } }))
    kinds.add(constructed(node, names));
  const state: State = {
    source: text,
    rewrites: [],
    changes: [],
    needs: new Map(),
    names,
    clients,
    aliasLowLevel: kinds.has("doc") && kinds.has("dynamodb"),
    typescript: language !== "javascript",
    reportedErrors: new Set(),
  };

  for (const node of root.findAll({ rule: { kind: "new_expression" } })) {
    const ref = refOf(node.field("constructor"), names);
    const kind = kindOf(ref);
    if (kind) constructor(state, node, kind);
    else if (ref?.t === "service") skip(state, node, `new ${ref.name}`, "not-s3-or-dynamodb");
  }
  for (const call of root.findAll({ rule: { kind: "call_expression" } })) {
    const fn = call.field("function");
    if (fn?.kind() !== "member_expression") continue;
    const op = fn.field("property")?.text();
    const receiver = fn.field("object");
    if (!op || !receiver) continue;
    if (refOf(receiver, names)?.t === "converter") {
      converterCall(state, call, op);
      continue;
    }
    const kind = receiverKind(state, receiver);
    if (kind) {
      clientCall(state, call, receiver, op, kind);
      continue;
    }
    // A `.promise()` call on something that isn't known to be a client.
    const parent = call.parent();
    if (
      ALL_OPERATIONS.has(op) &&
      parent?.kind() === "member_expression" &&
      parent.field("property")?.text() === "promise" &&
      (mentionsSdk ||
        hasImported ||
        /\b(s3|dynamo|ddb|docClient|documentClient|db)\b/i.test(receiver.text()))
    ) {
      skip(state, call, `${receiver.text()}.${op}`, "unknown-client");
    }
  }
  if (state.typescript) types(state, root);

  if (state.rewrites.length === 0) return state.changes.length ? state.changes : undefined;

  const v3 = new Set(PACKAGE_ORDER);
  const declared = declaredNames(root, v3);
  const taken = [...state.needs.values()]
    .flatMap((m) => [...m.values()])
    .find((n) => declared.has(n.local));
  if (taken) return [{ rule: "imports", line: 1, skipped: `name-taken:${taken.local}` }];

  const migrated = render(text, state.rewrites);
  state.changes.push({ rule: "imports", line: 1 });
  file.write(imports(state, migrated, language, file.path));
  return state.changes;
}

const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
