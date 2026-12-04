// Smoke test: rename codemod-app's `trackActivity` to `recordActivity` the way an agent would,
// one MCP call per step, and time each call. Run it on a SCRATCH COPY of codemod-app.
//
//   CODEMOD_CLI=… node mcp/test/smoke-rename.mjs <scratch codemod-app> [--server <server.mjs>] [--new]
//
// --new also runs the calls only the current server has (defs, sandbox, repo.git).
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const here = dirname(fileURLToPath(import.meta.url));
const target = resolve(process.argv[2]);
const serverArg = process.argv.indexOf("--server");
const server = serverArg > 0 ? resolve(process.argv[serverArg + 1]) : join(here, "..", "src", "server.mjs");
const isNew = process.argv.includes("--new");

const transport = new StdioClientTransport({ command: process.execPath, args: [server], env: { ...process.env }, stderr: "pipe" });
const client = new Client({ name: "smoke-rename", version: "0.0.0" });
await client.connect(transport);

const rows = [];
async function call(label, name, args) {
  const t = Date.now();
  const res = await client.callTool({ name, arguments: args });
  const ms = Date.now() - t;
  const out = JSON.parse(res.content[0].text);
  rows.push({ label, ms, status: out.status ?? "ok" });
  return out;
}
const DEF = "packages/api/src/models/core/activity-tracker.ts";

await call("search: rename a function across files", "search", { query: "rename a function across files" });
const grep = await call("grep trackActivity", "execute", { target, code: `return (await repo.grep("trackActivity")).matches.length;` });
const ast = await call("astSearch definition (typescript)", "execute", {
  target,
  code: `return await repo.astSearch("export function trackActivity($$$) { $$$ }", { language: "typescript" });`,
});
const refs = await call("semantic references", "execute", {
  target,
  code: `return await workflow.step("refs", () => {
  const root = astGrep.parse({ path: ${JSON.stringify(DEF)}, text: files.read(${JSON.stringify(DEF)}) }).root();
  const name = root.find("function trackActivity($$$) { $$$ }").field("name");
  return (semantic.symbols("typescript").references.get(name) ?? []).length;
});`,
});
const renameCode = `return await workflow.step("rename trackActivity", () => {
  const root = astGrep.parse({ path: ${JSON.stringify(DEF)}, text: files.read(${JSON.stringify(DEF)}) }).root();
  const name = root.find("function trackActivity($$$) { $$$ }").field("name");
  const uses = semantic.symbols("typescript").references.get(name) ?? [];
  workflow.commitChanges([name.replace("recordActivity"), ...uses.map((u) => u.node.replace("recordActivity"))]);
  return uses.length;
});`;
const dry = await call("rename (dry run)", "execute", { target, code: renameCode });

let extra = {};
if (isNew) {
  const defs = await call("repo.defs", "execute", { target, code: `return await repo.defs("trackActivity");` });
  const boxed = await call("rename in sandbox + oxlint + git status", "execute", {
    target,
    sandbox: true,
    allow: ["shell"],
    code: `${renameCode.replace(/^return await /, "const n = await ")}
const touched = (await repo.grep("recordActivity", { glob: "packages/**/*.ts" })).matches.map((m) => m.path);
const changedFiles = [...new Set(touched)];
const lint = await repo.sh("pnpm exec oxlint " + changedFiles.join(" "), { timeout: "3m" });
const left = (await repo.grep("trackActivity", { glob: "packages/**/*.ts" })).matches;
const status = await repo.git.status();
return { references: n, files: changedFiles.length, lintExit: lint.exitCode, lintTail: (lint.stdout + lint.stderr).slice(-300), left, statusLines: status.output.split("\\n").length };`,
  });
  extra = { defs: defs.output, sandbox: { status: boxed.status, output: boxed.output, error: boxed.error, files: boxed.diff?.files?.length, sandbox_ms: boxed.timing_ms?.sandbox } };
}

await client.close();
console.log(JSON.stringify({
  grep: grep.output,
  astSearch: ast.output?.matches?.length ?? ast.output?.total ?? ast.output,
  references: refs.output ?? refs.error,
  dryRun: { status: dry.status, files: dry.diff?.files?.length, output: dry.output, error: dry.error },
  ...extra,
}, null, 1));
console.log("\nper-call latency:");
for (const r of rows) console.log(`  ${String(r.ms).padStart(6)} ms  ${r.status.padEnd(9)} ${r.label}`);
