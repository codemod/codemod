import assert from "node:assert/strict";
import { test } from "node:test";
import { compose } from "../src/compose.mjs";

const exports = {
  "codemod/workflow": new Set(["step", "forEachFile"]),
  "codemod/files": new Set(["files", "createFile"]),
};

test("an explicit namespace import of a codemod module becomes named imports", () => {
  for (const spec of ["codemod/workflow", "codemod:workflow"]) {
    const { source } = compose(
      `import * as wf from "${spec}";\nreturn await wf.step("go", () => 1);`,
      { exports },
    );
    assert.doesNotMatch(source, /import \* as/, source);
    assert.match(source, /import \{ step \} from "codemod\/workflow";/, source);
    assert.match(source, /await step\("go"/, source);
  }
});

test("a namespace import keeps itself when a member is no export of the module", () => {
  const { source, notes } = compose(
    `import * as wf from "codemod/workflow";\nreturn wf.nothing();`,
    { exports },
  );
  assert.match(source, /import \* as wf from "codemod\/workflow";/, source);
  assert.ok(
    notes.some((note) => note.includes("no export 'nothing'")),
    notes.join("\n"),
  );
});
