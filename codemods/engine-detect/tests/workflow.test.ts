import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { runWorkflow } from "codemod/testing";

const workflow = new URL("../src/workflow.ts", import.meta.url);

const MANIFEST = 'schema_version: "1.0"\nname: "pkg"\nworkflow: workflow.yaml\n';
const YAML_STEP = (extra = "") =>
  `version: "1"\nnodes:\n  - id: a\n    steps:\n      - js-ast-grep:\n          js_file: scripts/codemod.ts\n          language: typescript\n${extra}`;

/** A 2.1-era YAML package whose transform is `transform`. */
function yamlPackage(transform: string, files: Record<string, string> = {}) {
  return {
    "codemod.yaml": MANIFEST,
    "workflow.yaml": YAML_STEP(),
    "scripts/codemod.ts": transform,
    ...files,
  };
}

async function detect(target: Record<string, string>, params: Record<string, string> = {}) {
  const run = await runWorkflow(workflow, { target, params });
  assert.ok(run.ok, run.error ?? undefined);
  const output = run.output as {
    packages: { needsEngine21: boolean; findings: { check: string }[] }[];
  };
  const [verdict] = output.packages;
  return {
    pinned: run.files["codemod.yaml"]!.includes('engine: "2.1"'),
    checks: verdict!.findings.map((finding) => finding.check),
  };
}

const PLAIN = `export default function transform(root) {
  const edits = root.root().findAll({ rule: { pattern: "var $A = $B" } }).map((node) => node.replace("let x"));
  return root.root().commitEdits(edits);
}
`;

describe("engine-detect", () => {
  test("leaves a package unmarked when it uses nothing only 2.1 has", async () => {
    assert.deepEqual(await detect(yamlPackage(PLAIN)), { pinned: false, checks: [] });
  });

  test("pins a package whose transform calls node.definition()", async () => {
    const { pinned, checks } = await detect(
      yamlPackage(
        `export default function t(root) { root.root().find("x").definition(); return null; }\n`,
      ),
      { lean: "latest" },
    );
    assert.equal(pinned, true);
    assert.ok(checks.includes("node-definition-references"));
  });

  test("pins a package whose transform imports codemod:metrics", async () => {
    const { pinned } = await detect(
      yamlPackage(`import { useMetricAtom } from "codemod:metrics";\n${PLAIN}`),
      { lean: "latest" },
    );
    assert.equal(pinned, true);
  });

  test("finds a 2.1-only call in a helper the transform imports", async () => {
    const { pinned } = await detect(
      yamlPackage(`import { find } from "./helper.ts";\n${PLAIN}`, {
        "scripts/helper.ts": `export const find = (node) => node.references();\n`,
      }),
      { lean: "latest" },
    );
    assert.equal(pinned, true);
  });

  test("leaves a package that already names an engine as it is", async () => {
    const target = yamlPackage(`export default (root) => root.root().find("x").definition();\n`);
    target["codemod.yaml"] = `${MANIFEST}engine: "2.2"\n`;
    assert.equal((await detect(target)).pinned, false);
  });

  test("pins a YAML step's semantic_analysis only when undecided findings count", async () => {
    const target = yamlPackage(PLAIN);
    target["workflow.yaml"] = YAML_STEP("          semantic_analysis: file\n");
    assert.deepEqual(await detect(target), { pinned: true, checks: ["semantic-analysis"] });
    assert.equal((await detect(target, { lean: "latest" })).pinned, false);
  });

  test("flags lookups that ask for no workspace as file-scoped", async () => {
    const { checks } = await detect(
      yamlPackage(`import { symbols } from "codemod/semantic";\n${PLAIN}`),
    );
    assert.deepEqual(checks, ["file-scoped-lookups"]);
  });

  test("flags commitEdits fed by two edit sites as possibly overlapping", async () => {
    const { checks } = await detect(
      yamlPackage(`export default function t(root) {
  const a = root.root().findAll("f($A)").map((n) => n.replace("g()"));
  const b = root.root().findAll("f(1)").map((n) => n.replace("h()"));
  return root.root().commitEdits([...a, ...b]);
}
`),
    );
    assert.deepEqual(checks, ["overlapping-edits"]);
  });

  test("counts the edit sites of helpers that feed commitEdits", async () => {
    const { checks } = await detect(
      yamlPackage(`const renameCalls = (root) => root.findAll("f($A)").map((n) => n.replace("g()"));
function renameArgs(root) {
  return root.findAll("f(1)").map((n) => n.replace("h()"));
}
export default function t(root) {
  const edits = [renameCalls, renameArgs].flatMap((helper) => helper(root.root()));
  return root.root().commitEdits(edits);
}
`),
    );
    assert.deepEqual(checks, ["overlapping-edits"]);
  });

  test("trusts commitEdits that keeps the first of overlapping edits", async () => {
    const { checks } = await detect(
      yamlPackage(`export default function t(root) {
  const a = root.root().findAll("f($A)").map((n) => n.replace("g()"));
  const b = root.root().findAll("f(1)").map((n) => n.replace("h()"));
  return root.root().commitEdits([...a, ...b], { overlaps: "first-wins" });
}
`),
    );
    assert.deepEqual(checks, []);
  });

  test("flags an edit that deletes a node as a possible syntax error", async () => {
    const { checks } = await detect(
      yamlPackage(
        `export default (root) => root.root().commitEdits([root.root().find("x").replace("")]);\n`,
      ),
    );
    assert.deepEqual(checks, ["unchecked-writes"]);
  });

  test("reads the transforms of a workflow.ts package", async () => {
    const { pinned } = await detect(
      {
        "codemod.yaml": 'schema_version: "1.0"\nname: "pkg"\nworkflow: workflow.ts\n',
        "workflow.ts": `import { jssgTransform } from "codemod/compat";\nexport default () => jssgTransform("./scripts/codemod.ts");\n`,
        "scripts/codemod.ts": `export default (root) => root.root().find("x").definition();\n`,
      },
      { lean: "latest" },
    );
    assert.equal(pinned, true);
  });
});
