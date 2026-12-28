// `codemod/semantic`: the analyses over the target, as lookups, and queries
// about one node or file.

import { host } from "codemod-internal:engine";
import { maybeText, text } from "codemod-internal:arguments";
import { crawl, itemsOf } from "codemod-internal:crawl";
import { join } from "codemod-internal:join";
import { isNode, isRoot, keyOf, type Node, Nodes, type Root } from "codemod-internal:keys";
import {
  type Builtin,
  type Edge,
  Entries,
  familyOf,
  isObject,
  Lookup,
  readDefinition,
} from "codemod-internal:lookup";

const builtins = (
  method: string,
  lang: unknown,
  names: Builtin[],
  within?: string | null,
): Record<string, Lookup> => {
  const family = familyOf(method, text(lang));
  return Object.fromEntries(
    names.map((builtin) => [builtin, new Lookup({ builtin, family, within })]),
  );
};

/** Which functions call which. */
export function callGraph(lang: unknown): Record<string, Lookup> {
  return builtins("callGraph", lang, ["callers", "callees"]);
}

/**
 * Where values come from and go. `sources` and `uses` stay in the function;
 * `returns` and `calls` are their steps across calls, for
 * `crawl([uses, calls], start)`.
 */
export function dataflow(lang: unknown): Record<string, Lookup> {
  return builtins("dataflow", lang, ["sources", "uses", "calls", "returns"]);
}

export function types(lang: unknown): Record<string, Lookup> {
  return builtins("types", lang, ["typeOf"]);
}

/** What names mean and modules import, and functions to rewrite imports with. */
export function symbols(lang: unknown, options?: unknown): Record<string, unknown> {
  familyOf("symbols", text(lang));
  const names: Builtin[] = ["definition", "references", "imports", "importers"];
  return {
    ...builtins("symbols", lang, names, rootAsked(options)),
    resolveModule,
    specifierFor,
  };
}

/** The directory that `symbols(lang, { root })` stays in. */
function rootAsked(options: unknown): string | null {
  if (options === undefined || options === null) return null;
  const what = "symbols(lang, { root })";
  if (!isObject(options)) throw new TypeError(`${what}: options must be an object`);
  for (const key of Object.keys(options)) {
    if (key !== "root") {
      throw new TypeError(`symbols(lang, options): unknown option \`${key}\`; expected \`root\``);
    }
  }
  const root = maybeText(options.root);
  if (root === null) return null;
  const found = host("semantic.directory", root) as { path?: string; why?: string };
  if (found.why !== undefined) throw new TypeError(`${what}: ${found.why}`);
  return found.path!;
}

/** The file that a specifier means in `file`, or null. */
function resolveModule(file: unknown, specifier: unknown): string | null {
  const name = text(specifier);
  return host("semantic.resolve_module", fileFor("resolveModule", file), name);
}

/** What `file` can import `target` with, or null. */
function specifierFor(file: unknown, target: unknown, options?: unknown): string | null {
  const from = fileFor("specifierFor", file);
  const to = fileOf(target, "specifierFor(target)");
  let prefer: string | null = null;
  let like: string | null = null;
  const given = known(options, "specifierFor", ["prefer", "like"]);
  if (given) {
    like = maybeText(given.like);
    prefer = maybeText(given.prefer);
    if (prefer !== null && prefer !== "relative" && prefer !== "alias") {
      throw new RangeError(
        `specifierFor(options): prefer must be "relative" or "alias", not "${prefer}"`,
      );
    }
  }
  return host("semantic.specifier_for", from, to, prefer, like);
}

function fileFor(method: string, file: unknown): string {
  if (!host("semantic.is_on")) {
    throw new Error(
      `${method}(): there is no semantic analysis here. It works in workflow steps (and with \`codemod jssg run --semantic-workspace <dir>\`).`,
    );
  }
  return fileOf(file, `${method}(file)`);
}

/** The path of a file: of a path, a workflow file, a root, or a node in one. */
function fileOf(value: unknown, what: string): string {
  if (isRoot(value) || isNode(value)) {
    const root = isRoot(value) ? value : value.getRoot();
    const file = root.filename();
    if (file) return file;
    throw new TypeError(`${what}: this root was parsed from a string and has no file`);
  }
  const path = typeof value === "string" ? value : isObject(value) ? value.path : null;
  if (typeof path !== "string") {
    throw new TypeError(`${what}: expected a path, a workflow file, an SgRoot or an SgNode`);
  }
  return host("semantic.path", path);
}

