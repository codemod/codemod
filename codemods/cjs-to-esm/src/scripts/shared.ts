import type { SgNode } from "codemod/ast-grep";
import type JS from "codemod/ast-grep/langs/javascript";
import { files } from "codemod/files";

export type Node = SgNode<JS>;

export interface Change {
  rule: string;
  line: number;
  /** Why it was left for a person, or how it was kept working. */
  skipped?: string;
}

/** What importers of a local module need to know about it. */
export interface ModuleInfo {
  path: string;
  /**
   * `default`: becomes `export default` (plus `names` as named exports).
   * `named`: becomes named exports only. `none`: exports nothing.
   * `esm`: already an ES module. `commonjs`: stays CommonJS (a `.cjs` file,
   * or a `.js` file it renames to `.cjs`).
   */
  kind: "default" | "named" | "none" | "esm" | "commonjs";
  names: string[];
  /** Why a `.js` file stays CommonJS; it is renamed to `.cjs`. */
  keep?: string;
  /** The nearest package.json, when the file is converted or renamed. */
  pkg?: string;
}

export type Project = Record<string, ModuleInfo>;

export const FUNCTIONS = new Set([
  "function_declaration",
  "function_expression",
  "arrow_function",
  "generator_function",
  "generator_function_declaration",
  "method_definition",
]);

// Builtins whose `module.exports` is the namespace, so destructuring becomes named imports.
const BUILTINS = new Set(
  (
    "assert assert/strict async_hooks buffer child_process cluster console constants crypto " +
    "dgram diagnostics_channel dns dns/promises domain events fs fs/promises http http2 https " +
    "inspector module net os path path/posix path/win32 perf_hooks process punycode querystring " +
    "readline readline/promises repl stream stream/consumers stream/promises stream/web " +
    "string_decoder sys timers timers/promises tls trace_events tty url util util/types v8 vm " +
    "wasi worker_threads zlib"
  ).split(" "),
);

export function isBuiltin(spec: string) {
  return spec.startsWith("node:") || BUILTINS.has(spec);
}

export function isRelative(spec: string) {
  return spec === "." || spec === ".." || spec.startsWith("./") || spec.startsWith("../");
}

const RESERVED = new Set(
  (
    "break case catch class const continue debugger default delete do else enum export extends " +
    "false finally for function if import in instanceof new null return super switch this throw " +
    "true try typeof var void while with yield let static implements interface package private " +
    "protected public await arguments eval"
  ).split(" "),
);

export function isIdentifierName(name: string) {
  return /^[A-Za-z_$][\w$]*$/.test(name) && !RESERVED.has(name);
}

export function line(node: Node) {
  return node.range().start.line + 1;
}

export function named(node: Node | null | undefined): Node[] {
  return node
    ? node.children().filter((child) => child.isNamed() && child.kind() !== "comment")
    : [];
}

/** The statement of the program that holds `node`. */
export function topStatement(node: Node): Node {
  let current = node;
  for (;;) {
    const parent = current.parent();
    if (!parent || parent.kind() === "program") return current;
    current = parent;
  }
}

export function insideFunction(node: Node, stop?: Node) {
  for (const ancestor of node.ancestors()) {
    if (stop && ancestor.id() === stop.id()) return false;
    if (FUNCTIONS.has(ancestor.kind()) || ancestor.kind() === "class_body") return true;
  }
  return false;
}

export function stringValue(node: Node | null | undefined): string | undefined {
  if (!node || node.kind() !== "string") return undefined;
  const text = node.text();
  const body = text.slice(1, -1);
  return /\\/.test(body) ? undefined : body;
}

/** `require("literal")` calls, with the literal. */
export function requireCall(node: Node): string | undefined {
  if (node.kind() !== "call_expression") return undefined;
  const callee = node.field("function");
  if (callee?.kind() !== "identifier" || callee.text() !== "require") return undefined;
  const args = named(node.field("arguments"));
  return args.length === 1 ? stringValue(args[0]) : undefined;
}

export function isMember(node: Node, object: string, property: string) {
  return (
    node.kind() === "member_expression" &&
    node.field("object")?.kind() === "identifier" &&
    node.field("object")?.text() === object &&
    node.field("property")?.text() === property
  );
}

/** Identifiers that declare a name: variables, parameters, functions, classes, imports. */
export function declarations(root: Node): Node[] {
  return root.findAll({
    rule: {
      any: [
        { kind: "identifier", inside: { kind: "variable_declarator", field: "name" } },
        { kind: "identifier", inside: { kind: "formal_parameters" } },
        { kind: "identifier", inside: { kind: "arrow_function", field: "parameter" } },
        { kind: "identifier", inside: { kind: "catch_clause", field: "parameter" } },
        { kind: "shorthand_property_identifier_pattern" },
        { kind: "identifier", inside: { kind: "pair_pattern", field: "value" } },
        { kind: "identifier", inside: { kind: "array_pattern" } },
        { kind: "identifier", inside: { kind: "assignment_pattern", field: "left" } },
        { kind: "identifier", inside: { kind: "rest_pattern" } },
        { kind: "identifier", inside: { kind: "function_declaration", field: "name" } },
        { kind: "identifier", inside: { kind: "function_expression", field: "name" } },
        { kind: "identifier", inside: { kind: "generator_function_declaration", field: "name" } },
        { kind: "identifier", inside: { kind: "class_declaration", field: "name" } },
        { kind: "identifier", inside: { kind: "class", field: "name" } },
        { kind: "identifier", inside: { kind: "import_clause" } },
        { kind: "identifier", inside: { kind: "import_specifier" } },
        { kind: "identifier", inside: { kind: "namespace_import" } },
      ],
    },
  });
}

