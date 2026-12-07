// `repo` of `codemod/workflow`: lookups over the target from the workflow
// body, each one durable step: `await repo.grep("TODO")`, `repo.def(name)`,
// `repo.refs(name)`, `repo.callers(name)`, `repo.outline(path)`.
//
// Shared by both hosts. The engine loads it as `codemod-internal:repo`, in
// the body and in isolates; the npm build copies it to
// `src/runtime/repo-core.mts`.
//
// A module cannot hand `forEachFile` a callback of its own: the build only
// extracts callbacks written in the workflow file. So each helper gives
// `forEachFile` a reference to a built-in callback (`CALLBACKS` below),
// whose module the engine's build adds to every workflow that uses `repo`
// (crates/workflow/src/repo.rs): it imports the per-file function from this
// module. The reference also carries the function itself, which the Node.js
// host runs in place and the engine drops.

import { parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";

type Globs = string | string[];
// Nodes and files are the runtime's; their types are in crates/cli/npm/types.
type AnyNode = any;
type AnyFile = { path: string; text: string };
type Row = Record<string, any>;

/** The built-in callbacks, by id: crates/workflow/src/repo.rs builds their modules. */
export const CALLBACKS = {
  grep: "codemod-repo:grep",
  declarations: "codemod-repo:declarations",
  lookupTypescript: "codemod-repo:lookup-typescript",
  lookupPython: "codemod-repo:lookup-python",
  words: "codemod-repo:words",
  outline: "codemod-repo:outline",
} as const;

/** Paths no lookup walks unless asked: the runtime does not read .gitignore. */
export const DEFAULT_EXCLUDE = ["**/node_modules/**", "**/.git/**"];

const CODE_GLOB = "**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs,py,pyi}";
const PY_GLOB = "**/*.{py,pyi}";
const JS_GLOB = "**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}";

function globList(globs?: Globs): string[] {
  return globs === undefined ? [] : Array.isArray(globs) ? globs : [globs];
}

function isPython(path: string): boolean {
  return /\.pyi?$/.test(path);
}

function escapeName(name: string): string {
  return name.replace(/[$]/g, "\\$");
}

// ---------------------------------------------------------------------------
// Per-file functions: what the built-in callbacks run on each file.

/** `repo.grep`'s callback: matching lines of one file. */
export function grepFile(
  file: AnyFile,
  captures: { pattern: string; regex: boolean; ignoreCase: boolean },
): Row[] | undefined {
  const { pattern, regex, ignoreCase } = captures;
  const re = regex ? new RegExp(pattern, ignoreCase ? "i" : "") : null;
  const needle = ignoreCase ? pattern.toLowerCase() : pattern;
  const hits: Row[] = [];
  const lines = file.text.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i] as string;
    const hit = re ? re.test(line) : (ignoreCase ? line.toLowerCase() : line).includes(needle);
    if (hit) hits.push({ path: file.path, line: i + 1, text: line.trim().slice(0, 200) });
  }
  return hits.length ? hits : undefined;
}

/** The text fallback of `repo.refs`/`repo.callers`: whole-word matches of one file. */
export function wordsFile(file: AnyFile, captures: { word: string }): Row[] | undefined {
  const word = escapeName(captures.word);
  const re = new RegExp(`(^|[^\\w$])${word}(?![\\w$])`);
  const call = new RegExp(`${word}\\s*\\(`);
  const out: Row[] = [];
  file.text.split("\n").forEach((l, i) => {
    if (!re.test(l)) return;
    out.push({
      path: file.path,
      line: i + 1,
      col: l.search(re) + 2,
      text: l.trim().slice(0, 200),
      kind: call.test(l) ? "text-call" : "text",
    });
  });
  return out.length ? out : undefined;
}

function sameNode(a: AnyNode, b: AnyNode): boolean {
  if (!a || !b) return false;
  const ra = a.range();
  const rb = b.range();
  return ra.start.index === rb.start.index && ra.end.index === rb.end.index;
}

const JS_FUNCS = [
  "function_declaration",
  "generator_function_declaration",
  "arrow_function",
  "function_expression",
  "method_definition",
];

