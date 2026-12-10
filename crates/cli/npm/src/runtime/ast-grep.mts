// `codemod/ast-grep` in Node.js and Bun, backed by the native addon: the same
// SgRoot and SgNode methods, matchers and languages as in the engine.
//
// `codemod/semantic` answers for nodes of these roots through the step's
// analysis in the addon (runtime/semantic.mts).

import { readFileSync, realpathSync } from "node:fs";
import { isAbsolute, join as joinPath, relative } from "node:path";

import { addon } from "./addon.mts";
import { builderTables } from "./builder-tables.mts";
import { createRootBuilder, type BuilderRoot, type ParsedNode } from "./builders.mts";
import { context } from "./context.mts";

/** `astGrep(rules)`, the rule handler `forEachFile` runs: the shared builder. */
export { astGrep } from "./orchestrator.mts";

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object";
}

/** The `language` of `parse`'s options, when it is given. */
function languageOption(options: unknown): string | undefined {
  return isRecord(options) && typeof options.language === "string" ? options.language : undefined;
}

/** The addon's `SgRoot`, as `root.builder` uses it. */
interface NativeRoot extends BuilderRoot {
  _language(): string;
}

let rootBuilder: ReturnType<typeof createRootBuilder> | undefined;
let builderInstalled = false;

/**
 * `addon().parse`, whose roots get `builder` as the engine's do: the getter
 * goes on the addon's `SgRoot` prototype with the first root, so roots from
 * `getRoot()` and `definition()` have it too. The builders are the engine's
 * (`builders.ts` in codemod-sandbox, copied in by scripts/build.mjs).
 */
export { parseNative as parseRoot };

function parseNative(
  language: string,
  text: string,
  filename?: string,
  relativeFilename?: string,
): unknown {
  const root = addon().parse(language, text, filename, relativeFilename);
  if (!builderInstalled && isRecord(root)) {
    builderInstalled = true;
    installCompatOverlaps(root);
    Object.defineProperty(Object.getPrototypeOf(root), "builder", {
      configurable: true,
      get(this: NativeRoot) {
        rootBuilder ??= createRootBuilder(
          (lang, source) => addon().parse(lang, source) as { root(): ParsedNode },
          (lang) => builderTables[lang],
        );
        return rootBuilder(this, this._language());
      },
    });
  }
  return root;
}

/**
 * In a run in 2.1 compatibility mode, `commitEdits` keeps the first of two
 * overlapping edits unless told otherwise, as the CLI's runtime does
 * (`overlaps_option` in crates/codemod-sandbox). Installed on the addon's
 * `SgNode` prototype once.
 */
function installCompatOverlaps(root: Record<string, unknown>): void {
  const node = (root as { root?: () => unknown }).root?.();
  const prototype = isRecord(node) ? Object.getPrototypeOf(node) : undefined;
  const commit = prototype?.commitEdits;
  if (typeof commit !== "function") return;
  prototype.commitEdits = function commitEdits(this: unknown, edits: unknown, options?: unknown) {
    const compat = context.getStore()?.run.compat === true;
    const given = isRecord(options) && options.overlaps !== undefined;
    if (!compat || given) return commit.call(this, edits, options);
    return commit.call(this, edits, {
      ...(isRecord(options) ? options : {}),
      overlaps: "first-wins",
    });
  };
}

/**
 * `parse(lang, text)`, `parse(text, { language })`, or `parse(file, { language })`
 * with a `forEachFile` file. Without a language, it comes from the file, then
 * the `forEachFile` step's language, then the file's extension.
 */
export function parse(source: unknown, second?: unknown): unknown {
  const native = addon();
  const store = context.getStore();
  const fallback = store?.step?.language;

  if (typeof source === "string") {
    if (typeof second === "string") return parseNative(source, second);
    const language = languageOption(second) ?? fallback;
    if (!language) {
      throw new Error('parse(text) needs a language: parse(text, { language: "tsx" })');
    }
    return parseNative(language, source);
  }
  if (!isRecord(source)) {
    throw new TypeError(
      "parse() expects source text or a file object, for example parse(file) or parse(text, { language })",
    );
  }
  if (typeof source.text !== "string") {
    throw new TypeError(
      "parse(file) expects an object with a string `text`, such as the file a forEachFile callback receives",
    );
  }
  const path = typeof source.path === "string" ? source.path : undefined;
  const language =
    languageOption(second) ??
    languageOption(source) ??
    fallback ??
    (path ? (native.languageFromPath(path) ?? undefined) : undefined);
  if (!language) {
    throw new Error(
      `parse(file): no language for '${path ?? "<file>"}'; pass one with parse(file, { language })`,
    );
  }
  if (path === undefined) return parseNative(language, source.text);
  // The file's real path, and its path inside the target: what the CLI's
  // runtime gives `filename()` and `relativeFilename()`.
  const target = store?.run.target;
  const filename = real(isAbsolute(path) || !target ? path : joinPath(target, path));
  const inTarget = target ? relative(real(target), filename) : path;
  const outside = inTarget.startsWith("..") || isAbsolute(inTarget);
  return noteSyntaxErrors(
    parseNative(language, source.text, filename, outside ? undefined : inTarget),
    path,
  );
}

/**
 * Records `path` in the step's `syntaxErrors` when `root`'s tree has errors,
 * for the step's log (as the CLI's runtime does).
 */
function noteSyntaxErrors(root: unknown, path: string): unknown {
  const step = context.getStore()?.step;
  if (
    step &&
    isRecord(root) &&
    (root as { _jssgHasSyntaxErrors(): boolean })._jssgHasSyntaxErrors()
  ) {
    step.syntaxErrors.add(path);
  }
  return root;
}

/** A path with links resolved; as given when it does not exist. */
function real(path: string): string {
  try {
    return realpathSync.native(path);
  } catch {
    return path;
  }
}

/** The same as `parse`; parsers are ready at once here. */
export function parseAsync(source: unknown, second?: unknown): unknown {
  return parse(source, second);
}

export function parseFile(language: string, path: string): unknown {
  const store = context.getStore();
  if (store && !store.files) throw new Error("parseFile() requires a workflow callback");
  return noteSyntaxErrors(
    parseNative(language, store?.files?.read(path) ?? readFileSync(path, "utf8"), path),
    path,
  );
}

/** The numeric id of a named node kind, for `{ kind: id }` matchers. */
export function kind(language: string, kindName: string): number {
  return addon().kind(language, kindName);
}

/**
 * Codemod 1.x's `jssgTransform`, which 2.0 workflows do not have. Exported
 * so a 1.x transform that imports it loads; the Node.js host never runs it,
 * not even in a transform `jssgFile` (`codemod/compat`) runs.
 */
export function jssgTransform(): never {
  throw new Error(
    "jssgTransform() was removed in codemod 2.0, and the Node.js host does not run it: change each file from its own forEachFile callback (file.write(), file.rename()), or create files with codemod/files. A 1.x transform that calls it runs under the codemod CLI (codemod jssg run, a workflow.yaml js-ast-grep step, or jssgFile from codemod/compat)",
  );
}

export default {
  parse,
  parseAsync,
  parseFile,
  kind,
  jssgTransform,
};
