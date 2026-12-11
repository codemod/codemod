// Data flow and the call graph in JavaScript: the sources and uses lookups,
// crawls over them, mutations(), the callees and callers lookups, node
// identity, and the errors a mistaken query throws.
import { parse } from "codemod:ast-grep";
import { callGraph, crawl, dataflow, mutations, symbols } from "codemod:semantic";
import { equal, excludes, includes, onFile, test, throws } from "./spec.js";
export { run as default } from "./spec.js";

const find = (root, pattern) => {
  const node = root.root().find({ rule: { pattern } });
  if (!node) throw new Error(pattern + " not found");
  return node;
};
const argsOf = (root, pattern) =>
  find(root, pattern)
    .field("arguments")
    .children()
    .filter((n) => n.isNamed());
const argOf = (root, pattern) => argsOf(root, pattern)[0];

onFile("aggregates.js", () => {
  const site = (root, name) => find(root, `$CALL("${name}")`);
  test("a shared argument carries stores, but a different or rebound context does not", async (root) => {
    const { callees, callers } = callGraph("javascript");
    const methods = find(root, "class Printer { $$$ }").findAll({
      rule: { kind: "method_definition" },
    });
    const expect = (name, target) => {
      equal(
        (callees.get(site(root, name)) ?? []).map((edge) => edge.node.equals(target)),
        [true],
      );
      includes(
        (callers.get(target) ?? []).map((edge) => edge.site.text()),
        site(root, name).text(),
      );
    };
    expect("shared", methods[0]);
    expect("static", methods[1]);
    const decoy = find(root, "class Preview { $$$ }").find({ rule: { kind: "method_definition" } });
    expect("other-context", decoy);
    for (const name of ["unknown", "rebound"]) {
      equal(callees.get(site(root, name)) ?? [], [], name);
    }
    const store = find(root, "context.printer = new Printer()").field("right");
    const shared = find(root, "request.printer.emit($$$)").field("function").field("object");
    const { calls, returns, sources, uses } = dataflow("javascript");
    equal((await crawl([uses, calls], store)).has(shared), true);
    equal((await crawl([sources, returns], shared)).has(store), true);
  });

  test("only the selected registry function is called through a constant key", (root) => {
    const { callees, callers } = callGraph("javascript");
    for (const [name, pattern] of [
      ["selected", "function launch() {}"],
      ["object-selected", "function ignore() {}"],
    ]) {
      const fn = find(root, pattern);
      equal(
        (callees.get(site(root, name)) ?? []).map((edge) => edge.node.equals(fn)),
        [true],
      );
      equal(
        (callers.get(fn) ?? [])
          .filter((edge) => edge.via !== "callback")
          .map((edge) => edge.site.equals(site(root, name))),
        [true],
      );
    }
    for (const name of ["unknown-key", "unknown-registry"]) {
      equal(callees.get(site(root, name)) ?? [], [], name);
    }
  });

  test("an awaited tuple and ordered object copies carry only the selected member", async (root) => {
    const { callees, callers } = callGraph("javascript");
    const printer = find(root, "class Printer { $$$ }").find({
      rule: { kind: "method_definition" },
    });
    const preview = find(root, "class Preview { $$$ }").find({
      rule: { kind: "method_definition" },
    });
    for (const [name, fn] of [
      ["tuple", printer],
      ["assign", printer],
      ["spread", printer],
      ["assign-overwrite", preview],
    ]) {
      const call = site(root, name);
      equal(
        (callees.get(call) ?? []).map((edge) => edge.node.equals(fn)),
        [true],
        name,
      );
      includes(
        (callers.get(fn) ?? []).map((edge) => edge.site.text()),
        call.text(),
      );
    }
    for (const name of ["overwritten", "unknown-spread", "other-all", "unawaited", "edited-copy"]) {
      equal(callees.get(site(root, name)) ?? [], [], name);
    }
    const source = find(root, "return { device: new Printer() };").find("new Printer()");
    const getReceiver = (name) => site(root, name).field("function").field("object");
    const { calls, returns } = dataflow("javascript");
    for (const name of ["assign", "spread"]) {
      const member = getReceiver(name);
      equal(
        (returns.get(member) ?? []).map((edge) => edge.node.equals(source)),
        [true],
      );
      equal(
        (calls.get(source) ?? []).some((edge) => edge.node.equals(member)),
        true,
      );
    }
    const tuple = find(root, "const [, $RESULT] = await Promise.all($$$)").find("result");
    equal(
      (returns.get(tuple) ?? []).some((edge) => edge.node.text() === "make()"),
      true,
    );
  });

  test("owned descriptors and awaited argument spreads resolve the selected driver", async (root) => {
    const { callees, callers } = callGraph("javascript");
    const driver = find(root, "return class Driver { $$$ };").findAll({
      rule: { kind: "method_definition" },
    });
    const decoy = find(root, "class Preview { $$$ }").find({ rule: { kind: "method_definition" } });
    for (const [name, expected] of [
      ["lazy-descriptor", driver[0]],
      ["lazy-static", driver[1]],
      ["descriptor-decoy", decoy],
      ["array-assign", driver[0]],
      ["array-overwrite", decoy],
    ]) {
      const call = site(root, name);
      equal(
        (callees.get(call) ?? []).map((edge) => edge.node.equals(expected)),
        [true],
        name,
      );
      includes(
        (callers.get(expected) ?? []).map((edge) => edge.site.text()),
        call.text(),
      );
    }
    for (const name of [
      "descriptor-rebound",
      "descriptor-shadow",
      "array-unknown",
      "array-mutated",
      "array-shadow",
    ]) {
      equal(callees.get(site(root, name)) ?? [], [], name);
    }
    const source = find(root, "const device = new engine.Driver();").find("new engine.Driver()");
    const member = site(root, "array-assign").field("function").field("object");
    const { uses, calls, sources, returns } = dataflow("javascript");
    equal((await crawl([uses, calls], source)).has(member), true);
    equal((await crawl([sources, returns], member)).has(source), true);
  });
});

