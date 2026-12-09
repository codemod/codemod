// Standalone workflow bodies: copy an example from search into execute, or
// put it inside main(ctx) in a workflow file with the same imports.
const imports = `import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { step } from "codemod/workflow";
`;
const nodes = `  // Positions are 1-based; use a column on the symbol's identifier.
  const at = (path, line, col) => parse({ path, text: files.read(path) }).root()
    .findAll({ rule: { kind: "identifier" } }).find((n) => {
      const { start, end } = n.range();
      return start.line === line - 1 && start.column <= col - 1 && end.column > col - 1;
    });
  const row = (n) => ({ id: n.key(), file: n.getRoot().relativeFilename(),
    line: n.range().start.line + 1, text: n.text().split("\\n")[0] });
`;
const sample = (name, doc, semanticImports, body) => ({
  type: "recipe",
  name,
  ref: `recipe:${name}`,
  doc,
  example: `${imports}import { ${semanticImports} } from "codemod/semantic";
return await step(${JSON.stringify(name)}, async () => {
${nodes}${body}
});`,
});

export const recipes = [
  sample(
    "definition",
    "Where is this symbol declared? Pick an identifier in its file; follow imports, aliases and re-exports with symbols.definition.",
    "symbols",
    `  const use = at("src/app.ts", 3, 10);
  return (symbols("typescript").definition.get(use) ?? [])
    .map(({ node, nameNode }) => row(nameNode ?? node));`,
  ),
  sample(
    "references",
    "Find references, uses and usages of a chosen symbol across files with symbols.references.",
    "symbols",
    `  const name = at("src/lib.ts", 1, 17);
  return (symbols("typescript").references.get(name) ?? []).map(({ node }) => row(node));`,
  ),
  sample(
    "calls",
    "Find callers or callees of a function, optionally multiple levels deep, with callGraph and crawl.",
    "callGraph, crawl",
    `  const fn = at("src/lib.ts", 1, 17).parent();
  const { callers } = callGraph("typescript"); // or { callees }
  const reached = await crawl(callers, fn, { maxDepth: 3 });
  return [...reached.keys()].filter((n) => !n.equals(fn)).map(row);`,
  ),
  sample(
    "call_path",
    "Find a shortest call path or call chain from one function to another with callGraph and crawl.",
    "callGraph, crawl",
    `  const from = at("src/app.ts", 2, 17).parent();
  const to = at("src/lib.ts", 1, 17).parent();
  const reached = await crawl(callGraph("typescript").callees, from, { stopAt: [to] });
  if (!reached.has(to)) return [];
  const path = [row(to)];
  for (let edge = reached.get(to); edge; edge = reached.get(edge.from)) path.push(row(edge.from));
  return path.reverse();`,
  ),
  sample(
    "trace_value",
    "Trace value flow: dataflow uses and calls walk forward; sources and returns walk backward.",
    "dataflow, crawl",
    `  const value = at("src/lib.ts", 2, 9);
  const { uses, calls } = dataflow("typescript");
  return [...(await crawl([uses, calls], value)).keys()].map(row);`,
  ),
];
