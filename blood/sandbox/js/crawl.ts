// `crawl(lookups, start, options)`: every node reached from `start` through
// the lookups' edges, breadth first, each once.

import { host } from "codemod-internal:engine";
import { isNode, keyOf, type Key, type Node, Nodes, type Root } from "codemod-internal:keys";
import {
  about,
  type Edge,
  edgesOf,
  Entries,
  isObject,
  listOf,
  Lookup,
} from "codemod-internal:lookup";

/**
 * How many nodes a crawl walks from before it fails, unless `maxSteps` says
 * otherwise: far more than a real trace takes, so reaching it means a lookup
 * that fans out without end.
 */
const MOST_STEPS = 10_000;

/** The items of a list, a Set, a generator. */
export function itemsOf(iterable: unknown, what: string): unknown[] {
  if (Array.isArray(iterable)) return Array.from(iterable);
  const iterate = isObject(iterable)
    ? (iterable as unknown as Iterable<unknown>)[Symbol.iterator]
    : undefined;
  if (typeof iterate !== "function") throw new TypeError(`${what} must be iterable`);
  return [...(iterable as unknown as Iterable<unknown>)];
}

function crawled(candidate: unknown): Lookup {
  if (!(candidate instanceof Lookup)) {
    const fromStep = isObject(candidate) && "lookup" in candidate;
    throw new TypeError(
      fromStep
        ? "crawl(lookups): this is a lookup an earlier step returned, as JSON. Make it a lookup again with lookup(result)."
        : "crawl(lookups): each lookup must be a built-in lookup or one lookup(edges) made. Make a Map into one with lookup([...map].flatMap(([from, tos]) => tos.map((to) => [from, to]))).",
    );
  }
  const { builtin, shape } = about(candidate);
  if (shape === "reached") throw new TypeError("crawl(lookups): a crawl's result is not a lookup.");
  if (shape === "entryPoints") {
    throw new TypeError(
      "crawl(lookups): entryPoints() maps a function to why it is an entry point, not to nodes. To crawl from the entry points, pass it as the start: crawl(callees, entryPoints(lang)).",
    );
  }
  if (builtin === "typeOf") {
    throw new TypeError(
      "crawl(lookups): typeOf maps a node to its type, not to nodes; it can't be crawled.",
    );
  }
  return candidate;
}

interface Limits {
  stop: Set<Key>;
  maxSteps: number;
  maxDepth: number;
}

function limitsOf(options: unknown): Limits {
  const limits: Limits = { stop: new Set(), maxSteps: MOST_STEPS, maxDepth: Infinity };
  if (options === undefined || options === null) return limits;
  if (!isObject(options)) throw new TypeError("crawl(..., options): options must be an object");
  // A typo would silently crawl everything: say so instead.
  for (const key of Object.keys(options)) {
    if (key !== "stopAt" && key !== "maxSteps" && key !== "maxDepth") {
      throw new TypeError(
        `crawl(..., options): unknown option \`${key}\`; expected \`stopAt\`, \`maxSteps\` or \`maxDepth\``,
      );
    }
  }
  const { stopAt } = options;
  if (stopAt !== undefined && stopAt !== null) {
    const what = "crawl(..., { stopAt })";
    for (const node of itemsOf(stopAt, what)) limits.stop.add(keyOf(node, what));
  }
  for (const name of ["maxSteps", "maxDepth"] as const) {
    const count = options[name];
    if (count === undefined || count === null) continue;
    if (typeof count !== "number" || !(count >= 1) || !Number.isInteger(count)) {
      throw new TypeError(`crawl(..., { ${name} }): ${name} must be a whole number of at least 1`);
    }
    limits[name] = count;
  }
  return limits;
}

interface Reached {
  key: Key;
  node: Node;
  /** The crawl stepped into a callee on the way. */
  inside: boolean;
  start: Node;
  depth: number;
}

export async function crawl(lookups: unknown, start: unknown, options?: unknown): Promise<Lookup> {
  const walk = (Array.isArray(lookups) ? Array.from(lookups) : [lookups]).map(crawled);
  let starts: unknown[];
  if (isNode(start) || typeof start === "string") starts = [start];
  else if (start instanceof Lookup) {
    starts = listOf(start, "as crawl()'s start").map((entry) => entry.node);
  } else starts = itemsOf(start, "crawl(lookups, start)");
  const { stop, maxSteps, maxDepth } = limitsOf(options);

  const reached = new Entries();
  // A node is walked on from at most twice: before and after the crawl
  // stepped into a callee. Once inside one, it does not step out to the
  // callee's other callers: the value comes back to the call it went in by,
  // through that call's own `argument` edge.
  const walked = [new Set<Key>(), new Set<Key>()];
  let level: Reached[] = [];
  const nodes = new Nodes();
  for (const given of starts) {
    const what = "crawl(lookups, start)";
    const key = keyOf(given, what);
    if (reached.has(key)) continue;
    const node = nodes.node(given, what)!;
    reached.add(key, node, null);
    walked[0].add(key);
    level.push({ key, node, inside: false, start: node, depth: 0 });
  }
  // Answers about calls open each file that the crawl reaches, and opening
  // those of a level together costs less. It is a hint only.
  const prepares = walk.some((lookup) => {
    const { builtin } = about(lookup);
    return builtin === "callees" || builtin === "callers";
  });
  let steps = 0;
  for (let depth = 0; level.length > 0; depth++) {
    const next: Reached[] = [];
    level = level.filter(({ key }) => !stop.has(key));
    if (prepares && depth < maxDepth && level.length > 0) {
      host(
        "semantic.prepare",
        level.map(({ node }) => rootOf(node)),
      );
    }
    for (const { key: _, node, inside, start } of level) {
      if (++steps > maxSteps) {
        throw new Error(
          `crawl(): stopped at the limit of ${maxSteps} steps, crawling from ${describe(start)}. Pass { maxSteps } to go further, or { maxDepth } to stop at a depth on purpose.`,
        );
      }
      if (depth >= maxDepth) continue;
      for (const lookup of walk) {
        const builtin = about(lookup).builtin !== undefined;
        const edges = edgesOf(lookup, node, { skipCallers: inside }) as Edge[] | undefined;
        for (const edge of edges ?? []) {
          // Only the built-in lookups say what a crossing is.
          const crossing = builtin ? edge.crossing : undefined;
          if (inside && crossing === "out") continue;
          const key = keyOf(edge.node, "crawl()");
          if (!reached.has(key)) reached.add(key, edge.node, { ...edge, from: node });
          // The value ends here: stored, returned, or passed to a call whose
          // result does not carry it.
          if (edge.stop === true) continue;
          const goesInside = inside || crossing === "into";
          const seen = walked[goesInside ? 1 : 0];
          if (seen.has(key)) continue;
          seen.add(key);
          next.push({ key, node: edge.node, inside: goesInside, start, depth: depth + 1 });
        }
      }
    }
    level = next;
  }
  return reached.lookup("reached");
}

const rootOf = (node: Node): Root => node.getRoot();

/** `` `text` at file:line:column ``. */
function describe(node: Node): string {
  const text = node.text();
  const snippet = [.../^[^\n]*/.exec(text)![0].replace(/\r$/, "")].slice(0, 60).join("");
  const root = node.getRoot() as Root & { relativeFilename(): string };
  const { line, column } = node.range().start;
  return `\`${snippet}${snippet.length < text.length ? "…" : ""}\` at ${root.relativeFilename() || "<text>"}:${line + 1}:${column + 1}`;
}
