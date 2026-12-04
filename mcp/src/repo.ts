// Everyday coding helpers for `execute`, written on the public workflow APIs.
// Each call is one durable step, so it shows up in the run's events and diff.
// Prototype: the proposal is to ship these (or their equivalents) in
// `codemod/files`, so code written against them also runs in a real workflow.ts.
import { createFile, deleteFile, files, moveFile } from "codemod/files";
import { commitChanges, forEachFile, shell, step } from "codemod/workflow";
import { astGrep as astGrepRules } from "codemod/ast-grep";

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

/** Paths matching a glob, relative to the target, sorted. `.gitignore` is respected. */
export function list(glob = "**/*") {
  return step(`list ${glob}`, () => files.list(glob));
}

export function exists(path: string) {
  return step(`exists ${path}`, () => files.exists(path));
}

export interface GrepOptions {
  /** Files to search (default every file). */
  glob?: string | string[];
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
  const regex = options.regex ?? false;
  const flags = options.ignoreCase ? "i" : "";
  const max = options.max ?? 200;
  const result = await step(
    `grep ${pattern}`,
    forEachFile(
      regex || options.ignoreCase ? { include } : { include, containing: pattern },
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
  /** ast-grep language, e.g. "typescript", "tsx", "python". */
  language: string;
  glob?: string | string[];
}

/** ast-grep pattern search (e.g. `useState($A)`): matches with paths, lines and text. */
export async function astSearch(pattern: string, options: AstSearchOptions) {
  const rule = { id: "search", language: options.language, rule: { pattern } };
  const result = (await step(
    `ast-grep ${pattern}`,
    forEachFile(options.glob ?? { include: undefined }, astGrepRules(rule as never, { findings: true }) as never),
  )) as { matches: number; findings?: { records: { path: string; range: { start: number; end: number } }[] } };
  const records = (result.findings?.records ?? []).map((r) => ({ path: r.path, start: r.range.start, end: r.range.end }));
  // Findings carry byte ranges; turn them into lines and text. (Byte offsets are treated as
  // character offsets here: exact for ASCII files.)
  const matches = await step(`ast-grep ${pattern}: lines`, () =>
    records.map((r) => {
      const text = files.read(r.path);
      const line = text.slice(0, r.start).split("\n").length;
      return { path: r.path, line, text: text.slice(r.start, r.end).slice(0, 300) };
    }),
  );
  return { matches, total: result.matches };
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

/**
 * Run a command in the target (the repo's tests, scripts, git). Needs
 * `allow: ["shell"]` and `apply: true`: dry runs skip commands.
 */
export async function sh(command: string, options: { allowFailure?: boolean; timeout?: string } = {}) {
  const r = await step(`$ ${command}`, shell(command, { allowFailure: options.allowFailure ?? true }), {
    timeout: (options.timeout ?? "10m") as never,
  });
  return r;
}
