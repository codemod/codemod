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
    helperFile: join(here, "repo.ts"),
    repoRoot,
  }));

const INSTRUCTIONS = `Codemod: understand, search and change code in a local repository by running TypeScript in the codemod workflow runtime.

1. search({ query }) to find the API you need (signatures, docs, an example).
2. execute({ code, target }) runs your code as the body of a workflow's main function against \`target\` (a directory). \`return\` a JSON value; it comes back as \`output\`, with the run's whole diff.

Bindings, without imports: repo (everyday helpers: repo.read, repo.list, repo.grep, repo.astSearch, repo.edit, repo.write, repo.move, repo.remove, repo.sh), workflow (step, forEachFile, shell, approval, commitChanges, ...), semantic (symbols, callGraph, dataflow, ...), astGrep (parse, astGrep), astEdit (replace, code, ensureImport, ...), files (files.read, createFile, moveFile, deleteFile), deps (dependencies, ...), ai (ask, agent, generate), git (branch, commit, pullRequest). Normal imports also work: import { symbols } from "codemod/semantic".

Rules of the runtime: reading files and semantic lookups happen inside step(() => ...) or forEachFile callbacks (repo.* helpers do that for you); the body itself only orchestrates. Runs are dry runs by default: nothing is written and you get the diff. Pass apply: true to write. Shell, network and AI are off unless you pass allow: ["shell" | "network" | "ai"]; shell also needs apply: true (dry runs skip commands).`;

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
    const res = search(getIndex(), query, { limit });
    return { content: [{ type: "text", text: JSON.stringify(res, null, 1) }] };
  },
);

server.registerTool(
  "execute",
  {
    title: "Run code in the codemod workflow runtime",
    description:
      "Run TypeScript as the body of a workflow's main(ctx) against a local directory, with the codemod APIs bound (see the server instructions; `search` finds them). `return` a JSON value. Dry run by default: returns output, logs and the whole-run diff, writes nothing. apply: true writes. allow grants shell/network/ai. A run that reaches approval() returns status 'pending' with how to continue.",
    inputSchema: {
      code: z.string().optional().describe("Workflow body (or a whole workflow.ts with `export default`)."),
      target: z.string().describe("Absolute path of the directory to run on (a repository checkout)."),
      apply: z.boolean().optional().describe("Write the changes (default false: dry run)."),
      allow: z.array(z.enum(CAPABILITIES)).optional().describe("Capabilities to grant: shell, network, ai."),
      approve: z
        .union([z.literal(true), z.array(z.string())])
        .optional()
        .describe("Give approval() questions: their ids (e.g. 'approval:1') or true for all."),
      resume: z.string().optional().describe("Resume a saved (apply) run paused at an approval, by run id."),
      emitWorkflow: z.boolean().optional().describe("Also return the generated workflow.ts."),
      timeoutSeconds: z.number().int().min(1).max(3600).optional(),
    },
    annotations: { destructiveHint: true, openWorldHint: false },
  },
  async (args) => {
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
