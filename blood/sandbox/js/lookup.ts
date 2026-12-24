// Lookups: read-only maps from a node to the edges that leave it, each
// `{ node, ...meta }`. Built-in ones answer `get(node)` when asked, from the
// step's semantic analysis; `lookup(edges)` stores its edges, by node. Both
// know a node by `node.key()`, so one from another query finds its edges.

import { host, language } from "codemod-internal:engine";
import { maybeFlag } from "codemod-internal:arguments";
import { asNode, isNode, keyOf, type Key, type Node, parseKey } from "codemod-internal:keys";

/** The languages an analysis covers: one provider each. */
export type Family = "javascript" | "python" | "rust";

const FAMILIES: Record<string, Family> = {
  javascript: "javascript",
  typescript: "javascript",
  tsx: "javascript",
  jsx: "javascript",
  js: "javascript",
  ts: "javascript",
  python: "python",
  py: "python",
  rust: "rust",
  rs: "rust",
};

const FAMILY_NAMES: Record<Family, string> = {
  javascript: "JavaScript/TypeScript",
  python: "Python",
  rust: "Rust",
};

export function familyOf(method: string, lang: string): Family {
  const family = familyNamed(lang);
  if (family) return family;
  throw new TypeError(
    `${method}("${lang}"): semantic analysis covers "typescript", "tsx", "javascript", "python" and "rust".`,
  );
}

const familyNamed = (lang: string): Family | undefined => {
  const name = lang.toLowerCase();
  return Object.hasOwn(FAMILIES, name) ? FAMILIES[name] : undefined;
};

/** The built-in lookups, with the analysis that gives each. */
const ANALYSIS = {
  callers: "callGraph",
  callees: "callGraph",
  sources: "dataflow",
  uses: "dataflow",
  // The steps of `uses` across calls: an argument into the callee's
  // parameter, a returned value out to the call sites.
  calls: "dataflow",
  // Those of `sources`: a call's result into the callee's returned values, a
  // parameter out to the callers' arguments.
  returns: "dataflow",
  definition: "symbols",
  references: "symbols",
  imports: "symbols",
  importers: "symbols",
  typeOf: "types",
} as const;

export type Builtin = keyof typeof ANALYSIS;

/**
 * What the entries hold: edges, an edge or null for what a crawl reached and
 * how, or why each function is an entry point. Only edges can be crawled.
 */
export type Shape = "lookup" | "reached" | "entryPoints";

export type Edge = Record<string, unknown> & { node: Node };

export interface Stored {
  node: Node;
  value: unknown;
}

interface Making {
  builtin?: Builtin;
  family?: Family;
  shape?: Shape;
  entries?: Stored[];
  index?: Map<Key, number>;
  /** Only edges to nodes in files under this directory. */
  within?: string | null;
}

/** Every entry, for `method`; an error for a built-in lookup. */
export let listOf: (lookup: Lookup, method: string) => Stored[];
export let about: (lookup: Lookup) => { builtin: Builtin | undefined; shape: Shape };
/** The edges leaving `node`: a list, or a type for `typeOf`. */
export let edgesOf: (lookup: Lookup, node: unknown, asked?: Asked) => unknown;

export class Lookup {
  #builtin: Builtin | undefined;
  #family: Family | undefined;
  #shape: Shape;
  #entries: Stored[];
  #index: Map<Key, number>;
  #within: string | null;

  constructor(making: Making) {
    this.#builtin = making.builtin;
    this.#family = making.family;
    this.#shape = making.shape ?? "lookup";
    this.#entries = making.entries ?? [];
    this.#index = making.index ?? new Map();
    this.#within = making.within ?? null;
  }

