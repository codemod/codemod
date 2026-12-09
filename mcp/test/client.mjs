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
  execFileSync(
    "git",
    ["-c", "user.email=fixture@example.invalid", "-c", "user.name=fixture", ...args],
    { cwd, stdio: "pipe" },
  ).toString();

function fixture(name) {
  const dir = join(scratch, name);
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(
    join(dir, "src/b.ts"),
    `export function helper(n: number) {\n  return n * 2;\n}\n\nexport function other() {\n  return helper(3);\n}\n`,
  );
  writeFileSync(
    join(dir, "src/a.ts"),
    `import { helper } from "./b";\n\nexport function main() {\n  return helper(1) + helper(2);\n}\n`,
  );
  writeFileSync(
    join(dir, "src/log.ts"),
    `export function report(x: unknown) {\n  console.log("value", x);\n  console.log("done");\n}\n`,
  );
  writeFileSync(join(dir, "README.md"), "# fixture\n\nHello world. See `helper`.\n");
  writeFileSync(join(dir, "config.json"), `{\n  "name": "fx",\n  "retries": 3\n}\n`);
  writeFileSync(
    join(dir, "test.mjs"),
    `import { readFileSync } from "node:fs";\nconst cfg = JSON.parse(readFileSync("config.json", "utf8"));\nif (cfg.retries !== 5) { console.error("expected retries 5, got " + cfg.retries); process.exit(1); }\nconsole.log("1 test passed");\n`,
  );
  writeFileSync(
    join(dir, "package.json"),
    `{ "name": "fx", "private": true, "type": "module", "scripts": { "test": "node test.mjs" } }\n`,
  );
  // Shaped like codemod-app's trackActivity: destructured, typed, multi-line parameters.
  writeFileSync(
    join(dir, "src/track.ts"),
    `export function track(\n  {\n    actor,\n  }: {\n    actor: string;\n  },\n  db: unknown,\n) {\n  return actor;\n}\n\nexport async function typed(n: number): Promise<number> {\n  return n;\n}\n`,
  );
  writeFileSync(join(dir, ".gitignore"), "node_modules\n");
  mkdirSync(join(dir, "node_modules/dep"), { recursive: true });
  writeFileSync(join(dir, "node_modules/dep/index.js"), "export const x = helper(9);\n");
  git(dir, "init", "-q");
  git(dir, "add", ".");
  git(dir, "commit", "-qm", "init");
  return dir;
}

const fx = fixture("fx");

