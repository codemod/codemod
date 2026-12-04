// End-to-end check of the prototype: an MCP client (official SDK) talks to the server over
// stdio, the way an agent would. Every target is a scratch copy made here.
//
//   CODEMOD_CLI=/path/to/codemod-2.1 node mcp/test/client.mjs [--mid <dir>]
//
// --mid <dir>: a mid-size scratch repo (git) for the latency of a semantic lookup.
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const here = dirname(fileURLToPath(import.meta.url));
const scratch = resolve(process.env.MCP_TEST_SCRATCH ?? join(here, "..", ".scratch", "test"));
const midArg = process.argv.indexOf("--mid");
const mid = midArg > 0 ? resolve(process.argv[midArg + 1]) : null;

rmSync(scratch, { recursive: true, force: true });
mkdirSync(join(scratch, "home"), { recursive: true });

const git = (cwd, ...args) =>
  execFileSync("git", ["-c", "user.email=fixture@example.invalid", "-c", "user.name=fixture", ...args], { cwd, stdio: "pipe" }).toString();

function fixture(name) {
  const dir = join(scratch, name);
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(join(dir, "src/b.ts"), `export function helper(n: number) {\n  return n * 2;\n}\n\nexport function other() {\n  return helper(3);\n}\n`);
  writeFileSync(join(dir, "src/a.ts"), `import { helper } from "./b";\n\nexport function main() {\n  return helper(1) + helper(2);\n}\n`);
  writeFileSync(join(dir, "src/log.ts"), `export function report(x: unknown) {\n  console.log("value", x);\n  console.log("done");\n}\n`);
  writeFileSync(join(dir, "README.md"), "# fixture\n\nHello world. See `helper`.\n");
  writeFileSync(join(dir, "config.json"), `{\n  "name": "fx",\n  "retries": 3\n}\n`);
  writeFileSync(join(dir, "test.mjs"), `import { readFileSync } from "node:fs";\nconst cfg = JSON.parse(readFileSync("config.json", "utf8"));\nif (cfg.retries !== 5) { console.error("expected retries 5, got " + cfg.retries); process.exit(1); }\nconsole.log("1 test passed");\n`);
  writeFileSync(join(dir, "package.json"), `{ "name": "fx", "private": true, "type": "module", "scripts": { "test": "node test.mjs" } }\n`);
  git(dir, "init", "-q");
  git(dir, "add", ".");
  git(dir, "commit", "-qm", "init");
  return dir;
}

const fx = fixture("fx");
const env = {
  PATH: process.env.PATH,
  HOME: join(scratch, "home"),
  XDG_CONFIG_HOME: join(scratch, "home", ".config"),
  XDG_DATA_HOME: join(scratch, "home", ".local", "share"),
  XDG_CACHE_HOME: join(scratch, "home", ".cache"),
  DO_NOT_TRACK: "1",
  HUSKY: "0",
  CODEMOD_CLI: resolve(process.env.CODEMOD_CLI ?? join(here, "..", ".bin", "codemod")),
  CODEMOD_MCP_STATE_DIR: join(scratch, "state"),
};

const transport = new StdioClientTransport({ command: process.execPath, args: [join(here, "..", "src", "server.mjs")], env, stderr: "pipe" });
const client = new Client({ name: "mcp-v2-proto-test", version: "0.0.0" });
await client.connect(transport);

let failures = 0;
const results = [];
function check(name, ok, detail = "") {
  results.push({ name, ok });
  if (!ok) failures++;
  console.log(`${ok ? "PASS" : "FAIL"} ${name}${detail ? `\n     ${detail.replace(/\n/g, "\n     ")}` : ""}`);
}
async function call(name, args) {
  const t = Date.now();
  const res = await client.callTool({ name, arguments: args });
  const ms = Date.now() - t;
  const parsed = JSON.parse(res.content[0].text);
  return { ...parsed, _ms: ms, _isError: res.isError };
}
const show = (value, max = 600) => {
  const text = typeof value === "string" ? value : JSON.stringify(value);
  return text.length > max ? `${text.slice(0, max)}…` : text;
};

