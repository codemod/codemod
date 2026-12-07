// The workflow `codemod workflow upgrade` runs on the package (or
// directory of packages) being upgraded. The translator stays in Rust
// (`planUpgrade`, crates/workflow/src/compat/plan.rs); every change goes
// through the engine: dry-run diff, one commit.
//
// Then it moves imports of the codemod modules to where 2.1 has them
// (`moduleLayout` below): the analyses to `codemod/semantic`, the file
// changes to `codemod/files`, `codemod/llm` to `codemod/ai`, and the
// deprecated `codemod/main` and `codemod/langs/*` to `codemod/ast-grep`.
//
// Each package's version is detected first (`detectPackage`: workflow.yaml
// is 1.x, else the `codemod` dependency in package.json), and each file's
// from what it imports and calls (`fileVersion`). Code written for 1.x or
// 2.0 then gets 2.1's API changes (`apiChanges` below): what keeps 2.0's
// behavior is rewritten, and what a person has to decide is a TODO.
import { commitChanges, fail, forEachFile, step } from "codemod/workflow";
import { createFile, files } from "codemod/files";
import { parse } from "codemod/ast-grep";
import type { Edit, SgNode } from "codemod/ast-grep";
import type { Frozen } from "codemod/workflow";
import { planUpgrade } from "codemod/compat";

interface Params {
  /** Keep the YAML workflow files next to the new workflow.ts files. */
  keepYaml?: boolean;
  /** One workflow file of the target's package, instead of the whole target. */
  file?: string;
}

type Plan = Frozen<ReturnType<typeof planUpgrade>>;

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
  const found: readonly Plan[] = params.file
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
  // Before the YAML upgrade: a converted package is 1.x.
  const detected = await step("Detect versions", () => plans.map(detectPackage));
  const upgrading = plans.filter((plan) => plan.converted.length > 0);
  if (upgrading.length > 0) await upgradeYaml(upgrading, params);
  // What the YAML upgrade just wrote is 2.1 code.
  const generated = upgrading.flatMap((plan) => plan.create.map((c) => c.path));
  const modules = await step(
    "Update codemod imports",
    forEachFile({ include: SOURCES, exclude: SKIPPED, containing: "codemod" }, (file) => {
      const from = generated.includes(file.path)
        ? "2.1"
        : (packageOf(detected, file.path)?.from ?? "unknown");
      return upgradeSource(file.path, file.text, from, (text) => file.write(text));
    }),
  );
  return {
    detected,
    upgraded: upgrading.map(({ package: name, converted, warnings, notes, rewrite: changed }) => ({
      package: name,
      converted,
      manifest: changed.some((r) => r.path.endsWith("codemod.yaml")),
      warnings,
      notes,
    })),
    modules: [...modules.outputs.filter((m) => m !== undefined), ...dependencyTodos(detected)],
  };
}

