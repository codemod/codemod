import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { renamable, resolveConfigs, target, type FileConfig } from "./config.ts";
import {
  bindings,
  compareEntries,
  fromImports,
  importBindings,
  importEntries,
  importText,
  isSorted,
  line,
  localName,
  namedChildren,
  references,
  type Change,
  type ImportEntry,
  type Node,
} from "./python.ts";
import { assignedNames, CELERY_PREFIX, moduleLevel, scan, stringLiteral } from "./scan.ts";
import { NEW_NAME, REMOVED, SETTINGS } from "./settings-table.ts";

export type { Change } from "./python.ts";

export interface Options {
  /** How to treat this file's module-level setting names; undefined when it isn't a config module. */
  config?: FileConfig;
  /** A Django settings module was renamed, so `settings.BROKER_URL` reads have to follow it. */
  djangoRenamed?: boolean;
}

interface Move {
  module: string;
  name: string;
}

const OLD_MODULES = new Set(["celery.task", "celery.decorators"]);

// celery.task's exports in Celery 4.4 that `celery` itself has in Celery 5, as the same objects:
// celery.task.task was `current_app.task(base=<compat Task>)`, the same decorator as shared_task.
const MOVES: Record<string, Move> = {
  task: { module: "celery", name: "shared_task" },
  Task: { module: "celery", name: "Task" },
  group: { module: "celery", name: "group" },
  chord: { module: "celery", name: "chord" },
  subtask: { module: "celery", name: "signature" },
  current: { module: "celery", name: "current_task" },
};

// celery.decorators, gone since Celery 4.0, had only these two.
const DECORATORS = new Set(["task", "periodic_task"]);

const REPORTED: Record<string, string> = {
  periodic_task: "use-beat-schedule",
  PeriodicTask: "use-beat-schedule",
  BaseTask: "removed-in-5.0",
  discard_all: "removed-in-5.0",
  backend_cleanup: "removed-in-5.0",
};

// Methods the celery.task compat Task class added; Celery 5's Task has none of them.
const COMPAT_METHODS = new Set([
  "get_logger",
  "establish_connection",
  "get_publisher",
  "get_consumer",
]);

const ruleFor = (module: string, old: string, move: Move) =>
  `${module}.${old} → ${move.module}.${move.name}`;

interface State {
  edits: Edit[];
  changes: Change[];
  /** Import entries to drop, as `module:name:alias`. */
  removed: Set<string>;
  /** Entries to add, by module. */
  added: Map<string, ImportEntry[]>;
  /** For a module with no import yet, the module whose import line it goes next to. */
  anchors: Map<string, string>;
}

const removedKey = (module: string, entry: ImportEntry) =>
  `${module}:${entry.name}:${entry.alias ?? ""}`;

function skip(state: State, node: Node, rule: string, reason: string) {
  state.changes.push({ rule, line: line(node), skipped: reason });
}

function add(state: State, module: string, entry: ImportEntry, anchor: string) {
  const list = state.added.get(module) ?? [];
  if (!list.some((e) => e.name === entry.name && localName(e) === localName(entry)))
    list.push(entry);
  state.added.set(module, list);
  if (!state.anchors.has(module)) state.anchors.set(module, anchor);
}

/** Whether `name` can be used for `source` without clashing with another binding. */
function nameFree(root: Node, name: string, source: string): boolean {
  if (bindings(root, name).length) return false;
  return importBindings(root).every((i) => i.local !== name || i.source === source);
}

const sameStart = (a: Node | null | undefined, b: Node) =>
  a?.range().start.index === b.range().start.index;

/** Names of classes in the file with `name` among their bases. */
function subclassed(root: Node, name: string): boolean {
  return root
    .findAll({ rule: { kind: "class_definition" } })
    .some((c) =>
      namedChildren(c.field("superclasses")).some(
        (b) => b.kind() !== "keyword_argument" && b.text() === name,
      ),
    );
}

/** Why an entry of `from celery.task import ...` stays, or undefined when it moves. */
function whyNot(root: Node, module: string, entry: ImportEntry): string | undefined {
  if (module === "celery.decorators" && !DECORATORS.has(entry.name)) return "not-in-celery-5";
  if (REPORTED[entry.name]) return REPORTED[entry.name];
  if (!Object.hasOwn(MOVES, entry.name)) return "not-in-celery-5";
  // The compat Task's metaclass registered every subclass; celery.Task subclasses aren't.
  if (entry.name === "Task" && subclassed(root, localName(entry)))
    return "subclass-was-auto-registered";
  return undefined;
}