/** Options with only these names, as one they do not have may be a typo. */
function known(options: unknown, method: string, names: string[]): Record<string, unknown> | null {
  if (options === undefined || options === null) return null;
  if (!isObject(options)) throw new TypeError(`${method}(options): options must be an object`);
  for (const key of Object.keys(options)) {
    if (!names.includes(key)) {
      const expected = names.map((name) => `\`${name}\``).join(" or ");
      throw new TypeError(`${method}(options): unknown option \`${key}\`; expected ${expected}`);
    }
  }
  return options;
}

/**
 * The functions that something outside the code calls, each with why:
 * `[{ kind, label }]`, where `kind` is `export` for the package's public API
 * and else that of the rule.
 */
export function entryPoints(lang: unknown, options?: unknown): Lookup {
  const family = familyOf("entryPoints", text(lang));
  if (!host("semantic.is_on")) {
    throw new Error(
      "entryPoints(): there is no semantic analysis here. It works inside workflow steps.",
    );
  }
  const found = host("semantic.entry_points", family, rulesOf(options)) as [
    Node | null,
    { kind: string; label: string }[],
  ][];
  const entries = new Entries();
  for (const [node, reasons] of found) {
    const key = node?.key();
    if (key && !entries.has(key)) entries.add(key, node!, reasons);
  }
  return entries.lookup("entryPoints");
}

/** The rules as JSON, which the program checks. */
function rulesOf(options: unknown): string | null {
  if (options === undefined || options === null) return null;
  if (!isObject(options)) {
    throw new TypeError("entryPoints(lang, { rules }): options must be an object");
  }
  for (const key of Object.keys(options)) {
    if (key !== "rules") {
      throw new TypeError(
        `entryPoints(lang, options): unknown option \`${key}\`; expected \`rules\``,
      );
    }
  }
  const { rules } = options;
  return rules === undefined || rules === null ? null : (JSON.stringify(rules) ?? "");
}

/**
 * A lookup from `[from, to, meta?]` edges between nodes or their keys, or from
 * what an earlier step returned: a lookup or a crawl's result, as JSON.
 */
export function lookup(edges: unknown): Lookup {
  if (isObject(edges) && !Array.isArray(edges)) {
    const given = edges.nodeFields;
    const nodeFields = new Set(Array.isArray(given) ? given.map(text) : []);
    if (edges.reached !== undefined) return reachedFrom(edges.reached, nodeFields);
    if (edges.entryPoints !== undefined) return reasonsFrom(edges.entryPoints);
    if (edges.lookup !== undefined) return edgesFrom(edges.lookup, nodeFields);
  }
  return edgesFrom(edges, new Set());
}

function edgesFrom(edges: unknown, nodeFields: Set<string>): Lookup {
  const nodes = new Nodes();
  const entries = new Entries();
  for (const [n, item] of itemsOf(edges, "lookup(edges)").entries()) {
    const what = `lookup(edges): edge ${n}`;
    const bad = (why: string) => new TypeError(`${what} ${why}`);
    if (!Array.isArray(item)) throw bad("must be [from, to] or [from, to, meta]");
    const [from, to, meta] = item;
    const key = tried(from, what, () => bad("has a `from` that is not a node or a node's key"));
    tried(to, what, () => bad("has a `to` that is not a node or a node's key"));
    const start = nodes.node(from, what)!;
    const edge: Edge = { node: nodes.node(to, what)! };
    if (isObject(meta)) {
      for (const [name, value] of Object.entries(meta)) {
        if (name === "node" || name === "from") {
          throw bad(`has \`${name}\` in its meta, and the edge sets it`);
        }
        edge[name] =
          typeof value === "string" && nodeFields.has(name) ? nodes.resolve(value, what) : value;
      }
    } else if (meta !== undefined && meta !== null) {
      throw bad("has a meta that is not an object");
    }
    entries.edge(key, () => start, edge);
  }
  return entries.lookup("lookup");
}

function tried(node: unknown, what: string, why: () => Error): string {
  try {
    return keyOf(node, what);
  } catch {
    throw why();
  }
}

/** `[[node, edge | null], ...]`. */
function reachedFrom(rows: unknown, nodeFields: Set<string>): Lookup {
  const nodes = new Nodes();
  const entries = new Entries();
  for (const [n, row] of itemsOf(rows, "lookup(reached)").entries()) {
    const what = `lookup(reached): node ${n}`;
    if (!Array.isArray(row)) throw new TypeError(`${what} must be [node, edge | null]`);
    const [given, edge] = row;
    const key = keyOf(given, what);
    const node = nodes.node(given, what)!;
    let value: Edge | null = null;
    if (isObject(edge)) {
      const reached: Record<string, unknown> = {};
      for (const [name, held] of Object.entries(edge)) {
        reached[name] =
          typeof held === "string" && nodeFields.has(name) ? nodes.resolve(held, what) : held;
      }
      value = { ...reached, node };
    }
    if (!entries.has(key)) entries.add(key, node, value);
  }
  return entries.lookup("reached");
}

