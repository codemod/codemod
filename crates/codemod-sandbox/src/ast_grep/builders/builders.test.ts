/**
 * Tests of `root.builder`. Run by `cargo test -p codemod-sandbox builders`
 * in a bare QuickJS runtime that has only `codemod:ast-grep`, which hands
 * the grammar tables over as `globalThis.__builderTables`; also runs with
 * `codemod jssg exec`, without the table checks.
 */
import { parse } from "codemod:ast-grep";

interface Built {
  kind(): string;
  text(): string;
}

function assert(condition: unknown, message: string): asserts condition {
  if (!condition) throw new Error(message);
}

const js = parse("javascript", "").builder;
const ts = parse("typescript", "").builder;
const tsx = parse("tsx", "").builder;

function equal(actual: string, expected: string, message: string) {
  assert(
    actual === expected,
    `${message}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`,
  );
}

/** The text parses with no errors and holds a node of the built kind with the same text. */
function readsBack(lang: string, node: Built) {
  const root = parse(lang, node.text()).root();
  assert(
    !root.find({ rule: { kind: "ERROR" } }),
    `${node.kind()} parses with errors: ${node.text()}`,
  );
  const same = root.findAll({ rule: { kind: node.kind() } }).some((n) => n.text() === node.text());
  assert(same, `${node.kind()} does not parse back as itself: ${node.text()}`);
}

function check(lang: string, node: Built, expected: string, message: string) {
  equal(node.text(), expected, message);
  readsBack(lang, node);
}

function throws(fn: () => unknown, pattern: RegExp, message: string) {
  try {
    fn();
  } catch (error) {
    assert(pattern.test(String(error)), `${message}: wrong error ${String(error)}`);
    return;
  }
  assert(false, `${message}: did not throw`);
}

function testImport() {
  check(
    "javascript",
    js.importStatement({ children: [js.importClause(["x"])], source: js.string("a") }),
    "import x from 'a';",
    "Default import",
  );
  check(
    "javascript",
    js.importStatement({
      children: [
        js.importClause([
          js.identifier("React"),
          js.namedImports([
            js.importSpecifier({ name: "useState" }),
            js.importSpecifier({ name: "a", alias: "b" }),
          ]),
        ]),
      ],
      source: js.string("react", { quote: '"' }),
    }),
    'import React, { useState, a as b } from "react";',
    "Default and named imports, with a quote option",
  );
  check(
    "javascript",
    js.importStatement({ source: js.string("polyfill") }),
    "import 'polyfill';",
    "Side-effect import",
  );
}

function testFunction() {
  check(
    "javascript",
    js.functionDeclaration({ async: true, name: "test" }),
    "async function test() {}",
    "Optional keyword as a flag, empty parameters and body filled in",
  );
  check(
    "javascript",
    js.functionDeclaration({
      name: "add",
      parameters: js.formalParameters(["a", js.assignmentPattern({ left: "b", right: "1" })]),
      body: js.statementBlock([
        js.returnStatement([js.binaryExpression({ left: "a", operator: "+", right: "b" })]),
      ]),
    }),
    "function add(a, b = 1) {\n  return a + b;\n}",
    "Parameters and a body on its own lines",
  );
  check(
    "javascript",
    js.arrowFunction({ async: true, parameters: js.formalParameters(["x"]), body: "x" }),
    "async (x) => x",
    "Arrow function",
  );
}

function testCallsAndMembers() {
  const log = js.memberExpression({ object: "console", property: "log" });
  check(
    "javascript",
    js.expressionStatement([
      js.callExpression({ function: log, arguments: js.arguments([js.string("hi"), "x"]) }),
    ]),
    "console.log('hi', x);",
    "Strings fill identifier slots; `property` takes a plain identifier name",
  );
  check(
    "javascript",
    js.memberExpression({ object: js.identifier("a"), property: js.identifier("b") }),
    "a.b",
    "An identifier node is accepted where the grammar renames it property_identifier",
  );
}