// Each edge as kind:text, with ! for a boundary, sorted.
const describe = (edges) =>
  edges.map((e) => e.kind + ":" + e.node.text() + (e.boundary ? "!" : "")).sort();
// Every edge a crawl of the sources lookup reached (the start maps to null).
const sourcesOf = async (node, options) =>
  [...(await crawl(dataflow("javascript").sources, node, options)).values()].filter((e) => e);

// A function's name: its own, or the name it is bound to.
function nameOf(fn) {
  const own = fn.field("name");
  if (own) return own.text();
  const parent = fn.parent();
  const bound = parent && (parent.field("name") || parent.field("key"));
  return bound ? bound.text() : "<anonymous>";
}
const basename = (path) => path.split("/").pop();
// Hops back to the start along `from`.
function depthOf(reached, node) {
  let depth = 0;
  for (let edge = reached.get(node); edge; edge = reached.get(edge.from)) depth++;
  return depth;
}
// Each reached node as name:via:depth, sorted.
const walk = (reached) =>
  [...reached]
    .filter(([, edge]) => edge)
    .map(([node, edge]) => nameOf(node) + ":" + edge.via + ":" + depthOf(reached, node))
    .sort();

onFile("receivers.js", () => {
  test("escaping bound registry handlers retain exact receivers", (root) => {
    const { callees } = callGraph("javascript");
    const { definition } = symbols("javascript");
    const method = (owner, name) =>
      find(root, `class ${owner} { $$$ }`)
        .findAll({ rule: { kind: "method_definition" } })
        .find((node) => node.field("name")?.text() === name);
    const at = (marker) => find(root, `$CALL("${marker}")`);

    for (const [marker, expected] of [
      ["registered", method("Work", "run")],
      ["lookalike", method("Preview", "run")],
    ]) {
      const call = at(marker);
      equal(
        (callees.get(call) ?? []).map((e) => e.node.equals(expected)),
        [true],
        marker,
      );
      const name = call.field("function").field("property");
      equal(
        (definition.get(name) ?? []).map((e) => e.node.equals(expected.field("name"))),
        [true],
        marker,
      );
    }
    for (const marker of ["unregistered", "parked"]) {
      equal(callees.get(at(marker)) ?? [], [], marker);
    }
  });
});

