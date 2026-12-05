#!/usr/bin/env node
// Prototype codemod MCP server: two tools, `search` and `execute`, over stdio.
//
//   CODEMOD_CLI=/path/to/codemod node mcp/src/server.mjs
//
// Env: CODEMOD_CLI (default `codemod` on PATH, must be 2.1+), CODEMOD_MCP_STATE_DIR (temp
// workflows and the run store; default <tmpdir>/codemod-mcp), CODEMOD_MCP_REPO (the codemod
// checkout whose types and docs `search` indexes; default: this file's repo).
import { mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { moduleExports } from "./compose.mjs";
import { CAPABILITIES, execute } from "./execute.mjs";
import { fitSearch, pageResult } from "./results.mjs";
import { buildIndex, search } from "./search.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(process.env.CODEMOD_MCP_REPO ?? join(here, "..", ".."));
const typesDir = join(repoRoot, "crates", "cli", "npm", "types", "modules");
const config = {
  cli: process.env.CODEMOD_CLI ?? "codemod",
  stateDir: resolve(process.env.CODEMOD_MCP_STATE_DIR ?? join(tmpdir(), "codemod-mcp")),
  exports: moduleExports(typesDir),
};
mkdirSync(config.stateDir, { recursive: true });

let index = null;
const getIndex = () =>
  (index ??= buildIndex({
    typesDir,
    docsDir: join(repoRoot, "docs", "community"),
    guideDir: join(here, "..", "guide"),
    helperFile: join(here, "repo.ts"),
    repoRoot,
  }));

const INSTRUCTIONS = `Codemod: semantic search and multi-file edits on a local repository, by running TypeScript in the codemod workflow runtime.

When to use this instead of grep + manual edits:
- Renames and API changes across files: symbols().references follows imports, aliases, re-exports and barrels that text grep misses or over-matches.
- "Who calls / references X?", dataflow and reach questions (callGraph, dataflow, crawl).
- Multi-file edits you want to see as one diff before writing: every run is a dry run unless you pass apply: true.
- Testing an edit before touching the repo: sandbox: true applies it to a copy and runs your tests there.
Plain read/grep is fine for one known file or a quick text lookup: each call here costs ~0.2 s or more.

How to call: in Code Mode, inside \`execute\`: await tools.codemod.execute({ target, code }) and await tools.codemod.search({ query }). search may not be in the catalog listing: call it anyway. Without Code Mode, call the tools execute and search directly. target is the repo's absolute path; code is the body of an async main(); \`return\` JSON. You get { status, output, diff, logs, notices }.

Example: rename a function everywhere, as a dry run (read result.diff, then re-run with apply: true):
await tools.codemod.execute({ target: "/abs/path/to/repo", code: \`return await step("rename", () => {
  const name = parse({ path: "src/util.ts", text: files.read("src/util.ts") }).root().find("function oldName($$$) { $$$ }").field("name");
  const uses = symbols("typescript").references.get(name) ?? [];
  commitChanges([name.replace("newName"), ...uses.map((u) => u.node.replace("newName"))]);
  return uses.length; });\` });

Bound without imports (your own imports work too): repo.read/list/grep/astSearch/defs/edit/write/move/remove/sh and repo.git.status/diff; the namespaces workflow, semantic, astGrep, astEdit, files, deps, ai, git; and bare module names (step, parse, symbols, commitChanges, ...). search gives signatures and examples.
Rule: file reads and semantic lookups go inside step(() => ...) or forEachFile callbacks (repo.* does that for you). Helpers skip git-ignored paths.
Large results come back summarized (totals, the first files/items) with a resultId: page with execute({ resultId, part: "diff" | "output" | "logs", offset }) and its \`next\`; return compact JSON (counts, paths) rather than whole files.
Modes: dry run (default: diff only, commands skipped); sandbox: true (a throwaway copy; commands run there with allow: ["shell"]); apply: true (writes). Shell, network and AI need allow: [...]; repo.git needs none.
Patterns: use the file's language (.ts → typescript, .tsx → tsx); a pattern must be a complete node; leave \`export\` out of declaration patterns (it matches the export statement, whose name field is null). repo.defs(name) needs no pattern.`;

const server = new McpServer({ name: "codemod", version: "0.0.0-prototype" }, { instructions: INSTRUCTIONS });

server.registerTool(
  "search",
  {
    title: "Search the codemod APIs",
    description:
      "Find workflow runtime APIs (signatures, short docs, one example) and docs sections by what you want to do, e.g. 'find all callers of a function', 'edit text in a file', 'run the tests'.",
    inputSchema: {
      query: z.string().describe("What you want to do, in words, or an API name."),
      limit: z.number().int().min(1).max(20).optional().describe("Max API results (default 8)."),
    },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  async ({ query, limit }) => {
    const res = fitSearch(search(getIndex(), query, { limit }));
    return { content: [{ type: "text", text: JSON.stringify(res, null, 1) }] };
  },
);

server.registerTool(
  "execute",
  {
    title: "Run code in the codemod workflow runtime",
    description:
      "Use it for renames and API changes across files (follows imports, aliases, re-exports), who-calls/references and dataflow questions, multi-file edits reviewed as one diff, and testing an edit in a sandbox before writing; plain read/grep is fine for one known file. Runs TypeScript as the body of main() against a local repo, with the codemod APIs and repo.* helpers bound (tools.codemod.search finds signatures). `return` JSON. Dry run by default: output, logs and one diff per file, nothing written. sandbox: true applies to a throwaway copy and runs commands there; apply: true writes; allow grants shell/network/ai. approval() returns status 'pending' with how to continue.",
    inputSchema: {
      code: z.string().optional().describe("Workflow body (or a whole workflow.ts with `export default`)."),
      target: z.string().optional().describe("Absolute path of the directory to run on (a repository checkout). Not needed with resultId."),
      resultId: z.string().optional().describe("Page through a large earlier result instead of running code (from its `resultId`)."),
      part: z.enum(["diff", "output", "logs"]).optional().describe("With resultId: which part to page (default diff)."),
      path: z.array(z.union([z.string(), z.number()])).optional().describe("With resultId and part output: keys/indices of the nested value to page."),
      offset: z.number().int().min(0).optional().describe("With resultId: first file / item / line / char (default 0)."),
      limit: z.number().int().min(1).optional().describe("With resultId: max files / items / lines in the page."),
      charOffset: z.number().int().min(0).optional().describe("With resultId and part diff: continue inside one large file diff (from `next`)."),
      apply: z.boolean().optional().describe("Write the changes (default false: dry run)."),
      sandbox: z
        .boolean()
        .optional()
        .describe("Apply the changes to a throwaway copy of the target and run commands there; the target is not touched."),
      keepSandbox: z.boolean().optional().describe("Keep the sandbox copy and return its path (default: deleted)."),
      allow: z.array(z.enum(CAPABILITIES)).optional().describe("Capabilities to grant: shell, network, ai."),
      approve: z
        .union([z.literal(true), z.array(z.string())])
        .optional()
        .describe("Give approval() questions: their ids (e.g. 'approval:1') or true for all."),
      resume: z.string().optional().describe("Resume a saved (apply) run paused at an approval, by run id."),
      emitWorkflow: z.boolean().optional().describe("Also return the generated workflow.ts."),
      timeoutSeconds: z.number().int().min(1).max(3600).optional().describe("Whole call (default 900)."),
    },
    annotations: { destructiveHint: true, openWorldHint: false },
  },
  async (args) => {
    if (args.resultId) {
      const page = pageResult(args, config.stateDir);
      return { content: [{ type: "text", text: JSON.stringify(page, null, 1) }], isError: page.status === "error" };
    }
    if (!args.target) return { content: [{ type: "text", text: JSON.stringify({ status: "error", error: "target is required" }) }], isError: true };
    const res = await execute(args, config);
    const isError = res.status === "error" || res.status === "failed" || res.status === "timeout";
    return { content: [{ type: "text", text: JSON.stringify(res, null, 1) }], isError };
  },
);

// Seam for `execute_cloud`: same runtime and APIs, run in Codemod's cloud with its indexing.
// It is registered only once the user has signed in to codemod.com (the CLI's stored session);
// a sign-in during a session would register it and send tools/list_changed. Not built yet.
function cloudSession() {
  return null; // TODO: read the CLI's auth state (`codemod login`) when this is built.
}
if (cloudSession()) {
  // server.registerTool("execute_cloud", { ... }, async (args) => runInCloud(args, cloudSession()));
}

await server.connect(new StdioServerTransport());
