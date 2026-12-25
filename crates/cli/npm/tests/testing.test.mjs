import { test } from "node:test";
import assert from "node:assert/strict";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { addonPath } from "../runtime/addon.mjs";
import { assertTree, fixtures, runCallback, runWorkflow as run } from "../testing/index.mjs";

const require = createRequire(import.meta.url);
const binary = process.env.CODEMOD_BINARY ?? require("../codemod.js").findBinaryPath().binaryPath;
let addonFound = true;
try {
  addonPath();
} catch {
  addonFound = false;
}
// Running workflows needs a built CLI (`cargo build -p codemod`) for the
// QuickJS host, and the addon (`cargo build -p codemod-node`) for Node's.
const HOSTS = {
  node: { skip: addonFound ? false : "no codemod addon; run cargo build -p codemod-node" },
  quickjs: { skip: binary ? false : "no codemod binary; run cargo build -p codemod" },
};

const PACKAGE = fileURLToPath(new URL("..", import.meta.url));

/**
 * A directory with these files. One holding a workflow also gets this
 * package installed as `codemod`, as a codemod package's own install would.
 */
function scratch(files) {
  const dir = mkdtempSync(join(tmpdir(), "codemod-testing-"));
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), text);
  }
  if (Object.keys(files).some((path) => path.endsWith("workflow.ts"))) {
    mkdirSync(join(dir, "node_modules"), { recursive: true });
    symlinkSync(PACKAGE, join(dir, "node_modules", "codemod"), "dir");
  }
  return dir;
}

const WORKFLOW = `
import { step, forEachFile } from "codemod/workflow";
export default async function main({ params }: { params: { to?: string } }) {
  const found = await step("Find", forEachFile("**/*.ts", (file) => ({ path: file.path })));
  console.log("found", found.outputs.length);
  await step("Rewrite", forEachFile("**/*.ts", (file) => {
    file.write(file.text.replace("old", params.to ?? "new"));
  }));
  await step("Rename", forEachFile("**/*.ts", (file) => file.rename(file.path.replace(/\\.ts$/, ".mts"))));
  return { found: found.outputs.map((o: { path: string }) => o.path) };
}
`;

/**
 * An edit, then astGrep rules whose reducer creates a file and throws
 * (caught), then what the files read: the edit, and nothing of the rules'
 * step, its fixes or the file its reducer made.
 */
const FAILING_AST_GREP_REDUCER = `
import { step, forEachFile } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
import { files } from "codemod/files";
export default async function main() {
  await step("Edit", forEachFile("b.js", (file) => file.write(file.text.replace("old", "fresh"))));
  let error = "";
  try {
    await step("Rules", forEachFile(
      "**/*.js",
      astGrep({ id: "no-var", language: "javascript", rule: { pattern: "var $A = $B" }, fix: "let $A = $B;" }),
      (count: number, file, path) => {
        if (path === "a.js") files.create("made.txt", "made\\n");
        if (path === "b.js") throw new Error("no thanks");
        return count + file.rules["no-var"].fixed;
      },
      0,
    ));
  } catch (cause) {
    error = (cause as Error).message;
  }
  const after = await step("After", forEachFile("**/*.js", (file) => file.text));
  return { error, after: after.outputs };
}
`;

function workflow() {
  return join(scratch({ "workflow.ts": WORKFLOW }), "workflow.ts");
}

// ------------------------------------------------------------ fixtures ---

test("fixtures finds both layouts, nested groups and params", () => {
  const dir = scratch({
    "dirs/input/a.ts": "a",
    "dirs/expected/a.ts": "a",
    "dirs/params.json": '{ "to": "x" }',
    "file/input.tsx": "a",
    "file/expected.tsx": "a",
    "group/inner/input.ts": "a",
    "dirs/input/nested/input.ts": "not a fixture",
  });

  const found = fixtures(dir);

  assert.deepEqual(
    found.map((f) => f.name),
    ["dirs", "file", "group/inner"],
  );
  assert.deepEqual(found[0].params, { to: "x" });
  assert.equal(found[1].input, join(dir, "file", "input.tsx"));
  assert.equal(found[1].expected, join(dir, "file", "expected.tsx"));
});

test("the fixtures directory can be a fixture itself", () => {
  const dir = scratch({
    "tests/input/a.ts": "a",
    "tests/expected/a.ts": "a",
    "tests/other/input.ts": "a",
  });

  assert.deepEqual(
    fixtures(join(dir, "tests")).map((f) => f.name),
    ["tests", "other"],
  );
});

test("input and expected files directly in the fixtures directory are one fixture", () => {
  const dir = scratch({
    "fixtures/input.tsx": "a",
    "fixtures/expected.tsx": "b",
  });

  const found = fixtures(join(dir, "fixtures"));

  assert.deepEqual(
    found.map((f) => [f.name, f.input, f.expected]),
    [["fixtures", join(dir, "fixtures", "input.tsx"), join(dir, "fixtures", "expected.tsx")]],
  );
});

test("a fixtures directory with no fixtures is an error, not an empty suite", () => {
  const dir = scratch({ "fixtures/README.md": "cases go here", "fixtures/empty/.keep": "" });

  assert.throws(() => fixtures(join(dir, "fixtures")), /no fixtures in .*fixtures/);
});

// ---------------------------------------------------------- assertTree ---

test("assertTree passes on equal trees and ignores line endings", () => {
  assertTree({ "a.ts": "x\r\ny\n" }, { "a.ts": "x\ny\n" });
});

test("assertTree reports one changed file with its own text as actual and expected", () => {
  const error = assert.throws(
    () => assertTree({ "a.ts": "one\ntwo\n" }, { "a.ts": "one\nthree\n" }),
    (error) => {
      assert.equal(error.name, "AssertionError");
      assert.equal(error.actual, "one\ntwo\n");
      assert.equal(error.expected, "one\nthree\n");
      assert.match(error.message, /a\.ts differs/);
      assert.match(error.message, /-three\n\+two/);
      return true;
    },
  );
  void error;
});

test("assertTree reports missing and unexpected files", () => {
  assert.throws(
    () => assertTree({ "b.ts": "b" }, { "a.ts": "a" }),
    (error) => {
      assert.match(error.message, /2 files differ/);
      assert.match(error.message, /missing a\.ts/);
      assert.match(error.message, /unexpected b\.ts/);
      return true;
    },
  );
});

test("assertTree can ignore trailing whitespace", () => {
  assertTree({ "a.ts": "x  \n\n" }, { "a.ts": "x" }, { ignoreWhitespace: true });
});

test("CODEMOD_UPDATE_FIXTURES rewrites the expected directory and file", () => {
  const dir = scratch({ "expected/old.ts": "old", "expected.ts": "old" });
  process.env.CODEMOD_UPDATE_FIXTURES = "1";
  try {
    assertTree({ "new.ts": "new\n" }, join(dir, "expected"));
    assertTree({ "input.ts": "one\n" }, join(dir, "expected.ts"));
  } finally {
    delete process.env.CODEMOD_UPDATE_FIXTURES;
  }
  assertTree(join(dir, "expected"), { "new.ts": "new\n" });
  assert.equal(readFileSync(join(dir, "expected.ts"), "utf8"), "one\n");
});

// --------------------------------------------------------- runWorkflow ---

test(
  "node: a workflow module imported without the host cannot give shard a function",
  HOSTS.node,
  async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, shard } from "codemod/workflow";
export default async function main() {
  await step(shard({ method: { function: ({ files }) => [] }, files: "**/*.ts" }));
}
`,
      }),
      "workflow.ts",
    );
    // Imported by the test itself, so the host's load hook does not see it.
    const module = await import(pathToFileURL(path).href);
    const result = await run(module, { path, target: { "a.ts": "a\n" }, host: "node" });
    assert.equal(result.status, "failed");
    assert.match(result.error, /shard's method.function was not extracted by the build/);
  },
);

const FAILING_CHECK = `
import { fail, step } from "codemod/workflow";
export default async function main() {
  const found = await step("Find", () => ["a.ts"]);
  const report = { checks: [{ id: "no-var", status: "fail", files: found }] };
  if (found.length) fail("1 check failed", { output: report, exitCode: 3 });
  return report;
}
`;

for (const host of ["node", "quickjs"]) {
  test(`${host}: fail() ends the run failed and keeps its output`, HOSTS[host], async () => {
    const path = join(scratch({ "workflow.ts": FAILING_CHECK }), "workflow.ts");
    const result = await run(path, { target: { "a.ts": "var a;\n" }, host });
    assert.equal(result.status, "failed");
    assert.equal(result.ok, false);
    assert.equal(result.error, "1 check failed");
    assert.equal(result.exitCode, 3);
    assert.deepEqual(result.output, {
      checks: [{ id: "no-var", status: "fail", files: ["a.ts"] }],
    });
  });
}

/**
 * A System One API on localhost: yes/no questions get 0.9, choices their
 * first option. Keeps each request's authorization and body.
 */
async function fakeSystemOne() {
  const { createServer } = await import("node:http");
  const requests = [];
  const server = createServer((request, response) => {
    let text = "";
    request.on("data", (chunk) => (text += chunk));
    request.on("end", () => {
      const body = JSON.parse(text);
      requests.push({ path: request.url, auth: request.headers.authorization, body });
      const answers = Object.fromEntries(
        Object.entries(body.questions).map(([id, question]) => {
          if (question.type === "noul") return [id, { type: "noul", noul: 0.9 }];
          const [first, ...rest] = Object.keys(question.criteria);
          const probabilities = {
            [first]: 0.8,
            ...Object.fromEntries(rest.map((o) => [o, 0.2 / rest.length])),
          };
          return [id, { type: "choice", choice: first, confidence: 0.7, probabilities }];
        }),
      );
      response.setHeader("content-type", "application/json");
      response.end(
        JSON.stringify({
          model: "jev-test",
          answers,
          usage: { input_tokens: 50, output_tokens: 3 },
        }),
      );
    });
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return {
    url: `http://127.0.0.1:${server.address().port}`,
    requests,
    close: () => new Promise((done) => server.close(done)),
  };
}

const ASSESS_WORKFLOW = `
import { step, forEachFile } from "codemod/workflow";
import { ask, yesNo, choice } from "codemod/ai";
export default async function main() {
  const classified = await step("Classify", forEachFile("src/a.ts", async (file) => {
    const { answers, context, model } = await ask(file, {
      questions: { handlesErrors: yesNo("Does it handle errors?"), kind: choice(["library", "app"]) },
    });
    return { answers, context, model };
  }));
  const one = await step("One", async () => {
    const { answers } = await ask("src/b.ts", { questions: { ok: yesNo("Is it fine?") } });
    return answers.ok;
  });
  return { outputs: classified.outputs, assessed: classified.assessed, one };
}
`;

/** One callback deletes its file, another renames its file onto that path. */
const deleteAndRenameOnto = (concurrency) => `
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  const moved = await step("Move", forEachFile({ include: "src/*.js", concurrency: ${concurrency} }, (file) => {
    if (file.path === "src/a.js") file.delete();
    if (file.path === "src/b.js") file.rename("src/a.js");
    if (file.path === "src/d.js") file.write("d2;\\n");
    return file.path;
  }));
  return { outputs: moved.outputs, failures: moved.failures, changes: moved.changes };
}
`;

const DELETE_AND_RENAME_CHANGES = {
  written: ["src/d.js"],
  renamed: [{ from: "src/b.js", to: "src/a.js" }],
  deleted: ["src/a.js"],
};

// `runWorkflow` from `codemod/host` itself, on a directory, real and dry.
test(
  "codemod/host: file.delete() vacates the path for file.rename(), in a dry run too",
  HOSTS.node,
  async () => {
    const { runWorkflow } = await import("../runtime/host.mjs");
    for (const dryRun of [false, true]) {
      const dir = scratch({
        "workflow.ts": deleteAndRenameOnto(1),
        "target/src/a.js": "a;\n",
        "target/src/b.js": "b;\n",
        "target/src/d.js": "d;\n",
      });
      const report = await runWorkflow(join(dir, "workflow.ts"), {
        target: join(dir, "target"),
        store: "memory",
        dryRun,
      });
      assert.equal(report.status, "succeeded", `dry run ${dryRun}: ${report.error}`);
      assert.deepEqual(report.output.failures, [], `dry run ${dryRun}`);
      assert.deepEqual(report.output.outputs, ["src/a.js", "src/b.js", "src/d.js"]);
      assert.deepEqual(report.output.changes, DELETE_AND_RENAME_CHANGES);
      assert.equal(report.steps[0].status, "succeeded");
      assert.equal(report.exitCode, null);
      const read = (path) => readFileSync(join(dir, "target", path), "utf8");
      assert.equal(read("src/a.js"), dryRun ? "a;\n" : "b;\n");
      if (dryRun) assert.equal(read("src/b.js"), "b;\n");
      else assert.throws(() => read("src/b.js"), { code: "ENOENT" });
      assert.equal(read("src/d.js"), dryRun ? "d;\n" : "d2;\n");
    }
  },
);