const JS_DECLS = [
  "function_declaration",
  "generator_function_declaration",
  "class_declaration",
  "abstract_class_declaration",
  "method_definition",
  "public_field_definition",
  "interface_declaration",
  "type_alias_declaration",
  "enum_declaration",
];

/** Name nodes of the declarations of `name` in one file. */
function declNamesIn(
  root: AnyNode,
  name: string,
  path: string,
): { decl: AnyNode; name: AnyNode }[] {
  const re = `^${escapeName(name)}$`;
  const rule = isPython(path)
    ? {
        any: [
          { kind: "function_definition", has: { field: "name", regex: re } },
          { kind: "class_definition", has: { field: "name", regex: re } },
          {
            kind: "assignment",
            has: { field: "left", kind: "identifier", regex: re },
            not: { inside: { kind: "function_definition", stopBy: "end" } },
          },
        ],
      }
    : {
        any: [
          ...JS_DECLS.map((kind) => ({ kind, has: { field: "name", regex: re } })),
          {
            kind: "variable_declarator",
            has: { field: "name", regex: re },
            not: { inside: { any: JS_FUNCS.map((kind) => ({ kind })), stopBy: "end" } },
          },
        ],
      };
  return root.findAll({ rule }).map((node: AnyNode) => ({
    decl: node,
    name: node.kind() === "assignment" ? node.field("left") : node.field("name"),
  }));
}

/** The identifier at a line (and column, or with a given name) of a file. */
function nodeAt(
  root: AnyNode,
  path: string,
  line: number,
  col: number | null,
  name: string | null,
  mode: string,
): AnyNode {
  const kinds = isPython(path)
    ? ["identifier"]
    : [
        "identifier",
        "property_identifier",
        "type_identifier",
        "shorthand_property_identifier",
        "shorthand_property_identifier_pattern",
      ];
  let ids: AnyNode[] = root
    .findAll({ rule: { any: kinds.map((kind) => ({ kind })) } })
    .filter((n: AnyNode) => n.range().start.line + 1 === line);
  if (!ids.length) return null;
  if (col !== null) {
    const hit = ids.find(
      (n: AnyNode) => n.range().start.column + 1 <= col && col <= n.range().end.column,
    );
    if (hit) return hit;
  }
  if (name) return ids.find((n: AnyNode) => n.text() === name) ?? null;
  // Not the module path of an import (`from a.b import X`).
  const named = ids.filter((n: AnyNode) => {
    const p = n.parent();
    const g = p?.parent();
    return !(p && g && g.kind() === "import_from_statement" && sameNode(g.field("module_name"), p));
  });
  if (named.length && named.length < ids.length) ids = named;
  const isDeclared = (n: AnyNode) => {
    const p = n.parent();
    return p && /definition|declaration|declarator/.test(p.kind()) && sameNode(p.field("name"), n);
  };
  // A definition is asked for the name being used (a callee first), not the
  // one being declared on that line.
  if (mode === "def") {
    const callee = ids.find((n: AnyNode) => {
      const p = n.parent();
      return (
        p &&
        /^(call_expression|call|new_expression)$/.test(p.kind()) &&
        sameNode(p.field("function") ?? p.field("constructor"), n)
      );
    });
    return callee ?? ids.find((n: AnyNode) => !isDeclared(n)) ?? ids[0];
  }
  // References and callers: a declaration's name on that line first.
  return ids.find(isDeclared) ?? ids[0];
}

/** What a reference is: definition, import, export, call, jsx, extends, type, decorator or ref. */
function refKind(node: AnyNode, declName: AnyNode): string {
  if (declName && sameNode(node, declName)) return "definition";
  const k = node.kind();
  if (/import/.test(k) || (k === "dotted_name" && /import/.test(node.parent()?.kind() ?? ""))) {
    return "import";
  }
  if (/export/.test(k)) return "export";
  const p = node.parent();
  if (!p) return "ref";
  const pk = p.kind();
  if (/import/.test(pk)) return "import";
  if (/export/.test(pk)) return "export";
  if (
    (pk === "call_expression" || pk === "call" || pk === "new_expression") &&
    (sameNode(p.field("function"), node) || sameNode(p.field("constructor"), node))
  ) {
    return "call";
  }
  if (
    (pk === "member_expression" && sameNode(p.field("property"), node)) ||
    (pk === "attribute" && sameNode(p.field("attribute"), node))
  ) {
    const g = p.parent();
    if (
      g &&
      (g.kind() === "call_expression" || g.kind() === "call") &&
      sameNode(g.field("function"), p)
    ) {
      return "call";
    }
  }
  if (/^jsx_(opening|self_closing)_element$/.test(pk)) return "jsx";
  if (
    pk === "extends_clause" ||
    pk === "class_heritage" ||
    (pk === "argument_list" && p.parent()?.kind() === "class_definition")
  ) {
    return "extends";
  }
  if (/type/.test(pk) || k === "type_identifier") return "type";
  if (/decorator/.test(pk)) return "decorator";
  return "ref";
}

