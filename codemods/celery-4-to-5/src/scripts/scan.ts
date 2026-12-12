import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { importBindings, line, namedChildren, type Node } from "./python.ts";
import { NEW_NAME } from "./settings-table.ts";

/** One `app.config_from_object(...)` call. */
export interface ConfigCall {
  readonly path: string;
  readonly line: number;
  /**
   * `module`: a config module, as a path without `.py`, relative to the target when the import
   * was relative and a suffix to match otherwise. `django`: `django.conf:settings`, with the
   * module `DJANGO_SETTINGS_MODULE` names in the same file, if it names one. `object`: anything else.
   */
  readonly kind: "module" | "django" | "object";
  readonly module?: string;
  /** The `namespace=` string; `null` without one, undefined when it isn't a string literal. */
  readonly namespace?: string | null;
}

export interface ScannedFile {
  readonly path: string;
  readonly calls: readonly ConfigCall[];
  /** Names assigned at module level, outside functions and classes. */
  readonly assigned: readonly string[];
  /** Old setting names this file imports by name, as in `from .base import BROKER_URL`. */
  readonly imported: readonly string[];
  /** Modules this file star-imports, as paths without `.py`, like `module` above. */
  readonly starImports: readonly string[];
}

export const dirOf = (path: string) =>
  path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "";

export const CELERY_PREFIX = /^(CELERY|CELERYD|CELERYBEAT|CELERYMON|BROKER)_/;

/** The plain value of a one-part string literal, or undefined. */
export function stringLiteral(node: Node | null | undefined): string | undefined {
  if (node?.kind() !== "string") return undefined;
  const match = /^[rRuU]?('|")([^'"\\\n]*)\1$/.exec(node.text());
  return match ? match[2] : undefined;
}

const SCOPES = new Set(["function_definition", "class_definition", "lambda"]);

/** Whether the node runs at import time: not inside a function or class body. */
export const moduleLevel = (node: Node) => !node.ancestors().some((a) => SCOPES.has(a.kind()));

/** The names a module-level assignment binds, `A = B = 1` and `A, B = ...` included. */
export function assignedNames(assignment: Node): Node[] {
  const out: Node[] = [];
  let node: Node | null = assignment;
  while (node?.kind() === "assignment") {
    const left = node.field("left");
    if (left?.kind() === "identifier") out.push(left);
    else if (left?.kind() === "pattern_list" || left?.kind() === "tuple_pattern")
      out.push(...namedChildren(left).filter((c) => c.kind() === "identifier"));
    node = node.field("right");
  }
  return out;
}

/** `from <module> import <imported>` as a path: relative modules resolve against the file. */
function modulePath(module: string, imported: string, path: string): string {
  if (module.startsWith(".")) {
    const dots = /^\.+/.exec(module)![0].length;
    let dir = dirOf(path);
    for (let i = 1; i < dots; i++) dir = dirOf(dir);
    const rest = [module.slice(dots), imported].filter(Boolean).join("/").replaceAll(".", "/");
    return dir ? `${dir}/${rest}` : rest;
  }
  return [module, imported].filter(Boolean).join("/").replaceAll(".", "/");
}

function moduleOfIdentifier(root: Node, name: string, path: string): string | undefined {
  const binding = importBindings(root).find((b) => b.local === name);
  if (!binding) return undefined;
  if (binding.statement.kind() === "import_statement") return binding.source.replaceAll(".", "/");
  const [module, imported] = binding.source.split(":") as [string, string];
  return modulePath(module, imported, path);
}

function djangoSettingsModule(root: Node): string | undefined {
  const found = new Set<string>();
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (!/(^|\.)setdefault$/.test(call.field("function")?.text() ?? "")) continue;
    const [key, value] = namedChildren(call.field("arguments"));
    if (stringLiteral(key) !== "DJANGO_SETTINGS_MODULE") continue;
    const module = stringLiteral(value);
    if (module) found.add(module);
  }
  for (const assignment of root.findAll({ rule: { kind: "assignment" } })) {
    const left = assignment.field("left");
    if (left?.kind() !== "subscript") continue;
    if (stringLiteral(left.field("subscript")) !== "DJANGO_SETTINGS_MODULE") continue;
    const module = stringLiteral(assignment.field("right"));
    if (module) found.add(module);
  }
  return found.size === 1 ? [...found][0]!.replaceAll(".", "/") : undefined;
}

