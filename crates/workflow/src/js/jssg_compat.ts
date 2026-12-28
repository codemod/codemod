// `codemod/compat`: a codemod 1.x jssg transform module (the default export
// `transform(root, options)`, and optionally `getSelector`) run from a
// `forEachFile` callback, as workflow.yaml's `js-ast-grep` step ran it.
//
// The YAML translation uses it: workflow.yaml runs, and what
// `codemod workflow upgrade` writes for a transform a plain callback cannot
// call (one that uses `root.rename()` or `jssgTransform`). It is for
// migrating 1.x packages only; upgraded workflows call other transforms from
// plain callbacks. Workflows `upgrade` wrote before it existed import it as
// `codemod-internal:jssg-compat`, which is the same module.
//
// It gives a transform nothing a callback does not have: the same file,
// target and sandbox. workflow.yaml's `fs` and workflow state belong to the
// run, not to this module: in a TypeScript workflow a transform gets neither,
// whatever options it is given (tasks/isolate.rs).
// What it reproduces: the root the transform gets (with the step's semantic
// analysis), `options.params`, `options.matrixValues`, `options.language`,
// `options.targetDir` and `options.matches` (from `getSelector`, whose files
// without a match are skipped), a string, `null` or `{ edit, data }` result,
// `root.rename(path)`, and `jssgTransform` on other files.
//
// In a TypeScript workflow, `jssgTransform` from `codemod/ast-grep` throws
// (js/ast_grep.ts) except in a transform this module is given as a file's
// namespace import (`import * as t from "./t.ts"`, then `jssgFile(t, file)`):
// the build has such a transform, and the files it imports, loaded apart
// from workflow code, with the native module (build.rs, `compat_entry`).
// The engine lets it run only while `begin` holds the callback's file, one
// file at a time per worker (tasks/for_each_file.rs).
//
// `jssgTransform` changes other files from a transform. The engine keeps
// those changes with the step's other unwritten changes (`__jssgCompatHost`,
// crates/workflow/src/tasks/for_each_file.rs): `begin` gives the file's text
// with what other files' transforms did to it so far, and holds the file
// until its transform is done; the changes the transform made to other files
// are kept only if it succeeds.

import { parse } from "codemod/ast-grep";
import { MARK_SYNTAX_RECOVERY } from "codemod-internal:orchestrator";

/** A jssg transform module, imported as a namespace. */
export interface JssgModule {
  default?: unknown;
  getSelector?: unknown;
}

/**
 * `__jssgCompatHost`, in `forEachFile` isolates that run one file at a time
 * per worker (crates/workflow/src/tasks/for_each_file.rs).
 */
interface CompatHost {
  /**
   * Start running a transform on the file at `path`: its text as the step
   * has it now. With `discard`, what the transform changes is dropped.
   */
  begin(path: string, discard: boolean): string | null;
  /** The transform is done: its `jssgTransform` calls refuse from now on. */
  end(): void;
}

function end(): void {
  (globalThis as { __jssgCompatHost?: CompatHost }).__jssgCompatHost?.end();
}

/** The file a `forEachFile` callback gets. */
interface CallbackFile {
  readonly path: string;
  readonly text: string;
  /** The selector's language. */
  readonly language?: string;
  write(text: string): void;
  rename(path: string): void;
  [MARK_SYNTAX_RECOVERY]?(): void;
}

export interface JssgOptions {
  /** The language to parse with (default: the step selector's). */
  language?: string;
  params?: Record<string, unknown>;
  matrix?: Record<string, unknown> | null;
  /** Only files under this directory of the target. */
  basePath?: string;
  /** Run the transform, but leave the file as it was. */
  dryRun?: boolean;
  /**
   * Codemod 1.x compatibility: the workflow's state, which the transform
   * reads with `getState` from `codemod:workflow` (see js/v1.ts).
   */
  v1State?: Record<string, unknown>;
}

/** What js/v1.ts and its host (tasks/v1_host.rs) keep in the isolate. */
interface V1Globals {
  __codemodV1State?: Record<string, unknown>;
  __codemodV1Host?: { releaseAll(): void };
}

interface Applied {
  /** No match for the transform's selector: the transform did not run. */
  skipped: boolean;
  /** The file's new text, when the transform changed it. */
  text?: string;
  /** Where the transform renamed the file to, relative to the target. */
  renamed?: string;
  data?: unknown;
}

// Typed loosely: the root is the same object on both hosts' `parse`.
// eslint-disable-next-line typescript-eslint/no-explicit-any -- an ast-grep root
type Root = any;