// Semantic workflows run on this: an alias import, a barrel re-export, an unrelated local
// with the same name, a test that expects the options-object signature, and a token that is logged.
function exampleFixture(name) {
  const dir = join(scratch, name);
  mkdirSync(join(dir, "src"), { recursive: true });
  mkdirSync(join(dir, "test"), { recursive: true });
  const w = (p, t) => writeFileSync(join(dir, p), t);
  w(
    "src/api.ts",
    "export function fetchUser(id: string, withPosts: boolean, retries: number) {\n  return { id, withPosts, retries };\n}\n",
  );
  w("src/index.ts", 'export { fetchUser } from "./api";\n');
  w(
    "src/app.ts",
    'import { fetchUser as getUser } from "./index";\nimport { fetchUser } from "./api";\n\nexport function load(id: string) {\n  const a = getUser(id, true, 3);\n  const b = fetchUser("admin", false, 0);\n  return [a, b];\n}\n',
  );
  w(
    "src/other.ts",
    '// An unrelated local with the same name: not a reference.\nconst fetchUser = (id: string) => id;\nexport const x = fetchUser("local");\n',
  );
  w(
    "src/debug.ts",
    'function format(value: string) {\n  return "token=" + value;\n}\n\nexport function debug() {\n  const token = process.env.API_TOKEN ?? "";\n  const line = format(token);\n  console.log(line);\n}\n',
  );
  w(
    "test/api.test.ts",
    'import { test } from "node:test";\nimport assert from "node:assert";\nimport { fetchUser } from "../src/api.ts";\ntest("fetchUser", () => {\n  assert.deepStrictEqual(fetchUser({ id: "1", withPosts: true, retries: 2 }), { id: "1", withPosts: true, retries: 2 });\n});\n',
  );
  w(
    "package.json",
    '{ "name": "fx-ex", "private": true, "type": "module", "scripts": { "test": "node --test test/*.test.ts" } }\n',
  );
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

const transport = new StdioClientTransport({
  command: process.execPath,
  args: [join(here, "..", "src", "server.mjs")],
  env,
  stderr: "pipe",
});
const client = new Client({ name: "mcp-v2-proto-test", version: "0.0.0" });
await client.connect(transport);

let maxResponse = 0;
let maxLines = 0;
let failures = 0;
const results = [];
function check(name, ok, detail = "") {
  results.push({ name, ok });
  if (!ok) failures++;
  console.log(
    `${ok ? "PASS" : "FAIL"} ${name}${detail ? `\n     ${detail.replace(/\n/g, "\n     ")}` : ""}`,
  );
}
async function call(name, args) {
  const t = Date.now();
  const res = await client.callTool({ name, arguments: args });
  const ms = Date.now() - t;
  const text = res.content[0].text;
  const parsed = JSON.parse(text);
  maxResponse = Math.max(maxResponse, text.length);
  maxLines = Math.max(maxLines, text.split("\n").length);
  return {
    ...parsed,
    _ms: ms,
    _isError: res.isError,
    _chars: text.length,
    _lines: text.split("\n").length,
  };
}
const show = (value, max = 600) => {
  const text = typeof value === "string" ? value : (JSON.stringify(value) ?? String(value));
  return text.length > max ? `${text.slice(0, max)}…` : text;
};

// --- 0. semantic workflows, independent of how initialization prose is formatted
const exfx = exampleFixture("exfx");

const refs = await call("execute", {
  target: exfx,
  code: `
return await step("references of fetchUser", () => {
  const path = "src/api.ts";
  const root = parse({ path, text: files.read(path) }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  return (symbols("typescript").references.get(name) ?? []).map(({ node }) => ({
    file: node.getRoot().filename().replace(ctx.target + "/", ""),
    kind: node.kind() === "identifier" ? node.parent().kind() : node.kind(),
    text: node.parent().text().slice(0, 80),
  }));
});`,
});
const refRows = Array.isArray(refs.output) ? refs.output : [];
check(
  "semantic references follow the alias and the barrel, and skip the unrelated local",
  refs.status === "succeeded" &&
    refRows.length === 7 &&
    refRows.some((r) => r.file === "src/index.ts" && r.kind === "export_specifier") &&
    refRows.some(
      (r) =>
        r.file === "src/app.ts" && r.kind === "call_expression" && r.text.startsWith("getUser("),
    ) &&
    !refRows.some((r) => r.file === "src/other.ts"),
  `${refs.status} ${show(refs.output ?? refs.error, 500)}`,
);

const renameCode = `
return await step("rename fetchUser -> loadUser", () => {
  const path = "src/api.ts";
  const root = parse({ path, text: files.read(path) }).root();
  const name = root.find("function fetchUser($$$) { $$$ }").field("name");
  const targets = (symbols("typescript").references.get(name) ?? [])
    .map(({ node }) => node.kind().endsWith("_specifier") ? node.field("name") : node)
    .filter((node) => node.text() === "fetchUser"); // leave getUser call sites alone
  commitChanges([name.replace("loadUser"), ...targets.map((node) => node.replace("loadUser"))]);
  return { renamed: targets.length + 1 };
});`;
const renameDry = await call("execute", { target: exfx, code: renameCode });
const exfxApply = join(scratch, "exfx-apply");
cpSync(exfx, exfxApply, { recursive: true });
const renameApply = await call("execute", { target: exfxApply, code: renameCode, apply: true });
const appAfter = readFileSync(join(exfxApply, "src/app.ts"), "utf8");
check(
  "semantic rename: dry run shows 4 files and writes nothing; apply keeps the alias import consistent",
  renameDry.status === "succeeded" &&
    renameDry.diff?.files?.length === 4 &&
    readFileSync(join(exfx, "src/api.ts"), "utf8").includes("fetchUser") &&
    renameApply.status === "succeeded" &&
    appAfter.includes('import { loadUser as getUser } from "./index"') &&
    appAfter.includes("getUser(id, true, 3)") &&
    readFileSync(join(exfxApply, "src/index.ts"), "utf8").includes("export { loadUser }") &&
    readFileSync(join(exfxApply, "src/other.ts"), "utf8").includes("const fetchUser"),
  `${renameDry.status}/${renameApply.status} ${show(renameDry.output ?? renameDry.error)} files=${show(renameDry.diff?.files?.map((f) => f.path))}`,
);

const migrateStep = `await step("fetchUser positional arguments -> options object", () => {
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
    if (args.length !== names.length) {
      skipped.push(\`\${call.getRoot().filename()}:\${call.range().start.line + 1}\`);
      continue;
    }
    edits.push(call.field("arguments").replace(\`({ \${names.map((n, i) => \`\${n}: \${args[i].text()}\`).join(", ")} })\`));
  }
  commitChanges(edits);
  return { callsMigrated: edits.length - 1, skipped };
})`;
const migrate = await call("execute", { target: exfx, code: `return ${migrateStep};` });
check(
  "semantic migration rewrites the declaration and both calls (one via the alias), reports the skipped one",
  migrate.status === "succeeded" &&
    migrate.output?.callsMigrated === 2 &&
    migrate.output?.skipped?.length === 1 &&
    /getUser\(\{ id: id, withPosts: true, retries: 3 \}\)/.test(migrate.diff?.text ?? "") &&
    /fetchUser\(\{ id, withPosts, retries \}: \{ id: string; withPosts: boolean; retries: number \}\)/.test(
      migrate.diff?.text ?? "",
    ),
  `${migrate.status} ${show(migrate.output ?? migrate.error)}`,
);

const exfxBefore = readFileSync(join(exfx, "src/api.ts"), "utf8");
const boxedEx = await call("execute", {
  target: exfx,
  sandbox: true,
  allow: ["shell"],
  code: `const summary = ${migrateStep};
const test = await step("test migrated signature", shell("npm test"), { timeout: "5m" });
return { summary, exitCode: test.exitCode, tail: test.stdout?.slice(-1500) };`,
});
check(
  "semantic migration tests pass in the sandbox; the target is untouched",
  boxedEx.status === "succeeded" &&
    boxedEx.output?.exitCode === 0 &&
    boxedEx.output?.summary?.callsMigrated === 2 &&
    readFileSync(join(exfx, "src/api.ts"), "utf8") === exfxBefore,
  `${boxedEx.status} exit=${boxedEx.output?.exitCode} ${show(boxedEx.output?.tail ?? boxedEx.error, 300)}`,
);

const reach = await call("execute", {
  target: exfx,
  code: `
return await step("does API_TOKEN reach console.log?", async () => {
  const root = parse({ path: "src/debug.ts", text: files.read("src/debug.ts") }).root();
  const source = root.find("process.env.API_TOKEN");
  const sinks = root.findAll("console.log($$$ARGS)").flatMap((call) => call.getMultipleMatches("ARGS"));
  const { uses, calls } = dataflow("typescript");
  const reached = await crawl([uses, calls], source);
  const hit = sinks.find((arg) => reached.has(arg));
  const path = [];
  for (let n = hit; n; n = reached.get(n)?.from) path.unshift(n.range().start.line + 1 + ": " + n.text());
  return { reaches: Boolean(hit), path };
});`,
});
check(
  "semantic dataflow: API_TOKEN reaches console.log, with the path",
  reach.status === "succeeded" &&
    reach.output?.reaches === true &&
    reach.output.path[0] === "6: process.env.API_TOKEN" &&
    reach.output.path.at(-1) === "8: line",
  `${reach.status} ${show(reach.output ?? reach.error)}`,
);

// --- 1. search, then callers through semantic.callGraph
const found = await call("search", { query: "find all callers of a function" });
const top = found.results.slice(0, 3).map((r) => r.ref);
check(
  "search 'find all callers of a function' ranks semantic.callGraph in the top 3",
  top.includes("semantic.callGraph"),
  `top: ${top.join(", ")} (${found._ms} ms)`,
);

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
check(
  'execute: normal imports (import { symbols } from "codemod/semantic") work',
  imported.status === "succeeded" && imported.output?.length >= 4,
  `${show(imported.output ?? imported.error)}`,
);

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
  dry.status === "succeeded" &&
    dry.diff?.files?.some((f) => f.path === "src/log.ts") &&
    onDisk.includes("console.log") &&
    !dry.applied,
  `${dry.status} files=${show(dry.diff?.files ?? dry.error)}\n${show(dry.diff?.text ?? "", 700)}`,
);

