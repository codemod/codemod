// The workflow `codemod workflow upgrade` runs on the package (or
// directory of packages) being upgraded. The translator stays in Rust
// (`planUpgrade`, crates/workflow/src/compat/plan.rs); every change goes
// through the engine: dry-run diff, one commit.
//
// Then it moves imports of the codemod modules to where 2.1 has them
// (`moduleLayout` below): the analyses to `codemod/semantic`, the file
// changes to `codemod/files`, `codemod/llm` to `codemod/ai`, and the
// deprecated `codemod/main` and `codemod/langs/*` to `codemod/ast-grep`.
import { commitChanges, fail, forEachFile, step } from "codemod/workflow";
import { createFile } from "codemod/files";
import { parse } from "codemod/ast-grep";
import type { SgNode } from "codemod/ast-grep";
import { planUpgrade } from "codemod/compat";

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
  const modules = await step(
    "Update codemod imports",
    forEachFile({ include: SOURCES, exclude: SKIPPED, containing: "codemod" }, (file) =>
      moduleLayout(file.path, file.text, (text) => file.write(text)),
    ),
  );
  return {
    upgraded: upgrading.map(({ package: name, converted, warnings, notes, rewrite: changed }) => ({
      package: name,
      converted,
      manifest: changed.some((r) => r.path.endsWith("codemod.yaml")),
      warnings,
      notes,
    })),
    modules: modules.outputs,
  };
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

/** Calls that make or walk Codemod nodes: `parse(file)`, `root.root()`, `node.find(...)`. */
const NODE_CALL =
  /(?:^|[^\w$.])parse\s*(?:<[^>]*>)?\(|\.(?:root|find|findAll|field|parent|getRoot|getMatch|getMultipleMatches|children|ancestors|next|prev|nodeByKey)\(/;

/**
 * Whether `object` is a Codemod node or root, as far as the file shows: an
 * expression that makes or walks nodes, a variable initialised with one, or a
 * parameter typed `SgNode` or `SgRoot`.
 */
function codemodNode(root: SgNode, object: SgNode): boolean {
  if (NODE_CALL.test(object.text())) return true;
  if (object.kind() !== "identifier") return false;
  const name = object.text();
  for (const declarator of root.findAll({ rule: { kind: "variable_declarator" } })) {
    if (declarator.field("name")?.text() !== name) continue;
    const value = declarator.field("value");
    if (value && NODE_CALL.test(value.text())) return true;
  }
  for (const kind of ["required_parameter", "optional_parameter"]) {
    for (const parameter of root.findAll({ rule: { kind } })) {
      if (parameter.field("pattern")?.text() !== name) continue;
      if (/\bSg(?:Node|Root)\b/.test(parameter.field("type")?.text() ?? "")) return true;
    }
  }
  return false;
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
  // Only a receiver that is a Codemod node or root is rewritten: other code
  // can have its own `mutations()` (`store.mutations()`). Anything else is
  // left as it is, with a TODO.
  const ambiguous = new Set<string>();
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
      if (NODE_QUERIES.includes(property) && !codemodNode(root, object)) {
        ambiguous.add(
          `${path}: left ${object.text()}.${property}() as it is: if ${object.text()} is a Codemod node or root, write ${property}(${object.text()}${inner ? ", ..." : ""}) with ${property} from codemod/semantic`,
        );
      } else if (NODE_QUERIES.includes(property)) {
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
  todos.push(...ambiguous);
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
