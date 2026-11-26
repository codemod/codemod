// oxlint-disable triple-slash-reference
/// <reference path="modules/ast-grep.d.ts" />
/// <reference path="modules/workflow.d.ts" />

// `codemod/compat`: for migrating codemod 1.x packages only. It is not part of
// the 2.0 workflow API: new workflows change files from plain `forEachFile`
// callbacks.
//
// - `jssgFile` and `jssgWouldChange` run a 1.x jssg transform module from a
//   `forEachFile` callback, as workflow.yaml's `js-ast-grep` step ran it.
//   `codemod workflow upgrade` writes them only for transforms a plain callback
//   cannot call.
// - Loading these types (importing `codemod/compat`, or listing it in
//   `compilerOptions.types`) also declares 1.x's `jssgTransform` on
//   `codemod/ast-grep`, so 1.x transforms that call it keep type-checking.

import type { JsonValue, WorkflowFile } from "codemod:workflow";

/** A jssg transform module, imported as a namespace: `import * as transform from "./src/codemod.ts"`. */
export interface JssgModule {
  readonly default?: unknown;
  readonly getSelector?: unknown;
}

export interface JssgOptions {
  /** The language to parse with (default: the step selector's). */
  language?: string;
  /** The transform's `options.params`. */
  params?: Readonly<Record<string, unknown>>;
  /** The transform's `options.matrixValues`. */
  matrix?: Readonly<Record<string, unknown>> | null;
  /** Only files under this directory of the target. */
  basePath?: string;
  /** Run the transform, but leave the file as it was. */
  dryRun?: boolean;
  /**
   * The workflow's state, which a 1.x transform reads with `getState` from
   * `codemod:workflow`. Only runs of a workflow.yaml have it: in a TypeScript
   * workflow, `getState` does not exist and this option gives a transform
   * nothing.
   */
  v1State?: Readonly<Record<string, unknown>>;
}

/**
 * Run a 1.x jssg transform module (its default export `transform(root,
 * options)`, and optionally `getSelector`) on the callback's file, as
 * workflow.yaml's `js-ast-grep` step ran it, and apply what it did: its new
 * text, `root.rename()`, and `jssgTransform` on other files of the target.
 * Resolves to the transform's `data`, which the step lists in its `outputs`.
 *
 * `codemod workflow upgrade` writes it only for transforms a plain callback
 * cannot call: those that call `root.rename()` or `jssgTransform`, run as a
 * dry run, or take a templated `base_path`. Every other transform is called
 * as `transform(parse(file), options)` from the callback.
 *
 * Other files change only in a step that runs one file at a time per worker
 * (no `concurrency`). On the Node.js host (`codemod/host`, `codemod/testing`)
 * a transform that calls `jssgTransform` fails.
 *
 * @example
 * ```ts
 * import * as moveStyles from "./src/move-styles.ts";
 * import { jssgFile } from "codemod/compat";
 *
 * await step("Move styles", forEachFile({ include: "**\/*.less" }, (file) => jssgFile(moveStyles, file, { params })));
 * ```
 */
export function jssgFile(
  module: JssgModule,
  file: WorkflowFile,
  options?: JssgOptions,
): Promise<JsonValue | undefined>;

/**
 * For `shard`'s `filter`: whether the transform would change the file. It
 * changes nothing; the transform sees `options.dryRun`.
 */
export function jssgWouldChange(
  module: JssgModule,
  file: WorkflowFile,
  options?: JssgOptions,
): Promise<boolean | undefined>;

declare module "codemod:ast-grep" {
  /**
   * Codemod 1.x: run `transformFn` on another file of the target, and keep
   * what it changes with the calling transform's own changes. Resolves to
   * the file's new text, or `null` when it is unchanged.
   *
   * It only runs inside a 1.x jssg transform: under `codemod jssg run` and
   * `codemod jssg test` (where it does nothing and resolves to `null`), in a
   * workflow.yaml `js-ast-grep` step, or in a transform called with
   * `jssgFile`. Anywhere else in a 2.0 workflow it throws, and importing it in
   * a workflow file is a build error.
   *
   * @deprecated Removed from 2.0 workflows. Change each file from its own
   * `forEachFile` callback (`file.write()`, `file.rename()`), or create files
   * with `codemod/files`.
   *
   * @example
   * ```ts
   * import { jssgTransform } from "codemod:ast-grep";
   *
   * const result = await jssgTransform(migrateStyles, lessPath, "css");
   * ```
   */
  export function jssgTransform<T extends TypesMap = TypesMap>(
    transformFn: Transform<T>,
    pathToFile: string,
    language: string,
  ): Promise<string | null>;
}
