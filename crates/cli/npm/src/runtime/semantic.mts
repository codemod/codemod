// `codemod/semantic` in Node.js and Bun. Each step that calls it gets the
// engine's semantic analysis for that step (`run.semantic()`, opened at the
// first call): the same provider and the same `codemod/semantic` the CLI's
// steps use, answering in a runtime of its own in the addon
// (`SemanticBridge` in codemod-sandbox). Nodes go there as their keys and source ID and
// come back as nodes of roots parsed here from the text the analysis read;
// lookups and functions stay there, as handles.

import { realpathSync } from "node:fs";
import { isAbsolute, resolve } from "node:path";

import type { NativeRun, NativeSemantic } from "./addon.mts";
import { parseRoot } from "./ast-grep.mts";
import { context, type StepScope } from "./context.mts";

/** A value as the bridge passes it (see crates/codemod-sandbox/src/ast_grep/bridge.rs). */
type Wire = null | boolean | number | string | Wire[] | { [key: string]: Wire };

interface RootEntry {
  file: string | null;
  canonical: string;
  relative: string | null;
  language: string;
  textId: number;
  text?: string;
}

interface NodeLike {
  key(): string;
  getRoot(): RootLike;
  _semanticSourceId(): number;
}

interface RootLike {
  root(): NodeLike;
  filename(): string;
  source(): string;
  _language(): string;
  _semanticSourceId(): number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object";
}

function isNode(value: unknown): value is NodeLike {
  return (
    isRecord(value) &&
    typeof value.key === "function" &&
    typeof value.getRoot === "function" &&
    typeof value.kind === "function"
  );
}

function isRoot(value: unknown): value is RootLike {
  return (
    isRecord(value) && typeof value.root === "function" && typeof value.filename === "function"
  );
}

/** A step's semantic analysis, opened at the step's first call. */
export interface StepSemantic {
  /** The analysis; `types` turns the TypeScript 7 checker on if it opens now. */
  session(types: boolean): Session;
  /** End it, at the step's end. */
  close(): void;
}

/**
 * The analysis for a step: `files` are a `forEachFile` step's files
 * (relative to the target), `callback` the step's function, whose source
 * says whether it calls `types`, `scope` a `forEachFile` step's `semanticScope`.
 * A callback imported from its file is known by `callbackId`: the checker is
 * on when its file, or a file that one imports, imports `types`, as with the
 * CLI, whichever analysis the callback asks for first. `typed` says the same
 * of an inline callback (the build marked it).
 */
export function stepSemantic(
  run: NativeRun,
  step: StepScope,
  files: string[] | undefined,
  callback: string,
  scope?: string,
  callbackId?: string,
  typed = false,
): StepSemantic {
  let open: Session | undefined;
  return {
    session(types) {
      open ??= new Session(
        run.semantic({
          position: step.position,
          label: step.label,
          files,
          language: step.language,
          callbackId,
          callback,
          types: types || typed,
          scope,
        }),
      );
      return open;
    },
    close() {
      open?.close();
    },
  };
}

/** One step's analysis, through the addon. */
class Session {
  #native: NativeSemantic;
  #roots = new Map<string, unknown>();
  #sentSources = new Set<number>();
  #released: number[] = [];
  #registry = new FinalizationRegistry<number>((id) => this.#released.push(id));
  #closed = false;

  constructor(native: NativeSemantic) {
    this.#native = native;
  }