const ruleOf = (module: string, name: string) =>
  Object.hasOwn(MOVES, name) && !REPORTED[name]
    ? ruleFor(module, name, MOVES[name]!)
    : `${module}.${name}`;

function taskImports(root: Node, state: State) {
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const module = statement.field("module_name")?.text() ?? "";
    if (!OLD_MODULES.has(module)) continue;
    const entries = importEntries(statement);
    if (!entries.length) {
      skip(state, statement, `${module} import *`, "module-removed");
      continue;
    }
    const comment = statement.text().includes("#");
    const moving: ImportEntry[] = [];
    for (const entry of entries) {
      const reason = comment ? "comment-in-import" : whyNot(root, module, entry);
      if (reason) skip(state, statement, ruleOf(module, entry.name), reason);
      else moving.push(entry);
    }
    if (!moving.length) continue;
    if (statement.parent()?.kind() !== "module") {
      blockImport(statement, module, entries, moving, state);
      continue;
    }
    for (const entry of moving) moveEntry(root, state, statement, module, entry);
  }
}

function moveEntry(root: Node, state: State, statement: Node, module: string, entry: ImportEntry) {
  const move = MOVES[entry.name]!;
  const rule = ruleFor(module, entry.name, move);
  const local = localName(entry);
  const source = `${move.module}:${move.name}`;
  const rebound =
    bindings(root, local).length > 0 ||
    importBindings(root).filter((i) => i.local === local).length > 1;
  let next: ImportEntry;
  if (entry.alias || move.name === entry.name) {
    next = { name: move.name, alias: entry.alias === move.name ? undefined : entry.alias };
    state.changes.push({ rule, line: line(statement) });
  } else if (rebound || !nameFree(root, move.name, source)) {
    // `shared_task as task` keeps every use working when `shared_task` is taken.
    next = { name: move.name, alias: entry.name };
    state.changes.push({ rule, line: line(statement) });
  } else {
    next = { name: move.name };
    const uses = references(root, entry.name);
    for (const use of uses) {
      state.edits.push(use.replace(move.name));
      state.changes.push({ rule, line: line(use) });
    }
    if (!uses.length) state.changes.push({ rule, line: line(statement) });
  }
  state.removed.add(removedKey(module, entry));
  add(state, move.module, next, module);
}

/** Whether every use of a name calls it or decorates with it, as the callable celery.task module. */
function onlyCalled(root: Node, name: string): boolean {
  return references(root, name).every((use) => {
    const parent = use.parent();
    return (
      parent?.kind() === "decorator" ||
      (parent?.kind() === "call" && sameStart(parent.field("function"), use))
    );
  });
}

/**
 * In Celery 4, `celery.task` was a module you could call: `from celery import task` then `@task`
 * is celery.task.task, which Celery 5 has as shared_task.
 */
function callableTaskModule(root: Node, state: State) {
  for (const statement of fromImports(root, "celery")) {
    for (const entry of importEntries(statement).filter((e) => e.name === "task")) {
      if (statement.text().includes("#"))
        skip(state, statement, "celery.task", "comment-in-import");
      else if (!onlyCalled(root, localName(entry)))
        skip(state, statement, "celery.task", "module-removed");
      else moveEntry(root, state, statement, "celery", entry);
    }
  }
  const modules = importBindings(root).filter((b) => b.local === "celery" && b.source === "celery");
  if (!modules.length || bindings(root, "celery").length) return;
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    if (
      attribute.field("object")?.text() !== "celery" ||
      attribute.field("attribute")?.text() !== "task"
    )
      continue;
    const parent = attribute.parent();
    const called =
      parent?.kind() === "decorator" ||
      (parent?.kind() === "call" && sameStart(parent.field("function"), attribute));
    if (!called) {
      skip(state, attribute, "celery.task", "module-removed");
      continue;
    }
    state.edits.push(attribute.field("attribute")!.replace("shared_task"));
    state.changes.push({ rule: "celery.task → celery.shared_task", line: line(attribute) });
  }
}

