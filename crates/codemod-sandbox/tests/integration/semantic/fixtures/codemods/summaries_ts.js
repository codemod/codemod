// Values followed across calls with function summaries, TypeScript, in
// workspace scope: app.ts calls into lib.ts.
import { crawl, dataflow } from "codemod:semantic";
import { excludes, includes, test } from "./spec.js";
export { run as default } from "./spec.js";

const { sources, uses, calls, returns } = dataflow("typescript");

// "file:kind:via[:stop]:text" for each edge.
const describe = (edges) =>
  (edges ?? []).map(
    (e) =>
      `${e.node.getRoot().filename().split("/").pop()}:${e.kind}:${e.via}${e.stop ? ":stop" : ""}:${e.node.text()}`,
  );
const textOf = (described) => described.map((e) => e.split(":").pop());
const find = (root, pattern) => {
  const node = root.root().find({ rule: { pattern } });
  if (!node) throw new Error(`${pattern} not found`);
  return node;
};
const named = (root, pattern, name) => {
  const node = find(root, pattern).find({ rule: { kind: "identifier", regex: `^${name}$` } });
  if (!node) throw new Error(`${name} not found in ${pattern}`);
  return node;
};
// The argument edge of `user` in the call `pattern`: ":stop" when the
// callee's result can't carry it.
const argument = (root, pattern) =>
  describe(uses.get(named(root, pattern, "user")))
    .filter((e) => e.includes(":argument"))
    .map((e) => (e.includes(":stop:") ? "stop" : "carries"));
const reached = async (lookups, start) =>
  describe([...(await crawl(lookups, start)).values()].filter((e) => e));

test("a value passed by one caller does not return to another caller", async (root) => {
  const fromA = await reached([uses, calls], find(root, "req.body.a"));
  includes(textOf(fromA), "a");
  excludes(textOf(fromA), "b");
});

test("crawling uses with calls steps into the callee", async (root) => {
  const fromA = await reached([uses, calls], find(root, "req.body.a"));
  includes(fromA, "lib.ts:parameter:parameter:value");
});

test("a value's sources do not come from another caller", async (root) => {
  const intoLog = await reached([sources, returns], named(root, "log(b)", "b"));
  includes(textOf(intoLog), '"b-literal"');
  excludes(textOf(intoLog), "req.body.a");
});

const cases = [
  ["an argument the callee doesn't return is marked stop", "audit(user)", "stop"],
  ["an argument the callee returns is not marked stop", "first(user, 1)", "carries"],
  ["only the argument at the returned position carries", "first(1, user)", "stop"],
  ["a value stored in a local object that is returned comes back", "wrap(user)", "carries"],
  ["a value stored outside the callee does not come back", "save(user)", "stop"],
  ["a closure that returns the parameter carries it", "later(user)", "carries"],
  ["a rest parameter takes the extra arguments", "rest(1, user)", "carries"],
  ["a generator's yielded values come out through its result", "yielded(user)", "carries"],
  ["a value added to a local list by a method comes back with it", "pushed(user)", "carries"],
];
for (const [name, call, expected] of cases) {
  test(name, (root) => {
    const edges = argument(root, call);
    if (edges.length !== 1 || edges[0] !== expected) {
      throw new Error(`${call}: expected [${expected}], got ${JSON.stringify(edges)}`);
    }
  });
}

test("a rest parameter's values come from the extra arguments", (root) => {
  const into = describe(calls.get(named(root, "rest(1, user)", "user")));
  includes(into, "lib.ts:parameter:parameter:values");
});

test("a call's sources are the arguments that come back", (root) => {
  const texts = textOf(describe(sources.get(find(root, "first(1, user)"))));
  includes(texts, "1");
  excludes(texts, "user");
});

test("a call's returns are the callee's returned values", (root) => {
  const from = describe(returns.get(find(root, "first(1, user)")));
  if (!from.some((e) => e.startsWith("lib.ts:") && e.endsWith(":return:a"))) {
    throw new Error(`no first's returned a in ${JSON.stringify(from)}`);
  }
});

test("a parameter's returns are every caller's argument", (root) => {
  const value = calls.get(find(root, "req.body.a")).find((e) => e.via === "parameter").node;
  const texts = textOf(describe(returns.get(value)));
  includes(texts, "req.body.a");
  includes(texts, '"b-literal"');
});

test("a call to a function in the same file steps into it", (root) => {
  includes(
    describe(calls.get(named(root, "local(user)", "user"))),
    "app.ts:parameter:parameter:text",
  );
});

test("uses alone stays in the function", (root) => {
  const edges = describe(uses.get(named(root, "local(user)", "user")));
  excludes(
    edges.map((e) => e.includes(":parameter:parameter:")),
    true,
  );
});
