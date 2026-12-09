import { parse, type SgNode } from "codemod:ast-grep";
import { files } from "codemod:files";
import { callGraph, crawl, symbols, type AnalysisLanguage } from "codemod:semantic";

export type Location =
  | { file: string; line: number; column?: number }
  | { file: string; snippet: string }
  | { file: string; key: string }
  | { name: string };

export type Request =
  | { intent: "definition"; at: Location }
  | { intent: "references"; at: Location }
  | { intent: "calls"; at: Location; direction: "callers" | "callees"; depth: number }
  | { intent: "call_path"; from: Location; to: Location };

const languages: Record<string, AnalysisLanguage> = {
  ts: "typescript",
  mts: "typescript",
  cts: "typescript",
  tsx: "tsx",
  js: "javascript",
  mjs: "javascript",
  cjs: "javascript",
  jsx: "jsx",
  py: "python",
  rs: "rust",
};
const funct =
  /^(function_declaration|generator_function_declaration|function_definition|function_expression|generator_function|arrow_function|method_definition|lambda|function_item|closure_expression)$/;
const identifier =
  /(?:^|_)identifier$|^(shorthand_property_identifier_pattern|shorthand_property_identifier|field_identifier|namespace_identifier)$/;
const isIdentifier = (node: SgNode) => identifier.test(String(node.kind()));
const limit = 50;

function language(file: string): AnalysisLanguage {
  const lang = languages[file.split(".").pop() ?? ""];
  if (!lang) throw new Error(`Unsupported source file: ${file}`);
  return lang;
}

function row(node: SgNode) {
  const root = node.getRoot();
  const { start } = node.range();
  return {
    key: node.key(),
    file: root.relativeFilename(),
    line: start.line + 1,
    column: start.column + 1,
    snippet: (
      root
        .source()
        .split("\n", start.line + 1)
        .at(-1) ?? node.text()
    )
      .trim()
      .slice(0, 160),
  };
}

function distinct(nodes: SgNode[]): SgNode[] {
  return [...new Map(nodes.map((n) => [n.key(), n])).values()];
}

function render(nodes: SgNode[], message: string | null = null, candidates = false) {
  return {
    rows: nodes.slice(0, limit).map(row),
    more: Math.max(0, nodes.length - limit),
    message,
    candidates,
  };
}

function source(file: string, text = files.read(file)) {
  return parse({ path: file, text, language: language(file) });
}

function declaredName(node: SgNode) {
  const parent = node.parent();
  return (
    !!parent &&
    /declaration|definition|declarator|function_item/.test(String(parent.kind())) &&
    parent.field("name")?.key() === node.key()
  );
}

function nameCandidates(name: string) {
  const found: SgNode[] = [];
  // This is fallback candidate discovery, not symbol resolution by spelling.
  for (const file of files.list("**/*.{ts,mts,cts,tsx,js,mjs,cjs,jsx,py,rs}")) {
    if (file.split("/").some((part) => [".git", "node_modules", ".venv", "target"].includes(part)))
      continue;
    const text = files.read(file);
    if (!text.includes(name)) continue;
    const ids = source(file, text)
      .root()
      .findAll({ rule: { regex: `^${name.replace(/[$]/g, "\\$")}$` } });
    found.push(...ids.filter((node) => isIdentifier(node) && declaredName(node)));
  }
  return distinct(found);
}

function atLocation(loc: Exclude<Location, { name: string }>, forCalls: boolean) {
  const root = source(loc.file);
  if ("key" in loc) {
    const node = root.nodeByKey(loc.key);
    return node ? [node] : [];
  }
  const text = root.source();
  const lines = text.split("\n");
  let line: number;
  let col: number | undefined;
  let end: number | undefined;
  if ("snippet" in loc) {
    const offset = text.indexOf(loc.snippet);
    if (offset < 0) return [];
    if (text.indexOf(loc.snippet, offset + 1) !== -1)
      throw new Error("Snippet appears more than once; use file:line:col.");
    const before = text.slice(0, offset).split("\n");
    line = before.length - 1;
    const indent = loc.snippet.length - loc.snippet.trimStart().length;
    if (loc.snippet.includes("\n")) throw new Error("Use a single-line snippet or file:line:col.");
    col = before[before.length - 1].length + indent;
    end = col + loc.snippet.trim().length;
  } else {
    line = loc.line - 1;
    col = loc.column === undefined ? undefined : loc.column - 1;
  }
  if (!lines[line]?.length) return [];

  const ids: SgNode[] = [];
  const functions: SgNode[] = [];
  const stack = [root.root()];
  while (stack.length) {
    const node = stack.pop()!;
    const span = node.range();
    if (span.start.line > line || span.end.line < line) continue;
    const start = span.start.line === line ? span.start.column : 0;
    const stop = span.end.line === line ? span.end.column : Infinity;
    if (col !== undefined && (stop <= col || start >= (end ?? col + 1))) continue;
    if (isIdentifier(node)) ids.push(node);
    if (forCalls && funct.test(String(node.kind())) && span.start.line === line)
      functions.push(node);
    stack.push(
      ...node
        .children()
        .filter((n) => n.isNamed())
        .reverse(),
    );
  }
  // Without a column, a declaration line selects its name, not the identifiers
  // in the parameter list or body. Any remaining ambiguity is reported.
  if (col === undefined || end !== undefined) {
    const names = ids.filter(declaredName);
    if (names.length) return names;
  }
  if (ids.length) return ids;
  return distinct(functions);
}

