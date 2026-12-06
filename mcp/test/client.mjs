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
  // Shaped like codemod-app's trackActivity: destructured, typed, multi-line parameters.
  writeFileSync(join(dir, "src/track.ts"), `export function track(\n  {\n    actor,\n  }: {\n    actor: string;\n  },\n  db: unknown,\n) {\n  return actor;\n}\n\nexport async function typed(n: number): Promise<number> {\n  return n;\n}\n`);
  writeFileSync(join(dir, "logo.png"), Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0xff, 0xfe, 0x00]));
  writeFileSync(join(dir, ".gitignore"), "node_modules\n");
  mkdirSync(join(dir, "node_modules/dep"), { recursive: true });
  writeFileSync(join(dir, "node_modules/dep/index.js"), "export const x = helper(9);\n");
  git(dir, "init", "-q");
  git(dir, "add", ".");
  git(dir, "commit", "-qm", "init");
  return dir;
}

const fx = fixture("fx");

// The instructions' examples run on this: an alias import, a barrel re-export, an unrelated local
// with the same name, a test that expects the options-object signature, and a token that is logged.
function exampleFixture(name) {
  const dir = join(scratch, name);
  mkdirSync(join(dir, "src"), { recursive: true });
  mkdirSync(join(dir, "test"), { recursive: true });
  const w = (p, t) => writeFileSync(join(dir, p), t);
  w("src/api.ts", "export function fetchUser(id: string, withPosts: boolean, retries: number) {\n  return { id, withPosts, retries };\n}\n");
  w("src/index.ts", 'export { fetchUser } from "./api";\n');
  w("src/app.ts", 'import { fetchUser as getUser } from "./index";\nimport { fetchUser } from "./api";\n\nexport function load(id: string) {\n  const a = getUser(id, true, 3);\n  const b = fetchUser("admin", false, 0);\n  return [a, b];\n}\n');
  w("src/other.ts", '// An unrelated local with the same name: not a reference.\nconst fetchUser = (id: string) => id;\nexport const x = fetchUser("local");\n');
  w("src/debug.ts", 'function format(value: string) {\n  return "token=" + value;\n}\n\nexport function debug() {\n  const token = process.env.API_TOKEN ?? "";\n  const line = format(token);\n  console.log(line);\n}\n');
  w("test/api.test.ts", 'import { test } from "node:test";\nimport assert from "node:assert";\nimport { fetchUser } from "../src/api.ts";\ntest("fetchUser", () => {\n  assert.deepStrictEqual(fetchUser({ id: "1", withPosts: true, retries: 2 }), { id: "1", withPosts: true, retries: 2 });\n});\n');
  w("package.json", '{ "name": "fx-ex", "private": true, "type": "module", "scripts": { "test": "node --test test/*.test.ts" } }\n');
  git(dir, "init", "-q");
  git(dir, "add", ".");
  git(dir, "commit", "-qm", "init");
  return dir;
}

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

let maxResponse = 0;
let maxLines = 0;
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
  const text = res.content[0].text;
  const parsed = JSON.parse(text);
  maxResponse = Math.max(maxResponse, text.length);
  maxLines = Math.max(maxLines, text.split("\n").length);
  return { ...parsed, _ms: ms, _isError: res.isError, _chars: text.length, _lines: text.split("\n").length };
}
const show = (value, max = 600) => {
  const text = typeof value === "string" ? value : (JSON.stringify(value) ?? String(value));
  return text.length > max ? `${text.slice(0, max)}…` : text;
};

// --- tools/list
const tools = await client.listTools();
check("tools/list (codefirst) has exactly api_docs and execute", tools.tools.map((t) => t.name).sort().join(",") === "api_docs,execute", tools.tools.map((t) => t.name).join(", "));

