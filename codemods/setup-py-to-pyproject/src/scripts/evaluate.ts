import { parse, type SgNode } from "codemod/ast-grep";
import { files } from "codemod/files";
import {
  Derived,
  Dict,
  FileText,
  Find,
  ModuleDict,
  ModuleName,
  OpenFile,
  PathValue,
  type Value,
} from "./values.ts";

type Node = SgNode;

/** What a name is bound to: a value, or something that can't be known statically. */
type Binding = { value: Value } | { unknown: true };

const FIND = new Set(["setuptools.find_packages", "setuptools.find_namespace_packages"]);
const OPEN = new Set(["open", "io.open", "codecs.open"]);

export function named(node: Node | null | undefined): Node[] {
  return node ? node.children().filter((child) => child.isNamed()) : [];
}

/** Statically evaluates the top of a setup.py, statement by statement. */
export class Scope {
  readonly bindings = new Map<string, Binding>();
  readonly imports = new Map<string, string>();
  readonly functions = new Map<string, Node>();

  /** The project directory, relative to the target, ending in `/` (or empty). */
  readonly dir: string;

  constructor(dir: string) {
    this.dir = dir;
  }

  /** Runs one top-level statement for its bindings. */
  run(statement: Node): void {
    this.mutations(statement);
    const kind = statement.kind();
    if (kind === "import_statement" || kind === "import_from_statement") this.import(statement);
    else if (kind === "function_definition")
      this.functions.set(statement.field("name")!.text(), statement);
    else if (kind === "decorated_definition") this.forget(statement);
    else if (kind === "class_definition") this.forget(statement);
    else if (kind === "expression_statement") this.expression(statement);
    else if (kind === "with_statement") this.with(statement);
    else if (kind === "if_statement" && isMainGuard(statement)) {
      for (const inner of named(statement.field("consequence"))) this.run(inner);
    } else if (kind === "try_statement") {
      // `try: from setuptools import setup / except ImportError: from distutils.core import setup`
      for (const inner of statement.findAll({
        rule: { any: [{ kind: "import_statement" }, { kind: "import_from_statement" }] },
      })) {
        this.import(inner);
      }
      this.forget(statement);
    } else this.forget(statement);
  }

  /** Names changed in place, as by `requires.append(...)` or `about["x"] = ...`: no longer known. */
  private mutations(statement: Node) {
    const calls = statement.findAll({
      rule: { kind: "call", inside: { kind: "expression_statement" } },
    });
    for (const call of [statement, ...calls]) {
      const inner = call.kind() === "expression_statement" ? named(call)[0] : call;
      if (inner?.kind() !== "call" || inner.parent()?.kind() !== "expression_statement") continue;
      const fn = inner.field("function");
      const object = fn?.kind() === "attribute" ? fn.field("object") : undefined;
      if (object?.kind() === "identifier") this.bindings.set(object.text(), { unknown: true });
    }
    for (const target of statement.findAll({
      rule: {
        any: [{ kind: "subscript" }, { kind: "attribute" }],
        inside: { any: [{ kind: "assignment" }, { kind: "augmented_assignment" }], field: "left" },
      },
    })) {
      const object = target.field(target.kind() === "subscript" ? "value" : "object");
      if (object?.kind() === "identifier") this.bindings.set(object.text(), { unknown: true });
    }
  }

  /** Names a statement assigns, which can no longer be known. */
  private forget(statement: Node) {
    for (const target of statement.findAll({
      rule: {
        kind: "identifier",
        inside: { any: [{ kind: "assignment" }, { kind: "augmented_assignment" }], field: "left" },
      },
    })) {
      this.bindings.set(target.text(), { unknown: true });
    }
    for (const def of statement.findAll({
      rule: { any: [{ kind: "function_definition" }, { kind: "class_definition" }] },
    })) {
      const name = def.field("name")?.text();
      if (name) this.bindings.set(name, { unknown: true });
    }
  }