export function declaredNames(root: Node): Set<string> {
  return new Set(declarations(root).map((node) => node.text()));
}

/** Names declared by the program's own statements. */
export function topLevelNames(root: Node): Set<string> {
  const names = new Set<string>();
  for (const statement of named(root)) {
    const kind = statement.kind();
    if (kind === "lexical_declaration" || kind === "variable_declaration") {
      for (const declarator of named(statement)) {
        const name = declarator.field("name");
        if (name?.kind() === "identifier") names.add(name.text());
        else if (name)
          for (const id of name.findAll({ rule: { kind: "identifier" } })) names.add(id.text());
        for (const id of name?.findAll({
          rule: { kind: "shorthand_property_identifier_pattern" },
        }) ?? []) {
          names.add(id.text());
        }
      }
    } else if (
      kind === "function_declaration" ||
      kind === "generator_function_declaration" ||
      kind === "class_declaration"
    ) {
      const name = statement.field("name");
      if (name) names.add(name.text());
    } else if (kind === "import_statement") {
      for (const id of statement.findAll({
        rule: { kind: "identifier", inside: { kind: "import_clause", stopBy: "end" } },
      })) {
        names.add(id.text());
      }
    }
  }
  return names;
}

/** Every identifier written in the file, to keep new names from colliding. */
export function allIdentifiers(root: Node): Set<string> {
  const names = new Set<string>();
  for (const node of root.findAll({
    rule: {
      any: [
        { kind: "identifier" },
        { kind: "shorthand_property_identifier" },
        { kind: "shorthand_property_identifier_pattern" },
      ],
    },
  })) {
    names.add(node.text());
  }
  return names;
}

export function camelCase(text: string) {
  const words = text.split(/[^A-Za-z0-9$]+/).filter(Boolean);
  let name = words.map((word, i) => (i ? word[0]!.toUpperCase() + word.slice(1) : word)).join("");
  if (!name) name = "module";
  if (/^\d/.test(name)) name = `_${name}`;
  return isIdentifierName(name) ? name : `${name}Module`;
}

export class Names {
  private taken: Set<string>;
  constructor(taken: Set<string>) {
    this.taken = taken;
  }
  fresh(base: string) {
    let name = camelCase(base);
    for (let i = 2; this.taken.has(name); i++) name = `${camelCase(base)}${i}`;
    this.taken.add(name);
    return name;
  }
}

// ── paths ────────────────────────────────────────────────────────────────

export function dirname(path: string) {
  const i = path.lastIndexOf("/");
  return i < 0 ? "" : path.slice(0, i);
}

export function join(dir: string, spec: string) {
  const parts = dir ? dir.split("/") : [];
  for (const part of spec.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === "..") {
      if (!parts.length || parts[parts.length - 1] === "..") parts.push("..");
      else parts.pop();
    } else parts.push(part);
  }
  return parts.join("/");
}

export function relative(fromDir: string, to: string) {
  const from = fromDir ? fromDir.split("/") : [];
  const target = to.split("/");
  let i = 0;
  while (i < from.length && i < target.length - 1 && from[i] === target[i]) i++;
  const up = from.slice(i).map(() => "..");
  const rest = target.slice(i);
  const path = [...up, ...rest].join("/");
  return up.length ? path : `./${path}`;
}

function isFile(path: string) {
  if (!path || path.startsWith("..") || !files.exists(path)) return false;
  try {
    files.read(path);
    return true;
  } catch {
    return false;
  }
}

function packageMain(dir: string): string | undefined {
  const json = dir ? `${dir}/package.json` : "package.json";
  if (!isFile(json)) return undefined;
  try {
    const main = JSON.parse(files.read(json)).main;
    return typeof main === "string" ? main : undefined;
  } catch {
    return undefined;
  }
}

/** Where Node's CommonJS resolver finds a relative `require`, as a path from the target. */
export function resolveRelative(fromFile: string, spec: string): string | undefined {
  const base = join(dirname(fromFile), spec);
  const asFile = (path: string) =>
    [path, `${path}.js`, `${path}.json`, `${path}.cjs`].find((candidate) => isFile(candidate));
  if (!spec.endsWith("/")) {
    const found = asFile(base);
    if (found) return found;
  }
  const main = packageMain(base);
  if (main) {
    const target = join(base, main);
    const found = asFile(target) ?? asFile(`${target}/index`);
    if (found) return found;
  }
  return asFile(`${base}/index`);
}

/** The specifier an ES module uses for `target`, written like `spec` was. */
export function esmSpecifier(fromFile: string, spec: string, target: string) {
  const base = join(dirname(fromFile), spec);
  if (
    target.startsWith(`${base}.`) &&
    !target.slice(base.length + 1).includes("/") &&
    !spec.endsWith("/")
  ) {
    return spec + target.slice(base.length);
  }
  if (target === base) return spec;
  if (target.startsWith(`${base}/`) && !target.slice(base.length + 1).includes("/")) {
    return (spec.endsWith("/") ? spec : `${spec}/`) + target.slice(base.length + 1);
  }
  return relative(dirname(fromFile), target);
}

/** The nearest package.json above a file, and its `type`. */
export function nearestPackage(path: string): { path: string; type?: string } | undefined {
  let dir = dirname(path);
  for (;;) {
    const json = dir ? `${dir}/package.json` : "package.json";
    if (isFile(json)) {
      try {
        const type = JSON.parse(files.read(json)).type;
        return { path: json, type: typeof type === "string" ? type : undefined };
      } catch {
        return { path: json };
      }
    }
    if (!dir) return undefined;
    dir = dirname(dir);
  }
}

export function renamedPath(path: string) {
  return path.replace(/\.js$/, ".cjs");
}
