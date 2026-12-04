// `root.builder` on the Node.js host: the engine's builders (codemod-sandbox's
// builders.ts) over the addon's roots. The engine's own tests are in
// crates/codemod-sandbox/src/ast_grep/builders/builders.test.ts.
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

test("root.builder prints in the root's file style", needsAddon, () => {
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

test("roots from getRoot() have builders, and parentheses are added", needsAddon, () => {
  const b = parse("javascript", "a;").root().getRoot().builder;
  const sum = b.binaryExpression({ left: "a", operator: "+", right: "b" });
  assert.equal(b.binaryExpression({ left: sum, operator: "*", right: "c" }).text(), "(a + b) * c");
});

test("replace() takes a built node", needsAddon, () => {
  const root = parse("javascript", "const user = load(id);\n");
  const call = root.root().find({ rule: { pattern: "load($ID)" } });
  const edit = call.replace(root.builder.awaitExpression([call]));
  assert.equal(root.root().commitEdits([edit]), "const user = await load(id);\n");
  assert.throws(
    () => call.replace({ text: () => 1 }),
    /expects a string or a node from root.builder/,
  );
});

test("root.builder covers languages besides JavaScript", needsAddon, () => {
  const b = parse("python", "def f():\n  return 1\n").builder;
  const fn = b.functionDefinition({
    name: "load",
    parameters: b.parameters(["path"]),
    body: b.block([b.returnStatement(["path"])]),
  });
  assert.equal(fn.text(), "def load(path):\n  return path");
  const rs = parse("rust", "").builder;
  assert.equal(
    rs
      .binaryExpression({
        left: "a",
        operator: "*",
        right: rs.binaryExpression({ left: "b", operator: "+", right: "c" }),
      })
      .text(),
    "a * (b + c)",
  );
});

test(
  "built JavaScript and TypeScript mean what was built to a real parser",
  needsAddon,
  async () => {
    // tree-sitter reads more than the languages allow (`{ a: 1 };` as an
    // object, `-a ** b`): TypeScript's own parser checks the text instead.
    const { default: ts } = await import("typescript");
    const statements = (text, kind = ts.ScriptKind.TS) => {
      const file = ts.createSourceFile("built.ts", text, ts.ScriptTarget.Latest, false, kind);
      assert.deepEqual(
        file.parseDiagnostics.map((d) => d.messageText),
        [],
        text,
      );
      return file.statements;
    };
    const js = parse("javascript", "").builder;
    const stmt = (e) => js.expressionStatement([e]);
    const neg = (argument) => js.unaryExpression({ operator: "-", argument });
    const empty = () => js.statementBlock([]);

    const object = statements(stmt(js.object([js.pair({ key: "a", value: "1" })])).text());
    assert.equal(object[0].kind, ts.SyntaxKind.ExpressionStatement, "an object, not a block");
    const call = js.callExpression({
      function: js.functionExpression({ parameters: js.formalParameters([]), body: empty() }),
      arguments: js.arguments([]),
    });
    assert.equal(statements(stmt(call).text())[0].kind, ts.SyntaxKind.ExpressionStatement);
    const arrow = statements(
      stmt(js.arrowFunction({ parameters: js.formalParameters([]), body: js.object([]) })).text(),
    )[0].expression;
    assert.equal(
      ts.skipOuterExpressions(arrow.body).kind,
      ts.SyntaxKind.ObjectLiteralExpression,
      "the arrow returns an object",
    );
    statements(stmt(js.binaryExpression({ left: neg("a"), operator: "**", right: "b" })).text());
    statements(stmt(js.memberExpression({ object: js.number("1"), property: "x" })).text());

    const outer = js.ifStatement({
      condition: js.parenthesizedExpression(["a"]),
      consequence: js.ifStatement({
        condition: js.parenthesizedExpression(["b"]),
        consequence: stmt("x"),
      }),
      alternative: js.elseClause([stmt("y")]),
    });
    assert.ok(statements(outer.text())[0].elseStatement, "else stays with the outer if");

    const bare = js.withStyle({ semicolon: "" });
    const list = bare.program([
      bare.expressionStatement(["a"]),
      bare.expressionStatement([js.array(["1"])]),
    ]);
    assert.equal(statements(list.text()).length, 2, "a line starting with [ does not continue a");

    const t = parse("typescript", "").builder;
    const union = t.unionType([t.typeIdentifier("A"), t.typeIdentifier("B")]);
    const alias = statements(
      t.typeAliasDeclaration({ name: "X", value: t.arrayType([union]) }).text(),
    );
    assert.equal(alias[0].type.kind, ts.SyntaxKind.ArrayType, "an array of a union");
    const fnType = t.functionType({
      parameters: t.formalParameters([]),
      returnType: t.typeIdentifier("A"),
    });
    const inUnion = statements(
      t.typeAliasDeclaration({ name: "X", value: t.unionType([fnType, "B"]) }).text(),
    );
    assert.equal(inUnion[0].type.kind, ts.SyntaxKind.UnionType, "a union holding a function type");
  },
);

test("a moved node keeps the whitespace inside its template", needsAddon, () => {
  const root = parse("javascript", "function g() {\n  return `x\n  y`;\n}\n");
  const b = root.builder;
  const ret = root.root().find({ rule: { kind: "return_statement" } });
  const block = b.statementBlock([
    b.ifStatement({
      condition: b.parenthesizedExpression(["ok"]),
      consequence: b.statementBlock([ret]),
    }),
  ]);
  assert.equal(block.text(), "{\n  if (ok) {\n    return `x\n  y`;\n  }\n}");
});