// --- 3. the same with apply: true on a scratch copy
const fxApply = join(scratch, "fx-apply");
cpSync(fx, fxApply, { recursive: true });
const applied = await call("execute", { target: fxApply, code: astEditCode, apply: true });
const after = readFileSync(join(fxApply, "src/log.ts"), "utf8");
check(
  "execute (apply: true): the change is written",
  applied.status === "succeeded" && applied.applied && after.includes("logger.info"),
  show(after, 300),
);

// --- 4. a run that reaches approval()
const approvalCode = `
const count = await workflow.step("count files", () => files.list("src/**/*.ts").length);
await workflow.step(workflow.approval("Rename helper across the repo?"));
return { approved: true, count };`;
const pending = await call("execute", { target: fx, code: approvalCode });
check(
  "execute: approval() returns 'pending' with how to continue (dry run)",
  pending.status === "pending" && pending.pending?.question === "approval:1",
  show(pending.pending),
);
const approvedRun = await call("execute", {
  target: fx,
  code: approvalCode,
  approve: [pending.pending?.question],
});
check(
  "execute: re-run with approve: [id] gets past it",
  approvedRun.status === "succeeded" &&
    approvedRun.output?.approved === true &&
    approvedRun.output?.count === 4,
  show(approvedRun.output ?? approvedRun.error),
);

