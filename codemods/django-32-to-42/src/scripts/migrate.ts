import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { dirOf, type ScannedApps } from "./apps.ts";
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
  moduleRefs,
  namedChildren,
  references,
  type Change,
  type ImportEntry,
  type Node,
} from "./python.ts";

export type { Change } from "./python.ts";

export interface Options {
  /**
   * The `apps.py` next to an `__init__.py`: `null` when there is none, `undefined` when it
   * wasn't looked at (the callback run on one file).
   */
  apps?: ScannedApps | null;
  /** Also turn `[0-9]+`, `\d+` and UUID groups into `<int:...>` / `<uuid:...>`, which changes the type views get. */
  typedConverters?: boolean;
}

interface Move {
  module: string;
  name: string;
}

// Names Django 4.0 removed that have a drop-in replacement with the same arguments.
const RENAMED: Record<string, Record<string, Move>> = {
  "django.utils.translation": {
    ugettext: { module: "django.utils.translation", name: "gettext" },
    ugettext_lazy: { module: "django.utils.translation", name: "gettext_lazy" },
    ugettext_noop: { module: "django.utils.translation", name: "gettext_noop" },
    ungettext: { module: "django.utils.translation", name: "ngettext" },
    ungettext_lazy: { module: "django.utils.translation", name: "ngettext_lazy" },
  },
  "django.utils.encoding": {
    force_text: { module: "django.utils.encoding", name: "force_str" },
    smart_text: { module: "django.utils.encoding", name: "smart_str" },
  },
  "django.utils.http": {
    urlquote: { module: "urllib.parse", name: "quote" },
    urlquote_plus: { module: "urllib.parse", name: "quote_plus" },
    urlunquote: { module: "urllib.parse", name: "unquote" },
    urlunquote_plus: { module: "urllib.parse", name: "unquote_plus" },
    is_safe_url: { module: "django.utils.http", name: "url_has_allowed_host_and_scheme" },
  },
  // Still exported by django.conf.urls in 4.x; moved so the module's import can go with `url`.
  "django.conf.urls": {
    include: { module: "django.urls", name: "include" },
  },
};

const ruleFor = (old: string, move: Move, from: string) =>
  move.module === from ? `${old} → ${move.name}` : `${old} → ${move.module}.${move.name}`;