// The same tests on both hosts: Node (in this process) and the engine's
// QuickJS runtime (through the CLI).
for (const host of Object.keys(HOSTS)) {
  const runWorkflow = (workflow, options) => run(workflow, { ...options, host });

  // Every host commits a step's file changes through the same checks.
  test(
    `${host}: file.delete() vacates the path for another callback's file.rename()`,
    HOSTS[host],
    async () => {
      for (const concurrency of [1, 4]) {
        const path = join(
          scratch({ "workflow.ts": deleteAndRenameOnto(concurrency) }),
          "workflow.ts",
        );
        const target = { "src/a.js": "a;\n", "src/b.js": "b;\n", "src/d.js": "d;\n" };
        const result = await runWorkflow(path, { target });
        assert.equal(result.status, "succeeded", `${concurrency}: ${result.error}`);
        assert.deepEqual(result.output.failures, [], `${concurrency}`);
        assert.deepEqual(result.output.outputs, ["src/a.js", "src/b.js", "src/d.js"]);
        assert.deepEqual(result.output.changes, DELETE_AND_RENAME_CHANGES, `${concurrency}`);
        assert.equal(result.step("Move").status, "succeeded");
        assert.equal(result.exitCode, null);
        assert.deepEqual(result.files, { "src/a.js": "b;\n", "src/d.js": "d2;\n" });
      }
    },
  );

  // A callback the commit refuses keeps nothing it did, its new files too.
  test(
    `${host}: files.create() in a callback whose changes are refused creates nothing`,
    HOSTS[host],
    async () => {
      const workflow = join(
        scratch({
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { files } from "codemod/files";
export default async function main({ params }) {
  const moved = await step("Move", forEachFile({ include: "src/*.js" }, (file) => {
    files.create(file.path.replace("src/", "made/"), "made;\\n");
    if (params.escape) {
      if (file.path === "src/a.js") file.rename("../escape.js");
    } else {
      if (file.path === "src/a.js") file.delete();
      if (file.path === "src/b.js") file.rename("src/a.js");
    }
    return file.path;
  }));
  return { outputs: moved.outputs, failures: moved.failures.map((f) => f.path), changes: moved.changes };
}
`,
        }),
        "workflow.ts",
      );
      const target = { "src/a.js": "a;\n", "src/b.js": "b;\n", "src/d.js": "d;\n" };
      for (const escape of [false, true]) {
        const result = await runWorkflow(workflow, { target, params: { escape } });
        assert.equal(result.status, "succeeded", result.error);
        const kept = escape ? ["b", "d"] : ["a", "b", "d"];
        assert.deepEqual(result.output, {
          outputs: kept.map((name) => `src/${name}.js`),
          failures: escape ? ["src/a.js"] : [],
          changes: {
            written: kept.map((name) => `made/${name}.js`),
            renamed: escape ? [] : DELETE_AND_RENAME_CHANGES.renamed,
            deleted: escape ? [] : DELETE_AND_RENAME_CHANGES.deleted,
          },
        });
        assert.deepEqual(result.files, {
          ...(escape ? target : { "src/a.js": "b;\n", "src/d.js": "d;\n" }),
          ...Object.fromEntries(kept.map((name) => [`made/${name}.js`, "made;\n"])),
        });
      }
    },
  );

  test(
    `${host}: renames that lose no file land, and two files renamed to one path fail the step`,
    HOSTS[host],
    async () => {
      const workflowFor = (body) =>
        join(
          scratch({
            "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  const moved = await step("Move", forEachFile("src/*.js", (file) => { ${body} }));
  return { failures: moved.failures, changes: moved.changes };
}
`,
          }),
          "workflow.ts",
        );
      const target = { "src/a.js": "a;\n", "src/b.js": "b;\n", "src/d.js": "d;\n" };
      // A chain: a moves away, b moves onto its path.
      const chain = await runWorkflow(
        workflowFor(`
    if (file.path === "src/a.js") file.rename("src/x.js");
    if (file.path === "src/b.js") { file.write("b2;\\n"); file.rename("src/a.js"); }
    if (file.path === "src/d.js") file.write("d2;\\n");`),
        { target },
      );
      assert.equal(chain.status, "succeeded", chain.error);
      assert.deepEqual(chain.output, {
        failures: [],
        changes: {
          written: ["src/a.js", "src/d.js"],
          renamed: [
            { from: "src/a.js", to: "src/x.js" },
            { from: "src/b.js", to: "src/a.js" },
          ],
          deleted: [],
        },
      });
      assert.deepEqual(chain.files, {
        "src/a.js": "b2;\n",
        "src/d.js": "d2;\n",
        "src/x.js": "a;\n",
      });
      assert.equal(chain.step("Move").status, "succeeded");
      assert.equal(chain.exitCode, null);

      const collide = await runWorkflow(
        workflowFor(`if (file.path !== "src/d.js") file.rename("src/y.js");`),
        { target },
      );
      assert.equal(collide.status, "failed");
      assert.match(
        collide.error ?? "",
        /'src\/a\.js' and 'src\/b\.js' are both renamed to 'src\/y\.js'/,
      );
      assert.deepEqual(collide.files, target);
    },
  );

  // commitChanges() runs in the CLI's host only; a clash between two
  // callbacks' commits fails both there.
  test(`${host}: a commitChanges() clash fails both callbacks`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
export default async function main() {
  const edited = await step("Edit", forEachFile("src/*.js", (file) => {
    if (file.path === "src/d.js") return file.write("d2;\\n");
    const shared = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
    commitChanges([shared.find("x").replace(file.path === "src/a.js" ? "fromA" : "fromB")]);
  }));
  return { failures: edited.failures, changes: edited.changes };
}
`,
      }),
      "workflow.ts",
    );
    const target = {
      "lib/shared.js": "x;\n",
      "src/a.js": "a;\n",
      "src/b.js": "b;\n",
      "src/d.js": "d;\n",
    };
    const result = await runWorkflow(path, { target });
    if (host === "node") {
      // Every callback that commits throws; none of it is written.
      assert.equal(result.status, "succeeded", result.error);
      assert.deepEqual(
        result.output.failures.map((failure) => failure.path),
        ["src/a.js", "src/b.js"],
      );
      for (const failure of result.output.failures) {
        assert.match(failure.error, /commitChanges\(\) runs in the CLI's QuickJS host only/);
      }
    } else {
      assert.equal(result.status, "succeeded", result.error);
      assert.deepEqual(
        result.output.failures.map((failure) => [
          failure.path,
          failure.error.replace(/^.*?, with /, "with "),
        ]),
        [
          ["src/a.js", "with the callback for src/b.js; neither callback's changes were written"],
          ["src/b.js", "with the callback for src/a.js; neither callback's changes were written"],
        ],
      );
    }
    assert.deepEqual(result.output.changes, { written: ["src/d.js"], renamed: [], deleted: [] });
    assert.deepEqual(result.files, { ...target, "src/d.js": "d2;\n" });
  });

  test(
    `${host}: ask asks the decision model about a file and the files it imports`,
    HOSTS[host],
    async () => {
      const server = await fakeSystemOne();
      try {
        const dir = scratch({ "workflow.ts": ASSESS_WORKFLOW });
        const run = await runWorkflow(join(dir, "workflow.ts"), {
          target: {
            "src/a.ts": 'import { b } from "./b";\nexport const a = b;\n',
            "src/b.ts": "export const b = 1;\n",
          },
          decisionModel: { apiKey: "test-key", baseUrl: server.url },
        });
        assert.equal(run.status, "succeeded", run.error ?? undefined);
        assert.deepEqual(run.output, {
          outputs: [
            {
              answers: { handlesErrors: true, kind: "library" },
              context: ["src/a.ts", "src/b.ts"],
              model: "jev-test",
            },
          ],
          assessed: { assessments: 1, calls: 1, inputTokens: 50, outputTokens: 3 },
          one: true,
        });
        assert.equal(server.requests.length, 2);
        const [first] = server.requests;
        assert.equal(first.path, "/v1/systemone");
        assert.equal(first.auth, "Bearer test-key");
        assert.equal(first.body.model, "jev-latest");
        assert.match(first.body.state, /----- src\/b\.ts \(defines b\) -----\nexport const b = 1;/);
      } finally {
        await server.close();
      }
    },
  );

  if (host === "node") {
    // The embedder's apiKey and baseUrl are for the provider the run resolves
    // to; a call that picks another provider needs that provider's own key.
    test(
      `${host}: decisionModel's apiKey goes only to the run's provider`,
      HOSTS[host],
      async () => {
        const systemone = await fakeSystemOne();
        const openai = await fakeSystemOne();
        const names = [
          "OPENAI_API_KEY",
          "OPENAI_BASE_URL",
          "DECISION_API_KEY",
          "DECISION_PROVIDER",
        ];
        const saved = Object.fromEntries(names.map((name) => [name, process.env[name]]));
        for (const name of names) delete process.env[name];
        // Anything sent to OpenAI would reach this local server, not OpenAI.
        process.env.OPENAI_BASE_URL = openai.url;
        try {
          const dir = scratch({
            "workflow.ts": `
import { step } from "codemod/workflow";
import { ask, yesNo } from "codemod/ai";
export default async function main() {
  const own = await step("Own", async () => (await ask("a.ts", { questions: { ok: yesNo("ok?") } })).answers.ok);
  await step("Other", async () => ask("a.ts", { provider: "openai", questions: { ok: yesNo("ok?") } }));
  return own;
}
`,
          });
          const run = await runWorkflow(join(dir, "workflow.ts"), {
            target: { "a.ts": "export const a = 1;\n" },
            decisionModel: { apiKey: "test-key", baseUrl: systemone.url },
          });
          assert.equal(run.status, "failed");
          assert.match(run.error ?? "", /OPENAI_API_KEY/);
          assert.equal(systemone.requests.length, 1);
          assert.equal(systemone.requests[0].auth, "Bearer test-key");
          assert.equal(openai.requests.length, 0, "the key was not sent to OpenAI");
        } finally {
          for (const name of names) {
            if (saved[name] === undefined) delete process.env[name];
            else process.env[name] = saved[name];
          }
          await systemone.close();
          await openai.close();
        }
      },
    );
  }

  test(
    `${host}: agent and the question builders of codemod/ai need no decision model`,
    HOSTS[host],
    async () => {
      const dir = scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
import { agent, yesNo, choice } from "codemod/ai";
const QUESTIONS = { ok: yesNo("Is it fine?"), kind: choice(["library", "app"]) };
export default async function main() {
  const fixed = await step("Fix", agent("Fix the failing tests", { agent: "codex" }));
  return { questions: QUESTIONS, fixed };
}
`,
      });
      const run = await runWorkflow(join(dir, "workflow.ts"), {
        target: {},
        given: { Fix: { result: "done" } },
      });
      assert.equal(run.status, "succeeded", run.error ?? undefined);
      assert.deepEqual(run.output, {
        questions: {
          ok: { type: "yesNo", instructions: "Is it fine?" },
          kind: { type: "choice", options: [{ name: "library" }, { name: "app" }] },
        },
        fixed: { result: "done" },
      });
    },
  );

  test(`${host}: codemod/assess fails with where it went`, HOSTS[host], async () => {
    const dir = scratch({
      "workflow.ts": `
import { assess } from "codemod/assess";
export default async function main() {}
`,
    });
    await assert.rejects(
      runWorkflow(join(dir, "workflow.ts"), { target: {} }),
      /'codemod\/assess' moved to "codemod\/ai", where assess is called ask/,
    );
  });

  test(
    `${host}: runWorkflow runs the whole workflow on a copy of the target`,
    HOSTS[host],
    async () => {
      const target = scratch({ "src/a.ts": "const a = old;\n" });

      const run = await runWorkflow(workflow(), { target, params: { to: "fresh" } });

      assert.equal(run.status, "succeeded");
      assert.deepEqual(run.output, { found: ["src/a.ts"] });
      assertTree(run, { "src/a.mts": "const a = fresh;\n" });
      assert.deepEqual(run.changes, { "src/a.mts": "const a = fresh;\n", "src/a.ts": null });
      assert.deepEqual(
        run.steps.map((s) => s.label),
        ["Find", "Rewrite", "Rename"],
      );
      assert.deepEqual(run.logs, [{ step: null, line: "found 1" }]);
      // The target itself is untouched.
      assert.equal(readFileSync(join(target, "src/a.ts"), "utf8"), "const a = old;\n");
    },
  );

  test(
    `${host}: runWorkflow takes inline files and stops after the until step`,
    HOSTS[host],
    async () => {
      const run = await runWorkflow(workflow(), {
        target: { "a.ts": "old\n" },
        until: "Rewrite",
      });

      assert.equal(run.status, "stopped");
      assert.equal(run.stoppedAt, "Rewrite");
      assertTree(run, { "a.ts": "new\n" });
      assert.match(run.diff(), /-old\n\+new/);
    },
  );

  test(`${host}: the workflow context has the execution platform`, HOSTS[host], async () => {
    const dir = scratch({
      "workflow.ts": `export default function main({ platform }) { return platform; }`,
    });
    const result = await run(join(dir, "workflow.ts"), { target: {}, host });
    assert.equal(result.output, process.platform);
  });

  test(`${host}: given replaces a step's result without running it`, HOSTS[host], async () => {
    const run = await runWorkflow(workflow(), {
      target: { "a.ts": "old\n" },
      given: { Find: { outputs: [{ path: "given.ts" }] } },
    });

    assert.deepEqual(run.output, { found: ["given.ts"] });
    assert.equal(run.step("Find").given, true);
    assert.equal(run.step("Rewrite").given, false);
  });

  test(`${host}: labels that match no step are errors`, HOSTS[host], async () => {
    await assert.rejects(
      runWorkflow(workflow(), { target: { "a.ts": "" }, until: "Nope" }),
      /until: no step is labeled "Nope"; the run's steps are: "Find", "Rewrite", "Rename"/,
    );
    await assert.rejects(
      runWorkflow(workflow(), { target: { "a.ts": "" }, given: { Nope: null } }),
      /given: no step is labeled "Nope"/,
    );
  });

  test(
    `${host}: assertTree fails with the run's error when the run failed`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "workflow.ts": `
  import { step } from "codemod/workflow";
  export default async function main() {
    await step("Boom", () => { throw new Error("kaput"); });
  }
  `,
        }),
        "workflow.ts",
      );

      const run = await runWorkflow(path, { target: {} });

      assert.equal(run.status, "failed");
      assert.throws(() => assertTree(run, {}), /the run failed: .*kaput/);
    },
  );

  test(`${host}: a workflow that does not build rejects`, HOSTS[host], async () => {
    const path = join(
      scratch({ "workflow.ts": "export default async function main( {" }),
      "workflow.ts",
    );
    await assert.rejects(runWorkflow(path, { target: {} }), /cannot run .*workflow\.ts/);
  });

  test(`${host}: fixtures and runWorkflow work together`, HOSTS[host], async () => {
    const dir = scratch({
      "basic/input.ts": "old\n",
      "basic/expected.ts": "new\n",
      "params/input/a.ts": "old\n",
      "params/expected/a.mts": "custom\n",
      "params/params.json": '{ "to": "custom" }',
    });
    const wf = workflow();
    for (const fixture of fixtures(dir)) {
      const run = await runWorkflow(wf, {
        target: fixture.input,
        params: fixture.params,
        until: fixture.name === "basic" ? "Rewrite" : undefined,
      });
      assertTree(run, fixture.expected);
    }
  });

  test(`${host}: the older codemod: spelling imports the same modules`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod:workflow";
import { parse } from "codemod:ast-grep";
export default async function main() {
  const found = await step(forEachFile("**/*.ts", (file) => parse(file).root().findAll("const $A = $B").length));
  return found.outputs;
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, { target: { "a.ts": "const a = 1;\n" } });
    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, [1]);
  });

  // What follows used to differ between the hosts.

  test(`${host}: workflows have no state functions`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { getState } from "codemod/workflow";
export default async function main() {
  return getState("x");
}
`,
      }),
      "workflow.ts",
    );
    // The engine says what replaced it; Node.js only that the export is gone.
    await assert.rejects(
      runWorkflow(path, { target: { "a.ts": "a\n" } }),
      /'getState' was removed|export named 'getState'/,
    );
  });

  test(
    `${host}: an imported callback edits, renames and returns outputs`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "scripts/migrate.ts": `
import { parse } from "codemod/ast-grep";
import { suffix } from "./helpers.ts";
export default function migrate(file: any) {
  if (file.path.endsWith("old.ts")) file.rename(file.path.replace("old.ts", "new.ts"));
  const root = parse(file).root();
  const found = root.findAll({ rule: { pattern: "var $A = $B" } });
  if (!found.length) return undefined;
  file.write(file.text.replace("var ", "let ") + suffix);
  return { path: file.path, count: found.length };
}
`,
          "scripts/helpers.ts": 'export const suffix = "// done\\n";\n',
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import migrate from "./scripts/migrate.ts";
export default async function main() {
  const result = await step("Migrate", forEachFile({ include: "**/*.ts", language: "typescript" }, migrate));
  return result.outputs;
}
`,
        }),
        "workflow.ts",
      );
      const result = await runWorkflow(path, {
        target: { "a.ts": "var a = 1;\n", "old.ts": "const b = 2;\n" },
      });
      assert.equal(result.status, "succeeded", result.error);
      assert.deepEqual(result.output, [{ path: "a.ts", count: 1 }]);
      assert.deepEqual(result.files, {
        "a.ts": "let a = 1;\n// done\n",
        "new.ts": "const b = 2;\n",
      });
    },
  );

  test(
    `${host}: a reducer folds the outputs in path order, inline or imported`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "scripts/by-dir.ts": `
export default async function byDir(acc: Record<string, string[]>, output: number, path: string) {
  await Promise.resolve();
  const dir = path.split("/")[0];
  return { ...acc, [dir]: [...(acc[dir] ?? []), path + ":" + output] };
}
`,
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import byDir from "./scripts/by-dir.ts";
export default async function main() {
  const weight = 2;
  const inline = await step("Inline", forEachFile({ include: "**/*.ts", concurrency: 3 }, async (file) => {
    // Later files finish first. (Callbacks have no timers: they wait turns.)
    for (let turn = 0; turn < (file.path.includes("a") ? 200 : 1); turn++) await Promise.resolve();
    file.write(file.text.replace("var", "let"));
    return file.path.includes("skip") ? undefined : file.text.length;
  }, (acc, size, path) => ({ paths: [...acc.paths, path], total: acc.total + size * weight }), { paths: [], total: 0 }));
  const imported = await step("Imported", forEachFile("**/*.ts", (file) => file.text.length, byDir, {}));
  return { inline, imported: imported.reduced };
}
`,
        }),
        "workflow.ts",
      );
      const result = await runWorkflow(path, {
        target: {
          "x/a.ts": "var a = 1;\n",
          "x/b.ts": "var b = 1;\n",
          "y/c.ts": "var c = 1;\n",
          "y/skip.ts": "var s = 1;\n",
        },
      });
      assert.equal(result.status, "succeeded", result.error);
      assert.deepEqual(result.output.inline.reduced, {
        paths: ["x/a.ts", "x/b.ts", "y/c.ts"],
        total: 66,
      });
      assert.equal(result.output.inline.outputs, undefined);
      assert.deepEqual(result.output.inline.changes.written.length, 4);
      assert.deepEqual(result.output.imported, {
        x: ["x/a.ts:11", "x/b.ts:11"],
        y: ["y/c.ts:11", "y/skip.ts:11"],
      });
    },
  );

  test(
    `${host}: a reducer that throws fails the step and nothing is written`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Fold", forEachFile("*.ts", (file) => {
    file.write("changed\\n");
    return file.path;
  }, (count, path) => {
    if (path === "b.ts") throw new Error("cannot fold b");
    return count + 1;
  }, 0));
}
`,
        }),
        "workflow.ts",
      );
      const result = await runWorkflow(path, { target: { "a.ts": "a\n", "b.ts": "b\n" } });
      assert.equal(result.status, "failed");
      assert.match(result.error, /the reducer failed: .*cannot fold b/);
      assert.deepEqual(result.files, { "a.ts": "a\n", "b.ts": "b\n" });
    },
  );

  test(
    `${host}: a reducer that catches its own failStep() still fails the step`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { failStep } from "codemod/runtime";
export default async function main() {
  await step("Fold", forEachFile("*.ts", (file) => {
    file.write("changed\\n");
    return 1;
  }, (count, n) => {
    try { failStep("the fold is wrong"); } catch {}
    return count + n;
  }, 0));
}
`,
        }),
        "workflow.ts",
      );
      const result = await runWorkflow(path, { target: { "a.ts": "a\n" } });
      assert.equal(result.status, "failed");
      assert.match(result.error, /the reducer failed: .*the fold is wrong/);
      assert.deepEqual(result.files, { "a.ts": "a\n" });
    },
  );

  test(`${host}: shard runs its filter and function, inline or imported`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "scripts/shard.ts": `
export default function shardFiles(input: { files: string[] }) {
  return input.files.map((file, index) => ({ name: "s" + index, _meta_shard: index, _meta_files: [file] }));
}
`,
        "workflow.ts": `
import { step, shard } from "codemod/workflow";
import shardFiles from "./scripts/shard.ts";
export default async function main() {
  const keyword = "var";
  const shards = await step(shard({
    method: { function: shardFiles },
    files: "**/*.ts",
    filter: (file) => file.text.includes(keyword),
  }));
  return shards.map((current: any) => current._meta_files[0]).sort();
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, {
      target: { "a.ts": "var a = 1;\n", "b.ts": "var b = 1;\n", "c.ts": "let c = 1;\n" },
    });
    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, ["a.ts", "b.ts"]);
  });

  test(`${host}: jssg was removed, and the build says what replaced it`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, jssg } from "codemod/workflow";