const retriesEdit = `await step("increase retries", forEachFile("config.json", (file) => {
  file.write(file.text.replace('"retries": 3', '"retries": 5'));
}));`;

const fxResume = join(scratch, "fx-resume");
cpSync(fx, fxResume, { recursive: true });
const resumeReadme = join(fxResume, "README.md");
const beforeResume = readFileSync(resumeReadme, "utf8");
const pendingApply = await call("execute", {
  target: fxResume,
  apply: true,
  code: `await step("prefix the README", forEachFile("README.md", (file) => {
  file.write("Resumed fixture\\n" + file.text, { check: false });
}));
await step(approval("Also edit config.json?"));
${retriesEdit}
return "done";`,
});
const pausedReadme = readFileSync(resumeReadme, "utf8");
const pausedConfig = readFileSync(join(fxResume, "config.json"), "utf8");
const resumed = pendingApply.run_id
  ? await call("execute", {
      target: fxResume,
      resume: pendingApply.run_id,
      approve: [pendingApply.pending?.question],
    })
  : null;
check(
  "execute (apply): approval pauses a saved run; resume continues without redoing step 1",
  pendingApply.status === "pending" &&
    pausedConfig.includes('"retries": 3') &&
    pausedReadme === "Resumed fixture\n" + beforeResume &&
    resumed?.status === "succeeded" &&
    readFileSync(join(fxResume, "config.json"), "utf8").includes('"retries": 5') &&
    readFileSync(resumeReadme, "utf8") === pausedReadme,
  `paused: ${show(pendingApply.pending)}\nresumed: ${resumed?.status} ${show(resumed?.output ?? resumed?.error)}`,
);

