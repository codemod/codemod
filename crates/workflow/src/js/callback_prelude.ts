// ---- appended by the build to every extracted callback or function step ----
//
// The build puts this after a module that defines `__make`, and strips the
// types from the whole.

import {
  checkJson as __checkJson,
  describeError as __describe,
  fileHandle as __fileHandle,
  freeze as __freeze,
} from "codemod-internal:orchestrator";
import type { FileEffect as __FileEffect } from "codemod-internal:orchestrator";

/** Defined by the build: the callback, given the outside values it uses. */
declare const __make: (captures: Record<string, unknown>) => (...args: unknown[]) => unknown;

let __cb: (...args: unknown[]) => unknown;
let __lang: string | undefined;

/** `captures` is JSON; `language` is what the step's files are in, when known. */
export function __init(captures: string, language?: string | null): void {
  __lang = language ?? undefined;
  __cb = __make(__freeze(JSON.parse(captures)));
}

/** What became of one file. */
type __FileOutcome =
  | { ok: false; error: string }
  | {
      ok: true;
      effects: __FileEffect[];
      output: unknown;
      hasOutput: boolean;
      recoveredSyntax: boolean;
    };

// Whose commitChanges() calls are whose in a batch. Callbacks of a batch
// run together, but each runs on its own until its first `await`: a call
// made then is that callback's. One made later, while others may be
// running too, is nobody's, and the batch's commits stay shared.
let __owner: number | undefined;
let __ranges: [number, number][][] | undefined;
// Entries committed since the batch started: the host takes them all
// before each batch.
let __entries = 0;

/** Count what each `commitChanges()` call keeps (the host's hook says). */
function __trackCommits(): void {
  type Commit = ((...args: unknown[]) => unknown) & { __tracked?: boolean };
  const globals = globalThis as unknown as { __codemodCommit?: Commit };
  const commit = globals.__codemodCommit;
  if (typeof commit !== "function" || commit.__tracked) return;
  const commitChanges: Commit = (...args: unknown[]) => {
    const kept = commit(...args);
    const count = typeof kept === "number" ? kept : 0;
    if (count > 0 && __owner !== undefined)
      __ranges?.[__owner]?.push([__entries, __entries + count]);
    __entries += count;
  };
  commitChanges.__tracked = true;
  globals.__codemodCommit = commitChanges;
}

/** Run the callback for one file; never throws. */
async function __one(path: string, text: string, owner?: number): Promise<__FileOutcome> {
  const handle = __fileHandle(path, text, __lang);
  let output: unknown;
  try {
    let result: unknown;
    __owner = owner;
    try {
      result = __cb(handle.file);
    } finally {
      __owner = undefined;
    }
    output = __plain(await result);
    if (output !== undefined) __checkJson(output, "return value");
  } catch (error) {
    return { ok: false, error: __describe(error) };
  } finally {
    handle.close();
  }
  return {
    ok: true,
    effects: handle.effects,
    output: output === undefined ? null : output,
    hasOutput: output !== undefined,
    recoveredSyntax: handle.recoveredSyntax(),
  };
}

/**
 * Run the callback for a batch of files, concurrently: `texts[i]` is the
 * text of `paths[i]`. Each outcome has `commitRanges`, the entries of the
 * batch's commits its callback made on its own.
 */
export function __runBatch(paths: string[], texts: string[]): Promise<string> {
  __trackCommits();
  const ranges: [number, number][][] = paths.map(() => []);
  __ranges = ranges;
  __entries = 0;
  return Promise.all(paths.map((path, i) => __one(path, texts[i] as string, i))).then(
    (outcomes) => {
      if (__ranges === ranges) __ranges = undefined;
      return JSON.stringify(
        outcomes.map((outcome, i) => ({ ...outcome, commitRanges: ranges[i] })),
      );
    },
  );
}

/** Run a function step: call it with no arguments; never throws. */
export async function __runStep(): Promise<string> {
  try {
    let result = __plain(await __cb());
    if (result === undefined) result = null;
    __checkJson(result, "the step's result");
    return JSON.stringify({ ok: true, result });
  } catch (error) {
    const message =
      error && typeof error === "object" && "message" in error ? error.message : String(error);
    return JSON.stringify({ ok: false, error: message });
  }
}

/** Run a dependencyGraph callback with the live graph; never throws. Nodes and edges become text. */
export async function __runGraph(): Promise<string> {
  try {
    let result = __plain(await __cb(globalThis.__dependencyGraph));
    if (result === undefined) result = null;
    __checkJson(result, "the step's result");
    return JSON.stringify({ ok: true, result });
  } catch (error) {
    return JSON.stringify({ ok: false, error: __describe(error) });
  }
}

/**
 * Class instances with `toJSON` (`codemod/deps` packages, declarations,
 * edit results, graph nodes and edges, syntax nodes as their keys, and
 * lookups as their edges with nodes as keys) into plain values, as
 * JSON.stringify would make them.
 */
function __plain(value: unknown): unknown {
  // A Date stays a Date, so the JSON check can say what to do with it.
  if (value && typeof value === "object" && !(value instanceof Date)) {
    const prototype = Object.getPrototypeOf(value);
    if ("toJSON" in value && typeof value.toJSON === "function" && prototype !== Object.prototype) {
      return __plain(value.toJSON());
    }
    if (Array.isArray(value)) return value.map(__plain);
    if (prototype === Object.prototype) {
      const plain: Record<string, unknown> = {};
      // defineProperty keeps a `__proto__` key as data, where assigning it
      // would set the object's prototype.
      for (const [key, item] of Object.entries(value)) {
        Object.defineProperty(plain, key, {
          value: __plain(item),
          enumerable: true,
          writable: true,
          configurable: true,
        });
      }
      return plain;
    }
  }
  return value;
}

let __folded: unknown;

/** Start a `forEachFile` reducer's fold; `initial` is JSON. */
export function __reduceStart(initial: string): void {
  __folded = JSON.parse(initial);
}

/** Fold one file's output (as JSON) into the result; throws what the reducer throws. */
export async function __reduceOne(output: string, path: string): Promise<void> {
  __folded = await __cb(__folded, JSON.parse(output), path);
}

/** The folded result, as JSON. */
export function __reduceEnd(): string {
  const result = __folded === undefined ? null : __folded;
  __checkJson(result, "the reducer's result");
  return JSON.stringify(result);
}

/** Call the function with arguments (a JSON array): a shard function. Never throws. */
export async function __runCall(args: string): Promise<string> {
  try {
    let result = __plain(await __cb(...(JSON.parse(args) as unknown[])));
    if (result === undefined) result = null;
    __checkJson(result, "the function's result");
    return JSON.stringify({ ok: true, result });
  } catch (error) {
    return JSON.stringify({ ok: false, error: __describe(error) });
  }
}
