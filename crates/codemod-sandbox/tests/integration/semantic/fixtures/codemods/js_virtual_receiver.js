import { callGraph, dataflow, symbols } from "codemod:semantic";
import { equal, test } from "./spec.js";
export { run as default } from "./spec.js";

const { callees } = callGraph("javascript");
const { returns } = dataflow("javascript");
const { definition } = symbols("javascript");
const find = (root, pattern) => root.find({ rule: { pattern } });
const file = (node) => node.getRoot().filename().split(/[\\/]/).pop();
const targets = (lookup, node, options) =>
  (lookup.get(node, options) ?? []).map((edge) => file(edge.node));

test("return provenance and member dispatch follow only the selected inherited call", (input) => {
  const root = input.root();
  const real = find(root, "instance.publicJwk()");
  const lookalike = find(root, "new LocalLookalike().publicJwk()");
  const decoy = find(root, "new Decoy().publicJwk()");
  const uncertain = find(root, "rebound.publicJwk()");
  const base = callees.get(real)[0].node;
  equal(file(base), "base.js");
  const inner = find(base, "this.keyObject()");
  const exported = find(base, "this.keyObject().export($$$)");
  const member = exported.field("function").field("property");
  const privateRead = returns.get(real)[0].node;

  equal(targets(callees, inner), ["base.js"]);
  equal(targets(callees, exported), []);
  equal(targets(definition, member), []);
  for (const from of [real, lookalike, real.key()]) {
    const local = from === lookalike;
    const options = { from };
    equal(targets(callees, inner, options), ["main.js"]);
    const returned = returns.get(inner, options)[0].node;
    equal(returned.kind(), local ? "object" : "call_expression");
    if (!local) equal(returned.text(), "makeKey()");
    equal(targets(callees, returned), local ? [] : ["provider.js"]);
    equal(targets(callees, exported, options), [local ? "main.js" : "provider.js"]);
    equal(targets(definition, member, options), [local ? "main.js" : "provider.js"]);
    equal(targets(returns, privateRead, options), ["base.js"]);
  }
  for (const from of [decoy, uncertain]) {
    equal(targets(callees, exported, { from }), []);
    equal(targets(definition, member, { from }), []);
  }
  equal(targets(callees, exported), []);
  equal(targets(definition, member), []);
});

test("a concrete override can supply a library's declared return type", (input) => {
  const from = find(input.root(), "new NodeKey().publicJwk()");
  const base = callees.get(from)[0].node;
  const inner = find(base, "this.keyObject()");
  const exported = find(base, "this.keyObject().export($$$)");
  const member = exported.field("function").field("property");
  const result = returns.get(inner, { from })[0].node;
  equal(result.text(), 'createPublicKey("pem")');
  equal(targets(definition, result.field("function")), ["node-crypto.d.ts"]);
  equal(targets(definition, member, { from }), ["node-crypto.d.ts"]);
  equal(targets(callees, exported, { from }), ["node-crypto.d.ts"]);
});