function testParentheses() {
  const sum = js.binaryExpression({ left: "a", operator: "+", right: "b" });
  check(
    "javascript",
    js.binaryExpression({ left: sum, operator: "*", right: "c" }),
    "(a + b) * c",
    "Lower precedence on the left",
  );
  check(
    "javascript",
    js.binaryExpression({
      left: "a",
      operator: "-",
      right: js.binaryExpression({ left: "b", operator: "-", right: "c" }),
    }),
    "a - (b - c)",
    "Same precedence on the right",
  );
  check(
    "javascript",
    js.binaryExpression({ left: sum, operator: "-", right: "c" }),
    "a + b - c",
    "Same precedence on the left needs none",
  );
  check(
    "javascript",
    js.memberExpression({ object: sum, property: "c" }),
    "(a + b).c",
    "Member of a binary expression",
  );
  check(
    "javascript",
    js.callExpression({
      function: js.arrowFunction({ parameters: js.formalParameters([]), body: "x" }),
      arguments: js.arguments([]),
    }),
    "(() => x)()",
    "Calling an arrow function",
  );
  check(
    "javascript",
    js.unaryExpression({
      operator: "!",
      argument: js.binaryExpression({ left: "a", operator: "&&", right: "b" }),
    }),
    "!(a && b)",
    "Negating a logical expression",
  );
}

function testStatements() {
  const decl = js.lexicalDeclaration({
    kind: "const",
    children: [js.variableDeclarator({ name: "x", value: "1" })],
  });
  check("javascript", decl, "const x = 1;", "Declaration with a field that takes a token");

  const ifElse = js.ifStatement({
    condition: js.parenthesizedExpression(["ok"]),
    consequence: js.statementBlock([
      js.expressionStatement([js.callExpression({ function: "run", arguments: js.arguments([]) })]),
    ]),
    alternative: js.elseClause([js.statementBlock([js.returnStatement([])])]),
  });
  check("javascript", ifElse, "if (ok) {\n  run();\n} else {\n  return;\n}", "if/else with blocks");

  const fn = js.functionDeclaration({ name: "f", body: js.statementBlock([ifElse]) });
  check(
    "javascript",
    fn,
    "function f() {\n  if (ok) {\n    run();\n  } else {\n    return;\n  }\n}",
    "Nested blocks indent once per level",
  );

  check(
    "javascript",
    js.program([decl, js.exportStatement({ declaration: js.functionDeclaration({ name: "g" }) })]),
    "const x = 1;\nexport function g() {}",
    "Program puts statements on separate lines",
  );

  check(
    "javascript",
    js.classDeclaration({
      name: "A",
      body: js.classBody({
        member: [
          js.methodDefinition({
            static: true,
            name: "make",
            body: js.statementBlock([js.returnStatement([js.newExpression({ constructor: "A" })])]),
          }),
        ],
      }),
    }),
    "class A {\n  static make() {\n    return new A;\n  }\n}",
    "Class with a static method; an optional field with no value stays out",
  );

  check(
    "javascript",
    js.object([js.pair({ key: "a", value: "1" }), js.shorthandPropertyIdentifier("b")]),
    "{ a: 1, b }",
    "Object literal",
  );
}

function testStyle() {
  const bare = js.withStyle({ semicolon: "", quote: '"', indentUnit: "    " });
  check(
    "javascript",
    bare.functionDeclaration({
      name: "f",
      body: bare.statementBlock([
        bare.expressionStatement([
          bare.callExpression({ function: "g", arguments: bare.arguments([bare.string("it's")]) }),
        ]),
      ]),
    }),
    'function f() {\n    g("it\'s")\n}',
    "No semicolons, double quotes, four-space indent",
  );
  equal(
    js.string('say "hi"\n', { quote: '"' }).text(),
    '"say \\"hi\\"\\n"',
    "Strings escape the quote and newlines",
  );
}

function testExistingNodes() {
  const root = parse<TS>("typescript", "function outer() {\n  if (a) {\n    b();\n  }\n}\n").root();
  const inner = root.find({ rule: { kind: "if_statement" } })!;
  const wrapped = ts.functionDeclaration({ name: "wrapper", body: ts.statementBlock([inner]) });
  check(
    "typescript",
    wrapped,
    "function wrapper() {\n  if (a) {\n    b();\n  }\n}",
    "A node from the file keeps its formatting and is re-indented",
  );
  const call = root.find({ rule: { kind: "call_expression" } })!;
  check(
    "typescript",
    ts.awaitExpression([call]),
    "await b()",
    "A node from the file fills a slot by its kind",
  );
}

function testTypeScript() {
  check(
    "typescript",
    ts.functionDeclaration({
      name: "f",
      parameters: ts.formalParameters([
        ts.requiredParameter({
          pattern: "x",
          type: ts.typeAnnotation([ts.predefinedType("string")]),
        }),
      ]),
      returnType: ts.typeAnnotation([ts.predefinedType("void")]),
    }),
    "function f(x: string): void {}",
    "Type annotations",
  );
  check(
    "typescript",
    ts.interfaceDeclaration({
      name: "Props",
      body: ts.interfaceBody([
        ts.propertySignature({
          name: "id",
          type: ts.typeAnnotation([ts.predefinedType("number")]),
        }),
        ts.propertySignature({
          name: "label",
          type: ts.typeAnnotation([ts.predefinedType("string")]),
        }),
      ]),
    }),
    "interface Props {\n  id: number;\n  label: string;\n}",
    "Interface body, an alias of object_type",
  );
  check(
    "typescript",
    ts.typeAliasDeclaration({
      name: "Id",
      value: ts.unionType([ts.predefinedType("string"), ts.predefinedType("number")]),
    }),
    "type Id = string | number;",
    "Type alias with a union",
  );
}

