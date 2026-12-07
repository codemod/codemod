// dataflow(lang, { throughCalls: "values" }): values go through calls that
// pass them on (string methods, a local wrapper) and into the array a
// method adds them to, not through `new` or an unknown call.
import { crawl, dataflow } from "codemod:semantic";
import { excludes, includes, test } from "./spec.js";
export { run as default } from "./spec.js";

const all = dataflow("typescript");
const values = dataflow("typescript", { throughCalls: "values" });
const none = dataflow("typescript", { throughCalls: false });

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
const reached = async (lookup, start) =>
  [...(await crawl(lookup, start)).keys()].map((node) => node.text());

test("an unknown create does not pass the value on to what it makes", async (root) => {
  const from = find(root, "profile.shippingAddress");
  includes(await reached(all.uses, from), "order.total");
  excludes(await reached(values.uses, from), "order.total");
});

test("new does not pass the value on", async (root) => {
  const addr = named(root, "new CustomerProfile(addr)", "addr");
  includes(await reached(all.uses, addr), "built");
  excludes(await reached(values.uses, addr), "built");
});

test("string methods and join pass the value on", async (root) => {
  const email = find(root, "user.email");
  includes(await reached(values.uses, email), "email");
  excludes(await reached(none.uses, email), "email");
  includes(await reached(values.uses, named(root, '[first, "x"]', "first")), "joined");
});

test("a wrapper in another module passes the value on", async (root) => {
  includes(await reached(values.uses, named(root, "clean(dirty)", "dirty")), "cleaned");
});

test("payload.get(...) then trim goes on from the call", async (root) => {
  const payload = named(root, 'payload.get("query")', "payload");
  includes(await reached(values.uses, payload), "query");
  excludes(await reached(none.uses, payload), "query");
});

test("a value pushed to an array reaches where the array goes", async (root) => {
  const query = named(root, '{ role: "user", content: query }', "query");
  includes(await reached(values.uses, query), "client.chat(promptMessages)");
  excludes(await reached(all.uses, query), "client.chat(promptMessages)");
  const argument = named(root, "client.chat(promptMessages)", "promptMessages");
  includes(await reached(values.sources, argument), "query");
});