// --- 5. shell() without the capability is refused cleanly
const fxShell = join(scratch, "fx-shell");
cpSync(fx, fxShell, { recursive: true });
const refused = await call("execute", {
  target: fxShell,
  apply: true,
  code: `const r = await workflow.step(workflow.shell("touch pwned"));\nreturn r;`,
});
let pwned = true;
try {
  readFileSync(join(fxShell, "pwned"));
} catch {
  pwned = false;
}
check(
  "execute: shell() without allow is refused, command not run",
  refused.status === "refused" && !pwned,
  `${refused.status} ${show(refused.refused)}`,
);
const drySkip = await call("execute", {
  target: fx,
  code: `return await workflow.step(workflow.shell("npm test"));`,
  allow: ["shell"],
});
check(
  "execute: shell in a dry run is skipped with a notice",
  drySkip.status === "succeeded" && drySkip.notices?.some((n) => n.includes("skipped")),
  show(drySkip.notices),
);

// --- 6. day-to-day workflows: read, match, edit, create, run tests and inspect git status
const fxDay = join(scratch, "fx-day");
cpSync(fx, fxDay, { recursive: true });
const read = await call("execute", {
  target: fxDay,
  code: `return await step("read source lines", () => files.read("src/b.ts").split("\\n").slice(4, 7));`,
});
check(
  "day: read a line range",
  read.status === "succeeded" &&
    read.output?.length === 3 &&
    read.output[0] === "export function other() {",
  `${show(read.output ?? read.error)} (${read._ms} ms)`,
);

const matches = await call("execute", {
  target: fxDay,
  code: `return await step("match text and call sites", () => {
  const paths = files.list("src/**/*.ts");
  const sources = paths.map((path) => ({ path, text: files.read(path) }));
  return {
    paths,
    text: sources.flatMap(({ text }) => text.split("\\n").filter((line) => line.includes("helper("))).length,
    regex: sources.flatMap(({ text }) => text.match(/^export function \\w+/gm) ?? []).length,
    calls: sources.flatMap((source) => parse(source).root().findAll("helper($N)").map((node) => node.text())).sort(),
  };
});`,
});
check(
  "day: glob, match text, and find call expressions in one step",
  matches.status === "succeeded" &&
    matches.output?.text === 3 &&
    matches.output?.regex === 5 &&
    matches.output?.paths?.length === 4 &&
    matches.output?.calls?.join(",") === "helper(1),helper(2),helper(3)",
  `${matches.status} ${show(matches.output ?? matches.error, 900)} (${matches._ms} ms)`,
);

const failing = await call("execute", {
  target: fxDay,
  apply: true,
  allow: ["shell"],
  code: `return await step("run tests", shell("npm test --silent", { allowFailure: true }));`,
});
check(
  "day: run the tests (fail before the fix)",
  failing.status === "succeeded" && failing.output?.exitCode === 1,
  show(failing.output ?? failing.error ?? failing.refused),
);

const editDry = await call("execute", { target: fxDay, code: retriesEdit });
check(
  "day: text edit of a JSON file, dry run shows the diff",
  editDry.status === "succeeded" && editDry.diff?.text?.includes('+  "retries": 5'),
  show(editDry.diff?.text),
);

