import type { Edit } from "codemod/ast-grep";
import {
  type Change,
  type ImportEntry,
  importEntries,
  line,
  localName,
  type Node,
  removeStatement,
  sortEntries,
} from "./imports.ts";

export interface DistutilsResult {
  edits: Edit[];
  /** Modules the new code names, imported as `import x`. */
  modules: Set<string>;
  /** `from x import y` imports the new code needs. */
  from: Map<string, Set<string>>;
  /** Module-level helpers to add after the imports. */
  helpers: string[];
}

// distutils.util.strtobool has no standard-library replacement, so the file gets the same
// function. It returns 1 or 0, not a bool, exactly as before.
const strtobool = (name: string) => `def ${name}(val):
    """Convert a string representation of truth to 1 or 0, as distutils.util.strtobool did."""
    val = val.lower()
    if val in ("y", "yes", "t", "true", "on", "1"):
        return 1
    if val in ("n", "no", "f", "false", "off", "0"):
        return 0
    raise ValueError("invalid truth value %r" % (val,))`;

// setuptools ships these with the same class name; its `install` and `build_scripts`
// behave differently enough to need a person.
const SETUPTOOLS_COMMANDS = new Set([
  "build",
  "build_clib",
  "build_ext",
  "build_py",
  "develop",
  "egg_info",
  "install_lib",
  "install_scripts",
  "sdist",
]);

const SETUPTOOLS_CORE = new Set(["setup", "Extension", "Command"]);

const same = (a: Node | null | undefined, b: Node) =>
  !!a &&
  a.range().start.index === b.range().start.index &&
  a.range().end.index === b.range().end.index;

/** Every place the file reads `name`, outside imports, attribute names and keywords. */
function usesOf(root: Node, name: string): Node[] {
  return root.findAll({ rule: { kind: "identifier", regex: `^${name}$` } }).filter((id) => {
    if (id.ancestors().some((a) => a.kind().startsWith("import") || a.kind() === "aliased_import"))
      return false;
    const parent = id.parent();
    if (!parent) return false;
    if (parent.kind() === "attribute" && same(parent.field("attribute"), id)) return false;
    if (parent.kind() === "keyword_argument" && same(parent.field("name"), id)) return false;
    if (
      (parent.kind() === "function_definition" || parent.kind() === "class_definition") &&
      same(parent.field("name"), id)
    )
      return false;
    return true;
  });
}

/** The call `use` is the function of, if any. */
function callOf(use: Node): Node | undefined {
  const parent = use.parent();
  return parent?.kind() === "call" && same(parent.field("function"), use) ? parent : undefined;
}

function argumentsOf(call: Node): Node[] {
  const args = call.field("arguments");
  if (args?.kind() !== "argument_list") return [];
  return args.children().filter((c) => c.isNamed() && c.kind() !== "comment");
}

const positional = (arg: Node) =>
  !["keyword_argument", "list_splat", "dictionary_splat"].includes(arg.kind());

/** A call whose value nobody reads. */
const isStatement = (call: Node) => call.parent()?.kind() === "expression_statement";

const isTrue = (text: string) => text === "True" || text === "1";
const isFalse = (text: string) => text === "False" || text === "0";

/** `get_python_lib(plat_specific=True)` and friends: which sysconfig path, or undefined. */
function sysconfigPath(call: Node, pure: string, plat: string): string | undefined {
  const args = argumentsOf(call);
  if (!args.length) return pure;
  if (args.length !== 1) return undefined;
  const arg = args[0]!;
  const value = arg.kind() === "keyword_argument" ? arg.field("value")?.text() : arg.text();
  if (arg.kind() === "keyword_argument" && arg.field("name")?.text() !== "plat_specific")
    return undefined;
  if (value === undefined) return undefined;
  if (isTrue(value)) return plat;
  if (isFalse(value)) return pure;
  return undefined;
}

/** Each operand of the comparison is a call to `name`, as in `V(a) < V(b)`. */
function onlyCompared(use: Node, name: string): boolean {
  const call = callOf(use);
  const comparison = call?.parent();
  if (comparison?.kind() !== "comparison_operator") return false;
  return comparison
    .children()
    .filter((c) => c.isNamed())
    .every((operand) => operand.kind() === "call" && operand.field("function")?.text() === name);
}

interface Plan {
  /** Edits to every use; undefined when a use can't be rewritten. */
  edits: Edit[];
  modules?: string[];
  from?: [string, string];
  helper?: string;
  /** Where the import moves, for names that keep their spelling. */
  moveTo?: string;
  needs?: string;
}

type Handler = (uses: Node[], local: string, ctx: Ctx) => Plan | string;

