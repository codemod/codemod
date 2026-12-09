// Queued calls (Celery's task.delay / apply_async / s / si, FastAPI's
// background_tasks.add_task) are call-graph edges via "queue", and their
// arguments still reach the task's parameters. Data-flow edges through a
// return or an assignment carry the statement behind them.
import { callGraph, crawl, dataflow } from "codemod:semantic";
import { equal, includes, onFile, test } from "./spec.js";
export { run as default } from "./spec.js";

const def = (root, name) =>
  root.root().find({
    rule: { kind: "function_definition", has: { field: "name", regex: "^" + name + "$" } },
  });
const find = (root, pattern) => {
  const node = root.root().find({ rule: { pattern } });
  if (!node) throw new Error(`${pattern} not found`);
  return node;
};
const named = (node, name) => {
  const found = node.find({ rule: { kind: "identifier", regex: `^${name}$` } });
  if (!found) throw new Error(`${name} not found in ${node.text()}`);
  return found;
};
const nameOf = (node) =>
  node.kind() === "function_definition" ? node.field("name").text() : node.text();

onFile("routes.py", () => {
  test("queued calls are callees via queue", (root) => {
    const edges = callGraph("python")
      .callees.get(def(root, "report"))
      .map((e) => `${e.site.text()} -> ${nameOf(e.node)} ${e.via}`)
      .sort();
    for (const edge of [
      "send_tactical_report.delay(rid) -> send_tactical_report queue",
      'send_tactical_report.apply_async((rid,), {"channel": chan}, countdown=5) -> send_tactical_report queue',
      "background_tasks.add_task(archive, incident.key) -> archive queue",
      "send_tactical_report.s(incident.ref) -> send_tactical_report queue",
      "archive.si(incident.ref) -> archive queue",
      "archive(incident.direct) -> archive direct",
    ]) {
      includes(edges, edge);
    }
  });

  test("callers of a task include the queued calls", (root) => {
    const task = callGraph("python")
      .callees.get(find(root, "send_tactical_report.delay(rid)"))
      .map((e) => e.node)[0];
    const callers = callGraph("python")
      .callers.get(task)
      .map((e) => `${e.site.text()} ${e.via}`);
    includes(callers, "send_tactical_report.delay(rid) queue");
  });

  test("a queued argument reaches the task's parameter", async (root) => {
    const rid = named(find(root, "rid = incident.id"), "rid");
    const { uses, calls } = dataflow("python");
    const reached = [...(await crawl([uses, calls], rid)).keys()].map(
      (n) => `${n.text()}@${n.getRoot().filename().split("/").pop()}`,
    );
    includes(reached, "incident_id@tasks.py");
  });

  test("assigned values come as assign edges with their assignment", (root) => {
    const sql = named(find(root, "return sql"), "sql");
    const { sources } = dataflow("python");
    const [variable] = sources.get(sql);
    equal(variable.kind, "variable");
    equal(variable.statement, undefined);
    const assigned = sources
      .get(variable.node)
      .filter((e) => e.via === "assign")
      .map((e) => e.statement.text())
      .sort();
    equal(assigned, [
      'sql += " LIMIT 10"',
      'sql = f"SELECT * FROM `{table}`"',
      'sql = f"SELECT * FROM {table}"',
    ]);
  });

  test("a return edge carries its return statement", (root) => {
    const { uses } = dataflow("python");
    const sql = named(find(root, "return sql"), "sql");
    const returned = uses.get(sql).filter((e) => e.via === "return");
    equal(
      returned.map((e) => [e.node.kind(), e.statement.kind(), e.statement.text()]),
      [["function_definition", "return_statement", "return sql"]],
    );
    const none = find(root, "return None").find({ rule: { kind: "none" } });
    equal(
      uses
        .get(none)
        .filter((e) => e.via === "return")
        .map((e) => e.statement.text()),
      ["return None"],
    );
  });
});