  private import(statement: Node) {
    if (statement.kind() === "import_statement") {
      for (const item of named(statement)) {
        if (item.kind() === "aliased_import") {
          this.imports.set(item.field("alias")!.text(), item.field("name")!.text());
        } else {
          const top = item.text().split(".")[0]!;
          this.imports.set(top, top);
        }
      }
      return;
    }
    const module = statement.field("module_name")?.text() ?? "";
    for (const item of named(statement)) {
      if (item.id() === statement.field("module_name")?.id()) continue;
      const [name, local] =
        item.kind() === "aliased_import"
          ? [item.field("name")!.text(), item.field("alias")!.text()]
          : [item.text(), item.text()];
      this.imports.set(local, `${module}.${name}`);
      const found = moduleFile(this.dir, module);
      if (found) this.bindings.set(local, { value: moduleName(this.dir, found, name) });
    }
  }

  private expression(statement: Node) {
    const inner = named(statement)[0];
    if (!inner) return;
    if (inner.kind() === "assignment") {
      const left = inner.field("left");
      const right = inner.field("right");
      if (left?.kind() === "identifier" && right) {
        const value = this.eval(right);
        this.bindings.set(left.text(), value === undefined ? { unknown: true } : { value });
      } else this.forget(statement);
      return;
    }
    if (inner.kind() === "augmented_assignment") {
      const left = inner.field("left");
      if (left?.kind() === "identifier" && inner.field("operator")?.text() === "+=") {
        const before = this.lookup(left.text());
        const added = this.eval(inner.field("right")!);
        const value = before === undefined || added === undefined ? undefined : plus(before, added);
        this.bindings.set(left.text(), value === undefined ? { unknown: true } : { value });
      } else this.forget(statement);
      return;
    }
    if (inner.kind() === "call" && this.qualify(inner.field("function")) === "exec") {
      // exec(f.read(), about) fills `about` with the module's names.
      const [code, target] = named(inner.field("arguments"));
      const read = code && this.eval(code);
      if (target?.kind() === "identifier" && read instanceof FileText && read.paths.length === 1) {
        this.bindings.set(target.text(), { value: new ModuleDict(read.paths[0]!) });
      } else if (target?.kind() === "identifier")
        this.bindings.set(target.text(), { unknown: true });
    }
  }

  private with(statement: Node) {
    for (const item of statement.findAll({
      rule: {
        kind: "with_item",
        inside: { kind: "with_clause", inside: { kind: "with_statement" } },
      },
    })) {
      const pattern = item.field("value");
      if (pattern?.kind() !== "as_pattern") continue;
      const value = this.eval(named(pattern)[0]!);
      const alias = pattern.field("alias");
      const name = alias && named(alias)[0];
      if (name?.kind() === "identifier") {
        this.bindings.set(name.text(), value === undefined ? { unknown: true } : { value });
      }
    }
    for (const inner of named(statement.field("body"))) this.run(inner);
  }

  lookup(name: string): Value | undefined {
    const bound = this.bindings.get(name);
    return bound && "value" in bound ? bound.value : undefined;
  }

  /** The dotted name a function expression refers to through the imports, e.g. `os.path.join`. */
  qualify(node: Node | null | undefined): string | undefined {
    if (!node) return undefined;
    if (node.kind() === "identifier") {
      const name = node.text();
      if (this.imports.has(name)) return this.imports.get(name);
      if (this.bindings.has(name) || this.functions.has(name)) return undefined;
      return name;
    }
    if (node.kind() === "attribute") {
      const object = this.qualify(node.field("object"));
      return object && `${object}.${node.field("attribute")!.text()}`;
    }
    return undefined;
  }

  /** The value of an expression, or undefined when it can't be known. */
  eval(node: Node, locals?: Map<string, Value>): Value | undefined {
    const value = this.evaluate(node, locals);
    if (value !== undefined) return value;
    // Not known, but if it reads project files (a regex over `__init__.py`, say), say which.
    const paths = this.filesUsed(node, locals);
    return paths.length ? new Derived(paths) : undefined;
  }