async function apply(
  module: JssgModule,
  file: CallbackFile,
  options: JssgOptions,
): Promise<Applied> {
  const transform = module.default;
  if (typeof transform !== "function") {
    throw new Error(`jssg codemod modules must export a function. ${typeof transform} found.`);
  }
  const language = options.language ?? file.language;
  const root: Root = language ? parse(file, { language }) : parse(file);
  const params = options.params ?? {};
  const transformOptions: Record<string, unknown> = {
    params,
    language: language ?? "",
    targetDir: targetDir(root, file),
  };
  if (options.matrix) transformOptions.matrixValues = options.matrix;
  if (options.dryRun) transformOptions.dryRun = true;
  if ("getSelector" in module) {
    if (typeof module.getSelector !== "function") {
      throw new Error(`jssg selector must be a function. ${typeof module.getSelector} found.`);
    }
    const selector = (module.getSelector as (options: unknown) => unknown)({ params });
    if (selector && typeof selector === "object") {
      const { rule, constraints, utils } = selector as Record<string, unknown>;
      const matches = root.root().findAll({ rule, constraints, utils });
      if (!matches.length) return { skipped: true };
      transformOptions.matches = matches;
    }
  }
  let renamed: string | undefined;
  // `root.rename(path)` renames the file, relative to its directory.
  const view = new Proxy(root, {
    get(target, key) {
      if (key === "rename") {
        return (to: string) => {
          if (renamed !== undefined) {
            throw new Error(
              "rename() has already been called for this file. It can only be called once.",
            );
          }
          renamed = renamedPath(file.path, to, transformOptions.targetDir as string);
        };
      }
      const value: unknown = Reflect.get(target, key);
      return typeof value === "function" ? value.bind(target) : value;
    },
  });
  if (root._jssgHasSyntaxErrors()) file[MARK_SYNTAX_RECOVERY]?.();
  const result: unknown = await (transform as (root: unknown, options: unknown) => unknown)(
    view,
    transformOptions,
  );
  let edit: unknown = result;
  let data: unknown;
  if (result !== null && typeof result === "object") {
    for (const key of Object.keys(result)) {
      if (key !== "edit" && key !== "data") {
        throw new Error(
          `A transform's result object takes only \`edit\` and \`data\`. Received \`${key}\``,
        );
      }
    }
    ({ edit, data } = result as { edit?: unknown; data?: unknown });
  }
  if (edit !== null && edit !== undefined && typeof edit !== "string") {
    throw new Error(
      `Codemod transform functions must return a string, null/undefined, or { edit, data }. Received ${typeof edit}`,
    );
  }
  const applied: Applied = { skipped: false, data };
  if (typeof edit === "string" && edit !== file.text) applied.text = edit;
  if (renamed !== undefined) applied.renamed = renamed;
  return applied;
}

/**
 * Run the transform on the callback's file and apply what it did; returns
 * its `data`, which the step collects into its outputs.
 */
/** @internal */
export async function jssgFile(
  module: JssgModule,
  callbackFile: CallbackFile,
  options: JssgOptions = {},
): Promise<unknown> {
  if (!underBase(callbackFile.path, options.basePath)) return undefined;
  const v1 = globalThis as V1Globals;
  if (options.v1State !== undefined) v1.__codemodV1State = options.v1State;
  const file = begin(callbackFile, options.dryRun === true);
  let applied: Applied;
  try {
    applied = await apply(module, file, options);
  } finally {
    end();
    // Locks a 1.x transform took and did not release.
    v1.__codemodV1Host?.releaseAll();
  }
  if (options.dryRun) return applied.data;
  if (applied.text !== undefined) file.write(applied.text);
  if (applied.renamed !== undefined) file.rename(applied.renamed);
  return applied.data;
}

/**
 * For `shard`'s filter: `true` when the transform would change the file,
 * `"matched"` when its selector matched but it would not (such files are
 * kept only when no file would change), nothing otherwise. Changes nothing.
 */
/** @internal */
export async function jssgWouldChange(
  module: JssgModule,
  file: CallbackFile,
  options: JssgOptions = {},
): Promise<true | "matched" | undefined> {
  if (!underBase(file.path, options.basePath)) return undefined;
  // As the YAML engine's shard prescan did: the transform sees a dry run.
  const taken = begin(file, true);
  let applied: Applied;
  try {
    applied = await apply(module, taken, { ...options, dryRun: true });
  } finally {
    end();
  }
  if (applied.text !== undefined || applied.renamed !== undefined) return true;
  if (!applied.skipped && "getSelector" in module) return "matched";
  return undefined;
}