export default async function main() {}
`,
      }),
      "workflow.ts",
    );
    await assert.rejects(
      runWorkflow(path, { target: { "a.ts": "a\n" } }),
      /jssg was removed: per-file logic is a forEachFile callback/,
    );
  });

  test(`${host}: jssgTransform was removed from workflows`, HOSTS[host], async () => {
    const imported = join(
      scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
import { jssgTransform } from "codemod/ast-grep";
export default async function main() {}
`,
      }),
      "workflow.ts",
    );
    await assert.rejects(
      runWorkflow(imported, { target: { "a.ts": "a\n" } }),
      /'jssgTransform' was removed in codemod 2\.0/,
    );
    // Reached anyway, it throws, and changes nothing.
    const reached = join(
      scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
import * as sg from "codemod/ast-grep";
export default async function main({ target }: { target: string }) {
  return await step("Edit", async () => {
    try {
      await sg.jssgTransform(async (root: any) => "changed\\n", target + "/a.ts", "typescript");
      return "ran";
    } catch (error) {
      return String((error as Error).message);
    }
  });
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(reached, { target: { "a.ts": "a\n" } });
    assert.equal(result.status, "succeeded", result.error);
    assert.match(result.output, /^jssgTransform\(\) was removed in codemod 2\.0/);
    assert.deepEqual(result.files, { "a.ts": "a\n" });
  });

  test(
    `${host}: codemod/compat runs 1.x transforms, also by its old name`,
    HOSTS[host],
    async () => {
      for (const module of ["codemod/compat", "codemod-internal:jssg-compat"]) {
        const path = join(
          scratch({
            "scripts/rename.ts": `
export default function transform(root: any, options: any) {
  root.rename(root.filename().replace(/\\.less$/, ".css"));
  return root.root().text().replace("@color", "--color") + "/* " + options.params.note + " */\\n";
}
`,
            "scripts/cross.ts": `
import { jssgTransform } from "codemod:ast-grep";
export default async function transform(root: any, options: any) {
  if (!root.filename().endsWith("a.ts")) return null;
  await jssgTransform(async (other: any) => other.root().text() + "touched\\n", options.targetDir + "/other.txt", "typescript");
  return null;
}
`,
            "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { jssgFile } from ${JSON.stringify(module)};
import * as rename from "./scripts/rename.ts";
import * as cross from "./scripts/cross.ts";
export default async function main() {
  await step("Rename", forEachFile({ include: "*.less", language: "css" }, (file) => jssgFile(rename, file, { params: { note: "moved" } })));
  const crossed = await step("Cross", forEachFile({ include: "*.ts", language: "typescript" }, (file) => jssgFile(cross, file)));
  return crossed.failures.map((failure) => failure.path + ": " + failure.error);
}
`,
          }),
          "workflow.ts",
        );
        const result = await runWorkflow(path, {
          target: {
            "styles.less": "@color: red;\n",
            "a.ts": "a\n",
            "b.ts": "b\n",
            "other.txt": "other\n",
          },
        });
        assert.equal(result.status, "succeeded", `${module}: ${result.error}`);
        assert.equal(result.files["styles.css"], "--color: red;\n/* moved */\n", module);
        assert.equal(result.files["styles.less"], undefined, module);
        if (host === "quickjs") {
          // The CLI runs a 1.x transform's jssgTransform, as workflow.yaml did.
          assert.deepEqual(result.output, [], module);
          assert.equal(result.files["other.txt"], "other\ntouched\n", module);
        } else {
          // The Node.js host never ran it.
          assert.equal(result.output.length, 1, module);
          assert.match(result.output[0], /^a\.ts: .*the Node\.js host does not run it/, module);
          assert.equal(result.files["other.txt"], "other\n", module);
        }
      }
    },
  );

  test(
    `${host}: ast-grep rules run inline, built from params, and imported from YAML`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "rules/config.yml":
            "id: no-var\nlanguage: javascript\nrule:\n  pattern: var $A = $B\nfix: let $A = $B;\n---\nid: no-console\nlanguage: javascript\nrule:\n  pattern: console.log($$$)\nfix: ''\n",
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
import rules from "./rules/config.yml";
export default async function main({ params }: { params: { from: string; to: string } }) {
  const imported = await step("Imported", forEachFile("**/*.js", astGrep(rules)));
  const rename = { id: "rename", language: "javascript", rule: { pattern: params.from + "()" }, fix: params.to + "()" };
  await step("Dynamic", forEachFile(astGrep([rename])));
  return { ids: (rules as { id: string }[]).map((rule) => rule.id), matches: imported.matches };
}
`,
        }),
        "workflow.ts",
      );
      const result = await runWorkflow(path, {
        target: { "a.js": "var a = 1;\nconsole.log(a);\nold();\n" },
        params: { from: "old", to: "fresh" },
      });
      assert.equal(result.status, "succeeded", result.error);
      assert.deepEqual(result.output, { ids: ["no-var", "no-console"], matches: 2 });
      assert.equal(result.files["a.js"], "let a = 1;\n;\nfresh();\n");
    },
  );

  test(`${host}: a rule file path given to astGrep does not build`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
export default async function main() {
  await step(forEachFile(astGrep("./rules.yml")));
}
`,
      }),
      "workflow.ts",
    );
    await assert.rejects(
      runWorkflow(path, { target: { "a.js": "a\n" } }),
      /astGrep takes rules, not a file path: add import rules from/,
    );
  });

  test(`${host}: astGrep from codemod/workflow does not build`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile, astGrep as rulesOf } from "codemod/workflow";
export default async function main() {
  await step(forEachFile(rulesOf({ id: "r", language: "javascript", rule: { pattern: "a" } })));
}
`,
      }),
      "workflow.ts",
    );
    await assert.rejects(
      runWorkflow(path, { target: { "a.js": "a\n" } }),
      /'astGrep' moved to "codemod\/ast-grep": import \{ astGrep \} from "codemod\/ast-grep"/,
    );
  });

  test(`${host}: astGrep repeats until nothing changes`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
export default async function main() {
  const rule = { id: "log", language: "javascript", rule: { pattern: "console.log($A)" }, fix: "logger.info($A)" };
  const result = await step(forEachFile(astGrep(rule, { repeat: true })));
  return result.matches;
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, {
      target: { "a.js": "console.log(console.log(1));\n" },
    });
    assert.equal(result.status, "succeeded", result.error);
    assert.equal(result.output, 2);
    assert.equal(result.files["a.js"], "logger.info(logger.info(1));\n");
  });

  test(
    `${host}: astGrep counts per file and rule, lists findings, and folds with a reducer`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
const log = { id: "log", language: "javascript", rule: { pattern: "console.log($A)" }, fix: "logger.info($A)" };
const todo = { id: "todo", language: "javascript", rule: { pattern: "todo()" } };
export default async function main() {
  const counted = await step("Counted", forEachFile("**/*.js", astGrep([log, todo], { findings: true, byFile: true })));
  const folded = await step("Folded", forEachFile(
    "**/*.js",
    astGrep(todo),
    (paths: string[], file, path) => [...paths, path + ":" + file.rules.todo.matched],
    [] as string[],
  ));
  const listed = await step("Listed", forEachFile(
    "**/*.js",
    astGrep(todo, { byFile: true }),
    (n: number, file) => n + file.rules.todo.matched,
    0,
  ));
  return {
    counted,
    reduced: folded.reduced,
    plain: Object.keys(folded).sort(),
    totals: folded.matchesByRule,
    listed: [listed.reduced, listed.matchesByFile.length],
  };
}
`,
        }),
        "workflow.ts",
      );
      const result = await runWorkflow(path, {
        target: {
          "b.js": "console.log(console.log(1));\ntodo();\n",
          "a.js": "todo();\n",
          "c.js": "const c = 1;\n",
        },
      });
      assert.equal(result.status, "succeeded", result.error);
      const { counted, reduced, plain, totals, listed } = result.output;
      assert.deepEqual(counted.matchesByFile, [
        { path: "a.js", rules: { todo: { matched: 1, fixed: 0 } } },
        {
          path: "b.js",
          rules: { log: { matched: 2, fixed: 1 }, todo: { matched: 1, fixed: 0 } },
        },
      ]);
      assert.equal(counted.matches, 4);
      assert.deepEqual(counted.matchesByRule, {
        log: { matched: 2, fixed: 1 },
        todo: { matched: 2, fixed: 0 },
      });
      assert.deepEqual(counted.findings, {
        records: [
          {
            path: "a.js",
            ruleId: "todo",
            pass: 1,
            language: "javascript",
            range: { start: 0, end: 6 },
            outcome: "detected",
          },
          {
            path: "b.js",
            ruleId: "log",
            pass: 1,
            language: "javascript",
            range: { start: 0, end: 27 },
            outcome: "fixed",
          },
          {
            path: "b.js",
            ruleId: "log",
            pass: 1,
            language: "javascript",
            range: { start: 12, end: 26 },
            outcome: "skipped",
            reason: "overlapping-edit",
          },
          {
            path: "b.js",
            ruleId: "todo",
            pass: 1,
            language: "javascript",
            range: { start: 29, end: 35 },
            outcome: "detected",
          },
        ],
        omitted: 0,
      });
      assert.deepEqual(reduced, ["a.js:1", "b.js:1"]);
      // Without byFile the result has the totals by rule, not the files the
      // reducer folded.
      assert.deepEqual(plain, ["changes", "failures", "matches", "matchesByRule", "reduced"]);
      assert.deepEqual(totals, { todo: { matched: 2, fixed: 0 } });
      assert.deepEqual(listed, [2, 2]);
      assert.equal(result.files["b.js"], "logger.info(console.log(1));\ntodo();\n");
    },
  );

  test(
    `${host}: a failing astGrep reducer leaves the step's files untouched`,
    HOSTS[host],
    async () => {
      const result = await runWorkflow(
        join(scratch({ "workflow.ts": FAILING_AST_GREP_REDUCER }), "workflow.ts"),
        {
          target: { "a.js": "var a = 1;\n", "b.js": "var b = 1;\nold();\n" },
        },
      );
      assert.equal(result.status, "succeeded", result.error);
      assert.match(result.output.error, /the reducer failed: .*no thanks/);
      // What the steps after it read: the edit before it, none of its fixes.
      assert.deepEqual(result.output.after, ["var a = 1;\n", "var b = 1;\nfresh();\n"]);
      assert.equal(result.files["a.js"], "var a = 1;\n");
      assert.equal(result.files["b.js"], "var b = 1;\nfresh();\n");
      assert.equal(result.files["made.txt"], undefined);
    },
  );

  test(`${host}: astGrep is not a step on its own`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
export default async function main() {
  await step(astGrep({ id: "r", language: "javascript", rule: { pattern: "a" } }) as any);
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, { target: { "a.js": "a\n" } });
    assert.equal(result.status, "failed");
    assert.match(result.error, /astGrep\(\.\.\.\) is not a step on its own/);
  });

  test(`${host}: a failing until step fails the run`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
export default async function main() {
  await step("Boom", () => { throw new Error("no"); });
  await step("After", () => 1);
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, { target: { "a.ts": "a\n" }, until: "Boom" });
    assert.equal(result.status, "failed");
    assert.equal(result.error, "StepError: step 'Boom' failed: no");
    assert.equal(result.ok, false);
  });

  test(`${host}: git steps refuse to run alongside other steps`, HOSTS[host], async () => {
    const dir = scratch({
      "workflow.ts": `
import { step } from "codemod/workflow";
import { branch, commit } from "codemod/git";
export default async function main() {
  await Promise.all(["a", "b"].map(async (name) => {
    await step(branch("codemod-" + name));
    await step(commit("migrate " + name));
  }));
}
`,
    });
    const result = await runWorkflow(join(dir, "workflow.ts"), { target: {} });
    assert.equal(result.status, "failed");
    assert.match(result.error, /managed git steps can't run in parallel/);
  });

  test(
    `${host}: a workflow in src/ runs its scripts from import.meta.dirname`,
    HOSTS[host],
    async () => {
      const dir = scratch({
        "codemod.yaml": 'schema_version: "1.0"\nname: p\nversion: 0.1.0\n',
        "src/scripts/echo.sh": `printf '%s|' "$@"\n`,
        "src/workflow.ts": `
import { step, shell } from "codemod/workflow";
export default async function main() {
  const echoed = await step("Echo", shell\`sh \${import.meta.dirname}/scripts/echo.sh \${"two words"} \${["it's", 3]}\`);
  return { dirname: import.meta.dirname, output: echoed.stdout };
}
`,
      });
      const result = await runWorkflow(join(dir, "src", "workflow.ts"), { target: {} });
      assert.equal(result.status, "succeeded", result.error);
      assert.equal(realpathSync(result.output.dirname), realpathSync(join(dir, "src")));
      assert.match(result.output.output, /two words\|it's\|3\|/);
    },
  );

  test(`${host}: runtime logs and reported failures`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { warn, failFile } from "codemod/runtime";
export default async function main() {
  const found = await step("Scan", forEachFile("**/*.ts", (file) => {
    warn("careful", { file: file.path });
    if (file.path === "b.ts") {
      try { failFile("not this one"); } catch {}
    }
    return file.path;
  }));
  return { outputs: found.outputs, failures: found.failures };
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, { target: { "a.ts": "a\n", "b.ts": "b\n" } });
    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output.outputs, ["a.ts"]);
    assert.deepEqual(result.output.failures, [{ path: "b.ts", error: "not this one" }]);
    // Some files failed: the step finished, as partial.
    assert.equal(result.step("Scan").status, "partial");
    assert.equal(result.step("Scan").error, "1 of 2 files failed");
    const warnings = result.logs.map((log) => log.line).filter((line) => line.includes("careful"));
    assert.deepEqual(warnings.sort(), [
      '[warn] careful {"file":"a.ts"}',
      '[warn] careful {"file":"b.ts"}',
    ]);
  });

  test(
    `${host}: files parsed with syntax errors are named once per step`,
    HOSTS[host],
    async () => {
      const path = join(
        scratch({
          "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse, parseFile } from "codemod/ast-grep";
export default async function main() {
  await step("Scan", forEachFile("**/*.ts", (file) => {
    parse(file);
    parse(file);
  }));
  await step("One", () => {
    parseFile("typescript", "get.ts");
  });
}
`,
        }),
        "workflow.ts",
      );
      // tree-sitter-typescript reads \`A\\n<B ...>\` as a comparison.
      const get =
        "interface Get {\n  <A extends string>(key: A): A\n  <B extends number>(key: B): B\n}\nexport const helper = 1\n";
      const result = await runWorkflow(path, {
        target: { "a.ts": "const a = 1;\n", "get.ts": get },
      });
      assert.equal(result.status, "succeeded", result.error);
      const line = "1 file has syntax errors; patterns and lookups may miss code in it: get.ts";
      assert.deepEqual(
        result.logs.filter((log) => log.line.includes("syntax errors")),
        [
          { step: "Scan", line },
          { step: "One", line },
        ],
      );
    },
  );

  test(`${host}: a workflow the CLI would not build is refused`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  let count = 0;
  await step(forEachFile("**/*.ts", () => { count++; }));
  return count;
}
`,
      }),
      "workflow.ts",
    );
    await assert.rejects(runWorkflow(path, { target: { "a.ts": "a\n" } }), /assigns to 'count'/);
  });

  test(`${host}: a function in the body's result becomes null`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
export default async function main() {
  return [1, () => 1];
}
`,
      }),
      "workflow.ts",
    );
    const result = await runWorkflow(path, { target: { "a.ts": "a\n" } });
    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, [1, null]);
  });

  test(`${host}: an aborted run ends as canceled`, HOSTS[host], async () => {
    const result = await runWorkflow(workflow(), {
      target: { "a.ts": "old\n" },
      signal: AbortSignal.abort(),
    });
    assert.equal(result.status, "canceled");
    assert.deepEqual(result.files, { "a.ts": "old\n" });
  });

  test(
    `${host}: steps retry and time out, sleep waits, and given stands in for an event`,
    HOSTS[host],
    async () => {
      const source = `
import { step, sleep, waitForEvent } from "codemod/workflow";
export default async function main() {
  await sleep("50ms");
  const event = await waitForEvent("go", { timeout: "1m" });
  try {
    await step(
      "Slow",
      // Callbacks have no timers: busy for longer than the timeout.
      () => { const end = Date.now() + 400; while (Date.now() < end) {} },
      { timeout: 200 },
    );
  } catch (error) {
    console.log((error as Error).message);
  }
  await step("Fails", () => { console.log("try"); throw new Error(event.word); }, {
    retries: 2,
    retryDelay: 0,
  });
}
`;
      const started = Date.now();
      const result = await runWorkflow(join(scratch({ "workflow.ts": source }), "workflow.ts"), {
        target: {},
        given: { "wait for go": { word: "no" } },
      });

      assert.equal(result.status, "failed");
      assert.match(result.error, /step 'Fails' failed: no/);
      assert.ok(Date.now() - started >= 50);
      assert.deepEqual(
        result.steps.map((s) => [s.label, s.status]),
        [
          ["sleep 50ms", "succeeded"],
          ["wait for go", "succeeded"],
          ["Slow", "failed"],
          ["Fails", "failed"],
        ],
      );
      assert.deepEqual(result.logs, [
        { step: null, line: "step 'Slow' failed: timed out after 200ms" },
        { step: "Fails", line: "try" },
        { step: "Fails", line: "try" },
        { step: "Fails", line: "try" },
      ]);
    },
  );
}

// ------------------------------------------------------------ node host ---

test(
  "node: callbacks parse with codemod/ast-grep, and their console output is logged by step",
  HOSTS.node,
  async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  const found = await step("Consts", forEachFile("**/*.ts", (file) => {
    const names = parse(file).root().findAll("const $A = $B").map((n) => n.getMatch("A")!.text());
    console.log(file.path, names.length);
    return names;
  }));
  return found.outputs;
}
`,
      }),
      "workflow.ts",
    );

    const result = await run(path, { target: { "a.ts": "const x = 1;\nconst y = 2;\n" } });

    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, [["x", "y"]]);
    assert.deepEqual(result.logs, [{ step: "Consts", line: "a.ts 2" }]);
  },
);