/** The function (or method, as Class.method) a node is in, or "<module>". */
function enclosingName(node: AnyNode): string {
  for (const a of node.ancestors()) {
    const k = a.kind();
    let n: AnyNode = null;
    if (
      k === "function_declaration" ||
      k === "generator_function_declaration" ||
      k === "method_definition" ||
      k === "function_definition"
    ) {
      n = a.field("name");
    } else if (
      (k === "arrow_function" || k === "function_expression" || k === "function") &&
      a.parent()?.kind() === "variable_declarator"
    ) {
      n = a.parent().field("name");
    }
    if (!n) continue;
    const cls = a
      .ancestors()
      .find((c: AnyNode) =>
        /^class_(declaration|definition)$|^abstract_class_declaration$/.test(c.kind()),
      );
    return cls?.field("name") ? `${cls.field("name").text()}.${n.text()}` : n.text();
  }
  return "<module>";
}

/** One row for a node: path relative to the target, 1-based line and column, the line's text. */
function rowFor(node: AnyNode, base: string, lines: Map<string, string[]>): Row {
  const abs: string = node.getRoot().filename();
  let text = lines.get(abs);
  if (!text) {
    text = node.getRoot().root().text().split("\n") as string[];
    lines.set(abs, text);
  }
  const r = node.range();
  return {
    path: base && abs.startsWith(base) ? abs.slice(base.length) : abs,
    line: r.start.line + 1,
    col: r.start.column + 1,
    text: (text[r.start.line] ?? "").trim().slice(0, 200),
  };
}

/** Rows for the references of a name node, with `import { x as y }` reported at `x`. */
function refRows(
  sym: AnyNode,
  nameNode: AnyNode,
  base: string,
  lines: Map<string, string[]>,
  declName: AnyNode,
): Row[] {
  const out: Row[] = [];
  const push = (node: AnyNode, at: AnyNode, alias: string | null, via: string | null) => {
    const row: Row = { ...rowFor(at, base, lines), kind: refKind(node, declName) };
    if (alias) row.alias = alias;
    if (via) row.via = via;
    if (row.kind === "call" || row.kind === "jsx") row.caller = enclosingName(node);
    out.push(row);
  };
  for (const { node } of sym.references.get(nameNode) ?? []) {
    let at = node;
    let aliasNode: AnyNode = null;
    const k = node.kind();
    // `import { x as y }`, `export { x as y }`, Python `from m import x as y`:
    // the edge is the whole specifier; point at the imported name and say
    // what it is bound to.
    if (k === "import_specifier" || k === "export_specifier" || k === "aliased_import") {
      at = node.field("name") ?? node;
      aliasNode = node.field("alias");
    } else if (node.parent()?.kind() === "aliased_import") {
      aliasNode = node.parent().field("alias");
    } else if (k === "import_clause") {
      at = node.children().find((c: AnyNode) => c.kind() === "identifier") ?? node;
    }
    const alias: string | null = aliasNode?.text() ?? null;
    push(node, at, alias, null);
    // Python references stop at `from m import x as y`: follow the alias's
    // own references in the importing file.
    if (aliasNode && isPython(String(node.getRoot().filename()))) {
      for (const { node: use } of sym.references.get(aliasNode) ?? []) {
        if (sameNode(use, aliasNode)) continue;
        push(use, use, null, `alias ${alias}`);
      }
    }
  }
  return out;
}

