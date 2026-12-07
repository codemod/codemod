// dataflow(lang, { throughCalls: "values" }): values go through calls that
// pass them on (string methods, formatting, a local wrapper) and into the
// list a method adds them to, not through a constructor or an unknown call.
import { crawl, dataflow } from "codemod:semantic";
import { excludes, includes, test, throws } from "./spec.js";
export { run as default } from "./spec.js";

const all = dataflow("python");
const values = dataflow("python", { throughCalls: "values" });
const none = dataflow("python", { throughCalls: false });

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

test("an ORM create does not pass the value on to what it makes", async (root) => {
  const from = find(root, "profile.shipping_address");
  includes(await reached(all.uses, from), "order.total");
  const found = await reached(values.uses, from);
  excludes(found, "order.total");
  includes(found, "Order.objects.create(shipping_address=profile.shipping_address)");
});

test("a constructor does not pass the value on", async (root) => {
  const addr = named(root, "CustomerProfile(addr)", "addr");
  includes(await reached(all.uses, addr), "built");
  excludes(await reached(values.uses, addr), "built");
});

test("string methods, format and join pass the value on", async (root) => {
  const email = find(root, "user.email");
  includes(await reached(values.uses, email), "email");
  excludes(await reached(none.uses, email), "email");
  includes(await reached(values.uses, named(root, '", ".join(names)', "names")), "joined");
  includes(await reached(values.uses, named(root, '"{}".format(raw)', "raw")), "text");
});

test("a wrapper in another module passes the value on", async (root) => {
  includes(await reached(values.uses, named(root, "clean(dirty)", "dirty")), "cleaned");
  includes(
    await reached(values.sources, named(root, "cleaned = clean(dirty)", "cleaned")),
    "dirty",
  );
});

test("payload.get(...).strip() goes on from the call", async (root) => {
  const payload = named(root, 'payload.get("query", "")', "payload");
  includes(await reached(values.uses, payload), "query");
  excludes(await reached(none.uses, payload), "query");
});

test("a value appended to a list reaches where the list goes", async (root) => {
  const query = named(root, '{"role": "user", "content": query}', "query");
  const found = await reached(values.uses, query);
  includes(found, "client.chat(prompt_messages)");
  excludes(await reached(all.uses, query), "client.chat(prompt_messages)");
  const mutate = (values.uses.get(find(root, '{"role": "user", "content": query}')) ?? []).filter(
    (e) => e.via === "mutate",
  );
  includes(
    mutate.map((e) => e.node.text()),
    "prompt_messages",
  );
  const argument = named(root, "client.chat(prompt_messages)", "prompt_messages");
  includes(await reached(values.sources, argument), '{"role": "user", "content": query}');
});

test("throughCalls takes true, false or values", async () => {
  await throws(() => dataflow("python", { throughCalls: "all" }), 'true, false or "values"');
  await throws(() => dataflow("python", { through: true }), "unknown option `through`");
});
