// Everyday coding helpers for `execute`, written on the public workflow APIs.
// Each call is one durable step, so it shows up in the run's events and diff.
// Prototype: the proposal is to ship these (or their equivalents) in
// `codemod/files`, so code written against them also runs in a real workflow.ts.
//
// The server prepends three constants to the generated workflow (see compose.mjs):
//   __REPO_EXCLUDE: globs of the target's git-ignored paths (2.1's explicit globs and
//                   files.list() do not apply .gitignore, so node_modules etc. would be walked)
//   __REPO_DRY:     whether this run is a dry run
//   __REPO_GIT:     `git status`/`git diff` of the target taken just before a dry run, or null
import { createFile, deleteFile, files, moveFile } from "codemod/files";
import { commitChanges, forEachFile, shell, step } from "codemod/workflow";
import { astGrep as astGrepRules, parse } from "codemod/ast-grep";
import { symbols } from "codemod/semantic";

declare const __REPO_EXCLUDE: string[];
declare const __REPO_DRY: boolean;
declare const __REPO_GIT: { status: string; diff: string; truncated: boolean } | null;

type Globs = string | string[];

// A server started before these constants existed re-reads this file on every call but does
// not define them: fall back instead of failing.
const REPO_EXCLUDE: string[] = typeof __REPO_EXCLUDE === "undefined" ? ["**/node_modules/**", ".git/**"] : __REPO_EXCLUDE;
const REPO_DRY: boolean = typeof __REPO_DRY === "undefined" ? false : __REPO_DRY;
const REPO_GIT = typeof __REPO_GIT === "undefined" ? null : __REPO_GIT;

function withExclude(extra?: Globs): string[] {
  const own = extra === undefined ? [] : Array.isArray(extra) ? extra : [extra];
  return [...REPO_EXCLUDE, ...own];
}

export interface ReadOptions {
  /** 1-based first line. */
  offset?: number;
  /** Number of lines. */
  limit?: number;
  /** Prefix each line with its number (default true when a range is given). */
  numbered?: boolean;
}

/** Read a file, or a range of its lines. Sees edits made earlier in the run. */
export function read(path: string, options: ReadOptions = {}) {
  const offset = options.offset ?? 1;
  const limit = options.limit ?? 0;
  const numbered = options.numbered ?? (options.offset !== undefined || options.limit !== undefined);
  return step(`read ${path}`, () => {
    const text = files.read(path);
    if (!numbered && offset === 1 && !limit) return text;
    const lines = text.split("\n");
    const end = limit ? offset - 1 + limit : lines.length;
    return lines
      .slice(offset - 1, end)
      .map((line, i) => (numbered ? `${offset + i}: ${line}` : line))
      .join("\n");
  });
}

/**
 * Text files matching a glob, relative to the target, sorted. Git-ignored paths
 * (node_modules, build output) are left out, and so are binary files.
 */
export async function list(glob: Globs = "**/*", options: { exclude?: Globs } = {}) {
  const r = await step(
    `list ${glob}`,
    forEachFile({ include: glob, exclude: withExclude(options.exclude) }, (file) => file.path),
  );
  return r.outputs as string[];
}

export function exists(path: string) {
  return step(`exists ${path}`, () => files.exists(path));
}

export interface GrepOptions {
  /** Files to search (default every text file that git does not ignore). */
  glob?: Globs;
  exclude?: Globs;
  /** Treat `pattern` as a regular expression (default: plain text). */
  regex?: boolean;
  ignoreCase?: boolean;
  /** Stop after this many matching lines (default 200). */
  max?: number;
}

export interface GrepMatch {
  path: string;
  line: number;
  text: string;
}

/**
 * A literal run every match of `pattern` (a regular expression) must contain, so the walk can
 * skip files without it (forEachFile's `containing`). Null when there is no safe one.
 */