  private evaluate(node: Node, locals?: Map<string, Value>): Value | undefined {
    switch (node.kind()) {
      case "string":
        return pythonString(node);
      case "concatenated_string": {
        let out = "";
        for (const part of named(node)) {
          const text = pythonString(part);
          if (text === undefined) return undefined;
          out += text;
        }
        return out;
      }
      case "integer":
        return /^\d+$/.test(node.text()) ? Number(node.text()) : undefined;
      case "true":
        return true;
      case "false":
        return false;
      case "none":
        return null;
      case "parenthesized_expression":
        return this.evaluate(named(node)[0]!, locals);
      case "list":
      case "tuple":
      case "set": {
        const out: Value[] = [];
        for (const item of named(node)) {
          if (item.kind() === "comment") continue;
          const value = this.evaluate(item, locals);
          if (value === undefined) return undefined;
          out.push(value);
        }
        return out;
      }
      case "dictionary": {
        const entries: [string, Value][] = [];
        for (const pair of named(node)) {
          if (pair.kind() === "comment") continue;
          if (pair.kind() !== "pair") return undefined;
          const key = this.evaluate(pair.field("key")!, locals);
          const value = this.evaluate(pair.field("value")!, locals);
          if (typeof key !== "string" || value === undefined) return undefined;
          entries.push([key, value]);
        }
        return new Dict(entries);
      }
      case "identifier": {
        const name = node.text();
        if (locals?.has(name)) return locals.get(name);
        if (name === "__file__") return new PathValue("setup.py");
        return this.lookup(name);
      }
      case "binary_operator": {
        const left = this.evaluate(node.field("left")!, locals);
        const right = this.evaluate(node.field("right")!, locals);
        if (left === undefined || right === undefined) return undefined;
        const op = node.field("operator")?.text();
        if (op === "+") return plus(left, right);
        if (op === "/" && left instanceof PathValue && typeof right === "string")
          return new PathValue(join(left.path, right));
        return undefined;
      }
      case "subscript": {
        const object = this.evaluate(node.field("value")!, locals);
        const key = this.evaluate(node.field("subscript")!, locals);
        if (typeof key !== "string") return undefined;
        if (object instanceof Dict) return object.get(key);
        if (object instanceof ModuleDict) return moduleName(this.dir, object.path, key);
        return undefined;
      }
      case "attribute": {
        const attribute = node.field("attribute")!.text();
        const object = this.evaluate(node.field("object")!, locals);
        if (object instanceof PathValue && attribute === "parent")
          return new PathValue(dirname(object.path));
        // `import mypkg` then `mypkg.__version__`.
        const qualified = this.qualify(node);
        const module = qualified?.slice(0, qualified.lastIndexOf("."));
        const found =
          module && this.imports.has(module.split(".")[0]!) && moduleFile(this.dir, module);
        if (found) return moduleName(this.dir, found, attribute);
        return undefined;
      }
      case "call":
        return this.call(node, locals);
      default:
        return undefined;
    }
  }