test(
  "node: a dry run lets later steps see what earlier ones would change",
  HOSTS.node,
  async () => {
    const { runWorkflow: runOnHost } = await import("../runtime/host.mjs");
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile, shard } from "codemod/workflow";
import { astGrep } from "codemod/ast-grep";
export default async function main() {
  await step("One", forEachFile("**/*.ts", (file) => {
    if (file.path === "gone.ts") return file.delete();
    file.write(file.text.replace("1", "2"));
    if (file.path === "old.ts") file.rename("new.ts");
  }));
  const seen = await step("Two", forEachFile("**/*.ts", (file) => {
    file.write(file.text.replace("2", "3"));
    return file.path;
  }));
  const rules = await step("Three", forEachFile(astGrep({ id: "let", language: "typescript", rule: { pattern: "const $A = 3" }, fix: "let $A = 3;" })));
  const shards = await step("Four", shard({ method: { type: "directory", maxFilesPerShard: 10 }, files: "**/*.ts", filter: (file) => file.text.includes("let") }));
  return { seen: seen.outputs, matches: rules.matches, sharded: shards.flatMap((s: any) => s._meta_files).sort() };
}
`,
      }),
      "workflow.ts",
    );
    const files = {
      "a.ts": "const a = 1;\n",
      "old.ts": "const o = 1;\n",
      "gone.ts": "const g = 1;\n",
    };
    const expected = { seen: ["a.ts", "new.ts"], matches: 2, sharded: ["a.ts", "new.ts"] };

    const real = scratch(files);
    const realRun = await runOnHost(path, { target: real });
    assert.equal(realRun.status, "succeeded", realRun.error);
    assert.deepEqual(realRun.output, expected);
    assert.equal(readFileSync(join(real, "new.ts"), "utf8"), "let o = 3;\n");

    const dry = scratch(files);
    const dryRun = await runOnHost(path, { target: dry, dryRun: true });
    assert.equal(dryRun.status, "succeeded", dryRun.error);
    assert.deepEqual(dryRun.output, expected);
    // Nothing is written.
    for (const [file, text] of Object.entries(files)) {
      assert.equal(readFileSync(join(dry, file), "utf8"), text);
    }
    assert.throws(() => readFileSync(join(dry, "new.ts")));
    // The run's diff is what the real run changed.
    const diffs = dryRun.events
      .filter((event) => event.event === "run_diff")
      .map((event) => event.path);
    assert.deepEqual(diffs, ["a.ts", "gone.ts", "new.ts", "old.ts"]);
  },
);

test(
  "node: in a dry run, a failing astGrep reducer adds nothing to the overlay",
  HOSTS.node,
  async () => {
    const { runWorkflow: runOnHost } = await import("../runtime/host.mjs");
    const path = join(scratch({ "workflow.ts": FAILING_AST_GREP_REDUCER }), "workflow.ts");
    const files = { "a.js": "var a = 1;\n", "b.js": "var b = 1;\nold();\n" };
    const dry = scratch(files);
    const result = await runOnHost(path, { target: dry, dryRun: true });
    assert.equal(result.status, "succeeded", result.error);
    assert.match(result.output.error, /the reducer failed: .*no thanks/);
    // Later steps read the earlier step's edit from the overlay, and none of
    // the failed step's.
    assert.deepEqual(result.output.after, ["var a = 1;\n", "var b = 1;\nfresh();\n"]);
    for (const [file, text] of Object.entries(files)) {
      assert.equal(readFileSync(join(dry, file), "utf8"), text);
    }
    const diffs = result.events
      .filter((event) => event.event === "run_diff")
      .map((event) => event.path);
    assert.deepEqual(diffs, ["b.js"]);
  },
);

test("node: runWorkflow takes the workflow module itself", HOSTS.node, async () => {
  const path = workflow();
  const module = await import(pathToFileURL(path).href);

  const result = await run(module, { path, target: { "a.ts": "old\n" } });

  assertTree(result, { "a.mts": "new\n" });
});

for (const host of ["node", "quickjs"]) {
  test(`${host}: target files can be created in callbacks and reducers`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { files } from "codemod/files";
import { forEachFile, step } from "codemod/workflow";
export default async function main() {
  await step("Copy", forEachFile("source.txt", (file) => {
    files.create("generated/copy.txt", files.read(file.path));
    return file.path;
  }, (_, path) => {
    files.create("generated/source.txt", path);
    return path;
  }, ""));
  return step("List", () => files.list("generated/*.txt").map((path) => files.read(path)));
}
`,
      }),
      "workflow.ts",
    );
    const result = await run(path, { target: { "source.txt": "hello" }, host });
    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, ["hello", "source.txt"]);
    assertTree(result, {
      "source.txt": "hello",
      "generated/copy.txt": "hello",
      "generated/source.txt": "source.txt",
    });
  });

  // The step key holds a keyed fingerprint of a nested codemod's
  // parameters, which each host asks the engine for.
  test(`${host}: a nested codemod gets the parameters it is given`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { codemod, step } from "codemod/workflow";
export default async function main() {
  const nested = await step("Nested", codemod("./child", { params: { word: "hi" } }));
  return nested.output;
}
`,
        "child/codemod.yaml":
          'schema_version: "1.0"\nname: child\nversion: 0.1.0\ndescription: d\nauthor: a\nworkflow: workflow.ts\n',
        "child/workflow.ts": `
import { step } from "codemod/workflow";
export default async function main({ params }: { params: { word: string } }) {
  return step("Echo", () => params.word);
}
`,
      }),
      "workflow.ts",
    );
    const result = await run(path, { target: {}, host });
    assert.equal(result.status, "succeeded", result.error);
    assert.equal(result.output, "hi");
  });
}

test(
  "node: this package and the addon were built from the same orchestrator",
  HOSTS.node,
  async () => {
    const { addon } = await import("../runtime/addon.mjs");
    const { ORCHESTRATOR_VERSION } = await import("../runtime/orchestrator-version.mjs");
    assert.equal(
      addon().orchestratorVersion(),
      ORCHESTRATOR_VERSION,
      "rebuild both: cargo build -p codemod-node, and pnpm --filter codemod build",
    );
  },
);

test("the built orchestrator has no types left in it", () => {
  const built = readFileSync(new URL("../runtime/orchestrator.mjs", import.meta.url), "utf8");
  assert.doesNotMatch(built, /^(export )?(interface|type) /m);
});

// The engine refuses a template's POSIX quoting where commands run in cmd
// (Windows): the orchestrator tells it which commands have substitutions.
test("a shell template with substitutions is marked as interpolated; a string is not", async () => {
  const { createRuntime } = await import("../runtime/orchestrator.mjs");
  const runtime = createRuntime({ history: () => [], testPlan: () => null });
  const dir = "my dir";
  assert.deepEqual(runtime.shell`ls ${dir}`.content, {
    kind: "shell",
    command: "ls 'my dir'",
    interpolated: true,
  });
  assert.deepEqual(runtime.shell`ls`.content, { kind: "shell", command: "ls" });
  assert.deepEqual(runtime.shell("ls 'my dir'").content, { kind: "shell", command: "ls 'my dir'" });
});

test(
  "node: a workflow importing the dependency APIs loads, and using one says to run it with the CLI",
  HOSTS.node,
  async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
import { dependencyGraph, registry, semver } from "codemod/deps";
export default async function main() {
  void registry;
  void semver;
  await step("Graph", dependencyGraph({}, (g) => g.workspaces().length));
}
`,
      }),
      "workflow.ts",
    );

    const result = await run(path, { target: {}, host: "node" });

    assert.equal(result.status, "failed");
    assert.match(result.error ?? "", /dependencyGraph\(\) is not available on the Node\.js host/);
  },
);

