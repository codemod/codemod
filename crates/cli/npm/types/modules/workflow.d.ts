/**
 * In a workflow, as in Node.js: where the workflow file is, also inside its
 * steps and `forEachFile` callbacks.
 */
interface ImportMeta {
  /** The directory the workflow file is in. */
  dirname: string;
  /** The workflow file. */
  filename: string;
  /** The workflow file, as a `file:` URL. */
  url: string;
}

declare module "codemod:workflow" {
  // ── Shard function types ────────────────────────────────────────────────

  /**
   * Input passed to a custom shard function by the engine.
   *
   * The engine handles all file discovery (globbing + optional codemod dry-run)
   * before calling the shard function. The function only needs to handle grouping.
   * @experimental
   */
  export interface ShardInput {
    /** Relative paths of eligible files (pre-filtered by the engine) */
    files: string[];
    /** Absolute path to the target directory */
    targetDir: string;
    /** Previous shard assignments for incremental re-evaluation */
    previousShards: ShardResult[];
  }

  /**
   * A single shard result returned by a custom shard function.
   *
   * The `name` and `_meta_files` fields are required. Any additional
   * properties are exposed as `matrix.*` variables in downstream steps.
   *
   * Fields prefixed with `_meta_` are excluded from the matrix hash,
   * so re-indexing shards won't invalidate existing task identity.
   * @experimental
   */
  export interface ShardResult {
    /** Shard identifier (used in PR titles, branch names) */
    name: string;
    /** Shard index — excluded from matrix hash for stability */
    _meta_shard: number;
    /** Files in this shard */
    _meta_files: string[];
    /** Arbitrary metadata exposed as matrix variables */
    [key: string]: unknown;
  }

  // ── Workflow authoring (workflow.ts) ───────────────────────────────────
  //
  // Everything below is used from a workflow file. Workflows have no state:
  // a step gets values from the body (a function step's captured variables,
  // shell `env`) and returns what it found on its result.
  //
  // Code inside `step(() => ...)` and `forEachFile(...)` callbacks runs in
  // its own isolate and is pure: it changes the current file through `file`,
  // reads the target and creates files through `codemod/files`, and analyzes code. The
  // network, commands, other writes, `process.env` changes and timers fail
  // there with the step to use instead: `http()`, `shell()`, `agent()` (from
  // `codemod/ai`), `sleep()`. The rest of the workflow, the body, runs again on every
  // resume: there, `Date`, `Math.random` and `crypto.randomUUID` are
  // replay-safe, and modules that read files, the network, the environment
  // or the clock are build errors, as are `fetch` and timers anywhere in a
  // workflow file.

  /** A JSON value: what step results and captured variables may hold. */
  export type JsonValue =
    | string
    | number
    | boolean
    | null
    | readonly JsonValue[]
    | { readonly [key: string]: JsonValue };

  /** Stands in for a value that is not JSON, so the type error names the problem. */
  export interface NotJson<Reason extends string> {
    readonly __notJson: Reason;
  }

  /**
   * `T` with every part that is not JSON replaced by a `NotJson` marker,
   * so a value of type `T` is JSON when it is assignable to `JsonCompatible<T>`.
   */
  export type JsonCompatible<T> = unknown extends T
    ? T
    : // JSON already, such as a transform's `TransformData`: nothing to walk.
      [T] extends [JsonValue | undefined | void]
      ? T
      : T extends string | number | boolean | null | undefined | void
        ? T
        : T extends PromiseLike<unknown>
          ? NotJson<"a Promise: await it first">
          : T extends (...args: never[]) => unknown
            ? NotJson<"a function">
            : T extends ReadonlySet<unknown>
              ? NotJson<"a Set: use an array">
              : T extends Date
                ? NotJson<"a Date: use date.toISOString()">
                : // A syntax node (its key) or a lookup (its edges): JSON by toJSON.
                  T extends { toJSON(): unknown }
                  ? T
                  : T extends ReadonlyMap<unknown, unknown>
                    ? NotJson<"a Map: use a plain object">
                    : T extends Date
                      ? NotJson<"a Date: use date.toISOString()">
                      : T extends RegExp
                        ? NotJson<"a RegExp: use its source string">
                        : T extends object
                          ? { [K in keyof T]: JsonCompatible<T[K]> }
                          : NotJson<"not JSON">;

  /** Step results are JSON (a value with `toJSON()` is what it returns), deeply frozen. */
  export type Frozen<T> = T extends (...args: never[]) => unknown
    ? T
    : T extends Date
      ? T
      : // What the step recorded: a node's key, a lookup's JSON.
        T extends { toJSON(): infer J }
        ? Frozen<J>
        : T extends readonly (infer U)[]
          ? readonly Frozen<U>[]
          : T extends object
            ? { readonly [K in keyof T]: Frozen<T[K]> }
            : T;

  const taskResult: unique symbol;

  /** Work for `step()` to run, made by `forEachFile` or a task such as `shell`. */
  export interface Task<Result> {
    readonly [taskResult]: Result;
  }

  const astGrepHandler: unique symbol;

  /**
   * ast-grep rules, made by `astGrep(rules)` of `codemod/ast-grep`. Not a step on its own: give it
   * to `forEachFile` in place of a callback, to say which files it runs on. `Findings` is whether
   * it was made with `{ findings: true }`, so the step's result lists findings, and `ByFile`
   * whether with `{ byFile: true }`, so it lists each file's counts.
   */
  export interface AstGrepHandler<
    Findings extends boolean = boolean,
    ByFile extends boolean = boolean,
  > {
    readonly [astGrepHandler]: { findings: Findings; byFile: ByFile };
  }

  /** What the workflow's default export receives. */
  export interface WorkflowContext<Params = Record<string, unknown>> {
    /** `--param key=value` values (JSON when they parse as JSON, otherwise strings). */
    params: Params;
    /** Absolute path of the directory the workflow runs on. */
    target: string;
    /** Whether this is a dry run: file changes are computed but not written. */
    dryRun: boolean;
    /** The platform running the workflow, e.g. `"win32"`, `"darwin"`, or `"linux"`. */
    readonly platform: string;
  }

  /**
   * A length of time: a number of milliseconds, or a number with a unit,
   * such as `"500ms"`, `"30s"`, `"10m"`, `"1h"` or `"2d"`.
   */
  export type Duration = number | `${number}${"ms" | "s" | "m" | "h" | "d"}`;