function regexLiteral(pattern: string): string | null {
  if (/[|()[\]]/.test(pattern)) return null;
  let best = "";
  let run = "";
  for (let i = 0; i < pattern.length; i++) {
    const c = pattern[i];
    if (c === "\\") {
      if (run.length > best.length) best = run;
      run = "";
      i++;
      continue;
    }
    if (/[A-Za-z0-9_ \-:=.,;'"<>\/]/.test(c) && c !== ".") {
      run += c;
      continue;
    }
    // a quantifier makes the last char optional
    if (c === "?" || c === "*" || c === "{") run = run.slice(0, -1);
    if (run.length > best.length) best = run;
    run = "";
  }
  if (run.length > best.length) best = run;
  return best.length >= 3 ? best : null;
}

/**
 * Text search across files: matching lines as `{ path, line, text }`, an array
 * (also readable as `.matches`). A thin wrapper over
 * `step(forEachFile({ include, exclude, containing }, (file) => ...))`, skipping
 * git-ignored and binary files. Default: plain text, case-sensitive, at most 200 lines.
 */
export async function grep(pattern: string, options: GrepOptions = {}) {
  const include = options.glob ?? "**/*";
  const exclude = withExclude(options.exclude);
  const regex = options.regex ?? false;
  const flags = options.ignoreCase ? "i" : "";
  const max = options.max ?? 200;
  const literal = options.ignoreCase ? null : regex ? regexLiteral(pattern) : pattern;
  const result = await step(
    `grep ${pattern}`,
    forEachFile(literal ? { include, exclude, containing: literal } : { include, exclude }, (file) => {
      const re = regex ? new RegExp(pattern, flags) : null;
      const needle = options.ignoreCase ? pattern.toLowerCase() : pattern;
      const hits: { path: string; line: number; text: string }[] = [];
      const lines = file.text.split("\n");
      for (let i = 0; i < lines.length; i++) {
        const line = lines[i];
        const hit = re ? re.test(line) : (options.ignoreCase ? line.toLowerCase() : line).includes(needle);
        if (hit) hits.push({ path: file.path, line: i + 1, text: line.trim().slice(0, 200) });
      }
      return hits.length ? hits : undefined;
    }),
  );
  const flat = (result.outputs as GrepMatch[][]).flat();
  flat.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : a.line - b.line));
  const out = flat.slice(0, max) as GrepMatch[] & { matches?: GrepMatch[]; total?: number; truncated?: number };
  Object.defineProperty(out, "matches", { value: out, enumerable: false });
  Object.defineProperty(out, "total", { value: flat.length, enumerable: false });
  if (flat.length > max) {
    Object.defineProperty(out, "truncated", { value: flat.length, enumerable: false });
    console.log(`[codemod-mcp] notice repo.grep(${JSON.stringify(pattern)}): ${max} of ${flat.length} matching lines returned; pass { max } or a narrower glob`);
  }
  return out;
}

// ---------------------------------------------------------------------------------------------
// Symbol lookups: repo.def / repo.refs / repo.callers / repo.outline.
// Thin wrappers over forEachFile + parse + semantic.symbols, by name or by "file:line[:col]".
// JavaScript/TypeScript (symbols("typescript")) and Python (symbols("python")).

const CODE_GLOB = "**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs,py,pyi}";

function isPython(path: string) {
  return /\.pyi?$/.test(path);
}


function sameNode(a: any, b: any) {
  if (!a || !b) return false;
  const ra = a.range();
  const rb = b.range();
  return ra.start.index === rb.start.index && ra.end.index === rb.end.index;
}

const JS_FUNCS = ["function_declaration", "generator_function_declaration", "arrow_function", "function_expression", "method_definition"];