test("node: dependencies() in a step says to run it with the CLI", HOSTS.node, async () => {
  const path = join(
    scratch({
      "workflow.ts": `
import { step } from "codemod/workflow";
import { dependencies } from "codemod/deps";
export default async function main() {
  await step("Declared", () => dependencies().declarations("solid-js").length);
}
`,
    }),
    "workflow.ts",
  );

  const result = await run(path, { target: {}, host: "node" });

  assert.equal(result.status, "failed");
  assert.match(result.error ?? "", /dependencies\(\) is not available on the Node\.js host/);
});

const CALLBACK = `
import { parse } from "codemod/ast-grep";
export default function migrate(file: any) {
  const root = parse(file).root();
  const found = root.findAll({ rule: { pattern: "var $A = $B" } });
  if (!found.length) return;
  file.write(root.commitEdits(found.map((node: any) => node.replace(node.text().replace(/^var/, "let")))));
  return { count: found.length };
}
`;

test("runCallback runs a callback file on fixtures as jssg test does", HOSTS.quickjs, async () => {
  const dir = scratch({
    "migrate.ts": CALLBACK,
    "tests/one/input.ts": "var a = 1;\n",
    "tests/one/expected.ts": "let a = 1;\n",
    "tests/tree/input/src/a.ts": "var a = 1;\nvar b = 2;\n",
    "tests/tree/input/notes.md": "var x = 1\n",
    "tests/tree/expected/src/a.ts": "let a = 1;\nlet b = 2;\n",
    "tests/tree/expected/notes.md": "var x = 1\n",
  });
  const found = fixtures(join(dir, "tests"));
  assert.equal(found.length, 2);
  for (const fixture of found) {
    const result = await runCallback(join(dir, "migrate.ts"), {
      target: fixture.input,
      language: "typescript",
    });
    assertTree(result, fixture.expected);
  }
  const result = await runCallback(join(dir, "migrate.ts"), {
    target: join(dir, "tests/tree/input"),
    language: "typescript",
  });
  assert.equal(result.status, "succeeded");
  assert.deepEqual(result.outputs, [{ file: "src/a.ts", data: { count: 2 } }]);
  assert.deepEqual(Object.keys(result.changes), ["src/a.ts"]);
});

test("runCallback resolves definitions with semantic analysis", HOSTS.quickjs, async () => {
  const dir = scratch({
    "find.ts": `
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default (file: any) => {
  const use = parse(file).root().find({ rule: { pattern: "console.log($X)" } }).getMatch("X");
  const [def] = symbols("typescript").definition.get(use) ?? [];
  return def?.node.range().start.line ?? null;
};
`,
  });
  const target = { "a.ts": "const a = 1;\nconsole.log(a);\n" };
  const file = await runCallback(join(dir, "find.ts"), { target, language: "typescript" });
  assert.deepEqual(file.outputs, [{ file: "a.ts", data: 0 }]);
});

test("runCallback answers data-flow and call-graph queries", HOSTS.quickjs, async () => {
  const dir = scratch({
    "flow.ts": `
import { parse } from "codemod/ast-grep";
import { callGraph, crawl, dataflow } from "codemod/semantic";
export default async (file: any) => {
  const root = parse(file).root();
  const arg = root.find({ rule: { pattern: "save($X)" } }).getMatch("X");
  const reached = await crawl(dataflow("typescript").sources, arg);
  const sources = [...reached.values()].filter(Boolean).map((e: any) => e.kind + ":" + e.name);
  const fn = root.find({ rule: { kind: "function_declaration" } });
  const callers = (callGraph("typescript").callers.get(fn) ?? []).map(
    (c: any) => c.node.field("name").text() + ":" + c.site.text(),
  );
  return { sources, callers };
};
`,
  });
  const target = {
    "a.ts":
      "function save(row) {}\nexport function run(input) {\n  const row = input.trim();\n  save(row);\n}\n",
  };
  const file = await runCallback(join(dir, "flow.ts"), { target, language: "typescript" });
  assert.equal(file.status, "succeeded", file.error);
  assert.deepEqual(file.outputs, [
    {
      file: "a.ts",
      data: {
        sources: ["variable:row", "call:input.trim", "reference:input", "parameter:input"],
        callers: ["run:save(row)"],
      },
    },
  ]);
});

/**
 * Every analysis of `codemod/semantic`, from a `forEachFile` callback and a
 * function step: the Node.js host answers as the CLI does. Nodes are shown
 * by file, line and text, so the two runs' targets may differ.
 */
const SEMANTIC_WORKFLOW = `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { callGraph, crawl, dataflow, entryPoints, join, lookup, symbols, types } from "codemod/semantic";

const at = (node: any) =>
  node ? node.getRoot().relativeFilename() + ":" + node.range().start.line + ":" + node.text().split("\\n")[0].slice(0, 40) : null;

export default async function main() {
  const each = await step("Each", forEachFile({ include: "src/use.ts", language: "typescript" }, async (file) => {
    const root = parse(file).root();
    const { definition, references, imports, importers } = symbols("typescript");
    const callee = root.find({ rule: { pattern: "plus($$$)" } })!.field("function")!;
    const [def] = definition.get(callee) ?? [];
    const add = def.node;
    const refs = (references.get(callee) ?? []).map((e: any) => at(e.node)).sort();
    const aliased = (references.get(root.find({ rule: { pattern: "sum($$$)" } })!.field("function")) ?? []).length;
    const imported = (imports.get(root) ?? []).map((e: any) => [at(e.node), at(e.site), e.kind, e.specifier]);
    const lib = definition.get(callee)![0].root.root();
    const importing = (importers.get(lib) ?? []).map((e: any) => [at(e.node), e.specifier]).sort();
    const { callers, callees } = callGraph("typescript");
    const run = root.find({ rule: { kind: "function_declaration", has: { field: "name", regex: "^run$" } } })!;
    const calleesOfRun = (callees.get(run) ?? []).map((e: any) => [at(e.node), at(e.site)]).sort();
    const callersOfAdd = (callers.get(add) ?? []).map((e: any) => [at(e.node), at(e.site)]).sort();
    const flow = dataflow("typescript");
    const arg = root.find({ rule: { pattern: "save($X)" } })!.getMatch("X")!;
    const back = await crawl(flow.sources, arg);
    const sources = [...back.entries()].map(([n, e]: any) => [at(n), e ? e.kind + ":" + e.name : null]);
    const input = run.field("parameters")!.find({ rule: { kind: "identifier" } })!;
    const forward = await crawl([flow.uses, flow.calls], input);
    const uses = [...forward.values()].filter(Boolean).map((e: any) => [at(e.node), at(e.from), e.kind ?? null]).sort();
    const { typeOf } = types("typescript");
    const typeOfArg = typeOf.get(arg) ?? null;
    const typeOfAdd = typeOf.get(root.find({ rule: { pattern: "sum($$$)" } })) ?? null;
    const joined = join({ from: { find: "emit($NAME)", on: "$NAME" }, to: { find: "on($NAME, $$$)", on: "$NAME" }, by: "text" });
    const emits = [...joined.entries()].map(([n, es]: any) => [at(n), es.map((e: any) => at(e.node))]);
    const mine = lookup([[callee, add, { why: "test", via: run }]]);
    const reached = await crawl([mine, callees], callee);
    const viaMine = [...reached.entries()].map(([n, e]: any) => [at(n), e ? at(e.from) : null, e?.why ?? null, at(e?.via)]);
    const again = lookup(JSON.parse(JSON.stringify(mine)));
    const roundTrip = [...again.entries()].map(([n, es]: any) => [at(n), es.map((e: any) => [at(e.node), e.why, at(e.via)])]);
    const entries = [...entryPoints("typescript").entries()].map(([n, why]: any) => [at(n), why]).sort();
    const rejected = await crawl(flow.uses, arg, { stopat: [] } as any).then(() => null, (e: any) => e.constructor.name + ": " + e.message);
    const listed = (() => { try { [...flow.uses.keys()]; return null; } catch (e: any) { return e.constructor.name + ": " + e.message; } })();
    const resolved = symbols("typescript").resolveModule(file.path, "./index");
    const specifier = symbols("typescript").specifierFor(file.path, "src/lib.ts");
    const size = joined.size;
    let each = 0;
    joined.forEach((edges: any, node: any, map: any) => { each += edges.length + (node ? 1 : 0) + (map.size === joined.size ? 1 : 0); });
    return {
      def: [at(def.node), def.kind ?? null, def.exportName ?? null, at(def.nameNode)],
      refs, aliased, imported, importing, calleesOfRun, callersOfAdd, sources, uses,
      typeOfArg, typeOfAdd, emits, viaMine, roundTrip, entries, rejected, listed,
      resolved: resolved?.replace(/.*\\/src\\//, "src/") ?? null, specifier, size, each,
    };
  }));
  const fn = await step("Function", () => {
    const root = parse({ path: "src/lib.ts", text: files.read("src/lib.ts") }, { language: "typescript" }).root();
    const add = root.find({ rule: { kind: "function_declaration" } })!;
    return (symbols("typescript").references.get(add.field("name")) ?? []).map((e: any) => at(e.node)).sort();
  });
  const py = await step("Python", forEachFile({ include: "py/app.py", language: "python" }, (file) => {
    const root = parse(file).root();
    const call = root.find({ rule: { pattern: "helper($$$)" } })!;
    const [def] = symbols("python").definition.get(call.field("function")) ?? [];
    const refs = (symbols("python").references.get(def.node) ?? []).map((e: any) => at(e.node)).sort();
    const callers = (callGraph("python").callers.get(def.node.parent()) ?? []).map((e: any) => at(e.site)).sort();
    return { def: at(def.node), refs, callers };
  }));
  return { each: each.outputs, fn, py: py.outputs };
}
`;

const SEMANTIC_TARGET = {
  "py/lib.py": "def helper(x):\n    return x + 1\n",
  "py/app.py": "from lib import helper as h2\nfrom lib import helper\n\nhelper(1)\nh2(2)\n",
  "src/lib.ts":
    "export function add(a: number, b: number) {\n  return a + b;\n}\nexport function save(row: string) {\n  console.log(row);\n}\n",
  "src/index.ts": 'export { add as plus } from "./lib";\nexport { save } from "./lib";\n',
  "src/use.ts": `import { plus, save } from "./index";
import { add as sum } from "./lib";
export function run(input: string) {
  const row = input.trim();
  save(row);
  return plus(1, sum(2, 3));
}
export function emit(name: string) {}
export function on(name: string, f: () => void) {}
emit("ready");
on("ready", () => {});
`,
};