const fixAndTest = await call("execute", {
  target: fxDay,
  apply: true,
  allow: ["shell"],
  code: `${retriesEdit}
await step("update README", forEachFile("README.md", (file) => {
  file.write(file.text.replace("Hello world.", "Hello, world."), { check: false });
}));
await step("add changelog", () => {
  commitChanges([files.createFile("CHANGELOG.md", "- retries: 5\\n")]);
});
const test = await step("run tests", shell("npm test --silent"));
const status = await step("git status", shell("git status --short"));
return { test: test.stdout?.trim(), exitCode: test.exitCode, status: status.stdout?.trimEnd().split("\\n") };`,
});
check(
  "day: edit + create, run the tests and git status in one apply call",
  fixAndTest.status === "succeeded" &&
    fixAndTest.output?.exitCode === 0 &&
    fixAndTest.output?.test === "1 test passed" &&
    fixAndTest.output?.status?.join(",") === " M README.md, M config.json,?? CHANGELOG.md",
  `${show(fixAndTest.output ?? fixAndTest.error)} (${fixAndTest._ms} ms)`,
);

const buildError = await call("execute", {
  target: fxDay,
  code: `const t = files.read("README.md");\nreturn t;`,
});
check(
  "errors: reading outside a step is reported against the agent's code",
  buildError.status === "error" && /code:1:/.test(buildError.error ?? ""),
  show(buildError.error, 400),
);

// --- 7. regression checks
// Own imports keep the bindings; codemod: and codemod/ imports merge.
const mixed = await call("execute", {
  target: fx,
  code: `import { parse } from "codemod/ast-grep";
import { step } from "codemod:workflow";
import { files } from "codemod/files";
const n = await step("count", () => parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root().findAll("helper($A)").length);
const head = await step("first source line", () => files.read("src/b.ts").split("\\n")[0]);
const sites = await step("callers", () => (semantic.callGraph("typescript").callers.get(parse({ path: "src/b.ts", text: files.read("src/b.ts") }).root().find("function helper($$$) { $$$ }").field("name")) ?? []).length);
return { n, head, sites };`,
});
check(
  "execute: own imports + bare step + namespaces in one call",
  mixed.status === "succeeded" &&
    mixed.output?.n === 1 &&
    mixed.output?.sites === 3 &&
    mixed.output?.head === "export function helper(n: number) {",
  `${mixed.status} ${show(mixed.output ?? mixed.error)}`,
);
const bare = await call("execute", {
  target: fx,
  code: `import { parse } from "codemod/ast-grep";\nreturn await step("x", () => parse("typescript", "let a = 1").root().kind());`,
});
check(
  "execute: bare step with an unrelated import",
  bare.status === "succeeded" && bare.output === "program",
  show(bare.output ?? bare.error),
);

// Sandbox: edit, run the tests in a copy, the target stays as it was.
const before = readFileSync(join(fx, "config.json"), "utf8");
const boxed = await call("execute", {
  target: fx,
  sandbox: true,
  allow: ["shell"],
  code: `${retriesEdit}
const test = await step("run tests in the copy", shell("npm test --silent"));
const status = await step("git status in the copy", shell("git status --short"));
const shellEnv = await step("inspect shell environment", shell("printf '%s|%s' \\"$HOME\\" \\"$(command -v node)\\""));
return { exitCode: test.exitCode, status: status.stdout, env: shellEnv.stdout };`,
});
check(
  "sandbox applies to a copy, runs the tests there, leaves the target untouched",
  boxed.status === "succeeded" &&
    boxed.output?.exitCode === 0 &&
    boxed.diff?.files?.[0]?.path === "config.json" &&
    readFileSync(join(fx, "config.json"), "utf8") === before &&
    /M config\.json/.test(boxed.output?.status ?? "") &&
    boxed.sandbox?.path === null,
  `${boxed.status} ${show(boxed.output ?? boxed.error)} sandbox=${boxed.timing_ms?.sandbox} ms total=${boxed._ms} ms`,
);
check(
  "sandbox commands get the server's HOME and PATH",
  boxed.output?.env?.split("|")[0] === env.HOME &&
    boxed.output?.env?.split("|")[1]?.endsWith("/node"),
  show(boxed.output?.env),
);

