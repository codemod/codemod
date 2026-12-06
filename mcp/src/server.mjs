#!/usr/bin/env node
// Codemod MCP server (prototype), over stdio. One server, three profiles (CODEMOD_MCP_PROFILE):
//   codefirst (default)  api_docs + execute, with one-line repo.* helpers
//   lookup               + definition, references, callers, grep, outline
//   bench                lookup's tools, described for a coding agent working on a task
//
//   CODEMOD_CLI=/path/to/codemod node mcp/src/server.mjs
//
// Env: CODEMOD_CLI (default `codemod` on PATH, must be 2.1+), CODEMOD_MCP_PROFILE,
// CODEMOD_MCP_TARGET (default target; default: the server's working directory),
// CODEMOD_MCP_STATE_DIR (temp workflows and the run store; default <tmpdir>/codemod-mcp),
// CODEMOD_MCP_REPO (the codemod checkout whose types, docs and cookbook api_docs indexes;
// default: this file's repo).
import { mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { moduleExports } from "./compose.mjs";
import { loadApiExamples, loadRecipes } from "./cookbook.mjs";
import { CAPABILITIES, execute } from "./execute.mjs";
import { LOOKUP_TOOLS, runLookup } from "./lookup.mjs";
import { buildInstructions, descriptions, hasLookupTools, profileFromEnv } from "./profiles.mjs";
import { fitSearch, pageResult } from "./results.mjs";
import { buildIndex, search } from "./search.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(process.env.CODEMOD_MCP_REPO ?? join(here, "..", ".."));
const typesDir = join(repoRoot, "crates", "cli", "npm", "types", "modules");
const cookbookDir = join(repoRoot, "docs", "cookbook");
const profile = profileFromEnv(process.env.CODEMOD_MCP_PROFILE);
const config = {
  cli: process.env.CODEMOD_CLI ?? "codemod",
  stateDir: resolve(process.env.CODEMOD_MCP_STATE_DIR ?? join(tmpdir(), "codemod-mcp")),
  exports: moduleExports(typesDir),
  defaultTarget: resolve(process.env.CODEMOD_MCP_TARGET ?? process.cwd()),
};
mkdirSync(config.stateDir, { recursive: true });

const recipes = loadRecipes(cookbookDir);
let index = null;
const getIndex = () =>
  (index ??= buildIndex({
    typesDir,
    docsDir: join(repoRoot, "docs", "community"),
    guideDir: join(here, "..", "guide"),
    helperFile: join(here, "repo.ts"),
    repoRoot,
    recipes,
    apiExamples: loadApiExamples(join(cookbookDir, "apis.md")),
  }));

// The guidance agents get in their system prompt: the frame, the profile's sections, and
// recipes from the cookbook.
const INSTRUCTIONS = buildInstructions(profile, { dir: join(here, "instructions"), recipes, defaultTarget: process.env.CODEMOD_MCP_TARGET ? config.defaultTarget : null });
const DESCRIPTIONS = descriptions(profile);

const server = new McpServer({ name: "codemod", version: `0.0.0-prototype+${profile}` }, { instructions: INSTRUCTIONS });
const text = (value, isError = false) => ({ content: [{ type: "text", text: typeof value === "string" ? value : JSON.stringify(value, null, 1) }], isError });
const targetArg = z.string().optional().describe(`Absolute path of the repository (default: ${config.defaultTarget}).`);

server.registerTool(
  "api_docs",
  {
    title: "Codemod API reference",
    description: DESCRIPTIONS.api_docs,
    inputSchema: {
      query: z.string().describe("An API name, or what you want to write code for ('callers of a function', 'recipe 11')."),
      limit: z.number().int().min(1).max(20).optional().describe("Max API results (default 8)."),
    },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  async ({ query, limit }) => text(fitSearch(search(getIndex(), query, { limit, profile }))),
);

server.registerTool(
  "execute",
  {
    title: "Run code in the codemod workflow runtime",
    description: DESCRIPTIONS.execute,
    inputSchema: {
      code: z.string().optional().describe("Workflow body (or a whole workflow.ts with `export default`)."),
      target: targetArg,
      resultId: z.string().optional().describe("Page through a large earlier result instead of running code (from its `resultId`)."),
      part: z.enum(["diff", "output", "logs"]).optional().describe("With resultId: which part to page (default diff)."),
      path: z.array(z.union([z.string(), z.number()])).optional().describe("With resultId and part output: keys/indices of the nested value to page."),
      offset: z.number().int().min(0).optional().describe("With resultId: first file / item / line / char (default 0)."),
      limit: z.number().int().min(1).optional().describe("With resultId: max files / items / lines in the page."),
      charOffset: z.number().int().min(0).optional().describe("With resultId and part diff: continue inside one large file diff (from `next`)."),
      apply: z.boolean().optional().describe("Write the changes (default false: dry run)."),
      sandbox: z.boolean().optional().describe("Apply the changes to a throwaway copy of the target and run commands there; the target is not touched."),
      keepSandbox: z.boolean().optional().describe("Keep the sandbox copy and return its path (default: deleted)."),
      allow: z.array(z.enum(CAPABILITIES)).optional().describe("Capabilities to grant: shell, network, ai."),
      approve: z.union([z.literal(true), z.array(z.string())]).optional().describe("Give approval() questions: their ids (e.g. 'approval:1') or true for all."),
      resume: z.string().optional().describe("Resume a saved (apply) run paused at an approval, by run id."),
      emitWorkflow: z.boolean().optional().describe("Also return the generated workflow.ts."),
      timeoutSeconds: z.number().int().min(1).max(3600).optional().describe("Whole call (default 900)."),
    },
    annotations: { destructiveHint: true, openWorldHint: false },
  },
  async (args) => {
    if (args.resultId) {
      const page = pageResult(args, config.stateDir);
      return text(page, page.status === "error");
    }
    const res = await execute({ ...args, target: args.target ?? config.defaultTarget }, config);
    return text(res, res.status === "error" || res.status === "failed" || res.status === "timeout");
  },
);

if (hasLookupTools(profile)) {
  const page = {
    offset: z.number().int().min(0).optional().describe("First row (default 0); from the answer's `more:` line."),
    limit: z.number().int().min(1).max(200).optional().describe("Rows per page (default 50)."),
    target: targetArg,
  };
  const symbol = z.string().describe('A name ("fetchUser") or a position: "path/file.ts:LINE", "path:LINE:COL" or "path:LINE:Name".');
  const schemas = {
    definition: { symbol, ...page },
    references: { symbol, ...page },
    callers: { symbol: symbol.describe('The function, method or class: a name or "path:LINE[:Name]".'), ...page },
    grep: {
      pattern: z.string().describe("Text to find (a regular expression with regex: true)."),
      glob: z.string().optional().describe('Files to search, e.g. "**/*.py" (default: every text file git does not ignore).'),
      regex: z.boolean().optional(),
      ignoreCase: z.boolean().optional(),
      ...page,
    },
    outline: { file: z.string().describe("Path of the file, relative to the target."), ...page },
  };
  for (const tool of LOOKUP_TOOLS) {
    server.registerTool(
      tool,
      { title: tool, description: DESCRIPTIONS[tool], inputSchema: schemas[tool], annotations: { readOnlyHint: true, openWorldHint: false } },
      async (args) => {
        const r = await runLookup(tool, args, config);
        return text(r.text, r.isError);
      },
    );
  }
}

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