test(
  "semantic analyses answer the same on the Node.js host as on the CLI",
  addonFound && binary ? {} : { skip: "needs the CLI and the addon" },
  async () => {
    const path = join(scratch({ "workflow.ts": SEMANTIC_WORKFLOW }), "workflow.ts");
    const results = {};
    // Importing `types` needs the TypeScript 7 checker (CODEMOD_TS_API, set in
    // CI): without one, both hosts fail the same way.
    const checker = Boolean(process.env.CODEMOD_TS_API) && process.env.CODEMOD_TS_API !== "off";
    for (const host of ["quickjs", "node"]) {
      const result = await run(path, { target: SEMANTIC_TARGET, host });
      if (checker) assert.equal(result.status, "succeeded", `${host}: ${result.error}`);
      results[host] =
        result.status === "succeeded"
          ? result.output
          : // The file's error; the hosts word the step's failure around it differently.
            { error: (result.error ?? "").replace(/^.*first error: /, "") };
    }
    assert.deepEqual(results.node, results.quickjs);
    if (process.env.CODEMOD_SHOW_SEMANTIC) console.log(JSON.stringify(results.node, null, 1));
    if (!checker) {
      assert.match(results.node.error ?? "", /no TypeScript 7 checker/);
      return;
    }
    const [each] = results.node.each;
    // Through the re-export and the alias, to the declaration and its uses.
    assert.deepEqual(each.def.slice(0, 1), ["src/lib.ts:0:add"]);
    assert.ok(each.refs.includes("src/use.ts:5:plus"), each.refs.join(", "));
    assert.ok(each.refs.includes("src/use.ts:5:sum"), each.refs.join(", "));
    assert.ok(each.aliased > 0);
    assert.ok(each.callersOfAdd.length > 0);
    assert.ok(each.calleesOfRun.length > 0);
    assert.ok(each.sources.length > 1);
    assert.ok(each.uses.length > 0);
    assert.deepEqual(each.emits, [
      ['src/use.ts:9:emit("ready")', ['src/use.ts:10:on("ready", () => {})']],
    ]);
    assert.match(
      each.rejected ?? "",
      /^TypeError: crawl\(\.\.\., options\): unknown option `stopat`/,
    );
    assert.match(each.listed ?? "", /^TypeError: uses\.keys\(\): a built-in lookup/);
    assert.equal(each.typeOfArg, "string");
    assert.equal(each.typeOfAdd, "number");
    assert.ok(results.node.fn.length > 0);
    assert.equal(results.node.py[0].def, "py/lib.py:0:helper");
    assert.deepEqual(results.node.py[0].callers, ["py/app.py:3:helper(1)", "py/app.py:4:h2(2)"]);
  },
);

test(
  "semantic lookups reject edited source even when a node key still matches",
  { skip: HOSTS.node.skip || HOSTS.quickjs.skip },
  async () => {
    const dir = scratch({
      "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const result = await step("Find", forEachFile({ include: "a.ts", language: "typescript" }, (file) => {
    const original = parse(file).root();
    const from = (root: typeof original) =>
      root.find({ rule: { kind: "call_expression" } })!.field("function")!;
    const changed = parse({ ...file, text: file.text.replace("foo();", "bar();") }).root();
    const otherEdit = parse({ ...file, text: file.text.replace("function foo", "function bar") }).root();
    const { definition } = symbols("typescript");
    const query = (node: ReturnType<typeof from>) => {
      try {
        return definition.get(node)?.[0]?.node.text() ?? null;
      } catch (error) {
        return (error as Error).message;
      }
    };
    return {
      sameKey: from(original).key() === from(changed).key(),
      original: query(from(original)),
      changed: query(from(changed)),
      otherEdit: query(from(otherEdit)),
      originalAgain: query(from(original)),
    };
  }));
  return result.outputs[0];
}
`,
    });
    const outputs = {};
    for (const host of ["quickjs", "node"]) {
      const result = await run(join(dir, "workflow.ts"), {
        target: { "a.ts": "function foo() {}\nfoo();\n" },
        host,
      });
      assert.equal(result.status, "succeeded", `${host}: ${result.error}`);
      outputs[host] = result.output;
    }
    assert.equal(outputs.quickjs.sameKey, true);
    assert.equal(outputs.quickjs.original, "foo");
    assert.match(outputs.quickjs.changed, /a\.ts changed in this step/);
    assert.match(outputs.quickjs.otherEdit, /a\.ts changed in this step/);
    assert.deepEqual(outputs.node, outputs.quickjs);
  },
);

test(
  "semantic lookups take nodes parsed from text, on both hosts",
  { skip: HOSTS.node.skip || HOSTS.quickjs.skip },
  async () => {
    const dir = scratch({
      "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { lookup } from "codemod/semantic";
export default async function main() {
  const result = await step("Find", forEachFile({ include: "a.ts" }, () => {
    const root = parse("typescript", "f(); g();").root();
    const f = root.find("f()");
    const g = root.find("g()");
    const py = parse("python", "f()\\ng()\\n").root();
    const pf = py.find("f()");
    const pg = py.find("g()");
    return [
      lookup([[f, g]]).get(f).map((e: any) => e.node.text()),
      lookup([[pf, pg]]).get(pf).map((e: any) => e.node.text()),
    ];
  }));
  return result.outputs;
}
`,
    });
    const outputs = {};
    for (const host of ["quickjs", "node"]) {
      const result = await run(join(dir, "workflow.ts"), {
        target: { "a.ts": "export function main() {}\n" },
        host,
      });
      assert.equal(result.status, "succeeded", `${host}: ${result.error}`);
      outputs[host] = result.output;
    }
    assert.deepEqual(outputs.node, outputs.quickjs);
    assert.deepEqual(outputs.node, [[["g()"], ["g()"]]]);
  },
);

for (const [other, text, expected] of [
  [
    "python",
    "f()\ng()\n",
    { typescript: ["call_expression", "call_expression", null], python: ["call", "call", null] },
  ],
  [
    "tsx",
    "f()\ng()\nconst element = <Tag>text;\n",
    {
      typescript: ["call_expression", "call_expression", "type_assertion"],
      tsx: ["call_expression", "call_expression", "jsx_opening_element"],
    },
  ],
]) {
  for (const named of [false, true]) {
    for (const host of ["quickjs", "node"]) {
      test(
        `semantic roots keep the grammar of ${named ? "named" : "anonymous"} TypeScript and ${other} parses on ${host}`,
        HOSTS[host],
        async () => {
          const dir = scratch({
            "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { lookup } from "codemod/semantic";
export default async function main() {
  const results = [];
  for (const order of [${JSON.stringify(["typescript", other])}, ${JSON.stringify([other, "typescript"])}]) {
    const result = await step(order.join(" then "), forEachFile("a.ts", (file) => {
      const [first, second] = order.map(language => {
        const root = parse(${named ? "file" : "file.text"}, { language }).root();
        return { f: root.find("f")!, g: root.find("g")! };
      });
      const describe = (node: any, whole: any) => {
        const kinds = (n: any): string[] => [n.kind(), ...n.children().flatMap(kinds)];
        return [
          node?.parent()?.kind() ?? null,
          whole?.kind() ?? null,
          node ? kinds(node.getRoot().root()).find(k => k === "type_assertion" || k === "jsx_opening_element") ?? null : null,
        ];
      };
      // First return each root in its own answer, then put both roots in one answer.
      const separate = [first, second].map(({ f, g }) => {
        const [edge] = lookup([[f, g, { whole: g.parent() }]]).get(f)!;
        return describe(edge.node, edge.whole);
      });
      const [edge] = lookup([[first.f, first.g, { other: second.g, whole: first.g.parent(), otherWhole: second.g.parent() }]]).get(first.f)!;
      return { separate, together: [describe(edge.node, edge.whole), describe(edge.other, edge.otherWhole)] };
    }));
    results.push(result.outputs[0]);
  }
  return results;
}
`,
          });
          const result = await run(join(dir, "workflow.ts"), { target: { "a.ts": text }, host });
          assert.equal(result.status, "succeeded", result.error);
          assert.deepEqual(
            result.output,
            [
              ["typescript", other],
              [other, "typescript"],
            ].map((order) => {
              const trees = order.map((language) => expected[language]);
              return { separate: trees, together: trees };
            }),
          );
        },
      );
    }
  }
}

test(
  "semantic answers parse the same file, language and text only once on Node.js",
  HOSTS.node,
  async () => {
    const text = "f()\ng()\n";
    const dir = scratch({
      "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { lookup } from "codemod/semantic";
export default async function main() {
  const result = await step("Find", forEachFile("a.ts", (file) => {
    const root = parse(file).root();
    const f = root.find("f")!;
    const edges = lookup([[f, root.find("g")!]]);
    // The addon allocates one source ID per parse, shared by all of its nodes.
    const inputId = (f as any)._semanticSourceId();
    const answers = Array.from({ length: 3 }, () => {
      const { node } = edges.get(f)![0];
      return [node.text(), (node as any)._semanticSourceId() - inputId];
    });
    return { answers, nextParse: (parse(file).root() as any)._semanticSourceId() - inputId };
  }));
  return result.outputs[0];
}
`,
    });
    const result = await run(join(dir, "workflow.ts"), { target: { "a.ts": text }, host: "node" });
    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, {
      answers: [
        ["g", 1],
        ["g", 1],
        ["g", 1],
      ],
      nextParse: 2,
    });
  },
);

/**
 * Callbacks imported from their files, each asking `symbols` before anything
 * else. `typed.ts` reaches `types` only through a helper that imports it
 * under another name; `first.ts` asks `types` first; `plain.ts` never does.
 */
const IMPORTED_SEMANTIC = {
  "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import typed from "./typed.ts";
import first from "./first.ts";
import plain from "./plain.ts";
export default async function main({ params }: { params: { only?: string } }) {
  const each = { include: "a.ts", language: "typescript" };
  const out: Record<string, unknown> = {};
  if (!params.only || params.only === "plain") out.plain = (await step("Plain", forEachFile(each, plain))).outputs[0];
  if (!params.only || params.only === "typed") out.typed = (await step("Typed", forEachFile(each, typed))).outputs[0];
  if (!params.only || params.only === "first") out.first = (await step("First", forEachFile(each, first))).outputs[0];
  return out;
}
`,
  "use.ts": `
import { parse } from "codemod/ast-grep";
export const use = (file: any) =>
  parse(file).root().find({ rule: { pattern: "console.log($X)" } })!.getMatch("X")!;
`,
  "helper.ts": `
import { types as checked } from "codemod/semantic";
export const typeOf = (node: any) => checked("typescript").typeOf.get(node) ?? null;
`,
  "typed.ts": `
import { symbols } from "codemod/semantic";
import { use } from "./use.ts";
import { typeOf } from "./helper.ts";
export default (file: any) => {
  const { definition } = symbols("typescript");
  const name = definition.get(use(file))?.[0]?.nameNode.text();
  return [name, typeOf(use(file)), definition.get(use(file))?.[0]?.nameNode.text()];
};
`,
  "first.ts": `
import * as semantic from "codemod/semantic";
import { use } from "./use.ts";
export default (file: any) => {
  const type = semantic.types("typescript").typeOf.get(use(file)) ?? null;
  const name = semantic.symbols("typescript").definition.get(use(file))?.[0]?.nameNode.text();
  return [name, type, name];
};
`,
  "plain.ts": `
import { symbols } from "codemod/semantic";
import { use } from "./use.ts";
export default (file: any) => symbols("typescript").definition.get(use(file))?.[0]?.nameNode.text();
`,
};

/** Run `IMPORTED_SEMANTIC` on both hosts with `CODEMOD_TS_API` as given (`undefined`: as it is). */
async function importedSemantic(checker, params = {}) {
  const dir = scratch(IMPORTED_SEMANTIC);
  const before = process.env.CODEMOD_TS_API;
  if (checker !== undefined) process.env.CODEMOD_TS_API = checker;
  const results = {};
  try {
    for (const host of ["quickjs", "node"]) {
      results[host] = await run(join(dir, "workflow.ts"), {
        target: { "a.ts": 'const a: string = "hi";\nconsole.log(a);\n' },
        params,
        host,
      });
    }
  } finally {
    if (before === undefined) delete process.env.CODEMOD_TS_API;
    else process.env.CODEMOD_TS_API = before;
  }
  return results;
}

test(
  "an imported callback gets the checker when a file it imports uses types, whatever it asks first",
  { skip: HOSTS.node.skip || HOSTS.quickjs.skip },
  async (t) => {
    await t.test("with types off, typeOf answers nothing on both hosts", async () => {
      const { quickjs, node } = await importedSemantic("off");
      assert.equal(quickjs.status, "succeeded", `quickjs: ${quickjs.error}`);
      assert.equal(node.status, "succeeded", `node: ${node.error}`);
      assert.deepEqual(quickjs.output, {
        plain: "a",
        typed: ["a", null, "a"],
        first: ["a", null, "a"],
      });
      assert.deepEqual(node.output, quickjs.output);
    });

    await t.test("with no checker to find, the steps that need one say so", async () => {
      const missing = join(tmpdir(), "codemod-testing-no-such-tsc");
      for (const only of ["typed", "first"]) {
        const { quickjs, node } = await importedSemantic(missing, { only });
        for (const [host, result] of Object.entries({ quickjs, node })) {
          assert.equal(result.status, "failed", `${host}, ${only}`);
          assert.match(result.error ?? "", /no TypeScript 7 checker/, `${host}, ${only}`);
        }
      }
      // A step whose files never import `types` does not look for one.
      const { quickjs, node } = await importedSemantic(missing, { only: "plain" });
      assert.equal(quickjs.status, "succeeded", `quickjs: ${quickjs.error}`);
      assert.deepEqual(quickjs.output, { plain: "a" });
      assert.equal(node.status, "succeeded", `node: ${node.error}`);
      assert.deepEqual(node.output, quickjs.output);
    });

    const real = process.env.CODEMOD_TS_API;
    await t.test(
      "with a checker, the type is the same on both hosts",
      { skip: real && real !== "off" ? false : "needs CODEMOD_TS_API" },
      async () => {
        // The checker, noting each time it is started.
        const dir = mkdtempSync(join(tmpdir(), "codemod-testing-tsc-"));
        const started = join(dir, "started");
        const noting = join(dir, "tsc");
        writeFileSync(
          noting,
          `#!/bin/sh\necho started >> ${JSON.stringify(started)}\nexec ${JSON.stringify(real)} "$@"\n`,
          { mode: 0o755 },
        );
        const starts = () => (existsSync(started) ? readFileSync(started, "utf8") : "");

        const plain = await importedSemantic(noting, { only: "plain" });
        assert.deepEqual(plain.quickjs.output, { plain: "a" }, plain.quickjs.error);
        assert.deepEqual(plain.node.output, { plain: "a" }, plain.node.error);
        assert.equal(starts(), "", "a step that does not use types started the checker");

        const { quickjs, node } = await importedSemantic(noting);
        assert.equal(quickjs.status, "succeeded", `quickjs: ${quickjs.error}`);
        assert.equal(node.status, "succeeded", `node: ${node.error}`);
        assert.deepEqual(quickjs.output, {
          plain: "a",
          typed: ["a", "string", "a"],
          first: ["a", "string", "a"],
        });
        assert.deepEqual(node.output, quickjs.output);
        assert.notEqual(starts(), "");
      },
    );
  },
);