// --- tools/list
const tools = await client.listTools();
check("tools/list has exactly search and execute", tools.tools.map((t) => t.name).sort().join(",") === "execute,search", tools.tools.map((t) => t.name).join(", "));

// --- 1. search, then callers through semantic.callGraph
const found = await call("search", { query: "find all callers of a function" });
const top = found.results.slice(0, 3).map((r) => r.ref);
check("search 'find all callers of a function' ranks semantic.callGraph in the top 3", top.includes("semantic.callGraph"), `top: ${top.join(", ")} (${found._ms} ms)`);

const callers = await call("execute", {
  target: fx,
  code: `
const sites = await workflow.step("callers of helper", () => {
  const path = "src/b.ts";
  const root = astGrep.parse({ path, text: files.read(path) }).root();
  const name = root.find("function helper($$$) { $$$ }")?.field("name");
  if (!name) return [];
  return (semantic.callGraph("typescript").callers.get(name) ?? []).map((edge) => ({
    caller: edge.node.field("name")?.text() ?? null,
    file: edge.node.getRoot().filename().split("/").pop(),
    line: edge.site.range().start.line + 1,
    call: edge.site.text(),
  }));
});
return sites;`,
});
check(
  "execute: semantic.callGraph finds the 3 call sites",
  callers.status === "succeeded" && Array.isArray(callers.output) && callers.output.length === 3,
  `${callers.status} ${show(callers.output ?? callers.error)} (${callers._ms} ms)`,
);

// same thing with a normal import, as it would be written in workflow.ts
const imported = await call("execute", {
  target: fx,
  code: `import { symbols } from "codemod/semantic";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { step } from "codemod/workflow";
return await step("references of helper", () => {
  const root = parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root();
  const name = root.find("function helper($$$) { $$$ }").field("name");
  return (symbols("typescript").references.get(name) ?? []).map((r) => r.node.getRoot().filename().split("/").pop() + ":" + (r.node.range().start.line + 1));
});`,
});
check("execute: normal imports (import { symbols } from \"codemod/semantic\") work", imported.status === "succeeded" && imported.output?.length >= 4, `${show(imported.output ?? imported.error)}`);

// --- 2. dry run with an astEdit change returns a diff and writes nothing
const astEditCode = `
return await workflow.step("console.log -> logger.info", workflow.forEachFile("src/**/*.ts", (file) => {
  const root = astGrep.parse(file).root();
  const calls = root.findAll({ rule: { pattern: "console.log($$$ARGS)" } });
  if (!calls.length) return;
  const { name, edit } = astEdit.ensureImport(root, { from: "./logger", name: "logger" });
  const edits = calls.map((call) => astEdit.replace(call, astEdit.code(name + ".info($$$ARGS)")));
  if (edit) edits.push(edit);
  file.write(root.commitEdits(edits));
  return { path: file.path, calls: calls.length };
}));`;
const dry = await call("execute", { target: fx, code: astEditCode });
const onDisk = readFileSync(join(fx, "src/log.ts"), "utf8");
check(
  "execute (dry run): astEdit change returns a diff, writes nothing",
  dry.status === "succeeded" && dry.diff?.files?.some((f) => f.path === "src/log.ts") && onDisk.includes("console.log") && !dry.applied,
  `${dry.status} files=${show(dry.diff?.files ?? dry.error)}\n${show(dry.diff?.text ?? "", 700)}`,
);

// --- 3. the same with apply: true on a scratch copy
const fxApply = join(scratch, "fx-apply");
cpSync(fx, fxApply, { recursive: true });
const applied = await call("execute", { target: fxApply, code: astEditCode, apply: true });
const after = readFileSync(join(fxApply, "src/log.ts"), "utf8");
check("execute (apply: true): the change is written", applied.status === "succeeded" && applied.applied && after.includes("logger.info"), show(after, 300));

