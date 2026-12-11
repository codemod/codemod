import { describe, test } from "node:test";
import { assertTree, fixtures, runWorkflow } from "codemod/testing";

const workflow = new URL("../src/workflow.ts", import.meta.url);

describe("setup-py-to-pyproject", () => {
  // Each directory under tests/fixtures/workflow is one case: its `input` is copied
  // into a temporary directory, the workflow runs there, and the files it
  // leaves must match `expected`. Run with CODEMOD_UPDATE_FIXTURES=1 to
  // update the expected files from the runs.
  for (const fixture of fixtures(new URL("./fixtures/workflow", import.meta.url))) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, {
        target: fixture.input,
        params: fixture.params,
        // Run in the engine, as `codemod workflow run` does.
        host: "quickjs",
      });
      assertTree(run, fixture.expected);
    });
  }
});

describe("a second run changes nothing", () => {
  for (const fixture of fixtures(new URL("./fixtures/workflow", import.meta.url))) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, { target: fixture.expected, host: "quickjs" });
      assertTree(run, fixture.expected);
    });
  }
});
