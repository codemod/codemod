// `root.builder`: builders named after node kinds in camelCase, typed by the
// language's node types.
import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type Ruby from "codemod/ast-grep/langs/ruby";
import type TS from "codemod/ast-grep/langs/typescript";

const root = parse<TS>("const a = 1;", { language: "typescript" });
const b = root.builder;
const call = root.root().find({ rule: { kind: "call_expression" } });

export const fn: string = b
  .functionDeclaration({
    async: true,
    name: "load",
    returnType: b.typeAnnotation([b.predefinedType("void")]),
    body: b.statementBlock([
      b.returnStatement([b.awaitExpression(call ? [call] : ["x"])]),
      b.expressionStatement([
        b.callExpression({
          function: b.memberExpression({ object: "console", property: b.identifier("log") }),
          arguments: b.arguments([b.string("hi", { quote: '"' })]),
        }),
      ]),
    ]),
  })
  .text();

export const styled = b.withStyle({ semicolon: "" }).debuggerStatement().kind();
export const raw: string = b.returnStatement([b.raw("a ?? b")]).text();
export const edit = root.root().replace(b.debuggerStatement());

// @ts-expect-error a statement does not fit a binary expression's left side
b.binaryExpression({ left: b.returnStatement([]), operator: "+", right: "1" });
// @ts-expect-error builders are named in camelCase
export const snake = b.function_declaration;

// Other languages: Python's `string` takes a value, Ruby's builds the node.
const py = parse<Python>("x = 1", { language: "python" }).builder;
export const pyString: string = py.string("hi").text();
export const pyDef: string = py
  .functionDefinition({
    name: "f",
    parameters: py.parameters([]),
    body: py.block([py.passStatement()]),
  })
  .text();
const rb = parse<Ruby>("x = 1", { language: "ruby" }).builder;
export const rbString: string = rb.string([rb.stringContent("hi")]).text();
// @ts-expect-error Ruby's string builder takes the node's parts, not a value
export const rbValue = rb.string("hi");

// A root parsed without its language's node types still gets usable builders.
const untyped = parse("const a = 1;", { language: "javascript" }).builder;
export const untypedFn: string = untyped
  .functionDeclaration({
    name: "f",
    body: untyped.statementBlock([untyped.returnStatement([untyped.identifier("a")])]),
  })
  .text();
export const untypedBuilt: string = untyped.build("identifier", "a").text();