  /** The edges leaving `node`, or undefined. */
  get(node: unknown, options?: unknown): unknown {
    if (!isObject(options)) return edgesOf(this, node);
    const contextual =
      this.#family === "javascript" &&
      (this.#builtin === "callees" ||
        this.#builtin === "returns" ||
        this.#builtin === "definition");
    if (contextual) {
      for (const key of Object.keys(options)) {
        if (key !== "from") {
          throw new TypeError(`get(node, options): unknown option \`${key}\`; expected \`from\``);
        }
      }
      const from = options.from;
      if (from === undefined) return edgesOf(this, node);
      const what = "get(node, { from })";
      const site = asNode(from, what);
      host("semantic.check", asNode(node, what), what, true);
      host("semantic.check", site, what, true);
      return edgesOf(this, node, { from: site });
    }
    if (this.#builtin !== "typeOf") {
      throw new TypeError(
        "get(node, options): expected typeOf.get(node, { partial }) or a JavaScript callees, returns or definition lookup with { from }",
      );
    }
    return edgesOf(this, node, { partial: maybeFlag(options.partial) ?? false });
  }

  has(node: unknown): boolean {
    return edgesOf(this, node) !== undefined;
  }

  get size(): number {
    return listOf(this, "size").length;
  }

  keys(): IterableIterator<Node> {
    return listOf(this, "keys()")
      .map((entry) => entry.node)
      .values();
  }

  values(): IterableIterator<unknown> {
    return listOf(this, "values()")
      .map((entry) => entry.value)
      .values();
  }

  entries(): IterableIterator<[Node, unknown]> {
    return listOf(this, "entries()")
      .map((entry): [Node, unknown] => [entry.node, entry.value])
      .values();
  }

  [Symbol.iterator](): IterableIterator<[Node, unknown]> {
    return this.entries();
  }

  forEach(callback: (value: unknown, node: Node, map: Lookup) => void, self?: unknown): void {
    for (const { node, value } of listOf(this, "forEach()")) callback.call(self, value, node, this);
  }

  get [Symbol.toStringTag](): string {
    return "Lookup";
  }

  /**
   * The lookup as JSON, so a step can return it: nodes become their keys, and
   * `nodeFields` names the fields of edges that held nodes. `lookup(json)` in
   * a later step makes it a lookup again.
   */
  toJSON(): object {
    if (this.#builtin) {
      throw new TypeError(
        `${this.#builtin}: a built-in lookup answers node by node where it is asked, so it can't be a step's result or a value a callback captures. Ask for it where it is used: \`${ANALYSIS[this.#builtin]}(lang)\` in the later step or inside the callback.`,
      );
    }
    const nodeFields = new Set<string>();
    const rows: unknown[] = [];
    for (const { node, value } of this.#entries) {
      const from = node.key();
      if (this.#shape === "entryPoints") rows.push([from, value]);
      else if (this.#shape === "reached") {
        rows.push([from, value === null ? null : plainEdge(value as Edge, null, nodeFields)]);
      } else {
        for (const edge of value as Edge[]) {
          rows.push([from, keyOf(edge.node, "toJSON()"), plainEdge(edge, "node", nodeFields)]);
        }
      }
    }
    return { [this.#shape]: rows, nodeFields: [...nodeFields].sort() };
  }

  static {
    listOf = (lookup, method) => {
      if (!lookup.#builtin) return lookup.#entries;
      throw new TypeError(
        `${lookup.#builtin}.${method}: a built-in lookup is answered node by node and can't be listed. Ask get(node), or crawl() from start nodes.`,
      );
    };
    about = (lookup) => ({ builtin: lookup.#builtin, shape: lookup.#shape });
    edgesOf = (lookup, node, asked = {}) => {
      if (lookup.#builtin)
        return found(lookup.#builtin, lookup.#family!, lookup.#within, node, asked);
      const at = lookup.#index.get(keyOf(node, STORED[lookup.#shape]));
      return at === undefined ? undefined : lookup.#entries[at].value;
    };
  }
}

const STORED: Record<Shape, string> = {
  lookup: "lookup()",
  reached: "crawl()'s result",
  entryPoints: "entryPoints()",
};

export interface Asked {
  /** The call that decides what a parameter stands for. */
  from?: Node;
  /** Types with a part that is not known, too. */
  partial?: boolean;
  /** Leave out steps to the callers of the function. */
  skipCallers?: boolean;
}

export const isObject = (value: unknown): value is Record<string, unknown> =>
  (typeof value === "object" && value !== null) || typeof value === "function";

/** The fields of an edge with nodes as their keys, `skip` left out. */
function plainEdge(edge: Edge, skip: string | null, nodeFields: Set<string>): object {
  const plain: Record<string, unknown> = {};
  for (const [name, value] of Object.entries(edge)) {
    if (name === skip) continue;
    if (isNode(value)) {
      plain[name] = value.key();
      nodeFields.add(name);
    } else plain[name] = value;
  }
  return plain;
}

/** Collects stored entries: one for each node. */
export class Entries {
  readonly list: Stored[] = [];
  readonly index = new Map<Key, number>();

  has(key: Key): boolean {
    return this.index.has(key);
  }

  add(key: Key, node: Node, value: unknown): void {
    this.index.set(key, this.list.length);
    this.list.push({ node, value });
  }

  /** Add an edge to those of a node. */
  edge(key: Key, node: () => Node, edge: Edge): void {
    if (!this.has(key)) this.add(key, node(), []);
    (this.list[this.index.get(key)!].value as Edge[]).push(edge);
  }

  /** Lists are frozen, so that a lookup reads the same in every step. */
  lookup(shape: Shape): Lookup {
    if (shape !== "reached") for (const { value } of this.list) Object.freeze(value);
    return new Lookup({ shape, entries: this.list, index: this.index });
  }
}

/**
 * The program names what it answers after the method that it once was
 * (`flowsTo() on ...`). Codemods called a lookup: name that instead.
 */
function named<T>(kind: Builtin, method: string, ask: () => T): T {
  try {
    return ask();
  } catch (error) {
    if (error instanceof Error)
      error.message = error.message.replaceAll(method, `${kind}.get(node)`);
    throw error;
  }
}

function found(
  kind: Builtin,
  family: Family,
  within: string | null,
  given: unknown,
  asked: Asked,
): unknown {
  const node = asNode(given, kind);
  const own = familyNamed(language(node));
  // Modules are files: one in a language that no analysis covers (a CSS
  // module) is a module still, with no edges of its own.
  const module = kind === "imports" || kind === "importers";
  if (own !== family && !(module && own === undefined)) {
    throw new TypeError(
      `${kind}.get(node): this lookup is for ${FAMILY_NAMES[family]}, and the node is ${language(node)}.`,
    );
  }
  if (kind === "typeOf") {
    const type: string | null = named(kind, "typeInfo()", () => host("semantic.type", node));
    return type === null || (!asked.partial && hasUnknownPart(type)) ? undefined : type;
  }
  let edges = ASK[kind](node, asked);
  // 2.1 answered from the node's own file unless the step asked for more.
  const directory = within ?? (ownFileOnly() ? parseKey(node.key())!.file : null);
  if (directory !== null) {
    edges = edges.filter((edge) => isWithin(parseKey(keyOf(edge.node, kind))!.file, directory));
  }
  return edges.length === 0 ? undefined : edges;
}

let onlyOwn: boolean | undefined;
const ownFileOnly = (): boolean => (onlyOwn ??= host("semantic.own_file") as boolean);

const isWithin = (file: string, directory: string): boolean =>
  file.startsWith(directory) &&
  (file.length === directory.length ||
    /[/\\]$/.test(directory) ||
    /[/\\]/.test(file[directory.length]));

const callGraph = (kind: "callers" | "callees") => (node: Node, asked: Asked) => {
  const rows: [Node, Node, string][] = named(kind, `${kind}()`, () =>
    host("semantic.calls", node, kind === "callees", asked.from),
  );
  return rows.map(([node, site, via]): Edge => ({ node, site, via }));
};

const flow = (kind: "sources" | "uses" | "calls" | "returns") => (node: Node, asked: Asked) => {
  const backward = kind === "sources" || kind === "returns";
  const across = kind === "calls" || kind === "returns";
  const rows: [
    Node,
    string,
    string,
    string | null,
    number | null,
    boolean,
    boolean,
    string | null,
  ][] = named(kind, backward ? "flowsFrom()" : "flowsTo()", () =>
    host("semantic.flow", node, backward, across, across && !!asked.skipCallers, asked.from),
  );
  return rows.map(([node, kind, via, name, index, boundary, stop, crossing]): Edge => {
    const edge: Edge = { node, kind, via, name, index, boundary };
    if (stop) edge.stop = true;
    if (crossing !== null) edge.crossing = crossing;
    return edge;
  });
};

/** The definition of a node's name, through imports to the declaration. */
function definitionOf(kind: Builtin, node: Node, asked: Asked = {}): Edge | null {
  host("experimental", "symbols(lang).definition");
  return named(kind, "definition()", () =>
    readDefinition(host("semantic.definition", node, true, true, true, asked.from)),
  );
}

/** The node, its name, its kind, what it is exported as, and whether it is in the file asked about. */
export type FoundDefinition = [Node | null, string, string, string | null, boolean] | null;

export function readDefinition(found: FoundDefinition): Edge | null {
  if (found === null) return null;
  const [node, name, kind, exportName] = found;
  if (node === null) return null;
  return { node, root: node.getRoot(), nameNode: nameIn(node, name), kind, exportName };
}

/**
 * The declared name: the node itself for a binding, the identifier inside it
 * for a declaration. The symbol of a default export is named "default": then
 * it is the `name` of the declaration inside.
 */
function nameIn(node: Node, name: string): Node | null {
  const isName = (one: Node) => one.kind().endsWith("identifier");
  const regex = `^${name.replace(/[\\^$.*+?()[\]{}|#&~\-\s]/g, "\\$&")}$`;
  const same = node.findAll({ rule: { regex } }).find((one) => isName(one) && one.text() === name);
  if (same) return same;
  const waiting = [node];
  for (let one = waiting.pop(); one; one = waiting.pop()) {
    const name = one.field("name");
    if (name) return isName(name) ? name : null;
    waiting.push(...one.children().reverse());
  }
  return null;
}

function referencesTo(kind: Builtin, node: Node): Node[] {
  host("experimental", "symbols(lang).references");
  const files: [unknown, (Node | null)[]][] = named(kind, "references()", () =>
    host("semantic.references", node, true),
  );
  return files.flatMap(([, nodes]) => nodes.filter((node) => node !== null));
}

/** `imports` and `importers` go from the root node of a file to another's. */
const modules = (kind: "imports" | "importers") => (node: Node) => {
  if (node.parent() !== null) {
    throw new TypeError(
      `${kind}.get(node): modules are files, so give a file's root node (parse(file).root()), not a ${node.kind()}.`,
    );
  }
  const rows: [Root, Node | null, string, string][] = host("semantic.modules", node, kind);
  const seen = new Set<string>();
  const edges: Edge[] = [];
  for (const [root, at, how, specifier] of rows) {
    if (at === null) continue;
    // A static import is found by its binding: the edge names the statement.
    const statement = how === "import" && at.ancestors().find((one) => one.is("import_statement"));
    const site = statement || at;
    const node = root.root();
    const key = `${node.key()}\n${site.key()}`;
    if (seen.has(key)) continue;
    seen.add(key);
    edges.push({ node, site, kind: how, specifier });
  }
  return edges;
};

type Root = ReturnType<Node["getRoot"]>;

const ASK: Record<Exclude<Builtin, "typeOf">, (node: Node, asked: Asked) => Edge[]> = {
  callers: callGraph("callers"),
  callees: callGraph("callees"),
  sources: flow("sources"),
  uses: flow("uses"),
  calls: flow("calls"),
  returns: flow("returns"),
  definition(node, asked) {
    const definition = definitionOf("definition", node, asked);
    return definition ? [definition] : [];
  },
  references(node) {
    let nodes = referencesTo("references", node);
    if (nodes.length === 0) {
      // A use (`add` in `add(1, 2)`) has no references of its own: answer for
      // the declaration it names.
      const declared = definitionOf("references", node);
      if (declared) nodes = referencesTo("references", declared.node);
    }
    return nodes.map((node) => ({ node }));
  },
  imports: modules("imports"),
  importers: modules("importers"),
};

/**
 * Whether a type has a part that the checker could not work out: `Unknown`,
 * `Any` (Python, as `Unknown & ~None`), or `any` (TypeScript). It rules
 * nothing in or out. Words in string literal types (`"any"`) do not count.
 */
function hasUnknownPart(type: string): boolean {
  return type
    .replace(/"[^"]*("|$)|'[^']*('|$)|`[^`]*(`|$)/g, "")
    .split(/[^\p{Alphabetic}\p{N}_$@]/u)
    .some((word) => word === "Unknown" || word === "Any" || word === "any" || word === "@Todo");
}