/** An import inside a function or an `if`/`try` keeps its local names: `shared_task as task`. */
function blockImport(
  statement: Node,
  module: string,
  entries: ImportEntry[],
  moving: ImportEntry[],
  state: State,
) {
  if (moving.length !== entries.length) {
    for (const e of moving) skip(state, statement, ruleOf(module, e.name), "import-inside-a-block");
    return;
  }
  const next = entries.map((e): ImportEntry => {
    const move = MOVES[e.name]!;
    const alias = e.alias ?? e.name;
    return { name: move.name, alias: alias === move.name ? undefined : alias };
  });
  state.edits.push(statement.replace(importText("celery", next, statement.text().includes("\n"))));
  for (const e of entries)
    state.changes.push({ rule: ruleOf(module, e.name), line: line(statement) });
}

/** `import celery.task`, `from celery import task` and submodules such as celery.task.schedules. */
function removedModules(root: Node, state: State) {
  const gone = (m: string) =>
    [...OLD_MODULES].some((o) => m === o || m.startsWith(`${o}.`)) ? "module-removed" : undefined;
  const encoding = (m: string) => (m === "celery.utils.encoding" ? true : false);
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const child of namedChildren(statement)) {
      const name = (child.kind() === "aliased_import" ? child.field("name")! : child).text();
      if (gone(name)) skip(state, statement, name, "module-removed");
      if (encoding(name)) skip(state, statement, name, "moved-to-kombu.utils.encoding");
    }
  }
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const module = statement.field("module_name")?.text() ?? "";
    if (!OLD_MODULES.has(module) && gone(module)) skip(state, statement, module, "module-removed");
    if (encoding(module)) skip(state, statement, module, "moved-to-kombu.utils.encoding");
    for (const entry of importEntries(statement)) {
      const full = `${module}.${entry.name}`;
      if (OLD_MODULES.has(full) && full !== "celery.task")
        skip(state, statement, full, "module-removed");
      if (encoding(full)) skip(state, statement, full, "moved-to-kombu.utils.encoding");
    }
  }
}

/** Calls to compat-only methods on functions decorated with the old `task`, and `.subtask()`. */
function taskMethods(root: Node, state: State, decorators: Set<string>, importsCelery: boolean) {
  const tasks = new Set<string>();
  const bodies: Node[] = [];
  for (const decorated of root.findAll({ rule: { kind: "decorated_definition" } })) {
    const definition = decorated.field("definition");
    if (definition?.kind() !== "function_definition") continue;
    const old = decorated
      .children()
      .filter((c) => c.kind() === "decorator")
      .some((d) => {
        const expression = namedChildren(d)[0];
        const callee = expression?.kind() === "call" ? expression.field("function") : expression;
        return decorators.has(callee?.text() ?? "");
      });
    if (!old) continue;
    tasks.add(definition.field("name")!.text());
    bodies.push(definition);
  }
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    const fn = call.field("function");
    if (fn?.kind() !== "attribute") continue;
    const method = fn.field("attribute")!.text();
    const object = fn.field("object")!;
    if (COMPAT_METHODS.has(method)) {
      const onTask = object.kind() === "identifier" && tasks.has(object.text());
      const onSelf =
        object.text() === "self" &&
        bodies.some(
          (b) =>
            b.range().start.index <= call.range().start.index &&
            call.range().end.index <= b.range().end.index,
        );
      if (onTask || onSelf) skip(state, call, `${method}()`, "compat-task-method");
    } else if (method === "subtask" && importsCelery) {
      skip(state, call, "subtask()", "alias-of-signature");
    }
  }
}

const UPPER = /^[A-Z][A-Z0-9_]*$/;

interface Site {
  /** The node holding the name: an identifier or a string. */
  node: Node;
  name: string;
  /** The value set with it, when there is one. */
  value?: Node | null;
  /** The `update()` call it came from, so a call naming both old and new names is caught. */
  group?: number;
}

