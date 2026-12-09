// The node methods of codemod/ast-grep on the Node.js host, as the CLI has
// them (crates/workflow/tests/ast_edit.rs tests the CLI's): commitEdits'
// overlap option, root.edited() and toJSON().
import { test } from "node:test";
import assert from "node:assert/strict";

import { addonPath } from "../runtime/addon.mjs";
import { parse } from "../runtime/ast-grep.mjs";

let addonFound = true;
try {
  addonPath();
} catch {
  addonFound = false;
}
// Roots come from the addon (`cargo build -p codemod-node`).
const needsAddon = {
  skip: addonFound ? false : "no codemod addon; run cargo build -p codemod-node",
};

test("commitEdits throws on overlapping edits unless the first may win", needsAddon, () => {
  const root = parse("javascript", "f(g(x));\n").root();
  const outer = root.find({ rule: { pattern: "f($A)" } });
  const inner = root.find({ rule: { pattern: "g($A)" } });
  const edits = [outer.replace("a()"), inner.replace("b()")];
  assert.throws(() => root.commitEdits(edits), /edits overlap/);
  assert.equal(root.commitEdits(edits, { overlaps: "first-wins" }), "a();\n");
  assert.throws(() => root.commitEdits(edits, { overlaps: "last" }), /"error" or "first-wins"/);
});

test("root.edited() parses the edited file and the root stays as it was", needsAddon, () => {
  const sg = parse("javascript", "const a = 1;\n");
  const root = sg.root();
  const next = root.edited([root.find({ rule: { pattern: "1" } }).replace("2")]);
  assert.equal(next.getRoot().source(), "const a = 2;\n");
  assert.equal(next.find({ rule: { kind: "number" } }).text(), "2");
  assert.equal(root.text(), "const a = 1;\n");
  assert.throws(
    () => root.find({ rule: { kind: "number" } }).edited([]),
    /method of the root node/,
  );
});

test("a node serializes as its key", needsAddon, () => {
  const node = parse("javascript", "run();\n")
    .root()
    .find({ rule: { kind: "call_expression" } });
  assert.equal(JSON.stringify({ node }), JSON.stringify({ node: node.key() }));
});