interface Ctx {
  root: Node;
  minor: number;
  identifiers: Set<string>;
  topLevel: boolean;
}

/** Replaces every use of the name with `qualified`, wherever it appears. */
const rename =
  (module: string, attribute: string): Handler =>
  (uses) => ({
    edits: uses.map((use) => use.replace(`${module}.${attribute}`)),
    modules: [module],
  });

const HANDLERS: Record<string, Handler> = {
  "distutils.util.strtobool": (_uses, local, ctx) =>
    ctx.topLevel ? { edits: [], helper: strtobool(local) } : "not-top-level",
  "distutils.util.get_platform": rename("sysconfig", "get_platform"),
  "distutils.sysconfig.get_config_var": rename("sysconfig", "get_config_var"),
  "distutils.sysconfig.get_config_vars": rename("sysconfig", "get_config_vars"),
  "distutils.spawn.find_executable": (uses) => {
    const edits: Edit[] = [];
    for (const use of uses) {
      const call = callOf(use);
      if (!call) return "used-as-value";
      const args = argumentsOf(call);
      if (args.length > 2 || args.some((a) => a.kind().endsWith("splat")))
        return "unexpected-arguments";
      edits.push(use.replace("shutil.which"));
      // which(cmd, mode, path): the second positional argument moves to path=.
      if (args.length === 2 && positional(args[1]!)) {
        edits.push(args[1]!.replace(`path=${args[1]!.text()}`));
      }
    }
    return { edits, modules: ["shutil"] };
  },
  "distutils.dir_util.copy_tree": (uses, _local, ctx) => {
    if (ctx.minor < 8) return "needs-python-3.8";
    const edits: Edit[] = [];
    for (const use of uses) {
      const call = callOf(use);
      if (!call) return "used-as-value";
      const args = argumentsOf(call);
      // copy_tree returns the files it copied and takes update/preserve options;
      // copytree does neither.
      if (!isStatement(call)) return "return-value-used";
      if (args.length !== 2 || !args.every(positional)) return "unexpected-arguments";
      edits.push(
        call.replace(`shutil.copytree(${args[0]!.text()}, ${args[1]!.text()}, dirs_exist_ok=True)`),
      );
    }
    return { edits, modules: ["shutil"] };
  },
  "distutils.dir_util.mkpath": (uses) => {
    const edits: Edit[] = [];
    for (const use of uses) {
      const call = callOf(use);
      if (!call) return "used-as-value";
      const args = argumentsOf(call);
      if (!isStatement(call)) return "return-value-used";
      if (args.length !== 1 || !positional(args[0]!)) return "unexpected-arguments";
      edits.push(call.replace(`os.makedirs(${args[0]!.text()}, exist_ok=True)`));
    }
    return { edits, modules: ["os"] };
  },
  "distutils.sysconfig.get_python_lib": (uses) => {
    const edits: Edit[] = [];
    for (const use of uses) {
      const call = callOf(use);
      const key = call && sysconfigPath(call, "purelib", "platlib");
      if (!call || !key) return "unexpected-arguments";
      edits.push(call.replace(`sysconfig.get_paths()["${key}"]`));
    }
    return { edits, modules: ["sysconfig"] };
  },
  "distutils.sysconfig.get_python_inc": (uses) => {
    const edits: Edit[] = [];
    for (const use of uses) {
      const call = callOf(use);
      const key = call && sysconfigPath(call, "include", "platinclude");
      if (!call || !key) return "unexpected-arguments";
      edits.push(call.replace(`sysconfig.get_paths()["${key}"]`));
    }
    return { edits, modules: ["sysconfig"] };
  },
  "distutils.version.StrictVersion": (uses, local, ctx) => {
    // Version accepts every StrictVersion string and orders them the same way, but prints
    // `1.0.0` where StrictVersion printed `1.0` and has no `.version` tuple, so only
    // comparisons move.
    if (!uses.every((use) => onlyCompared(use, local))) return "not-only-compared";
    if (local !== "Version" && ctx.identifiers.has("Version")) return "name-taken";
    return {
      edits: local === "Version" ? [] : uses.map((use) => use.replace("Version")),
      from: ["packaging.version", "Version"],
      needs: "packaging",
    };
  },
  // LooseVersion sorts `1.0rc1` after `1.0` and accepts any string; Version does neither.
  "distutils.version.LooseVersion": () => "different-ordering",
};

