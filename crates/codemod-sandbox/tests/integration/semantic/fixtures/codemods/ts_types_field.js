// With the TypeScript 7 checker: a call through an interface-typed field
// (`this.router.match(...)`) reaches every implementation by type, and the
// callers of each implementation list that call: callers are the reverse of
// callees. Needs CODEMOD_TS_API.
import { callGraph } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const matchCall = (root) => root.root().find({ rule: { pattern: "this.router.match($$$)" } });
const file = (node) => node.getRoot().filename().split("/").pop();
const name = (node) => node.field("name")?.text();

// Each callee of the call, with the callers of that callee by type.
function both(root) {
  const { callees, callers } = callGraph("typescript");
  return callees
    .get(matchCall(root))
    .map((e) => [
      file(e.node),
      e.via,
      callers
        .get(e.node)
        .filter((c) => c.via === "type")
        .map((c) => [name(c.node), file(c.node)]),
    ])
    .sort();
}

onFile("app.ts", () => {
  test("a field set from a parameter: callers are the reverse of callees", (root) => {
    equal(both(root), [
      [
        "linear-router.ts",
        "type",
        [
          ["handle", "app.ts"],
          ["#dispatch", "base-app.ts"],
        ],
      ],
      [
        "trie-router.ts",
        "type",
        [
          ["handle", "app.ts"],
          ["#dispatch", "base-app.ts"],
        ],
      ],
    ]);
  });
});

onFile("base-app.ts", () => {
  test("a field a subclass sets: callers are the reverse of callees", (root) => {
    equal(both(root), [
      [
        "linear-router.ts",
        "type",
        [
          ["handle", "app.ts"],
          ["#dispatch", "base-app.ts"],
        ],
      ],
      [
        "trie-router.ts",
        "type",
        [
          ["handle", "app.ts"],
          ["#dispatch", "base-app.ts"],
        ],
      ],
    ]);
  });
});