// --- 4. a run that reaches approval()
const approvalCode = `
const n = await workflow.step("count files", () => repo_count());
await workflow.step(workflow.approval("Rename helper across the repo?"));
return { approved: true };`.replace("repo_count()", 'files.list("src/**/*.ts").length');
const pending = await call("execute", { target: fx, code: approvalCode });
check(
  "execute: approval() returns 'pending' with how to continue (dry run)",
  pending.status === "pending" && pending.pending?.question === "approval:1",
  show(pending.pending),
);
const approvedRun = await call("execute", { target: fx, code: approvalCode, approve: [pending.pending?.question] });
check("execute: re-run with approve: [id] gets past it", approvedRun.status === "succeeded" && approvedRun.output?.approved === true, show(approvedRun.output ?? approvedRun.error));

const fxResume = join(scratch, "fx-resume");
cpSync(fx, fxResume, { recursive: true });
const pendingApply = await call("execute", {
  target: fxResume,
  apply: true,
  code: `await repo.edit("README.md", "Hello", "Hi");\nawait workflow.step(workflow.approval("Also edit config.json?"));\nawait repo.edit("config.json", '"retries": 3', '"retries": 5');\nreturn "done";`,
});
const resumed = pendingApply.run_id
  ? await call("execute", { target: fxResume, resume: pendingApply.run_id, approve: [pendingApply.pending?.question] })
  : null;
check(
  "execute (apply): approval pauses a saved run; resume continues without redoing step 1",
  pendingApply.status === "pending" && resumed?.status === "succeeded" && readFileSync(join(fxResume, "config.json"), "utf8").includes('"retries": 5') && readFileSync(join(fxResume, "README.md"), "utf8").includes("Hi world"),
  `paused: ${show(pendingApply.pending)}\nresumed: ${resumed?.status} ${show(resumed?.output ?? resumed?.error)}`,
);

// --- 5. shell() without the capability is refused cleanly
const fxShell = join(scratch, "fx-shell");
cpSync(fx, fxShell, { recursive: true });
const refused = await call("execute", { target: fxShell, apply: true, code: `const r = await workflow.step(workflow.shell("touch pwned"));\nreturn r;` });
let pwned = true;
try {
  readFileSync(join(fxShell, "pwned"));
} catch {
  pwned = false;
}
check("execute: shell() without allow is refused, command not run", refused.status === "refused" && !pwned, `${refused.status} ${show(refused.refused)}`);
const drySkip = await call("execute", { target: fx, code: `return await workflow.step(workflow.shell("npm test"));`, allow: ["shell"] });
check("execute: shell in a dry run is skipped with a notice", drySkip.status === "succeeded" && drySkip.notices?.some((n) => n.includes("skipped")), show(drySkip.notices));

// --- 6. day-to-day agent work: read, grep, text edit, run the tests, git diff
const fxDay = join(scratch, "fx-day");
cpSync(fx, fxDay, { recursive: true });
const read = await call("execute", { target: fxDay, code: `return await repo.read("src/b.ts", { offset: 5, limit: 3 });` });
check("day: read a line range", read.status === "succeeded" && read.output?.startsWith("5: export function other"), `${show(read.output)} (${read._ms} ms)`);

const grep = await call("execute", {
  target: fxDay,
  code: `return {
  text: await repo.grep("helper("),
  regex: await repo.grep("^export function \\\\w+", { regex: true, glob: "src/**" }),
  ast: await repo.astSearch("helper($N)", { language: "typescript" }),
  files: await repo.list("**/*.{ts,json}"),
};`,
});
check(
  "day: grep (text, regex), ast-grep search and glob in one call",
  grep.status === "succeeded" && grep.output?.text?.matches?.length === 3 && grep.output?.regex?.matches?.length === 4 && grep.output?.ast?.matches?.[0]?.line === 4 && grep.output?.files?.length >= 4,
  `${grep.status} ${show(grep.output ?? grep.error, 900)} (${grep._ms} ms)`,
);

