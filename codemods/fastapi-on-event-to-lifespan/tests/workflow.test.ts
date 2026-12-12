import { describe, test } from "node:test";
import { assertTree, fixtures, runWorkflow } from "codemod/testing";

const workflow = new URL("../src/workflow.ts", import.meta.url);
// tests/fixtures hold one rule each, within one file, and also run through `codemod jssg test`.
// tests/project-fixtures need the whole project, so only the workflow runs them.
const cases = [
  ...fixtures(new URL("./fixtures", import.meta.url)),
  ...fixtures(new URL("./project-fixtures", import.meta.url)),
];

// The workflow runs on each case's `input`, and the files it leaves must match
// `expected`. Run with CODEMOD_UPDATE_FIXTURES=1 to update the expected files.
describe("fastapi-on-event-to-lifespan", () => {
  for (const fixture of cases) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, {
        target: fixture.input,
        params: fixture.params,
        host: "quickjs",
      });
      assertTree(run, fixture.expected);
    });
  }
});

describe("a second run changes nothing", () => {
  for (const fixture of cases) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, {
        target: fixture.expected,
        params: fixture.params,
        host: "quickjs",
      });
      assertTree(run, fixture.expected);
    });
  }
});
