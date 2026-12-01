// Values followed across calls with function summaries, Python, in
// workspace scope: app.py calls into lib.py.
import { crawl, dataflow } from "codemod:ast-grep";
import { excludes, includes, test } from "./spec.js";
export { run as default } from "./spec.js";

const { sources, uses, calls, returns } = dataflow("python");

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
// The argument edge of `user` in the call `pattern`: "stop" when the
// callee's result can't carry it.
const argument = (root, pattern) =>
  describe(uses.get(named(root, pattern, "user")))
    .filter((e) => e.includes(":argument"))
    .map((e) => (e.includes(":stop:") ? "stop" : "carries"));
const reached = async (lookups, start) =>
  describe([...(await crawl(lookups, start)).values()].filter((e) => e));

test("a value passed by one caller does not return to another caller", async (root) => {
  const fromA = textOf(await reached([uses, calls], find(root, "request.args")));
  includes(fromA, "a");
  excludes(fromA, "b");
});

test("crawling uses with calls steps into the callee", async (root) => {
  includes(
    await reached([uses, calls], find(root, "request.args")),
    "lib.py:parameter:parameter:value",
  );
});

test("a value's sources do not come from another caller", async (root) => {
  const intoLog = textOf(await reached([sources, returns], named(root, "log(b)", "b")));
  includes(intoLog, '"b-literal"');
  excludes(intoLog, "request.args");
});

const cases = [
  ["an argument the callee doesn't return is marked stop", "audit(user)", "stop"],
  ["an argument the callee returns is not marked stop", "first(user, 1)", "carries"],
  ["only the argument at the returned position carries", "first(1, user)", "stop"],
  ["a keyword argument lands on the parameter of that name", "by_name(1, b=user)", "carries"],
  ["a positional argument before a keyword lands by position", "by_name(user, b=2)", "stop"],
  ["*args takes the extra positional arguments", "collect(1, user)", "carries"],
  ["**kwargs takes the unnamed keyword arguments", "options(x=user)", "carries"],
  ["a constructor's result carries its arguments", "Repo(user)", "carries"],
  ["a method's self is skipped when arguments land", "repo.get(user)", "carries"],
  ["a static method has no self", "Repo.same(user)", "carries"],
  ["a value stored outside the callee does not come back", "save(user)", "stop"],
  ["a generator's yielded values come out through its result", "yielded(user)", "carries"],
  ["a value added to a local list by a method comes back with it", "appended(user)", "carries"],
];
for (const [name, call, expected] of cases) {
  test(name, (root) => {
    const edges = argument(root, call);
    if (edges.length !== 1 || edges[0] !== expected) {
      throw new Error(`${call}: expected [${expected}], got ${JSON.stringify(edges)}`);
    }
  });
}

test("a call's sources are the arguments that come back", (root) => {
  const texts = textOf(describe(sources.get(find(root, "first(1, user)"))));
  includes(texts, "1");
  excludes(texts, "user");
});

test("a call's returns are the callee's returned values", (root) => {
  const from = describe(returns.get(find(root, "first(1, user)")));
  if (!from.some((e) => e.startsWith("lib.py:") && e.endsWith(":return:a"))) {
    throw new Error(`no first's returned a in ${JSON.stringify(from)}`);
  }
});

test("a parameter's returns are every caller's argument", (root) => {
  const value = calls.get(find(root, "request.args")).find((e) => e.via === "parameter").node;
  const texts = textOf(describe(returns.get(value)));
  includes(texts, "request.args");
  includes(texts, '"b-literal"');
});

test("a call to a function in the same file steps into it", (root) => {
  includes(
    describe(calls.get(named(root, "local(user)", "user"))),
    "app.py:parameter:parameter:text",
  );
});

test("uses alone stays in the function", (root) => {
  const edges = describe(uses.get(named(root, "local(user)", "user")));
  excludes(
    edges.map((e) => e.includes(":parameter:parameter:")),
    true,
  );
});