/** Name nodes of the declarations of `name` in this file. */
function declNamesIn(root: any, name: string, path: string) {
  const re = `^${name.replace(/[$]/g, "\\$")}$`;
  let rule: any;
  if (isPython(path)) {
    rule = {
      any: [
        { kind: "function_definition", has: { field: "name", regex: re } },
        { kind: "class_definition", has: { field: "name", regex: re } },
        {
          kind: "assignment",
          has: { field: "left", kind: "identifier", regex: re },
          not: { inside: { kind: "function_definition", stopBy: "end" } },
        },
      ],
    };
  } else {
    const kinds = [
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
    rule = {
      any: [
        ...kinds.map((kind) => ({ kind, has: { field: "name", regex: re } })),
        {
          kind: "variable_declarator",
          has: { field: "name", regex: re },
          not: { inside: { any: JS_FUNCS.map((kind) => ({ kind })), stopBy: "end" } },
        },
      ],
    };
  }
  return root.findAll({ rule } as never).map((node: any) => ({
    decl: node,
    name: node.kind() === "assignment" ? node.field("left") : node.field("name"),
  }));
}

/** The identifier at a line (and column, or with a given name) of a file. */
function nodeAt(root: any, path: string, line: number, col: number | null, name: string | null, mode: string) {
  const kinds = isPython(path) ? ["identifier"] : ["identifier", "property_identifier", "type_identifier", "shorthand_property_identifier", "shorthand_property_identifier_pattern"];
  const ids = root
    .findAll({ rule: { any: kinds.map((kind) => ({ kind })) } } as never)
    .filter((n: any) => n.range().start.line + 1 === line);
  if (!ids.length) return null;
  if (col !== null) {
    const hit = ids.find((n: any) => n.range().start.column + 1 <= col && col <= n.range().end.column);
    if (hit) return hit;
  }
  if (name) return ids.find((n: any) => n.text() === name) ?? null;
  // not the module path of an import (`from a.b import X`, `import X from "m"`)
  const named = ids.filter((n: any) => {
    const p = n.parent();
    const g = p?.parent();
    return !(p && g && g.kind() === "import_from_statement" && sameNode(g.field("module_name"), p));
  });
  if (named.length && named.length < ids.length) ids.splice(0, ids.length, ...named);
  const isDeclared = (n: any) => {
    const p = n.parent();
    return p && /definition|declaration|declarator/.test(p.kind()) && sameNode(p.field("name"), n);
  };
  // definition: the name being used (a callee first), not the one being declared on that line
  if (mode === "def") {
    const callee = ids.find((n: any) => {
      const p = n.parent();
      return p && /^(call_expression|call|new_expression)$/.test(p.kind()) && sameNode(p.field("function") ?? p.field("constructor"), n);
    });
    return callee ?? ids.find((n: any) => !isDeclared(n)) ?? ids[0];
  }
  // references/callers: a declaration's name on that line first
  return ids.find(isDeclared) ?? ids[0];
}

/** What a reference is: definition, import, export, call, jsx, type or ref. */
function refKind(node: any, declName: any) {
  if (declName && sameNode(node, declName)) return "definition";
  const k = node.kind();
  if (/import/.test(k) || k === "dotted_name" && /import/.test(node.parent()?.kind() ?? "")) return "import";
  if (/export/.test(k)) return "export";
  const p = node.parent();
  if (!p) return "ref";
  const pk = p.kind();
  if (/import/.test(pk)) return "import";
  if (/export/.test(pk)) return "export";
  if ((pk === "call_expression" || pk === "call" || pk === "new_expression") && (sameNode(p.field("function"), node) || sameNode(p.field("constructor"), node))) return "call";
  if ((pk === "member_expression" && sameNode(p.field("property"), node)) || (pk === "attribute" && sameNode(p.field("attribute"), node))) {
    const g = p.parent();
    if (g && (g.kind() === "call_expression" || g.kind() === "call") && sameNode(g.field("function"), p)) return "call";
  }
  if (/^jsx_(opening|self_closing)_element$/.test(pk)) return "jsx";
  if (pk === "extends_clause" || pk === "class_heritage" || (pk === "argument_list" && p.parent()?.kind() === "class_definition")) return "extends";
  if (/type/.test(pk) || k === "type_identifier") return "type";
  if (/decorator/.test(pk)) return "decorator";
  return "ref";
}

/** The function (or method, as Class.method) a node is in, or "<module>". */
function enclosingName(node: any) {
  for (const a of node.ancestors()) {
    const k = a.kind();
    let n: any = null;
    if (k === "function_declaration" || k === "generator_function_declaration" || k === "method_definition" || k === "function_definition") n = a.field("name");
    else if ((k === "arrow_function" || k === "function_expression" || k === "function") && a.parent()?.kind() === "variable_declarator") n = a.parent().field("name");
    if (!n) continue;
    const cls = a.ancestors().find((c: any) => /^class_(declaration|definition)$|^abstract_class_declaration$/.test(c.kind()));
    return cls?.field("name") ? `${cls.field("name").text()}.${n.text()}` : n.text();
  }
  return "<module>";
}

/** One result row for a node: relative path, 1-based line/col, the line's text. */
function rowFor(node: any, base: string, lines: Map<string, string[]>) {
  const abs = node.getRoot().filename();
  let text = lines.get(abs);
  if (!text) {
    text = node.getRoot().root().text().split("\n");
    lines.set(abs, text);
  }
  const r = node.range();
  return {
    path: abs.startsWith(base) ? abs.slice(base.length) : abs,
    line: r.start.line + 1,
    col: r.start.column + 1,
    text: (text[r.start.line] ?? "").trim().slice(0, 200),
  };
}

/** Rows for the references of a name node, with `import { x as y }` reported at `x`. */
function refRows(sym: any, nameNode: any, base: string, lines: Map<string, string[]>, declName: any) {
  const out: any[] = [];
  const push = (node: any, at: any, alias: string | null, via: string | null) => {
    const row: any = { ...rowFor(at, base, lines), kind: refKind(node, declName) };
    if (alias) row.alias = alias;
    if (via) row.via = via;
    if (row.kind === "call" || row.kind === "jsx") row.caller = enclosingName(node);
    out.push(row);
  };
  for (const { node } of sym.references.get(nameNode) ?? []) {
    let at = node;
    let alias: string | null = null;
    let aliasNode: any = null;
    const k = node.kind();
    // `import { x as y }` / `export { x as y }` / Python `from m import x as y`: the edge is
    // the whole specifier; point at the imported name and say what it is bound to.
    if (k === "import_specifier" || k === "export_specifier" || k === "aliased_import") {
      at = node.field("name") ?? node;
      aliasNode = node.field("alias");
    } else if (node.parent()?.kind() === "aliased_import") {
      aliasNode = node.parent().field("alias");
    } else if (k === "import_clause") {
      at = node.children().find((c: any) => c.kind() === "identifier") ?? node;
    }
    alias = aliasNode?.text() ?? null;
    push(node, at, alias, null);
    // Python: references stop at `from m import x as y` (the uses of `y` are not edges of `x`),
    // so follow the alias's own references in the importing file.
    if (aliasNode && /\.pyi?$/.test(String(node.getRoot().filename()))) {
      for (const { node: use } of sym.references.get(aliasNode) ?? []) {
        if (sameNode(use, aliasNode)) continue;
        push(use, use, null, `alias ${alias}`);
      }
    }
  }
  return out;
}

export interface LookupOptions {
  /** Files to look in for a name's declarations (default every JS/TS/Python file). */
  glob?: Globs;
  exclude?: Globs;
  /** Most rows to return (default 1000). */
  max?: number;
}

interface LookupMeta {
  query: string;
  by: "name" | "location";
  declarations: { path: string; line: number; text: string }[];
  total: number;
  scope: string;
  notes: string[];
}

/** The lookup for one file (called from the per-language forEachFile callbacks below). */
function lookupFile(file: any, sym: any, mode: string, isLoc: boolean, path: string, line: number, col: number | null, want: string) {
  if (isLoc && file.path !== path) return;
  const root = parse(file).root();
  const abs = (root as any).getRoot().filename() as string;
  const prefix = abs.endsWith(file.path) ? abs.slice(0, abs.length - file.path.length) : "";
  const lines = new Map<string, string[]>();
  const groups: any[] = [];
  if (isLoc) {
    const at = nodeAt(root, file.path, line, col, want || null, mode);
    if (!at) return [{ error: `no identifier${want ? ` '${want}'` : ""} on ${file.path}:${line}` }];
    const defs = sym.definition.get(at) ?? [];
    if (mode === "def") {
      return [{
        at: { ...rowFor(at, prefix, lines), name: at.text() },
        defs: defs.map((d: any) => ({
          ...rowFor(d.nameNode ?? d.node, prefix, lines),
          kind: d.kind === "local" ? "same-file" : d.kind === "external" ? "other-file" : "import-binding",
          exportName: d.exportName ?? null,
        })),
      }];
    }
    const declName = defs[0]?.nameNode ?? null;
    groups.push({ decl: { ...rowFor(at, prefix, lines), name: at.text() }, refs: refRows(sym, at, prefix, lines, declName) });
    return groups;
  }
  for (const { decl, name: nameNode } of declNamesIn(root, want, file.path)) {
    if (!nameNode) continue;
    const d = { ...rowFor(nameNode, prefix, lines), kind: decl.kind(), text: decl.text().split("\n")[0].trim().slice(0, 200) };
    groups.push(mode === "def" ? { decl: d } : { decl: d, refs: refRows(sym, nameNode, prefix, lines, nameNode) });
  }
  return groups.length ? groups : undefined;
}

const PY_GLOB = "**/*.{py,pyi}";
const JS_GLOB = "**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}";

/**
 * A lookup by name (every file with the text) or at "file:line[:col|:name]". One forEachFile
 * step per language: a step runs one semantic provider, chosen by the literal language in its
 * callback.
 */
async function lookup(mode: "def" | "refs" | "callers", query: string, options: LookupOptions) {
  const loc = query.match(/^(.+?\.[A-Za-z0-9]+):(\d+)(?::(\d+|[A-Za-z_$][\w$]*))?$/);
  const max = options.max ?? 1000;
  const name = loc ? null : query.trim();
  if (name !== null && !/^[A-Za-z_$][\w$]*$/.test(name)) {
    throw new Error(`repo.${mode}: give a plain identifier ("fetchUser") or "path/file.ts:LINE[:COL or :NAME]", not ${JSON.stringify(query)}`);
  }
  // Callbacks capture plain values only.
  const isLoc = Boolean(loc);
  const path = loc ? loc[1] : "";
  const line = loc ? Number(loc[2]) : 0;
  const col = loc && loc[3] && /^\d+$/.test(loc[3]) ? Number(loc[3]) : null;
  const want = loc ? (loc[3] && !/^\d+$/.test(loc[3]) ? loc[3] : "") : (name as string);
  const exclude = withExclude(options.exclude);
  const pyFirst = isLoc ? /\.pyi?$/.test(path) : true;
  const runPy = isLoc ? pyFirst : !options.glob || /py/.test(JSON.stringify(options.glob));
  const runJs = isLoc ? !pyFirst : !options.glob || /[jt]s/.test(JSON.stringify(options.glob));
  const sel = (glob: string) => (isLoc ? { include: path } : { include: options.glob ?? glob, exclude, containing: want });
  const outputs: any[] = [];
  const failures: any[] = [];
  if (mode === "def" && !isLoc) {
    // Declarations by name are syntax only: no semantic provider to start (much faster).
    const r = await step(
      `def ${query}`,
      forEachFile(sel(CODE_GLOB) as never, (file) => lookupFile(file, null, mode, isLoc, path, line, col, want)),
    );
    outputs.push(...(r.outputs as any[]));
    failures.push(...((r.failures as any[]) ?? []));
  }
  if (runPy && !(mode === "def" && !isLoc)) {
    const r = await step(
      `${mode} ${query} (python)`,
      forEachFile(sel(PY_GLOB) as never, (file) => (/\.pyi?$/.test(file.path) ? lookupFile(file, symbols("python"), mode, isLoc, path, line, col, want) : undefined)),
    );
    outputs.push(...(r.outputs as any[]));
    failures.push(...((r.failures as any[]) ?? []));
  }
  if (runJs && !(mode === "def" && !isLoc)) {
    const r = await step(
      `${mode} ${query} (js/ts)`,
      forEachFile(sel(JS_GLOB) as never, (file) => (/\.pyi?$/.test(file.path) ? undefined : lookupFile(file, symbols("typescript"), mode, isLoc, path, line, col, want))),
    );
    outputs.push(...(r.outputs as any[]));
    failures.push(...((r.failures as any[]) ?? []));
  }
  const r = { outputs, failures };
  const groups = (r.outputs as any[][]).flat();
  const notes: string[] = [];
  if (failures.length) notes.push(`${failures.length} file(s) failed to analyze, first: ${failures[0].path ?? ""} ${String(failures[0].error ?? "").slice(0, 160)}`);
  if (loc && !groups.length) throw new Error(`repo.${mode}: no such file ${path} (paths are relative to the target)`);
  if (groups[0]?.error) throw new Error(`repo.${mode}: ${groups[0].error}`);
  const meta: LookupMeta = { query, by: loc ? "location" : "name", declarations: [], total: 0, scope: "", notes };
  let rows: any[] = [];
  if (mode === "def") {
    if (loc) {
      const g = groups[0];
      meta.declarations = [g.at];
      rows = [...g.defs];
      if (!rows.length) {
        meta.scope = "none";
        notes.push(`no definition found for '${g.at.name}': a builtin, an external package, or a dynamic attribute the checker can't resolve`);
      } else if (rows.every((d: any) => d.kind === "import-binding")) {
        meta.scope = "single-file";
        notes.push(`stops at the import: the module '${g.at.name}' comes from does not resolve inside the target (an installed package, or a path the resolver doesn't know), so this answer is single-file`);
      } else meta.scope = rows.some((d: any) => d.path !== g.at.path) ? "cross-file" : "same file";
    } else {
      rows = groups.map((g) => ({ ...g.decl }));
      meta.scope = "declarations by name (syntax, every JS/TS/Python file)";
    }
  } else {
    const seen = new Set<string>();
    for (const g of groups) {
      meta.declarations.push(g.decl);
      for (const row of g.refs) {
        const key = `${row.path}:${row.line}:${row.col}`;
        if (seen.has(key)) continue;
        seen.add(key);
        rows.push(groups.length > 1 ? { ...row, of: `${g.decl.path}:${g.decl.line}` } : { ...row });
      }
    }
    // Declarations found, but no semantic reference (TS class members used as `this.x`, Python
    // attributes): fall back to whole-word text matches, labelled as such.
    if (groups.length && !rows.some((row) => row.kind !== "definition") && !isLoc) {
      const word = want;
      const t = await step(
        `${mode} ${query} (text fallback)`,
        forEachFile({ include: options.glob ?? CODE_GLOB, exclude, containing: word } as never, (file) => {
          const re = new RegExp(`(^|[^\\w$])${word.replace(/[$]/g, "\\$")}(?![\\w$])`);
          const out: any[] = [];
          file.text.split("\n").forEach((l: string, i: number) => {
            if (!re.test(l)) return;
            const call = new RegExp(`${word.replace(/[$]/g, "\\$")}\\s*\\(`).test(l);
            out.push({ path: file.path, line: i + 1, col: l.search(re) + 2, text: l.trim().slice(0, 200), kind: call ? "text-call" : "text" });
          });
          return out.length ? out : undefined;
        }),
      );
      const declKeys = new Set(meta.declarations.map((d: any) => `${d.path}:${d.line}`));
      const textRows = (t.outputs as any[][]).flat().filter((row) => !declKeys.has(`${row.path}:${row.line}`));
      if (textRows.length) {
        rows = [...rows, ...textRows.map((row) => ({ ...row }))];
        notes.push(`semantic analysis found no references for this declaration (members used as this.x / obj.x and dynamic access are not resolved yet), so these are whole-word text matches: check each`);
      }
    }
    const refCount = rows.filter((row) => row.kind !== "definition").length;
    if (mode === "callers") rows = rows.filter((row) => row.kind === "call" || row.kind === "jsx" || row.kind === "text-call");
    const files = new Set(rows.map((row) => row.path));
    const textOnly = rows.length > 0 && rows.every((row) => row.kind === "definition" || row.kind.startsWith("text"));
    meta.scope = !rows.length ? "none found" : textOnly ? "text matches (semantic found none)" : files.size > 1 ? "cross-file (semantic)" : "semantic, all results in one file";
    if (mode === "callers" && !rows.length && refCount) {
      notes.push(`no call sites, but ${refCount} other reference(s), e.g. passed as a value (onClick={this.f}, callbacks) or imported: use refs/references to see them`);
    }
    if (!groups.length) {
      notes.push(`no declaration of '${query}' in JS/TS/Python files of the target; try repo.grep(${JSON.stringify(query)}) for text matches`);
      meta.scope = "none";
    } else if (files.size === 1 && rows.length > 1) {
      notes.push(`every ${mode === "callers" ? "call" : "reference"} found is in ${[...files][0]}; uses through dynamic access (getattr, obj[name], untyped receivers) are not found`);
    }
    if (mode === "callers") notes.push("callers = references in call position (f(), obj.f(), new F(), <F />); method calls on receivers the checker can't type are missed");
  }
  meta.total = rows.length;
  rows.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : a.line - b.line || a.col - b.col));
  const out = rows.slice(0, max) as any[] & { meta?: LookupMeta };
  Object.defineProperty(out, "meta", { value: meta, enumerable: false });
  for (const n of notes) console.log(`[codemod-mcp] notice repo.${mode}(${JSON.stringify(query)}): ${n}`);
  return out;
}