  private call(node: Node, locals?: Map<string, Value>): Value | undefined {
    const fn = node.field("function")!;
    const args = named(node.field("arguments")).filter((arg) => arg.kind() !== "comment");
    const positional = args.filter((arg) => arg.kind() !== "keyword_argument");
    const keyword = (name: string) =>
      args
        .find((arg) => arg.kind() === "keyword_argument" && arg.field("name")?.text() === name)
        ?.field("value");
    const qualified = this.qualify(fn);

    if (qualified && OPEN.has(qualified)) {
      const target = positional[0] ?? keyword("file") ?? keyword("filename");
      const path = target ? pathOf(this.evaluate(target, locals)) : undefined;
      return path !== undefined && files.exists(this.dir + path) ? new OpenFile(path) : undefined;
    }
    if (qualified === "os.path.join") {
      const parts: string[] = [];
      for (const arg of positional) {
        if (arg.kind() === "list_splat") {
          const spread = this.evaluate(named(arg)[0]!, locals);
          if (!Array.isArray(spread) || !spread.every((part) => typeof part === "string"))
            return undefined;
          parts.push(...(spread as string[]));
          continue;
        }
        const part = pathOf(this.evaluate(arg, locals));
        if (part === undefined) return undefined;
        parts.push(part);
      }
      return new PathValue(parts.reduce(join, ""));
    }
    if (qualified === "os.path.dirname") {
      const path = positional[0] && pathOf(this.evaluate(positional[0], locals));
      return path === undefined ? undefined : new PathValue(dirname(path));
    }
    if (
      qualified === "os.path.abspath" ||
      qualified === "os.path.realpath" ||
      qualified === "os.path.normpath"
    ) {
      const path = positional[0] && pathOf(this.evaluate(positional[0], locals));
      return path === undefined ? undefined : new PathValue(path);
    }
    if (qualified === "pathlib.Path") {
      const path = positional.length === 1 ? pathOf(this.evaluate(positional[0]!, locals)) : "";
      return path === undefined ? undefined : new PathValue(path);
    }
    if (qualified && FIND.has(qualified)) {
      const value = (index: number, name: string) => {
        const arg = keyword(name) ?? positional[index];
        return arg ? this.evaluate(arg, locals) : null;
      };
      const where = value(0, "where");
      const exclude = value(1, "exclude");
      const include = value(2, "include");
      if (where !== null && typeof where !== "string") return undefined;
      const list = (v: Value | undefined) =>
        v === null
          ? undefined
          : Array.isArray(v) && v.every((s) => typeof s === "string")
            ? (v as string[])
            : false;
      const ex = list(exclude);
      const inc = list(include);
      if (ex === false || inc === false || args.length > 3) return undefined;
      return new Find(where ?? undefined, inc, ex, qualified.endsWith("namespace_packages"));
    }

    // Methods on known values.
    if (fn.kind() === "attribute") {
      const method = fn.field("attribute")!.text();
      const object = this.evaluate(fn.field("object")!, locals);
      if (object instanceof OpenFile && method === "read" && !args.length)
        return new FileText([object.path]);
      if (object instanceof OpenFile && method === "readlines" && !args.length)
        return new FileText([object.path], true);
      if (
        object instanceof PathValue &&
        method === "read_text" &&
        files.exists(this.dir + object.path)
      ) {
        return new FileText([object.path]);
      }
      if (object instanceof PathValue && method === "resolve" && !args.length) return object;
      // Bytes read in binary mode and decoded: the same text.
      if (object instanceof FileText && !object.lines && method === "decode") return object;
      if (
        object instanceof FileText &&
        !object.lines &&
        (method === "strip" || method === "rstrip") &&
        !args.length
      ) {
        return object;
      }
      if (object instanceof FileText && method === "splitlines" && !args.length)
        return new FileText(object.paths, true);
      if (typeof object === "string") {
        if ((method === "strip" || method === "rstrip" || method === "lstrip") && !args.length) {
          return method === "strip"
            ? object.trim()
            : method === "rstrip"
              ? object.trimEnd()
              : object.trimStart();
        }
        if (method === "split" || method === "splitlines") {
          if (method === "splitlines" || !args.length) {
            return method === "splitlines"
              ? object.split(/\r?\n/)
              : object.split(/\s+/).filter(Boolean);
          }
          const sep = this.evaluate(args[0]!, locals);
          return typeof sep === "string" && args.length === 1 ? object.split(sep) : undefined;
        }
      }
      return undefined;
    }

    // A helper defined in setup.py, such as `def read(*parts): return open(join(here, *parts)).read()`.
    if (fn.kind() === "identifier" && this.functions.has(fn.text()) && !locals) {
      return this.callHelper(this.functions.get(fn.text())!, positional, locals);
    }
    return undefined;
  }