/** `[[function, reasons], ...]`. */
function reasonsFrom(rows: unknown): Lookup {
  const nodes = new Nodes();
  const entries = new Entries();
  for (const [n, row] of itemsOf(rows, "lookup(entryPoints)").entries()) {
    const what = `lookup(entryPoints): function ${n}`;
    const bad = () => new TypeError(`${what} must be [function, reasons]`);
    if (!Array.isArray(row)) throw bad();
    const [given, reasons] = row;
    const key = keyOf(given, what);
    const node = nodes.node(given, what)!;
    if (!Array.isArray(reasons)) throw bad();
    if (!entries.has(key)) entries.add(key, node, reasons);
  }
  return entries.lookup("entryPoints");
}

function rootArgument(value: unknown, call: string): Root {
  if (isRoot(value)) return value;
  if (isNode(value)) return value.getRoot();
  throw new TypeError(`${call} expects an SgRoot (from parse()) or a node in one first`);
}

/**
 * The places that change the variable at a node, or what it holds. With
 * `after`, a node of the same file, only those that can run after that.
 */
export function mutations(node: unknown, options?: unknown): object[] {
  if (!isNode(node)) {
    throw new TypeError(
      "mutations(node, options) expects an SgNode first (for a flow step or a lookup edge, pass its `.node`)",
    );
  }
  host("semantic.check", node, "mutations", false);
  const after = known(options, "mutations", ["after"])?.after ?? null;
  if (after !== null) checkSameFile(node, after);
  const rows = host("semantic.mutations", node, after) as [
    Node | null,
    ...[string, string, string | null, boolean, boolean],
  ][];
  return rows
    .filter(([node]) => node !== null)
    .map(([node, kind, confidence, name, deferred, viaAlias]) => ({
      node,
      root: node!.getRoot(),
      kind,
      confidence,
      name,
      deferred,
      viaAlias,
    }));
}

function checkSameFile(node: Node, after: unknown): void {
  if (!isNode(after)) {
    throw new TypeError(
      "mutations({ after }): `after` must be an SgNode. For a flow step or a call-graph entry, pass its `.node`.",
    );
  }
  const [here, there] = [node.getRoot(), after.getRoot()];
  if (here.filename() === there.filename() && here.source() === there.source()) return;
  throw new RangeError(
    `mutations({ after }): \`after\` is in ${there.filename() || "a string"}, not in this node's file (${here.filename() || "?"}). Mutations are found within one file.`,
  );
}

/**
 * What export `name` of `module` lands on, through re-exports, or null.
 * `module` is a path, or a specifier in the root's file.
 */
export function resolveExport(root: unknown, module: unknown, name: unknown): Edge | null {
  const [from, exported] = [text(module), text(name)];
  const of = rootArgument(root, "resolveExport(root, module, name)");
  return readDefinition(host("semantic.resolve_export", of, from, exported));
}

/** The specifiers that other packages can import a file with. */
export function publicSpecifiers(root: unknown): string[] {
  return host("semantic.public_specifiers", rootArgument(root, "publicSpecifiers(root)"));
}

/** Code in these runs when it is called, not when the module loads. */
const DEFERRED = [
  "function_declaration",
  "generator_function_declaration",
  "function_expression",
  "function",
  "generator_function",
  "arrow_function",
  "method_definition",
];
const WRITES = ["assignment_expression", "augmented_assignment_expression", "update_expression"];

/**
 * Whether importing a file runs code: a call at its top level, an
 * `import "./x"`, or a write to a member of something. It may: a call that is
 * not resolved counts, even if it is pure.
 */
export function hasTopLevelEffects(root: unknown): boolean {
  const program = rootArgument(root, "hasTopLevelEffects(root)").root();
  const statements = program.children();
  const isBare = (one: Node) =>
    one.is("import_statement") && !one.children().some((child) => child.is("import_clause"));
  if (statements.some(isBare)) return true;
  const waiting = statements;
  for (let one = waiting.pop(); one; one = waiting.pop()) {
    const kind = one.kind();
    if (DEFERRED.includes(kind)) continue;
    const children = one.children();
    if (WRITES.includes(kind) && children.length > 0) {
      const target = children[0].kind();
      if (target === "member_expression" || target === "subscript_expression") return true;
    }
    for (const child of children) waiting.push(child);
  }
  return host("semantic.calls_anything", program);
}

export { crawl, join };
export default {
  callGraph,
  dataflow,
  symbols,
  types,
  entryPoints,
  lookup,
  join,
  crawl,
  mutations,
  resolveExport,
  publicSpecifiers,
  hasTopLevelEffects,
};