/**
 * Where a name is declared (function, class, method, variable, interface, type, enum) in
 * JS/TS and Python files, by name: `await repo.def("fetchUser")`. At a use,
 * `await repo.def("src/app.ts:12")` (or "file:line:col") follows imports to the declaration
 * (semantic). Rows `{ path, line, col, kind, text }`; the array's `.meta` has notes.
 */
export async function def(query: string, options: LookupOptions = {}) {
  return lookup("def", query, options);
}

/** Old name of `repo.def(name)`. */
export async function defs(name: string, options: LookupOptions = {}) {
  return lookup("def", name, options);
}

/**
 * Every reference to a symbol across files (semantic: follows imports, aliases, re-exports and
 * barrels; skips unrelated same-name locals): `await repo.refs("fetchUser")` or
 * `await repo.refs("src/api.ts:3")`. Rows `{ path, line, col, kind, text, alias?, caller? }`,
 * kind: definition | import | export | call | jsx | type | decorator | ref.
 * A wrapper over forEachFile + `symbols(lang).references`.
 */
export async function refs(query: string, options: LookupOptions = {}) {
  return lookup("refs", query, options);
}

/**
 * Call sites of a function or class (references in call position), with the calling
 * function: `await repo.callers("fetchUser")`. Rows `{ path, line, caller, text }`.
 */