onFile("wrappers.js", () => {
  test("a bound local entry only reaches the selected callable and positional inputs", (root) => {
    const { callers, callees } = callGraph("javascript");
    const call = find(root, "launch(message)");
    const fn = find(root, "function fire($$$) { $$$ }");
    equal(
      (callees.get(call) ?? []).map((e) => e.node.equals(fn)),
      [true],
    );
    equal(
      (callers.get(fn) ?? []).map((e) => e.site.equals(call)),
      [true],
    );
    const { returns } = dataflow("javascript");
    for (const [parameter, index, text] of [
      ["owner", 0, '"captured"'],
      ["message", 1, "message"],
    ]) {
      const param = fn
        .field("parameters")
        .children()
        .find((n) => n.text() === parameter);
      equal(
        (returns.get(param) ?? [])
          .filter((e) => e.crossing === "out")
          .map((e) => [e.node.text(), e.index]),
        [[text, index]],
      );
    }
  });

  test("binding this resolves a destructured class getter only on the known receiver", (root) => {
    const { callees, callers } = callGraph("javascript");
    const issue = root
      .root()
      .findAll({ rule: { kind: "method_definition" } })
      .find((n) => n.field("name")?.text() === "issue");
    const call = find(root, 'new Job().issue("rendered")');
    equal(
      (callees.get(call) ?? []).map((e) => e.node.equals(issue)),
      [true],
    );
    equal(
      (callers.get(issue) ?? []).map((e) => e.site.equals(call)),
      [true],
    );
    equal(callees.get(find(root, 'new ctx.service.Job().issue("unresolved")')) ?? [], []);
    const capture = argOf(root, "render.bind(receiver)");
    const { calls } = dataflow("javascript");
    equal(
      (calls.get(capture) ?? []).filter((e) => e.via === "receiver").map((e) => e.node.text()),
      ["this"],
    );
  });

  test("a keyed receiver in an overwrite RHS comes from its earlier store", async (root) => {
    const call = find(root, 'output.current.finish("during")');
    const member = call.field("function");
    const receiver = member.field("object");
    const definition = symbols("javascript").definition.get(member.field("property"));
    equal(
      definition.map((edge) => edge.node.parent().parent().parent().field("name").text()),
      ["Task"],
    );
    const { sources, returns } = dataflow("javascript");
    const reached = await crawl([sources, returns], receiver);
    equal(reached.has(find(root, 'new Task("before")')), true);
    equal(reached.has(call), false);
    equal(reached.has(find(root, 'new DifferentTask("other")')), false);
    const { callees } = callGraph("javascript");
    equal(callees.get(call)?.length, 1);
    equal(callees.get(find(root, 'output.current.finish("unknown")')) ?? [], []);
  });
});