interface State {
  edits: Edit[];
  changes: Change[];
  /** Import entries to drop, as `module:name:alias`. */
  removed: Set<string>;
  /** Entries to add, by module. */
  added: Map<string, ImportEntry[]>;
  /** For a module with no import yet, the module whose import line it goes next to. */
  anchors: Map<string, string>;
  /** The file may be left with nothing but blank lines. */
  removedDefaultAppConfig: boolean;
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

/** Whether `name` can be used for `module:target` without clashing with another binding. */
function nameFree(root: Node, name: string, source: string): boolean {
  if (bindings(root, name).length) return false;
  return importBindings(root).every((i) => i.local !== name || i.source === source);
}

const topLevel = (statement: Node) => statement.parent()?.kind() === "module";

function renamedImports(root: Node, state: State) {
  for (const [module, moves] of Object.entries(RENAMED)) {
    for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
      if (statement.field("module_name")?.text() !== module) continue;
      const entries = importEntries(statement).filter((e) => Object.hasOwn(moves, e.name));
      if (!entries.length) continue;
      if (!topLevel(statement)) {
        blockImport(statement, module, moves, state);
        continue;
      }
      for (const entry of entries) {
        const move = moves[entry.name]!;
        const rule = ruleFor(entry.name, move, module);
        if (statement.text().includes("#")) {
          skip(state, statement, rule, "comment-in-import");
          continue;
        }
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
          // `gettext as ugettext` keeps every use working when the new name is taken.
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
    }
  }
}

// Removed names reached through their module, as `urls.url`; `include` is still in django.conf.urls.
const THROUGH_MODULE: Record<string, Record<string, Move>> = {
  ...RENAMED,
  "django.conf.urls": { url: { module: "django.urls", name: "re_path" } },
};

/**
 * An import inside a function or an `if`/`try` keeps its local names: `ugettext` becomes
 * `gettext as ugettext`, so no use in its scope has to change.
 */
function blockImport(statement: Node, module: string, moves: Record<string, Move>, state: State) {
  const entries = importEntries(statement);
  const renamed = entries.filter((e) => Object.hasOwn(moves, e.name));
  const targets = new Set(renamed.map((e) => moves[e.name]!.module));
  const rules = renamed.map((e) => ruleFor(e.name, moves[e.name]!, module));
  const reason = statement.text().includes("#")
    ? "comment-in-import"
    : // Names going to another module can only share the line when every name goes there.
      targets.size > 1 || (!targets.has(module) && renamed.length !== entries.length)
      ? "import-inside-a-block"
      : undefined;
  if (reason) {
    for (const rule of rules) skip(state, statement, rule, reason);
    return;
  }
  const next = entries.map((e): ImportEntry => {
    const move = moves[e.name];
    if (!move) return e;
    const alias = e.alias ?? e.name;
    return { name: move.name, alias: alias === move.name ? undefined : alias };
  });
  const target = [...targets][0]!;
  state.edits.push(statement.replace(importText(target, next, statement.text().includes("\n"))));
  for (const rule of rules) state.changes.push({ rule, line: line(statement) });
}

/** `translation.ugettext(...)` and other uses through the module. */
function renamedAttributes(root: Node, state: State) {
  for (const [module, moves] of Object.entries(THROUGH_MODULE)) {
    const refs = moduleRefs(root, module);
    if (!refs.size) continue;
    for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
      if (!refs.has(attribute.field("object")?.text() ?? "")) continue;
      const name = attribute.field("attribute")!;
      const move = moves[name.text()];
      if (!move) continue;
      const rule = name.text() === "url" ? "url()" : ruleFor(name.text(), move, module);
      if (move.module !== module || name.text() === "url") {
        skip(state, attribute, rule, "used-through-the-module");
        continue;
      }
      state.edits.push(name.replace(move.name));
      state.changes.push({ rule, line: line(attribute) });
    }
  }
}

interface StringValue {
  value: string;
  quote: string;
}