export async function callers(query: string, options: LookupOptions = {}) {
  return lookup("callers", query, options);
}

/** Declarations in one file (classes with their members), with lines: `await repo.outline("src/api.ts")`. */
export async function outline(path: string) {
  const r = await step(
    `outline ${path}`,
    forEachFile({ include: path }, (file) => {
      if (file.path !== path) return;
      const root = parse(file).root();
      const rows: any[] = [];
      const visit = (node: any, depth: number) => {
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
          if (/^(function|generator_function|class|abstract_class|interface|enum)_declaration$|^type_alias_declaration$|^method_definition$|^public_field_definition$|^(function|class)_definition$/.test(k)) {
            name = c.field("name")?.text() ?? null;
          } else if (k === "lexical_declaration" || k === "variable_declaration") {
            name = c.children().filter((d: any) => d.kind() === "variable_declarator").map((d: any) => d.field("name")?.text()).join(", ") || null;
          } else if (k === "expression_statement" && c.child(0)?.kind() === "assignment" && depth === 0) {
            name = c.child(0).field("left")?.text() ?? null;
            k = "assignment";
          }
          if (name) rows.push({ line: c.range().start.line + 1, depth, kind: k, name, text: c.text().split("\n")[0].trim().slice(0, 160) });
          if (/class/.test(k)) {
            const body = c.field("body");
            if (body) visit(body, depth + 1);
          }
        }
      };
      visit(root, 0);
      return rows;
    }),
  );
  const out = (r.outputs as any[][])[0];
  if (!out) throw new Error(`repo.outline: no such file ${path} (paths are relative to the target)`);
  return out;
}