  /**
   * How a step is run. These do not identify the step: changing them does
   * not make a finished step run again on resume.
   */
  export interface StepOptions {
    /**
     * Runs the step again when it fails, up to this many more times. The
     * run sees only the last failure. Default: 0.
     */
    retries?: number;
    /** How long to wait before each retry. Default: `"1s"`. */
    retryDelay?: Duration;
    /**
     * Stops the step, and fails it, when one attempt takes longer than
     * this: commands are terminated and file changes not yet written are
     * dropped.
     */
    timeout?: Duration;
  }

  /**
   * Runs a task as a durable step and resolves to its frozen result.
   *
   * The step starts when `step()` is called, so `Promise.all` runs steps in
   * parallel. Its result is recorded; on `codemod workflow resume`, finished
   * steps are replayed from the record instead of running again.
   *
   * @example
   * ```ts
   * const renamed = await step("Rename stylesheets", forEachFile("src/**\/*.less", (file) => {
   *   file.rename(file.path.replace(/\.less$/, ".css"));
   * }));
   * await step("Install", shell("pnpm install"), { retries: 2, timeout: "10m" });
   * ```
   */
  export function step<Result>(task: Task<Result>, options?: StepOptions): Promise<Frozen<Result>>;
  export function step<Result>(
    label: string,
    task: Task<Result>,
    options?: StepOptions,
  ): Promise<Frozen<Result>>;
  /**
   * Runs a function once, in its own isolate, and records its result, which
   * must be JSON. Write it inline: outside variables arrive as frozen copies,
   * and assigning to them is a build error. Inside, `Date` and `Math.random`
   * are real and the target can be read with `fs`; the network, commands and
   * other writes are not available: use `http()`, `shell()` or `agent()` steps.
   */
  export function step<Result>(
    run: () => PromiseLike<Checked<Result>>,
    options?: StepOptions,
  ): Promise<Frozen<StepValue<Result>>>;
  export function step<Result>(
    label: string,
    run: () => PromiseLike<Checked<Result>>,
    options?: StepOptions,
  ): Promise<Frozen<StepValue<Result>>>;
  export function step<Result>(
    run: () => Checked<Result>,
    options?: StepOptions,
  ): Promise<Frozen<StepValue<Result>>>;
  export function step<Result>(
    label: string,
    run: () => Checked<Result>,
    options?: StepOptions,
  ): Promise<Frozen<StepValue<Result>>>;

  /**
   * Waits, as a step. The wait counts from when it began: a run that is
   * interrupted and resumed waits only for what is left. A dry run does not
   * wait.
   *
   * @example
   * ```ts
   * await sleep("30s");
   * ```
   * @experimental
   */
  export function sleep(duration: Duration): Promise<null>;

  /**
   * Waits, as a step, for an event sent to the run with
   * `codemod workflow send <name> --id <run-id> [--data <json>]`, and
   * resolves to its data (`null` when none was given). An event sent before
   * the workflow gets here is kept for it. With `timeout`, the step fails if
   * no event comes in that time, counted from when the wait began.
   *
   * A dry run is not saved and cannot be sent events, so the step fails there.
   *
   * @example
   * ```ts
   * const ci = await waitForEvent<{ passed: boolean }>("ci-finished", { timeout: "1h" });
   * ```
   * @experimental
   */
  export function waitForEvent<Data = JsonValue>(
    name: string,
    options?: { timeout?: Duration },
  ): Promise<Frozen<Data>>;

  /**
   * `T`, checked to be JSON: `Result` is inferred from the value, which must
   * then also be assignable to its JSON-compatible form.
   */
  export type Checked<T> = T & NoInfer<JsonCompatible<T>>;

  /** A function step that returns nothing records `null`. */
  export type StepValue<T> = [T] extends [void | undefined] ? null : Exclude<T, void | undefined>;

  /** One glob or several. */
  export type Globs = string | readonly string[];

  /** Languages `forEachFile` can select files by, through their extensions. */
  export type SelectorLanguage =
    | "typescript"
    | "tsx"
    | "javascript"
    | "css"
    | "json"
    | "html"
    | "python"
    | "rust"
    | "go"
    | "java"
    | "yaml";

  /** How a `forEachFile` step runs its callback. */
  export interface ForEachFileOptions {
    /** Files only these globs match are skipped. */
    exclude?: Globs;
    /** Only files whose text contains this string. */
    containing?: string;
    /**
     * Files each worker keeps in flight (default 1). Raise it for async
     * callbacks that wait on the network or on `generate()` from `codemod/ai`.
     */
    concurrency?: number;
    /**
     * @deprecated Lookups from `"codemod/semantic"` always see the whole
     * target. `root` is now `symbols(lang, { root })`, `entryPoints` is
     * `entryPoints(lang, { rules })`, and importing `types` turns the
     * TypeScript 7 checker on. Still accepted; the step's log says it is
     * ignored.
     * @experimental
     */
    semanticAnalysis?: SemanticAnalysis;
    /**
     * @deprecated Callbacks no longer get capabilities: they read the target
     * through `codemod/files` without one, and reach the network and run
     * commands through `http()` and `shell()` steps. Still accepted; the
     * step's log says it is ignored.
     */
    capabilities?: readonly Capability[];
  }

  export type Capability = "fs" | "fetch" | "child_process";

  /**
   * @deprecated `forEachFile`'s `semanticAnalysis` is ignored.
   * @experimental
   */
  export type SemanticAnalysis =
    | "file"
    | "workspace"
    | "none"
    | {
        mode: "none" | "file" | "workspace";
        root?: string;
        types?: "ts7" | "none";
        entryPoints?: EntryPointRule[];
      };

  /**
   * @deprecated Moved to `"codemod/semantic"`.
   * @experimental
   */
  export interface EntryPointRule {
    files?: string;
    exports?: string[];
    decorators?: string[];
    kind: string;
  }

  /**
   * Which files `forEachFile` visits, and how: a glob, a list of globs, or an
   * object. Without `include` or `language`, the files of the package's
   * `targets.languages` (codemod.yaml) are visited. `.gitignore` is respected.
   */
  export type FileSelector =
    | Globs
    | (ForEachFileOptions & {
        include: Globs;
        /** The default language for `parse(file)` and `parse(text)`. */
        language?: string;
      })
    | (ForEachFileOptions & {
        include?: undefined;
        /** Selects the language's file extensions, and is the default for `parse`. */
        language?: SelectorLanguage;
      });

