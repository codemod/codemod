// The workflow `codemod workflow upgrade` runs on the package (or
// directory of packages) being upgraded. The translator stays in Rust
// (`planUpgrade`, crates/workflow/src/compat/plan.rs); every change goes
// through the engine: dry-run diff, one commit.
//
// Then it moves imports of the codemod modules to where 2.2 has them
// (`moduleLayout` below): the analyses to `codemod/semantic`, the file
// changes to `codemod/files`, `codemod/llm` to `codemod/ai`, and the
// deprecated `codemod/main` and `codemod/langs/*` to `codemod/ast-grep`,
// re-exports too. It rewrites what 2.2 removed so the package gives the
// same output in 2.2 mode: `node.definition()` and `node.references()`
// become `symbols(lang)` lookups, `commitEdits(edits)` keeps 2.1's
// `{ overlaps: "first-wins" }`, a `semanticAnalysis` other than
// "workspace" gets a TODO.
// 1.x transforms (which import `@codemod.com/jssg-types`) are included.
//
// Last, a package whose files need nothing more by hand gets
// `engine: "2.2"` in its codemod.yaml, which takes it out of 2.1
// compatibility mode. One with TODOs stays in it until they are done.
import { commitChanges, fail, forEachFile, step } from "codemod/workflow";
import { createFile } from "codemod/files";
import { parse } from "codemod/ast-grep";
import type { SgNode } from "codemod/ast-grep";
import { manifestUsesCurrentEngine, planUpgrade, upgradeBindingOffsets } from "codemod/compat";

interface Params {
  /** Keep the YAML workflow files next to the new workflow.ts files. */
  keepYaml?: boolean;
  /** One workflow file of the target's package, instead of the whole target. */
  file?: string;
}

type Plan = ReturnType<typeof planUpgrade>;

/** Where find_packages never looked: installed packages, build output, hidden dirs. */
const SKIPPED = ["**/node_modules/**", "**/target/**", "**/dist/**", "**/.*/**"];

/** Files whose imports of the codemod modules are moved to 2.1's layout. */
const SOURCES = [
  "**/*.ts",
  "**/*.mts",
  "**/*.cts",
  "**/*.tsx",
  "**/*.js",
  "**/*.mjs",
  "**/*.cjs",
  "**/*.jsx",
];

/** What marks the target itself as a package: then only it is upgraded. */
const PACKAGE_FILES = [
  "codemod.yaml",
  "workflow.ts",
  "src/workflow.ts",
  "workflow.yaml",
  "workflow.yml",
  "workflow.json",
  "butterflow.yaml",
  "butterflow.json",
];