function replaceName(site: Site, next: string): Edit {
  if (site.node.kind() === "string") {
    const quote = site.node.text().match(/['"]/)![0];
    return site.node.replace(`${quote}${next}${quote}`);
  }
  return site.node.replace(next);
}

const isAmqp = (value: Node | null | undefined) => /^amqp(:|$)/.test(stringLiteral(value) ?? "");
const isResultBackend = (name: string) =>
  name === "result_backend" || NEW_NAME[name] === "result_backend";

/** `app.conf.update(CELERY_ALWAYS_EAGER=True)`, `app.conf.BROKER_URL = ...` and `app.conf["..."]`. */
function confSites(root: Node): Site[] {
  const sites: Site[] = [];
  const isConf = (node: Node | null | undefined) =>
    node?.kind() === "attribute" && node.field("attribute")?.text() === "conf";
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    if (!isConf(attribute.field("object"))) continue;
    const name = attribute.field("attribute")!;
    const parent = attribute.parent();
    const call =
      parent?.kind() === "call" && sameStart(parent.field("function"), attribute)
        ? parent
        : undefined;
    if (call && ["update", "get", "setdefault"].includes(name.text())) {
      const args = namedChildren(call.field("arguments"));
      if (name.text() !== "update") {
        const key = args[0];
        const text = stringLiteral(key);
        if (key && text) sites.push({ node: key, name: text });
        continue;
      }
      const group = call.range().start.index;
      for (const arg of args) {
        if (arg.kind() === "keyword_argument") {
          sites.push({
            node: arg.field("name")!,
            name: arg.field("name")!.text(),
            value: arg.field("value"),
            group,
          });
        } else if (arg.kind() === "dictionary") {
          for (const pair of namedChildren(arg).filter((p) => p.kind() === "pair")) {
            const text = stringLiteral(pair.field("key"));
            if (text)
              sites.push({
                node: pair.field("key")!,
                name: text,
                value: pair.field("value"),
                group,
              });
          }
        }
      }
      continue;
    }
    const assignment =
      parent?.kind() === "assignment" && sameStart(parent.field("left"), attribute)
        ? parent
        : undefined;
    sites.push({ node: name, name: name.text(), value: assignment?.field("right") });
  }
  for (const subscript of root.findAll({ rule: { kind: "subscript" } })) {
    if (!isConf(subscript.field("value"))) continue;
    const key = subscript.field("subscript");
    const text = stringLiteral(key);
    if (!key || !text) continue;
    const parent = subscript.parent();
    const assignment =
      parent?.kind() === "assignment" && sameStart(parent.field("left"), subscript)
        ? parent
        : undefined;
    sites.push({ node: key, name: text, value: assignment?.field("right") });
  }
  return sites;
}

function appConf(root: Node, state: State) {
  const sites = confSites(root).filter((s) => UPPER.test(s.name) || SETTINGS.has(s.name));
  for (const site of sites) {
    if (isResultBackend(site.name) && isAmqp(site.value))
      skip(state, site.node, "amqp result backend", "removed-in-5.0");
  }
  const old = sites.filter((s) => Object.hasOwn(NEW_NAME, s.name));
  if (!old.length) return;
  let reason: string | undefined;
  for (const site of sites) {
    const why = REMOVED.has(site.name)
      ? "removed-in-5.0"
      : !Object.hasOwn(NEW_NAME, site.name) && !SETTINGS.has(site.name)
        ? "unknown-setting"
        : site.group !== undefined &&
            Object.hasOwn(NEW_NAME, site.name) &&
            sites.some((o) => o.group === site.group && o.name === NEW_NAME[site.name])
          ? "new-name-already-set"
          : undefined;
    if (why) {
      reason ??= why;
      skip(state, site.node, site.name, why);
    }
  }
  for (const site of old) {
    const rule = `${site.name} → ${NEW_NAME[site.name]}`;
    if (reason) skip(state, site.node, rule, `file-left-whole: ${reason}`);
    else {
      state.edits.push(replaceName(site, NEW_NAME[site.name]!));
      state.changes.push({ rule, line: line(site.node) });
    }
  }
}

/** Module-level assignments, with the names they bind. */
function moduleAssignments(root: Node): { name: Node; value: Node | null }[] {
  const out: { name: Node; value: Node | null }[] = [];
  for (const assignment of root.findAll({ rule: { kind: "assignment" } })) {
    if (!moduleLevel(assignment) || assignment.parent()?.kind() === "assignment") continue;
    let value: Node | null = assignment;
    while (value?.kind() === "assignment") value = value.field("right");
    for (const name of assignedNames(assignment)) out.push({ name, value });
  }
  return out;
}

/** Identifiers that name `name` in this module: assignments and reads, not attributes or keywords. */
function moduleUses(root: Node, name: string): Node[] {
  return root.findAll({ rule: { kind: "identifier", regex: `^${name}$` } }).filter((id) => {
    const parent = id.parent();
    if (parent?.kind() === "attribute" && sameStart(parent.field("attribute"), id)) return false;
    if (parent?.kind() === "keyword_argument" && sameStart(parent.field("name"), id)) return false;
    return true;
  });
}

function configModule(
  root: Node,
  state: State,
  config: FileConfig | undefined,
  importsCelery: boolean,
) {
  for (const call of config?.calls ?? []) {
    state.changes.push({ rule: "config_from_object", line: call.line, skipped: call.reason });
  }
  const assignments = moduleAssignments(root);
  for (const { name, value } of assignments) {
    if (isResultBackend(name.text()) && isAmqp(value))
      skip(state, name, "amqp result backend", "removed-in-5.0");
  }
  const oldNames = assignments.filter(
    ({ name }) => Object.hasOwn(NEW_NAME, name.text()) && CELERY_PREFIX.test(name.text()),
  );
  if (config?.prefix === undefined) {
    // A module importing celery holds the app, and its names are variables passed to app.conf.
    if (!oldNames.length || (!config && importsCelery)) return;
    const reason = config?.blocked ?? "config-module-not-found";
    skip(state, oldNames[0]!.name, "old setting names", reason);
    for (const culprit of config?.culprits ?? []) {
      const at = assignments.find((a) => a.name.text() === culprit)?.name ?? root;
      skip(state, at, culprit, reason);
    }
    return;
  }
  const prefix = config.prefix;
  const names = new Set(
    root
      .findAll({ rule: { kind: "identifier" } })
      .map((id) => id.text())
      .filter((n) => renamable(n, prefix) && target(n, prefix) !== n),
  );
  for (const name of names) {
    const rule = `${name} → ${target(name, prefix)}`;
    for (const use of moduleUses(root, name)) {
      state.edits.push(use.replace(target(name, prefix)));
      state.changes.push({ rule, line: line(use) });
    }
  }
}

/** `settings.BROKER_URL`, `getattr(settings, "BROKER_URL")` and `override_settings(BROKER_URL=...)`. */
function djangoReads(root: Node, state: State) {
  const imports = importBindings(root);
  const settings = new Set(
    imports.filter((i) => i.source === "django.conf:settings").map((i) => i.local),
  );
  const overrides = new Set(
    imports
      .filter(
        (i) =>
          i.source === "django.test:override_settings" ||
          i.source === "django.test.utils:override_settings",
      )
      .map((i) => i.local),
  );
  if (!settings.size && !overrides.size) return;
  const rename = (node: Node, name: string) => {
    if (!renamable(name, "CELERY_") || !CELERY_PREFIX.test(name)) return;
    const next = target(name, "CELERY_");
    if (next === name) return;
    state.edits.push(replaceName({ node, name }, next));
    state.changes.push({ rule: `${name} → ${next}`, line: line(node) });
  };
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    if (settings.has(attribute.field("object")?.text() ?? ""))
      rename(attribute.field("attribute")!, attribute.field("attribute")!.text());
  }
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    const fn = call.field("function")?.text() ?? "";
    const args = namedChildren(call.field("arguments"));
    if (["getattr", "hasattr", "setattr"].includes(fn) && settings.has(args[0]?.text() ?? "")) {
      const text = stringLiteral(args[1]);
      if (text) rename(args[1]!, text);
    } else if (overrides.has(fn) || fn === "self.settings") {
      for (const arg of args.filter((a) => a.kind() === "keyword_argument"))
        rename(arg.field("name")!, arg.field("name")!.text());
    }
  }
}

