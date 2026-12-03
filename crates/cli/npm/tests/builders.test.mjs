// `root.builder` on the Node.js host: the engine's builders (codemod-sandbox's
// builders.ts) over the addon's roots. The engine's own tests are in
// crates/codemod-sandbox/src/ast_grep/builders/builders.test.ts.
import { test } from "node:test";
import assert from "node:assert/strict";

import { parse } from "../runtime/ast-grep.mjs";

test("root.builder prints in the root's file style", () => {
  const root = parse("javascript", 'import {a} from "a"\nfunction f(a,b){\n\treturn a+b\n}\n');
  const b = root.builder;
  assert.equal(root.builder, b, "made once per root");
  const fn = b.functionDeclaration({
    async: true,
    name: "g",
    parameters: b.formalParameters(["x", "y"]),
    body: b.statementBlock([
      b.returnStatement([b.binaryExpression({ left: "x", operator: "+", right: "y" })]),
    ]),
  });
  assert.equal(fn.text(), "async function g(x,y){\n\treturn x+y\n}");
  assert.equal(b.string("z").text(), '"z"');
});

test("roots from getRoot() have builders, and parentheses are added", () => {
  const b = parse("javascript", "a;").root().getRoot().builder;
  const sum = b.binaryExpression({ left: "a", operator: "+", right: "b" });
  assert.equal(b.binaryExpression({ left: sum, operator: "*", right: "c" }).text(), "(a + b) * c");
});

test("replace() takes a built node", () => {
  const root = parse("javascript", "const user = load(id);\n");
  const call = root.root().find({ rule: { pattern: "load($ID)" } });
  const edit = call.replace(root.builder.awaitExpression([call]));
  assert.equal(root.root().commitEdits([edit]), "const user = await load(id);\n");
  assert.throws(
    () => call.replace({ text: () => 1 }),
    /expects a string or a node from root.builder/,
  );
});

test("root.builder throws for a language without builders", () => {
  assert.throws(() => parse("python", "x = 1").builder, /not available for python/);
});