onFile("server.js", () => {
  const handler = (root) => root.root().find({ rule: { kind: "function_declaration" } });
  // query("select … " + id, limit): limit is assigned 10, then Number(req.query.limit).
  const limit = (root) => argsOf(root, "query($$$ARGS)")[1];
  const sql = (root) => argsOf(root, "query($$$ARGS)")[0];

  test("sources of a reassigned variable include every value assigned to it", async (root) => {
    const found = describe(await sourcesOf(limit(root)));
    includes(found, "variable:limit");
    includes(found, "literal:10");
    includes(found, "call:Number(req.query.limit)!");
  });

  test("sources go on into a call's arguments, to the parameter", async (root) => {
    const found = describe(await sourcesOf(limit(root)));
    includes(found, "member:req.query.limit");
    includes(found, "parameter:req!");
  });

  test("sources leave out values the argument never came from", async (root) => {
    equal(
      (await sourcesOf(limit(root))).filter((e) => e.name === "res"),
      [],
    );
    excludes(describe(await sourcesOf(sql(root))).join(), "req.body");
  });

  test("the nearest source comes first, reached from the start", async (root) => {
    const [first] = await sourcesOf(limit(root));
    equal([first.kind, first.via, first.from.equals(limit(root))], ["variable", "read", true]);
  });

  test("a parameter edge names the parameter and its index", async (root) => {
    const param = (await sourcesOf(limit(root))).find((e) => e.kind === "parameter");
    equal([param.name, param.index], ["req", 0]);
  });

  test("stopAt a call ends the trail there", async (root) => {
    const calls = (await sourcesOf(limit(root)))
      .filter((e) => e.kind === "call")
      .map((e) => e.node);
    const found = describe(await sourcesOf(limit(root), { stopAt: calls }));
    includes(found, "call:Number(req.query.limit)!");
    excludes(found, "parameter:req!");
  });

  test("sources of a string built by concatenation reach the parameter", async (root) => {
    const found = describe(await sourcesOf(sql(root)));
    includes(found, "member:req.params.id");
    includes(found, "parameter:req!");
    excludes(found.join(), "call:");
  });

  // Every call receiving a value derived from req.body: the argument edges
  // leaving the nodes a crawl of uses walked through.
  async function callsReceiving(root, { throughCalls }) {
    const { uses } = dataflow("javascript");
    const body = find(root, "req.body");
    let reached = await crawl(uses, body);
    let stops = [];
    if (!throughCalls) {
      stops = [...reached.values()].filter((e) => e?.via === "argument").map((e) => e.node);
      reached = await crawl(uses, body, { stopAt: stops });
    }
    const calls = new Set();
    for (const node of reached.keys()) {
      if (stops.some((stop) => stop.equals(node))) continue;
      for (const edge of uses.get(node) ?? []) {
        if (edge.via === "argument") calls.add(edge.node.text() + "#" + edge.index);
      }
    }
    return [...calls].sort();
  }

  test("uses pass a value on through what a call returns", async (root) => {
    equal(await callsReceiving(root, { throughCalls: true }), [
      "createUser(label, email)#0",
      "createUser(label, email)#1",
      "log(user)#0",
      "res.json(user)#0",
    ]);
  });

  test("stopAt the receiving calls leaves only the direct receivers", async (root) => {
    equal(await callsReceiving(root, { throughCalls: false }), [
      "createUser(label, email)#0",
      "createUser(label, email)#1",
    ]);
  });

  test("callees are the workspace functions called, not built-ins", (root) => {
    equal(
      callGraph("javascript")
        .callees.get(handler(root))
        .map((e) => nameOf(e.node) + "@" + basename(e.node.getRoot().filename()))
        .sort(),
      ["createUser@users.js", "query@db.js"],
    );
  });

  test("a crawl of callees reaches every function called, with how and how deep", async (root) => {
    const reached = await crawl(callGraph("javascript").callees, handler(root));
    equal(walk(reached), [
      "connect:direct:2",
      "createUser:direct:1",
      "normalize:callback:2",
      "query:direct:1",
      "save:method:2",
      "validate:direct:2",
    ]);
  });

  test("a callee imported through a barrel is its declaration, with the call site", (root) => {
    const edge = callGraph("javascript")
      .callees.get(handler(root))
      .find((e) => nameOf(e.node) === "createUser");
    equal(
      [edge.node.kind(), basename(edge.node.getRoot().filename()), edge.site.text()],
      ["arrow_function", "users.js", "createUser(label, email)"],
    );
  });

  // connect() in db.js, as called from save.
  const connectCall = async (root) => {
    const reached = await crawl(callGraph("javascript").callees, handler(root));
    const save = [...reached.keys()].find((node) => nameOf(node) === "save");
    return save.find({ rule: { pattern: "connect()" } });
  };

  test("a crawl of callers reaches each caller once, at its shortest depth", async (root) => {
    const up = await crawl(callGraph("javascript").callers, await connectCall(root));
    equal(
      [...up]
        .filter(([, edge]) => edge)
        .map(([node]) => nameOf(node) + ":" + depthOf(up, node))
        .sort(),
      ["createUser:2", "handler:2", "query:1", "save:1"],
    );
  });

  test("callers keep an edge the crawl reached a shorter way", async (root) => {
    const { callers } = callGraph("javascript");
    const up = await crawl(callers, await connectCall(root));
    const createUser = [...up.keys()].find((node) => nameOf(node) === "createUser");
    equal(
      callers.get(createUser).map((e) => nameOf(e.node)),
      ["handler"],
    );
  });

  test("edge.from on a callers crawl is the function each caller was reached from", async (root) => {
    const { callees, callers } = callGraph("javascript");
    const fromCall = await crawl(callees, find(root, "query($$$ARGS)"));
    const connect = [...fromCall.keys()].find(
      (node) => fromCall.get(node) && nameOf(node) === "connect",
    );
    const pairs = [...(await crawl(callers, connect))]
      .filter(([, edge]) => edge)
      .map(([node, edge]) => nameOf(node) + "->" + nameOf(edge.from));
    includes(pairs, "query->connect");
    includes(pairs, "handler->query");
  });

  test("stopAt a callback lists it and walks the rest as before", async (root) => {
    const { callees } = callGraph("javascript");
    const all = await crawl(callees, handler(root));
    const callbacks = [...all].filter(([, e]) => e?.via === "callback").map(([node]) => node);
    equal(callbacks.map(nameOf), ["normalize"]);
    equal(walk(await crawl(callees, handler(root), { stopAt: callbacks })), walk(all));
  });

  test("stopAt a method call does not walk past it", async (root) => {
    const { callees } = callGraph("javascript");
    const all = await crawl(callees, handler(root));
    const methods = [...all].filter(([, e]) => e?.via === "method").map(([node]) => node);
    const stopped = await crawl(callees, handler(root), { stopAt: methods });
    includes(walk(stopped), "save:method:2");
    // connect is reached from query only, not through save.
    const connect = [...stopped.keys()].find((node) => nameOf(node) === "connect");
    equal([nameOf(stopped.get(connect).from), depthOf(stopped, connect)], ["query", 2]);
  });

  // The variable `limit`, as a crawl from the argument reaches it, and as declared.
  const limitTwice = async (root) => {
    const reached = await sourcesOf(limit(root));
    const viaFlow = reached.find((e) => e.kind === "variable").node;
    const declared = find(root, "let limit = 10").find({ rule: { kind: "identifier" } });
    return [viaFlow, declared];
  };

  test("the same node from two answers is equal, with the same key, but not identical", async (root) => {
    const [viaFlow, declared] = await limitTwice(root);
    equal(
      [viaFlow === declared, viaFlow.equals(declared), viaFlow.key() === declared.key()],
      [false, true, true],
    );
  });

  test("equals is false for another node and for a non-node", async (root) => {
    const [viaFlow] = await limitTwice(root);
    equal([viaFlow.equals(limit(root)), viaFlow.equals("limit")], [false, false]);
  });

  test("nodeByKey finds the node a key names, of the key's kind", (root) => {
    const json = find(root, "res.json(user)");
    equal(root.nodeByKey(json.key()).equals(json), true, "a call");
    equal(root.nodeByKey(json.parent().key()).kind(), "expression_statement", "same start");
  });

  test("nodeByKey answers null for another file's key", (root) => {
    const key = find(root, "res.json(user)").key().replace("server.js", "other.js");
    equal(root.nodeByKey(key), null);
  });

  test("a key naming a file outside the target is refused, not read", async (root) => {
    const parts = find(root, "res.json(user)").key().split(":");
    const kind = parts.pop();
    const range = parts.pop();
    const { callees } = callGraph("javascript");
    for (const file of ["../server.js", "/etc/hosts", `${parts.join(":")}/../../server.js`]) {
      await throws(() => callees.get(`${file}:${range}:${kind}`), "the file is outside the target");
    }
  });

  test("nodeByKey rejects a string that is not a key", async (root) => {
    await throws(() => root.nodeByKey("not a key"), "is not a node.key()");
  });

  test("contains holds for nodes inside, across answers, and for the node itself", async (root) => {
    const [viaFlow] = await limitTwice(root);
    const call = find(root, "query($$$ARGS)");
    const json = find(root, "res.json(user)");
    equal(
      [
        handler(root).contains(call),
        call.contains(handler(root)),
        handler(root).contains(viaFlow),
        json.contains(json),
      ],
      [true, false, true, true],
    );
  });

  test("crawl starts at a node or a key, not a name", async () => {
    await throws(
      () => crawl(dataflow("javascript").sources, "req"),
      '"req" is not a node or a node.key()',
    );
  });

  test("edge.from leads back to the start, which has no edge", async (root) => {
    const reached = await crawl(dataflow("javascript").sources, limit(root));
    const path = [];
    for (
      let e = [...reached.values()].find((e) => e?.kind === "parameter");
      e;
      e = reached.get(e.from)
    ) {
      path.push(e);
    }
    equal(
      path.slice(0, -1).every((e, i) => e.from.equals(path[i + 1].node)),
      true,
      "each step",
    );
    equal(path[path.length - 1].from.equals(limit(root)), true, "ends at the start");
    equal(reached.get(limit(root)), null, "the start");
  });
});

