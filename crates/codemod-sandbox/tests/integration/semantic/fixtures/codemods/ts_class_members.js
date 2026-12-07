// Class members: references of a field, method, accessor or constructor
// parameter property include its `this.x` uses in the class and its
// subclasses, and `recv.x` where the receiver is known to be an instance;
// definition on such a use lands on the member.
import { symbols } from "codemod:semantic";
import { equal, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const where = (node) =>
  node.text() +
  "@" +
  node.getRoot().filename().split("/").pop() +
  ":" +
  (node.range().start.line + 1);
const refs = (node) =>
  (symbols("typescript").references.get(node) ?? []).map((e) => where(e.node)).sort();
const definition = (node) =>
  (symbols("typescript").definition.get(node) ?? []).map((d) => where(d.nameNode ?? d.node));
const declared = (root, kind, name) =>
  root.root().find({
    rule: {
      any: [{ kind: "property_identifier" }, { kind: "private_property_identifier" }],
      regex: "^" + name + "$",
      inside: { kind, field: "name" },
    },
  });
const parameterProperty = (root, name) =>
  root.root().find({
    rule: {
      kind: "identifier",
      regex: "^" + name + "$",
      inside: { kind: "required_parameter", has: { kind: "accessibility_modifier" } },
    },
  });
// The property of the member expression `pattern` matches.
const use = (root, pattern) => root.root().find({ rule: { pattern } }).field("property");

const countUses = [
  "count@other.ts:19",
  "count@other.ts:22",
  "count@other.ts:27",
  "count@other.ts:5",
  "count@svc.ts:23",
  "count@svc.ts:26",
  "count@svc.ts:30",
  "count@svc.ts:38",
];

onFile("svc.ts", () => {
  test("a field's references: this in methods, accessors, arrow fields and callbacks; instances and subclasses", (root) => {
    equal(refs(declared(root, "public_field_definition", "count")), countUses);
  });

  test("a method's references", (root) => {
    equal(refs(declared(root, "method_definition", "save")), [
      "save@other.ts:18",
      "save@other.ts:6",
      "save@svc.ts:36",
    ]);
  });

  test("a constructor parameter property's references include this.repo", (root) => {
    equal(refs(parameterProperty(root, "repo")), ["repo@svc.ts:18", "repo@svc.ts:31"]);
  });

  test("a private field's references", (root) => {
    equal(refs(declared(root, "public_field_definition", "#secret")), ["#secret@svc.ts:23"]);
  });

  test("this in a callback is the instance; in an object literal's method or a nested function it is not", (root) => {
    const at = (line) =>
      root
        .root()
        .findAll({ rule: { pattern: "this.count" } })
        .filter((n) => n.range().start.line + 1 === line)
        .map((n) => definition(n.field("property")));
    equal(at(38), [["count@svc.ts:8"]]);
    equal(at(46), [[]]);
    equal(at(50), [[]]);
  });

  test("definition of this.repo is the parameter property", (root) => {
    equal(definition(use(root, "this.repo")), ["repo@svc.ts:14"]);
  });
});

onFile("other.ts", () => {
  test("an inherited member through a subclass's this", (root) => {
    const bump = root
      .root()
      .find({ rule: { kind: "method_definition", has: { field: "name", regex: "^bump$" } } });
    const count = bump.find({ rule: { pattern: "this.count" } }).field("property");
    equal(definition(count), ["count@svc.ts:8"]);
    equal(refs(count), countUses, "references on a use answer for its declaration");
  });

  test("an override answers for itself", (root) => {
    const read = root
      .root()
      .find({ rule: { kind: "method_definition", has: { field: "name", regex: "^read$" } } });
    equal(definition(read.find({ rule: { pattern: "this.count" } }).field("property")), [
      "count@other.ts:11",
    ]);
  });

  test("a parameter declared as the class, and an unknown receiver", (root) => {
    equal(definition(use(root, "other.count")), ["count@svc.ts:8"]);
    equal(definition(use(root, "anything.count")), []);
  });
});