  /** The file a `forEachFile` callback receives. Changes are applied when the step ends. */
  export interface WorkflowFile {
    /** Path relative to the target. */
    readonly path: string;
    /** Contents when the step started. */
    readonly text: string;
    /** The selector's `language`, which `parse(file)` uses; otherwise undefined. */
    readonly language?: string;
    /**
     * Replace the contents. Text with syntax errors the file didn't have
     * throws, so the file fails with where the error is; `{ check: false }`
     * skips that, for syntax the language's grammar doesn't know yet.
     */
    write(text: string, options?: { check?: boolean }): void;
    /** Move the file to `path`, relative to the target. */
    rename(path: string): void;
    /** Remove the file. */
    delete(): void;
  }

  /** Files a step changed. */
  export interface FileChanges {
    written: string[];
    renamed: { from: string; to: string }[];
    deleted: string[];
  }

  export interface FileFailure {
    path: string;
    error: string;
  }

  export interface ForEachFileResult<Output> {
    /** What the callback returned, in path order. Files that returned nothing are left out. */
    outputs: Output[];
    changes: FileChanges;
    /**
     * Files whose callback threw. With some, the step is partial; when the
     * callback throws on every file, the step fails instead.
     */
    failures: FileFailure[];
    /**
     * Present when the callback called `ask()` (from `codemod/ai`): what it
     * used, as `AskUsage` of `codemod/ai` describes.
     * @experimental
     */
    assessed?: { assessments: number; calls: number; inputTokens: number; outputTokens: number };
  }

  /**
   * What `forEachFile(selector, callback, reducer, initial)` gives: the
   * callback's outputs folded into one value, in place of `outputs`.
   */
  export interface ReducedResult<Reduced> {
    /** What the reducer returned for the last output, or `initial` when no file returned one. */
    reduced: Reduced;
    changes: FileChanges;
    /**
     * Files whose callback threw; their outputs are not folded. With some,
     * the step is partial; when the callback throws on every file, the step
     * fails instead.
     */
    failures: FileFailure[];
    /**
     * Present when the callback called `ask()` (from `codemod/ai`): what it
     * used, as `AskUsage` of `codemod/ai` describes.
     * @experimental
     */
    assessed?: { assessments: number; calls: number; inputTokens: number; outputTokens: number };
  }

  /**
   * A `forEachFile` reducer: folds one file's output into the result so far,
   * as `Array#reduce`'s callback does. `path` is the file's path. Outputs
   * come in path order. It may be async.
   *
   * @example
   * ```ts
   * // scripts/by-package.ts
   * import type { FileReducer } from "codemod/workflow";
   *
   * const byPackage: FileReducer<Record<string, number>, number> = (counts, count, path) => {
   *   const name = path.split("/")[1] ?? ".";
   *   return { ...counts, [name]: (counts[name] ?? 0) + count };
   * };
   * export default byPackage;
   * ```
   */
  export type FileReducer<Reduced, Output> = (
    result: Reduced,
    output: Output,
    path: string,
  ) => Reduced | PromiseLike<Reduced>;

  /**
   * A `forEachFile` callback kept in its own file, as the file's default
   * export: annotate it with this type, then import it into the workflow
   * and give it to `forEachFile`. `Output` is what it returns for a file,
   * collected into the step's `outputs` (or folded by its reducer).
   *
   * @example
   * ```ts
   * // scripts/migrate.ts
   * import type { FileCallback } from "codemod/workflow";
   * import { parse } from "codemod/ast-grep";
   *
   * const migrate: FileCallback<{ path: string; count: number }> = (file) => {
   *   const root = parse(file).root();
   *   const found = root.findAll({ rule: { pattern: "var $A = $B" } });
   *   if (!found.length) return;
   *   file.write(root.commitEdits(found.map((node) => node.replace(node.text().replace(/^var/, "let")))));
   *   return { path: file.path, count: found.length };
   * };
   * export default migrate;
   *
   * // workflow.ts
   * import migrate from "./scripts/migrate.ts";
   * const result = await step(forEachFile({ language: "typescript" }, migrate));
   * ```
   */
  export type FileCallback<Output = void> = (
    file: WorkflowFile,
  ) => Output | undefined | void | PromiseLike<Output | undefined | void>;

  /**
   * Which files `forEachFile` applies `astGrep` rules to: a glob, a list of
   * globs, or an object. Without `include`, the files of the rules'
   * languages. Selected files of other languages are skipped: each rule
   * names its language. Options for callbacks (`language`,
   * `capabilities`, `concurrency`) do not apply.
   */
  export type AstGrepSelector =
    | Globs
    | {
        include?: Globs;
        /** Files only these globs match are skipped. */
        exclude?: Globs;
        /** Only files whose text contains this string. */
        containing?: string;
      };

  /**
   * Applies ast-grep rules on every selected file, in the engine: no
   * JavaScript runs per file. The result counts matches and fixes per rule
   * (`matchesByRule`); with `astGrep(rules, { byFile: true })` also per file
   * (`matchesByFile`), and with `astGrep(rules, { findings: true })` it lists
   * the matches (`findings`, capped).
   *
   * @example
   * ```ts
   * import rules from "./rules/config.yml";
   *
   * const result = await step("Apply rules", forEachFile("src/**\/*.ts", astGrep(rules)));
   * result.matches; // number
   * result.matchesByRule; // { "no-var": { matched: 2, fixed: 2 } }
   * const byFile = await step(forEachFile("src/**\/*.ts", astGrep(rules, { byFile: true })));
   * byFile.matchesByFile; // [{ path: "src/a.ts", rules: { "no-var": { matched: 2, fixed: 2 } } }]
   * ```
   */
  export function forEachFile<Findings extends boolean, ByFile extends boolean>(
    rules: AstGrepHandler<Findings, ByFile>,
  ): Task<AstGrepResultOf<Findings, ByFile>>;
  export function forEachFile<Findings extends boolean, ByFile extends boolean>(
    selector: AstGrepSelector,
    rules: AstGrepHandler<Findings, ByFile>,
  ): Task<AstGrepResultOf<Findings, ByFile>>;
  /**
   * Applies ast-grep rules on every selected file, as above, and folds each
   * file's counts (`{ path, rules }`, as `matchesByFile` lists them, whether
   * or not the result lists them) into one value with `reducer`,
   * starting from `initial` (JSON). Files are folded in path order; files
   * with no match and no fix, and files that failed, are not. The step's
   * result has the value as `reduced`, besides the counts. A reducer that
   * throws fails the step, and none of the rules' fixes are written. Write
   * the reducer inline or import it from its file, as for callbacks.
   *
   * @example
   * ```ts
   * const { reduced } = await step(forEachFile(
   *   "packages/*\/src/**\/*.ts",
   *   astGrep(rules),
   *   (fixed, file, path) => {
   *     const name = path.split("/")[1];
   *     const count = Object.values(file.rules).reduce((sum, rule) => sum + rule.fixed, 0);
   *     return { ...fixed, [name]: (fixed[name] ?? 0) + count };
   *   },
   *   {} as Record<string, number>,
   * ));
   * ```
   */
  export function forEachFile<Findings extends boolean, ByFile extends boolean, Reduced>(
    selector: AstGrepSelector,
    rules: AstGrepHandler<Findings, ByFile>,
    reducer: (result: Reduced, output: AstGrepFileMatches, path: string) => ReducerReturn<Reduced>,
    initial: Reduced,
  ): Task<AstGrepReducedResult<Reduced, Findings, ByFile>>;