function celeryBackendArgument(root: Node, state: State) {
  const celery = new Set(
    importBindings(root)
      .filter((i) => i.source === "celery:Celery")
      .map((i) => i.local),
  );
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (!celery.has(call.field("function")?.text() ?? "")) continue;
    for (const arg of namedChildren(call.field("arguments"))) {
      if (
        arg.kind() === "keyword_argument" &&
        arg.field("name")?.text() === "backend" &&
        isAmqp(arg.field("value"))
      )
        skip(state, arg, "amqp result backend", "removed-in-5.0");
    }
  }
}

/** Rebuilds the module-level `from ... import` lines for the entries moved above. */
function imports(root: Node, state: State): Edit[] {
  const edits = new Map<number, { statement: Node; text: string }>();
  const modules = new Set<string>(state.added.keys());
  for (const key of state.removed) modules.add(key.split(":")[0]!);
  const missing = new Map<string, ImportEntry[]>();
  for (const module of modules) {
    const statements = fromImports(root, module);
    const added = state.added.get(module) ?? [];
    if (!statements.length && added.length) missing.set(module, added);
    statements.forEach((statement, index) => {
      const original = importEntries(statement);
      const kept = original.filter((e) => !state.removed.has(removedKey(module, e)));
      if (index === 0) {
        for (const entry of added) {
          if (!kept.some((k) => k.name === entry.name && localName(k) === localName(entry)))
            kept.push(entry);
        }
        if (isSorted(original)) kept.sort(compareEntries);
      }
      const same =
        kept.length === original.length &&
        kept.every(
          (e, i) => e.name === original[i]!.name && localName(e) === localName(original[i]!),
        );
      if (!same) {
        const text = kept.length ? importText(module, kept, statement.text().includes("\n")) : "";
        edits.set(statement.range().start.index, { statement, text });
      }
    });
  }
  // A new import line goes right after the line its names came from.
  for (const [module, entries] of [...missing].sort(([a], [b]) => a.localeCompare(b))) {
    const anchor = fromImports(root, state.anchors.get(module) ?? "")[0];
    if (!anchor) continue;
    const text = importText(module, [...entries].sort(compareEntries), false);
    const current = edits.get(anchor.range().start.index)?.text ?? anchor.text();
    edits.set(anchor.range().start.index, {
      statement: anchor,
      text: current ? `${current}\n${text}` : text,
    });
  }
  const source = root.text();
  return [...edits.values()].map(({ statement, text }) => {
    let end = statement.range().end.index;
    if (!text && source[end] === "\n") end += 1;
    return { startPos: statement.range().start.index, endPos: end, insertedText: text };
  });
}