  private callHelper(def: Node, args: Node[], locals?: Map<string, Value>): Value | undefined {
    const params = named(def.field("parameters"));
    const bound = new Map<string, Value>();
    let index = 0;
    for (const param of params) {
      if (param.kind() === "identifier") {
        const arg = args[index++];
        const value = arg && this.evaluate(arg, locals);
        if (value === undefined) return undefined;
        bound.set(param.text(), value);
      } else if (param.kind() === "list_splat_pattern") {
        const rest: Value[] = [];
        for (const arg of args.slice(index)) {
          const value = this.evaluate(arg, locals);
          if (value === undefined) return undefined;
          rest.push(value);
        }
        index = args.length;
        bound.set(named(param)[0]!.text(), rest);
      } else if (
        param.kind() === "default_parameter" ||
        param.kind() === "typed_default_parameter"
      ) {
        const arg = args[index++];
        const value = arg
          ? this.evaluate(arg, locals)
          : this.evaluate(param.field("value")!, bound);
        if (value === undefined) return undefined;
        bound.set(param.field("name")!.text(), value);
      } else return undefined;
    }
    if (index < args.length) return undefined;
    // A body of `return <expr>`, or `with open(...) as f: return f.read()`.
    let body = named(def.field("body")).filter((s) => s.kind() !== "comment" && !isDocstring(s));
    if (body.length === 1 && body[0]!.kind() === "with_statement") {
      const statement = body[0]!;
      for (const item of statement.findAll({ rule: { kind: "as_pattern" } })) {
        const value = this.evaluate(named(item)[0]!, bound);
        const alias = named(item.field("alias"))[0];
        if (!alias || value === undefined) return undefined;
        bound.set(alias.text(), value);
      }
      body = named(statement.field("body")).filter((s) => s.kind() !== "comment");
    }
    if (body.length !== 1 || body[0]!.kind() !== "return_statement") return undefined;
    const returned = named(body[0]!)[0];
    return returned && this.evaluate(returned, bound);
  }

  /** Project files an expression reads, through open() or names bound to file handles. */
  private filesUsed(node: Node, locals?: Map<string, Value>): string[] {
    const paths = new Set<string>();
    const add = (value: Value | undefined) => {
      if (value instanceof OpenFile) paths.add(value.path);
      else if (value instanceof FileText || value instanceof Derived)
        for (const p of value.paths) paths.add(p);
      else if (value instanceof ModuleDict) paths.add(value.path);
      else if (value instanceof ModuleName) paths.add(value.path);
    };
    for (const id of [node, ...node.findAll({ rule: { kind: "identifier" } })]) {
      if (id.kind() === "identifier") add(locals?.get(id.text()) ?? this.lookup(id.text()));
    }
    for (const call of [node, ...node.findAll({ rule: { kind: "call" } })]) {
      if (call.kind() !== "call") continue;
      const fn = call.field("function");
      const qualified = this.qualify(fn);
      if (qualified && OPEN.has(qualified)) add(this.evaluate(call, locals));
      else if (fn?.kind() === "identifier" && this.functions.has(fn.text())) {
        // A helper such as get_version() that opens a file named in its body.
        const helper = this.functions.get(fn.text())!;
        for (const literal of helper.findAll({ rule: { kind: "string" } })) {
          const text = pythonString(literal);
          if (text && /\.\w+$/.test(text) && files.exists(this.dir + text)) paths.add(text);
        }
        for (const join of helper.findAll({ rule: { kind: "call" } })) {
          if (this.qualify(join.field("function")) !== "os.path.join") continue;
          const parts = named(join.field("arguments")).map(
            (a) => pathOf(this.evaluate(a)) ?? pythonString(a),
          );
          if (parts.every((p) => p !== undefined)) {
            const path = (parts as string[]).reduce(join_, "");
            if (files.exists(this.dir + path)) paths.add(path);
          }
        }
      }
    }
    return [...paths];
  }
}

const join_ = (a: string, b: string) => join(a, b);

function plus(left: Value, right: Value): Value | undefined {
  if (typeof left === "string" && typeof right === "string") return left + right;
  if (Array.isArray(left) && Array.isArray(right)) return [...left, ...right];
  // README + "\n\n" + CHANGES: the files joined, which setuptools can do itself.
  const parts = (value: Value): string[] | undefined =>
    value instanceof FileText && !value.lines
      ? value.paths
      : typeof value === "string" && !value.trim()
        ? []
        : undefined;
  const a = parts(left);
  const b = parts(right);
  if (a && b && (left instanceof FileText || right instanceof FileText))
    return new FileText([...a, ...b]);
  return undefined;
}