  /**
   * Runs `callback` once for every selected file, in parallel, in isolates.
   * The callback may be async. Returned values are collected into `outputs`.
   *
   * Write the callback inline, or import it from a file of the package
   * whose default export it is (`import migrate from "./scripts/migrate.ts"`);
   * the workflow body does not load that file, and the step runs again on
   * resume when the file, or a file it imports, changes. Variables from
   * outside an inline callback arrive as frozen copies and must be JSON;
   * assigning to them is a build error. Imports (`codemod/ast-grep`,
   * packages, files next to the workflow) are available inside.
   *
   * @example
   * ```ts
   * import { parse } from "codemod/ast-grep";
   *
   * const usages = await step(forEachFile({ language: "typescript", containing: "moment" }, (file) => {
   *   const found = parse(file).root().findAll({ rule: { pattern: 'import $X from "moment"' } });
   *   return found.length ? file.path : undefined;
   * }));
   * usages.outputs; // readonly string[]
   * ```
   */
  export function forEachFile<Returned>(
    selector: FileSelector,
    callback: (file: WorkflowFile) => Returned & NoInfer<CallbackReturn<Returned>>,
  ): Task<ForEachFileResult<Exclude<Awaited<Returned>, void | undefined>>>;
  /** Visits the files of the package's `targets.languages` (codemod.yaml). */
  export function forEachFile<Returned>(
    callback: (file: WorkflowFile) => Returned & NoInfer<CallbackReturn<Returned>>,
  ): Task<ForEachFileResult<Exclude<Awaited<Returned>, void | undefined>>>;
  /**
   * Runs `callback` on every selected file, as above, and folds what it
   * returns into one value with `reducer`, starting from `initial` (JSON),
   * as `Array#reduce` does. The step's result has that value as `reduced`,
   * in place of `outputs`: with many files, the outputs are never all held
   * at once.
   *
   * Each output is folded as its file finishes, in path order whatever
   * order files finish in, so the result is the same on every run. Files
   * that return nothing, or whose callback throws, are not folded. A
   * reducer that throws fails the step, and nothing the step's callbacks
   * changed is written. Write the reducer inline or import it from its
   * file, as callbacks are; it runs in an isolate of its own.
   *
   * @example
   * ```ts
   * const { reduced } = await step(forEachFile(
   *   "packages/*\/src/**\/*.ts",
   *   (file) => {
   *     const found = parse(file).root().findAll({ rule: { pattern: "var $A = $B" } });
   *     return found.length || undefined;
   *   },
   *   (counts, count, path) => {
   *     const name = path.split("/")[1];
   *     return { ...counts, [name]: (counts[name] ?? 0) + count };
   *   },
   *   {} as Record<string, number>,
   * ));
   * reduced; // Record<string, number>
   * ```
   */
  export function forEachFile<Returned, Reduced>(
    selector: FileSelector,
    callback: (file: WorkflowFile) => Returned & NoInfer<CallbackReturn<Returned>>,
    reducer: (
      result: Reduced,
      output: Exclude<Awaited<Returned>, void | undefined>,
      path: string,
    ) => ReducerReturn<Reduced>,
    initial: Reduced,
  ): Task<ReducedResult<Reduced>>;

  /**
   * What a `forEachFile` reducer may return: the result, as JSON, or a
   * promise of it. Anything else is marked with `NotJson`, as for callbacks.
   */
  export type ReducerReturn<Reduced> =
    | (Reduced & NoInfer<JsonCompatible<Reduced>>)
    | PromiseLike<Reduced & NoInfer<JsonCompatible<Reduced>>>;

  /**
   * What a `forEachFile` callback may return: JSON or nothing, or a promise
   * of either. Anything else is replaced by a `NotJson` marker that says why,
   * so the type error points at the returned value.
   */
  export type CallbackReturn<Returned> =
    Returned extends PromiseLike<infer Value>
      ? PromiseLike<JsonCompatible<Value>>
      : JsonCompatible<Returned>;

  /**
   * A result for tasks that do nothing in some runs: shell commands, agents
   * and skill installs in a dry run, git tasks without `--managed-git`.
   */
  export type Skippable<T> =
    | (T & { skipped?: false })
    | ({ skipped: true } & { [K in keyof T]?: undefined });

  export interface ShellOptions {
    /** Extra environment variables. */
    env?: Readonly<Record<string, string>>;
    /** Directory to run in, relative to the target (or absolute). Defaults to the target, or a file target's directory. */
    cwd?: string;
    /** Return the result of a command that exits with an error, instead of failing the step. */
    allowFailure?: boolean;
  }

  /** What a command printed, as text (the last 1 MiB of each), and how it exited. */
  export interface ShellResult {
    stdout: string;
    stderr: string;
    /** 0, unless `allowFailure` is set; -1 when a signal ended the command. */
    exitCode: number;
  }

  /** A value in a `shell` template: quoted as one word, or one word per item. */
  export type ShellValue = string | number | boolean | readonly (string | number | boolean)[];

  export type ShellTask = Task<Skippable<ShellResult>>;

  /**
   * Runs a shell command. It gets values through `env`; the workflow parses
   * what it needs from what the command prints. A command that exits with
   * an error fails the step, unless `allowFailure` is set.
   *
   * @example
   * await step("Install", shell("npm install"));
   * const { stdout } = await step("Detect", shell(`echo '{"major":19}'`));
   * JSON.parse(stdout); // { major: 19 }
   */
  export function shell(command: string, options?: ShellOptions): ShellTask;
  /**
   * Runs a shell command written as a template. Each value is quoted for the
   * shell, so a path with spaces stays one argument; the text around them is
   * taken as written, backslashes included.
   *
   * @example
   * await step("Find uses", shell`grep -rn ${name} src`);
   */
  export function shell(strings: TemplateStringsArray, ...values: ShellValue[]): ShellTask;
  /**
   * Options for a command written as a template.
   *
   * @example
   * await step("Build", shell({ cwd: "packages/app" })`npm run build`);
   */
  export function shell(
    options: ShellOptions,
  ): (strings: TemplateStringsArray, ...values: ShellValue[]) => ShellTask;