export interface AstSearchOptions {
  /**
   * ast-grep language: "typescript" for .ts, "tsx" for .tsx, "javascript" for .js/.jsx,
   * "python", ... Default: typescript, tsx and javascript, each on its own files.
   * A pattern run with the wrong grammar matches nothing: TypeScript annotations
   * do not parse as JavaScript.
   */
  language?: string;
  glob?: Globs;
  exclude?: Globs;
}

/**
 * ast-grep pattern search (e.g. `useState($A)`): matches with paths, lines and text.
 * The pattern must be a complete node: `function f($$$) { $$$ }`, not `function f($$$) $BODY`.
 * To find where a name is declared, `repo.def(name)` is simpler.
 */
export async function astSearch(pattern: string, options: AstSearchOptions = {}) {
  const languages = options.language ? [options.language] : ["typescript", "tsx", "javascript"];
  const rules = languages.map((language) => ({ id: `search-${language}`, language, rule: { pattern } }));
  const selector = options.glob
    ? { include: options.glob, exclude: withExclude(options.exclude) }
    : { exclude: withExclude(options.exclude) };
  const result = (await step(
    `ast-grep ${pattern}`,
    forEachFile(selector as never, astGrepRules(rules as never, { findings: true }) as never),
  )) as { matches: number; findings?: { records: { path: string; range: { start: number; end: number } }[] } };
  // The tsx grammar also takes .ts files, so one node can match under two rules.
  const seen = new Set<string>();
  const records = (result.findings?.records ?? [])
    .map((r) => ({ path: r.path, start: r.range.start, end: r.range.end }))
    .filter((r) => {
      const key = `${r.path}:${r.start}:${r.end}`;
      return seen.has(key) ? false : (seen.add(key), true);
    });
  // Findings carry byte ranges; turn them into lines and text. (Byte offsets are treated as
  // character offsets here: exact for ASCII files.)
  const matches = await step(`ast-grep ${pattern}: lines`, () =>
    records.map((r) => {
      const text = files.read(r.path);
      const line = text.slice(0, r.start).split("\n").length;
      return { path: r.path, line, text: text.slice(r.start, r.end).slice(0, 300) };
    }),
  );
  if (!matches.length) {
    return {
      matches,
      total: 0,
      hint:
        "No match. Check the language (.ts needs typescript, .tsx needs tsx, .py needs python) and that the pattern is a complete node; repo.def(name) finds declarations by name.",
    };
  }
  return { matches, total: matches.length };
}

