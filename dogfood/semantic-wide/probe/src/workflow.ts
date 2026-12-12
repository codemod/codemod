import { parse } from "codemod/ast-grep";
import { callGraph, crawl, dataflow, entryPoints, join, symbols } from "codemod/semantic";
import { forEachFile, step, type WorkflowContext } from "codemod/workflow";

// Answers a list of point queries so each answer can be checked by hand against the source.
// --param spec='{"lang":"python","queries":[{"id":"q1","api":"refs","file":"a.py","line":3,"name":"x"}],
//                "join":{...join spec...},"entry":true}'
// api: def | refs | callers | callees | entry | sources | uses | reach (crawl uses+calls, argument sinks)
// A query names a leaf token by its text on a 1-based line (nth picks among several, from 0).
// `expr` instead of `name` picks the smallest node on the line whose text is `expr`.

type Q = { id: string; api: string; file: string; line: number; name?: string; expr?: string; nth?: number; depth?: number };
type Spec = { lang: string; queries: Q[]; join?: any; entry?: boolean; entryRules?: any[] };

const FN = new Set([
  "function_declaration", "function_expression", "arrow_function", "method_definition", "generator_function_declaration",
  "function_definition", "decorated_definition",
  "function_item", "closure_expression", "function_signature_item", "lambda",
]);