  /**
   * A header value for `http()`: the text, or `{ env: "NAME" }` to read it
   * from the environment when the request is sent. The run records the
   * name, never the value, so tokens stay out of the run's records.
   * @experimental
   */
  export type HttpHeaderValue = string | { env: string };

  /** @experimental */
  export interface HttpOptions {
    /** `"GET"` (the default), `"POST"`, `"PUT"`, `"PATCH"`, `"DELETE"`, ... */
    method?: string;
    headers?: Readonly<Record<string, HttpHeaderValue>>;
    /** The request body, as text. */
    body?: string;
    /** A JSON request body; sets `content-type: application/json`. Not with `body`. */
    json?: JsonValue;
    /** How long the request may take. Default: 30 seconds. */
    timeout?: Duration;
    /**
     * Return a 4xx or 5xx response as the step's result. Without it such a
     * response fails the step, so `retries` apply.
     */
    allowErrorStatus?: boolean;
    /**
     * `"skip"` (the default): a dry run sends nothing, logs the request it
     * would send, and gives `{ skipped: true }`. `"perform"`: send it in a
     * dry run too, for requests that only read.
     */
    dryRun?: "skip" | "perform";
  }

  /** @experimental */
  export interface HttpRequest extends HttpOptions {
    /** An `http://` or `https://` URL. */
    url: string;
  }

  /**
   * The response, as the run records it.
   * @experimental
   */
  export interface HttpResponse {
    status: number;
    statusText: string;
    /** `status` is 2xx. */
    ok: boolean;
    /** The URL that answered, after redirects. */
    url: string;
    /** Header names in lower case; repeated headers joined with ", ". */
    headers: Record<string, string>;
    /** The body as text (up to 10 MiB), or base64 when `bodyEncoding` says so. */
    body: string;
    /** Set when the body is not UTF-8 text. */
    bodyEncoding?: "base64";
    /** The parsed body, when the response says it is JSON. */
    json?: JsonValue;
  }

  /** @experimental */
  export type HttpTask = Task<Skippable<HttpResponse>>;

  /**
   * Sends an HTTP request, as a step: how a workflow reaches the network
   * (callbacks cannot). The response is recorded with the step, so a resumed
   * run gets it back without sending the request again. A dry run skips it
   * unless `dryRun: "perform"`. A 4xx or 5xx response fails the step unless
   * `allowErrorStatus` is set.
   *
   * @example
   * const release = await step("Latest release", http("https://api.github.com/repos/org/repo/releases/latest", {
   *   headers: { authorization: { env: "GITHUB_TOKEN" } },
   * }));
   * if (!release.skipped) console.log(release.json);
   *
   * await step("Notify", http({ url: hook, method: "POST", json: { done: true } }));
   * @experimental
   */
  export function http(url: string, options?: HttpOptions): HttpTask;
  /** @experimental */
  export function http(request: HttpRequest): HttpTask;

  /** What `forEachFile(selector, astGrep(rules))` gives. */
  export interface AstGrepResult {
    changes: FileChanges;
    /**
     * Matches of all the rules, across the selected files. With `repeat`,
     * the fixes of the passes that changed a file and the matches left after
     * the last.
     */
    matches: number;
    /** Files that could not be read or scanned. */
    failures: FileFailure[];
    /**
     * What each rule matched and fixed, added up over the selected files, by
     * rule id. Only rules with a match or a fix are listed; files in
     * `failures` are not counted. `astGrep(rules, { byFile: true })` also
     * gives the counts per file (`matchesByFile`).
     *
     * A resumed run replays steps as they were recorded: a step recorded by
     * a 2.0 prerelease has none, so check for it there.
     */
    matchesByRule: Record<string, AstGrepRuleCounts>;
  }

  /** What `forEachFile(selector, astGrep(rules, { findings: true }))` gives. */
  export interface AstGrepFindingsResult extends AstGrepResult {
    findings: AstGrepFindings;
  }

  /** What `astGrep(rules, { byFile: true })` adds to the result. */
  export interface AstGrepByFile {
    /**
     * What each rule matched and fixed, per file, in path order (paths
     * relative to the target). Only files and rules with a match or a fix
     * are listed; files in `failures` are not.
     */
    matchesByFile: AstGrepFileMatches[];
  }

  /**
   * The result of `astGrep` rules, with `findings` and `matchesByFile` when
   * they were asked for.
   */
  export type AstGrepResultOf<
    Findings extends boolean,
    ByFile extends boolean = false,
  > = (Findings extends true ? AstGrepFindingsResult : AstGrepResult) &
    (ByFile extends true ? AstGrepByFile : unknown);

  /** What `forEachFile(selector, astGrep(rules), reducer, initial)` gives. */
  export type AstGrepReducedResult<
    Reduced,
    Findings extends boolean = false,
    ByFile extends boolean = false,
  > = AstGrepResultOf<Findings, ByFile> & {
    reduced: Reduced;
  };

  /** One file's counts, by rule: an entry of `matchesByFile`, and what an `astGrep` reducer folds. */
  export interface AstGrepFileMatches {
    /** Relative to the target, with `/` separators. */
    path: string;
    /** By rule id; only rules with a match or a fix. */
    rules: Record<string, AstGrepRuleCounts>;
  }

  /** What one rule did to one file. */
  export interface AstGrepRuleCounts {
    /**
     * Matches on the first pass, whether fixed, without a fix, or skipped
     * (overlapping another fix). Not what is left after the fixes.
     */
    matched: number;
    /**
     * Fixes applied, over every pass that changed the file (with `repeat`,
     * a rule may fix more than it first matched, or only on a later pass).
     * In a dry run, the fixes it would apply.
     */
    fixed: number;
  }

  /** `astGrep(rules, { findings: true })`: the first matches, and how many more there were. */
  export interface AstGrepFindings {
    /**
     * At most 1000, in order of path, pass, language (as the rules first
     * name them), byte range, then rule id.
     */
    records: AstGrepFinding[];
    /** Records left out past the limit. */
    omitted: number;
  }