onFile("cart.js", () => {
  const declared = (root, name) =>
    root
      .root()
      .find({
        rule: { kind: "variable_declarator", has: { field: "name", regex: "^" + name + "$" } },
      })
      .field("name");
  const audit = (root) => find(root, "audit(total)");
  const summary = (list) =>
    list.map(
      (m) =>
        m.kind +
        ":" +
        m.confidence +
        (m.viaAlias ? ":alias" : "") +
        (m.deferred ? ":deferred" : "") +
        " " +
        m.node.text().split("\n")[0],
    );

  test("mutations include calls, escapes, writes through an alias and deferred writes", (root) => {
    equal(summary(mutations(declared(root, "items"))), [
      'method-call:likely items.push({ sku: "gift" })',
      "escape:maybe sum(items)",
      "method-call:likely:alias snapshot.sort(byPrice)",
      "property-write:definite:deferred items.length = 0",
    ]);
  });

  test("mutations after a node leave out the ones before it, not deferred ones", (root) => {
    equal(summary(mutations(declared(root, "items"), { after: audit(root) })), [
      "method-call:likely:alias snapshot.sort(byPrice)",
      "property-write:definite:deferred items.length = 0",
    ]);
  });

  test("a reassignment is a mutation", (root) => {
    equal(summary(mutations(declared(root, "count"), { after: audit(root) })), [
      "reassign:definite count = count + coupons.length",
    ]);
  });

  test("a value only handed to a call is not mutated after it", (root) => {
    equal(mutations(declared(root, "total"), { after: audit(root) }), []);
  });

  test("an escape has a null name, not undefined", (root) => {
    const escape = mutations(declared(root, "items")).find((m) => m.kind === "escape");
    equal(escape.name, null);
  });

  test("a call edge has a null index", async (root) => {
    // audit(total): total is sum(items).
    const reached = await sourcesOf(find(root, "audit(total)").field("arguments").child(1));
    const call = reached.find((e) => e.kind === "call");
    equal([call.node.text(), call.index], ["sum(items)", null]);
  });

  test("a lookup rejects a non-node", async () => {
    await throws(() => callGraph("javascript").callees.get(true), "callees: expected an SgNode");
  });

  test("mutations({ after }) asks for an edge's node", async (root) => {
    const items = find(root, "items");
    const edge = dataflow("javascript").sources.get(items)[0];
    await throws(() => mutations(items, { after: edge }), "pass its `.node`");
  });

  test("mutations({ after }) rejects a node of another file", async (root) => {
    const other = parse("javascript", "audit(total)").root();
    await throws(() => mutations(find(root, "items"), { after: other }), "not in this node's file");
  });

  test("crawl takes undefined options", async (root) => {
    const items = find(root, "items");
    equal((await crawl(dataflow("javascript").sources, items, undefined)).has(items), true);
  });

  test("crawl rejects a misspelled option instead of crawling everything", async (root) => {
    await throws(
      () => crawl(dataflow("javascript").sources, find(root, "items"), { stopat: [audit(root)] }),
      "unknown option `stopat`; expected `stopAt`",
    );
  });

  test("sources and uses of a statement throw: there is no value there", async (root) => {
    const { sources, uses } = dataflow("javascript");
    const statement = root.root().find({ rule: { kind: "export_statement" } });
    await throws(
      () => sources.get(statement),
      "sources.get(node) on `export_statement`: there is no value here",
    );
    await throws(() => uses.get(statement), "on `export_statement`: there is no value here");
  });

  test("mutations of a literal throw: it is not a variable", async (root) => {
    await throws(
      () => mutations(find(root, '"gift"')),
      "mutations() on `string`: this is not a variable",
    );
  });

  test("mutations of a member ask about its object", async (root) => {
    await throws(() => mutations(find(root, "cart.items")), "for `a.b`, ask about `a`");
  });

  test("a member's property answers for the member", (root) => {
    const property = find(root, "cart.items").field("property");
    equal(dataflow("javascript").sources.get(property)?.length > 0, true);
  });

  test("a node parsed from a string has no file to analyze", async () => {
    const { sources, uses } = dataflow("javascript");
    const loose = parse("javascript", "const a = b;")
      .root()
      .find({ rule: { pattern: "b" } });
    await throws(() => sources.get(loose), "parsed from a string");
    await throws(() => uses.get(loose), "parsed from a string");
    await throws(
      () => symbols("javascript").resolveModule(loose, "./db.js"),
      "resolveModule(file): this root was parsed from a string and has no file",
    );
  });

  test("a lookup rejects a node of another language", async () => {
    const go = parse("go", "package a\nfunc a() { b() }")
      .root()
      .find({ rule: { kind: "identifier" } });
    await throws(
      () => callGraph("javascript").callers.get(go),
      "callers.get(node): this lookup is for JavaScript/TypeScript, and the node is Go",
    );
  });

  test("crawl over lookups of two languages answers each node with its own", async (root) => {
    // A join from a TS client to a Python route walks both call graphs:
    // the Python lookup has no answer for a JavaScript node, not an error.
    const reached = await crawl(
      [callGraph("python").callers, callGraph("javascript").callees],
      root.root().find({ rule: { kind: "function_declaration" } }),
    );
    equal(reached.size >= 1, true, "crawled from the start");
    const go = parse("go", "package a\nfunc a() { b() }")
      .root()
      .find({ rule: { kind: "identifier" } });
    await throws(
      () => crawl([callGraph("python").callers, callGraph("javascript").callers], go),
      "callers.get(node): this lookup is for Python, and the node is Go",
    );
  });

  test("an unsupported language has no lookups", async () => {
    await throws(
      () => callGraph("go"),
      'callGraph("go"): semantic analysis covers "typescript", "tsx", "javascript", "python" and "rust"',
    );
  });
});