export default async function main(ctx: WorkflowContext<{ spec: string }>) {
  const spec: Spec = JSON.parse(ctx.params.spec);
  const L = spec.lang as any;
  const t0 = Date.now();
  const files = [...new Set(spec.queries.map((q) => q.file))];
  const answers = await step(
    "point queries",
    forEachFile({ include: files, language: L }, async (file) => {
      const loc = (n: any) => `${n.getRoot().relativeFilename()}:${n.range().start.line + 1}:${n.range().start.column + 1}`;
      const txt = (n: any) => n.text().replace(/\s+/g, " ").slice(0, 70);
      const fnName = (n: any) => {
        const f = n.kind() === "decorated_definition" ? n.field("definition") : n;
        return f?.field?.("name")?.text?.() ?? txt(f);
      };
      const root = parse(file).root();
      const rel = root.getRoot().relativeFilename();
      const out: any[] = [];
      for (const q of spec.queries.filter((q) => rel.endsWith(q.file))) {
        const t = Date.now();
        const row: any = { id: q.id, api: q.api, at: `${q.file}:${q.line} ${q.name ?? q.expr}` };
        try {
          const pick = q.expr ?? q.name!;
          const cands = root
            .findAll({ rule: { regex: `^${pick.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}$` } })
            .filter((n: any) => n.range().start.line + 1 === q.line)
            .filter((n: any) => (q.expr ? true : n.isLeaf()));
          // smallest first for expr
          cands.sort((a: any, b: any) => a.text().length - b.text().length || a.range().start.index - b.range().start.index);
          const node: any = cands[q.nth ?? 0];
          if (!node) throw new Error(`no node "${pick}" on line ${q.line} (${cands.length} candidates)`);
          row.node = `${loc(node)} <${node.kind()}>`;
          const fnOf = (n: any) => {
            let decl = n.parent();
            if (decl && decl.kind() === "member_expression" && decl.parent()?.kind() === "assignment_expression") decl = decl.parent();
            let val = decl && /variable_declarator|let_declaration|assignment/.test(decl.kind()) ? decl.field("value") ?? decl.field("right") : null;
            while (val && /as_expression|satisfies_expression|parenthesized_expression|type_assertion|non_null_expression/.test(val.kind())) val = val.child(0)?.kind() === "(" ? val.child(1) : val.child(0);
            if (val && FN.has(val.kind())) return val;
            for (const a of [n, ...n.ancestors()]) if (FN.has(a.kind())) return a.kind() === "function_definition" && a.parent()?.kind() === "decorated_definition" ? a : a;
            return null;
          };
          if (q.api === "def" || q.api === "refs") {
            const { definition, references } = symbols(L);
            if (q.api === "def") {
              const ds = definition.get(node) ?? [];
              row.ans = ds.map((d: any) => `${loc(d.node)} kind=${d.kind} name=${d.nameNode ? loc(d.nameNode) + " " + d.nameNode.text() : "null"} export=${d.exportName} | ${txt(d.node)}`);
            } else {
              const rs = references.get(node) ?? [];
              row.count = rs.length;
              row.ans = rs.slice(0, 2000).map((r: any) => `${loc(r.node)} ${txt(r.node)}`);
            }
          } else if (q.api === "callers" || q.api === "callees" || q.api === "entry") {
            const fn = fnOf(node);
            if (!fn) throw new Error("no enclosing function");
            row.fn = `${loc(fn)} ${fnName(fn)}`;
            if (q.api === "entry") {
              const e = entryPoints(L, spec.entryRules ? { rules: spec.entryRules } : undefined);
              row.ans = e.get(fn) ?? null;
            } else {
              const { callers, callees } = callGraph(L);
              const es = (q.api === "callers" ? callers : callees).get(fn) ?? [];
              row.count = es.length;
              row.ans = es.slice(0, 2000).map((e: any) => `${e.via} ${q.api === "callers" ? fnName(e.node) : fnName(e.node)} @${loc(e.node)} site=${loc(e.site)} ${txt(e.site)}`);
            }
          } else if (q.api === "sources" || q.api === "uses") {
            const df = dataflow(L);
            const es = (q.api === "sources" ? df.sources : df.uses).get(node) ?? [];
            row.ans = es.map((e: any) => `${e.kind}/${e.via}${e.boundary ? "/boundary" : ""}${e.name ? " name=" + e.name : ""}${e.index != null ? " i=" + e.index : ""} ${loc(e.node)} ${txt(e.node)}`);
          } else if (q.api === "reach" || q.api === "origin") {
            const df = dataflow(L);
            const r = await crawl(q.api === "reach" ? [df.uses, df.calls] : [df.sources, df.returns], node, { maxDepth: q.depth ?? 12, maxSteps: 20000 });
            row.count = r.size;
            const ans: string[] = [];
            for (const [n, e] of r) {
              if (!e) continue;
              if (q.api === "reach" ? (e as any).via === "argument" || (e as any).via === "return" : (e as any).boundary || (e as any).kind === "literal")
                ans.push(`${(e as any).kind}/${(e as any).via} ${loc(n)} ${txt(n)}`);
            }
            row.ans = ans.slice(0, 2000);
          } else throw new Error("unknown api " + q.api);
        } catch (err: any) {
          row.error = String(err?.message ?? err).slice(0, 300);
        }
        row.ms = Date.now() - t;
        out.push(row);
      }
      return out;
    }),
  );
  const t1 = Date.now();
  const rows = (answers.outputs as any[]).flat().sort((a, b) => a.id.localeCompare(b.id, undefined, { numeric: true }));
  for (const r of rows) console.log("Q " + JSON.stringify(r));
  if (answers.failures.length) console.log("FAILURES " + JSON.stringify(answers.failures));
  if (spec.entry) {
    const e = await step("entry points", () => {
      const t = Date.now();
      const ep = entryPoints(L, spec.entryRules ? { rules: spec.entryRules } : undefined);
      const byKind: Record<string, number> = Object.create(null);
      const sample: string[] = [];
      for (const [n, rs] of ep) {
        for (const x of rs) byKind[x.kind] = (byKind[x.kind] ?? 0) + 1;
        if (sample.length < 3000) sample.push(`${n.getRoot().relativeFilename()}:${n.range().start.line + 1} ${(n.field?.("name")?.text?.() ?? n.kind())} ${rs.map((x: any) => x.kind + ":" + x.label).join(",")}`);
      }
      return { size: ep.size, byKind, ms: Date.now() - t, sample };
    });
    console.log("ENTRY " + JSON.stringify({ size: e.size, byKind: e.byKind, ms: e.ms }));
    for (const s of e.sample) console.log("E " + s);
  }
  const t2 = Date.now();
  if (spec.join) {
    const j = await step("join", () => {
      const t = Date.now();
      const lk = join({ ...spec.join, language: L });
      const edges: string[] = [];
      let n = 0;
      for (const [from, es] of lk) {
        for (const e of es as any[]) {
          n++;
          if (edges.length < 5000) edges.push(`${from.getRoot().relativeFilename()}:${from.range().start.line + 1} ${from.kind()} -> ${e.node.getRoot().relativeFilename()}:${e.node.range().start.line + 1} ${e.node.kind()} ${e.node.text().replace(/\s+/g, " ").slice(0, 50)}`);
        }
      }
      return { from: lk.size, edges: n, ms: Date.now() - t, sample: edges };
    });
    console.log("JOIN " + JSON.stringify({ from: j.from, edges: j.edges, ms: j.ms }));
    for (const s of j.sample) console.log("J " + s);
  }
  console.log("TIMING " + JSON.stringify({ queriesMs: t1 - t0, entryMs: t2 - t1, totalMs: Date.now() - t0 }));
}