// Patterns: language and complete nodes.
const pat = await call("execute", {
  target: fx,
  code: `return await step("export vs declaration", () => {
  const path = "src/track.ts";
  const root = parse({ path, text: files.read(path) }).root();
  const exported = root.find("export function track($$$) { $$$ }");
  const declaration = root.find("function track($$$) { $$$ }");
  const typed = root.find("async function typed($$$): $T { $$$ }");
  return {
    exportedKind: exported?.kind() ?? null,
    exportedName: exported?.field("name")?.text() ?? null,
    declarationName: declaration?.field("name")?.text() ?? null,
    returnType: typed?.getMatch("T")?.text() ?? null,
  };
});`,
});
check(
  "AST patterns find typed declarations; the enclosing export has no name field",
  pat.status === "succeeded" &&
    pat.output?.exportedKind === "export_statement" &&
    pat.output?.exportedName === null &&
    pat.output?.declarationName === "track" &&
    pat.output?.returnType === "Promise<number>",
  `${pat.status} ${show(pat.output ?? pat.error, 900)}`,
);
const patSearch = await call("search", { query: "ast-grep pattern matches nothing" });
check(
  "search surfaces the pattern gotchas",
  patSearch.docs?.some((d) => /gotchas/.test(d.ref)),
  show(patSearch.docs?.map((d) => d.ref)),
);

// One diff per file for apply runs.
const fxTwice = join(scratch, "fx-twice");
cpSync(fx, fxTwice, { recursive: true });
const twice = await call("execute", {
  target: fxTwice,
  apply: true,
  code: `${retriesEdit}
await step("change the name", forEachFile("config.json", (file) => {
  file.write(file.text.replace('"name": "fx"', '"name": "fx2"'));
}));
return "ok";`,
});
const headers = (twice.diff?.text ?? "").split("\n").filter((l) => l.startsWith("--- ")).length;
check(
  "an apply run that edits a file twice reports one diff for it",
  twice.status === "succeeded" &&
    twice.diff?.files?.length === 1 &&
    headers === 1 &&
    /\+  "name": "fx2"/.test(twice.diff.text) &&
    /\+  "retries": 5/.test(twice.diff.text),
  show(twice.diff),
);

// --- 8. large results: summarized under the budget, full result paged with resultId
const BUDGET = 20_000;
const fxBig = join(scratch, "fx-big");
mkdirSync(join(fxBig, "src"), { recursive: true });
for (let i = 0; i < 150; i++) {
  writeFileSync(
    join(fxBig, "src", `m${String(i).padStart(3, "0")}.ts`),
    Array.from({ length: 40 }, (_, j) => `export const v${j} = oldCall(${i}, ${j});`).join("\n") +
      "\n",
  );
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
  bigDiff.status === "succeeded" &&
    bigDiff._chars <= BUDGET &&
    bigDiff.resultId &&
    bigDiff.diff?.totals?.files === 150 &&
    bigDiff.diff.totals.additions === 6000 &&
    shownDiffs > 0 &&
    (bigDiff.diff.text.match(/^--- \[before\]/gm) ?? []).length === shownDiffs &&
    bigDiff.truncated.diff.files_total === 150,
  `${bigDiff._chars} chars, ${bigDiff._lines} lines; totals=${show(bigDiff.diff?.totals)} truncated=${show(bigDiff.truncated?.diff)}`,
);
// the output (150 paths in an outputs array) fits or is cut whole-item; either way valid JSON
const outputs = bigDiff.output?.outputs ?? [];
check(
  "large diff: output kept as whole JSON items",
  Array.isArray(outputs) && outputs.every((p) => /^src\/m\d{3}\.ts$/.test(p)),
  `${outputs.length} paths shown`,
);