function testTokenOnlyLeaf() {
  check(
    "javascript",
    js.debuggerStatement(),
    "debugger;",
    "A leaf made only of tokens takes no text",
  );
  check(
    "javascript",
    js.metaProperty("import.meta"),
    "import.meta",
    "Text picks one form of a token-only leaf",
  );
}

function testTsx() {
  check(
    "tsx",
    tsx.jsxSelfClosingElement({
      name: "Button",
      attribute: [
        tsx.jsxAttribute(["disabled"]),
        tsx.jsxAttribute([tsx.propertyIdentifier("label"), tsx.string("Go", { quote: '"' })]),
      ],
    }),
    '<Button disabled label="Go" />',
    "JSX element with attributes",
  );
}

function testRaw() {
  check(
    "javascript",
    js.returnStatement([js.raw("a ?? b")]),
    "return a ?? b;",
    "Raw text fits any slot",
  );
}

function testErrors() {
  throws(
    () => js.binaryExpression({ left: "a", right: "b" } as never),
    /Cannot build binary_expression/,
    "Missing operator",
  );
  throws(
    () => js.functionDeclaration({ name: "f", asinc: true } as never),
    /Cannot build function_declaration/,
    "Unknown flag",
  );
  throws(() => js.identifier("a b"), /not a valid identifier/, "Invalid identifier text");
  throws(
    () => js.callExpression({ function: "a.b", arguments: js.arguments([]) }),
    /Cannot build call_expression/,
    "A string that is no leaf",
  );
}

/** The same code in whatever style `b` has: an import, an object, `new`, and nested blocks. */
function styleSample(b: typeof js): Built[] {
  const ifElse = b.ifStatement({
    condition: b.parenthesizedExpression(["ok"]),
    consequence: b.statementBlock([
      b.returnStatement([b.binaryExpression({ left: "x", operator: "+", right: "y" })]),
    ]),
    alternative: b.elseClause([
      b.statementBlock([
        b.expressionStatement([
          b.callExpression({ function: "run", arguments: b.arguments(["x", "y"]) }),
        ]),
      ]),
    ]),
  });
  return [
    b.importStatement({
      children: [b.importClause([b.namedImports([b.importSpecifier({ name: "useState" })])])],
      source: b.string("react"),
    }),
    b.lexicalDeclaration({
      kind: "const",
      children: [
        b.variableDeclarator({
          name: "o",
          value: b.object([b.pair({ key: "a", value: "1" }), b.shorthandPropertyIdentifier("b")]),
        }),
      ],
    }),
    b.expressionStatement([b.newExpression({ constructor: "Bar" })]),
    b.functionDeclaration({
      name: "h",
      parameters: b.formalParameters(["x", "y"]),
      body: b.statementBlock([ifElse]),
    }),
  ];
}

function checkSample(source: string, expected: string[], message: string) {
  styleSample(parse("javascript", source).builder).forEach((node, i) =>
    check("javascript", node, expected[i]!, message),
  );
}