  /** One match of one pass over one file. */
  export interface AstGrepFinding {
    /** Relative to the target, with `/` separators. */
    path: string;
    ruleId: string;
    /**
     * Which pass, from 1. With `repeat`, each pass that changed the file is
     * listed, and the last, which changed nothing (what is left).
     */
    pass: number;
    /**
     * The language of the rule's scan. Within a pass the rules of each
     * language run one after another, each on the text the one before left.
     */
    language: string;
    /** UTF-8 byte offsets into the text that pass's scan of `language` read. */
    range: { start: number; end: number };
    /**
     * `"fixed"`: its fix was applied (planned, in a dry run). `"detected"`:
     * its rule has no fix. `"skipped"`: it has a fix that was not applied;
     * `reason` says why.
     */
    outcome: "fixed" | "detected" | "skipped";
    /**
     * Why a fix was skipped: `"overlapping-edit"`, it starts inside another
     * applied fix (of nested matches only the outer is fixed; `repeat` fixes
     * the inner on a later pass); `"no-change"`, the fix left the text as it
     * was.
     */
    reason?: "overlapping-edit" | "no-change";
  }

  /**
   * What an ast-grep rule matches: a pattern, a node kind, a regex, how the
   * node relates to others, or a combination. See https://ast-grep.github.io/reference/rule.html
   */
  export interface AstGrepRuleMatcher {
    /** Code to match, with `$NAME` metavariables; or `{ context, selector, strictness }`. */
    pattern?:
      | string
      | {
          context: string;
          selector?: string;
          strictness?: "cst" | "smart" | "ast" | "relaxed" | "signature";
        };
    /** A tree-sitter node kind, such as `"call_expression"`. */
    kind?: string;
    /** A Rust regular expression the node's text must match. */
    regex?: string;
    /** Which nth child of its parent the node is. */
    nthChild?:
      | number
      | string
      | { position: number | string; reverse?: boolean; ofRule?: AstGrepRuleMatcher };
    /** The node's range in the file. */
    range?: {
      start: { line: number; column: number };
      end: { line: number; column: number };
    };
    /** The node is inside a node matching this. */
    inside?: AstGrepRelation;
    /** The node has a descendant matching this. */
    has?: AstGrepRelation;
    /** The node comes after a sibling matching this. */
    follows?: AstGrepRelation;
    /** The node comes before a sibling matching this. */
    precedes?: AstGrepRelation;
    /** Every rule matches. */
    all?: readonly AstGrepRuleMatcher[];
    /** At least one rule matches. */
    any?: readonly AstGrepRuleMatcher[];
    /** The rule does not match. */
    not?: AstGrepRuleMatcher;
    /** A utility rule, by id (from `utils`). */
    matches?: string;
  }

  /** A relational rule (`inside`, `has`, `follows`, `precedes`). */
  export interface AstGrepRelation extends AstGrepRuleMatcher {
    /** How far to look: to the end, or until a node matching this. */
    stopBy?: "neighbor" | "end" | AstGrepRuleMatcher;
    /** The field of the parent the node is in, such as `"body"`. */
    field?: string;
  }

  /** A rewrite of a metavariable's text, for `fix`. */
  export type AstGrepTransformation =
    | string
    | {
        substring?: { source: string; startChar?: number; endChar?: number };
        replace?: { source: string; replace: string; by: string };
        convert?: {
          source: string;
          toCase:
            | "lowerCase"
            | "upperCase"
            | "capitalize"
            | "camelCase"
            | "snakeCase"
            | "kebabCase"
            | "pascalCase";
          separatedBy?: readonly string[];
        };
        rewrite?: { source: string; rewriters: readonly string[]; joinBy?: string };
      };

  /**
   * An ast-grep rule: what an ast-grep YAML rule file holds, as an object
   * (one per document). See https://ast-grep.github.io/reference/yaml.html
   */
  export interface AstGrepRule {
    id: string;
    /** The language of the files the rule is for, such as `"typescript"`. */
    language: string;
    rule: AstGrepRuleMatcher;
    /** The replacement, with `$NAME` metavariables, or how to expand the replaced range. */
    fix?:
      | string
      | {
          template: string;
          expandStart?: AstGrepRelation;
          expandEnd?: AstGrepRelation;
        };
    /** Further rules each metavariable must match. */
    constraints?: Readonly<Record<string, AstGrepRuleMatcher>>;
    /** Rules other rules use with `matches`. */
    utils?: Readonly<Record<string, AstGrepRuleMatcher>>;
    /** New metavariables computed from others, for `fix`. */
    transform?: Readonly<Record<string, AstGrepTransformation>>;
    /** Rules `transform`'s `rewrite` applies. */
    rewriters?: readonly (Omit<AstGrepRule, "language"> & { language?: string })[];
    severity?: "hint" | "info" | "warning" | "error" | "off";
    message?: string;
    note?: string;
    url?: string;
    /** Globs of the files the rule is for. */
    files?: readonly string[];
    /** Globs of the files the rule is not for. */
    ignores?: readonly string[];
    labels?: Readonly<Record<string, { style: "primary" | "secondary"; message?: string }>>;
    metadata?: Readonly<Record<string, JsonValue>>;
  }

  /** One rule or several, as `astGrep` takes them and as an imported YAML file gives them. */
  export type AstGrepRules = AstGrepRule | readonly AstGrepRule[];

  /** `astGrep(rules, options)`, imported from `codemod/ast-grep`. */
  export interface AstGrepOptions {
    /**
     * Run the rules again on the text they fixed, until it no longer
     * changes: `true` makes up to 10 passes over each file, a number at most
     * that many. Of overlapping matches (`console.log(console.log(x))`) one
     * pass fixes the outer one, so the inner one needs another pass. Passes
     * run on the text in memory, so a dry run shows the same result. A file
     * still changing after the last pass is a failure and is left as it was
     * (a fix may match its own output).
     */
    repeat?: boolean | number;
    /**
     * List the matches in the step's result as `findings`: each with its
     * file, rule, pass, byte range and whether it was fixed, detected (no
     * fix) or skipped. Capped at 1000 records (the count past it is
     * `omitted`). Without it the result only has the counts.
     */
    findings?: boolean;
    /**
     * List each file's counts in the step's result as `matchesByFile`: per
     * file, what each rule matched and fixed. Without it the result has the
     * counts per rule (`matchesByRule`), so a step over many files records
     * a result the size of its rules. A reducer gets each file's counts
     * either way.
     */
    byFile?: boolean;
  }

