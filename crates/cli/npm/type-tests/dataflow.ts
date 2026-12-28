// The data-flow and call-graph answers narrow the way a codemod uses them.
import type { SgNode, SgRoot } from "codemod:ast-grep";
import {
  callGraph,
  crawl,
  dataflow,
  entryPoints,
  hasTopLevelEffects,
  lookup,
  mutations,
  publicSpecifiers,
  resolveExport,
  symbols,
  type DefinitionResult,
  type EntryPoint,
  type EntryPoints,
  type Mutation,
} from "codemod:semantic";

declare const root: SgRoot;
declare const node: SgNode;
declare const outerCall: SgNode;

// Where a value comes from: the sources lookup, walked by crawl.
export async function fromRequest(value: SgNode): Promise<boolean> {
  const origins = await crawl(dataflow("typescript").sources, value);
  return [...origins.keys()].some((n) => n.kind() === "identifier" && n.text() === "req");
}
// One hop forward is a lookup; crawl walks it.
const { uses, sources } = dataflow("typescript");
export const receivers: SgNode[] = (uses.get(node) ?? [])
  .filter((edge) => edge.via === "argument")
  .map((edge) => edge.node);
export const everyUse = crawl(uses, node);
void sources;

// The call graph: resolved calls, with the call site.
const { callees, callers } = callGraph("typescript");
for (const callee of callees.get(node) ?? []) {
  const call: SgNode = callee.site;
  const via: string = callee.via;
  void [call, via];
}
for (const caller of callers.get(node) ?? []) {
  const edit = caller.site.replace(`await ${caller.site.text()}`);
  void edit;
}

// Rust is an analysis language like the others.
export const rustCallers = callGraph("rust").callers;
// @ts-expect-error go has no analyses
callGraph("go");

// The node methods the lookups replace are gone.
// @ts-expect-error use callGraph(lang).callees
node.callees();
// @ts-expect-error use callGraph(lang).callers
node.callers();
// @ts-expect-error use crawl(dataflow(lang).uses, node)
node.flowsTo();
// @ts-expect-error use types(lang).typeOf
node.typeInfo();
// @ts-expect-error use entryPoints(lang)
node.entryPoints();

// Mutations.
const changes: Mutation[] = mutations(node, { after: root.root() });
export const definite = changes.filter(
  (m) => m.confidence === "definite" && !m.viaAlias && !m.deferred,
);

// Definitions and references are lookups on symbols(lang).
const { definition, references } = symbols("typescript");
for (const def of definition.get(node) ?? []) {
  const exportName: string | null = def.exportName;
  const nameText: string | undefined = def.nameNode?.text();
  void [exportName, nameText];
}
export const referenced: SgNode[] = (references.get(node) ?? []).map((ref) => ref.node);

// One caller's receiver, rather than every subclass of the enclosing method.
export const dispatched = callees.get(node, { from: outerCall });
export const dispatchedDefinition = definition.get(node, { from: outerCall.key() });
export const dispatchedReturns = dataflow("typescript").returns.get(node, { from: outerCall });
// @ts-expect-error receiver context belongs to the callee, not callers
callers.get(node, { from: outerCall });

// Identity.
export const sameNode: boolean = node.equals(root.root()) || node.key() === root.root().key();

// The node methods the lookups and crawl replace are gone.
// @ts-expect-error use symbols(lang).definition
node.definition();
// @ts-expect-error use symbols(lang).references
node.references();
// @ts-expect-error use crawl(dataflow(lang).sources, node)
node.flowsFrom();
// @ts-expect-error use crawl(dataflow(lang).uses, node).has(target)
node.reaches(root.root());

// Entry points: each function, with why it is called from outside.
const entries: EntryPoints = entryPoints("typescript");
for (const [fn, reasons] of entries) {
  const why: string = reasons.map((r: EntryPoint) => `${r.kind} ${r.label}`).join(", ");
  void [fn.key(), why];
}
export const reachable = crawl(callGraph("typescript").callees, entries);
export const restored: EntryPoints = lookup(entries.toJSON());
// @ts-expect-error entryPoints is not a lookup to crawl through
crawl(entries, node);
export const routes: EntryPoints = entryPoints("typescript", {
  rules: [{ files: "app/**/route.ts", exports: ["GET"], kind: "http" }],
});
// @ts-expect-error a rule names its kind
entryPoints("typescript", { rules: [{ exports: ["GET"] }] });
export const inSrc = symbols("typescript", { root: "src" }).definition;

// Module helpers on the root.
// @ts-expect-error moved to symbols(lang).resolveModule
root.resolveModule("./x");
export const effects: boolean = hasTopLevelEffects(root);
export const exported: DefinitionResult | null = resolveExport(root, "./ui", "Button");
export const fromNode: DefinitionResult | null = resolveExport(node, "./ui", "Button");
export const specifiers: string[] = publicSpecifiers(root);

// The node and file queries are functions of `codemod/semantic` now.
// @ts-expect-error mutations() is not a node method.
node.mutations();
// @ts-expect-error resolveExport() is not a root method.
root.resolveExport("./ui", "Button");
// @ts-expect-error the analyses are not in codemod/ast-grep.
import type { symbols as fromAstGrep } from "codemod:ast-grep";
export type Moved = typeof fromAstGrep;

// Module resolution on symbols(lang): a path, a workflow file, a root or a node.
const { resolveModule, specifierFor } = symbols("typescript");
export const resolved: string | null = resolveModule(root, "@/ui");
export const fromFile: string | null = resolveModule({ path: "src/app.ts" }, "./lib");
export const specifier: string | null = specifierFor(node, root, { like: "@/ui", prefer: "alias" });
// @ts-expect-error prefer is "relative" or "alias"
specifierFor(root, root, { prefer: "short" });

// A node from parse<TS>(file), as codemod init scaffolds, is a lookup key
// like any other node.
import type TS from "codemod/ast-grep/langs/typescript";
declare const typed: SgNode<TS>;
declare const typedRoot: SgRoot<TS>;
export const typedDefinition = symbols("typescript").definition.get(typed)?.[0]?.nameNode;
export const typedReferences = symbols("typescript").references.get(typed)?.length;
export const typedCallers = callGraph("typescript").callers.has(typed);
export const typedReached = crawl(dataflow("typescript").uses, typed);
export const typedModule = symbols("typescript").resolveModule(typedRoot, "./a");
export const typedEffects = hasTopLevelEffects(typedRoot) || publicSpecifiers(typed).length > 0;
