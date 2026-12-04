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

/** Text search across files: matching lines with their paths and line numbers. */
export async function grep(pattern: string, options: GrepOptions = {}) {
  const include = options.glob ?? "**/*";
  const exclude = withExclude(options.exclude);
  const regex = options.regex ?? false;
  const flags = options.ignoreCase ? "i" : "";
  const max = options.max ?? 200;
  const result = await step(
    `grep ${pattern}`,
    forEachFile(
      regex || options.ignoreCase ? { include, exclude } : { include, exclude, containing: pattern },
      (file) => {
        const re = regex ? new RegExp(pattern, flags) : null;
        const needle = options.ignoreCase ? pattern.toLowerCase() : pattern;
        const hits: { path: string; line: number; text: string }[] = [];
        const lines = file.text.split("\n");
        for (let i = 0; i < lines.length; i++) {
          const line = lines[i];
          const hit = re
            ? re.test(line)
            : (options.ignoreCase ? line.toLowerCase() : line).includes(needle);
          if (hit) hits.push({ path: file.path, line: i + 1, text: line.slice(0, 300) });
        }
        return hits.length ? hits : undefined;
      },
    ),
  );
  const flat = (result.outputs as GrepMatch[][]).flat();
  return flat.length > max ? { matches: flat.slice(0, max), truncated: flat.length } : { matches: flat };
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
 * To find where a name is declared, `repo.defs(name)` is simpler.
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
        "No match. Check the language (.ts needs typescript, .tsx needs tsx) and that the pattern is a complete node; repo.defs(name) finds declarations by name.",
    };
  }
  return { matches, total: matches.length };
}

/**
 * Where a name is declared (function, class, method, variable, interface, type, enum),
 * in JavaScript and TypeScript files. Signature details (parameters, return types,
 * generics, async, export) do not matter.
 */
export async function defs(name: string, options: { glob?: Globs; exclude?: Globs } = {}) {
  const include = options.glob ?? "**/*.{ts,tsx,mts,cts,js,jsx,mjs,cjs}";
  const exclude = withExclude(options.exclude);
  const r = await step(
    `defs ${name}`,
    forEachFile({ include, exclude, containing: name }, (file) => {
      const root = parse(file).root();
      const kinds = [
        "function_declaration",
        "generator_function_declaration",
        "class_declaration",
        "abstract_class_declaration",
        "method_definition",
        "variable_declarator",
        "interface_declaration",
        "type_alias_declaration",
        "enum_declaration",
      ];
      const found = root.findAll({
        rule: { any: kinds.map((kind) => ({ kind, has: { field: "name", regex: `^${name}$` } })) },
      } as never);
      if (!found.length) return;
      return found.map((node) => ({
        path: file.path,
        line: node.range().start.line + 1,
        kind: node.kind() as string,
        exported: node.parent()?.kind() === "export_statement",
        text: node.text().split("\n")[0].slice(0, 200),
      }));
    }),
  );
  return (r.outputs as unknown[][]).flat();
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