function configCalls(root: Node, path: string): ConfigCall[] {
  const calls: ConfigCall[] = [];
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    const fn = call.field("function");
    if (fn?.kind() !== "attribute" || fn.field("attribute")?.text() !== "config_from_object")
      continue;
    const args = namedChildren(call.field("arguments"));
    const positional = args.filter((a) => a.kind() !== "keyword_argument");
    const keyword = args.find(
      (a) => a.kind() === "keyword_argument" && a.field("name")?.text() === "namespace",
    );
    const value = keyword?.field("value");
    const namespace =
      positional.length > 3 || args.some((a) => a.kind().endsWith("splat"))
        ? undefined
        : !keyword
          ? null
          : value?.kind() === "none"
            ? null
            : stringLiteral(value);
    const source = positional[0];
    const text = stringLiteral(source);
    const base = { path, line: line(call), namespace };
    const djangoSettings =
      source?.kind() === "identifier" &&
      importBindings(root).some(
        (b) => b.local === source.text() && b.source === "django.conf:settings",
      );
    if (text === "django.conf:settings" || djangoSettings) {
      const module = djangoSettingsModule(root);
      calls.push({ ...base, kind: "django", ...(module ? { module } : {}) });
    } else if (text !== undefined && !text.includes(":")) {
      calls.push({ ...base, kind: "module", module: text.replaceAll(".", "/") });
    } else if (source?.kind() === "identifier" && moduleOfIdentifier(root, source.text(), path)) {
      const module = moduleOfIdentifier(root, source.text(), path)!;
      calls.push({ ...base, kind: "module", module });
    } else calls.push({ ...base, kind: "object" });
  }
  return calls;
}

/** Each file's `config_from_object` calls and module-level names, to find the config modules. */
export function scan(file: WorkflowFile): ScannedFile | undefined {
  if (!/config_from_object|CELERY|BROKER_|import \*/.test(file.text)) return;
  const root = parse<Python>(file).root();
  const calls = /config_from_object/.test(file.text) ? configCalls(root, file.path) : [];
  const assigned = new Set<string>();
  for (const assignment of root.findAll({ rule: { kind: "assignment" } })) {
    if (!moduleLevel(assignment)) continue;
    for (const id of assignedNames(assignment)) assigned.add(id.text());
  }
  for (const augmented of root.findAll({ rule: { kind: "augmented_assignment" } })) {
    const left = augmented.field("left");
    if (moduleLevel(augmented) && left?.kind() === "identifier") assigned.add(left.text());
  }
  const imported = importBindings(root)
    .filter(
      (b) =>
        Object.hasOwn(NEW_NAME, b.local) || Object.hasOwn(NEW_NAME, b.source.split(":")[1] ?? ""),
    )
    .map((b) => b.local);
  const starImports = root
    .children()
    .filter(
      (s) => s.kind() === "import_from_statement" && s.find({ rule: { kind: "wildcard_import" } }),
    )
    .flatMap((s) => {
      const module = s.field("module_name")?.text() ?? "";
      const path = modulePath(module, "", file.path);
      const dir = dirOf(file.path);
      return module.startsWith(".") || !dir ? [path] : [`${dir}/${path}`, path];
    });
  if (
    !calls.length &&
    !starImports.length &&
    ![...assigned].some((n) => CELERY_PREFIX.test(n) || Object.hasOwn(NEW_NAME, n))
  )
    return;
  return { path: file.path, calls, assigned: [...assigned], imported, starImports };
}

const scanFile: FileCallback<ScannedFile> = (file) => scan(file);

export default scanFile;
