// `join({ from, to, meta, by, language })`: a lookup with an edge from each
// `from` match to each `to` match whose captures name the same thing, built in
// one pass over the workspace.

import { host } from "codemod-internal:engine";
import { maybeText } from "codemod-internal:arguments";
import { type Key, keyOf, type Node, type Root } from "codemod-internal:keys";
import {
  about,
  type Edge,
  edgesOf,
  Entries,
  type Family,
  familyOf,
  isObject,
  Lookup,
} from "codemod-internal:lookup";

/** One side: a pattern or rule, the metavariable that joins, and what an edge holds. */
interface Side {
  name: "from" | "to";
  find: string | object;
  on: string;
  anchorsFunction: boolean;
}

function sideOf(spec: Record<string, unknown>, name: "from" | "to"): Side {
  const bad = (what: string) => new TypeError(`join({ ${name} }): ${what}`);
  const side = spec[name];
  if (!isObject(side)) throw bad("must be { find, on }");
  const { find } = side;
  if (typeof find !== "string" && !isObject(find)) {
    throw bad("`find` must be a pattern, or a rule as findAll() takes");
  }
  const on = maybeText(side.on);
  if (on === null) throw bad('`on` must name a metavariable of `find`, like "$NAME"');
  if (!/^\$[A-Z0-9_]+$/.test(on)) {
    throw bad(`\`on\` must be one metavariable, like "$NAME", and is "${on}"`);
  }
  if (typeof find === "string" && !find.includes(on)) {
    throw bad(`\`on\` is ${on}, and \`find\` does not capture it`);
  }
  const anchor = maybeText(side.anchor);
  if (anchor !== null && anchor !== "match" && anchor !== "function") {
    throw bad(`\`anchor\` is "match" (the default) or "function", and is "${anchor}"`);
  }
  return { name, find, on: on.slice(1), anchorsFunction: anchor === "function" };
}

/**
 * How two captures name the same thing: both resolve to the same declaration,
 * and where one does not they have the same text (`resolve`); by text; or
 * only by what a lookup resolves them to.
 */
type By = { how: "resolve" | "only"; through: Lookup } | { how: "text" };

function byOf(by: unknown, family: Family): By {
  if (by === undefined || by === null) {
    return { how: "resolve", through: new Lookup({ builtin: "definition", family }) };
  }
  if (by === "text") return { how: "text" };
  if (by instanceof Lookup && about(by).shape === "lookup") return { how: "only", through: by };
  throw new TypeError(
    'join({ by }): "text", or a lookup to resolve captures with, like symbols(lang).definition. Leave it out to resolve where the analysis can and compare text elsewhere.',
  );
}

const FUNCTIONS = new Set([
  "function_declaration",
  "generator_function_declaration",
  "function_expression",
  "function",
  "generator_function",
  "arrow_function",
  "method_definition",
  "function_definition",
  "lambda",
]);

function enclosingFunction(node: Node): Node | null {
  let current: Node | null = node;
  while (current && !FUNCTIONS.has(current.kind())) current = current.parent();
  return current;
}

interface Match {
  /** The text that the metavariable captured, and its node. */
  text: string;
  capture: Node;
  /** What the edge is from or to, and where it was found. */
  node: Node;
  site: Node;
}

function* matchesOf(root: Root, side: Side): Generator<Match> {
  let found: Node[];
  try {
    found = root.root().findAll(side.find);
  } catch (error) {
    throw new TypeError(
      `join({ ${side.name} }): \`find\` is not a pattern or rule: ${(error as Error)?.message ?? ""}`,
    );
  }
  for (const site of found) {
    const capture = site.getMatch(side.on);
    const node = capture && (side.anchorsFunction ? enclosingFunction(site) : site);
    if (capture && node) yield { text: capture.text(), capture, node, site };
  }
}

export function join(spec: unknown): Lookup {
  if (!isObject(spec)) throw new TypeError("join(spec): the spec must be an object");
  const from = sideOf(spec, "from");
  const to = sideOf(spec, "to");
  const meta = isObject(spec.meta) ? spec.meta : {};
  for (const name of Object.keys(meta)) {
    if (name === "node" || name === "from" || name === "site" || name === "name") {
      throw new TypeError(`join({ meta }): \`${name}\` is set on every edge; pick another name`);
    }
  }
  const language = maybeText(spec.language) ?? (host("parse.language", null) as string | null);
  if (language === null) {
    throw new TypeError('join(): name the language, join({ language: "tsx", from, to })');
  }
  const family = familyOf("join", language);
  const by = byOf(spec.by, family);

  const starts: Match[] = [];
  const ends: Match[] = [];
  for (const path of host("semantic.sources", family) as string[]) {
    // One that an earlier step of a dry run deleted cannot be read.
    const root = host("semantic.open", path) as Root | null;
    if (!root) continue;
    starts.push(...matchesOf(root, from));
    ends.push(...matchesOf(root, to));
  }
  const byText = Map.groupBy(ends, (end) => end.text);

  // What each capture resolves to. One that the analysis cannot resolve is
  // no error, unless a lookup was asked for.
  const resolved = new Map<Key, Key | null>();
  const declarationOf = (capture: Node): Key | null => {
    if (by.how === "text") return null;
    const key = capture.key();
    let declaration = resolved.get(key);
    if (declaration === undefined) {
      try {
        const [edge] = (edgesOf(by.through, capture) as Edge[] | undefined) ?? [];
        declaration = edge ? keyOf(edge.node, "join({ by })") : null;
      } catch (error) {
        if (by.how === "only") throw error;
        declaration = null;
      }
      resolved.set(key, declaration);
    }
    return declaration;
  };

  // Captures join on their declaration, whatever each file calls it
  // (`import { a as b }`).
  let byDeclaration: Map<Key | null, Match[]> | undefined;
  const entries = new Entries();
  const seen = new Set<string>();
  for (const { text, node, site, capture } of starts) {
    const declaration = declarationOf(capture);
    const joined: Match[] = [];
    if (declaration !== null) {
      byDeclaration ??= Map.groupBy(ends, (end) => declarationOf(end.capture));
      joined.push(...(byDeclaration.get(declaration) ?? []));
    }
    if (by.how !== "only") {
      for (const end of byText.get(text) ?? []) {
        if (declaration === null || declarationOf(end.capture) === null) joined.push(end);
      }
    }
    const key = node.key();
    for (const end of joined) {
      const pair = `${key}\n${end.node.key()}`;
      if (seen.has(pair)) continue;
      seen.add(pair);
      entries.edge(key, () => node, { node: end.node, site, name: text, ...meta });
    }
  }
  return entries.lookup("lookup");
}