/**
 * Callbacks written inline that ask `symbols` first and reach `types` only
 * through a file they import, under another name: a `forEachFile` callback
 * and (with `fn`) a function step. "Plain" imports nothing that uses `types`.
 */
const INLINE_SEMANTIC = {
  "workflow.ts": `
import { step, forEachFile, approval } from "codemod/workflow";
import { parse, parseFile } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
import { typeOf } from "./helper.ts";
export default async function main({ params }: { params: { only?: string; fn?: boolean; pause?: boolean } }) {
  const each = { include: "a.ts", language: "typescript" };
  const out: Record<string, unknown> = {};
  if (params.only !== "typed") {
    out.plain = (await step("Plain", forEachFile(each, (file: any) => {
      const use = parse(file).root().find({ rule: { pattern: "console.log($X)" } })!.getMatch("X")!;
      return symbols("typescript").definition.get(use)?.[0]?.nameNode.text();
    }))).outputs[0];
  }
  if (params.only !== "plain") {
    out.typed = (await step("Typed", forEachFile(each, (file: any) => {
      const use = parse(file).root().find({ rule: { pattern: "console.log($X)" } })!.getMatch("X")!;
      const { definition } = symbols("typescript");
      const name = definition.get(use)?.[0]?.nameNode.text();
      return [name, typeOf(use), definition.get(use)?.[0]?.nameNode.text()];
    }))).outputs[0];
  }
  // The CLI answers only for roots from parse(file): this one is for Node.js.
  if (params.fn) {
    out.fn = await step("Fn", async () => {
      const use = parseFile("typescript", "a.ts").root().find({ rule: { pattern: "console.log($X)" } })!.getMatch("X")!;
      const name = symbols("typescript").definition.get(use)?.[0]?.nameNode.text();
      return [name, typeOf(use)];
    });
  }
  if (params.pause) await step("Go", approval("go on?"));
  return out;
}
`,
  "helper.ts": `
import { types as checked } from "codemod/semantic";
export const typeOf = (node: any) => checked("typescript").typeOf.get(node) ?? null;
`,
};

test(
  "an inline callback gets the checker when a file it imports uses types, and is the same step",
  { skip: HOSTS.node.skip || HOSTS.quickjs.skip },
  async (t) => {
    const target = { "a.ts": 'const a: string = "hi";\nconsole.log(a);\n' };
    const onBoth = async (checker, params) => {
      const path = join(scratch(INLINE_SEMANTIC), "workflow.ts");
      const before = process.env.CODEMOD_TS_API;
      process.env.CODEMOD_TS_API = checker;
      try {
        return {
          quickjs: await run(path, { target, params, host: "quickjs" }),
          node: await run(path, { target, params, host: "node" }),
        };
      } finally {
        if (before === undefined) delete process.env.CODEMOD_TS_API;
        else process.env.CODEMOD_TS_API = before;
      }
    };
    const missing = join(tmpdir(), "codemod-testing-no-such-tsc");

    await t.test("with no checker to find, the steps that need one say so", async () => {
      const typed = await onBoth(missing, { only: "typed" });
      for (const [host, result] of Object.entries(typed)) {
        assert.equal(result.status, "failed", host);
        assert.match(result.error ?? "", /no TypeScript 7 checker/, host);
      }
      // A step whose files never import `types` does not look for one.
      const plain = await onBoth(missing, { only: "plain" });
      assert.equal(plain.quickjs.status, "succeeded", `quickjs: ${plain.quickjs.error}`);
      assert.equal(plain.node.status, "succeeded", `node: ${plain.node.error}`);
      assert.deepEqual(plain.quickjs.output, { plain: "a" });
      assert.deepEqual(plain.node.output, plain.quickjs.output);
    });

    const real = process.env.CODEMOD_TS_API;
    await t.test(
      "with a checker, the type is the same on both hosts",
      { skip: real && real !== "off" ? false : "needs CODEMOD_TS_API" },
      async () => {
        const { quickjs, node } = await onBoth(real, {});
        assert.equal(quickjs.status, "succeeded", `quickjs: ${quickjs.error}`);
        assert.equal(node.status, "succeeded", `node: ${node.error}`);
        assert.deepEqual(quickjs.output, { plain: "a", typed: ["a", "string", "a"] });
        assert.deepEqual(node.output, quickjs.output);
        const path = join(scratch(INLINE_SEMANTIC), "workflow.ts");
        const step = await run(path, { target, params: { only: "typed", fn: true }, host: "node" });
        assert.equal(step.status, "succeeded", step.error);
        assert.deepEqual(step.output.fn, ["a", "string"]);
      },
    );

    await t.test("a marked callback's step is replayed on resume, not run again", async () => {
      const { runWorkflow: runOnHost } = await import("../runtime/host.mjs");
      const path = join(scratch(INLINE_SEMANTIC), "workflow.ts");
      const dir = scratch({ "a.ts": target["a.ts"] });
      const store = process.env.CODEMOD_RUN_STORE_DIR;
      const checker = process.env.CODEMOD_TS_API;
      process.env.CODEMOD_RUN_STORE_DIR = mkdtempSync(join(tmpdir(), "codemod-testing-store-"));
      try {
        // Types off, so the steps answer; then no checker to find, where
        // running them again would fail.
        process.env.CODEMOD_TS_API = "off";
        const options = { target: dir, params: { pause: true, fn: true }, store: "local" };
        const first = await runOnHost(path, { ...options, approve: false });
        assert.equal(first.status, "awaiting-approval", first.error ?? undefined);
        process.env.CODEMOD_TS_API = missing;
        const second = await runOnHost(path, { ...options, resume: first.runId });
        assert.equal(second.status, "succeeded", second.error ?? undefined);
        assert.deepEqual(second.output, { plain: "a", typed: ["a", null, "a"], fn: ["a", null] });
        // The id the host gives a function is of its text, as written.
        const { callbackId } = await import("../runtime/workflow.mjs");
        const { __typedCallback } = await import("../runtime/workflow.mjs");
        const fn = (file) => file.path;
        const id = callbackId(fn);
        assert.equal(__typedCallback(fn), fn);
        assert.equal(callbackId(fn), id);
      } finally {
        if (store === undefined) delete process.env.CODEMOD_RUN_STORE_DIR;
        else process.env.CODEMOD_RUN_STORE_DIR = store;
        if (checker === undefined) delete process.env.CODEMOD_TS_API;
        else process.env.CODEMOD_TS_API = checker;
      }
    });
  },
);

test(
  "a workflow whose callback module uses codemod/semantic passes its test by default",
  { skip: HOSTS.node.skip || HOSTS.quickjs.skip },
  async () => {
    const dir = scratch({
      "src/scripts/find.ts": `
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default (file: any) => {
  const use = parse(file).root().find({ rule: { pattern: "console.log($X)" } })!.getMatch("X")!;
  const [def] = symbols("typescript").definition.get(use) ?? [];
  return def?.node.range().start.line ?? null;
};
`,
      "src/workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import find from "./scripts/find.ts";
export default async function main() {
  const result = await step("Find", forEachFile({ include: "**/*.ts", language: "typescript" }, find));
  return result.outputs;
}
`,
    });

    // As codemod init's tests/workflow.test.ts calls it: no host, so Node.js.
    const result = await run(join(dir, "src/workflow.ts"), {
      target: { "a.ts": "const a = 1;\nconsole.log(a);\n" },
    });

    assert.equal(result.status, "succeeded", result.error);
    assert.deepEqual(result.output, [0]);
  },
);

// The Node.js host keeps mocks, breakpoints and coverage working, so only a
// workflow that loads the dependency APIs moves to the CLI by default.
for (const [what, line, host] of [
  ["a comment", `// import { dependencies } from "codemod/deps"`, "node"],
  ["a block comment", `/*\nimport { dependencies } from "codemod/deps";\n*/`, "node"],
  ["a string", 'const example = `import { x } from "codemod/deps"`; void example;', "node"],
  ["import type", `import type { DependencyGraph } from "codemod/deps";`, "node"],
  ["only type names", `import { type DependencyGraph } from "codemod/deps";`, "node"],
  ["a module imported for its types", `import type { Graph } from "./helper.ts";`, "node"],
  ["an import", `import { semver } from "codemod/deps"; void semver;`, "quickjs"],
  [
    "a mixed import",
    `import { type DependencyGraph, semver } from "codemod/deps"; void semver;`,
    "quickjs",
  ],
  ["a local module", `import { helper } from "./helper.ts"; void helper;`, "quickjs"],
]) {
  test(
    `codemod/deps in ${what} runs a workflow on ${host} by default`,
    { skip: HOSTS.node.skip || HOSTS.quickjs.skip },
    async () => {
      const dir = scratch({
        "helper.ts": `
import { semver } from "codemod/deps";
export type Graph = { size: number };
export const helper = semver;
`,
        "workflow.ts": `
${line}
import { step } from "codemod/workflow";
export default async function main() {
  return await step("Host", () => (globalThis as any).testProcess ?? "quickjs");
}
`,
      });
      globalThis.testProcess = "node";
      try {
        const result = await run(join(dir, "workflow.ts"), { target: {} });
        assert.equal(result.status, "succeeded", result.error);
        assert.equal(result.output, host);
      } finally {
        delete globalThis.testProcess;
      }
    },
  );
}

test("runCallback fails the run when the callback fails on a file", HOSTS.quickjs, async () => {
  const dir = scratch({
    "boom.ts": `export default (file: any) => { if (file.path === "b.ts") throw new Error("boom"); file.write("ok\\n"); };`,
  });
  const result = await runCallback(join(dir, "boom.ts"), {
    target: { "a.ts": "a\n", "b.ts": "b\n" },
    language: "typescript",
  });
  assert.equal(result.status, "failed");
  assert.equal(result.ok, false);
  assert.match(result.error ?? "", /b\.ts: .*boom/);
  assert.deepEqual(
    result.failures.map((failure) => failure.path),
    ["b.ts"],
  );
  assert.equal(result.files["a.ts"], "ok\n");
  assert.throws(() => assertTree(result, {}), /the run failed/);
});

test("runCallback applies renames and deletes to the copy", HOSTS.quickjs, async () => {
  const dir = scratch({
    "move.ts": `
export default (file: any) => {
  if (file.path === "old.ts") file.rename("lib/new.ts");
  if (file.path === "gone.ts") file.delete();
};
`,
  });
  const result = await runCallback(join(dir, "move.ts"), {
    target: { "old.ts": "a\n", "gone.ts": "b\n", "kept.ts": "c\n" },
    language: "typescript",
  });
  assert.equal(result.status, "succeeded", result.error);
  assert.deepEqual(result.files, { "kept.ts": "c\n", "lib/new.ts": "a\n" });
});

test("runCallback rejects a callback file that is not there", HOSTS.quickjs, async () => {
  const dir = scratch({});
  await assert.rejects(
    runCallback(join(dir, "missing.ts"), { target: { "a.ts": "a\n" }, language: "typescript" }),
    /no callback file/,
  );
});

test("runCallback needs a target and a language", async () => {
  await assert.rejects(runCallback("migrate.ts", { target: {} }), /language is required/);
  await assert.rejects(runCallback("migrate.ts", {}), /target is required/);
});

test("node: workers stay within the reducer's window", HOSTS.node, async () => {
  const path = join(
    scratch({
      "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  // On Node.js, callbacks and the reducer share globalThis.
  const { gap } = await step("Fold", forEachFile("*.txt", () => {
    const shared = globalThis as { started?: number };
    shared.started = (shared.started ?? 0) + 1;
    return 1;
  }, async (acc: { folded: number; gap: number }) => {
    await Promise.resolve();
    const started = (globalThis as { started?: number }).started ?? 0;
    return { folded: acc.folded + 1, gap: Math.max(acc.gap, started - acc.folded - 1) };
  }, { folded: 0, gap: 0 })).then((result) => result.reduced);
  return gap;
}
`,
    }),
    "workflow.ts",
  );
  const target = Object.fromEntries(
    Array.from({ length: 1400 }, (_, i) => [`f${String(i).padStart(4, "0")}.txt`, "x\n"]),
  );
  const result = await run(path, { target, host: "node" });
  assert.equal(result.status, "succeeded", result.error);
  assert.ok(result.output <= 1025, `workers got ${result.output} files ahead`);
});

// ------------------------------------------------------ pure callbacks ---

// What the CLI refuses workflow code, Node.js refuses too, so a test cannot
// pass here and fail with the CLI.

test("node: fetch in a function step fails the step, pointing at http()", HOSTS.node, async () => {
  const path = join(
    scratch({
      "workflow.ts": `
import { step } from "codemod/workflow";
export default async function main() {
  // Through a computed name: the build refuses \`fetch\` written out.
  const name = ["fe", "tch"].join("");
  await step("Fetch", async () => (await (globalThis as any)[name]("http://127.0.0.1:9/")).status);
}
`,
    }),
    "workflow.ts",
  );
  const result = await run(path, { target: {}, host: "node" });
  assert.equal(result.status, "failed");
  assert.match(result.error, /fetch is not available in workflow callbacks/);
  assert.match(result.error, /http\(url, options\)/);
  // Outside a run, the test itself still has it.
  assert.equal(typeof fetch, "function");
});

test(
  "node: child_process and dynamic fs imports in a forEachFile callback fail the file",
  HOSTS.node,
  async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { execSync } from "node:child_process";
import { files } from "codemod/files";
export default async function main() {
  return await step("Files", forEachFile("*.ts", async (file) => {
    files.read(file.path);
    if (file.path === "exec.ts") execSync("echo hi");
    if (file.path === "write.ts") await import("node:fs");
    file.write("changed\\n");
  }));
}
`,
      }),
      "workflow.ts",
    );
    const result = await run(path, {
      target: { "exec.ts": "a\n", "write.ts": "b\n", "ok.ts": "c\n" },
      host: "node",
    });
    assert.equal(result.status, "succeeded", result.error);
    const { failures } = result.step("Files").result;
    assert.equal(failures.length, 2, JSON.stringify(failures));
    assert.match(
      failures[0].error,
      /child_process\.execSync is not available in workflow callbacks/,
    );
    assert.match(failures[0].error, /shell\("command"\)/);
    assert.match(failures[1].error, /codemod\/files/);
    assert.deepEqual(result.files, { "exec.ts": "a\n", "write.ts": "b\n", "ok.ts": "changed\n" });
  },
);

// The built-in modules the CLI's isolates lack fail in callbacks on both
// hosts, so a workflow that passes here also runs with the CLI.
for (const host of Object.keys(HOSTS)) {
  test(`${host}: callbacks import only the built-in modules the CLI has`, HOSTS[host], async () => {
    // Imported outside the run first: a cached module still fails inside it.
    await import("node:https");
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
const NAMES = ["node:https", "node:net", "dns", "node:worker_threads", "node:stream", "node:crypto", "node:path", "os"];
async function tryImport(name: string) {
  try {
    await import(name);
    return "ok";
  } catch (error) {
    return String((error as Error).message ?? error);
  }
}
export default async function main() {
  const inStep = await step("Step", async () => {
    const out: Record<string, string> = {};
    for (const name of NAMES) out[name] = await tryImport(name);
    return out;
  });
  const inCallback = await step("Files", forEachFile("*.ts", () => tryImport("node:http")));
  return { inStep, inCallback: inCallback.outputs };
}
`,
      }),
      "workflow.ts",
    );
    const result = await run(path, { target: { "a.ts": "a\n" }, host });
    assert.equal(result.status, "succeeded", result.error ?? undefined);
    const { inStep, inCallback } = result.output;
    for (const name of ["node:crypto", "node:path", "os"]) assert.equal(inStep[name], "ok", name);
    for (const name of ["node:https", "node:net", "dns", "node:worker_threads", "node:stream"]) {
      assert.notEqual(inStep[name], "ok", name);
      if (host === "node") assert.match(inStep[name], /is not available to workflow code/, name);
    }
    assert.notEqual(inCallback[0], "ok");
    if (host === "node") {
      assert.match(inStep["node:https"], /http\(url, options\)/);
      assert.match(inCallback[0], /'node:http' is not available to workflow code/);
    }
  });

  test(`${host}: files are in path order a directory at a time`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  const folded = await step("Fold", forEachFile("**/*.txt", (file) => {
    if (file.text.startsWith("fail")) throw new Error("no");
    return file.path;
  }, (acc: string[], path: string) => [...acc, path], []));
  return { reduced: folded.reduced, failures: folded.failures.map((f: { path: string }) => f.path) };
}
`,
      }),
      "workflow.ts",
    );
    const target = {
      "a/x.txt": "1",
      "a-b/x.txt": "2",
      "a/y.txt": "fail",
      "a-b/y.txt": "fail",
    };
    for (const dryRun of [false, true]) {
      const result = await run(path, { target, host, dryRun });
      assert.equal(result.step("Fold").status, "partial", result.error ?? undefined);
      assert.deepEqual(result.output, {
        reduced: ["a/x.txt", "a-b/x.txt"],
        failures: ["a/y.txt", "a-b/y.txt"],
      });
    }
  });

  test(`${host}: a workflow importing node:https fails before it runs`, HOSTS[host], async () => {
    const path = join(
      scratch({
        "workflow.ts": `
import { step } from "codemod/workflow";
import { get } from "node:https";
export default async function main() {
  return step("Get", () => typeof get);
}
`,
      }),
      "workflow.ts",
    );
    await assert.rejects(
      run(path, { target: {}, host }),
      /'node:https' is not available to workflow code/,
    );
  });
}

