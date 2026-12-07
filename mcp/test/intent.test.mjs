import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const mcp = fileURLToPath(new URL("../", import.meta.url));
const cli = resolve(process.env.CODEMOD_CLI ?? join(mcp, ".bin/codemod"));
const scratch = join(mcp, ".scratch");
const write = (root, file, text) => {
  const full = join(root, file);
  mkdirSync(dirname(full), { recursive: true });
  writeFileSync(full, text);
};

async function connect(t, profile) {
  mkdirSync(scratch, { recursive: true });
  const dir = mkdtempSync(join(scratch, "intent-"));
  const client = new Client({ name: "semantic-surface-test", version: "0.0.0" });
  const transport = new StdioClientTransport({
    command: process.execPath,
    args: [join(mcp, "src/server.mjs")],
    env: {
      ...process.env,
      CODEMOD_CLI: cli,
      CODEMOD_MCP_PROFILE: profile,
      CODEMOD_MCP_STATE_DIR: join(dir, "state"),
    },
    stderr: "pipe",
  });
  t.after(async () => {
    await client.close();
    rmSync(dir, { recursive: true, force: true });
  });
  await client.connect(transport);
  const target = join(dir, "target");
  mkdirSync(target);
  const call = async (name, args) => {
    const res = await client.callTool({ name, arguments: { target, ...args } });
    return { text: res.content[0].text, isError: res.isError };
  };
  return { target, client, call };
}

for (const profile of ["primitives", "intent"]) {
  test(`${profile}: tool list, runtime-only execute, discoverable recipes`, async (t) => {
    const { client, target, call } = await connect(t, profile);
    const tools = (await client.listTools()).tools.map(({ name }) => name).sort();
    assert.deepEqual(
      tools,
      profile === "intent"
        ? ["call_path", "calls", "definition", "execute", "references", "search"]
        : ["execute", "search"],
    );
    const { text, isError } = await call("execute", {
      code: `return await step("bindings", () => [typeof repo, typeof __repo_read, typeof __repo_git, typeof globalThis.repo]);`,
      emitWorkflow: true,
    });
    assert.ok(!isError, text);
    assert.deepEqual(JSON.parse(text).output, Array(4).fill("undefined"));
    const removed = await call("execute", {
      code: `return await repo.read("anything.ts");`,
      emitWorkflow: true,
    });
    assert.ok(removed.isError, removed.text);
    assert.doesNotMatch(JSON.parse(removed.text).workflow_ts, /__repo_/);
    write(
      target,
      "src/app.ts",
      'import { load } from "./lib";\nexport function main() {\n  return load();\n}\n',
    );
    write(
      target,
      "src/lib.ts",
      "export function load() {\n  const value = 1;\n  return value;\n}\n",
    );
    for (const name of ["definition", "references", "calls", "call_path", "trace_value"]) {
      const { text } = await call("search", { query: name });
      const search = JSON.parse(text);
      const recipe = search.recipes?.find((r) => r.ref === `recipe:${name}`);
      assert.match(recipe?.code ?? "", /import \{.*\} from "codemod\/semantic";/);
      assert.ok(search.results.every(({ ref }) => !ref.startsWith("repo.")));
      if (profile === "primitives") {
        const { text, isError } = await call("execute", { code: recipe.code });
        assert.ok(!isError, text);
        assert.ok(JSON.parse(text).output.length, text);
      }
    }
  });
}

test("intent: shortest path wins and result rows are capped", async (t) => {
  const { target, call } = await connect(t, "intent");
  write(
    target,
    "path.ts",
    `function leaf() {}
function long() { middle(); }
function middle() { leaf(); }
function start() { long(); leaf(); }
${"leaf();\n".repeat(60)}`,
  );

  const at = "path.ts:1";
  const first = await call("references", { at });
  assert.ok(!first.isError, first.text);
  assert.equal(first.text.split("\n").length, 51);
  assert.match(first.text, /\n\d+ more$/);
  assert.deepEqual(await call("references", { at }), first);
  const path = await call("call_path", { from: "path.ts:4", to: at });
  assert.ok(!path.isError, path.text);
  assert.deepEqual(
    path.text.split("\n").map((row) => row.split(":").slice(0, 2).join(":")),
    ["path.ts:4", "path.ts:1"],
  );

  // A write through execute must invalidate the warm answer before the next call.
  const applied = await call("execute", {
    apply: true,
    code: `return await step("remove direct call", forEachFile("path.ts", (file) => {
      file.write(file.text.replace("long(); leaf();", "long();"));
    }));`,
  });
  assert.ok(!applied.isError, applied.text);
  assert.equal(JSON.parse(applied.text).applied, true);
  const longer = await call("call_path", { from: "path.ts:4", to: at });
  assert.ok(!longer.isError, longer.text);
  assert.deepEqual(
    longer.text.split("\n").map((row) => row.split(":").slice(0, 2).join(":")),
    ["path.ts:4", "path.ts:2", "path.ts:3", "path.ts:1"],
  );
});