let page = await call("execute", { resultId: bigDiff.resultId, part: "diff" });
const pagedFiles = [];
let pages = 0;
while (page && pages < 100) {
  pages++;
  for (const f of page.files ?? []) {
    if (f.diff_from === undefined || f.diff_from === 0)
      pagedFiles.push({ path: f.path, diff: f.diff });
    else pagedFiles[pagedFiles.length - 1].diff += f.diff;
  }
  page = page.next ? await call("execute", page.next) : null;
}
check(
  "large diff: paging with next returns every file's full diff, each page under the budget",
  pagedFiles.length === 150 &&
    new Set(pagedFiles.map((f) => f.path)).size === 150 &&
    pagedFiles.every((f) => (f.diff.match(/^\+export const/gm) ?? []).length === 40) &&
    maxResponse <= BUDGET,
  `${pages} pages, ${pagedFiles.length} files, largest response so far ${maxResponse} chars / ${maxLines} lines`,
);

const bigOut = await call("execute", {
  target: fx,
  code: `return { summary: { kind: "usages", count: 5000 }, rows: Array.from({ length: 5000 }, (_, i) => ({ file: "src/f" + i + ".ts", line: i % 300, text: "callSite(" + i + ")" })), blob: "y".repeat(40000) };`,
});
check(
  "large output: small fields whole, big ones cut at whole items / chars, cuts listed by path",
  bigOut._chars <= BUDGET &&
    bigOut.output?.summary?.count === 5000 &&
    Array.isArray(bigOut.output?.rows) &&
    bigOut.output.rows.every((r) => typeof r.file === "string" && typeof r.line === "number") &&
    bigOut.truncated?.output?.some(
      (c) => c.path.join(".") === "rows" && c.unit === "items" && c.total === 5000,
    ) &&
    bigOut.truncated.output.some((c) => c.path.join(".") === "blob" && c.unit === "chars"),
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
const blob = await call("execute", {
  resultId: bigOut.resultId,
  part: "output",
  path: ["blob"],
  offset: 39990,
});
check(
  "large output: paging a nested array returns all 5000 rows in order; strings page by chars",
  rows.length === 5000 &&
    rows.every((r, i) => r.file === `src/f${i}.ts`) &&
    blob.value === "y".repeat(10) &&
    blob.next === null &&
    maxResponse <= BUDGET,
  `${opages} pages; blob tail ${show(blob.value)}; largest response ${maxResponse} chars / ${maxLines} lines`,
);
const missing = await call("execute", { resultId: "nope1234", part: "diff" });
check(
  "paging an unknown resultId fails cleanly",
  missing.status === "error" && /no saved result/.test(missing.error),
  show(missing.error),
);

// --- 9. latency
const times = [];
for (let i = 0; i < 5; i++)
  times.push(
    (
      await call("execute", {
        target: fxDay,
        code: `return await step("read README", () => files.read("README.md"));`,
      })
    )._ms,
  );
times.sort((a, b) => a - b);
console.log(
  `\nLATENCY trivial read (fixture, 5 calls): median ${times[2]} ms, min ${times[0]} ms, max ${times[4]} ms`,
);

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
  for (let i = 0; i < 3; i++)
    midRead.push(
      (
        await call("execute", {
          target: mid,
          code: `return await step("read package.json", () => files.read("package.json").length);`,
        })
      )._ms,
    );
  const midMatch = await call("execute", {
    target: mid,
    code: `const result = await step("find files containing exported functions", forEachFile(
  { include: "**/*.ts", containing: "export function" },
  (file) => file.text.split("\\n").filter((line) => line.includes("export function")).length,
));
return result.outputs.reduce((total, count) => total + count, 0);`,
  });
  console.log(`LATENCY mid-size repo (${mid}):`);
  console.log(`  trivial read: ${midRead.join(", ")} ms`);
  console.log(
    `  semantic callGraph lookup: ${midTimes.join(", ")} ms -> ${last.status} ${show(last.output ?? last.error, 300)}`,
  );
  console.log(
    `  match "export function" over **/*.ts: ${midMatch._ms} ms -> ${show(midMatch.output ?? midMatch.error)}`,
  );
}

await client.close();
console.log(`\n${results.length - failures}/${results.length} checks passed`);
process.exit(failures ? 1 : 0);