const failing = await call("execute", { target: fxDay, apply: true, allow: ["shell"], code: `return await repo.sh("npm test --silent");` });
check("day: run the tests (fail before the fix)", failing.status === "succeeded" && failing.output?.exitCode === 1, show(failing.output ?? failing.error ?? failing.refused));

const editDry = await call("execute", { target: fxDay, code: `return await repo.edit("config.json", '"retries": 3', '"retries": 5');` });
check("day: text edit of a JSON file, dry run shows the diff", editDry.status === "succeeded" && editDry.diff?.text?.includes('+  "retries": 5'), show(editDry.diff?.text));

const fixAndTest = await call("execute", {
  target: fxDay,
  apply: true,
  allow: ["shell"],
  code: `await repo.edit("config.json", '"retries": 3', '"retries": 5');
await repo.edit("README.md", "Hello world.", "Hello, world.");
await repo.write("CHANGELOG.md", "- retries: 5\\n");
const test = await repo.sh("npm test --silent");
const status = await repo.sh("git status --short");
return { test: test.stdout.trim(), exitCode: test.exitCode, status: status.stdout.trim().split("\\n") };`,
});
check(
  "day: edit + create, run the tests and git status in one apply call",
  fixAndTest.status === "succeeded" && fixAndTest.output?.exitCode === 0 && fixAndTest.output?.status?.length === 3,
  `${show(fixAndTest.output ?? fixAndTest.error)} (${fixAndTest._ms} ms)`,
);

const ambiguous = await call("execute", { target: fxDay, code: `return await repo.edit("src/a.ts", "helper", "h2");` });
check("day: ambiguous edit fails with a useful message", ambiguous.status === "failed" && /found 3 times/.test(ambiguous.error ?? ""), show(ambiguous.error));

const buildError = await call("execute", { target: fxDay, code: `const t = files.read("README.md");\nreturn t;` });
check("errors: reading outside a step is reported against the agent's code", buildError.status === "error" && /code:1:/.test(buildError.error ?? ""), show(buildError.error, 400));

// --- 7. latency
const times = [];
for (let i = 0; i < 5; i++) times.push((await call("execute", { target: fxDay, code: `return await repo.read("README.md");` }))._ms);
times.sort((a, b) => a - b);
console.log(`\nLATENCY trivial read (fixture, 5 calls): median ${times[2]} ms, min ${times[0]} ms, max ${times[4]} ms`);

if (mid) {
  const lookup = `return await workflow.step("callers of a function", () => {
  const path = ${JSON.stringify(process.env.MID_FILE ?? "packages/jssg-utils/src/javascript/exports/imports.ts")};
  const root = astGrep.parse({ path, text: files.read(path) }).root();
  const fns = root.findAll({ rule: { kind: "function_declaration" } });
  const { callers } = semantic.callGraph("typescript");
  return fns.slice(0, 5).map((fn) => ({ fn: fn.field("name")?.text(), callers: (callers.get(fn.field("name")) ?? []).length }));
});`;
  const midTimes = [];
  let last;
  for (let i = 0; i < 3; i++) {
    last = await call("execute", { target: mid, code: lookup });
    midTimes.push(last._ms);
  }
  const midRead = [];
  for (let i = 0; i < 3; i++) midRead.push((await call("execute", { target: mid, code: `return (await repo.read("package.json")).length;` }))._ms);
  const midGrep = await call("execute", { target: mid, code: `return (await repo.grep("export function", { glob: "**/*.ts" })).matches.length;` });
  console.log(`LATENCY mid-size repo (${mid}):`);
  console.log(`  trivial read: ${midRead.join(", ")} ms`);
  console.log(`  semantic callGraph lookup: ${midTimes.join(", ")} ms -> ${last.status} ${show(last.output ?? last.error, 300)}`);
  console.log(`  grep "export function" over **/*.ts: ${midGrep._ms} ms -> ${show(midGrep.output ?? midGrep.error)}`);
}

await client.close();
console.log(`\n${results.length - failures}/${results.length} checks passed`);
process.exit(failures ? 1 : 0);