/** The value of a plain string literal, with the escapes a regex would see. */
function stringValue(node: Node | null | undefined): StringValue | undefined {
  if (node?.kind() !== "string") return undefined;
  const match = /^([rRuU]?)('''|"""|'|")([\s\S]*)\2$/.exec(node.text());
  if (!match) return undefined;
  const [, prefix, quote, content] = match as unknown as [string, string, string, string];
  if (prefix.toLowerCase() === "r") return { value: content, quote };
  let value = "";
  for (let i = 0; i < content.length; i++) {
    const c = content[i]!;
    if (c !== "\\") {
      value += c;
      continue;
    }
    const next = content[i + 1] ?? "";
    if (next === "\\") value += "\\";
    // Escapes Python itself turns into other characters.
    else if (/[ntrxuUN0-7abfv'"\n]/.test(next)) return undefined;
    else value += `\\${next}`;
    i++;
  }
  return { value, quote };
}

interface Converter {
  name: string;
  /** The view gets another type than the `str` a regex group gives it. */
  typed?: boolean;
}

const UUID_PATTERN = "[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}";

/** A character class that is exactly `[-a-zA-Z0-9_]`, the slug converter's, in any order. */
function isSlugClass(body: string): boolean {
  const found = new Set<string>();
  for (let i = 0; i < body.length; ) {
    const three = body.slice(i, i + 3);
    if (["a-z", "A-Z", "0-9"].includes(three)) {
      found.add(three);
      i += 3;
    } else if (body.startsWith("\\-", i)) {
      found.add("-");
      i += 2;
    } else if (body[i] === "_" || (body[i] === "-" && (i === 0 || i === body.length - 1))) {
      found.add(body[i]!);
      i += 1;
    } else return false;
  }
  return found.size === 5;
}

// Each path converter's own regex, so a group with this pattern matches exactly the same URLs.
function converterFor(inner: string): Converter | undefined {
  if (inner === "[^/]+") return { name: "str" };
  if (inner === ".+") return { name: "path" };
  if (inner === "[0-9]+" || inner === "\\d+") return { name: "int", typed: true };
  if (inner === UUID_PATTERN) return { name: "uuid", typed: true };
  const cls = /^\[([^\]]+)\]\+$/.exec(inner);
  if (cls && isSlugClass(cls[1]!)) return { name: "slug" };
  return undefined;
}

type Route = { route: string } | { reason: string };

// Characters that mean themselves in a regex and in a path() route.
const LITERAL = /[A-Za-z0-9/_~%=@,:;!&-]/;

function toRoute(pattern: string, include: boolean, typed: boolean): Route {
  if (!pattern.startsWith("^")) return { reason: "not anchored with ^" };
  let body = pattern.slice(1);
  const endpoint = body.endsWith("$") && !body.endsWith("\\$");
  if (include && endpoint) return { reason: "include() with $" };
  if (!include && !endpoint) return { reason: "no $" };
  if (endpoint) body = body.slice(0, -1);
  let route = "";
  for (let i = 0; i < body.length; ) {
    if (body.startsWith("(?P<", i)) {
      const nameEnd = body.indexOf(">", i);
      const name = body.slice(i + 4, nameEnd);
      if (nameEnd < 0 || !/^[A-Za-z_]\w*$/.test(name)) return { reason: "regex" };
      let j = nameEnd + 1;
      let inClass = false;
      for (; j < body.length; j++) {
        const c = body[j];
        if (c === "\\") j++;
        else if (c === "[") inClass = true;
        else if (c === "]") inClass = false;
        else if (!inClass && c === "(") return { reason: "nested group" };
        else if (!inClass && c === ")") break;
      }
      if (j >= body.length) return { reason: "regex" };
      const converter = converterFor(body.slice(nameEnd + 1, j));
      if (!converter) return { reason: "group pattern" };
      if (converter.typed && !typed) return { reason: `${converter.name} group` };
      route += `<${converter.name}:${name}>`;
      i = j + 1;
      continue;
    }
    const c = body[i]!;
    if (c === "\\" && /[./_~%=@,:;!&-]/.test(body[i + 1] ?? "")) {
      route += body[i + 1];
      i += 2;
    } else if (LITERAL.test(c)) {
      route += c;
      i += 1;
    } else return { reason: c === "(" ? "unnamed group" : "regex" };
  }
  return { route };
}

/** Whether url()'s second argument includes other patterns, so its regex matches a prefix. */
function isInclude(view: Node | undefined, includeNames: Set<string>): boolean {
  if (!view) return false;
  const kind = view.kind();
  if (kind === "call") {
    const fn = view.field("function")?.text() ?? "";
    return includeNames.has(fn) || fn.endsWith(".include");
  }
  if (kind === "list" || kind === "tuple") return true;
  if (kind === "attribute") return view.text().endsWith(".urls");
  if (kind === "identifier") return /(urls|urlpatterns)$/.test(view.text());
  return false;
}

function urlCalls(root: Node, state: State, options: Options) {
  const includeNames = new Set(
    importBindings(root)
      .filter((i) => i.source === "django.conf.urls:include" || i.source === "django.urls:include")
      .map((i) => i.local),
  );
  for (const statement of fromImports(root, "django.conf.urls")) {
    for (const entry of importEntries(statement)) {
      if (entry.name !== "url") continue;
      const local = localName(entry);
      if (statement.text().includes("#")) {
        skip(state, statement, "url()", "comment-in-import");
        continue;
      }
      const uses = references(root, local);
      if (bindings(root, local).length) {
        for (const use of uses) skip(state, use, "url()", "name-rebound");
        continue;
      }
      const pathFree = nameFree(root, "path", "django.urls:path");
      const rePathFree = nameFree(root, "re_path", "django.urls:re_path");
      let keep = false;
      for (const use of uses) {
        const call = use.parent();
        if (
          call?.kind() !== "call" ||
          call.field("function")?.range().start.index !== use.range().start.index
        ) {
          skip(state, use, "url()", "used-as-a-value");
          keep = true;
          continue;
        }
        const args = namedChildren(call.field("arguments"));
        const regex = args[0];
        const literal = stringValue(regex);
        let route: Route;
        if (!regex || regex.kind() === "keyword_argument" || regex.kind() === "list_splat") {
          skip(state, call, "url()", "regex-not-the-first-argument");
          keep = true;
          continue;
        } else if (!literal) route = { reason: "regex not a plain string" };
        else
          route = toRoute(
            literal.value,
            isInclude(args[1], includeNames),
            !!options.typedConverters,
          );
        if ("route" in route && !pathFree) route = { reason: "path name taken" };
        if ("route" in route) {
          state.edits.push(use.replace("path"));
          state.edits.push(regex.replace(`${literal!.quote}${route.route}${literal!.quote}`));
          add(state, "django.urls", { name: "path" }, "django.conf.urls");
          state.changes.push({ rule: "url() → path()", line: line(call) });
        } else if (rePathFree) {
          state.edits.push(use.replace("re_path"));
          add(state, "django.urls", { name: "re_path" }, "django.conf.urls");
          const typedOnly = /^(int|uuid) group$/.test(route.reason);
          state.changes.push({
            rule: typedOnly
              ? "url() → re_path(), path() with typed-converters"
              : "url() → re_path()",
            line: line(call),
          });
        } else {
          skip(state, call, "url()", "re_path-name-taken");
          keep = true;
        }
      }
      if (!keep) state.removed.add(removedKey("django.conf.urls", entry));
    }
  }
}

const isMigration = (path: string) => /(^|\/)migrations\//.test(path);

/** `NullBooleanField()` → `BooleanField(null=True, blank=True)`: NullBooleanField forced both. */
function nullBooleanFields(root: Node, state: State, path: string) {
  // Django 4 keeps NullBooleanField for historical migrations, and they must keep matching the old state.
  if (isMigration(path)) return;
  const modelRefs = moduleRefs(root, "django.db.models");
  const imported = fromImports(root, "django.db.models").flatMap((s) =>
    importEntries(s).filter((e) => e.name === "NullBooleanField"),
  );
  const booleanLocal = importBindings(root).find(
    (i) => i.source === "django.db.models:BooleanField",
  )?.local;
  let remaining = 0;
  const targets: { node: Node; fn: string | undefined }[] = [];
  for (const ref of modelRefs) {
    for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
      if (
        attribute.field("object")?.text() !== ref ||
        attribute.field("attribute")?.text() !== "NullBooleanField"
      )
        continue;
      targets.push({ node: attribute, fn: `${ref}.BooleanField` });
    }
  }
  for (const entry of imported) {
    const local = localName(entry);
    const fn =
      booleanLocal ??
      (nameFree(root, "BooleanField", "django.db.models:BooleanField")
        ? "BooleanField"
        : undefined);
    for (const use of references(root, local)) targets.push({ node: use, fn });
  }
  let needsImport = false;
  for (const { node, fn } of targets) {
    const call = node.parent();
    if (
      call?.kind() !== "call" ||
      call.field("function")?.range().start.index !== node.range().start.index
    ) {
      skip(state, node, "NullBooleanField", "not-a-call");
      remaining++;
      continue;
    }
    if (!fn) {
      skip(state, call, "NullBooleanField", "BooleanField-name-taken");
      remaining++;
      continue;
    }
    const argumentList = call.field("arguments")!;
    const args = namedChildren(argumentList);
    if (argumentList.text().includes("#")) {
      skip(state, call, "NullBooleanField", "comment-in-arguments");
      remaining++;
      continue;
    }
    if (args.some((a) => a.kind() === "list_splat" || a.kind() === "dictionary_splat")) {
      skip(state, call, "NullBooleanField", "splat-arguments");
      remaining++;
      continue;
    }
    const kept = args
      .filter(
        (a) =>
          a.kind() !== "keyword_argument" || !["null", "blank"].includes(a.field("name")!.text()),
      )
      .map((a) => a.text());
    const items = [...kept, "null=True", "blank=True"];
    let text: string;
    if (argumentList.text().includes("\n") && args.length) {
      const source = root.text();
      const lineStart = (index: number) => source.lastIndexOf("\n", index - 1) + 1;
      const indent = source.slice(
        lineStart(args[0]!.range().start.index),
        args[0]!.range().start.index,
      );
      const closeAt = argumentList.range().end.index - 1;
      const closeIndent = /^\s*/.exec(source.slice(lineStart(closeAt), closeAt))![0];
      text = `(\n${items.map((t) => `${indent}${t},\n`).join("")}${closeIndent})`;
    } else text = `(${items.join(", ")})`;
    state.edits.push(call.replace(`${fn}${text}`));
    state.changes.push({ rule: "NullBooleanField", line: line(call) });
    if (fn === "BooleanField" && !booleanLocal) needsImport = true;
  }
  if (!remaining)
    for (const entry of imported) state.removed.add(removedKey("django.db.models", entry));
  if (needsImport) add(state, "django.db.models", { name: "BooleanField" }, "django.db.models");
}

/** `default_app_config` in an app's `__init__.py`, which Django 3.2 no longer needs and 4.1 ignores. */
function defaultAppConfig(root: Node, state: State, path: string, options: Options) {
  if (!/(^|\/)__init__\.py$/.test(path)) return;
  for (const statement of root.children()) {
    const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
    if (
      assignment?.kind() !== "assignment" ||
      assignment.field("left")?.text() !== "default_app_config"
    )
      continue;
    const rule = "default_app_config";
    let right: Node | null | undefined = assignment.field("right");
    while (right?.kind() === "parenthesized_expression") right = namedChildren(right)[0];
    const value = stringValue(right)?.value;
    if (!value) {
      skip(state, statement, rule, "not-a-string");
      continue;
    }
    const parts = value.split(".");
    const cls = parts.pop()!;
    const module = parts.join(".");
    const pkg = module.replace(/\.?apps$/, "");
    const dir = dirOf(path).split("/").join(".");
    if (!module.endsWith("apps") || !(dir === pkg || dir.endsWith(`.${pkg}`))) {
      skip(state, statement, rule, "config-outside-this-apps-py");
      continue;
    }
    if (options.apps === undefined) {
      skip(state, statement, rule, "apps-py-not-checked");
      continue;
    }
    const apps = options.apps;
    if (!apps) {
      skip(state, statement, rule, "no-apps-py");
      continue;
    }
    const target = apps.classes.find((c) => c.name === cls);
    if (!target || !target.appConfig) {
      skip(state, statement, rule, "config-not-a-direct-AppConfig-subclass");
      continue;
    }
    // Django 3.2 picks the config itself only when apps.py has exactly one candidate.
    const candidates = apps.classes.filter(
      (c) => (c.appConfig || c.maybeAppConfig) && c.default !== "False",
    );
    if (target.default === "False" || candidates.length !== 1 || apps.importedConfigs.length) {
      skip(state, statement, rule, "several-app-configs");
      continue;
    }
    const source = root.text();
    let end = statement.range().end.index;
    const rest = /^[ \t]*(#[^\n]*)?\n?/.exec(source.slice(end))![0];
    end += rest.length;
    state.edits.push({ startPos: statement.range().start.index, endPos: end, insertedText: "" });
    state.changes.push({ rule, line: line(statement) });
    state.removedDefaultAppConfig = true;
  }
}

/** `Signal(providing_args=[...])`: the argument only documented the signal and 4.0 removed it. */
function providingArgs(root: Node, state: State) {
  const names = new Set(
    importBindings(root)
      .filter((i) => i.source === "django.dispatch:Signal")
      .map((i) => i.local),
  );
  for (const ref of moduleRefs(root, "django.dispatch")) names.add(`${ref}.Signal`);
  if (!names.size) return;
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (!names.has(call.field("function")?.text() ?? "")) continue;
    const argumentList = call.field("arguments")!;
    const args = namedChildren(argumentList);
    const kept = args.filter(
      (a) => a.kind() !== "keyword_argument" || a.field("name")?.text() !== "providing_args",
    );
    if (kept.length === args.length) continue;
    const rule = "Signal(providing_args=...)";
    if (argumentList.text().includes("#")) {
      skip(state, call, rule, "comment-in-arguments");
      continue;
    }
    state.edits.push(argumentList.replace(`(${kept.map((a) => a.text()).join(", ")})`));
    state.changes.push({ rule, line: line(call) });
  }
}

/** `get_random_string()`: 4.0 made `length` required; it was 12 when left out. */
function randomStringLength(root: Node, state: State) {
  const names = new Set(
    importBindings(root)
      .filter((i) => i.source === "django.utils.crypto:get_random_string")
      .map((i) => i.local),
  );
  for (const ref of moduleRefs(root, "django.utils.crypto")) names.add(`${ref}.get_random_string`);
  if (!names.size) return;
  const rule = "get_random_string() → get_random_string(12)";
  // Passed as a value (`default=get_random_string`), it is called later with no length.
  for (const name of names) {
    const uses = name.includes(".")
      ? root.findAll({ rule: { kind: "attribute" } }).filter((n) => n.text() === name)
      : references(root, name);
    for (const use of uses) {
      const parent = use.parent();
      const called =
        parent?.kind() === "call" &&
        parent.field("function")?.range().start.index === use.range().start.index;
      if (!called) skip(state, use, rule, "used-as-a-value");
    }
  }
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (!names.has(call.field("function")?.text() ?? "")) continue;
    const argumentList = call.field("arguments")!;
    const args = namedChildren(argumentList);
    if (args.some((a) => a.kind() !== "keyword_argument" && a.kind() !== "comment")) {
      if (args.some((a) => a.kind() === "list_splat" || a.kind() === "dictionary_splat"))
        skip(state, call, rule, "splat-arguments");
      continue;
    }
    if (args.some((a) => a.field("name")?.text() === "length")) continue;
    const at = argumentList.range().start.index + 1;
    state.edits.push({ startPos: at, endPos: at, insertedText: args.length ? "12, " : "12" });
    state.changes.push({ rule, line: line(call) });
  }
}

function reports(root: Node, state: State) {
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    const fn = call.field("function");
    if (
      fn?.kind() === "attribute" &&
      fn.field("attribute")?.text() === "is_ajax" &&
      !namedChildren(call.field("arguments")).length
    ) {
      skip(state, call, "is_ajax()", "removed-in-4.0");
    }
  }
}

/** Rebuilds the module-level `from ... import` lines for the entries moved above. */
function imports(root: Node, state: State): Edit[] {
  // Keyed by start index: each lookup returns a new node object for the same statement.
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
  if (!/django|is_ajax|default_app_config/.test(file.text)) return;
  let root = parse<Python>(file).root();
  // The module node starts at the first token, so blank lines and nothing else come before it.
  const leading = file.text.slice(0, root.range().start.index);
  let edited = false;
  const state: State = {
    edits: [],
    changes: [],
    removed: new Set(),
    added: new Map(),
    anchors: new Map(),
    removedDefaultAppConfig: false,
  };

  renamedImports(root, state);
  renamedAttributes(root, state);
  urlCalls(root, state, options);
  defaultAppConfig(root, state, file.path, options);
  reports(root, state);
  if (state.edits.length) {
    root = root.edited(state.edits);
    edited = true;
  }
  state.edits = [];

  nullBooleanFields(root, state, file.path);
  providingArgs(root, state);
  randomStringLength(root, state);
  if (state.edits.length) {
    root = root.edited(state.edits);
    edited = true;
  }

  const importEdits = imports(root, state);
  if (importEdits.length) {
    root = root.edited(importEdits);
    edited = true;
  }

  let text = leading + root.text();
  if (state.removedDefaultAppConfig) {
    // Removing the first or last statement leaves the blank lines that separated it.
    if (!leading) text = text.replace(/^\n+/, "");
    text = text.replace(/\n{2,}$/, "\n");
    if (!text.trim()) text = "";
  }
  if (edited && text !== file.text) file.write(text);
  return state.changes.length ? state.changes : undefined;
}

/** The transform on its own, for one file; `default_app_config` needs the workflow's look at `apps.py`. */
const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