function functionNode(node: SgNode, lang: AnalysisLanguage): SgNode | null {
  if (funct.test(String(node.kind()))) return node;
  const def = symbols(lang).definition.get(node)?.[0];
  const candidate = def?.nameNode ?? def?.node ?? node;
  if (funct.test(String(candidate.kind()))) return candidate;
  const parent = candidate.parent();
  if (parent && funct.test(String(parent.kind())) && parent.field("name")?.equals(candidate))
    return parent;
  const declaration = [candidate, parent].find(
    (n) => n && /^(variable_declarator|assignment)$/.test(String(n.kind())),
  );
  const value = declaration?.field("value") ?? declaration?.field("right");
  return value && funct.test(String(value.kind())) ? value : null;
}

function references(node: SgNode, lang: AnalysisLanguage) {
  const { references: lookup, definition } = symbols(lang);
  const seeds = [node];
  if (lang === "python") {
    const def = definition.get(node)?.[0];
    if (def) seeds.push(def.nameNode ?? def.node);
  }
  const queried = new Set<string>();
  const result: SgNode[] = [];
  for (const seed of seeds) {
    if (queried.has(seed.key())) continue;
    queried.add(seed.key());
    for (const { node: use } of lookup.get(seed) ?? []) {
      result.push(use);
      // A Python import can be both a reference to a name in another module
      // and a declaration with its own local references.
      if (lang === "python") {
        const binding = [use, ...use.ancestors()].find((n) => n.is("aliased_import"));
        const alias = binding?.field("alias");
        if (alias && !queried.has(alias.key())) seeds.push(alias);
      }
    }
  }
  return distinct(result);
}

function select(location: Location, forCalls: boolean) {
  if ("name" in location) {
    return {
      answer: render(
        nameCandidates(location.name),
        "Choose a declaration and pass its id or location.",
        true,
      ),
    };
  }
  const nodes = atLocation(location, forCalls);
  if (nodes.length !== 1) {
    return {
      answer: render(
        nodes,
        nodes.length
          ? "Ambiguous location; pass an id or a column."
          : "No symbol at this location.",
        true,
      ),
    };
  }
  return { node: nodes[0] };
}

/** Compose semantic lookups inside a workflow step. Output rows contain only JSON. */
export async function inspect(request: Request) {
  const isCall = request.intent === "calls" || request.intent === "call_path";
  const first = select(request.intent === "call_path" ? request.from : request.at, isCall);
  if ("answer" in first) return first.answer;
  const node = first.node;
  const lang = language(node.getRoot().relativeFilename());

  if (request.intent === "definition") {
    return render(
      distinct((symbols(lang).definition.get(node) ?? []).map((r) => r.nameNode ?? r.node)),
    );
  }
  if (request.intent === "references") {
    return render(references(node, lang));
  }

  const fn = functionNode(node, lang);
  if (!fn) return render([], "No resolved function at this location.");
  const graph = callGraph(lang);
  if (request.intent === "calls") {
    const reached = await crawl(graph[request.direction], fn, { maxDepth: request.depth });
    return render([...reached.keys()].filter((n) => !n.equals(fn)));
  }

  const second = select(request.to, true);
  if ("answer" in second) return second.answer;
  const destination = functionNode(second.node, language(second.node.getRoot().relativeFilename()));
  if (!destination) return render([], "No resolved function at the destination.");
  const reached = await crawl(graph.callees, fn, { stopAt: [destination] });
  if (!reached.has(destination)) return render([], "No resolved call path.");
  const path = [destination];
  for (let edge = reached.get(destination); edge; edge = reached.get(edge.from))
    path.push(edge.from);
  return render(path.reverse());
}