export default async function upgrade({ params }: { params: Params }) {
  // One named file is planned in a function step: forEachFile would pass
  // over a linked workflow without a word, and the planner says why not.
  const found: Plan[] = params.file
    ? [(await step("Plan", () => planned(params.file!, () => planUpgrade(params.file!)))) as Plan]
    : (
        await step(
          "Plan",
          forEachFile(
            { include: [...PACKAGE_FILES, "**/codemod.yaml"], exclude: SKIPPED },
            (file) => {
              const at = file.path.split("/").slice(0, -1).join("/") || ".";
              return planned(at, () => planUpgrade(at));
            },
          ),
        )
      ).outputs;
  const plans = choose(found);
  const blocked = plans.filter((plan) => plan.problems.length > 0);
  const collisions = findCollisions(plans);
  if (blocked.length > 0 || collisions.length > 0) {
    fail("Nothing was upgraded", {
      output: {
        blocked: blocked.map(({ package: name, problems }) => ({ package: name, problems })),
        collisions,
      },
    });
  }
  const upgrading = plans.filter((plan) => plan.converted.length > 0);
  if (upgrading.length > 0) await upgradeYaml(upgrading, params);
  // What each package says about its engine, languages and analysis scope.
  const packageFiles = (
    await step(
      "Read packages",
      forEachFile(
        {
          include: [...PACKAGE_FILES, ...PACKAGE_FILES.map((name) => `**/${name}`)],
          exclude: SKIPPED,
        },
        (file) => ({
          path: file.path,
          text: file.text,
          currentEngine:
            /(^|\/)codemod\.yaml$/.test(file.path) && manifestUsesCurrentEngine(file.text),
        }),
      ),
    )
  ).outputs as { path: string; text: string; currentEngine: boolean }[];
  const packages = packageInfo(packageFiles);
  // A named workflow can need changes to its own package's manifest and
  // shared helpers, but packages nested in it were not selected.
  const selected = params.file ? (plans[0]?.package ?? null) : null;
  const modules = await step(
    "Update codemod imports",
    forEachFile({ include: SOURCES, exclude: SKIPPED }, (file) => {
      const info = packageOf(packages, file.path);
      if (selected !== null && selected !== (info?.dir ?? ".")) return;
      return moduleLayout(file.path, file.text, (text) => file.write(text), info);
    }),
  );
  const changed = modules.outputs as ModuleLayoutChange[];
  const todos = [
    ...changed.flatMap((change) => change.todos),
    ...upgrading.flatMap((plan) =>
      plan.warnings.map(
        (warning) => `${plan.package === "." ? "" : `${plan.package}/`}workflow.ts: ${warning}`,
      ),
    ),
  ];
  const engine = await step(
    "Set engine",
    forEachFile({ include: ["**/codemod.yaml"], exclude: SKIPPED }, (file) => {
      const dir = file.path.split("/").slice(0, -1).join("/") || ".";
      if (selected !== null && selected !== dir) return;
      const left = todos.filter((todo) => packageOf(packages, todo.split(": ")[0]!)?.dir === dir);
      if (left.length > 0) return { package: dir, compat: left.length };
      // A workflow.yaml always runs in compatibility mode.
      const workflows = [
        ...file.text.matchAll(/^\s*-?\s*(?:workflow|path):\s*["']?([^"'\s#]+)/gm),
      ].map((match) => match[1]!);
      if (workflows.length > 0 && workflows.every((path) => /\.ya?ml$/.test(path))) {
        return { package: dir, compat: 0 };
      }
      if (packageOf(packages, file.path)?.currentEngine) return undefined;
      const next = /^engine:.*$/m.test(file.text)
        ? file.text.replace(/^engine:.*$/m, ENGINE_LINE)
        : `${file.text.replace(/\n?$/, "\n")}${ENGINE_LINE}\n`;
      file.write(next);
      return { package: dir, engine: "2.2" };
    }),
  );
  // A workflow.ts with no codemod.yaml runs in compatibility mode too: one
  // with nothing left to do gets a codemod.yaml that says it is 2.2's.
  const bare = packages.find((info) => info.bare && (selected === null || selected === info.dir));
  const bareTodos = bare
    ? todos.filter((todo) => packageOf(packages, todo.split(": ")[0]!) === bare)
    : [];
  const created: unknown[] = [];
  if (bare?.bare && bareTodos.length === 0) {
    await step("Add codemod.yaml", () =>
      commitChanges([createFile("codemod.yaml", bareManifest(bare.bare!))]),
    );
    created.push({ package: ".", engine: "2.2", created: true });
  } else if (bare) {
    created.push({ package: ".", compat: bareTodos.length });
  }
  return {
    upgraded: upgrading.map(({ package: name, converted, warnings, notes, rewrite: changed }) => ({
      package: name,
      converted,
      manifest: changed.some((r) => r.path.endsWith("codemod.yaml")),
      warnings,
      notes,
    })),
    modules: modules.outputs,
    engine: [...engine.outputs, ...created],
  };
}

/** The codemod.yaml `upgrade` writes for a workflow.ts that had none. */
function bareManifest(workflow: string): string {
  return [
    'schema_version: "1.0"',
    'name: "codemod"',
    'version: "0.1.0"',
    'description: ""',
    'author: ""',
    `workflow: ${workflow}`,
    ENGINE_LINE,
    "",
  ].join("\n");
}

/** What `upgrade` writes in codemod.yaml for a package on the 2.2 API. */
const ENGINE_LINE = 'engine: "2.2"';

/** A package of the target, for its files. */
interface PackageInfo {
  /** Its directory, `.` for the target's own. */
  dir: string;
  /** Languages its workflow names. */
  languages: string[];
  /** Its workflow asks for workspace analysis: 2.1 answered across files. */
  workspace: boolean;
  /** Its manifest declares engine 2.2 or later. */
  currentEngine: boolean;
  /** Its workflow.ts, relative to `dir`, when it has no codemod.yaml. */
  bare?: string;
}

function packageInfo(
  files: { path: string; text: string; currentEngine: boolean }[],
): PackageInfo[] {
  const dirOf = (path: string) => path.split("/").slice(0, -1).join("/") || ".";
  // Packages are where codemod.yaml files are; a workflow file belongs to
  // the nearest one up (the target's own, without one).
  const byDir = new Map<string, PackageInfo>();
  for (const { path, currentEngine } of files) {
    if (path === "codemod.yaml" || path.endsWith("/codemod.yaml")) {
      byDir.set(dirOf(path), { dir: dirOf(path), languages: [], workspace: false, currentEngine });
    }
  }
  for (const { path, text } of files) {
    const dir = packageOf([...byDir.values()], path)?.dir ?? ".";
    const info: PackageInfo = byDir.get(dir) ?? {
      dir,
      languages: [],
      workspace: false,
      currentEngine: false,
    };
    if (!byDir.has(dir) && dir === "." && /^(src\/)?workflow\.ts$/.test(path)) info.bare = path;
    for (const match of text.matchAll(/\blanguages?:\s*\[?\s*["']?([\w-]+)/g)) {
      if (!info.languages.includes(match[1]!)) info.languages.push(match[1]!);
    }
    if (/semantic_?[aA]nalysis[^\n]*workspace|mode:\s*["']workspace/.test(text))
      info.workspace = true;
    byDir.set(dir, info);
  }
  return [...byDir.values()];
}

/** The package `path` belongs to: the nearest one up. */
function packageOf(packages: PackageInfo[], path: string): PackageInfo | undefined {
  let best: PackageInfo | undefined;
  for (const info of packages) {
    const inside = info.dir === "." || path === info.dir || path.startsWith(`${info.dir}/`);
    const deeper =
      !best || (info.dir !== "." && (best.dir === "." || info.dir.startsWith(`${best.dir}/`)));
    if (inside && deeper) best = info;
  }
  return best;
}

/** Upgrade the packages with workflow.yaml files to workflow.ts. */
async function upgradeYaml(upgrading: Plan[], params: Params) {
  // One step, so one commit: each file rewritten or removed in its own
  // callback, and each package's new files created from the callback of
  // its first YAML workflow.
  const rewrite = Object.fromEntries(
    upgrading.flatMap((p) => p.rewrite.map((r) => [r.path, r.text])),
  );
  const remove = params.keepYaml ? [] : upgrading.flatMap((p) => p.remove);
  const createAt = Object.fromEntries(upgrading.map((p) => [p.remove[0], p.create]));
  const paths = [...new Set([...Object.keys(rewrite), ...upgrading.flatMap((p) => p.remove)])];
  const selector = paths.map(exactly);
  // forEachFile passes over what it does not select (a .gitignore'd file,
  // a link): every planned file must be visited, or nothing is changed.
  const visited = await step(
    "Check",
    forEachFile(selector, (file) => file.path),
  );
  const unselected = notVisited(paths, visited.outputs);
  if (unselected.length > 0) fail("Nothing was upgraded", { output: { unselected } });
  const upgraded = await step(
    "Upgrade",
    forEachFile(selector, (file) => {
      const created = createAt[file.path] ?? [];
      if (created.length > 0) commitChanges(created.map((c) => createFile(c.path, c.text)));
      if (remove.includes(file.path)) file.delete();
      else if (file.path in rewrite) file.write(rewrite[file.path]);
      return file.path;
    }),
  );
  const skipped = notVisited(paths, upgraded.outputs);
  if (skipped.length > 0) {
    fail("The upgrade did not change every planned file", { output: { unselected: skipped } });
  }
}

/**
 * A glob that selects exactly `path`: anchored at the target, with glob
 * characters (`[`, `{`, `*`, ...) escaped, as `.gitignore` lines are.
 */
function exactly(path: string): string {
  return "/" + path.replace(/[\\*?[\]{}]/g, "\\$&").replace(/ $/, "\\ ");
}

/** The planned paths a step's callbacks were not called for. */
function notVisited(planned: readonly string[], outputs: readonly unknown[]): string[] {
  const seen = new Set(outputs);
  return planned.filter((path) => !seen.has(path));
}

/** The package's plan; a path the planner refuses is the package's problem. */
function planned(at: string, plan: () => Plan): Plan {
  try {
    return plan();
  } catch (error) {
    const problems = [(error as Error).message];
    return {
      package: at,
      create: [],
      rewrite: [],
      remove: [],
      converted: [],
      warnings: [],
      notes: [],
      problems,
    };
  }
}

/** One plan per package; the target's own, when it is a package. */
function choose(outputs: readonly Plan[]): Plan[] {
  const byPackage = new Map<string, Plan>();
  for (const plan of outputs) byPackage.set(plan.package, plan);
  const own = byPackage.get(".");
  return own ? [own] : [...byPackage.values()];
}

/** Paths written twice, by two packages or by one package (letter case aside). */
function findCollisions(plans: Plan[]): { path: string; packages: string[] }[] {
  const writers = new Map<string, { path: string; packages: string[] }>();
  for (const plan of plans) {
    for (const path of new Set([...plan.create, ...plan.rewrite].map((f) => f.path))) {
      const key = path.toLowerCase();
      const entry = writers.get(key);
      if (entry) entry.packages.push(`${plan.package} (${path})`);
      else writers.set(key, { path, packages: [`${plan.package} (${path})`] });
    }
  }
  return [...writers.values()].filter((entry) => entry.packages.length > 1);
}

// ---- 2.1's module layout -------------------------------------------------

/** What `moduleLayout` changed in a file, and what it left for a person. */
interface ModuleLayoutChange {
  path: string;
  changes: string[];
  todos: string[];
}

/** Moved out of `codemod/ast-grep` (and `codemod/main`). */
const TO_SEMANTIC = new Set([
  "callGraph",
  "dataflow",
  "symbols",
  "types",
  "entryPoints",
  "lookup",
  "join",
  "crawl",
  "AnalysisLanguage",
  "Edge",
  "NodeKey",
  "LookupRow",
  "LookupJSON",
  "ReachedJSON",
  "Lookup",
  "SiteMeta",
  "FlowMeta",
  "ModuleRefKind",
  "ModuleMeta",
  "SymbolsOptions",
  "ModuleFile",
  "TypeOfLookup",
  "EntryPoint",
  "EntryPointsJSON",
  "EntryPoints",
  "EntryPointRule",
  "EntryPointsOptions",
  "JoinSide",
  "Reached",
  "ReachedMap",
  "CrawlOptions",
  "DefinitionKind",
  "SpecifierOptions",
  "DefinitionResult",
  "FlowNodeKind",
  "FlowEdgeKind",
  "CallEdgeKind",
  "MutationOptions",
  "MutationKind",
  "MutationConfidence",
  "Mutation",
]);

/** Moved out of `codemod/ast-edit`. */
const TO_FILES = new Set(["createFile", "moveFile", "deleteFile", "FileChange"]);

/** Node and root methods that became functions of `codemod/semantic`. */
const NODE_QUERIES = ["mutations", "resolveExport", "publicSpecifiers", "hasTopLevelEffects"];

/** What a TODO the upgrade leaves in a file starts with. */
const TODO_MARK = "// codemod upgrade: TODO";

/** Types 2.2 removed from `codemod/ast-grep`, and what stands in for each. */
const REMOVED_TYPES: Record<string, string> = {
  FileReferences:
    "type FileReferences<M extends TypesMap = TypesMap> = { root: SgRoot<M>; nodes: Array<SgNode<M>> };",
  DefinitionOptions: "type DefinitionOptions = { resolveExternal?: boolean; follow?: boolean };",
};

/** Languages whose analyses are JavaScript's: `symbols("typescript")` answers for all. */
const JS_FAMILY = ["javascript", "typescript", "tsx", "jsx", "js", "ts"];

interface Named {
  imported: string;
  local: string;
  type: boolean;
}

/** An import of a codemod module, as `moduleLayout` reads and writes it. */
interface CodemodImport {
  node: SgNode | null;
  /** `export ... from` rather than `import`. */
  reexport: boolean;
  /** `export * from`. */
  star: boolean;
  /** `/` or `:`. */
  sep: string;
  /** The module after `codemod/`: `ast-grep`, `langs/tsx`. */
  module: string;
  quote: string;
  typeOnly: boolean;
  defaultName: string | null;
  namespace: string | null;
  named: Named[];
  changed: boolean;
}

function languageOf(path: string): string {
  if (/\.(tsx|jsx)$/.test(path)) return "tsx";
  if (/\.(ts|mts|cts)$/.test(path)) return "typescript";
  return "javascript";
}

function codemodImports(root: SgNode): CodemodImport[] {
  const found: CodemodImport[] = [];
  for (const node of root.findAll({ rule: { kind: "export_statement" } })) {
    const source = node.field("source");
    const match = /^(["'])codemod([/:])(.+)\1$/.exec(source?.text() ?? "");
    if (!source || !match) continue;
    const named: Named[] = [];
    for (const spec of node.findAll({ rule: { kind: "export_specifier" } })) {
      const imported = spec.field("name")?.text() ?? "";
      named.push({
        imported,
        local: spec.field("alias")?.text() ?? imported,
        type: /^type\s/.test(spec.text()),
      });
    }
    const namespace = node.find({ rule: { kind: "namespace_export" } });
    found.push({
      node,
      reexport: true,
      star: !namespace && named.length === 0 && /^export\s+(type\s+)?\*/.test(node.text()),
      quote: match[1]!,
      sep: match[2]!,
      module: match[3]!,
      typeOnly: /^export\s+type\s/.test(node.text()),
      defaultName: null,
      namespace: namespace?.find({ rule: { kind: "identifier" } })?.text() ?? null,
      named,
      changed: false,
    });
  }
  for (const node of root.findAll({ rule: { kind: "import_statement" } })) {
    const source = node.field("source");
    const text = source?.text() ?? "";
    const match = /^(["'])codemod([/:])(.+)\1$/.exec(text);
    if (!source || !match) continue;
    const clause = node.children().find((child) => child.kind() === "import_clause");
    if (!clause) continue;
    const named: Named[] = [];
    for (const spec of clause.findAll({ rule: { kind: "import_specifier" } })) {
      const imported = spec.field("name")?.text() ?? "";
      named.push({
        imported,
        local: spec.field("alias")?.text() ?? imported,
        type: /^type\s/.test(spec.text()),
      });
    }
    const namespace = clause.find({ rule: { kind: "namespace_import" } });
    const defaultNode = clause.children().find((child) => child.kind() === "identifier");
    found.push({
      node,
      reexport: false,
      star: false,
      quote: match[1]!,
      sep: match[2]!,
      module: match[3]!,
      typeOnly: /^import\s+type\s/.test(node.text()),
      defaultName: defaultNode?.text() ?? null,
      namespace: namespace?.find({ rule: { kind: "identifier" } })?.text() ?? null,
      named,
      changed: false,
    });
  }
  return found;
}

function printImport(entry: CodemodImport): string {
  const from = `${entry.quote}codemod${entry.sep}${entry.module}${entry.quote}`;
  if (entry.reexport) {
    const keyword = entry.typeOnly ? "export type" : "export";
    if (entry.star) return `${keyword} * from ${from};`;
    if (entry.namespace) return `${keyword} * as ${entry.namespace} from ${from};`;
    const names = entry.named.map(
      (n) =>
        `${n.type ? "type " : ""}${n.imported}${n.local === n.imported ? "" : ` as ${n.local}`}`,
    );
    return `${keyword} { ${names.join(", ")} } from ${from};`;
  }
  const parts: string[] = [];
  if (entry.defaultName) parts.push(entry.defaultName);
  if (entry.namespace) parts.push(`* as ${entry.namespace}`);
  if (entry.named.length > 0) {
    const names = entry.named.map(
      (n) =>
        `${n.type ? "type " : ""}${n.imported}${n.local === n.imported ? "" : ` as ${n.local}`}`,
    );
    parts.push(`{ ${names.join(", ")} }`);
  }
  const keyword = entry.typeOnly ? "import type" : "import";
  return `${keyword} ${parts.join(", ")} from ${entry.quote}codemod${entry.sep}${entry.module}${entry.quote};`;
}

const REMOVED = "__codemod_upgrade_removed_import__";

/** Array methods whose callback gets the array's elements first. */
const ITERATORS = ["map", "flatMap", "forEach", "filter", "find", "some", "every", "findLast"];
const NODE_METHODS = [
  "root",
  "find",
  "field",
  "parent",
  "getRoot",
  "getMatch",
  "next",
  "prev",
  "nodeByKey",
];
const NODE_LISTS = ["findAll", "getMultipleMatches", "children", "ancestors"];

interface Binding {
  offsets: number[];
  writes: number[];
}

type Bindings = Map<number, Binding>;

/** Index declaration and reference offsets by the binding they refer to. */
function bindingsOf(path: string, text: string): Bindings {
  const bindings: Bindings = new Map();
  for (const [offsets, writes] of upgradeBindingOffsets(path, text)) {
    const binding = { offsets, writes };
    for (const offset of offsets) bindings.set(offset, binding);
  }
  return bindings;
}

function bindingOf(bindings: Bindings, node: SgNode | null | undefined): Binding | undefined {
  return node && ["identifier", "type_identifier"].includes(node.kind())
    ? bindings.get(node.range().start.index)
    : undefined;
}

/** A simple local initializer and every later write, or unknown. */
function valuesOf(root: SgNode, binding: Binding, bindings: Bindings): SgNode[] | null {
  const declaration = root
    .findAll({ rule: { kind: "variable_declarator" } })
    .find((d) => bindingOf(bindings, d.field("name")) === binding);
  const value = declaration?.field("value");
  if (!value) return null;
  const assigned = new Map<number, SgNode>();
  for (const assignment of root.findAll({ rule: { kind: "assignment_expression" } })) {
    const left = assignment.field("left");
    const right = assignment.field("right");
    if (left && right && bindingOf(bindings, left) === binding)
      assigned.set(left.range().start.index, right);
  }
  // Includes destructuring and compound operations that `assigned` ignores.
  if (binding.writes.some((offset) => !assigned.has(offset))) return null;
  return [value, ...binding.writes.map((offset) => assigned.get(offset)!)];
}

function nodeFromIteration(
  root: SgNode,
  binding: Binding,
  bindings: Bindings,
  isNode: (node: SgNode | null | undefined) => boolean,
): boolean {
  const isNodeList = (expr: SgNode | null | undefined) => {
    const callee = expr?.kind() === "call_expression" ? expr.field("function") : null;
    return (
      NODE_LISTS.includes(callee?.field("property")?.text() ?? "") &&
      isNode(callee?.field("object"))
    );
  };
  // `for (const id of node.findAll(...))`.
  for (const loop of root.findAll({ rule: { kind: "for_in_statement" } })) {
    const left = loop.field("left");
    if (bindingOf(bindings, left) !== binding) continue;
    if (loop.children().some((child) => child.kind() === "of") && isNodeList(loop.field("right")))
      return true;
  }
  // `node.findAll(...).map((id) => ...)` and the like.
  for (const arrow of root.findAll({ rule: { kind: "arrow_function" } })) {
    const single = arrow.field("parameter");
    const params = single
      ? [single]
      : (arrow
          .field("parameters")
          ?.children()
          .filter((child) => child.isNamed()) ?? []);
    const first = params[0];
    const parameter = first?.kind() === "identifier" ? first : first?.field("pattern");
    if (bindingOf(bindings, parameter) !== binding || first?.field("value")) continue;
    const call = arrow.parent()?.parent();
    const callee = call?.kind() === "call_expression" ? call.field("function") : null;
    const method = callee?.field("property")?.text() ?? "";
    if (!ITERATORS.includes(method)) continue;
    const firstArg = arrow
      .parent()
      ?.children()
      .find((child) => child.isNamed() && child.kind() !== "comment");
    if (
      firstArg?.range().start.index === arrow.range().start.index &&
      isNodeList(callee?.field("object"))
    )
      return true;
  }
  return false;
}

function hasAstGrepImport(
  root: SgNode,
  binding: Binding,
  bindings: Bindings,
  names: string[],
): boolean {
  return root.findAll({ rule: { kind: "import_statement" } }).some((node) => {
    if (
      !/^(["'])(?:codemod[/:](?:ast-grep|main)|@codemod\.com\/jssg-types(?:\/main)?)\1$/.test(
        node.field("source")?.text() ?? "",
      )
    )
      return false;
    return node.findAll({ rule: { kind: "import_specifier" } }).some((spec) => {
      const name = spec.field("name");
      return (
        names.includes(name?.text() ?? "") &&
        bindingOf(bindings, spec.field("alias") ?? name) === binding
      );
    });
  });
}

/** Recognize a receiver only when its possible origins are known. */
function codemodNode(root: SgNode, object: SgNode, bindings: Bindings): boolean {
  const seen = new Set<Binding>();
  const definitions = new Set<Binding>();
  const withBinding = (binding: Binding, check: () => boolean): boolean => {
    if (seen.has(binding)) return false;
    seen.add(binding);
    const known = check();
    seen.delete(binding);
    return known;
  };
  const firstNamed = (node: SgNode | null | undefined) =>
    node?.children().find((child) => child.isNamed() && child.kind() !== "comment");
  const isDefinition = (expr: SgNode) => {
    const callee = expr.kind() === "call_expression" ? expr.field("function") : null;
    return callee?.field("property")?.text() === "definition" && isNode(callee.field("object"));
  };
  const nodeResult = (expr: SgNode | undefined): "absent" | "node" | "unknown" => {
    // A nullable result is still useful to callers that guard the value.
    if (expr?.kind() === "null") return "absent";
    if (expr?.kind() === "ternary_expression") {
      const yes = nodeResult(expr.field("consequence") ?? undefined);
      const no = nodeResult(expr.field("alternative") ?? undefined);
      if (yes === "unknown" || no === "unknown") return "unknown";
      return yes === "node" || no === "node" ? "node" : "absent";
    }
    return isNode(expr) ? "node" : "unknown";
  };
  const isNode = (expr: SgNode | null | undefined): boolean => {
    if (!expr) return false;
    if (["parenthesized_expression", "non_null_expression"].includes(expr.kind()))
      return isNode(firstNamed(expr));
    if (expr.kind() === "member_expression") {
      // `def.node` / `def.nameNode`, with reassignment from another lookup
      // on that definition's node allowed once its origin is known.
      if (!["node", "nameNode"].includes(expr.field("property")?.text() ?? "")) return false;
      const binding = bindingOf(bindings, expr.field("object"));
      if (!binding) return false;
      if (definitions.has(binding)) return true;
      return withBinding(binding, () => {
        const values = valuesOf(root, binding, bindings);
        if (!values || !isDefinition(values[0]!)) return false;
        definitions.add(binding);
        const known = values.slice(1).every(isDefinition);
        definitions.delete(binding);
        return known;
      });
    }
    const binding = bindingOf(bindings, expr);
    if (binding)
      return withBinding(binding, () => {
        const values = valuesOf(root, binding, bindings);
        if (values) return values.every(isNode);
        // Don't mistake assignments in a function for its parameter's
        // initial value, or overlook a write the AST walk didn't understand.
        if (binding.writes.length > 0) return false;
        if (nodeFromIteration(root, binding, bindings, isNode)) return true;
        return ["required_parameter", "optional_parameter"].some((kind) =>
          root.findAll({ rule: { kind } }).some((param) => {
            if (bindingOf(bindings, param.field("pattern")) !== binding) return false;
            const type = firstNamed(param.field("type"));
            const name = type?.kind() === "generic_type" ? type.field("name") : type;
            const imported = bindingOf(bindings, name);
            const initial = param.field("value");
            return (
              !!imported &&
              hasAstGrepImport(root, imported, bindings, ["SgNode", "SgRoot"]) &&
              (!initial || isNode(initial))
            );
          }),
        );
      });
    if (expr.kind() !== "call_expression") return false;
    const callee = expr.field("function");
    if (callee?.kind() === "member_expression") {
      const method = callee.field("property")?.text() ?? "";
      return NODE_METHODS.includes(method) && isNode(callee.field("object"));
    }
    const called = bindingOf(bindings, callee);
    if (!called || called.writes.length > 0) return false;
    if (hasAstGrepImport(root, called, bindings, ["parse"])) return true;
    return withBinding(called, () => {
      const fn = root
        .findAll({ rule: { kind: "function_declaration" } })
        .find((node) => bindingOf(bindings, node.field("name")) === called);
      const body = fn?.field("body");
      if (!body || fn?.children().some((node) => node.kind() === "async")) return false;
      const last = body
        .children()
        .filter((node) => node.isNamed() && node.kind() !== "comment")
        .at(-1);
      if (last?.kind() !== "return_statement") return false;
      const returns = body
        .findAll({ rule: { kind: "return_statement" } })
        .map((node) => nodeResult(firstNamed(node)));
      return returns.includes("node") && !returns.includes("unknown");
    });
  };
  return isNode(object);
}

/**
 * Node kinds a match can't be nested in another match of: a rule that
 * selects only these gives `findAll` results that never contain each other.
 */
const LEAF_KINDS = new Set([
  "identifier",
  "property_identifier",
  "shorthand_property_identifier",
  "type_identifier",
  "string_fragment",
  "number",
  "this",
  "true",
  "false",
  "null",
  "undefined",
  "string",
  "comment",
  "jsx_text",
]);

/**
 * Whether the edits a `commitEdits(edits)` call is given can't overlap, so
 * 2.1's first-wins changes nothing there: an array of at most one edit, or
 * `xs.findAll({ rule: { kind: <leaf> } }).map((x) => x.replace(...))`.
 */
function cannotOverlap(edits: SgNode, root: SgNode, bindings: () => Bindings): boolean {
  // Follow a local constant only if the call (or the next alias in this
  // chain) is its sole use. Passing it to a helper, capturing it elsewhere,
  // or exporting it may let other code mutate the array.
  if (edits.kind() === "identifier") {
    const index = bindings();
    const binding = bindingOf(index, edits);
    if (binding?.offsets.length !== 2 || binding.offsets[0] === edits.range().start.index)
      return false;
    const declared = root
      .findAll({ rule: { kind: "variable_declarator" } })
      .find((declaration) => bindingOf(index, declaration.field("name")) === binding);
    const statement = declared?.parent();
    const value = declared?.field("value");
    return (
      !!value &&
      !!statement?.children().some((child) => child.kind() === "const") &&
      statement.parent()?.kind() !== "export_statement" &&
      cannotOverlap(value, root, bindings)
    );
  }
  if (edits.kind() === "array") {
    // A spread (`[...edits]`) may hold any number of edits.
    const items = edits.children().filter((child) => child.isNamed());
    return items.length <= 1 && !items.some((item) => item.kind() === "spread_element");
  }
  if (edits.kind() !== "call_expression") return false;
  const callee = edits.field("function");
  if (callee?.kind() !== "member_expression" || callee.field("property")?.text() !== "map") {
    return false;
  }
  const source = callee.field("object");
  const mapper = edits
    .field("arguments")
    ?.children()
    .find((child) => child.isNamed());
  if (!source || !mapper || mapper.kind() !== "arrow_function") return false;
  // The mapped node itself is replaced: `(x) => x.replace(...)`.
  const single = mapper.field("parameter");
  const listed = mapper
    .field("parameters")
    ?.children()
    .filter((child) => child.isNamed());
  const param = single ?? (listed?.length === 1 ? listed[0] : undefined);
  const name = param?.kind() === "identifier" ? param.text() : param?.field("pattern")?.text();
  const body = mapper.field("body");
  if (!name || !body || !new RegExp(`^${name}\\s*\\.\\s*replace\\s*\\(`).test(body.text())) {
    return false;
  }
  // Of a findAll whose rule selects one leaf kind, and nothing else.
  const sourceCallee = source.kind() === "call_expression" ? source.field("function") : null;
  if (sourceCallee?.field("property")?.text() !== "findAll") return false;
  const kinds = [...source.text().matchAll(/\bkind\s*:\s*["'](\w+)["']/g)].map((m) => m[1]!);
  return (
    kinds.length === 1 &&
    LEAF_KINDS.has(kinds[0]!) &&
    !/\b(pattern|has|inside|any|all|not|matches)\s*:/.test(source.text())
  );
}

/**
 * Move a file's imports of the codemod modules to 2.1's layout, and rewrite
 * the calls that changed with them. `write` gets the new text; returns what
 * changed, or nothing when the file is already on 2.1's layout.
 */
function moduleLayout(
  path: string,
  text: string,
  write: (text: string) => void,
  info?: PackageInfo,
): ModuleLayoutChange | undefined {
  const language = languageOf(path);
  const changes: string[] = [];
  const todos: string[] = [];
  let current = text;
  let imports = codemodImports(parse(language, current).root());
  // 1.x transforms may import only the types package.
  const v1Types = /["']@codemod\.com\/jssg-types/.test(text);
  // Helper files of a transform may only call commitEdits.
  const edits21 = /\.(commitEdits|edited)\s*\(/.test(text);
  if (imports.length === 0 && !v1Types && !edits21) return undefined;
  const typed = language !== "javascript";

  // The local names the rewritten calls use.
  const localOf = (module: string, name: string) =>
    imports
      .find((i) => i.module === module && !i.typeOnly)
      ?.named.find((n) => n.imported === name && !n.type)?.local;
  const filesLocal = localOf("files", "files");
  // `import * as cf from "codemod/files"`: `cf.files.create(...)`.
  const filesNamespaces = imports
    .filter((i) => i.module === "files" && i.namespace && !i.reexport)
    .map((i) => i.namespace!);
  for (const match of current.matchAll(
    /(?:const|let|var)\s*\{[^}]*\bcreate\b[^}]*\}\s*=\s*([\w$.]*files)\b/g,
  )) {
    todos.push(
      `${path}: ${match[0]}: files.create is deprecated; write commitChanges([createFile(path, text)]) with createFile from codemod/files`,
    );
  }
  const voidCreate = [
    localOf("ast-grep", "createFile"),
    localOf("main", "createFile"),
    localOf("workflow", "createFile"),
  ].filter((name): name is string => !!name);
  const commitLocal = localOf("workflow", "commitChanges") ?? "commitChanges";
  const createLocal =
    localOf("files", "createFile") ??
    localOf("ast-edit", "createFile") ??
    voidCreate[0] ??
    "createFile";
  const needed = {
    semantic: new Set<string>(),
    createFile: false,
    commitChanges: false,
    types: new Set<string>(),
    semanticTypes: new Set<string>(),
  };

  // node.definition() / node.references() -> symbols(lang) lookups.
  const symbolic = symbolQueries(path, language, current, info, todos);
  current = symbolic.text;
  if (symbolic.used) {
    needed.semantic.add("symbols");
    changes.push(".definition()/.references() -> symbols(lang) from codemod/semantic");
    if (symbolic.helper && typed) {
      for (const name of ["SgNode", "SgRoot", "TypesMap"]) needed.types.add(name);
      needed.semanticTypes.add("AnalysisLanguage");
    }
    if (symbolic.definitionHelper) {
      for (const name of ["SgNode", "TypesMap"]) needed.types.add(name);
      for (const name of ["AnalysisLanguage", "DefinitionResult"]) needed.semanticTypes.add(name);
    }
  }

  // Only calls that rely on the 2.1 default need it made explicit.
  // Importing a 2.2 API does not switch the package out of compatibility
  // mode, and a call's explicit options don't affect other calls.
  if (!info?.currentEngine) {
    const root = parse(language, current).root();
    let bindings: Bindings | undefined;
    const edits = [];
    for (const call of root.findAll({ rule: { kind: "call_expression" } })) {
      const callee = call.field("function");
      if (callee?.kind() !== "member_expression") continue;
      const property = callee.field("property")?.text() ?? "";
      if (property !== "commitEdits" && property !== "edited") continue;
      const object = callee.field("object");
      const args = call.field("arguments");
      const given = args
        ?.children()
        .filter((child) => child.isNamed() && child.kind() !== "comment");
      if (!object || given?.length !== 1 || given[0]!.kind() === "spread_element") continue;
      const getBindings = () => (bindings ??= bindingsOf(path, current));
      if (cannotOverlap(given[0]!, root, getBindings)) continue;
      if (!codemodNode(root, object, getBindings())) {
        todos.push(
          `${path}: cannot tell if ${object.text()}.${property}() is an ast-grep call; add { overlaps: "first-wins" } only if it is`,
        );
        continue;
      }
      const at = given[0]!.range().end.index;
      edits.push({ startPos: at, endPos: at, insertedText: ', { overlaps: "first-wins" }' });
    }
    if (edits.length > 0) {
      current = root.commitEdits(edits, { overlaps: "first-wins" });
      changes.push(
        `${edits.length === 1 ? "a commitEdits call keeps" : "commitEdits calls keep"} 2.1's { overlaps: "first-wins" }`,
      );
    }
  }

  // forEachFile({ semanticAnalysis }) and runCallback(path, { semanticAnalysis }): 2.2 has neither.
  semanticAnalysisOption(path, language, current, todos);

  // Types 2.2 removed: a local alias where the file uses them.
  for (const entry of imports) {
    if (entry.module !== "ast-grep" && entry.module !== "main") continue;
    for (const name of Object.keys(REMOVED_TYPES)) {
      if (!entry.named.some((n) => n.imported === name)) continue;
      needed.types.add(name);
    }
  }

  // The void createFile(path, text) became a change for commitChanges().
  if (voidCreate.length > 0) {
    const root = parse(language, current).root();
    const edits = root
      .findAll({ rule: { kind: "call_expression" } })
      .filter((call) => voidCreate.includes(call.field("function")?.text() ?? ""))
      .map((call) => call.replace(`${commitLocal}([${call.text()}])`));
    if (edits.length > 0) {
      current = root.commitEdits(edits, { overlaps: "first-wins" });
      needed.commitChanges = true;
      changes.push(`createFile(path, text) -> ${commitLocal}([createFile(path, text)])`);
      todos.push(
        `${path}: createFile() now makes a change for commitChanges(), which fails when the file exists (the old createFile overwrote it)`,
      );
    }
  }

  // node.mutations(o) -> mutations(node, o); files.create(p, t) -> commitChanges([createFile(p, t)]).
  // Only a receiver that is a Codemod node or root is rewritten: other code
  // can have its own `mutations()` (`store.mutations()`). Anything else is
  // left as it is, with a TODO.
  const ambiguous = new Set<string>();
  for (let pass = 0; pass < 20; pass++) {
    const root = parse(language, current).root();
    let bindings: Bindings | undefined;
    const edits = [];
    for (const call of root.findAll({ rule: { kind: "call_expression" } })) {
      const callee = call.field("function");
      if (callee?.kind() !== "member_expression") continue;
      const object = callee.field("object");
      const property = callee.field("property")?.text() ?? "";
      const args = call.field("arguments");
      if (!object || !args || object.kind() === "this") continue;
      const inner = args.text().slice(1, -1).trim();
      if (
        NODE_QUERIES.includes(property) &&
        !codemodNode(root, object, (bindings ??= bindingsOf(path, current)))
      ) {
        ambiguous.add(
          `${path}: left ${object.text()}.${property}() as it is: if ${object.text()} is a Codemod node or root, write ${property}(${object.text()}${inner ? ", ..." : ""}) with ${property} from codemod/semantic`,
        );
      } else if (NODE_QUERIES.includes(property)) {
        edits.push(call.replace(`${property}(${object.text()}${inner ? `, ${inner}` : ""})`));
        needed.semantic.add(property);
      } else if (
        property === "create" &&
        ((filesLocal && object.text() === filesLocal) ||
          filesNamespaces.some((ns) => object.text() === `${ns}.files`))
      ) {
        edits.push(call.replace(`${commitLocal}([${createLocal}(${inner})])`));
        needed.createFile = true;
        needed.commitChanges = true;
      }
    }
    if (edits.length === 0) break;
    current = root.commitEdits(edits, { overlaps: "first-wins" });
  }
  todos.push(...ambiguous);
  for (const name of needed.semantic) {
    // symbols(lang) has its own line, for .definition()/.references().
    if (name !== "symbols") changes.push(`.${name}() -> ${name}() from codemod/semantic`);
  }
  if (needed.createFile)
    changes.push(`files.create(path, text) -> ${commitLocal}([createFile(path, text)])`);

  // Imports.
  const root = parse(language, current).root();
  imports = codemodImports(root);
  const added: CodemodImport[] = [];
  const target = (
    module: string,
    sep: string,
    typeOnly: boolean,
    reexport = false,
  ): CodemodImport => {
    const existing = [...imports, ...added].find(
      (i) =>
        i.module === module &&
        i.typeOnly === typeOnly &&
        i.reexport === reexport &&
        !i.namespace &&
        !i.star,
    );
    if (existing) return existing;
    const created: CodemodImport = {
      node: null,
      reexport,
      star: false,
      sep,
      module,
      quote: '"',
      typeOnly,
      defaultName: null,
      namespace: null,
      named: [],
      changed: true,
    };
    added.push(created);
    return created;
  };
  const move = (from: CodemodImport, names: Named[], module: string) => {
    if (names.length === 0) return;
    from.named = from.named.filter((n) => !names.includes(n));
    from.changed = true;
    const to = target(module, from.sep, from.typeOnly, from.reexport);
    for (const name of names) {
      if (!to.named.some((n) => n.local === name.local)) to.named.push(name);
    }
    to.changed = true;
    changes.push(
      `${names.map((n) => n.imported).join(", ")}: codemod${from.sep}${from.module} -> codemod${from.sep}${module}`,
    );
  };
  for (const entry of imports) {
    const before = `codemod${entry.sep}${entry.module}`;
    if (entry.module === "main") {
      entry.module = "ast-grep";
      entry.changed = true;
      changes.push(`${before} -> codemod${entry.sep}ast-grep`);
    } else if (entry.module.startsWith("langs/")) {
      entry.module = `ast-grep/${entry.module}`;
      entry.changed = true;
      changes.push(`${before} -> codemod${entry.sep}${entry.module}`);
    } else if (entry.module === "llm" && entry.sep === "/") {
      // `codemod:llm` is codemod 1.x's, which 1.x transforms keep.
      entry.module = "ai";
      if (entry.defaultName) {
        entry.named.push({ imported: "generate", local: entry.defaultName, type: false });
        entry.defaultName = null;
      }
      entry.changed = true;
      changes.push(`${before} -> codemod/ai`);
    }
    if (entry.module === "ast-grep") {
      move(
        entry,
        entry.named.filter((n) => TO_SEMANTIC.has(n.imported)),
        "semantic",
      );
      move(
        entry,
        entry.named.filter((n) => n.imported === "createFile"),
        "files",
      );
      if ((entry.namespace || entry.defaultName) && entry.node) {
        const name = entry.namespace ?? entry.defaultName;
        const uses = [...TO_SEMANTIC, "createFile"].filter((member) =>
          new RegExp(`\\b${name}\\.${member}\\b`).test(current),
        );
        if (uses.length > 0) {
          todos.push(
            `${path}: ${uses.map((m) => `${name}.${m}`).join(", ")}: ${uses.includes("createFile") ? "createFile is in codemod/files; " : ""}the analyses are in codemod/semantic now`,
          );
        }
      }
    } else if (entry.module === "ast-edit") {
      move(
        entry,
        entry.named.filter((n) => TO_FILES.has(n.imported)),
        "files",
      );
    } else if (entry.module === "workflow") {
      move(
        entry,
        entry.named.filter((n) => n.imported === "createFile"),
        "files",
      );
    }
  }
  const ensure = (module: string, name: string) => {
    const has = [...imports, ...added].some(
      (i) =>
        i.module === module && !i.typeOnly && i.named.some((n) => n.imported === name && !n.type),
    );
    if (has) return;
    const to = target(module, imports[0]?.sep ?? "/", false);
    to.named.push({
      imported: name,
      local: name === "commitChanges" ? commitLocal : name === "createFile" ? createLocal : name,
      type: false,
    });
    to.changed = true;
  };
  for (const name of needed.semantic) ensure("semantic", name);
  if (needed.createFile) ensure("files", "createFile");
  if (needed.commitChanges) ensure("workflow", "commitChanges");

  // The removed types leave the import; their stand-ins need these.
  const aliases: string[] = [];
  for (const entry of imports) {
    const removed = entry.named.filter((n) => n.imported in REMOVED_TYPES);
    if (removed.length === 0) continue;
    entry.named = entry.named.filter((n) => !(n.imported in REMOVED_TYPES));
    entry.changed = true;
    for (const name of removed) {
      if (!new RegExp(`\\b${name.local}\\b`).test(current.replace(entry.node?.text() ?? "", "")))
        continue;
      const alias = REMOVED_TYPES[name.imported]!.replace(
        `type ${name.imported}`,
        `type ${name.local}`,
      );
      if (!aliases.includes(alias)) aliases.push(alias);
      for (const type of ["SgNode", "SgRoot", "TypesMap"]) needed.types.add(type);
    }
    changes.push(`${removed.map((n) => n.imported).join(", ")}: removed in 2.2, now a local type`);
  }
  if (typed) {
    const ensureType = (module: string, name: string) => {
      const has = [...imports, ...added].some(
        (i) => i.module === module && !i.reexport && i.named.some((n) => n.imported === name),
      );
      const bound = new RegExp(
        `\\b(type|interface|class)\\s+${name}\\b|import[^;]*\\b${name}\\b[^;]*from`,
      );
      if (has || bound.test(current)) return;
      const to = target(module, imports[0]?.sep ?? "/", true);
      to.named.push({ imported: name, local: name, type: false });
      to.changed = true;
    };
    for (const name of needed.types) {
      if (name in REMOVED_TYPES) continue;
      ensureType("ast-grep", name);
    }
    for (const name of needed.semanticTypes) ensureType("semantic", name);
  }

  const changedImports = imports.filter((i) => i.changed && i.node);
  if (
    changedImports.length === 0 &&
    added.length === 0 &&
    current === text &&
    aliases.length === 0
  ) {
    return todos.length > 0 ? { path, changes: [], todos } : undefined;
  }
  const typesBlock = typed && aliases.length > 0 ? `\n${aliases.join("\n")}` : "";
  if (imports.length === 0) {
    // No codemod import to add to: the new ones go before the file's first import.
    const first = root.find({ rule: { kind: "import_statement" } });
    const printed = added.map(printImport).join("\n");
    const next = first
      ? root.commitEdits([first.replace(`${printed}\n${first.text()}`)])
      : `${printed}\n${current}`;
    if (next === text) return todos.length > 0 ? { path, changes: [], todos } : undefined;
    write(next);
    return { path, changes: [...new Set(changes)], todos };
  }
  const last = imports[imports.length - 1]!;
  const edits = [];
  for (const entry of imports) {
    if (
      !entry.node ||
      (!entry.changed && entry !== last) ||
      (!entry.changed && added.length === 0 && !typesBlock)
    )
      continue;
    const empty = !entry.defaultName && !entry.namespace && !entry.star && entry.named.length === 0;
    let printed = entry.changed ? (empty ? REMOVED : printImport(entry)) : entry.node.text();
    if (entry === last && (added.length > 0 || typesBlock)) {
      printed =
        [printed, ...added.map(printImport)].filter((t) => t !== REMOVED).join("\n") || REMOVED;
      printed += typesBlock;
    }
    edits.push(entry.node.replace(printed));
  }
  let next = edits.length > 0 ? root.commitEdits(edits) : current;
  next = next.replace(new RegExp(`^[ \\t]*${REMOVED}[ \\t]*\\r?\\n?`, "gm"), "");
  if (next === text) return todos.length > 0 ? { path, changes: [], todos } : undefined;
  write(next);
  return { path, changes: [...new Set(changes)], todos };
}

/**
 * `node.definition()` and `node.references()` as `symbols(lang)` lookups,
 * with 2.1's results: `definition` gives the first definition edge (its
 * `node`, `root` and `kind`) or null; `references` the reference nodes by
 * file, `[{ root, nodes }]`, from a helper added to the file. 2.1 kept
 * references in the node's file unless the workflow asked for the
 * workspace: so does the helper. `lang` comes from the language types the
 * file imports, the package's workflow, or `parse(lang, ...)`; without one
 * the call stays, with a TODO naming `symbols(lang)`. An uncertain receiver
 * gets the TODO too; `this.definition()` is left alone.
 */
function symbolQueries(
  path: string,
  language: string,
  text: string,
  info: PackageInfo | undefined,
  todos: string[],
): { text: string; used: boolean; helper: boolean; definitionHelper: boolean } {
  const typed = language !== "javascript";
  const lang = analysedLanguage(text, info);
  const root = parse(language, text).root();
  let bindings: Bindings | undefined;
  const edits = [];
  const commented = new Set<number>();
  let used = false;
  let helper = false;
  let definitionHelper = false;
  for (const call of root.findAll({ rule: { kind: "call_expression" } })) {
    const callee = call.field("function");
    if (callee?.kind() !== "member_expression") continue;
    const object = callee.field("object");
    const property = callee.field("property")?.text() ?? "";
    const args = call.field("arguments");
    if (!object || !args || (property !== "definition" && property !== "references")) continue;
    if (object.kind() === "this") continue;
    const node = object.text();
    const known = codemodNode(root, object, (bindings ??= bindingsOf(path, text)));
    if (lang && known) {
      used = true;
      if (property === "definition" && typed) {
        // The lookup's edge is typed for any language; 2.1's result was
        // DefinitionResult<M> of the node's language types.
        definitionHelper = true;
        edits.push(call.replace(`definitionByNode(${node}, ${JSON.stringify(lang)})`));
      } else if (property === "definition") {
        edits.push(
          call.replace(`(symbols(${JSON.stringify(lang)}).definition.get(${node})?.[0] ?? null)`),
        );
      } else {
        helper = true;
        edits.push(
          call.replace(
            `referencesByFile(${node}, ${JSON.stringify(lang)}, ${info?.workspace ? "false" : "true"})`,
          ),
        );
      }
      continue;
    }
    const why = known
      ? `${node}.${property}() was removed in 2.2`
      : `cannot tell if ${node}.${property}() is an ast-grep call; check before migrating it`;
    const note = `${why}: use symbols(${lang ? JSON.stringify(lang) : "lang"}).${property}.get(${node}) from codemod/semantic for ast-grep nodes`;
    todos.push(`${path}: ${note}`);
    let statement = call;
    for (const ancestor of call.ancestors()) {
      statement = ancestor;
      if (["statement_block", "program", "class_body"].includes(ancestor.parent()?.kind() ?? ""))
        break;
    }
    const at = charIndex(text, statement.range().start.index);
    const lineStart = text.lastIndexOf("\n", at - 1) + 1;
    const previous = text.slice(text.lastIndexOf("\n", lineStart - 2) + 1, lineStart);
    if (commented.has(lineStart) || previous.includes(TODO_MARK)) continue;
    commented.add(lineStart);
    const indent = /^[ \t]*/.exec(text.slice(lineStart))![0];
    const lineByte = byteIndex(text, lineStart);
    edits.push({
      startPos: lineByte,
      endPos: lineByte,
      insertedText: `${indent}${TODO_MARK}: ${note}\n`,
    });
  }
  if (edits.length === 0) return { text, used, helper, definitionHelper };
  let next = root.commitEdits(edits, { overlaps: "first-wins" });
  if (definitionHelper && !/\bfunction definitionByNode\b/.test(next)) {
    next = `${next.replace(/\n*$/, "\n")}\n${DEFINITION_HELPER}`;
  }
  if (helper && !/\bfunction referencesByFile\b/.test(next)) {
    next = `${next.replace(/\n*$/, "\n")}\n${referencesHelper(typed)}`;
  }
  return { text: next, used, helper, definitionHelper };
}

/** 2.1's `node.definition()` over `symbols(lang).definition`, for typed files. */
const DEFINITION_HELPER = [
  "/** `node.definition()` as in 2.1: the declaration a name means, or null (written by `codemod workflow upgrade`). */",
  "function definitionByNode<M extends TypesMap>(node: SgNode<M>, lang: AnalysisLanguage): DefinitionResult<M> | null {",
  "  return (symbols(lang).definition.get(node)?.[0] ?? null) as unknown as DefinitionResult<M> | null;",
  "}",
  "",
].join("\n");

/** 2.1's `node.references()` over `symbols(lang).references`, as the upgrade writes it. */
function referencesHelper(typed: boolean): string {
  const lines = typed
    ? [
        "/** `node.references()` as in 2.1: the uses of a name, by file (written by `codemod workflow upgrade`). */",
        "function referencesByFile<M extends TypesMap>(node: SgNode<M>, lang: AnalysisLanguage, ownFile: boolean) {",
        "  const files = new Map<string, { root: SgRoot<M>; nodes: Array<SgNode<M>> }>();",
        "  for (const edge of symbols(lang).references.get(node as unknown as SgNode) ?? []) {",
        "    const root = edge.node.getRoot() as unknown as SgRoot<M>;",
        "    if (ownFile && root.filename() !== node.getRoot().filename()) continue;",
        "    const file = files.get(root.filename()) ?? { root, nodes: [] };",
        "    file.nodes.push(edge.node as unknown as SgNode<M>);",
        "    files.set(root.filename(), file);",
        "  }",
        "  return [...files.values()];",
        "}",
      ]
    : [
        "/** `node.references()` as in 2.1: the uses of a name, by file (written by `codemod workflow upgrade`). */",
        "function referencesByFile(node, lang, ownFile) {",
        "  const files = new Map();",
        "  for (const edge of symbols(lang).references.get(node) ?? []) {",
        "    const root = edge.node.getRoot();",
        "    if (ownFile && root.filename() !== node.getRoot().filename()) continue;",
        "    const file = files.get(root.filename()) ?? { root, nodes: [] };",
        "    file.nodes.push(edge.node);",
        "    files.set(root.filename(), file);",
        "  }",
        "  return [...files.values()];",
        "}",
      ];
  return `${lines.join("\n")}\n`;
}

/**
 * The language `symbols(lang)` is asked about for a file: from the language
 * types it imports (`codemod/ast-grep/langs/javascript`,
 * `@codemod.com/jssg-types/langs/tsx`), `parse("lang", ...)`, or its
 * package's workflow. JavaScript's languages share their analyses, so any
 * of them gives "typescript". Null when the file names none, or several
 * that don't share analyses.
 */
function analysedLanguage(text: string, info: PackageInfo | undefined): string | null {
  const found = new Set<string>();
  const patterns = [
    /["'](?:@codemod\.com\/jssg-types|codemod[/:](?:ast-grep\/)?)\/?langs\/([\w-]+)["']/g,
    /\bparse\s*(?:<[^>]*>)?\(\s*["']([\w-]+)["']/g,
    /\blanguage:\s*["']([\w-]+)["']/g,
  ];
  for (const pattern of patterns) {
    for (const match of text.matchAll(pattern)) found.add(match[1]!);
  }
  if (found.size === 0) for (const language of info?.languages ?? []) found.add(language);
  const langs = [...found];
  if (langs.length === 0) return null;
  if (langs.every((lang) => JS_FAMILY.includes(lang))) return "typescript";
  return langs.length === 1 ? langs[0]! : null;
}

/**
 * `semanticAnalysis` of `forEachFile` selectors and `runCallback` options:
 * 2.2's lookups always see the whole target. `"workspace"` stays (2.2
 * ignores it, with a note in the step's log, and a package left in
 * compatibility mode still needs it); `"file"`, a `root` and anything else
 * get a TODO, since answers can now come from other files.
 */
function semanticAnalysisOption(path: string, language: string, text: string, todos: string[]) {
  const root = parse(language, text).root();
  for (const pair of root.findAll({ rule: { kind: "pair" } })) {
    const key = pair.field("key")?.text().replace(/["']/g, "");
    if (key !== "semanticAnalysis") continue;
    const call = pair.ancestors().find((a) => a.kind() === "call_expression");
    const callee = call?.field("function")?.text() ?? "";
    if (!/(?:^|\.)(forEachFile|runCallback)$/.test(callee)) continue;
    const value = pair.field("value")?.text() ?? "";
    const workspace =
      /^["']workspace["']$/.test(value) || /^\{\s*mode:\s*["']workspace["']\s*,?\s*\}$/.test(value);
    if (workspace) continue;
    todos.push(
      `${path}: semanticAnalysis: ${value} was removed: lookups see the whole target in 2.2; narrow them with symbols(lang, { root }), or compare node.getRoot().filename() to stay in the file`,
    );
  }
}

/** The string index of UTF-8 byte `byte` of `text`: node positions are bytes. */
function charIndex(text: string, byte: number): number {
  let bytes = 0;
  let index = 0;
  while (index < text.length && bytes < byte) {
    const code = text.codePointAt(index)!;
    bytes += code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
    index += code > 0xffff ? 2 : 1;
  }
  return index;
}

/** The UTF-8 byte offset of string index `index` of `text`, for edits. */
function byteIndex(text: string, index: number): number {
  let bytes = 0;
  for (let at = 0; at < index; ) {
    const code = text.codePointAt(at)!;
    bytes += code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
    at += code > 0xffff ? 2 : 1;
  }
  return bytes;
}
