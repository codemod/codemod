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
import { commitChanges, forEachFile, repo as runtimeRepo, shell, step } from "codemod/workflow";
import { astGrep as astGrepRules } from "codemod/ast-grep";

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

// ---------------------------------------------------------------------------------------------
// Lookups: repo.grep / repo.def / repo.refs / repo.callers / repo.outline.
// These are `repo` of codemod/workflow (crates/workflow/src/js/repo.ts); here they only add the
// target's git-ignored globs to `exclude`, the notices the server shows, and the extras
// (`.matches`, `.truncated`) the MCP's answers read.

type Rows = any[] & { meta?: LookupMeta; total?: number };

function notice(name: string, query: string, notes: string[]) {
  for (const n of notes) console.log(`[codemod-mcp] notice repo.${name}(${JSON.stringify(query)}): ${n}`);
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
 * Text search across files: matching lines as `{ path, line, text }`, an array
 * (also readable as `.matches`). Skips git-ignored and binary files.
 * Default: plain text, case-sensitive, at most 200 lines.
 */
export async function grep(pattern: string, options: GrepOptions = {}) {
  const max = options.max ?? 200;
  const rows = (await runtimeRepo.grep(pattern, { ...options, max, exclude: withExclude(options.exclude) })) as unknown as Rows;
  const total = rows.total ?? rows.length;
  const out = rows.slice() as GrepMatch[] & { matches?: GrepMatch[]; total?: number; truncated?: number };
  Object.defineProperty(out, "matches", { value: out, enumerable: false });
  Object.defineProperty(out, "total", { value: total, enumerable: false });
  if (total > max) {
    Object.defineProperty(out, "truncated", { value: total, enumerable: false });
    notice("grep", pattern, [`${max} of ${total} matching lines returned; pass { max } or a narrower glob`]);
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

async function lookup(mode: "def" | "refs" | "callers", query: string, options: LookupOptions) {
  const rows = (await runtimeRepo[mode](query, { ...options, exclude: withExclude(options.exclude) })) as unknown as Rows;
  const meta = rows.meta;
  if (meta && mode !== "def") {
    const files = new Set(rows.map((row) => row.path));
    if (meta.declarations.length && files.size === 1 && rows.length > 1) {
      meta.notes.push(`every ${mode === "callers" ? "call" : "reference"} found is in ${[...files][0]}; uses through dynamic access (getattr, obj[name], untyped receivers) are not found`);
    }
    if (mode === "callers") meta.notes.push("callers = references in call position (f(), obj.f(), new F(), <F />); method calls on receivers the checker can't type are missed");
  }
  notice(mode, query, meta?.notes ?? []);
  return rows;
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
 * kind: definition | import | export | call | jsx | extends | type | decorator | ref.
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
  return runtimeRepo.outline(path);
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