export function migrate(file: WorkflowFile, options: Options = {}): Change[] | undefined {
  if (!/celery|CELERY|BROKER_|config_from_object/.test(file.text) && !options.config) return;
  let root = parse<Python>(file).root();
  const leading = file.text.slice(0, root.range().start.index);
  const state: State = {
    edits: [],
    changes: [],
    removed: new Set(),
    added: new Map(),
    anchors: new Map(),
  };

  const celeryImports = importBindings(root).filter((i) => /^celery([.:]|$)/.test(i.source));
  const oldDecorators = new Set(
    celeryImports
      .filter((i) => /^celery(\.(task|decorators))?:(task|periodic_task)$/.test(i.source))
      .map((i) => i.local),
  );
  taskImports(root, state);
  callableTaskModule(root, state);
  removedModules(root, state);
  taskMethods(root, state, oldDecorators, celeryImports.length > 0);
  if (celeryImports.length) {
    appConf(root, state);
    celeryBackendArgument(root, state);
  }
  configModule(root, state, options.config, celeryImports.length > 0);
  if (options.djangoRenamed) djangoReads(root, state);

  let edited = false;
  if (state.edits.length) {
    root = root.edited(state.edits);
    edited = true;
  }
  const importEdits = imports(root, state);
  if (importEdits.length) {
    root = root.edited(importEdits);
    edited = true;
  }
  const text = leading + root.text();
  if (edited && text !== file.text) file.write(text);
  if (!state.changes.length) return;
  return state.changes.sort((a, b) => a.line - b.line);
}

/** The transform on its own, for one file, as if no other file loaded a config module. */
const migrateFile: FileCallback<Change[]> = (file) => {
  const scanned = scan(file);
  const configs = resolveConfigs(scanned ? [scanned] : []);
  return migrate(file, { config: configs.files[file.path], djangoRenamed: configs.djangoRenamed });
};

export default migrateFile;
