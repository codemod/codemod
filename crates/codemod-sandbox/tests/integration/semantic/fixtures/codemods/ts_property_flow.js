// Property flow across functions: a read of o.p and the stores into .p of
// the same object in other functions are one hop apart, `via: "field"`.
import { crawl, dataflow } from "codemod:semantic";
import { equal, excludes, includes, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const { sources, uses, returns } = dataflow("typescript");

// "file:line:via:text" for each edge.
const describe = (edges) =>
  (edges ?? []).map(
    (e) =>
      `${e.node.getRoot().filename().split("/").pop()}:${e.node.range().start.line + 1}:${e.via}:${e.node.text()}`,
  );
const fields = (edges) => describe(edges).filter((e) => e.includes(":field:"));
const find = (root, pattern) => {
  const node = root.root().find({ rule: { pattern } });
  if (!node) throw new Error(`${pattern} not found`);
  return node;
};
const inMethod = (root, method, pattern) => {
  const body = root
    .root()
    .find({ rule: { kind: "method_definition", has: { field: "name", regex: `^${method}$` } } });
  return body.find({ rule: { pattern } });
};
const reached = async (lookups, start) =>
  describe([...(await crawl(lookups, start)).values()].filter((e) => e));

onFile("svc.ts", () => {
  test("a method's read sees the store in another method", (root) => {
    equal(fields(sources.get(inMethod(root, "run", "this.limit"))), ["svc.ts:6:field:this.limit"]);
  });

  test("a field initializer is a store", (root) => {
    equal(fields(sources.get(inMethod(root, "run", "this.label"))), [
      'svc.ts:2:field:label = "default"',
    ]);
  });

  test("the store goes on to the reads: this class, a receiver declared as the class", (root) => {
    const store = find(root, "this.limit = n").field("left");
    equal(fields(uses.get(store)).sort(), [
      "other.ts:4:field:svc.limit",
      "svc.ts:10:field:this.limit",
    ]);
    const n = find(root, "this.limit = n").field("right");
    const stored = describe(uses.get(n)).filter((e) => e.includes(":store:"));
    equal(stored, ["svc.ts:6:store:this.limit"], "a store read elsewhere is not a stop");
  });

  test("crawl from the read reaches the stored parameter, and across calls its argument", async (root) => {
    const read = inMethod(root, "run", "this.limit");
    includes(await reached([sources], read), "svc.ts:6:store:n");
    includes(await reached([sources, returns], read), "other.ts:17:parameter:5");
  });

  test("another class's field of the same name is not linked", (root) => {
    equal(fields(sources.get(inMethod(root, "show", "this.limit"))), [
      "svc.ts:15:field:limit = 99",
    ]);
  });
});

onFile("config.ts", () => {
  test("a module-level object written in one function and read in another", (root) => {
    const read = find(root, "return config.debug").find({ rule: { pattern: "config.debug" } });
    equal(fields(sources.get(read)).sort(), [
      "config.ts:1:field:false",
      "config.ts:4:field:config.debug",
    ]);
  });

  test("crawl from a stored value reaches the reads, destructuring included", async (root) => {
    const flag = find(root, "config.debug = flag").field("right");
    const reached_ = await reached([uses], flag);
    includes(reached_, "config.ts:8:field:config.debug");
    includes(reached_, "config.ts:12:field:debug");
  });

  test("two object literals are two objects", (root) => {
    const read = find(root, "b.p");
    equal(fields(sources.get(read)), ["config.ts:17:field:2"]);
    excludes(fields(sources.get(read)), "config.ts:19:field:a.p");
  });
});

onFile("other.ts", () => {
  test("a receiver declared as the class reads its stores", (root) => {
    equal(fields(sources.get(find(root, "svc.limit"))), ["svc.ts:6:field:this.limit"]);
  });

  test("any, and a computed key, do not link", (root) => {
    equal(fields(sources.get(find(root, "x.limit"))), []);
    equal(fields(sources.get(find(root, "svc[k]"))), []);
  });
});
