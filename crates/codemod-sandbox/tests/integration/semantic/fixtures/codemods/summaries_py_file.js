// Values followed across calls with function summaries, Python, in
// file scope: lib.py, which app.py calls into, is out of reach.
import { dataflow } from "codemod:semantic";
import { excludes, includes, test } from "./spec.js";
export { run as default } from "./spec.js";

const { uses, calls, returns } = dataflow("python");

const describe = (edges) =>
  (edges ?? []).map(
    (e) =>
      `${e.node.getRoot().filename().split("/").pop()}:${e.kind}:${e.via}${e.stop ? ":stop" : ""}:${e.node.text()}`,
  );
const find = (root, pattern) => {
  const node = root.root().find({ rule: { pattern } });
  if (!node) throw new Error(`${pattern} not found`);
  return node;
};
const user = (root, pattern) =>
  find(root, pattern).find({ rule: { kind: "identifier", regex: "^user$" } });

test("no step leaves the file", (root) => {
  const all = [
    ...describe(calls.get(find(root, "request.args"))),
    ...describe(returns.get(find(root, 'identity("b-literal")'))),
  ];
  excludes(
    all.map((e) => e.split(":")[0]),
    "lib.py",
  );
});

test("a call into another file carries every argument", (root) => {
  const edges = describe(uses.get(user(root, "audit(user)"))).filter((e) =>
    e.includes(":argument"),
  );
  excludes(
    edges.map((e) => e.includes(":stop:")),
    true,
  );
});

test("a call to a function in the same file steps into it", (root) => {
  includes(describe(calls.get(user(root, "local(user)"))), "app.py:parameter:parameter:text");
});

test("uses alone stays in the function", (root) => {
  const edges = describe(uses.get(user(root, "local(user)")));
  excludes(
    edges.map((e) => e.includes(":parameter:parameter:")),
    true,
  );
});