function testLearnedStyle() {
  checkSample(
    'import { a } from "a"\n\nconst o = { a: 1, b }\nconst x = new Foo()\n' +
      "function f(a, b) {\n  if (a) {\n    return a + b\n  } else {\n    g(a, b)\n  }\n}\n",
    [
      'import { useState } from "react"',
      "const o = { a: 1, b }",
      "new Bar()",
      "function h(x, y) {\n  if (ok) {\n    return x + y\n  } else {\n    run(x, y)\n  }\n}",
    ],
    "Learned from a file with no semicolons, double quotes and `new Foo()`",
  );
  checkSample(
    "import {a} from 'a';\nconst o = {a:1,b};\nconst x = new Foo;\n" +
      "function f(a,b){\n\tif(a){\n\t\treturn a+b;\n\t}else{\n\t\tg(a,b);\n\t}\n}\n",
    [
      "import {useState} from 'react';",
      "const o = {a:1,b};",
      "new Bar;",
      "function h(x,y){\n\tif(ok){\n\t\treturn x+y;\n\t}else{\n\t\trun(x,y);\n\t}\n}",
    ],
    "Learned from a compact file indented with tabs",
  );
  checkSample(
    "function f(a, b)\n{\n    if (a)\n    {\n        return a + b;\n    }\n    else\n    {\n" +
      "        g(a, b);\n    }\n}\n",
    [
      "import { useState } from 'react';",
      "const o = { a: 1, b };",
      "new Bar;",
      "function h(x, y)\n{\n    if (ok)\n    {\n        return x + y;\n    }\n    else\n    {\n" +
        "        run(x, y);\n    }\n}",
    ],
    "Learned from a file with braces on their own lines",
  );
  checkSample(
    "const o = {\n  a: 1,\n  b: 2,\n};\nf(\n  a,\n  b,\n);\n",
    [
      "import { useState } from 'react';",
      "const o = { a: 1, b };",
      "new Bar;",
      "function h(x, y) {\n  if (ok) {\n    return x + y;\n  } else {\n    run(x, y);\n  }\n}",
    ],
    "Line breaks and trailing commas of multi-line objects stay out of one-line ones",
  );
  const defaults = styleSample(js).map((node) => node.text());
  checkSample("", defaults, "A file with nothing to learn from prints like the defaults");

  const learned = parse("typescript", "interface A {\n  a: number,\n  b: string,\n}\n").builder;
  check(
    "typescript",
    learned.interfaceDeclaration({
      name: "Props",
      body: learned.interfaceBody([
        learned.propertySignature({
          name: "id",
          type: learned.typeAnnotation([learned.predefinedType("number")]),
        }),
        learned.propertySignature({
          name: "label",
          type: learned.typeAnnotation([learned.predefinedType("string")]),
        }),
      ]),
    }),
    "interface Props {\n  id: number,\n  label: string,\n}",
    "Member separators and the trailing one follow the file",
  );
}

interface Table {
  name: string;
  rules: Record<string, unknown[]>;
  aliases: Record<string, unknown[]>;
  leaves: string[];
}

/**
 * A leaf whose regex does not compile accepts any text. Every leaf with a rule
 * must reject text no token matches.
 */
function testLeafRegexesCompile() {
  const tables = (globalThis as { __builderTables?: Record<string, string> }).__builderTables;
  if (!tables) return;
  const junk = `${String.fromCharCode(0)}\n${String.fromCharCode(0)}`;
  for (const [builders, name] of [
    [js, "javascript"],
    [ts, "typescript"],
  ] as const) {
    const table = JSON.parse(tables[name]!) as Table;
    const lax = table.leaves.filter((kind) => {
      const rule = table.rules[kind] ?? table.aliases[kind];
      // `string_fragment` is also the text between template substitutions,
      // which an external scanner makes: any text is right.
      if (!rule || rule[0] === 0 || kind === "string_fragment") return false;
      try {
        builders.build(kind, junk);
        return true;
      } catch {
        return false;
      }
    });
    assert(lax.length === 0, `${table.name} leaves accept any text: ${lax.join(", ")}`);
  }
}

function testRootBuilder() {
  const root = parse("javascript", "const a = 1\n");
  assert(root.builder === root.builder, "A root's builders are made once");
  check(
    "javascript",
    js.function_declaration({ name: "f", return_type: undefined }),
    "function f() {}",
    "Builders and fields also take the grammar's own spelling",
  );
  check(
    "typescript",
    ts.functionDeclaration({
      name: "f",
      returnType: ts.typeAnnotation([ts.predefinedType("void")]),
    }),
    "function f(): void {}",
    "Fields take camelCase names",
  );
  throws(() => parse("python", "x = 1").builder, /not available for python/, "Other languages");
}

function testReplace() {
  const root = parse("javascript", "const user = load(id);\n");
  const b = root.builder;
  const call = root.root().find({ rule: { pattern: "load($ID)" } })!;
  const edit = call.replace(b.awaitExpression([call]));
  equal(
    root.root().commitEdits([edit]),
    "const user = await load(id);\n",
    "replace() takes a built node",
  );
  throws(
    () => call.replace({ text: () => 1 } as never),
    /expects a string or a node from root.builder/,
    "replace() refuses what is neither text nor a built node",
  );
}

testLeafRegexesCompile();
testImport();
testFunction();
testCallsAndMembers();
testParentheses();
testStatements();
testStyle();
testExistingNodes();
testTypeScript();
testTokenOnlyLeaf();
testTsx();
testRaw();
testErrors();
testLearnedStyle();
testRootBuilder();
testReplace();