const fixtures = [
  {
    label: "TypeScript",
    base: "core.ts",
    barrel: "barrel.ts",
    app: "app.ts",
    decoy: "decoy.ts",
    files: {
      "core.ts": "export function leaf(x: number) {\n  return x + 1;\n}\n",
      "barrel.ts": 'export { leaf as publicLeaf } from "./core";\n',
      "app.ts":
        'import { publicLeaf as run } from "./barrel";\nexport function middle(x: number) {\n  return run(x);\n}\nexport function top() {\n  return middle(10);\n}\n',
      "decoy.ts": "export function leaf() { return 999; }\nleaf();\n",
    },
    head: 1,
    middle: 2,
    top: 5,
    use: 3,
    useColumn: 10,
  },
  {
    label: "Python",
    base: "pkg/core.py",
    barrel: "pkg/__init__.py",
    app: "app.py",
    decoy: "decoy.py",
    files: {
      "pkg/core.py": "def leaf(x: int):\n    return x + 1\n",
      "pkg/__init__.py": "from .core import leaf as public_leaf\n",
      "app.py":
        "from pkg import public_leaf as run\n\ndef middle(x: int):\n    return run(x)\n\ndef top():\n    return middle(10)\n",
      "decoy.py": "def leaf():\n    return 999\nleaf()\n",
    },
    head: 1,
    middle: 3,
    top: 6,
    use: 4,
    useColumn: 12,
  },
];

for (const fixture of fixtures) {
  test(`${fixture.label}: intent lookups follow aliases and re-exports, not same-name decoys`, async (t) => {
    const { target, call } = await connect(t, "intent");
    for (const [file, source] of Object.entries(fixture.files)) write(target, file, source);
    const { base, barrel, app, decoy, head, middle, top, use, useColumn } = fixture;
    const location = `${app}:${use}:${useColumn}`;
    const ask = async (name, args) => {
      const res = await call(name, args);
      assert.ok(!res.isError, res.text);
      return res.text;
    };
    const includes = (result, path, line) =>
      assert.ok(
        result.split("\n").some((row) => row.startsWith(`${path}:${line}:`)),
        result,
      );
    const def = await ask("definition", { at: location });
    includes(def, base, head);
    assert.equal(def, await ask("definition", { at: { file: app, snippet: "run(" } }));
    assert.match(
      await ask("definition", { at: { file: app, snippet: "run(x)" } }),
      /^Ambiguous location/,
    );
    const id = def.match(/\[(node:[\w-]+)\]/)?.[1];
    assert.ok(id, def);
    const refs = await ask("references", { at: id });
    includes(refs, app, use);
    includes(refs, barrel, 1);
    assert.ok(!refs.includes(decoy), refs);
    const fromUse = await ask("references", { at: location });
    includes(fromUse, app, use);
    includes(fromUse, barrel, 1);
    assert.ok(!fromUse.includes(decoy), fromUse);

    const callers = await ask("calls", { at: id, direction: "callers", depth: 2 });
    assert.deepEqual(
      callers.split("\n").map((row) => row.split(":").slice(0, 2).join(":")),
      [`${app}:${middle}`, `${app}:${top}`],
      callers,
    );
    const callees = await ask("calls", { at: `${app}:${top}`, direction: "callees", depth: 2 });
    assert.deepEqual(
      callees.split("\n").map((row) => row.split(":").slice(0, 2).join(":")),
      [`${app}:${middle}`, `${base}:${head}`],
      callees,
    );
    const ordered = await ask("call_path", { from: `${app}:${top}`, to: location });
    assert.deepEqual(
      ordered.split("\n").map((row) => row.split(":").slice(0, 2).join(":")),
      [`${app}:${top}`, `${app}:${middle}`, `${base}:${head}`],
      ordered,
    );
    assert.match(
      await ask("call_path", { from: `${app}:${top}`, to: `${decoy}:1` }),
      /No resolved call path/,
    );

    const candidates = await ask("definition", { at: "leaf" });
    assert.match(candidates, /1\. /);
    assert.match(candidates, /2\. /);
    assert.ok(candidates.includes(`${base}:1:`) && candidates.includes(`${decoy}:1:`), candidates);
  });
}
