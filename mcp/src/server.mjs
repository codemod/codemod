#!/usr/bin/env node
// Codemod workflow runtime MCP prototype over stdio.
//
//   CODEMOD_CLI=/path/to/codemod node mcp/src/server.mjs
//
// Env: CODEMOD_CLI (default `codemod` on PATH, must be 2.1+), CODEMOD_MCP_STATE_DIR (temp
// workflows and the run store; default <tmpdir>/codemod-mcp), CODEMOD_MCP_REPO (the codemod
// checkout whose types and docs `search` indexes; default: this file's repo),
// CODEMOD_MCP_PROFILE (`primitives`, the default, or `intent`).
import { mkdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { moduleExports } from "./compose.mjs";
import { CAPABILITIES, execute } from "./execute.mjs";
import { createIntentCache, registerIntent } from "./intent.mjs";
import { recipes } from "./recipes.mjs";
import { fitSearch, pageResult } from "./results.mjs";
import { buildIndex, search } from "./search.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(process.env.CODEMOD_MCP_REPO ?? join(here, "..", ".."));
const typesDir = join(repoRoot, "crates", "cli", "npm", "types", "modules");
const profile = process.env.CODEMOD_MCP_PROFILE ?? "primitives";
if (profile !== "primitives" && profile !== "intent") {
  throw new Error("CODEMOD_MCP_PROFILE must be primitives or intent");
}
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
    recipes,
    repoRoot,
  }));

const instructions = readFileSync(join(here, "instructions.md"), "utf8").trim();
const intent = profile === "intent" ? createIntentCache() : null;

const server = new McpServer(
  { name: "codemod", version: "0.0.0-prototype" },
  {
    instructions: intent
      ? `${instructions}\n\nDirect semantic tools: definition, references, calls and call_path take source locations and return nodes you can query by id.`
      : instructions,
  },
);

server.registerTool(
  "search",
  {
    title: "Search the codemod APIs",
    description:
      "Find Codemod runtime primitives, runnable semantic recipes, and workflow documentation.",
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
      "Compose Codemod runtime primitives for semantic queries across files and safe multi-file edits. Runs TypeScript as a workflow or the body of main(ctx); search finds imports and examples. Return JSON. Dry run by default: nothing is written; get output, logs, and one diff per file. Use sandbox: true to apply to a throwaway copy, or apply: true to write to the target.",
    inputSchema: {
      code: z
        .string()
        .optional()
        .describe("Workflow body (or a whole workflow.ts with `export default`)."),
      target: z
        .string()
        .optional()
        .describe(
          "Absolute path of the directory to run on (a repository checkout). Not needed with resultId.",
        ),
      resultId: z
        .string()
        .optional()
        .describe(
          "Page through a large earlier result instead of running code (from its `resultId`).",
        ),
      part: z
        .enum(["diff", "output", "logs"])
        .optional()
        .describe("With resultId: which part to page (default diff)."),
      path: z
        .array(z.union([z.string(), z.number()]))
        .optional()
        .describe("With resultId and part output: keys/indices of the nested value to page."),
      offset: z
        .number()
        .int()
        .min(0)
        .optional()
        .describe("With resultId: first file / item / line / char (default 0)."),
      limit: z
        .number()
        .int()
        .min(1)
        .optional()
        .describe("With resultId: max files / items / lines in the page."),
      charOffset: z
        .number()
        .int()
        .min(0)
        .optional()
        .describe(
          "With resultId and part diff: continue inside one large file diff (from `next`).",
        ),
      apply: z.boolean().optional().describe("Write the changes (default false: dry run)."),
      sandbox: z
        .boolean()
        .optional()
        .describe(
          "Apply the changes to a throwaway copy of the target and run commands there; the target is not touched.",
        ),
      keepSandbox: z
        .boolean()
        .optional()
        .describe("Keep the sandbox copy and return its path (default: deleted)."),
      allow: z
        .array(z.enum(CAPABILITIES))
        .optional()
        .describe("Capabilities to grant: shell, network, ai."),
      approve: z
        .union([z.literal(true), z.array(z.string())])
        .optional()
        .describe("Give approval() questions: their ids (e.g. 'approval:1') or true for all."),
      resume: z
        .string()
        .optional()
        .describe("Resume a saved (apply) run paused at an approval, by run id."),
      emitWorkflow: z.boolean().optional().describe("Also return the generated workflow.ts."),
      timeoutSeconds: z
        .number()
        .int()
        .min(1)
        .max(3600)
        .optional()
        .describe("Whole call (default 900)."),
    },
    annotations: { destructiveHint: true, openWorldHint: false },
  },
  async (args) => {
    if (args.resultId) {
      const page = pageResult(args, config.stateDir);
      return {
        content: [{ type: "text", text: JSON.stringify(page, null, 1) }],
        isError: page.status === "error",
      };
    }
    if (!args.target)
      return {
        content: [
          { type: "text", text: JSON.stringify({ status: "error", error: "target is required" }) },
        ],
        isError: true,
      };
    const write = args.apply || args.resume;
    if (write) intent?.invalidate(args.target);
    const res = await execute(args, config);
    if (write) intent?.invalidate(args.target);
    const isError = res.status === "error" || res.status === "failed" || res.status === "timeout";
    return { content: [{ type: "text", text: JSON.stringify(res, null, 1) }], isError };
  },
);

if (intent) registerIntent(server, config, intent);

await server.connect(new StdioServerTransport());