// --- 0. the instructions: rule of thumb, a forEachFile search first, the codefirst helpers, recipes
const instructions = client.getInstructions() ?? "";
const words = instructions.split(/\s+/).filter(Boolean).length;
check(
  "instructions: rule of thumb, then a forEachFile search, then helpers and recipes 1/5/8/11/19/22/23; ~2.5-3.5k words",
  /^Codemod:[^\n]*\n\n## When to use it/.test(instructions) && instructions.indexOf("## Search the codebase first: `forEachFile`") < instructions.indexOf("## One-line helpers") &&
    instructions.indexOf("## One-line helpers") < instructions.indexOf("## Recipes") &&
    [1, 5, 8, 11, 19, 22, 23].every((id) => instructions.includes(`### ${id}. `)) && !instructions.includes("### 2. ") &&
    words >= 2200 && words <= 3600 && instructions.includes("tools.codemod.execute(") && instructions.includes("tools.codemod.api_docs("),
  `${instructions.length} chars, ${words} words`,
);
// The first example in the instructions runs as written (on the Python fixture below).
const firstExample = instructions.match(/## Search the codebase first[\s\S]*?```ts\n([\s\S]*?)```/)?.[1] ?? "";

// The semantic examples the earlier instructions carried, kept as tests of the APIs.
const exA = `return await step("references of fetchUser", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  return (symbols("typescript").references.get(name) ?? []).map(({ node }) => ({
    file: node.getRoot().filename().replace(ctx.target + "/", ""),
    line: node.range().start.line + 1,
    kind: node.kind() === "identifier" ? node.parent().kind() : node.kind(),
    text: node.parent().text().slice(0, 80),
  }));
});`;
const exB = `return await step("rename fetchUser -> loadUser", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  const targets = (symbols("typescript").references.get(name) ?? [])
    .map(({ node }) => (node.kind().endsWith("_specifier") ? node.field("name") : node))
    .filter((node) => node.text() === "fetchUser");
  commitChanges([name.replace("loadUser"), ...targets.map((node) => node.replace("loadUser"))]);
  return { renamed: targets.length + 1 };
});`;
const exC = `return await step("fetchUser(id, withPosts, retries) -> fetchUser({ ... })", () => {
  const root = parse({ path: "src/api.ts", text: files.read("src/api.ts") }).root();
  const fn = root.find("function fetchUser($$$) { $$$ }");
  const params = fn.field("parameters").children().filter((p) => p.isNamed());
  const names = params.map((p) => p.field("pattern").text());
  const edits = [fn.field("parameters").replace(\`({ \${names.join(", ")} }: { \${params.map((p) => p.text()).join("; ")} })\`)];
  const skipped = [];
  for (const { node } of symbols("typescript").references.get(fn.field("name")) ?? []) {
    const call = node.parent();
    if (call.kind() !== "call_expression") continue;
    const args = call.field("arguments").children().filter((a) => a.isNamed());
    if (args.length !== names.length) { skipped.push(\`\${call.getRoot().filename()}:\${call.range().start.line + 1}\`); continue; }
    edits.push(call.field("arguments").replace(\`({ \${names.map((n, i) => \`\${n}: \${args[i].text()}\`).join(", ")} })\`));
  }
  commitChanges(edits);
  return { callsMigrated: edits.length - 1, skipped };
});`;
const exD = `
const test = await repo.sh("npm test", { timeout: "5m" });
return { summary, exitCode: test.exitCode, tail: test.stdout.slice(-1500) };`;
const exE = `return await step("does API_TOKEN reach console.log?", async () => {
  const root = parse({ path: "src/debug.ts", text: files.read("src/debug.ts") }).root();
  const source = root.find("process.env.API_TOKEN");
  const sinks = root.findAll("console.log($$$ARGS)").flatMap((call) => call.getMultipleMatches("ARGS"));
  const { uses, calls } = dataflow("typescript");
  const reached = await crawl([uses, calls], source);
  const hit = sinks.find((arg) => reached.has(arg));
  const path = [];
  for (let n = hit; n; n = reached.get(n)?.from) path.unshift(\`\${n.range().start.line + 1}: \${n.text()}\`);
  return { reaches: Boolean(hit), path };
});`;
const exfx = exampleFixture("exfx");

const refsA = await call("execute", { target: exfx, code: exA });
const refRows = Array.isArray(refsA.output) ? refsA.output : [];
check(
  "example (a): references follow the alias and the barrel, and skip the unrelated local",
  refsA.status === "succeeded" && refRows.length === 7 && refRows.some((r) => r.file === "src/index.ts" && r.kind === "export_specifier") &&
    refRows.some((r) => r.file === "src/app.ts" && r.kind === "call_expression" && r.text.startsWith("getUser(")) && !refRows.some((r) => r.file === "src/other.ts"),
  `${refsA.status} ${show(refsA.output ?? refsA.error, 500)}`,
);

const renameDry = await call("execute", { target: exfx, code: exB });
const exfxApply = join(scratch, "exfx-apply");
cpSync(exfx, exfxApply, { recursive: true });
const renameApply = await call("execute", { target: exfxApply, code: exB, apply: true });
const appAfter = readFileSync(join(exfxApply, "src/app.ts"), "utf8");
check(
  "example (b): rename dry run shows 4 files and writes nothing; apply keeps the alias import consistent",
  renameDry.status === "succeeded" && renameDry.diff?.files?.length === 4 && readFileSync(join(exfx, "src/api.ts"), "utf8").includes("fetchUser") &&
    renameApply.status === "succeeded" && appAfter.includes("import { loadUser as getUser } from \"./index\"") && appAfter.includes("getUser(id, true, 3)") &&
    readFileSync(join(exfxApply, "src/index.ts"), "utf8").includes("export { loadUser }") && readFileSync(join(exfxApply, "src/other.ts"), "utf8").includes("const fetchUser"),
  `${renameDry.status}/${renameApply.status} ${show(renameDry.output ?? renameDry.error)} files=${show(renameDry.diff?.files?.map((f) => f.path))}`,
);

const migrate = await call("execute", { target: exfx, code: exC });
check(
  "example (c): migration rewrites the declaration and both calls (one via the alias), reports the skipped one",
  migrate.status === "succeeded" && migrate.output?.callsMigrated === 2 && migrate.output?.skipped?.length === 1 &&
    /getUser\(\{ id: id, withPosts: true, retries: 3 \}\)/.test(migrate.diff?.text ?? "") && /fetchUser\(\{ id, withPosts, retries \}: \{ id: string; withPosts: boolean; retries: number \}\)/.test(migrate.diff?.text ?? ""),
  `${migrate.status} ${show(migrate.output ?? migrate.error)}`,
);

// (d) as the instructions say: (c)'s step kept, (d)'s lines after it
const exD_code = exC.replace(/^return await step\(/, "const summary = await step(") + exD;
const exfxBefore = readFileSync(join(exfx, "src/api.ts"), "utf8");
const boxedEx = await call("execute", { target: exfx, code: exD_code, sandbox: true, allow: ["shell"] });
check(
  "example (d): the migration's tests pass in the sandbox; the target is untouched",
  boxedEx.status === "succeeded" && boxedEx.output?.exitCode === 0 && boxedEx.output?.summary?.callsMigrated === 2 && readFileSync(join(exfx, "src/api.ts"), "utf8") === exfxBefore,
  `${boxedEx.status} exit=${boxedEx.output?.exitCode} ${show(boxedEx.output?.tail ?? boxedEx.error, 300)}`,
);

const reach = await call("execute", { target: exfx, code: exE });
check(
  "example (e): API_TOKEN reaches console.log, with the path",
  reach.status === "succeeded" && reach.output?.reaches === true && reach.output.path[0] === "6: process.env.API_TOKEN" && reach.output.path.at(-1) === "8: line",
  `${reach.status} ${show(reach.output ?? reach.error)}`,
);
const execTool = tools.tools.find((t) => t.name === "execute");
check("execute description starts with when to use it (search the codebase first)", /^Use it to search the codebase/.test(execTool?.description ?? ""), show(execTool?.description, 120));

// --- 1. search, then callers through semantic.callGraph
const found = await call("api_docs", { query: "find all callers of a function" });
const top = found.results.slice(0, 3).map((r) => r.ref);
check("api_docs 'find all callers of a function' ranks semantic.callGraph in the top 3", top.includes("semantic.callGraph"), `top: ${top.join(", ")} (${found._ms} ms)`);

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
  grep.status === "succeeded" && grep.output?.text?.length === 3 && grep.output?.regex?.length === 5 && grep.output?.ast?.matches?.[0]?.line === 4 && grep.output?.files?.length >= 4,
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

// --- 7. fixes from the trackActivity A/B run
// (1) own imports keep the bindings; codemod: and codemod/ imports merge
const mixed = await call("execute", {
  target: fx,
  code: `import { parse } from "codemod/ast-grep";
import { step } from "codemod:workflow";
import { files } from "codemod/files";
const n = await step("count", () => parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root().findAll("helper($A)").length);
const head = await repo.read("src/b.ts", { limit: 1 });
const sites = await step("callers", () => (semantic.callGraph("typescript").callers.get(parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root().find("function helper($$$) { $$$ }").field("name")) ?? []).length);
return { n, head, sites };`,
});
check(
  "fix 1: own imports + bare step + repo.* + namespaces in one call",
  mixed.status === "succeeded" && mixed.output?.n === 1 && mixed.output?.sites === 3 && mixed.output?.head?.startsWith("1: export function helper"),
  `${mixed.status} ${show(mixed.output ?? mixed.error)}`,
);
const bare = await call("execute", { target: fx, code: `import { parse } from "codemod/ast-grep";\nreturn await step("x", () => parse("typescript", "let a = 1").root().kind());` });
check("fix 1: bare step with an unrelated import (the A/B failure)", bare.status === "succeeded" && bare.output === "program", show(bare.output ?? bare.error));

// (2) sandbox: edit, run the tests in a copy, the target stays as it was
const before = readFileSync(join(fx, "config.json"), "utf8");
const boxed = await call("execute", {
  target: fx,
  sandbox: true,
  allow: ["shell"],
  code: `await repo.edit("config.json", '"retries": 3', '"retries": 5');
const test = await repo.sh("npm test --silent");
const status = await repo.git.status();
const env = await repo.sh("printf '%s|%s' \\"$HOME\\" \\"$(command -v node)\\"");
return { exitCode: test.exitCode, stdout: test.stdout.trim(), status: status.output, env: env.stdout };`,
});
check(
  "fix 2: sandbox applies to a copy, runs the tests there, leaves the target untouched",
  boxed.status === "succeeded" && boxed.output?.exitCode === 0 && boxed.diff?.files?.[0]?.path === "config.json" && readFileSync(join(fx, "config.json"), "utf8") === before && /M config\.json/.test(boxed.output?.status ?? "") && boxed.sandbox?.path === null,
  `${boxed.status} ${show(boxed.output ?? boxed.error)} sandbox=${boxed.timing_ms?.sandbox} ms total=${boxed._ms} ms`,
);
check(
  "fix 2: commands get the server's HOME and PATH",
  boxed.output?.env?.split("|")[0] === env.HOME && /node$/.test(boxed.output?.env?.split("|")[1] ?? ""),
  show(boxed.output?.env),
);
const longCmd = await call("execute", {
  target: fx,
  sandbox: true,
  allow: ["shell"],
  code: `const r = await repo.sh("node -e 'for (let i = 0; i < 5000; i++) console.log(\\"line \\" + i)'", { tail: 300 });
let timedOut;
try { await repo.sh("sleep 5", { timeout: "1s" }); } catch (e) { timedOut = String(e).slice(0, 200); }
return { exitCode: r.exitCode, truncated: r.truncated, last: r.stdout.trim().split("\\n").pop(), timedOut };`,
});
check(
  "fix 2: repo.sh keeps the tail of long output, and stops at its timeout",
  longCmd.output?.exitCode === 0 && longCmd.output?.truncated === true && longCmd.output?.last === "line 4999" && /time|out|cancel/i.test(longCmd.output?.timedOut ?? ""),
  `${longCmd.status} ${show(longCmd.output ?? longCmd.error)} (${longCmd._ms} ms)`,
);

// (3) grep: no list of skipped binary files, ignored paths not searched
const quiet = await call("execute", { target: fx, code: `return await repo.grep("helper(");` });
check(
  "fix 3: repo.grep logs nothing about binary files and skips git-ignored node_modules",
  quiet.status === "succeeded" && !quiet.logs && !(quiet.notices ?? []).some((n) => /UTF-8|non-text/.test(n)) && quiet.output?.length === 3,
  `logs=${show(quiet.logs)} notices=${show(quiet.notices)} matches=${quiet.output?.length}`,
);

// (4) patterns: language and complete nodes
const pat = await call("execute", {
  target: fx,
  code: `return {
  defs: await repo.defs("track"),
  noLang: await repo.astSearch("export function track($$$) { $$$ }"),
  js: await repo.astSearch("export function track($$$) { $$$ }", { language: "javascript" }),
  typed: await repo.astSearch("export async function typed($$$): $T { $$$ }"),
  fields: await step("export vs declaration", () => {
    const root = parse({ path: "src/track.ts", text: files.read("src/track.ts") }).root();
    return {
      withExport: root.find("export function track($$$) { $$$ }")?.field("name")?.text() ?? null,
      withoutExport: root.find("function track($$$) { $$$ }")?.field("name")?.text() ?? null,
    };
  }),
};`,
});
check(
  "fix 4: trackActivity-shaped function found by defs and by astSearch; wrong grammar gives a hint",
  pat.status === "succeeded" && pat.output?.defs?.[0]?.line === 1 && pat.output?.noLang?.matches?.length === 1 && pat.output?.js?.matches?.length === 0 && /language/.test(pat.output?.js?.hint ?? "") && pat.output?.typed?.matches?.length === 1 &&
    pat.output?.fields?.withExport === null && pat.output?.fields?.withoutExport === "track",
  `${pat.status} ${show(pat.output ?? pat.error, 900)}`,
);
const patSearch = await call("api_docs", { query: "ast-grep pattern matches nothing" });
check("fix 4: search surfaces the pattern gotchas", patSearch.docs?.some((d) => /gotchas/.test(d.ref)), show(patSearch.docs?.map((d) => d.ref)));

// (5) git without the shell capability
const fxGit = join(scratch, "fx-git");
cpSync(fx, fxGit, { recursive: true });
writeFileSync(join(fxGit, "README.md"), "# fixture\n\nchanged on disk\n");
const gitDry = await call("execute", { target: fxGit, code: `return { status: await repo.git.status(), diff: await repo.git.diff() };` });
const gitApply = await call("execute", {
  target: fxGit,
  apply: true,
  code: `await repo.edit("config.json", '"retries": 3', '"retries": 4');\nreturn { status: await repo.git.status(), stat: await repo.git.diff({ stat: true }) };`,
});
check(
  "fix 5: repo.git.status/diff work without allow: shell (dry run: on-disk state; apply: after the edit)",
  gitDry.status === "succeeded" && /M README\.md/.test(gitDry.output?.status?.output ?? "") && /changed on disk/.test(gitDry.output?.diff?.output ?? "") &&
    gitApply.status === "succeeded" && /M config\.json/.test(gitApply.output?.status?.output ?? "") && /config\.json/.test(gitApply.output?.stat?.output ?? ""),
  `dry: ${show(gitDry.output ?? gitDry.error, 300)}\napply: ${show(gitApply.output ?? gitApply.error ?? gitApply.refused, 300)}`,
);

// (6) one diff per file for apply runs
const fxTwice = join(scratch, "fx-twice");
cpSync(fx, fxTwice, { recursive: true });
const twice = await call("execute", {
  target: fxTwice,
  apply: true,
  code: `await repo.edit("config.json", '"retries": 3', '"retries": 5');\nawait repo.edit("config.json", '"name": "fx"', '"name": "fx2"');\nreturn "ok";`,
});
const headers = (twice.diff?.text ?? "").split("\n").filter((l) => l.startsWith("--- ")).length;
check(
  "fix 6: an apply run that edits a file twice reports one diff for it",
  twice.status === "succeeded" && twice.diff?.files?.length === 1 && headers === 1 && /\+  "name": "fx2"/.test(twice.diff.text) && /\+  "retries": 5/.test(twice.diff.text),
  show(twice.diff),
);

// --- 8. large results: summarized under the budget, full result paged with resultId
const BUDGET = 20_000;
const fxBig = join(scratch, "fx-big");
mkdirSync(join(fxBig, "src"), { recursive: true });
for (let i = 0; i < 150; i++) {
  writeFileSync(join(fxBig, "src", `m${String(i).padStart(3, "0")}.ts`), Array.from({ length: 40 }, (_, j) => `export const v${j} = oldCall(${i}, ${j});`).join("\n") + "\n");
}
git(fxBig, "init", "-q");
git(fxBig, "add", ".");
git(fxBig, "commit", "-qm", "init");
const bigDiff = await call("execute", {
  target: fxBig,
  code: `return await step("migrate", forEachFile("src/**/*.ts", (file) => {
  file.write(file.text.replaceAll("oldCall(", "newCall({ args: [").replaceAll(");", "] });"));
  return file.path;
}));`,
});
const shownDiffs = bigDiff.truncated?.diff?.diffs_shown ?? -1;
check(
  "large diff: summarized under the budget with totals, stat and whole first file diffs",
  bigDiff.status === "succeeded" && bigDiff._chars <= BUDGET && bigDiff.resultId && bigDiff.diff?.totals?.files === 150 && bigDiff.diff.totals.additions === 6000 &&
    shownDiffs > 0 && (bigDiff.diff.text.match(/^--- \[before\]/gm) ?? []).length === shownDiffs && bigDiff.truncated.diff.files_total === 150,
  `${bigDiff._chars} chars, ${bigDiff._lines} lines; totals=${show(bigDiff.diff?.totals)} truncated=${show(bigDiff.truncated?.diff)}`,
);
// the output (150 paths in an outputs array) fits or is cut whole-item; either way valid JSON
const outputs = bigDiff.output?.outputs ?? [];
check("large diff: output kept as whole JSON items", Array.isArray(outputs) && outputs.every((p) => /^src\/m\d{3}\.ts$/.test(p)), `${outputs.length} paths shown`);

let page = await call("execute", { resultId: bigDiff.resultId, part: "diff" });
const pagedFiles = [];
let pages = 0;
while (page && pages < 100) {
  pages++;
  for (const f of page.files ?? []) {
    if (f.diff_from === undefined || f.diff_from === 0) pagedFiles.push({ path: f.path, diff: f.diff });
    else pagedFiles[pagedFiles.length - 1].diff += f.diff;
  }
  page = page.next ? await call("execute", page.next) : null;
}
check(
  "large diff: paging with next returns every file's full diff, each page under the budget",
  pagedFiles.length === 150 && new Set(pagedFiles.map((f) => f.path)).size === 150 && pagedFiles.every((f) => (f.diff.match(/^\+export const/gm) ?? []).length === 40) && maxResponse <= BUDGET,
  `${pages} pages, ${pagedFiles.length} files, largest response so far ${maxResponse} chars / ${maxLines} lines`,
);

const bigOut = await call("execute", {
  target: fx,
  code: `return { summary: { kind: "usages", count: 5000 }, rows: Array.from({ length: 5000 }, (_, i) => ({ file: "src/f" + i + ".ts", line: i % 300, text: "callSite(" + i + ")" })), blob: "y".repeat(40000) };`,
});
check(
  "large output: small fields whole, big ones cut at whole items / chars, cuts listed by path",
  bigOut._chars <= BUDGET && bigOut.output?.summary?.count === 5000 && Array.isArray(bigOut.output?.rows) && bigOut.output.rows.every((r) => typeof r.file === "string" && typeof r.line === "number") &&
    bigOut.truncated?.output?.some((c) => c.path.join(".") === "rows" && c.unit === "items" && c.total === 5000) && bigOut.truncated.output.some((c) => c.path.join(".") === "blob" && c.unit === "chars"),
  `${bigOut._chars} chars; cuts=${show(bigOut.truncated?.output)}`,
);
const rows = [];
let opage = await call("execute", { resultId: bigOut.resultId, part: "output", path: ["rows"] });
let opages = 0;
while (opage && opages < 200) {
  opages++;
  for (const it of opage.items ?? []) rows.push(it.value);
  opage = opage.next ? await call("execute", opage.next) : null;
}
const blob = await call("execute", { resultId: bigOut.resultId, part: "output", path: ["blob"], offset: 39990 });
check(
  "large output: paging a nested array returns all 5000 rows in order; strings page by chars",
  rows.length === 5000 && rows.every((r, i) => r.file === `src/f${i}.ts`) && blob.value === "y".repeat(10) && blob.next === null && maxResponse <= BUDGET,
  `${opages} pages; blob tail ${show(blob.value)}; largest response ${maxResponse} chars / ${maxLines} lines`,
);
const missing = await call("execute", { resultId: "nope1234", part: "diff" });
check("paging an unknown resultId fails cleanly", missing.status === "error" && /no saved result/.test(missing.error), show(missing.error));

// --- 8b. fixes from the CodeScaleBench pilot (forEachFile, nested steps, return shapes, lookups)
function pyFixture(name) {
  const dir = join(scratch, name);
  const w = (p, t) => {
    mkdirSync(dirname(join(dir, p)), { recursive: true });
    writeFileSync(join(dir, p), t);
  };
  w("myapp/__init__.py", "");
  w("myapp/text.py", "def slugify(s):\n    return s.lower().replace(' ', '-')\n");
  w("myapp/views.py", "from .text import slugify as slug\n\n\ndef post_detail(title):\n    return slug(title)\n\n\ndef csrf_view(request):\n    return request.META.get('csrf_token')\n");
  w("myapp/csrf.py", "def get_csrf_token(request):\n    return request.COOKIES.get('csrf_token')\n");
  w("vendor/awesome/__init__.py", "def slugify(x):\n    return x\n");
  w("vendor/awesome/use.py", "from . import slugify\n\nslugify('a')\n");
  git(dir, "init", "-q");
  git(dir, "add", ".");
  git(dir, "commit", "-qm", "init");
  return dir;
}
const pyfx = pyFixture("pyfx");

const bareFef = await call("execute", { target: pyfx, code: `const r = await forEachFile({ include: "**/*.py", containing: "slugify" }, (file) => file.path);\nreturn r.outputs.length;` });
check(
  "fix: forEachFile outside step() runs as a step, with a notice (was: a step description, .outputs undefined)",
  bareFef.status === "succeeded" && bareFef.output === 4 && bareFef.notices?.some((n) => /only runs as a step/.test(n)),
  `${bareFef.status} ${show(bareFef.output ?? bareFef.error)} ${show(bareFef.notices)}`,
);
const noFiles = await call("execute", { target: pyfx, code: `return (await step(forEachFile({ include: "src/**/*.rb" }, (file) => file.path))).outputs;` });
check(
  "fix: forEachFile that matches no files says so",
  noFiles.status === "succeeded" && noFiles.notices?.some((n) => /matched no files/.test(n) && /src\/\*\*\/\*\.rb/.test(n)),
  show(noFiles.notices),
);
const noReturn = await call("execute", {
  target: pyfx,
  code: `const seen = [];\nconst r = await step("collect", forEachFile({ include: "myapp/*.py" }, (file) => { if (file.text.includes("nope-nope")) return 1; }));\nreturn r.outputs;`,
});
check(
  "fix: forEachFile whose callback returns nothing says it visited N files and returned nothing",
  noReturn.status === "succeeded" && noReturn.notices?.some((n) => /'collect' visited 4 file\(s\)/.test(n) && /returned nothing/.test(n)),
  show(noReturn.notices),
);
const nested = await call("execute", { target: pyfx, code: `return await step("find", async () => {\n  const m = await repo.grep("slugify");\n  return m.length;\n});` });
check(
  "fix: repo.* inside step(() => ...) works (callback runs directly), with a one-line notice",
  nested.status === "succeeded" && nested.output === 5 && nested.notices?.some((n) => /steps can't nest/.test(n)),
  `${nested.status} ${show(nested.output ?? nested.error)} ${show(nested.notices)}`,
);
const iter = await call("execute", {
  target: pyfx,
  code: `const m = await repo.grep("slug(ify)?\\\\(", { regex: true });\nconst paths = [];\nfor (const x of m) paths.push(x.path + ":" + x.line);\nreturn { paths, alias: m.matches.length };`,
});
check(
  "fix: repo.grep returns an iterable array (.matches kept as an alias)",
  iter.status === "succeeded" && iter.output?.alias === iter.output?.paths?.length && iter.output.paths.includes("myapp/views.py:5"),
  `${iter.status} ${show(iter.output ?? iter.error)}`,
);
const unawaited = await call("execute", { target: pyfx, code: `const defs = repo.def("slugify");\nreturn defs.map((d) => d.path);` });
check(
  "fix: an un-awaited repo.* call says to await it (was: TypeError: not a function)",
  unawaited.status === "failed" && /returns a Promise: write `await repo\.def/.test(unawaited.error ?? "") && /await/.test(unawaited.fix ?? ""),
  `${show(unawaited.error)} fix=${show(unawaited.fix)}`,
);
const outside = await call("execute", { target: pyfx, code: `const t = files.read("myapp/text.py");\nreturn t.length;` });
check("fix: reading outside a step comes with a one-line fix", outside.status === "error" && /repo\.read/.test(outside.fix ?? ""), show(outside.fix));

// references: import { x as y } is reported at x, with the alias
const aliasRefs = await call("execute", { target: exfx, code: `return await repo.refs("src/api.ts:1:fetchUser");` });
const aliasRow = (aliasRefs.output ?? []).find((r) => r.alias === "getUser");
check(
  "fix: references report `import { fetchUser as getUser }` at `fetchUser` (col 10) with alias getUser, and the call through the alias",
  aliasRefs.status === "succeeded" && aliasRow?.path === "src/app.ts" && aliasRow.line === 1 && aliasRow.col === 10 && aliasRow.kind === "import" &&
    aliasRefs.output.some((r) => r.kind === "call" && r.text.includes("getUser(id") && r.caller === "load") && !aliasRefs.output.some((r) => r.path === "src/other.ts"),
  `${aliasRefs.status} ${show(aliasRefs.output ?? aliasRefs.error, 900)}`,
);

// Python across modules
const pyCallers = await call("execute", {
  target: pyfx,
  code: `const calls = await repo.callers("myapp/text.py:1:slugify");\nreturn { rows: calls.map((c) => c.path + ":" + c.line + " " + c.caller), meta: calls.meta };`,
});
check(
  "python: callers of myapp.text.slugify follow `from .text import slugify as slug`, leave the vendored slugify out",
  pyCallers.status === "succeeded" && pyCallers.output?.rows?.includes("myapp/views.py:5 post_detail") && !pyCallers.output.rows.some((r) => r.startsWith("vendor/")),
  `${pyCallers.status} ${show(pyCallers.output ?? pyCallers.error, 600)}`,
);
const pyDef = await call("execute", { target: pyfx, code: `return { at: await repo.def("myapp/views.py:5:slug"), byName: await repo.def("slugify") };` });
check(
  "python: definition at a use crosses modules (other-file); by name it lists both declarations",
  pyDef.status === "succeeded" && pyDef.output?.at?.[0]?.path === "myapp/text.py" && pyDef.output.at[0].kind === "other-file" &&
    pyDef.output.byName?.length === 2 && pyDef.output.byName.some((d) => d.path === "vendor/awesome/__init__.py"),
  `${pyDef.status} ${show(pyDef.output ?? pyDef.error, 600)}`,
);
const pyOutline = await call("execute", { target: pyfx, code: `return await repo.outline("myapp/views.py");` });
check(
  "python: outline lists the file's functions with lines",
  pyOutline.status === "succeeded" && pyOutline.output?.map((d) => `${d.line}:${d.name}`).join(",") === "4:post_detail,8:csrf_view",
  show(pyOutline.output ?? pyOutline.error),
);
const firstRun = await call("execute", { target: pyfx, code: firstExample });
check(
  "instructions: the first example (a forEachFile text + structural search) runs as written",
  firstRun.status === "succeeded" && firstRun.output?.text?.length === 3 && firstRun.output?.defs?.join(",") === "myapp/csrf.py:1: def get_csrf_token,myapp/views.py:8: def csrf_view",
  `${firstRun.status} ${show(firstRun.output ?? firstRun.error)}`,
);

// api_docs: a code question gets a pointer and a runnable execute snippet, not API docs
const codeQ = await call("api_docs", { query: "where is slugify_title defined" });
const snippetRun = codeQ.codebase?.execute ? await call("execute", { target: pyfx, code: codeQ.codebase.execute.replaceAll("slugify_title", "slugify") }) : null;
check(
  "api_docs: a code question answers with a pointer and a runnable forEachFile snippet (no API results)",
  /not your code/.test(codeQ.codebase?.note ?? "") && codeQ.results?.length === 0 && snippetRun?.status === "succeeded" && snippetRun.output?.length === 5,
  `${show(codeQ.codebase)} -> ${snippetRun?.status} ${show(snippetRun?.output)}`,
);
const recipe = await call("api_docs", { query: "recipe 11" });
check("api_docs: 'recipe 11' returns that cookbook recipe", recipe.recipes?.length === 1 && /req\.query/.test(recipe.recipes[0].text), show(recipe.recipes?.[0]?.title));

// --- 8c. the lookup and bench profiles
async function profileClient(profileName) {
  const t = new StdioClientTransport({
    command: process.execPath,
    args: [join(here, "..", "src", "server.mjs")],
    env: { ...env, CODEMOD_MCP_PROFILE: profileName, CODEMOD_MCP_TARGET: exfx },
    stderr: "pipe",
  });
  const c = new Client({ name: `mcp-v2-proto-test-${profileName}`, version: "0.0.0" });
  await c.connect(t);
  return c;
}
async function callText(c, name, args) {
  const t0 = Date.now();
  const res = await c.callTool({ name, arguments: args });
  return { text: res.content[0].text, isError: Boolean(res.isError), ms: Date.now() - t0 };
}
for (const profileName of ["lookup", "bench"]) {
  const c = await profileClient(profileName);
  const names = (await c.listTools()).tools.map((t) => t.name).sort().join(",");
  check(`${profileName}: tools/list has api_docs, execute and the 5 lookup tools`, names === "api_docs,callers,definition,execute,grep,outline,references", names);
  const ins = c.getInstructions() ?? "";
  check(
    `${profileName}: instructions have the lookup-tools section${profileName === "bench" ? " and the working-on-a-task section" : ""}, not the codefirst helpers`,
    ins.includes("## Lookup tools") && !ins.includes("## One-line helpers") && (profileName === "bench") === ins.includes("## Working on a task"),
    `${ins.length} chars`,
  );
  const refs = await callText(c, "references", { symbol: "fetchUser" });
  check(
    `${profileName}: references prints path:line rows with kinds and the alias, and the execute equivalent (target from CODEMOD_MCP_TARGET)`,
    !refs.isError && /^8 references of "fetchUser" of src\/api\.ts:1, src\/other\.ts:2/.test(refs.text) && refs.text.includes("src/app.ts:1: import { fetchUser as getUser } from \"./index\";  [import, as getUser, of src/api.ts:1]") &&
      refs.text.endsWith('same thing in execute: return await repo.refs("fetchUser")'),
    refs.text,
  );
  const def = await callText(c, "definition", { symbol: "src/app.ts:5" });
  check(`${profileName}: definition at a use follows the barrel to src/api.ts`, !def.isError && /src\/api\.ts:1: export function fetchUser/.test(def.text) && /other-file/.test(def.text), def.text);
  const callers = await callText(c, "callers", { symbol: "src/api.ts:1:fetchUser" });
  check(`${profileName}: callers lists the 3 call sites with their functions`, !callers.isError && /^3 call sites/.test(callers.text) && /\[call, in load/.test(callers.text), callers.text);
  const g1 = await callText(c, "grep", { pattern: "fetchUser", limit: 3 });
  const g2 = await callText(c, "grep", { pattern: "fetchUser", limit: 3, offset: 3 });
  check(
    `${profileName}: grep pages with more: and offset`,
    !g1.isError && /^\d+ matching lines of "fetchUser" \(showing 1-3\)/.test(g1.text) && /more: grep\(\{ pattern: "fetchUser", offset: 3 \}\)/.test(g1.text) && /\(showing 4-6\)/.test(g2.text),
    `${g1.text}\n---\n${g2.text}`,
  );
  const outline = await callText(c, "outline", { file: "src/debug.ts" });
  check(`${profileName}: outline lists declarations with lines`, !outline.isError && /^2 declarations in src\/debug\.ts/.test(outline.text) && outline.text.includes("5: export function debug() {") === false && /\n5: function debug\(\) \{|\n5: export function debug/.test(outline.text) || /\n1: function format/.test(outline.text), outline.text);
  const missing = await callText(c, "outline", { file: "src/nope.ts" });
  check(`${profileName}: a missing file is an error that says so`, missing.isError && /no such file src\/nope\.ts/.test(missing.text), missing.text);
  if (profileName === "bench") {
    const desc = (await c.listTools()).tools.find((t) => t.name === "references")?.description ?? "";
    check("bench: tool descriptions speak to working on a task (before changing a function...)", /Use before changing/.test(desc), desc);
  }
  await c.close();
}

// --- 9. latency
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
  const midGrep = await call("execute", { target: mid, code: `return (await repo.grep("export function", { glob: "**/*.ts" })).length;` });
  console.log(`LATENCY mid-size repo (${mid}):`);
  console.log(`  trivial read: ${midRead.join(", ")} ms`);
  console.log(`  semantic callGraph lookup: ${midTimes.join(", ")} ms -> ${last.status} ${show(last.output ?? last.error, 300)}`);
  console.log(`  grep "export function" over **/*.ts: ${midGrep._ms} ms -> ${show(midGrep.output ?? midGrep.error)}`);
}

await client.close();
console.log(`\n${results.length - failures}/${results.length} checks passed`);
process.exit(failures ? 1 : 0);