  /** @experimental */
  export type ShardMethod =
    | {
        type: "directory" | "codeowner";
        /** Target number of files per shard. */
        maxFilesPerShard: number;
        /** Trailing shards smaller than this are merged into the previous one. */
        minShardSize?: number;
      }
    | {
        /**
         * A shard function: it receives a `ShardInput` and returns
         * `ShardResult[]`. Written inline, or imported from a file of the
         * package whose default export it is; it runs in its own isolate,
         * as callbacks do.
         */
        function: ShardFunction;
      };

  /**
   * A shard function, written inline or as a file's default export.
   * @experimental
   */
  export type ShardFunction = (
    input: ShardInput,
  ) => readonly ShardResult[] | PromiseLike<readonly ShardResult[]>;

  /** @experimental */
  export interface ShardOptions {
    method: ShardMethod;
    /** Directory to scan, relative to the target. */
    target?: string;
    /**
     * Which files under `target` are eligible: a glob, a list of globs, or
     * `{ include, exclude, language }`. Without it, the files of the
     * package's `targets.languages`; built-in methods without `files` or
     * `filter` take every file under `target`.
     */
    files?: Globs | { include?: Globs; exclude?: Globs; language?: string };
    /**
     * Keeps the eligible files it returns `true` for, for example those the
     * codemod would change. A `forEachFile` callback, written inline or
     * imported, run on each file; what it does to the file is not kept.
     */
    filter?: (file: WorkflowFile) => boolean | undefined | PromiseLike<boolean | undefined>;
    /** An earlier result of this step, so existing assignments are kept. */
    previous?: readonly ShardResult[];
  }

  /**
   * Splits files into groups ("shards"), for example one per directory or
   * code owner.
   *
   * @experimental
   *
   * @example
   * ```ts
   * import wouldChange from "./scripts/would-change.ts";
   *
   * const shards = await step(shard({
   *   method: { type: "directory", maxFilesPerShard: 20 },
   *   target: "./src",
   *   files: { language: "tsx" },
   *   filter: wouldChange,
   * }));
   * ```
   */
  export function shard(options: ShardOptions): Task<ShardResult[]>;

  /** Runs another codemod package (registry name or local path) as part of this step. */
  export function codemod(
    source: string,
    options?: { params?: Readonly<Record<string, unknown>> },
  ): Task<{ output: JsonValue }>;

  /**
   * Waits for a person to approve. Interactive runs ask; with `--no-interactive`
   * the run pauses here until `codemod workflow resume --id <id> --approve`.
   */
  export function approval(message: string): Task<{ approved: true }>;

  /** @experimental Options for `commitChanges()`. */
  export interface CommitOptions {
    /**
     * `"error"` (the default) throws when two of the commit's edits overlap;
     * `"first-wins"` keeps the first and drops the ones it covers.
     */
    overlaps?: "error" | "first-wins";
    /**
     * Whether each edited file must parse as well as before (default
     * `true`): a new syntax error throws, and keeps nothing.
     */
    check?: boolean;
  }

  /**
   * Keeps edits in any file of the target (from `node.replace()`,
   * `codemod/ast-edit`, or a lookup's nodes) and whole-file changes
   * (`createFile`, `moveFile`, `deleteFile` from `codemod/files`) for the
   * end of the step. A commit is all or nothing: an overlap, a new syntax
   * error, an edit to a file it deletes, a missing file or a path outside the
   * target throws, and none of it is kept. Edits are on the files as the step
   * started; edits to a file the commit moves land at its new path.
   *
   * At the end of the step, every callback's commits are merged, with what
   * callbacks did through `file`: the same edit counts once, insertions at
   * one point are all kept in file order, and the same new file counts once.
   * When two callbacks' changes really clash (overlapping edits, a file one
   * writes with `file.write` and another edits, different text for one new
   * file), both callbacks fail, naming the file and the other callback, and
   * everything else is written. With `concurrency`, a batch of callbacks
   * shares its commits: one of them failing keeps them all out.
   *
   * Inside a function step, a forEachFile callback or its reducer. Git's
   * commit is `commit` from `codemod/git`.
   *
   * ```ts
   * import { commitChanges } from "codemod/workflow";
   * import { parse } from "codemod/ast-grep";
   * import { moveFile } from "codemod/files";
   * import { symbols } from "codemod/semantic";
   *
   * forEachFile({ include: "src/**\/*.ts" }, (file) => {
   *   const root = parse(file).root();
   *   const name = root.find("export function fetchUser($$$) { $$$ }")?.field("name");
   *   if (!name) return;
   *   // The declaration and every use, in any file, or none of them.
   *   const uses = symbols("typescript").references.get(name) ?? [];
   *   commitChanges([
   *     moveFile(file.path, file.path.replace(/\.ts$/, ".mts")),
   *     name.replace("loadUser"),
   *     ...uses.map((use) => use.node.replace("loadUser")),
   *   ]);
   * });
   * ```
   *
   * @experimental
   */
  export function commitChanges(
    changes: ReadonlyArray<CommitChange>,
    options?: CommitOptions,
  ): void;

  /**
   * What `commitChanges()` takes: an `Edit` from `codemod/ast-grep` or
   * `codemod/ast-edit`, or a `FileChange` from `createFile`, `moveFile` or
   * `deleteFile` in `codemod/files`.
   *
   * @experimental
   */
  export type CommitChange =
    | { readonly startPos: number; readonly endPos: number; readonly insertedText: string }
    | { readonly op: "create"; readonly path: string; readonly text: string }
    | { readonly op: "move"; readonly from: string; readonly to: string }
    | { readonly op: "delete"; readonly path: string };

  /**
   * Asks a person to pick one of `options`; the step's result is the option
   * picked. Interactive runs ask; unattended runs (`--no-interactive`,
   * `--control stdio`) take `default`, else the first option. Recorded like
   * any step, so a resume does not ask again.
   *
   * @experimental
   * @example
   * ```ts
   * const mode = await step("Mode", choose("How should we migrate?", ["codemod", "agent"]));
   * ```
   */
  export function choose<const Option extends string>(
    message: string,
    options: readonly Option[],
    opts?: { default?: NoInfer<Option> },
  ): Task<Option>;

  /** What `fail()` takes besides its message. */
  export interface FailOptions {
    /**
     * What the run reports as its output, as if the workflow had returned it:
     * in `run_finished.output` (`--format jsonl`), `codemod workflow status`,
     * and `runWorkflow(...).output`. Must be JSON.
     */
    readonly output?: JsonValue;
    /** The CLI's exit code: an integer from 1 to 125. Default 2, as when files failed. */
    readonly exitCode?: number;
  }

