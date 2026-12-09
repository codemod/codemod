import { ok as assert } from "assert";
import { parse } from "codemod:ast-grep";
import type TS from "codemod/langs/typescript";
import {
  importBindingOf,
  renameReferences,
  resolveDefinition,
  resolvesToFactory,
} from "../src/javascript/exports/bindings.ts";
import { sameNode } from "../src/javascript/same-node.ts";

function testMissingProviderDoesNotThrow() {
  const program = parse<TS>("typescript", 'import { setup } from "lib";\nsetup();\n').root();
  const call = program.find({ rule: { kind: "call_expression" } });
  assert(call !== null, "Should find the call");
  const callee = call!.field("function");
  assert(callee !== null, "Should find the callee");

  assert(importBindingOf(callee!) === null, "No provider means no binding");
  assert(resolveDefinition(callee!) === null, "No provider means no definition");
  assert(resolvesToFactory(callee!, "setup", ["lib"]) === false, "No provider is not a factory");
  assert(
    renameReferences(callee!, "next", "anonymous").length === 0,
    "No provider means no rename edits",
  );
}

/** A node from a CLI before 2.1: everything but `equals()`. */
function legacy<N extends object>(node: N): N {
  return new Proxy(node, {
    get: (target, prop) => {
      if (prop === "equals") return undefined;
      const value = Reflect.get(target, prop, target);
      return typeof value === "function" ? value.bind(target) : value;
    },
  });
}

function testSameNodeWithoutEquals() {
  const program = parse<TS>("typescript", "setup();\nother();\n").root();
  const [first, second] = program.findAll({ rule: { kind: "call_expression" } });
  assert(first && second, "Should find both calls");
  assert(sameNode(legacy(first), first), "The same node without equals()");
  assert(!sameNode(legacy(first), second), "Another node without equals()");
  assert(sameNode(first, first) && !sameNode(first, second), "With equals()");
  // importBindingOf compares nodes this way: it doesn't throw on old nodes.
  assert(importBindingOf(legacy(first.field("function")!)) === null, "No binding, no throw");
}

try {
  testMissingProviderDoesNotThrow();
  testSameNodeWithoutEquals();
  console.log("bindings-safe.test.ts: all assertions passed");
} catch (error) {
  console.error(error);
  process.exit(1);
}
