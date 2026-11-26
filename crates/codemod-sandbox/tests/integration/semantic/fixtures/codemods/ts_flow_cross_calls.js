// Prototype (CODEMOD_DATAFLOW_CROSS_CALLS=1): sources and uses cross calls
// one hop, within the step's scope. The fixture's target is app.ts; lib.ts
// is only in workspace scope.
import { crawl, dataflow } from "codemod:ast-grep";

const basename = (path) => path.split("/").pop();
const describe = (edges) =>
  (edges ?? []).map((e) => `${basename(e.node.getRoot().filename())}:${e.kind}:${e.via}:${e.node.text()}`).sort();

function expect(cond, label, list) {
  if (!cond) throw new Error(label + ": " + JSON.stringify(list));
}

export default async function transform(root) {
  const find = (pattern) => {
    const node = root.root().find({ rule: { pattern } });
    if (!node) throw new Error(pattern + " not found");
    return node;
  };
  const named = (n) => n.children().filter((c) => c.isNamed());
  const { sources, uses } = dataflow("typescript");
  const x = named(find("function pass($X) { return x; }").field("parameters"))[0].field("pattern");
  const fromX = describe(sources.get(x));
  expect(fromX.includes("app.ts:literal:parameter:5"), "sources(x) has the argument 5", fromX);
  expect(fromX.some((e) => e.endsWith(":parameter:name")), "sources(x) has the argument name", fromX);

  const call = find('normalize("literal")');
  const fromCall = describe(sources.get(call));
  const name = find("req.body.name");
  const toName = describe(uses.get(name));
  const crawled = describe([...(await crawl(sources, named(find("log($A)").field("arguments"))[0])).values()].filter((e) => e));
  console.log(JSON.stringify({ fromX, fromCall, toName, crawled }));
  const intoLib = (list) => list.some((e) => e.startsWith("lib.ts:"));
  // A file-scope fixture run (no lib.ts in scope) must not leave app.ts.
  if (!intoLib(fromCall)) {
    expect(!intoLib(toName) && !intoLib(crawled), "file scope stays in app.ts", { toName, crawled });
  } else {
    expect(fromCall.includes("lib.ts:call:return:value.trim()"), "sources(call) has the callee's return", fromCall);
    expect(toName.some((e) => e.startsWith("lib.ts:parameter:parameter:")), "uses(arg) has the callee's parameter", toName);
  }
  return null;
}