export interface EditOptions {
  /** Replace every occurrence (default: exactly one must exist). */
  replaceAll?: boolean;
}

/**
 * Exact string replacement in any file (code, config, docs). Like the agent's
 * built-in Edit: `oldText` must occur exactly once unless `replaceAll`.
 */
export function edit(path: string, oldText: string, newText: string, options: EditOptions = {}) {
  const replaceAll = options.replaceAll ?? false;
  return step(
    `edit ${path}`,
    forEachFile({ include: path }, (file) => {
      if (file.path !== path) return;
      const count = file.text.split(oldText).length - 1;
      if (count === 0) throw new Error(`edit ${path}: text not found`);
      if (count > 1 && !replaceAll) {
        throw new Error(`edit ${path}: text found ${count} times; pass { replaceAll: true } or more context`);
      }
      file.write(replaceAll ? file.text.split(oldText).join(newText) : file.text.replace(oldText, () => newText), {
        check: false,
      });
      return count;
    }),
  ).then((r) => {
    if (r.failures.length) throw new Error(r.failures[0].error);
    if (!r.outputs.length) throw new Error(`edit ${path}: no such file`);
    return { path, replaced: r.outputs[0] as number };
  });
}

/** Replace a file's whole contents, or create it. */
export function write(path: string, text: string) {
  return step(`write ${path}`, () => {
    if (!files.exists(path)) {
      commitChanges([createFile(path, text)]);
      return "created";
    }
    return null;
  }).then(async (created) => {
    if (created) return { path, created: true };
    const r = await step(
      `overwrite ${path}`,
      forEachFile({ include: path }, (file) => {
        if (file.path !== path) return;
        file.write(text, { check: false });
        return 1;
      }),
    );
    if (r.failures.length) throw new Error(r.failures[0].error);
    return { path, created: false };
  });
}