onFile("view.jsx", () => {
  const attribute = (root, name) =>
    root
      .root()
      .findAll({ rule: { kind: "jsx_attribute" } })
      .find((a) => a.text().startsWith(name + "="));

  test("sources of a JSX prop reach the call and members it was built from", async (root) => {
    const title = await sourcesOf(attribute(root, "title"));
    equal(describe(title.filter((s) => s.boundary || s.kind === "member")), [
      "call:formatName(user.first, user.last)!",
      "member:user.first",
      "member:user.last",
      "parameter:user!",
    ]);
  });

  test("a value that only picks between literals does not flow into the prop", async (root) => {
    const className = await sourcesOf(attribute(root, "className"));
    equal(describe(className.filter((s) => s.kind === "literal" || s.kind === "parameter")), [
      'literal:"card dark"',
      'literal:"card"',
    ]);
  });

  // onClose closes over `user` but is a new function: what it returns
  // leaves through the return, so the crawl stops at returns and stores.
  test("uses of a prop reach the attributes it feeds, not a closure's", async (root) => {
    const { uses } = dataflow("javascript");
    const user = root
      .root()
      .find({ rule: { kind: "shorthand_property_identifier_pattern", regex: "^user$" } });
    const leaves = [...(await crawl(uses, user)).values()]
      .filter((edge) => edge?.via === "return" || edge?.via === "store")
      .map((edge) => edge.node);
    const reached = await crawl(uses, user, { stopAt: leaves });
    equal(
      [...reached.values()].filter((e) => e?.kind === "jsx-attribute").map((e) => e.name),
      ["title"],
    );
  });
});