  /**
   * Ends the run as failed, keeping `options.output` as the run's output and
   * exiting with `options.exitCode` (default 2). For a check that reports what
   * it found and still fails CI:
   *
   * ```ts
   * if (report.checks.some((check) => check.status === "fail")) {
   *   fail("2 checks failed", { output: report });
   * }
   * return report;
   * ```
   *
   * It throws a {@link WorkflowFailure}. Call it from the workflow body: like
   * `step()`, it cannot be used inside a step or `forEachFile` callback.
   */
  export function fail(message: string, options?: FailOptions): never;

  /** What `fail()` throws: the run ends as failed with this output and exit code. */
  export class WorkflowFailure extends Error {
    readonly output: JsonValue | null;
    readonly exitCode: number;
  }

  /** A step failed. */
  export class StepError extends Error {
    readonly label: string;
  }

  /** The run was canceled. */
  export class CanceledError extends Error {}

  /** The run is paused at an approval. */
  export class AwaitingApprovalError extends Error {}

  /** Files a `repo` lookup walks: globs relative to the target. */
  export interface RepoScope {
    /** Files to look in (default: every JS/TS/Python file; for `grep`, every file). */
    readonly glob?: string | readonly string[];
    /** More globs to leave out, besides `node_modules` and `.git`. */
    readonly exclude?: string | readonly string[];
  }

  /** What `repo.grep` takes besides its pattern. */
  export interface RepoGrepOptions extends RepoScope {
    /** Treat the pattern as a regular expression (default: plain text). */
    readonly regex?: boolean;
    readonly ignoreCase?: boolean;
    /** The most lines to return (default 200); `total` counts them all. */
    readonly max?: number;
  }

  /** A line `repo.grep` matched. */
  export interface RepoGrepMatch {
    readonly path: string;
    /** 1-based. */
    readonly line: number;
    /** The line, trimmed, at most 200 characters. */
    readonly text: string;
  }

  /** What `repo.def`, `repo.refs` and `repo.callers` take besides the query. */
  export interface RepoLookupOptions extends RepoScope {
    /** The most rows to return (default 1000); `meta.total` counts them all. */
    readonly max?: number;
  }

  /** A place `repo.def`, `repo.refs` or `repo.callers` found. */
  export interface RepoLookupRow {
    readonly path: string;
    /** 1-based. */
    readonly line: number;
    /** 1-based. */
    readonly col: number;
    /** The line, trimmed. */
    readonly text: string;
    /**
     * `repo.def`: the declaration's syntax kind by name (`function_declaration`,
     * ...), or `same-file`, `other-file` or `import-binding` at a location.
     * `repo.refs`/`repo.callers`: `definition`, `import`, `export`, `call`,
     * `jsx`, `extends`, `type`, `decorator` or `ref`; `text` and `text-call`
     * for whole-word text matches, when the analysis found none.
     */
    readonly kind: string;
    /** The function a call is in (`Class.method`, or `<module>`). */
    readonly caller?: string;
    /** The local name of an aliased import (`import { x as alias }`). */
    readonly alias?: string;
    /** How a reference was reached, e.g. `alias y` for a use of a Python alias. */
    readonly via?: string;
    /** Which declaration (`path:line`) it refers to, when the name has several. */
    readonly of?: string;
    /** `repo.def` at a location: the name the definition is exported under. */
    readonly exportName?: string | null;
  }

  /** How a `repo` lookup was answered. */
  export interface RepoLookupMeta {
    readonly query: string;
    readonly by: "name" | "location";
    /** The declarations looked up (by name), or the identifier at the location. */
    readonly declarations: readonly JsonValue[];
    /** Rows found, before `max`. */
    readonly total: number;
    /** How far the answer reaches, e.g. `cross-file (semantic)`. */
    readonly scope: string;
    /** What the answer may miss, and why. */
    readonly notes: readonly string[];
  }

  /** One declaration in `repo.outline`. */
  export interface RepoOutlineEntry {
    readonly line: number;
    /** 0 at the top level, 1 for a class member. */
    readonly depth: number;
    readonly kind: string;
    readonly name: string;
    /** The declaration's first line. */
    readonly text: string;
  }

  /**
   * Lookups over the target from the workflow body, each one step (recorded,
   * replayed on resume, shown in the run's events). JavaScript, TypeScript and
   * Python; `grep` reads any text file. Paths are relative to the target, and
   * `node_modules` and `.git` are left out. A query is a name (`"fetchUser"`) or
   * a place, `"src/app.ts:12"`, `"src/app.ts:12:8"` or `"src/app.ts:12:fetchUser"`.
   *
   * ```ts
   * const sites = await repo.callers("fetchUser");
   * const todos = await repo.grep("TODO", { glob: "src/**" });
   * ```
   *
   * Call them from the workflow body, not inside a step or `forEachFile`
   * callback. On the Node.js host `refs`, `callers` and `def` at a place need
   * the codemod CLI, as `codemod/semantic` does.
   */
  export const repo: {
    /**
     * Where a name is declared (function, class, method, variable, interface,
     * type, enum), by name: syntax only, every file. At a place it follows
     * imports to the declaration (semantic).
     */
    def(
      query: string,
      options?: RepoLookupOptions,
    ): Promise<RepoLookupRow[] & { readonly meta: RepoLookupMeta }>;
    /**
     * Every reference to a symbol across files (semantic: follows imports,
     * aliases, re-exports and barrels; skips unrelated locals of the same name).
     */
    refs(
      query: string,
      options?: RepoLookupOptions,
    ): Promise<RepoLookupRow[] & { readonly meta: RepoLookupMeta }>;
    /** References in call position (`f()`, `obj.f()`, `new F()`, `<F />`), with the calling function. */
    callers(
      query: string,
      options?: RepoLookupOptions,
    ): Promise<RepoLookupRow[] & { readonly meta: RepoLookupMeta }>;
    /** The declarations of one file, classes with their members. */
    outline(path: string): Promise<RepoOutlineEntry[]>;
    /** Matching lines across files, sorted by path and line. */
    grep(
      pattern: string,
      options?: RepoGrepOptions,
    ): Promise<RepoGrepMatch[] & { readonly total: number; readonly truncated: boolean }>;
  };
}

/**
 * A YAML file, imported as its content: `import rules from "./rules.yaml"`.
 * A file with several documents (`---`) gives an array of them. Typed for
 * ast-grep rule files, which is what workflows import YAML for.
 */
declare module "*.yaml" {
  const content: import("codemod:workflow").AstGrepRules;
  export default content;
}

declare module "*.yml" {
  const content: import("codemod:workflow").AstGrepRules;
  export default content;
}