/** What a lookup's callbacks are given. */
export type LookupCaptures = {
  mode: "def" | "refs" | "callers";
  /** Only files in this language: "python", "typescript" (JS/TS), or null for both. */
  lang: "python" | "typescript" | null;
  isLoc: boolean;
  path: string;
  line: number;
  col: number | null;
  want: string;
};

/**
 * `repo.def`/`refs`/`callers`'s callback: declaration groups of one file, or
 * the group at a location. `sym` is `symbols(lang)`, or null for
 * declarations by name, which are syntax only.
 */
export function lookupFile(
  file: AnyFile,
  sym: AnyNode,
  captures: LookupCaptures,
): Row[] | undefined {
  const { mode, lang, isLoc, path, line, col, want } = captures;
  if (isLoc && file.path !== path) return undefined;
  if (lang === "python" && !isPython(file.path)) return undefined;
  if (lang === "typescript" && isPython(file.path)) return undefined;
  const root = (parse(file as never) as AnyNode).root();
  const abs: string = root.getRoot().filename();
  const prefix = abs.endsWith(file.path) ? abs.slice(0, abs.length - file.path.length) : "";
  const lines = new Map<string, string[]>();
  if (isLoc) {
    const at = nodeAt(root, file.path, line, col, want || null, mode);
    if (!at) return [{ error: `no identifier${want ? ` '${want}'` : ""} on ${file.path}:${line}` }];
    const defs = sym.definition.get(at) ?? [];
    if (mode === "def") {
      return [
        {
          at: { ...rowFor(at, prefix, lines), name: at.text() },
          defs: defs.map((d: AnyNode) => ({
            ...rowFor(d.nameNode ?? d.node, prefix, lines),
            kind:
              d.kind === "local"
                ? "same-file"
                : d.kind === "external"
                  ? "other-file"
                  : "import-binding",
            exportName: d.exportName ?? null,
          })),
        },
      ];
    }
    const declName = defs[0]?.nameNode ?? null;
    return [
      {
        decl: { ...rowFor(at, prefix, lines), name: at.text() },
        refs: refRows(sym, at, prefix, lines, declName),
      },
    ];
  }
  const groups: Row[] = [];
  for (const { decl, name: nameNode } of declNamesIn(root, want, file.path)) {
    if (!nameNode) continue;
    const d = {
      ...rowFor(nameNode, prefix, lines),
      kind: decl.kind(),
      text: decl.text().split("\n")[0].trim().slice(0, 200),
    };
    groups.push(
      mode === "def"
        ? { decl: d }
        : { decl: d, refs: refRows(sym, nameNode, prefix, lines, nameNode) },
    );
  }
  return groups.length ? groups : undefined;
}

const OUTLINE_DECL =
  /^(function|generator_function|class|abstract_class|interface|enum)_declaration$|^type_alias_declaration$|^method_definition$|^public_field_definition$|^(function|class)_definition$/;

/** `repo.outline`'s callback: the declarations of one file, classes with their members. */
export function outlineFile(file: AnyFile, captures: { path: string }): Row[] | undefined {
  if (file.path !== captures.path) return undefined;
  const root = (parse(file as never) as AnyNode).root();
  const rows: Row[] = [];
  const visit = (node: AnyNode, depth: number) => {
    for (let c of node.children()) {
      let k = c.kind();
      if (k === "export_statement" || k === "decorated_definition") {
        const inner = c.field("declaration") ?? c.field("definition");
        if (inner) {
          c = inner;
          k = c.kind();
        }
      }
      let name: string | null = null;
      if (OUTLINE_DECL.test(k)) {
        name = c.field("name")?.text() ?? null;
      } else if (k === "lexical_declaration" || k === "variable_declaration") {
        name =
          c
            .children()
            .filter((d: AnyNode) => d.kind() === "variable_declarator")
            .map((d: AnyNode) => d.field("name")?.text())
            .join(", ") || null;
      } else if (
        k === "expression_statement" &&
        c.child(0)?.kind() === "assignment" &&
        depth === 0
      ) {
        name = c.child(0).field("left")?.text() ?? null;
        k = "assignment";
      }
      if (name) {
        rows.push({
          line: c.range().start.line + 1,
          depth,
          kind: k,
          name,
          text: c.text().split("\n")[0].trim().slice(0, 160),
        });
      }
      if (/class/.test(k)) {
        const body = c.field("body");
        if (body) visit(body, depth + 1);
      }
    }
  };
  visit(root, 0);
  return rows;
}