onFile("patterns.js", () => {
  const member = (root, kind, field, name) =>
    root
      .root()
      .find({ rule: { kind, has: { field, regex: "^" + name + "$" } } })
      .field(field);

  test("sources of an array-destructured name include its default and the call", async (root) => {
    const found = describe(await sourcesOf(argOf(root, "send(second)")));
    includes(found, "variable:second");
    includes(found, "call:pair(req.query.id)!");
    includes(found, 'literal:"none"');
    includes(found, "parameter:req!");
  });

  test("sources of an object-destructured name reach the object", async (root) => {
    const rest = await sourcesOf(argOf(root, "send(rest)"));
    equal(
      rest.some((s) => s.kind === "parameter" && s.name === "obj"),
      true,
      describe(rest).join(),
    );
  });

  test("a for-of destructuring target comes from the iterable and earlier assignments", async (root) => {
    const found = describe(await sourcesOf(argOf(root, "send(first)")));
    includes(found, "parameter:entries!");
    includes(found, "call:pair(req.query.id)!");
  });

  test("each destructuring assignment is a reassignment", (root) => {
    equal(
      mutations(member(root, "variable_declarator", "name", "first")).map(
        (m) => m.kind + " " + m.node.text(),
      ),
      [
        'reassign [first, second = "none"] = pair(req.query.id)',
        "reassign [first]",
        "escape send(first)",
      ],
    );
  });

  test("class methods and arrow-function fields resolve through this", async (root) => {
    const start = member(root, "method_definition", "name", "start").parent();
    // A method's name, or the field's for an arrow-function field.
    const name = (node) => (node.field("name") ?? node.parent().field("property")).text();
    const reached = await crawl(callGraph("javascript").callees, start);
    equal(
      [...reached]
        .filter(([, edge]) => edge)
        .map(([node, edge]) => name(node) + ":" + edge.via + ":" + depthOf(reached, node)),
      ["onTick:method:1", "#advance:method:2", "report:method:3"],
    );
  });

  test("a field initializer is stored in the field", (root) => {
    const log = root.root().find({ rule: { kind: "array", inside: { kind: "field_definition" } } });
    const stored = (dataflow("javascript").uses.get(log) ?? []).find((e) => e.via === "store");
    equal(stored?.name, "log");
  });

  test("a computed method name has no callee", (root) => {
    const dispatch = member(root, "method_definition", "name", "dispatch").parent();
    equal(callGraph("javascript").callees.get(dispatch), undefined);
  });

  test("reading a field does not see its initializer: the trail ends at this", async (root) => {
    const found = describe(await sourcesOf(argOf(root, "emit(this.count)")));
    includes(found, "this:this!");
    excludes(found, "literal:0");
  });
});
