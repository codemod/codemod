import { describe, test } from "node:test";
import { assertTree, fixtures, runWorkflow } from "codemod/testing";

const workflow = new URL("../src/workflow.ts", import.meta.url);
const cases = fixtures(new URL("./fixtures", import.meta.url));

// Each directory under tests/fixtures is one rule: the workflow runs on its
// `input`, and the files it leaves must match `expected`. Run with
// CODEMOD_UPDATE_FIXTURES=1 to update the expected files from the runs.
describe("unittest-to-pytest-asserts", () => {
  for (const fixture of cases) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, { target: fixture.input, params: fixture.params });
      assertTree(run, fixture.expected);
    });
  }
});

describe("a second run changes nothing", () => {
  for (const fixture of cases) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, { target: fixture.expected, params: fixture.params });
      assertTree(run, fixture.expected);
    });
  }
});