export function move(from: string, to: string) {
  return step(`move ${from} -> ${to}`, () => {
    commitChanges([moveFile(from, to)]);
    return { from, to };
  });
}

export function remove(path: string) {
  return step(`delete ${path}`, () => {
    commitChanges([deleteFile(path)]);
    return { deleted: path };
  });
}

export interface ShOptions {
  /** Directory to run in, relative to the target. */
  cwd?: string;
  /** Extra environment variables (PATH and HOME come from the server's environment). */
  env?: Record<string, string>;
  /** Fail the call when the command exits non-zero (default false: return the exit code). */
  check?: boolean;
  /** Stop the command after this long, e.g. "90s", "10m" (default "10m"). */
  timeout?: string;
  /** Keep this many characters from the end of stdout and of stderr (default 6000). */
  tail?: number;
}

function tailOf(text: string | undefined, n: number) {
  const t = text ?? "";
  return t.length > n ? { text: `… [${t.length - n} chars cut]\n${t.slice(-n)}`, cut: true } : { text: t, cut: false };
}

/**
 * Run a command in the target (the repo's tests, scripts, builds). Needs
 * `allow: ["shell"]`, and `apply: true` or `sandbox: true`: dry runs skip commands.
 * Returns { exitCode, stdout, stderr } with the end of long output kept.
 */
export async function sh(command: string, options: ShOptions = {}) {
  const n = options.tail ?? 6000;
  const r = await step(
    `$ ${command}`,
    shell(command, { allowFailure: !options.check, cwd: options.cwd, env: options.env }),
    { timeout: (options.timeout ?? "10m") as never },
  );
  if (r.skipped) return { skipped: true, exitCode: null, stdout: "", stderr: "", note: "dry run: commands do not run (use sandbox: true or apply: true)" };
  const out = tailOf(r.stdout, n);
  const err = tailOf(r.stderr, n);
  return { exitCode: r.exitCode, stdout: out.text, stderr: err.text, ...(out.cut || err.cut ? { truncated: true } : {}) };
}

const SAFE_PATH = /^[\w./@+-]+$/;

/** Read-only git, without the shell capability. */
export const git = {
  /**
   * `git status --porcelain=v1 --branch`. In a dry run: the repository as it is on disk
   * (this run's own changes are in the result's `diff`).
   */
  async status() {
    if (REPO_DRY) {
      return { output: REPO_GIT?.status ?? "", note: "on disk, before this run (dry run)" };
    }
    const r = await step("git status", shell("git status --porcelain=v1 --branch"));
    return { output: r.stdout ?? "" };
  },
  /** `git diff` (working tree against the index; `cached` for staged; `stat` for a summary). */
  async diff(options: { paths?: string[]; cached?: boolean; stat?: boolean } = {}) {
    if (REPO_DRY) {
      if (options.paths || options.cached || options.stat) {
        return { output: "", note: "in a dry run only the plain diff (taken before this run) is available" };
      }
      return { output: REPO_GIT?.diff ?? "", note: "on disk, before this run (dry run)", truncated: REPO_GIT?.truncated ?? false };
    }
    const paths = options.paths ?? [];
    for (const p of paths) if (!SAFE_PATH.test(p)) throw new Error(`git.diff: unsupported path ${p}`);
    const cmd = `git --no-pager diff --no-color --no-ext-diff${options.cached ? " --cached" : ""}${options.stat ? " --stat" : ""}${paths.length ? ` -- ${paths.join(" ")}` : ""}`;
    const r = await step("git diff", shell(cmd));
    const out = tailOf(r.stdout, 60000);
    return { output: out.text, ...(out.cut ? { truncated: true } : {}) };
  },
};