test("node: callbacks get an empty environment but keep cwd and argv", HOSTS.node, async () => {
  const path = join(
    scratch({
      "workflow.ts": `
import { step } from "codemod/workflow";
export default async function main() {
  const host = await step("Read", () => ({
    path: typeof process.env.PATH,
    hasPath: "PATH" in process.env,
    keys: Object.keys(process.env),
    cwd: process.cwd(),
    argv: process.argv,
  }));
  await step("Write", () => { process.env.CODEMOD_GUARD_TEST = "x"; });
  return host;
}
`,
    }),
    "workflow.ts",
  );
  const result = await run(path, { target: {}, host: "node" });
  assert.equal(result.status, "failed");
  assert.deepEqual(result.step("Read").result, {
    path: "undefined",
    hasPath: false,
    keys: [],
    cwd: process.cwd(),
    argv: process.argv,
  });
  assert.match(result.error, /process\.env cannot be changed in workflow callbacks/);
  assert.equal(process.env.CODEMOD_GUARD_TEST, undefined);
  // Outside a run it changes as ever.
  process.env.CODEMOD_GUARD_TEST = "y";
  assert.equal(process.env.CODEMOD_GUARD_TEST, "y");
  delete process.env.CODEMOD_GUARD_TEST;
});

test("node: timers fail in the body and in callbacks", HOSTS.node, async () => {
  const inBody = join(
    scratch({
      "workflow.ts": `
export default async function main() {
  // Through a computed name: the build refuses \`setTimeout\` written out.
  const wait = (globalThis as any)[["set", "Timeout"].join("")];
  await new Promise((done) => wait(done, 1));
}
`,
    }),
    "workflow.ts",
  );
  const body = await run(inBody, { target: {}, host: "node" });
  assert.equal(body.status, "failed");
  assert.match(body.error, /setTimeout is not available in the workflow body/);
  assert.match(body.error, /sleep\(/);

  const inCallback = join(
    scratch({
      "workflow.ts": `
import { step } from "codemod/workflow";
export default async function main() {
  const name = ["set", "Immediate"].join("");
  await step("Wait", () => new Promise((done) => (globalThis as any)[name](done)));
}
`,
    }),
    "workflow.ts",
  );
  const callback = await run(inCallback, { target: {}, host: "node" });
  assert.equal(callback.status, "failed");
  assert.match(callback.error, /setImmediate is not available in workflow callbacks/);
});

/** A local HTTP server answering JSON, counting its requests. */
async function countingServer() {
  const { createServer } = await import("node:http");
  const server = createServer((request, response) => {
    server.hits++;
    response.setHeader("content-type", "application/json");
    response.end(JSON.stringify({ hit: server.hits, method: request.method }));
  });
  server.hits = 0;
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  return { server, url: `http://127.0.0.1:${server.address().port}/data` };
}

test("node: console.log is marked stdout, console.warn is not", HOSTS.node, async () => {
  const { runWorkflow: runOnHost } = await import("../runtime/host.mjs");
  const path = join(
    scratch({
      "workflow.ts": `
import { step } from "codemod/workflow";
export default async function main() {
  console.log("body log");
  console.warn("body warn");
  await step("Say", () => { console.info("step info"); console.error("step error"); });
}
`,
    }),
    "workflow.ts",
  );
  const report = await runOnHost(path, {
    target: scratch({ "a.ts": "a\n" }),
    store: "memory",
    captureConsole: true,
  });
  assert.equal(report.status, "succeeded", report.error ?? undefined);
  const lines = Object.fromEntries(
    report.events
      .filter((e) => e.event === "run_log" || e.event === "step_log")
      .map((e) => [e.line, e.stdout === true]),
  );
  assert.deepEqual(lines, {
    "body log": true,
    "body warn": false,
    "step info": true,
    "step error": false,
  });
});

test(
  "node: http() is recorded and not sent again on resume; the body's clock and random numbers replay",
  HOSTS.node,
  async () => {
    const { runWorkflow: runOnHost } = await import("../runtime/host.mjs");
    const { server, url } = await countingServer();
    const before = process.env.CODEMOD_RUN_STORE_DIR;
    process.env.CODEMOD_RUN_STORE_DIR = mkdtempSync(join(tmpdir(), "codemod-store-"));
    try {
      const path = join(
        scratch({
          "workflow.ts": `
import { step, http, approval } from "codemod/workflow";
export default async function main({ params }: { params: { url: string } }) {
  const start = Date.now();
  const random = Math.random();
  const uuid = crypto.randomUUID();
  const fetched = await step("Fetch", http(params.url));
  const after = Date.now();
  // Real time in a callback.
  const real = await step("Now", () => Date.now());
  console.log(JSON.stringify({ start, random, uuid, after }));
  await step("Go", approval("go on?"));
  return { start, after, real, fetched };
}
`,
        }),
        "workflow.ts",
      );
      const target = scratch({ "a.ts": "a\n" });
      const options = { target, params: { url }, store: "local", captureConsole: true };
      const seen = (report) =>
        report.events.filter((e) => e.event === "run_log").map((e) => JSON.parse(e.line));
      const started = Date.now();

      // Not approved as a whole, so the run stops at "Go"; its request is.
      const first = await runOnHost(path, { ...options, approve: false, approved: ["http:0"] });
      assert.equal(first.status, "awaiting-approval", first.error ?? undefined);
      assert.equal(server.hits, 1);
      const fetched = first.steps.find((s) => s.label === "Fetch");
      assert.equal(fetched.result.status, 200);
      assert.deepEqual(fetched.result.json, { hit: 1, method: "GET" });
      const [once] = seen(first);
      // The body's clock starts at the run's start time.
      assert.ok(once.start >= started - 1000 && once.start <= Date.now(), JSON.stringify(once));

      const second = await runOnHost(path, { ...options, resume: first.runId });
      assert.equal(second.status, "succeeded", second.error ?? undefined);
      // Recorded: not sent again.
      assert.equal(server.hits, 1);
      assert.deepEqual(second.output.fetched.json, { hit: 1, method: "GET" });
      // The same clock, numbers and ids on resume.
      assert.deepEqual(seen(second), [once]);
      // It moved to when the step finished; a callback has the real time.
      assert.ok(once.start <= once.after && once.after <= second.output.real);
      assert.match(
        once.uuid,
        /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/,
      );
    } finally {
      if (before === undefined) delete process.env.CODEMOD_RUN_STORE_DIR;
      else process.env.CODEMOD_RUN_STORE_DIR = before;
      server.close();
    }
  },
);

// A package without `engine: "2.2"` runs in 2.1 compatibility mode on both
// hosts: of two overlapping edits the first wins. With it, they throw.
for (const host of Object.keys(HOSTS)) {
  test(
    `${host}: compatibility mode keeps the first of two overlapping edits`,
    HOSTS[host],
    async () => {
      const workflowTs = `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
export default async function main() {
  await step("Overlap", forEachFile("**/*.ts", (file) => {
    const root = parse(file).root();
    const call = root.find({ rule: { pattern: "f($A)" } })!;
    file.write(root.commitEdits([call.replace("g(1)"), call.getMatch("A")!.replace("2")]));
  }));
}
`;
      for (const [engine, expected] of [
        ["", { status: "succeeded", text: "g(1);\n" }],
        ['engine: "2.2"\n', { status: "failed", text: "f(0);\n" }],
      ]) {
        const dir = scratch({
          "workflow.ts": workflowTs,
          "codemod.yaml": `schema_version: "1.0"\nname: p\nversion: 0.1.0\nworkflow: workflow.ts\n${engine}`,
        });
        const result = await run(join(dir, "workflow.ts"), {
          target: { "a.ts": "f(0);\n" },
          host,
        });
        const step = result.steps[0];
        assert.equal(step?.status, expected.status, `${engine || "no engine"}: ${step?.error}`);
        assert.equal(result.files["a.ts"], expected.text);
      }
    },
  );
}

/**
 * `semanticScope: "selection"`: `references()` searches the step's final
 * selection only, the same on both hosts. c.ts matches the include but not
 * `containing`, so it is not one of the step's files.
 */
const SELECTION_REFERENCES = `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  const found = await step("Refs", forEachFile({ include: "src/*.ts", containing: "// picked", semanticScope: "selection" }, (file) => {
    if (!file.path.endsWith("lib.ts")) return [];
    const name = parse(file).root().find("function helper() {}")!.field("name")!;
    return [...new Set((symbols("typescript").references.get(name) ?? []).map((edge: any) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  return found.outputs.flat();
}
`;
const SELECTION_TARGET = {
  "src/lib.ts": "// picked\nexport function helper() {}\n",
  "src/a.ts":
    '// picked\nimport { helper } from "./lib";\nexport function run() {\n  helper();\n}\n',
  "src/c.ts": 'import { helper } from "./lib";\nhelper();\n',
};

for (const host of Object.keys(HOSTS)) {
  test(
    `${host}: semanticScope "selection" leaves out files without the containing text`,
    HOSTS[host],
    async () => {
      const dir = scratch({ "workflow.ts": SELECTION_REFERENCES });
      const result = await run(join(dir, "workflow.ts"), { target: SELECTION_TARGET, host });
      assert.equal(result.status, "succeeded", result.error);
      assert.deepEqual(result.output, ["a.ts"]);
    },
  );
}

test(
  'node: semanticScope "selection" leaves out an earlier step\'s edit outside it, dry or not',
  HOSTS.node,
  async () => {
    const { runWorkflow: runOnHost } = await import("../runtime/host.mjs");
    const files = {
      "src/lib.ts": "export function helper() {}\n",
      "src/a.ts": 'import { helper } from "./lib";\nhelper();\n',
      "other/b.ts": "export {};\n",
      "workflow.ts": `
import { step, forEachFile } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";
export default async function main() {
  await step("Add a caller", forEachFile({ include: "other/b.ts" }, (file) => {
    file.write('import { helper } from "../src/lib";\\nhelper();\\n');
  }));
  const found = await step("Refs", forEachFile({ include: ["src/lib.ts", "src/a.ts"], semanticScope: "selection" }, (file) => {
    if (!file.path.endsWith("lib.ts")) return [];
    const name = parse(file).root().find("function helper() {}")!.field("name")!;
    return [...new Set((symbols("typescript").references.get(name) ?? []).map((edge: any) => edge.node.getRoot().filename().split("/").pop()))].sort();
  }));
  return found.outputs.flat();
}
`,
    };
    for (const dryRun of [true, false]) {
      const dir = scratch(files);
      const result = await runOnHost(join(dir, "workflow.ts"), { target: dir, dryRun });
      assert.equal(result.status, "succeeded", `dryRun ${dryRun}: ${result.error}`);
      assert.deepEqual(result.output, ["a.ts"], `dryRun ${dryRun}`);
    }
  },
);
