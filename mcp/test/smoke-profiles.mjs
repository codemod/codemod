// Smoke test of the three profiles on a real repository: start the server per profile, make 5
// representative calls, and record answer sizes and latency.
//
//   CODEMOD_CLI=/path/to/codemod node mcp/test/smoke-profiles.mjs <repo> \
//     --symbol CsrfViewMiddleware --fn constant_time_compare --file django/middleware/csrf.py \
//     --text csrf_token --glob "**/*.py" [--json out.json]
import { writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const here = dirname(fileURLToPath(import.meta.url));
const argv = process.argv.slice(2);
const flag = (name, fallback) => {
  const i = argv.indexOf(`--${name}`);
  return i >= 0 ? argv[i + 1] : fallback;
};
const target = resolve(argv[0]);
const symbol = flag("symbol");
const fn = flag("fn", symbol);
const file = flag("file");
const text = flag("text", symbol);
const glob = flag("glob", "**/*");
const q = JSON.stringify;

const calls = {
  codefirst: [
    ["api_docs", { query: `where is ${symbol} defined` }],
    ["execute", { code: `const hits = await step(forEachFile({ include: ${q(glob)}, containing: ${q(text)} }, (file) =>\n  file.text.split("\\n").flatMap((l, i) => (l.includes(${q(text)}) ? [\`\${file.path}:\${i + 1}: \${l.trim().slice(0, 120)}\`] : [])),\n));\nconst rows = hits.outputs.flat();\nreturn { total: rows.length, rows: rows.slice(0, 50) };` }],
    ["execute", { code: `return await repo.def(${q(symbol)});` }],
    ["execute", { code: `const r = await repo.refs(${q(symbol)});\nreturn { total: r.length, meta: r.meta, rows: r.slice(0, 50).map((x) => \`\${x.path}:\${x.line} \${x.kind}\`) };` }],
    ["execute", { code: `const r = await repo.callers(${q(fn)});\nreturn { total: r.length, rows: r.slice(0, 50).map((x) => \`\${x.path}:\${x.line} \${x.caller}: \${x.text}\`) };` }],
  ],
  lookup: [
    ["grep", { pattern: text, glob }],
    ["definition", { symbol }],
    ["references", { symbol }],
    ["callers", { symbol: fn }],
    ["outline", { file }],
  ],
};
calls.bench = calls.lookup;

const results = [];
for (const profile of ["codefirst", "lookup", "bench"]) {
  const transport = new StdioClientTransport({
    command: process.execPath,
    args: [join(here, "..", "src", "server.mjs")],
    env: { ...process.env, CODEMOD_MCP_PROFILE: profile, CODEMOD_MCP_TARGET: target, CODEMOD_CLI: resolve(process.env.CODEMOD_CLI ?? join(here, "..", ".bin", "codemod")) },
    stderr: "pipe",
  });
  const client = new Client({ name: "smoke", version: "0" });
  const t0 = Date.now();
  await client.connect(transport);
  const startMs = Date.now() - t0;
  const instructions = client.getInstructions() ?? "";
  const tools = (await client.listTools()).tools.map((t) => t.name);
  for (const [name, args] of calls[profile]) {
    const t = Date.now();
    const res = await client.callTool({ name, arguments: args });
    const ms = Date.now() - t;
    const body = res.content[0].text;
    let summary = body.split("\n")[0].slice(0, 140);
    try {
      const j = JSON.parse(body);
      summary = j.status ? `${j.status} ${JSON.stringify(j.output ?? j.error ?? j.codebase ?? "").slice(0, 120)}` : JSON.stringify(j.codebase?.note ?? j.results?.[0]?.ref ?? "").slice(0, 120);
    } catch {}
    results.push({ profile, tool: name, args: name === "execute" ? { code: args.code.split("\n")[0].slice(0, 80) } : args, ms, chars: body.length, lines: body.split("\n").length, isError: Boolean(res.isError), summary });
    console.log(`${profile.padEnd(9)} ${name.padEnd(10)} ${String(ms).padStart(6)} ms ${String(body.length).padStart(6)} chars ${res.isError ? "ERROR " : ""}${summary}`);
  }
  console.log(`${profile.padEnd(9)} (server start ${startMs} ms, instructions ${instructions.length} chars / ${instructions.split(/\s+/).filter(Boolean).length} words, tools: ${tools.join(", ")})\n`);
  await client.close();
}
const out = flag("json");
if (out) writeFileSync(out, JSON.stringify({ target, symbol, fn, file, text, glob, results }, null, 1));