  close(): void {
    if (this.#closed) return;
    this.#closed = true;
    this.#native.close();
  }

  /** A function of `codemod/semantic`. */
  call(name: string, args: unknown[]): unknown {
    return this.#request({ call: name }, args);
  }

  /** A method of a handle (`"call"` for a function). */
  method(handle: number, name: string, args: unknown[]): unknown {
    return this.#request({ handle, method: name }, args);
  }

  property(handle: number, name: string): unknown {
    return this.#request({ handle, property: name });
  }

  /** Let the analysis drop the handle once `holder` is gone. */
  track(holder: object, handle: number): void {
    this.#registry.register(holder, handle);
  }

  #request(request: Record<string, Wire>, args?: unknown[]): unknown {
    const sources = new Map<number, { text: string; language: string }>();
    if (args) request.args = args.map((arg) => this.#encode(arg, 0, sources));
    if (sources.size) request.sources = Array.from(sources, ([id, source]) => ({ id, ...source }));
    if (this.#released.length) request.release = this.#released.splice(0);
    const answer = JSON.parse(this.#native.call(JSON.stringify(request))) as {
      ok?: Wire;
      roots?: RootEntry[];
      error?: { name: string; message: string };
    };
    for (const id of sources.keys()) this.#sentSources.add(id);
    if (answer.error) throw errorOf(answer.error);
    const roots = (answer.roots ?? []).map((entry) => this.#root(entry));
    return this.#decode(answer.ok ?? null, roots);
  }

  #root(entry: RootEntry): unknown {
    const key = `${entry.canonical}\0${entry.language}\0${entry.textId}`;
    let root = this.#roots.get(key);
    if (root === undefined) {
      if (entry.text === undefined) {
        throw new Error(`codemod/semantic: no text for ${entry.canonical}`);
      }
      root = parseRoot(
        entry.language,
        entry.text,
        entry.file ?? entry.canonical,
        entry.relative ?? undefined,
      );
      this.#roots.set(key, root);
    }
    return root;
  }

  #encode(
    value: unknown,
    depth: number,
    sources: Map<number, { text: string; language: string }>,
  ): Wire {
    if (depth > 64) throw new RangeError("codemod/semantic: an argument nests too deep");
    if (value === undefined) return { $undefined: true };
    if ((typeof value === "object" || typeof value === "function") && value !== null) {
      // A lookup or a function the analysis gave: its handle.
      const held = (value as { [HANDLE]?: (session: Session) => number })[HANDLE];
      if (typeof held === "function") return { $handle: held.call(value, this) };
    }
    if (value === null || typeof value !== "object") {
      if (typeof value === "function") {
        throw new TypeError("codemod/semantic: a function can't be passed to an analysis");
      }
      if (typeof value === "bigint") return Number(value);
      return value as Wire;
    }
    if (isNode(value)) {
      const id = value._semanticSourceId();
      if (!this.#sentSources.has(id) && !sources.has(id)) {
        const root = value.getRoot();
        sources.set(id, { text: root.source(), language: root._language() });
      }
      return {
        $node: fromTarget(value.key()),
        source: id,
      };
    }
    if (isRoot(value)) {
      const id = value._semanticSourceId();
      if (!this.#sentSources.has(id) && !sources.has(id))
        sources.set(id, { text: value.source(), language: value._language() });
      return {
        $rootOf: fromTarget(value.root().key()),
        source: id,
      };
    }
    if (Array.isArray(value)) return value.map((item) => this.#encode(item, depth + 1, sources));
    if (typeof (value as Iterable<unknown>)[Symbol.iterator] === "function") {
      return Array.from(value as Iterable<unknown>, (item) =>
        this.#encode(item, depth + 1, sources),
      );
    }
    const fields: Record<string, Wire> = {};
    for (const [name, field] of Object.entries(value))
      fields[name] = this.#encode(field, depth + 1, sources);
    return fields;
  }

  #decode(value: Wire, roots: unknown[]): unknown {
    if (value === null || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map((item) => this.#decode(item, roots));
    if (value.$undefined === true) return undefined;
    if (typeof value.$node === "string" && typeof value.root === "number") {
      const root = roots[value.root] as { nodeByKey(key: string): unknown };
      return root.nodeByKey(value.$node);
    }
    if (typeof value.$root === "number") return roots[value.$root];
    if (typeof value.$handle === "number") {
      if (value.type === "function") {
        return remoteFunction(this, value.$handle, String(value.name ?? ""));
      }
      return new Lookup(this, value.$handle);
    }
    const object: Record<string, unknown> = {};
    for (const [name, field] of Object.entries(value)) object[name] = this.#decode(field, roots);
    return object;
  }
}

/**
 * A key whose file is relative (a root from `parseFile(lang, "src/a.ts")`)
 * made to name the file in the target, as the analysis reads it.
 */
function fromTarget(key: string): string {
  const parts = /^(.*):(\d+-\d+:[^:]*)$/.exec(key);
  const target = context.getStore()?.run.target;
  if (!parts || !parts[1] || isAbsolute(parts[1]) || !target) return key;
  let file = resolve(target, parts[1]);
  try {
    file = realpathSync.native(file);
  } catch {
    // as resolved: the analysis says what is missing
  }
  return `${file}:${parts[2]}`;
}

function errorOf({ name, message }: { name: string; message: string }): Error {
  const make =
    name === "TypeError"
      ? TypeError
      : name === "RangeError"
        ? RangeError
        : name === "SyntaxError"
          ? SyntaxError
          : Error;
  const error = new make(message);
  if (error.name !== name) error.name = name;
  return error;
}

const HANDLE = Symbol("codemod.semantic.handle");

function foreign(): TypeError {
  return new TypeError(
    "codemod/semantic: this lookup was made in another step; ask for it in the step that uses it",
  );
}

/**
 * A lookup: a read-only map from a node to the edges that leave it, held
 * by the step's analysis.
 */
class Lookup {
  #session: Session;
  #handle: number;

  constructor(session: Session, handle: number) {
    this.#session = session;
    this.#handle = handle;
    session.track(this, handle);
  }

  [HANDLE](session: Session): number {
    if (session !== this.#session) throw foreign();
    return this.#handle;
  }

  get(node: unknown, ...options: unknown[]): unknown {
    return this.#session.method(this.#handle, "get", [node, ...options]);
  }

  has(node: unknown): boolean {
    return this.#session.method(this.#handle, "has", [node]) as boolean;
  }

  get size(): number {
    return this.#session.property(this.#handle, "size") as number;
  }

  keys(): IterableIterator<unknown> {
    return (this.#session.method(this.#handle, "keys", []) as unknown[]).values();
  }

  values(): IterableIterator<unknown> {
    return (this.#session.method(this.#handle, "values", []) as unknown[]).values();
  }

  entries(): IterableIterator<unknown> {
    return (this.#session.method(this.#handle, "entries", []) as unknown[]).values();
  }

  [Symbol.iterator](): IterableIterator<unknown> {
    return this.entries();
  }

  forEach(callback: (value: unknown, node: unknown, lookup: Lookup) => void, thisArg?: unknown) {
    const pairs = this.#session.method(this.#handle, "forEach", []) as [unknown, unknown][];
    for (const [node, value] of pairs) callback.call(thisArg, value, node, this);
  }

  toJSON(): unknown {
    return this.#session.method(this.#handle, "toJSON", []);
  }

  get [Symbol.toStringTag](): string {
    return "Lookup";
  }
}

/** A function the analysis gave (`symbols(lang).resolveModule`, ...). */
function remoteFunction(session: Session, handle: number, name: string): unknown {
  const fn = (...args: unknown[]) => session.method(handle, "call", args);
  Object.defineProperty(fn, "name", { value: name });
  // Passed back to the analysis, it is the function there.
  Object.defineProperty(fn, HANDLE, {
    value: (asker: Session) => {
      if (asker !== session) throw foreign();
      return handle;
    },
  });
  session.track(fn, handle);
  return fn;
}

/** The current step's analysis, or why there is none. */
function session(what: string, types = false): Session {
  const semantic = context.getStore()?.step?.semantic;
  if (!semantic) {
    throw new Error(
      `${what}: there is no semantic analysis here. It works inside workflow steps (a step's function or a forEachFile callback).`,
    );
  }
  return semantic.session(types);
}

function call(name: string, args: unknown[]): unknown {
  return session(`${name}()`, name === "types").call(name, args);
}

export function callGraph(...args: unknown[]): unknown {
  return call("callGraph", args);
}
export function dataflow(...args: unknown[]): unknown {
  return call("dataflow", args);
}
export function symbols(...args: unknown[]): unknown {
  return call("symbols", args);
}
export function types(...args: unknown[]): unknown {
  return call("types", args);
}
export function entryPoints(...args: unknown[]): unknown {
  return call("entryPoints", args);
}
export function lookup(...args: unknown[]): unknown {
  return call("lookup", args);
}
export function join(...args: unknown[]): unknown {
  return call("join", args);
}
/** As in the engine, it answers with a promise, and fails with a rejected one. */
export async function crawl(...args: unknown[]): Promise<unknown> {
  return call("crawl", args);
}
export function mutations(...args: unknown[]): unknown {
  return call("mutations", args);
}
export function resolveExport(...args: unknown[]): unknown {
  return call("resolveExport", args);
}
export function publicSpecifiers(...args: unknown[]): unknown {
  return call("publicSpecifiers", args);
}
export function hasTopLevelEffects(...args: unknown[]): unknown {
  return call("hasTopLevelEffects", args);
}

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