/**
 * The file with the text the step has for it now, which other files'
 * transforms may have changed with `jssgTransform`; `discard` drops what
 * this one changes. Without the engine's host (several files in flight per
 * worker, or the Node.js host), the callback's file as it is, and
 * `jssgTransform` on other files fails.
 */
function begin(file: CallbackFile, discard: boolean): CallbackFile {
  const host = (globalThis as { __jssgCompatHost?: CompatHost }).__jssgCompatHost;
  const text = host?.begin(file.path, discard) ?? null;
  if (text === null || text === file.text) return file;
  return {
    path: file.path,
    text,
    language: file.language,
    write: (next) => file.write(next),
    rename: (to) => file.rename(to),
    [MARK_SYNTAX_RECOVERY]: () => file[MARK_SYNTAX_RECOVERY]?.(),
  };
}

/** Whether `path` is under `base`, a directory of the target (all of it when not given). */
function underBase(path: string, base: string | undefined): boolean {
  const dir = (base ?? "")
    .replaceAll("\\", "/")
    .replace(/^\.\/?/, "")
    .replace(/\/+$/, "");
  return dir === "" || path.startsWith(`${dir}/`);
}

/** The target directory: the root's absolute filename without the file's path. */
function targetDir(root: Root, file: CallbackFile): string {
  const filename: unknown = typeof root.filename === "function" ? root.filename() : undefined;
  if (typeof filename !== "string") return ".";
  const normalized = filename.replaceAll("\\", "/");
  return normalized.endsWith(`/${file.path}`)
    ? filename.slice(0, filename.length - file.path.length - 1)
    : ".";
}

/** A path given to `root.rename()`, relative to the file's directory or absolute, as a path relative to the target. */
function renamedPath(path: string, to: string, target: string): string {
  const slashed = to.replaceAll("\\", "/");
  const base = target.replaceAll("\\", "/");
  if (slashed.startsWith("/") || /^[A-Za-z]:\//.test(slashed)) {
    return slashed.startsWith(`${base}/`) ? slashed.slice(base.length + 1) : slashed;
  }
  const parts = path.split("/").slice(0, -1);
  for (const part of slashed.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== "." && part !== "") parts.push(part);
  }
  return parts.join("/");
}

/** What upgrading one codemod 1.x package changes (`planUpgrade`). Paths are relative to the target. */
export interface UpgradePlan {
  package: string;
  create: { path: string; text: string }[];
  rewrite: { path: string; text: string }[];
  remove: string[];
  converted: { from: string; to: string }[];
  warnings: string[];
  notes: string[];
  /** Why the package cannot be upgraded; with any, the plan has no files. */
  problems: string[];
}

/**
 * `__codemodUpgradeHost`, in every step and callback isolate
 * (crates/workflow/src/compat/host.rs).
 */
interface UpgradeHost {
  plan(path: string): string;
  manifestUsesCurrentEngine(text: string): boolean;
  bindingOffsets(path: string, text: string): [offsets: number[], writes: number[]][];
}

/** Internal: local JS/TS bindings; declaration and reference offsets, plus writes. */
export function upgradeBindingOffsets(
  path: string,
  text: string,
): [offsets: number[], writes: number[]][] {
  const host = (globalThis as { __codemodUpgradeHost?: UpgradeHost }).__codemodUpgradeHost;
  if (!host)
    throw new Error("upgradeBindingOffsets() runs only in a step or a forEachFile callback");
  return host.bindingOffsets(path, text);
}

/** Internal: read an engine marker the same way as `workflow run`. */
export function manifestUsesCurrentEngine(text: string): boolean {
  const host = (globalThis as { __codemodUpgradeHost?: UpgradeHost }).__codemodUpgradeHost;
  if (!host)
    throw new Error("manifestUsesCurrentEngine() runs only in a step or a forEachFile callback");
  return host.manifestUsesCurrentEngine(text);
}

/**
 * What `codemod workflow upgrade` would change in the 1.x package at `path`
 * (a package directory or one of its workflow files, relative to the
 * target). It reads the target as the step sees it and writes nothing.
 * Internal for now: the upgrade workflow the CLI embeds calls it.
 * @experimental
 */
export function planUpgrade(path: string): UpgradePlan {
  const host = (globalThis as { __codemodUpgradeHost?: UpgradeHost }).__codemodUpgradeHost;
  if (!host) throw new Error("planUpgrade() runs only in a step or a forEachFile callback");
  return JSON.parse(host.plan(path)) as UpgradePlan;
}