// ---------------------------------------------------------------------------
// The workflow body's side: `repo`, built on a host's `step` and `forEachFile`.

type StepResult = { outputs?: unknown[]; failures?: { path?: string; error?: string }[] };

export type RepoTasks = {
  step(label: string, task: unknown): Promise<unknown>;
  forEachFile(selector: unknown, callback: unknown): unknown;
};

/**
 * A reference to a built-in callback: the engine runs its module (by id) in
 * an isolate; the Node.js host runs `fn` in place.
 */
function builtin(id: string, captures: Record<string, unknown>, fn: (file: AnyFile) => unknown) {
  return { __flowCallback: id, captures: () => captures, fn };
}

/**
 * A literal run every match of `pattern` (a regular expression) must
 * contain, so the walk can skip files without it (`containing`). Null when
 * there is no safe one.
 */
function regexLiteral(pattern: string): string | null {
  if (/[|()[\]]/.test(pattern)) return null;
  let best = "";
  let run = "";
  for (let i = 0; i < pattern.length; i++) {
    const c = pattern[i] as string;
    if (c === "\\") {
      if (run.length > best.length) best = run;
      run = "";
      i++;
      continue;
    }
    if (/[A-Za-z0-9_ \-:=,;'"<>/]/.test(c)) {
      run += c;
      continue;
    }
    // A quantifier makes the last character optional.
    if (c === "?" || c === "*" || c === "{") run = run.slice(0, -1);
    if (run.length > best.length) best = run;
    run = "";
  }
  if (run.length > best.length) best = run;
  return best.length >= 3 ? best : null;
}

function byPlace(a: Row, b: Row): number {
  return a.path < b.path
    ? -1
    : a.path > b.path
      ? 1
      : a.line - b.line || (a.col ?? 0) - (b.col ?? 0);
}

/** An array with non-enumerable extras, so it prints and serializes as the rows. */
function withExtras<T extends unknown[]>(rows: T, extras: Record<string, unknown>): T {
  for (const [key, value] of Object.entries(extras)) {
    Object.defineProperty(rows, key, { value, enumerable: false });
  }
  return rows;
}

export type GrepOptions = {
  glob?: Globs;
  exclude?: Globs;
  regex?: boolean;
  ignoreCase?: boolean;
  max?: number;
};

export type LookupOptions = { glob?: Globs; exclude?: Globs; max?: number };

export function createRepo(tasks: RepoTasks) {
  const { step, forEachFile } = tasks;
  const exclude = (extra?: Globs) => [...DEFAULT_EXCLUDE, ...globList(extra)];

  async function grep(pattern: string, options: GrepOptions = {}) {
    if (typeof pattern !== "string" || !pattern) {
      throw new TypeError("repo.grep(pattern) expects a non-empty string");
    }
    const regex = options.regex ?? false;
    const ignoreCase = options.ignoreCase ?? false;
    const max = options.max ?? 200;
    if (regex) new RegExp(pattern); // a bad pattern fails here, not on every file
    const literal = ignoreCase ? null : regex ? regexLiteral(pattern) : pattern;
    const selector = {
      include: options.glob ?? "**/*",
      exclude: exclude(options.exclude),
      ...(literal ? { containing: literal } : {}),
    };
    const captures = { pattern, regex, ignoreCase };
    const result = (await step(
      `repo.grep ${pattern}`,
      forEachFile(
        selector,
        builtin(CALLBACKS.grep, captures, (file) => grepFile(file, captures)),
      ),
    )) as StepResult;
    const all = ((result.outputs ?? []) as Row[][]).flat().sort(byPlace);
    return withExtras(all.slice(0, max), { total: all.length, truncated: all.length > max });
  }

  async function lookup(mode: "def" | "refs" | "callers", query: string, options: LookupOptions) {
    if (typeof query !== "string") throw new TypeError(`repo.${mode}(query) expects a string`);
    const loc = query.match(/^(.+?\.[A-Za-z0-9]+):(\d+)(?::(\d+|[A-Za-z_$][\w$]*))?$/);
    const max = options.max ?? 1000;
    const name = loc ? null : query.trim();
    if (name !== null && !/^[A-Za-z_$][\w$]*$/.test(name)) {
      throw new Error(
        `repo.${mode}: give a plain identifier ("fetchUser") or "path/file.ts:LINE[:COL or :NAME]", not ${JSON.stringify(query)}`,
      );
    }
    const isLoc = Boolean(loc);
    const path = loc ? (loc[1] as string) : "";
    const line = loc ? Number(loc[2]) : 0;
    const col = loc && loc[3] && /^\d+$/.test(loc[3]) ? Number(loc[3]) : null;
    const want = loc ? (loc[3] && !/^\d+$/.test(loc[3]) ? loc[3] : "") : (name as string);
    const excluded = exclude(options.exclude);
    const globText = JSON.stringify(options.glob ?? "");
    const runPy = isLoc ? isPython(path) : !options.glob || /py/.test(globText);
    const runJs = isLoc ? !isPython(path) : !options.glob || /[jt]s/.test(globText);
    const selector = (glob: string) =>
      isLoc
        ? { include: path }
        : { include: options.glob ?? glob, exclude: excluded, containing: want };
    const base = { mode, isLoc, path, line, col, want };
    const outputs: Row[] = [];
    const failures: { path?: string; error?: string }[] = [];
    const collect = (r: StepResult) => {
      outputs.push(...((r.outputs ?? []) as Row[][]).flat());
      failures.push(...(r.failures ?? []));
    };
    if (mode === "def" && !isLoc) {
      // Declarations by name are syntax only: no semantic provider to start.
      const captures = { ...base, lang: null };
      collect(
        (await step(
          `repo.def ${query}`,
          forEachFile(
            selector(CODE_GLOB),
            builtin(CALLBACKS.declarations, captures, (file) => lookupFile(file, null, captures)),
          ),
        )) as StepResult,
      );
    } else {
      // One step per language: a step has one semantic provider.
      if (runPy) {
        const captures = { ...base, lang: "python" as const };
        collect(
          (await step(
            `repo.${mode} ${query} (python)`,
            forEachFile(
              selector(PY_GLOB),
              builtin(CALLBACKS.lookupPython, captures, (file) =>
                lookupFile(file, symbols("python"), captures),
              ),
            ),
          )) as StepResult,
        );
      }
      if (runJs) {
        const captures = { ...base, lang: "typescript" as const };
        collect(
          (await step(
            `repo.${mode} ${query} (js/ts)`,
            forEachFile(
              selector(JS_GLOB),
              builtin(CALLBACKS.lookupTypescript, captures, (file) =>
                lookupFile(file, symbols("typescript"), captures),
              ),
            ),
          )) as StepResult,
        );
      }
    }

    const groups = outputs;
    const notes: string[] = [];
    if (failures.length) {
      notes.push(
        `${failures.length} file(s) failed to analyze, first: ${failures[0]?.path ?? ""} ${String(failures[0]?.error ?? "").slice(0, 160)}`,
      );
    }
    if (isLoc && !groups.length) {
      throw new Error(`repo.${mode}: no such file ${path} (paths are relative to the target)`);
    }
    if (groups[0]?.error) throw new Error(`repo.${mode}: ${groups[0].error}`);
    const meta = {
      query,
      by: isLoc ? "location" : "name",
      declarations: [] as Row[],
      total: 0,
      scope: "",
      notes,
    };
    let rows: Row[] = [];
    if (mode === "def") {
      if (isLoc) {
        const g = groups[0] as Row;
        meta.declarations = [g.at];
        rows = [...g.defs];
        if (!rows.length) {
          meta.scope = "none";
          notes.push(
            `no definition found for '${g.at.name}': a builtin, an external package, or a dynamic attribute the checker can't resolve`,
          );
        } else if (rows.every((d) => d.kind === "import-binding")) {
          meta.scope = "single-file";
          notes.push(
            `stops at the import: the module '${g.at.name}' comes from does not resolve inside the target (an installed package, or a path the resolver doesn't know)`,
          );
        } else {
          meta.scope = rows.some((d) => d.path !== g.at.path) ? "cross-file" : "same file";
        }
      } else {
        rows = groups.map((g) => ({ ...g.decl }));
        meta.declarations = rows;
        meta.scope = "declarations by name (syntax)";
      }
    } else {
      const seen = new Set<string>();
      for (const g of groups) {
        meta.declarations.push(g.decl);
        for (const row of g.refs as Row[]) {
          const key = `${row.path}:${row.line}:${row.col}`;
          if (seen.has(key)) continue;
          seen.add(key);
          rows.push(
            groups.length > 1 ? { ...row, of: `${g.decl.path}:${g.decl.line}` } : { ...row },
          );
        }
      }
      // Declarations found but no semantic reference (TS class members used
      // as this.x, Python attributes): whole-word text matches, labelled so.
      if (groups.length && !isLoc && !rows.some((row) => row.kind !== "definition")) {
        const captures = { word: want };
        const t = (await step(
          `repo.${mode} ${query} (text)`,
          forEachFile(
            { include: options.glob ?? CODE_GLOB, exclude: excluded, containing: want },
            builtin(CALLBACKS.words, captures, (file) => wordsFile(file, captures)),
          ),
        )) as StepResult;
        const declKeys = new Set(meta.declarations.map((d) => `${d.path}:${d.line}`));
        const textRows = ((t.outputs ?? []) as Row[][])
          .flat()
          .filter((row) => !declKeys.has(`${row.path}:${row.line}`));
        if (textRows.length) {
          rows = [...rows, ...textRows];
          notes.push(
            "semantic analysis found no references for this declaration (members used as this.x / obj.x and dynamic access are not resolved yet), so these are whole-word text matches",
          );
        }
      }
      const refCount = rows.filter((row) => row.kind !== "definition").length;
      if (mode === "callers") {
        rows = rows.filter(
          (row) => row.kind === "call" || row.kind === "jsx" || row.kind === "text-call",
        );
      }
      const files = new Set(rows.map((row) => row.path));
      const textOnly =
        rows.length > 0 &&
        rows.every((row) => row.kind === "definition" || row.kind.startsWith("text"));
      meta.scope = !rows.length
        ? "none found"
        : textOnly
          ? "text matches (semantic found none)"
          : files.size > 1
            ? "cross-file (semantic)"
            : "semantic, all results in one file";
      if (mode === "callers" && !rows.length && refCount) {
        notes.push(
          `no call sites, but ${refCount} other reference(s), e.g. passed as a value or imported: repo.refs lists them`,
        );
      }
      if (!groups.length) {
        notes.push(
          `no declaration of '${query}' in JS/TS/Python files; repo.grep finds text matches`,
        );
        meta.scope = "none";
      }
    }
    meta.total = rows.length;
    rows.sort(byPlace);
    return withExtras(rows.slice(0, max), { meta });
  }

  async function outline(path: string) {
    if (typeof path !== "string" || !path) {
      throw new TypeError("repo.outline(path) expects a path relative to the target");
    }
    const captures = { path };
    const r = (await step(
      `repo.outline ${path}`,
      forEachFile(
        { include: path },
        builtin(CALLBACKS.outline, captures, (file) => outlineFile(file, captures)),
      ),
    )) as StepResult;
    if (r.failures?.length) throw new Error(`repo.outline: ${r.failures[0]?.error ?? "failed"}`);
    const rows = (r.outputs ?? [])[0] as Row[] | undefined;
    if (!rows)
      throw new Error(`repo.outline: no such file ${path} (paths are relative to the target)`);
    return rows;
  }

  return Object.freeze({
    /** Where a name is declared, by name (syntax) or at "file:line[:col]" (semantic). */
    def: (query: string, options: LookupOptions = {}) => lookup("def", query, options),
    /** Every reference to a symbol across files (semantic). */
    refs: (query: string, options: LookupOptions = {}) => lookup("refs", query, options),
    /** References in call position, with the calling function. */
    callers: (query: string, options: LookupOptions = {}) => lookup("callers", query, options),
    /** The declarations of one file, classes with their members. */
    outline,
    /** Matching lines across files: plain text by default. */
    grep,
  });
}