/** Upgrade the packages with workflow.yaml files to workflow.ts. */
async function upgradeYaml(upgrading: Plan[], params: Params) {
  // One step, so one commit: each file rewritten or removed in its own
  // callback, and each package's new files created from the callback of
  // its first YAML workflow.
  const rewrite: Record<string, string> = Object.fromEntries(
    upgrading.flatMap((p) => p.rewrite.map((r) => [r.path, r.text])),
  );
  const remove = params.keepYaml ? [] : upgrading.flatMap((p) => p.remove);
  const createAt: Record<string, Plan["create"]> = Object.fromEntries(
    upgrading.map((p) => [p.remove[0], p.create]),
  );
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
      else if (file.path in rewrite) file.write(rewrite[file.path]!);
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
  /** The codemod version the file was written for, as detected. */
  from?: Version;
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

interface Named {
  imported: string;
  local: string;
  type: boolean;
}

/** An import of a codemod module, as `moduleLayout` reads and writes it. */
interface CodemodImport {
  node: SgNode | null;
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

/**
 * Move a file's imports of the codemod modules to 2.1's layout, and rewrite
 * the calls that changed with them. `write` gets the new text; returns what
 * changed, or nothing when the file is already on 2.1's layout.
 */
function moduleLayout(
  path: string,
  text: string,
  write: (text: string) => void,
): ModuleLayoutChange | undefined {
  const language = languageOf(path);
  const changes: string[] = [];
  const todos: string[] = [];
  let current = text;
  let imports = codemodImports(parse(language, current).root());
  if (imports.length === 0) return undefined;

  // The local names the rewritten calls use.
  const localOf = (module: string, name: string) =>
    imports
      .find((i) => i.module === module && !i.typeOnly)
      ?.named.find((n) => n.imported === name && !n.type)?.local;
  const filesLocal = localOf("files", "files");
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
  const needed = { semantic: new Set<string>(), createFile: false, commitChanges: false };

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
  for (let pass = 0; pass < 20; pass++) {
    const root = parse(language, current).root();
    const edits = [];
    for (const call of root.findAll({ rule: { kind: "call_expression" } })) {
      const callee = call.field("function");
      if (callee?.kind() !== "member_expression") continue;
      const object = callee.field("object");
      const property = callee.field("property")?.text() ?? "";
      const args = call.field("arguments");
      if (!object || !args || object.kind() === "this") continue;
      const inner = args.text().slice(1, -1).trim();
      if (NODE_QUERIES.includes(property)) {
        edits.push(call.replace(`${property}(${object.text()}${inner ? `, ${inner}` : ""})`));
        needed.semantic.add(property);
      } else if (filesLocal && property === "create" && object.text() === filesLocal) {
        edits.push(call.replace(`${commitLocal}([${createLocal}(${inner})])`));
        needed.createFile = true;
        needed.commitChanges = true;
      }
    }
    if (edits.length === 0) break;
    current = root.commitEdits(edits, { overlaps: "first-wins" });
  }
  for (const name of needed.semantic) changes.push(`.${name}() -> ${name}() from codemod/semantic`);
  if (needed.createFile)
    changes.push(`files.create(path, text) -> ${commitLocal}([createFile(path, text)])`);

  // Imports.
  const root = parse(language, current).root();
  imports = codemodImports(root);
  const added: CodemodImport[] = [];
  const target = (module: string, sep: string, typeOnly: boolean): CodemodImport => {
    const existing = [...imports, ...added].find(
      (i) => i.module === module && i.typeOnly === typeOnly && !i.namespace,
    );
    if (existing) return existing;
    const created: CodemodImport = {
      node: null,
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
    const to = target(module, from.sep, from.typeOnly);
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
    const to = target(module, "/", false);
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

  const changedImports = imports.filter((i) => i.changed && i.node);
  if (changedImports.length === 0 && added.length === 0 && current === text) return undefined;
  const last = imports[imports.length - 1]!;
  const edits = [];
  for (const entry of imports) {
    if (!entry.node || (!entry.changed && entry !== last) || (!entry.changed && added.length === 0))
      continue;
    const empty = !entry.defaultName && !entry.namespace && entry.named.length === 0;
    let printed = entry.changed ? (empty ? REMOVED : printImport(entry)) : entry.node.text();
    if (entry === last && added.length > 0) {
      printed =
        [printed, ...added.map(printImport)].filter((t) => t !== REMOVED).join("\n") || REMOVED;
    }
    edits.push(entry.node.replace(printed));
  }
  let next = edits.length > 0 ? root.commitEdits(edits) : current;
  next = next.replace(new RegExp(`^[ \\t]*${REMOVED}[ \\t]*\\r?\\n?`, "gm"), "");
  if (next === text) return undefined;
  write(next);
  return { path, changes: [...new Set(changes)], todos };
}

// ---- Versions -------------------------------------------------------------

/** The codemod version a package or file was written for. */
type Version = "1.x" | "2.0" | "2.1" | "unknown";

/** A package's version, and why. */
interface Detected {
  package: string;
  from: Version;
  /** package.json's `codemod` range, and which package.json. */
  dependency: { readonly manifest: string; readonly range: string } | null;
  evidence: readonly string[];
}

/** workflow.yaml is 1.x; otherwise the `codemod` dependency says. */
function detectPackage(plan: Plan): Detected {
  const dependency = codemodDependency(plan.package);
  const evidence: string[] = [];
  let from: Version = "unknown";
  if (dependency) {
    from = versionOfRange(dependency.range);
    evidence.push(`${dependency.manifest}: codemod ${dependency.range}`);
  }
  if (plan.converted.length > 0) {
    from = "1.x";
    evidence.push(...plan.converted.map((c) => `${c.from}: a workflow.yaml (codemod 1.x)`));
  }
  return { package: plan.package, from, dependency, evidence };
}

/** The nearest package.json from `dir` up to the target that depends on codemod. */
function codemodDependency(dir: string): Detected["dependency"] {
  const parts = dir === "." ? [] : dir.split("/");
  for (let n = parts.length; n >= 0; n--) {
    const manifest = [...parts.slice(0, n), "package.json"].join("/");
    if (!files.exists(manifest)) continue;
    let json: Record<string, Record<string, unknown> | undefined>;
    try {
      json = JSON.parse(files.read(manifest));
    } catch {
      continue;
    }
    for (const field of [
      "dependencies",
      "devDependencies",
      "peerDependencies",
      "optionalDependencies",
    ]) {
      const range = json[field]?.["codemod"];
      if (typeof range === "string") return { manifest, range };
    }
  }
  return null;
}

/** `^2.0.3` is 2.0, `~2.1.0` and `3` are 2.1 (or later), `workspace:*` is unknown. */
function versionOfRange(range: string): Version {
  const match = /(\d+)(?:\.(\d+))?/.exec(range.replace(/^npm:codemod@/, ""));
  if (!match || range.startsWith("workspace:")) return "unknown";
  const major = Number(match[1]);
  const minor = match[2] === undefined ? undefined : Number(match[2]);
  if (major === 1) return "1.x";
  if (major === 2 && minor === 0) return "2.0";
  if ((major === 2 && minor !== undefined) || major > 2) return "2.1";
  return "unknown";
}

/** The package a target path is in: the deepest one. */
function packageOf(detected: readonly Detected[], path: string): Detected | undefined {
  let found: Detected | undefined;
  for (const entry of detected) {
    const inside = entry.package === "." || path.startsWith(`${entry.package}/`);
    if (inside && (!found || entry.package.length > found.package.length)) found = entry;
  }
  return found;
}

/** Imports and calls only 2.0 (or 1.x) code has. */
const WRITTEN_FOR_2_0 = [
  /["']codemod[/:](llm|main)["']/,
  /["']codemod[/:]langs\//,
  /\.(definition|references)\s*\(/,
  /\bsemanticAnalysis\s*:/,
];

/** Modules that are new in 2.1. */
const WRITTEN_FOR_2_1 = /["']codemod[/:](semantic|ast-edit)["']/;

/**
 * A file's version: what it imports and calls, before its package's. A file
 * that still has a 2.0 API was written for 2.0, whatever package.json says.
 */
function fileVersion(text: string, packageFrom: Version): Version {
  if (WRITTEN_FOR_2_0.some((marker) => marker.test(text))) {
    return packageFrom === "1.x" ? "1.x" : "2.0";
  }
  if (WRITTEN_FOR_2_1.test(text)) return "2.1";
  return packageFrom;
}

/** A package that still depends on codemod 1.x or 2.0. */
function dependencyTodos(detected: readonly Detected[]): ModuleLayoutChange[] {
  const seen = new Set<string>();
  const found: ModuleLayoutChange[] = [];
  for (const { from, dependency } of detected) {
    if (!dependency || seen.has(dependency.manifest)) continue;
    const pinned = versionOfRange(dependency.range);
    if (pinned !== "1.x" && pinned !== "2.0") continue;
    seen.add(dependency.manifest);
    found.push({
      path: dependency.manifest,
      from,
      changes: [`depends on codemod ${dependency.range} (${pinned})`],
      todos: [
        `${dependency.manifest}: depends on codemod ${dependency.range}; the upgraded code needs 2.1: npm install --save-dev codemod@^2.1`,
      ],
    });
  }
  return found;
}

/**
 * One file: 2.1's module layout, then, for code written for 1.x or 2.0,
 * 2.1's API changes. Writes once; returns what changed and the TODOs.
 */
function upgradeSource(
  path: string,
  text: string,
  packageFrom: Version,
  write: (text: string) => void,
): ModuleLayoutChange | undefined {
  const from = fileVersion(text, packageFrom);
  let current = text;
  const layout = moduleLayout(path, text, (next) => {
    current = next;
  });
  const changes = [...(layout?.changes ?? [])];
  const todos = [...(layout?.todos ?? [])];
  if (from === "1.x" || from === "2.0") {
    const api = apiChanges(path, current);
    current = api.text;
    changes.push(...api.changes);
    todos.push(...api.todos);
  }
  if (current !== text) write(current);
  if (current === text && todos.length === 0) return undefined;
  return {
    path,
    from,
    changes: changes.length > 0 ? [...new Set(changes)] : ["nothing rewritten, see the TODOs"],
    todos: [...new Set(todos)],
  };
}

// ---- 2.0 -> 2.1 API changes -----------------------------------------------

/** SgNode methods that return nodes; `find` and `findAll` without a function argument. */
const NODE_RETURNING = new Set([
  "find",
  "findAll",
  "root",
  "parent",
  "field",
  "fieldChildren",
  "child",
  "children",
  "ancestors",
  "next",
  "nextAll",
  "prev",
  "prevAll",
]);

const FUNCTION_KINDS: ReadonlySet<string> = new Set([
  "arrow_function",
  "function_expression",
  "function",
  "function_declaration",
  "method_definition",
  "generator_function",
  "generator_function_declaration",
]);

function isFunction(node: SgNode): boolean {
  return FUNCTION_KINDS.has(String(node.kind()));
}

/** Bindings of `@jssg/utils` whose results changed in 2.1. */
const JSSG_UTILS_BINDINGS = new Set(["importBindingOf", "resolveDefinition", "renameReferences"]);

/** Types of `codemod/ast-grep` that 2.1 removed. */
const REMOVED_TYPES = new Set(["DefinitionOptions", "FileReferences"]);

/**
 * 2.1's API changes in a file written for 1.x or 2.0 (on the text with 2.1's
 * module layout already):
 *
 * - `x.commitEdits(edits)` keeps 2.0's "first edit wins" with
 *   `{ overlaps: "first-wins" }` (2.1 throws on overlapping edits).
 * - `forEachFile({ semanticAnalysis })`: removed (2.1 ignores it); a TODO
 *   when it narrowed lookups to the file or a root.
 * - `forEachFile({ include: [] })` and `forEachFile([])`: 2.0 selected every
 *   file of the language, 2.1 none; the empty list goes. A list that is not
 *   written out may be empty: a TODO.
 * - TODOs for what has no 1:1 rewrite: `node.definition()` and
 *   `node.references()`, a step or callback that returns an SgNode, the
 *   removed `DefinitionOptions` / `FileReferences`, and `@jssg/utils`'s
 *   binding helpers.
 */
function apiChanges(
  path: string,
  text: string,
): { text: string; changes: string[]; todos: string[] } {
  const language = languageOf(path);
  const root = parse(language, text).root();
  const changes: string[] = [];
  const todos: string[] = [];
  const at = (node: SgNode) => `${path}:${node.range().start.line + 1}`;
  const imports = codemodImports(root);
  const localsOf = (module: string, name: string) =>
    new Set([
      name,
      ...imports
        .filter((i) => i.module === module)
        .flatMap((i) => i.named.filter((n) => n.imported === name).map((n) => n.local)),
    ]);
  const forEachFileNames = localsOf("workflow", "forEachFile");
  const stepNames = localsOf("workflow", "step");
  const edits: Edit[] = [];

  for (const entry of imports) {
    if (entry.module !== "ast-grep") continue;
    const removed = entry.named.filter((n) => REMOVED_TYPES.has(n.imported));
    if (removed.length > 0 && entry.node) {
      todos.push(
        `${at(entry.node)}: ${removed.map((n) => n.imported).join(", ")}: removed in 2.1 (definition and references are symbols(lang).definition / .references of codemod/semantic)`,
      );
    }
  }
  for (const node of root.findAll({ rule: { kind: "import_statement" } })) {
    if (!/^["']@jssg\/utils/.test(node.field("source")?.text() ?? "")) continue;
    const used = node
      .findAll({ rule: { kind: "import_specifier" } })
      .map((spec) => spec.field("name")?.text() ?? "")
      .filter((name) => JSSG_UTILS_BINDINGS.has(name));
    if (used.length > 0) {
      todos.push(
        `${at(node)}: ${used.join(", ")} of @jssg/utils run on codemod/semantic in 2.1: they follow re-exports, and can be null (or []) where 2.0 found a node, e.g. for a shadowing local`,
      );
    }
  }

  for (const call of root.findAll({ rule: { kind: "call_expression" } })) {
    const callee = call.field("function");
    const args = call.field("arguments");
    if (!callee || !args) continue;
    const list = args.children().filter((a) => a.isNamed() && a.kind() !== "comment");
    if (callee.kind() === "member_expression") {
      const property = callee.field("property")?.text();
      if (property === "commitEdits" && list.length === 1) {
        edits.push(args.replace(`(${list[0]!.text()}, { overlaps: "first-wins" })`));
        changes.push(
          '.commitEdits(edits) -> .commitEdits(edits, { overlaps: "first-wins" }): 2.0 kept the first of overlapping edits, 2.1 throws (drop the option to get the error)',
        );
      } else if (
        (property === "definition" || property === "references") &&
        list.length <= 1 &&
        callee.field("object")?.kind() !== "this"
      ) {
        todos.push(
          property === "definition"
            ? `${at(call)}: ${callee.text()}() is gone in 2.1 (it throws): symbols(lang).definition.get(node)?.[0] from codemod/semantic; the result has no .root (edge.node.getRoot()), is undefined rather than null, and always follows imports`
            : `${at(call)}: ${callee.text()}() is gone in 2.1 (it throws): symbols(lang).references.get(node) ?? [] from codemod/semantic, one { node } per use instead of { root, nodes } per file`,
        );
      }
      continue;
    }
    const name = callee.text();
    if (forEachFileNames.has(name) && list.length > 0) {
      selectorChanges(list[0]!, at, edits, changes, todos);
    }
    if (stepNames.has(name) || forEachFileNames.has(name)) {
      for (const arg of list) {
        if (!isFunction(arg)) continue;
        for (const returned of returnedBy(arg)) {
          const node = returnsNode(returned);
          if (!node) continue;
          todos.push(
            `${at(returned)}: returns an SgNode (${short(node.text())}): 2.0 failed the step, 2.1 records node.key(), a string, so .text() or .field() on it later is undefined. Return node.text(), or the key and find the node again with parse(file).nodeByKey(key)`,
          );
        }
      }
    }
  }

  const next = edits.length > 0 ? root.commitEdits(edits, { overlaps: "first-wins" }) : text;
  return { text: next, changes, todos };
}

/** `forEachFile`'s first argument: `semanticAnalysis`, and an empty `include`. */
function selectorChanges(
  selector: SgNode,
  at: (node: SgNode) => string,
  edits: Edit[],
  changes: string[],
  todos: string[],
) {
  const named = (node: SgNode) =>
    node.children().filter((c) => c.isNamed() && c.kind() !== "comment");
  const kind = selector.kind();
  if (kind === "array") {
    if (named(selector).length === 0) {
      edits.push(selector.replace("{}"));
      changes.push("forEachFile([]) -> forEachFile({}): 2.0 selected every file of the language");
    } else if (named(selector).some((e) => e.kind() === "spread_element")) {
      todos.push(emptyListTodo(at(selector)));
    }
    return;
  }
  if (kind === "string" || kind === "template_string") return;
  if (kind !== "object") {
    todos.push(emptyListTodo(at(selector)));
    return;
  }
  const removed: SgNode[] = [];
  for (const pair of selector.children()) {
    if (pair.kind() !== "pair") continue;
    const key = pair
      .field("key")
      ?.text()
      .replace(/^["']|["']$/g, "");
    const value = pair.field("value");
    if (!value) continue;
    if (key === "semanticAnalysis") {
      removed.push(pair);
      changes.push(
        "forEachFile({ semanticAnalysis }) removed: 2.1 ignores it, lookups see the whole target",
      );
      if (/["']file["']|\broot\b/.test(value.text())) {
        todos.push(
          `${at(pair)}: semanticAnalysis: ${value.text()}: lookups are no longer limited to the file or root; filter by node.getRoot().filename() or use symbols(lang, { root })`,
        );
      }
    } else if (key === "include") {
      if (value.kind() === "array" && named(value).length === 0) {
        removed.push(pair);
        changes.push(
          "forEachFile({ include: [] }): include removed, 2.0 selected every file of the language and 2.1 would select none",
        );
      } else if (
        value.kind() !== "string" &&
        value.kind() !== "template_string" &&
        !(value.kind() === "array" && !named(value).some((e) => e.kind() === "spread_element"))
      ) {
        todos.push(emptyListTodo(at(pair)));
      }
    }
  }
  if (removed.length > 0) edits.push(withoutPairs(selector, removed));
}

/** Code for a message: one line, at most 60 characters. */
function short(code: string): string {
  const line = code.replace(/\s*\n\s*/g, " ");
  return line.length > 60 ? `${line.slice(0, 59)}…` : line;
}

function emptyListTodo(where: string): string {
  return `${where}: if this include list can be empty, 2.0 selected every file of the language and 2.1 selects none (the step succeeds with no outputs)`;
}

/** An edit that removes `removed` from `object`, in one edit: they share commas. */
function withoutPairs(object: SgNode, removed: SgNode[]): Edit {
  const start = (node: SgNode) => node.range().start.index;
  const gone = new Set(removed.map(start));
  const kept = object
    .children()
    .filter((c) => c.isNamed() && c.kind() !== "comment" && !gone.has(start(c)));
  if (kept.length === 0) return object.replace("{}");
  if (removed.length === 1) return removePair(object, removed[0]!);
  const text = object.text();
  if (!text.includes("\n")) return object.replace(`{ ${kept.map((k) => k.text()).join(", ")} }`);
  const indent = /\n([ \t]*)\S/.exec(text)?.[1] ?? "  ";
  const close = /\n([ \t]*)\}$/.exec(text)?.[1] ?? "";
  return object.replace(`{\n${kept.map((k) => `${indent}${k.text()},`).join("\n")}\n${close}}`);
}

/** An edit that removes `pair` from `object`, with its comma. */
function removePair(object: SgNode, pair: SgNode): Edit {
  const tokens = object.children();
  const i = tokens.findIndex(
    (t) => t.kind() === "pair" && t.range().start.index === pair.range().start.index,
  );
  const prev = tokens[i - 1];
  const next = tokens[i + 1];
  const after = tokens[i + 2];
  const start = pair.range().start.index;
  const end = pair.range().end.index;
  const edit = (startPos: number, endPos: number): Edit => ({ startPos, endPos, insertedText: "" });
  if (next?.text() === ",") {
    // `a, pair, b`: up to b. `a, pair,}` (trailing comma): from after a's comma.
    if (after && after.text() !== "}") return edit(start, after.range().start.index);
    if (prev?.text() === ",") return edit(prev.range().end.index, next.range().end.index);
    return edit(start, next.range().end.index);
  }
  if (prev?.text() === ",") return edit(prev.range().start.index, end);
  return edit(start, end);
}

/** What a function returns: its expression body, or its own return statements. */
function returnedBy(fn: SgNode): SgNode[] {
  const body = fn.field("body");
  if (!body) return [];
  if (body.kind() !== "statement_block") return [body];
  const start = fn.range().start.index;
  return body
    .findAll({ rule: { kind: "return_statement" } })
    .filter((ret) => {
      for (let up = ret.parent(); up; up = up.parent()) {
        if (isFunction(up)) return up.range().start.index === start;
      }
      return false;
    })
    .flatMap((ret) => ret.children().filter((c) => c.isNamed() && c.kind() !== "comment"));
}

/** The SgNode-returning call in a returned expression, or its object and array values. */
function returnsNode(expr: SgNode): SgNode | undefined {
  const kind = expr.kind();
  if (kind === "parenthesized_expression" || kind === "await_expression") {
    const inner = expr.children().find((c) => c.isNamed());
    return inner ? returnsNode(inner) : undefined;
  }
  if (kind === "call_expression") {
    const callee = expr.field("function");
    if (callee?.kind() !== "member_expression") return undefined;
    const method = callee.field("property")?.text() ?? "";
    if (!NODE_RETURNING.has(method)) return undefined;
    // Array's find takes a function; ast-grep's a pattern or a rule.
    const first = expr
      .field("arguments")
      ?.children()
      .find((c) => c.isNamed());
    if ((method === "find" || method === "findAll") && first && isFunction(first)) {
      return undefined;
    }
    return expr;
  }
  if (kind === "object") {
    for (const pair of expr.children()) {
      const value = pair.kind() === "pair" ? pair.field("value") : null;
      const found = value ? returnsNode(value) : undefined;
      if (found) return found;
    }
    return undefined;
  }
  if (kind === "array") {
    for (const element of expr.children().filter((c) => c.isNamed())) {
      const found = returnsNode(element);
      if (found) return found;
    }
  }
  return undefined;
}