function setuptoolsTarget(module: string, name: string): string | undefined {
  const core =
    (module === "distutils.core" && SETUPTOOLS_CORE.has(name)) ||
    (module === "distutils.extension" && name === "Extension") ||
    (module === "distutils.cmd" && name === "Command");
  if (core) return "setuptools";
  const command = /^distutils\.command\.(\w+)$/.exec(module)?.[1];
  if (command && command === name && SETUPTOOLS_COMMANDS.has(command)) {
    return `setuptools.command.${command}`;
  }
  return undefined;
}

export function distutils(root: Node, minor: number, changes: Change[]): DistutilsResult {
  const result: DistutilsResult = { edits: [], modules: new Set(), from: new Map(), helpers: [] };
  if (!/\bdistutils\b/.test(root.text())) return result;
  const identifiers = new Set(
    root
      .findAll({ rule: { kind: "identifier" } })
      .filter((id) => !id.ancestors().some((a) => a.kind().startsWith("import")))
      .map((id) => id.text()),
  );
  const importedModule = (module: string) =>
    root
      .findAll({ rule: { kind: "import_statement" } })
      .some((s) => s.children().some((c) => c.kind() === "dotted_name" && c.text() === module));

  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    if (/\bdistutils\b/.test(statement.text())) {
      changes.push({ rule: "distutils", line: line(statement), skipped: "module-import" });
    }
  }

  const records: {
    statement: Node;
    module: string;
    kept: ImportEntry[];
    moved: Map<string, ImportEntry[]>;
  }[] = [];
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const module = statement.field("module_name")?.text() ?? "";
    if (module !== "distutils" && !module.startsWith("distutils.")) continue;
    const kept: ImportEntry[] = [];
    const moved = new Map<string, ImportEntry[]>();
    const ctx: Ctx = {
      root,
      minor,
      identifiers,
      topLevel: statement.parent()?.kind() === "module",
    };
    for (const entry of importEntries(statement)) {
      const rule = `${module}.${entry.name}`;
      const local = localName(entry);
      const target = setuptoolsTarget(module, entry.name);
      if (target) {
        moved.set(target, [...(moved.get(target) ?? []), entry]);
        changes.push({ rule, line: line(statement), needs: "setuptools" });
        continue;
      }
      const handler = HANDLERS[rule];
      const uses = usesOf(root, local);
      // Kept for other modules to import, most likely; they need changing first.
      const plan: Plan | string = !handler
        ? "no-direct-replacement"
        : uses.length || rule === "distutils.util.strtobool"
          ? handler(uses, local, ctx)
          : "not-used-here";
      const taken =
        typeof plan === "object" &&
        plan.modules?.find((m) => identifiers.has(m) && !importedModule(m));
      if (typeof plan === "string" || taken) {
        changes.push({
          rule,
          line: line(statement),
          skipped: typeof plan === "string" ? plan : "name-taken",
        });
        kept.push(entry);
        continue;
      }
      result.edits.push(...plan.edits);
      for (const m of plan.modules ?? []) if (!importedModule(m)) result.modules.add(m);
      if (plan.from) {
        const [from, name] = plan.from;
        result.from.set(from, new Set([...(result.from.get(from) ?? []), name]));
      }
      if (plan.helper) result.helpers.push(plan.helper);
      changes.push(
        plan.needs
          ? { rule, line: line(statement), needs: plan.needs }
          : { rule, line: line(statement) },
      );
    }
    records.push({ statement, module, kept, moved });
  }

  // Top-level imports that move to the same setuptools module become one import, where
  // the first of them was.
  const topLevel = (statement: Node) => statement.parent()?.kind() === "module";
  const merged = new Map<string, ImportEntry[]>();
  const owner = new Map<string, Node>();
  for (const { statement, moved } of records) {
    if (!topLevel(statement)) continue;
    for (const [target, entries] of moved) {
      merged.set(target, [...(merged.get(target) ?? []), ...entries]);
      if (!owner.has(target)) owner.set(target, statement);
    }
  }
  for (const { statement, module, kept, moved } of records) {
    if (!moved.size && kept.length === importEntries(statement).length) continue;
    const groups: [string, ImportEntry[]][] = kept.length ? [[module, kept]] : [];
    for (const [target, entries] of moved) {
      if (!topLevel(statement)) groups.push([target, entries]);
      else if (owner.get(target) === statement)
        groups.push([target, sortEntries(merged.get(target)!)]);
    }
    const indent = " ".repeat(statement.range().start.column);
    const lines = groups.map(
      ([from, entries]) =>
        `from ${from} import ${entries.map((e) => (e.alias ? `${e.name} as ${e.alias}` : e.name)).join(", ")}`,
    );
    result.edits.push(
      lines.length ? statement.replace(lines.join(`\n${indent}`)) : removeStatement(statement),
    );
  }
  return result;
}