function pathOf(value: Value | undefined): string | undefined {
  if (value instanceof PathValue) return value.path;
  if (typeof value === "string" && !value.startsWith("/") && !/^[A-Za-z]:/.test(value))
    return value;
  return undefined;
}

function join(base: string, part: string): string {
  if (part.startsWith("/")) return part;
  const segments = base ? base.split("/") : [];
  for (const piece of part.split("/")) {
    if (!piece || piece === ".") continue;
    if (piece === "..") segments.pop();
    else segments.push(piece);
  }
  return segments.join("/");
}

function dirname(path: string): string {
  const i = path.lastIndexOf("/");
  return i < 0 ? "" : path.slice(0, i);
}

export function isMainGuard(statement: Node): boolean {
  return /^__name__\s*==\s*["']__main__["']$/.test(statement.field("condition")?.text() ?? "");
}

export function isDocstring(statement: Node): boolean {
  const inner = named(statement)[0];
  return (
    statement.kind() === "expression_statement" &&
    inner?.kind() === "string" &&
    named(statement).length === 1
  );
}

/** The file a dotted module name refers to in the project, if it is there. */
function moduleFile(dir: string, module: string): string | undefined {
  if (!module || module.startsWith(".")) return undefined;
  const base = module.replaceAll(".", "/");
  for (const root of ["", "src/", "lib/"]) {
    for (const candidate of [`${root}${base}/__init__.py`, `${root}${base}.py`]) {
      if (files.exists(dir + candidate)) return candidate;
    }
  }
  return undefined;
}

/** A top-level name of a project module, with its literal value if it is assigned one once. */
function moduleName(dir: string, path: string, name: string): ModuleName {
  let value: Value | undefined;
  let count = 0;
  try {
    const root = parse("python", files.read(dir + path)).root();
    const scope = new Scope(dir);
    for (const statement of named(root)) {
      const assignment = named(statement)[0];
      const left = assignment?.kind() === "assignment" ? assignment.field("left") : undefined;
      if (left?.kind() === "identifier" && left.text() === name) {
        count++;
        value = scope.eval(assignment!.field("right")!);
      }
    }
  } catch {
    value = undefined;
  }
  const literal =
    count === 1 &&
    value !== undefined &&
    !(value instanceof Derived) &&
    !(value instanceof ModuleName)
      ? value
      : undefined;
  return new ModuleName(path, name, literal);
}

/** A Python string literal's value, or undefined for f-strings with fields and bytes. */
export function pythonString(node: Node): string | undefined {
  if (node.kind() !== "string") return undefined;
  if (node.find({ rule: { kind: "interpolation" } })) return undefined;
  const start =
    named(node)
      .find((c) => c.kind() === "string_start")
      ?.text() ?? "";
  const prefix = start.replace(/["']+$/, "").toLowerCase();
  if (prefix.includes("b")) return undefined;
  const content = named(node)
    .filter((c) => c.kind() === "string_content")
    .map((c) => c.text())
    .join("");
  return prefix.includes("r") ? content : unescape(content);
}

const ESCAPES: Record<string, string> = {
  "\n": "",
  "\\": "\\",
  "'": "'",
  '"': '"',
  a: "\x07",
  b: "\b",
  f: "\f",
  n: "\n",
  r: "\r",
  t: "\t",
  v: "\v",
};

function unescape(text: string): string {
  return text.replace(
    /\\(x[0-9a-fA-F]{2}|u[0-9a-fA-F]{4}|U[0-9a-fA-F]{8}|[0-7]{1,3}|[\s\S])/g,
    (all, esc: string) => {
      if (esc in ESCAPES) return ESCAPES[esc]!;
      if (/^[xuU]/.test(esc)) return String.fromCodePoint(parseInt(esc.slice(1), 16));
      if (/^[0-7]+$/.test(esc)) return String.fromCodePoint(parseInt(esc, 8));
      return all;
    },
  );
}
