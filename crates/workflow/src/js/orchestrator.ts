// The workflow orchestrator: step(), replay, test plans and the task
// builders that make up `codemod/workflow`. It holds no host globals, so the
// same code runs in the engine's QuickJS context and in Node.js or Bun.
//
// `createRuntime(host)` returns the module's exports for one run, and what
// the host drives (`Runtime`): `replayNext()`, `close()` and `isClosed()`.
//
// This file is TypeScript that only needs its types removed. The engine
// strips them when it loads the file; the npm package builds it with tsc.

// ----------------------------------------------------------------- JSON ---

/** A JSON value: what steps record and tasks are described in. */
export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

// ------------------------------------------------------- the run's records ---

/** `"partial"`: the step finished, but some of its files failed. */
export type StepStatus =
  | "started"
  | "skipped"
  | "succeeded"
  | "partial"
  | "failed"
  | "canceled"
  | "awaiting-approval"
  | "rejected"
  | "waiting";

/**
 * One step as the run store keeps it: `StepRecord` in
 * `crates/state/src/run_store.rs`, which reads and writes this JSON.
 */
export interface StepRecord {
  /** The step's place in the run's list of steps; it keeps it across resumes. */
  position: number;
  label: string;
  /** Canonical form of the step's label and task: what makes it this step. */
  key: string;
  status: StepStatus;
  result?: Json;
  error?: string | null;
  /** When a successful step finished, in milliseconds since the epoch. */
  finishedAt?: number | null;
  /** The order in which the run's steps finished. */
  seq?: number | null;
  /** The step did not run: a test gave its result. */
  given?: boolean;
  /** When a `sleep` or `waitForEvent` step began to wait. */
  since?: number | null;
  /** How many times the step ran, when retries made that more than once. */
  attempts?: number | null;
  /** For a step that works on files: how many of its files failed, of how many. */
  files?: FileCount | null;
}

/** `FileCount` in `crates/state/src/run_store.rs`. */
export interface FileCount {
  failed: number;
  total: number;
}

/** What a step is asked to do, as the host receives it: JSON with a `kind`. */
export type TaskContent = { kind: string } & Record<string, unknown>;

/** A function given to a host that runs callbacks in place. */
// eslint-disable-next-line typescript-eslint/no-explicit-any -- any function at all
export type Callback = (...args: any[]) => unknown;

/** `host.start(request)`: `HostRequest` in `crates/workflow/src/run.rs`. */
export interface StartRequest {
  position: number;
  label: string;
  task: TaskContent;
  /** The step's function, on hosts that run callbacks in place. */
  fn?: Callback;
  /** A `forEachFile` step's reducer, on hosts that run callbacks in place. */
  reducer?: Callback;
  /** How long the task may run, from the step's `timeout`. */
  timeoutMs?: number;
  /** When the step began to wait (`sleep`, `waitForEvent`). */
  since?: number;
  /**
   * Other steps were still running when this one was issued. Managed git
   * steps share one checkout, so the engine refuses them then.
   */
  alongside?: boolean;
}

/** What a task resolves to: `TaskOutcome` in `crates/workflow/src/tasks/mod.rs`. */
export interface Outcome {
  result?: Json;
  /** Set when some of the task's files failed: how many, as a message. */
  partial?: string;
  /** With `partial`: how many files failed, of how many. */
  files?: FileCount;
}

/** `host.event(event)`: `HostEvent` in `crates/workflow/src/run.rs`. */
export type StepEvent =
  | {
      type: "stepStarted" | "stepReplayed" | "stepSkipped";
      position: number;
      label: string;
      /** The step's task kind (`forEachFile`, `approval`, ...). */
      kind?: string;
    }
  | {
      type: "stepRetrying";
      position: number;
      label: string;
      /** The attempt that failed, counting from 1. */
      attempt: number;
      attempts: number;
      error: string;
    };

/** How a test runs a workflow; steps are matched by label. */
export interface TestPlan {
  /** Stop after this step. */
  until?: string;
  /** Results for steps that should not run. */
  given?: Record<string, Json>;
}

/** What runs the orchestrator: the engine's QuickJS context, or Node.js. */
export interface Host {
  /** Steps recorded by earlier executions of the run. */
  history(): StepRecord[];
  /** Persist one step's outcome; `ms` is how long it took. */
  record(entry: StepRecord, ms: number): void;
  event(event: StepEvent): void;
  /** Whether a step about to start must not, because the run was asked to stop. */
  canceled(): boolean;
  /** Run a task. Rejects with `{ name, message }`. */
  start(request: StartRequest): Promise<Outcome>;
  /** Evaluate a workflow.yaml `${{ }}` expression. */
  evaluate(kind: string, expression: string, scope: unknown): unknown;
  /**
   * A fingerprint of `text` keyed by a key the run's records never hold:
   * what a step key keeps in place of a nested codemod's parameters.
   */
  fingerprint(text: string): string;
  /** The real time, for step records. */
  now(): number;
  /** Move the body's clock forward. */
  advanceClock(ms: number): void;
  /** `{ until?, given? }` when the run is a test. */
  testPlan(): TestPlan | null;
  /** The test's `until` step has started. */
  stop(): void;
  /** A replayed step waits for `replayNext()`. */
  wake?(): void;
  /**
   * Identifies a callback given as a function. Hosts without it need the
   * build to extract callbacks.
   */
  callbackId?(fn: Callback): string;
}

// --------------------------------------------------------------- errors ---

export class StepError extends Error {
  declare readonly label: string;

  constructor(label: string, cause: unknown) {
    super(`step '${label}' failed: ${messageOf(cause)}`);
    this.name = "StepError";
    this.label = label;
  }
}

export class CanceledError extends Error {
  constructor(message = "the run was canceled") {
    super(message);
    this.name = "CanceledError";
  }
}

export class AwaitingApprovalError extends Error {
  constructor(message?: string) {
    super(message);
    this.name = "AwaitingApprovalError";
  }
}

/** An approval was rejected: the run ends as rejected. */
export class RejectedError extends Error {
  constructor(message?: string) {
    super(message);
    this.name = "RejectedError";
  }
}

/**
 * Thrown by `fail()`: the run ends as failed, with this output and exit code.
 * Hosts read `output` and `exitCode` when the body rejects with it (by name, as
 * errors cross realms).
 */
export class WorkflowFailure extends Error {
  declare readonly output: Json;
  declare readonly exitCode: number;

  constructor(message: string, output: Json, exitCode: number) {
    super(message);
    this.name = "WorkflowFailure";
    this.output = output;
    this.exitCode = exitCode;
  }
}

/** The exit code of a run that `fail()` ended, unless it gives one. */
export const FAIL_EXIT_CODE = 2;

/** Ends the run as failed, keeping `output` as its output. See `fail` in `codemod/workflow`. */
export function fail(
  message: string,
  options: { output?: unknown; exitCode?: unknown } = {},
): never {
  if (typeof message !== "string") throw new TypeError("fail() takes a message string first");
  const output = options.output === undefined ? null : options.output;
  checkJson(output, "fail()'s output");
  const exitCode = options.exitCode === undefined ? FAIL_EXIT_CODE : options.exitCode;
  if (
    typeof exitCode !== "number" ||
    !Number.isInteger(exitCode) ||
    exitCode < 1 ||
    exitCode > 125
  ) {
    throw new TypeError(
      `fail()'s exitCode must be an integer from 1 to 125, not ${JSON.stringify(exitCode)}`,
    );
  }
  throw new WorkflowFailure(message, output, exitCode);
}

// ---------------------------------------------------------------- tasks ---

const TASK = Symbol.for("codemod.workflow.task");

/** The files a `forEachFile` step visits, as the engine receives it. */
export interface Selector {
  /** Absent: the language's files. An empty list picks none. */
  include?: string[];
  exclude: string[];
  language?: string;
  containing?: string;
  concurrency?: number;
  semanticAnalysis?: Json;
  capabilities?: string[];
}

/** A callback the build extracted, or one given as a function. */
export interface Extracted {
  id: string;
  /** The outside values an extracted callback uses, read when its step is called. */
  captures?: () => Json;
  fn?: Callback;
}

/** What the build puts in place of an extracted callback. */
export interface CallbackReference {
  __flowCallback: string;
  captures: () => Json;
  /** On hosts that run callbacks in place: the function itself. */
  fn?: Callback;
}

export interface ForEachFileTask {
  readonly [TASK]: "forEachFile";
  readonly selector: Selector;
  readonly callback: Extracted;
  /** `forEachFile(selector, callback, reducer, initial)`: folds the outputs into one value. */
  readonly reducer?: Reducer;
}

/** A `forEachFile` reducer and the value it starts from. */
export interface Reducer {
  readonly callback: Extracted;
  readonly initial: Json;
}

export interface HostTask {
  readonly [TASK]: "host";
  readonly content: TaskContent;
  /** `forEachFile(selector, astGrep(rules), reducer, initial)`: folds each file's counts. */
  readonly reducer?: Reducer;
  /**
   * Functions the engine runs in isolates, by the field of `content` they
   * go in (`shard`'s `method.function` and `filter`); their captures are
   * read when the step starts.
   */
  readonly callbacks?: Readonly<Record<string, Extracted>>;
}

export interface DependencyGraphTask {
  readonly [TASK]: "dependencyGraph";
  readonly lockfiles: string[] | undefined;
  readonly callback: Extracted;
}

export type Task = ForEachFileTask | DependencyGraphTask | HostTask;

const HANDLER = Symbol.for("codemod.workflow.handler");

/**
 * What `astGrep(rules)` makes: not a task, but what `forEachFile` runs on
 * each selected file in place of a callback.
 */
export interface AstGrepHandler {
  readonly [HANDLER]: "astGrep";
  readonly rules: Json[];
  /** Passes over each file at most; more than one repeats until nothing changes. */
  readonly repeat?: number;
  /** `astGrep(rules, { findings: true })`: the step's result lists findings, capped. */
  readonly findings?: true;
  /** `astGrep(rules, { byFile: true })`: the step's result lists each file's counts. */
  readonly byFile?: true;
}

/** Passes `astGrep(rules, { repeat: true })` makes over a file at most. */
const REPEAT_PASSES = 10;

/** A length of time: milliseconds, or a string such as "30s" or "10m". */
export type Duration = number | string;

/** `step(..., options)`: how to run a step. */
export interface StepOptions {
  retries?: number;
  retryDelay?: Duration;
  timeout?: Duration;
}

/**
 * The task builders (`forEachFile`, `shell`, `shard`, ...). They only describe
 * work, so they need no run. `options.callbackId(fn)` lets callbacks be given
 * as functions, for hosts that run them in place.
 */
export function createTasks(options: Pick<Host, "callbackId"> = {}) {
  /** Inserted by the build in place of an extracted callback. */
  function __callback(id: string, captures: () => Json): CallbackReference {
    return { __flowCallback: id, captures };
  }

  /**
   * Inserted by the Node.js host's build in place of an imported
   * `forEachFile` callback: the function, which runs in place, with the id
   * the build gave it, which changes with its file and the files it imports.
   */
  function __importedCallback(id: string, fn: Callback): CallbackReference {
    return { __flowCallback: id, captures: () => ({}), fn };
  }

  /** A callback the build extracted, or one given as a function on hosts that run them in place. */
  function callbackOf(value: unknown): Extracted | null {
    if (isRecord(value) && typeof value.__flowCallback === "string") {
      const fn = typeof value.fn === "function" ? (value.fn as Callback) : undefined;
      return {
        id: value.__flowCallback,
        captures: value.captures as Extracted["captures"],
        ...(fn ? { fn } : {}),
      };
    }
    if (typeof value === "function" && typeof options.callbackId === "function") {
      const fn = value as Callback;
      return { id: options.callbackId(fn), fn };
    }
    return null;
  }

  /**
   * Run a callback, or `astGrep(...)` rules, on every selected file. With a
   * reducer (`forEachFile(selector, callback, reducer, initial)`), what the
   * callback returns is folded into one value, in path order, as files
   * finish: the step's result has `reduced` instead of `outputs`. With
   * `astGrep(...)`, the reducer folds each file's `matchesByFile` entry.
   */
  function forEachFile(
    selector: unknown,
    callback?: unknown,
    ...reduce: unknown[]
  ): ForEachFileTask | HostTask {
    if (callback === undefined && (callbackOf(selector) || isHandler(selector))) {
      callback = selector;
      selector = undefined;
    }
    if (isHandler(callback)) {
      return astGrepFiles(selector, callback, reduce.length ? reducerOf(reduce) : undefined);
    }
    const extracted = callbackOf(callback);
    if (!extracted) {
      throw new TypeError(
        typeof callback === "function"
          ? "forEachFile: the callback was not extracted by the build; run the workflow through the codemod-workflow build"
          : "forEachFile takes a callback, written inline as a function or imported from its file, or astGrep(...)",
      );
    }
    return Object.freeze({
      [TASK]: "forEachFile" as const,
      selector: normalizeSelector(selector),
      callback: extracted,
      ...(reduce.length ? { reducer: reducerOf(reduce, extracted) } : {}),
    });
  }

  /**
   * `forEachFile`'s reducer and initial value, checked. `callback` is the
   * step's callback; `astGrep(...)` has none.
   */
  function reducerOf([reducer, initial, ...rest]: unknown[], callback?: Extracted): Reducer {
    if (rest.length) {
      throw new TypeError(
        "forEachFile takes a selector, a callback, and optionally a reducer and its initial value",
      );
    }
    const extracted = callbackOf(reducer);
    if (!extracted) {
      throw new TypeError(
        typeof reducer === "function"
          ? "forEachFile: the reducer was not extracted by the build; run the workflow through the codemod-workflow build"
          : "forEachFile's reducer must be a function, (result, output, path) => result, written inline or imported from its file",
      );
    }
    // Both run in place, or both in isolates.
    if (callback && !extracted.fn !== !callback.fn) {
      throw new TypeError(
        "forEachFile: the reducer was not extracted by the build like the callback; run the workflow through the codemod-workflow build",
      );
    }
    if (initial === undefined) {
      throw new TypeError(
        "forEachFile: a reducer needs an initial value: forEachFile(selector, callback, reducer, initial)",
      );
    }
    checkJson(initial, "forEachFile: the reducer's initial value");
    return { callback: extracted, initial };
  }

  /**
   * `forEachFile(selector, astGrep(rules))`: the engine's ast-grep task,
   * which applies the rules to the selected files without running any
   * JavaScript per file. The selector picks files with `include`, `exclude`
   * and `containing`; the rules name their languages, and without `include`
   * the files of those languages are selected.
   */
  function astGrepFiles(selector: unknown, handler: AstGrepHandler, reducer?: Reducer): HostTask {
    const { include, exclude, language, containing, ...forCallbacks } = normalizeSelector(selector);
    const field = Object.keys(forCallbacks)[0];
    if (field !== undefined) {
      throw new TypeError(`forEachFile: selector.${field} is for callbacks, not for astGrep(...)`);
    }
    if (language !== undefined) {
      throw new TypeError(
        "forEachFile: the rules of astGrep(...) name their languages; select files with globs",
      );
    }
    const task = hostTask("astGrep", {
      rules: handler.rules,
      repeat: handler.repeat,
      findings: handler.findings,
      byFile: handler.byFile,
      include: include?.length ? include : undefined,
      exclude: exclude.length ? exclude : undefined,
      containing,
    });
    return reducer ? Object.freeze({ ...task, reducer }) : task;
  }

  /**
   * Read the target's lockfiles into one dependency graph and run `callback`
   * with a live handle on it, in its own isolate. Only what the callback
   * returns is recorded.
   */
  function dependencyGraph(...args: unknown[]): DependencyGraphTask {
    // `dependencyGraph(callback)` or `dependencyGraph(options, callback)`.
    const [options, callback] = args.length < 2 ? [undefined, args[0]] : args;
    const extracted = callbackOf(callback);
    if (!extracted || extracted.fn) {
      throw new TypeError(
        "dependencyGraph: the callback was not extracted by the build; run the workflow through the codemod-workflow build",
      );
    }
    const { lockfiles, ...rest } = isRecord(options) ? options : {};
    const unknown = Object.keys(rest);
    if (unknown.length) throw new TypeError(`dependencyGraph: unknown option '${unknown[0]}'`);
    return Object.freeze({
      [TASK]: "dependencyGraph" as const,
      lockfiles:
        lockfiles === undefined ? undefined : globs(lockfiles, "lockfiles", "dependencyGraph: "),
      callback: extracted,
    });
  }

  /**
   * Run a shell command: `shell(command, options?)`, or as a tagged
   * template, ``shell`grep -r ${pattern} src` ``, where each value is quoted
   * for the shell. ``shell(options)`...` `` gives the template options.
   */
  function shell(command: unknown, ...rest: unknown[]): HostTask | ShellTag {
    if (isTemplateStrings(command)) return shellTemplate({}, command, rest);
    if (typeof command === "string") {
      return hostTask("shell", { ...(rest[0] as object | undefined), command });
    }
    if (isRecord(command) && rest.length === 0) {
      const options = command;
      return (strings: TemplateStringsArray, ...values: unknown[]) => {
        if (!isTemplateStrings(strings)) {
          throw new TypeError("shell(options) is used as a tag: shell(options)`command`");
        }
        return shellTemplate(options, strings, values);
      };
    }
    throw new TypeError("shell: expected a command, shell`command`, or shell(options)`command`");
  }

  function shellTemplate(
    options: object,
    strings: TemplateStringsArray,
    values: unknown[],
  ): HostTask {
    // The text as written, backslashes included: it is shell, not JavaScript.
    let command = strings.raw[0] ?? "";
    values.forEach((value, index) => {
      command += shellQuote(value, index) + (strings.raw[index + 1] ?? "");
    });
    // The quoting is POSIX: the engine refuses to run it in cmd (Windows).
    if (values.length > 0) return hostTask("shell", { ...options, command, interpolated: true });
    return hostTask("shell", { ...options, command });
  }

  /**
   * Split files into shards: `shard({ method, target, files, filter,
   * previous })`. `method` is built in (`{ type, maxFilesPerShard }`) or a
   * function (`{ function }`), and `filter` a per-file callback; both are
   * written inline or imported, and run in isolates, as callbacks do.
   */
  function shard(options: unknown): HostTask {
    if (!isRecord(options)) throw new TypeError("shard takes options: shard({ method, ... })");
    const known = new Set(["method", "target", "files", "filter", "previous"]);
    for (const key of Object.keys(options)) {
      if (key === "jssg" || key === "filePattern") {
        throw new TypeError(
          key === "jssg"
            ? "shard's jssg was removed: give a filter, filter: (file) => ..., that keeps the files it returns true for"
            : 'shard\'s filePattern was removed: select files with files: "**/*.ts" (or a selector object)',
        );
      }
      if (!known.has(key)) throw new TypeError(`shard: unknown option '${key}'`);
    }
    const { method, files, filter, ...rest } = options;
    const callbacks: Record<string, Extracted> = {};
    const extracted = (value: unknown, what: string): Extracted => {
      const callback = callbackOf(value);
      if (!callback || callback.fn) {
        throw new TypeError(
          typeof value === "function"
            ? `${what} was not extracted by the build: run the workflow with the codemod CLI, or with runWorkflow(path) from codemod/host or codemod/testing`
            : `${what} takes a function, written inline or imported from its file`,
        );
      }
      return callback;
    };
    if (!isRecord(method)) {
      throw new TypeError(
        "shard: method must be { type, maxFilesPerShard } or { function }, written inline",
      );
    }
    let content: Record<string, unknown> = { ...rest, method };
    if ("function" in method) {
      callbacks["method.function"] = extracted(method.function, "shard's method.function");
      const { function: _, ...others } = method;
      content.method = others;
    }
    if (filter !== undefined) callbacks.filter = extracted(filter, "shard's filter");
    if (files !== undefined) {
      const { include, exclude, language, ...forCallbacks } = normalizeSelector(files);
      const field = Object.keys(forCallbacks)[0];
      if (field !== undefined) throw new TypeError(`shard: files.${field} is for forEachFile`);
      content = { ...content, files: withoutUndefined({ include, exclude, language }) };
    }
    const task = hostTask("shard", content);
    return Object.freeze({ ...task, callbacks });
  }

  /**
   * An HTTP request, as a step: `http(url, options?)` or `http({ url, ... })`.
   * Callbacks have no network; this is how a workflow talks to one. The
   * response is recorded with the step, so a resumed run gets it back
   * without sending the request again.
   */
  function http(request: unknown, options?: unknown): HostTask {
    let fields: Record<string, unknown>;
    if (typeof request === "string") {
      if (options !== undefined && (!isRecord(options) || Array.isArray(options))) {
        throw new TypeError("http: options must be an object: http(url, { method, headers, ... })");
      }
      if (isRecord(options) && "url" in options) {
        throw new TypeError("http: give the url once: http(url, options) or http({ url, ... })");
      }
      fields = { ...(options as Record<string, unknown> | undefined), url: request };
    } else if (isRecord(request) && !Array.isArray(request) && options === undefined) {
      fields = { ...request };
    } else {
      throw new TypeError(
        "http takes a url and options, http(url, { ... }), or http({ url, ... })",
      );
    }
    onlyKeys(fields, HTTP_OPTIONS, "http");
    const { url, method, headers, body, json, timeout, allowErrorStatus, dryRun } = fields;
    if (typeof url !== "string" || !/^https?:\/\//i.test(url)) {
      throw new TypeError(
        `http: url must be an http:// or https:// URL, not ${JSON.stringify(url)}`,
      );
    }
    if (method !== undefined && (typeof method !== "string" || !/^[A-Za-z]+$/.test(method))) {
      throw new TypeError('http: method must be a method name such as "GET" or "POST"');
    }
    if (headers !== undefined) {
      if (!isRecord(headers) || Array.isArray(headers)) {
        throw new TypeError("http: headers must be an object of header names to values");
      }
      for (const [name, value] of Object.entries(headers)) {
        const fromEnv =
          isRecord(value) &&
          Object.keys(value).length === 1 &&
          typeof value.env === "string" &&
          value.env !== "";
        if (typeof value !== "string" && !fromEnv) {
          throw new TypeError(
            `http: header '${name}' must be a string, or { env: "NAME" } to read it from the environment when the request is sent`,
          );
        }
      }
    }
    if (body !== undefined && json !== undefined) {
      throw new TypeError("http: give body (text) or json, not both");
    }
    if (body !== undefined && typeof body !== "string") {
      throw new TypeError("http: body must be a string; give a JSON body as json");
    }
    if (json !== undefined) checkJson(json, "http: json");
    if (allowErrorStatus !== undefined && typeof allowErrorStatus !== "boolean") {
      throw new TypeError("http: allowErrorStatus must be true or false");
    }
    if (dryRun !== undefined && dryRun !== "skip" && dryRun !== "perform") {
      throw new TypeError('http: dryRun must be "skip" (the default) or "perform"');
    }
    return hostTask("http", {
      url,
      method: method === undefined ? undefined : method.toUpperCase(),
      headers,
      body,
      json,
      timeout: timeout === undefined ? undefined : milliseconds(timeout, "http: timeout"),
      allowErrorStatus,
      dryRun,
    });
  }

  /** Run another codemod package (registry name or local path). */
  function codemod(source: string, options: object = {}): HostTask {
    return hostTask("codemod", { ...options, source });
  }

  /** Wait for a person to approve before continuing. */
  function approval(message: string): HostTask {
    return hostTask("approval", { message });
  }

  /** Ask a person to pick one option; unattended runs take `default` or the first. */
  function choose(message: string, options: string[], opts: { default?: string } = {}): HostTask {
    if (typeof message !== "string") throw new TypeError("choose: the message must be a string");
    if (!Array.isArray(options) || !options.length || options.some((o) => typeof o !== "string")) {
      throw new TypeError("choose: options must be a non-empty array of strings");
    }
    onlyKeys(opts, ["default"], "choose");
    return hostTask("choose", { message, options, default: opts.default });
  }

  /** Wait for a time: milliseconds, or a string such as "30s" or "10m". */
  function sleep(duration: Duration): HostTask {
    return hostTask("sleep", { duration: milliseconds(duration, "sleep") });
  }

  /** Wait for an event sent to the run (`codemod workflow send`). */
  function waitForEvent(name: string, options: { timeout?: Duration } = {}): HostTask {
    if (typeof name !== "string" || !/^[A-Za-z0-9._-]{1,100}$/.test(name)) {
      throw new TypeError(
        "waitForEvent: the event name must be 1 to 100 letters, digits, '.', '_' or '-'",
      );
    }
    onlyKeys(options, ["timeout"], "waitForEvent");
    return hostTask("waitForEvent", {
      name,
      timeout:
        options.timeout === undefined
          ? undefined
          : milliseconds(options.timeout, "waitForEvent: timeout"),
    });
  }

  /**
   * The language server of `language`, as steps: `format(paths)` formats
   * files with the repository's formatter. The language picks the toolchain
   * (the engine refuses one it has none for), not which files.
   */
  function languageServer(language: unknown): { format(paths: unknown): HostTask } {
    if (typeof language !== "string" || language === "") {
      throw new TypeError('languageServer: give a language name, such as "typescript"');
    }
    return Object.freeze({
      format(paths: unknown): HostTask {
        if (!Array.isArray(paths) || paths.some((path) => typeof path !== "string")) {
          throw new TypeError(
            `languageServer("${language}").format(paths): paths must be an array of file paths, relative to the target`,
          );
        }
        return hostTask("format", { language, paths: [...paths] });
      },
    });
  }

  /**
   * The public API changes of the target's TypeScript package between two
   * git refs (`to` omitted or null: the working tree), as a step. The engine
   * reads the refs from git objects; the working tree is not touched.
   */
  function apiDiff(from: unknown, to?: unknown, options: unknown = {}): HostTask {
    if (typeof from !== "string" || from === "") {
      throw new TypeError('apiDiff(from, to?, options?): from must be a git ref, such as "v2.0.0"');
    }
    if (to !== undefined && to !== null && (typeof to !== "string" || to === "")) {
      throw new TypeError(
        "apiDiff(from, to?, options?): to must be a git ref, or null for the working tree",
      );
    }
    onlyKeys(options, ["language", "include", "exclude", "package"], "apiDiff");
    const {
      language = "typescript",
      include,
      exclude,
      package: pkg,
    } = options as Record<string, unknown>;
    const globs = (value: unknown, name: string): string[] | undefined => {
      if (value === undefined) return undefined;
      const list = typeof value === "string" ? [value] : value;
      if (!Array.isArray(list) || list.some((glob) => typeof glob !== "string")) {
        throw new TypeError(`apiDiff: ${name} must be a glob or an array of globs`);
      }
      return [...list];
    };
    if (pkg !== undefined && typeof pkg !== "string") {
      throw new TypeError(
        "apiDiff: package must be the path of a package.json, relative to the target",
      );
    }
    return hostTask("apiDiff", {
      language,
      from,
      to: to ?? null,
      include: globs(include, "include"),
      exclude: globs(exclude, "exclude"),
      package: pkg,
    });
  }

  function timeline(target: unknown, options: unknown = {}): HostTask {
    if (typeof target !== "string" || target === "") {
      throw new TypeError("timeline: expected a TypeScript path or file.ts:qualifiedName");
    }
    onlyKeys(options, ["from", "to"], "timeline");
    const { from, to } = options as Record<string, unknown>;
    for (const [key, ref] of Object.entries({ from, to })) {
      if (ref !== undefined && (typeof ref !== "string" || ref === "")) {
        throw new TypeError(`timeline: ${key} must be a git ref`);
      }
    }
    return hostTask("timeline", { target, from, to });
  }

  return {
    callbackOf,
    __callback,
    __importedCallback,
    forEachFile,
    dependencyGraph,
    languageServer,
    apiDiff,
    timeline,
    shell,
    http,
    shard,
    codemod,
    approval,
    choose,
    sleep,
    waitForEvent,
  };
}

/** What `http(...)` takes. */
const HTTP_OPTIONS = [
  "url",
  "method",
  "headers",
  "body",
  "json",
  "timeout",
  "allowErrorStatus",
  "dryRun",
] as const;

function hostTask(kind: string, options: unknown): HostTask {
  const content = withoutUndefined(options);
  checkJson(content, kind);
  return Object.freeze({
    [TASK]: "host" as const,
    content: { ...(content as Record<string, unknown>), kind },
  });
}

// ------------------------------------------------------------- ast-grep ---

/**
 * ast-grep rules for `forEachFile`: a rule object of the shape of an
 * ast-grep YAML rule, or an array of them, written in the workflow, built
 * at run time, or imported from a YAML file. Not a step on its own:
 * `forEachFile(selector, astGrep(rules))` says which files they run on.
 * The rules are part of the step's content, so a changed rule runs the
 * step again on resume. Exported by `codemod/ast-grep`, beside `parse`;
 * not part of `createTasks`, so `codemod/workflow` doesn't export it.
 */
export function astGrep(rules: unknown, options?: unknown): AstGrepHandler {
  const list = ruleList(rules);
  if (options === undefined) return Object.freeze({ [HANDLER]: "astGrep" as const, rules: list });
  if (!isRecord(options) || Array.isArray(options)) {
    throw new TypeError("astGrep's options must be an object: astGrep(rules, { repeat: true })");
  }
  for (const key of Object.keys(options)) {
    if (key !== "repeat" && key !== "findings" && key !== "byFile") {
      throw new TypeError(
        ["include", "exclude", "containing", "language", "basePath"].includes(key)
          ? `astGrep: '${key}' goes in forEachFile's selector: forEachFile({ ${key} }, astGrep(rules))`
          : `astGrep: unknown option '${key}' (it takes repeat, findings and byFile)`,
      );
    }
  }
  const { repeat, findings, byFile } = options;
  if (findings !== undefined && typeof findings !== "boolean") {
    throw new TypeError("astGrep: findings must be true or false");
  }
  if (byFile !== undefined && typeof byFile !== "boolean") {
    throw new TypeError("astGrep: byFile must be true or false");
  }
  let passes = 1;
  if (repeat === true) passes = REPEAT_PASSES;
  else if (
    typeof repeat === "number" &&
    Number.isInteger(repeat) &&
    repeat >= 1 &&
    repeat <= 1000
  ) {
    passes = repeat;
  } else if (repeat !== false && repeat !== undefined) {
    throw new TypeError(
      "astGrep: repeat must be true (up to 10 passes) or the most passes to make, a whole number from 1 to 1000",
    );
  }
  return Object.freeze({
    [HANDLER]: "astGrep" as const,
    rules: list,
    ...(passes > 1 ? { repeat: passes } : {}),
    ...(findings === true ? { findings: true as const } : {}),
    ...(byFile === true ? { byFile: true as const } : {}),
  });
}

// ------------------------------------------------------------------ git ---

/**
 * The git steps, `codemod/git`. They describe tasks like the rest; `step`
 * runs them. Not part of `createTasks`, so `codemod/workflow` doesn't export
 * them.
 */
export const gitTasks = Object.freeze({
  /** Check out a branch for the following changes (managed git only). */
  branch(name: string): HostTask {
    return hostTask("branch", { name });
  },
  /** Commit changes (managed git only). */
  commit(message: string, options: object = {}): HostTask {
    return hostTask("commit", { ...options, message });
  },
  /** Push the branch and open a pull request (managed git only). */
  pullRequest(options: object): HostTask {
    return hostTask("pullRequest", options);
  },
});

// ----------------------------------------------------------------- deps ---

/**
 * The steps of `codemod/deps`: `dependencies().install(options)` in the
 * workflow body. Not part of `createTasks`, so `codemod/workflow` doesn't
 * export them.
 */
export const depsTasks = Object.freeze({
  /** Install with the repository's package manager, at the target's root. */
  install(options: unknown = {}): HostTask {
    onlyKeys(options, ["frozen", "allowConfigChanges"], "install");
    const { frozen, allowConfigChanges } = options as Record<string, unknown>;
    for (const [name, value] of [
      ["frozen", frozen],
      ["allowConfigChanges", allowConfigChanges],
    ] as const) {
      if (value !== undefined && typeof value !== "boolean") {
        throw new TypeError(`install: ${name} must be true or false`);
      }
    }
    return hostTask("install", {
      frozen: frozen === true ? true : undefined,
      allowConfigChanges: allowConfigChanges === true ? true : undefined,
    });
  },
});

// ------------------------------------------------------------------- ai ---

/**
 * `agent`, the coding-agent step of `codemod/ai`. It describes a task like
 * the rest; `step` runs it. Not part of `createTasks`, so `codemod/workflow`
 * doesn't export it.
 */
export const aiTasks = Object.freeze({
  /** Hand a prompt to a coding agent. */
  agent(prompt: string, options: object = {}): HostTask {
    return hostTask("agent", { ...options, prompt });
  },
});

/**
 * Tasks only the workflow.yaml translation uses: an `install-skill` step
 * becomes `installSkill(...)`, imported from `codemod-internal:yaml-steps`,
 * which only runs of a workflow.yaml have. No public module exports them.
 */
export const yamlTasks = Object.freeze({
  /** Install a package's agent skill. */
  installSkill(options: object): HostTask {
    return hostTask("installSkill", options);
  },
});

/** `astGrep`'s rules as a list of JSON objects, or why they are not. */
function ruleList(value: unknown): Json[] {
  if (typeof value === "string") {
    const specifier = /^\.\.?\//.test(value) ? value : `./${value}`;
    throw new TypeError(
      `astGrep takes rules, not a file path: import rules from ${JSON.stringify(specifier)}, then astGrep(rules)`,
    );
  }
  const list: unknown[] = Array.isArray(value) ? value : [value];
  if (list.length === 0) throw new TypeError("astGrep needs at least one rule");
  return list.map((rule, index) => {
    const what = Array.isArray(value) ? `astGrep: rule ${index}` : "astGrep: the rule";
    if (!isRecord(rule) || Array.isArray(rule)) {
      throw new TypeError(
        `${what} must be an object of the shape of an ast-grep YAML rule ({ id, language, rule, fix, ... })`,
      );
    }
    // A field left undefined is left out, as in JSON.stringify; anything
    // else that is not JSON (a function, a RegExp, a Map) is an error.
    const cleaned = withoutUndefined(rule);
    checkJson(cleaned, what);
    return cleaned;
  });
}

/** Tasks that wait: their step records when the wait began. */
const WAITS = new Set(["sleep", "waitForEvent"]);
const SIDE_EFFECTS = new Set([
  "shell",
  "agent",
  "branch",
  "commit",
  "pullRequest",
  "http",
  "codemod",
  "install",
  "format",
]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object";
}

function onlyKeys(options: unknown, known: readonly string[], what: string): void {
  if (!isRecord(options) || Array.isArray(options)) {
    throw new TypeError(`${what}: options must be an object`);
  }
  for (const key of Object.keys(options)) {
    if (!known.includes(key)) {
      throw new TypeError(`${what}: unknown option '${key}'; expected ${known.join(", ")}`);
    }
  }
}

const UNITS = { ms: 1, s: 1000, m: 60_000, h: 3_600_000, d: 86_400_000 } as const;

/** A duration in milliseconds, from a number of them or a string such as "30s". */
export function milliseconds(value: unknown, what: string): number {
  if (typeof value === "number" && Number.isFinite(value) && value >= 0) return Math.round(value);
  const match =
    typeof value === "string" ? /^(\d+(?:\.\d+)?)\s*(ms|s|m|h|d)$/.exec(value.trim()) : null;
  if (!match) {
    throw new TypeError(
      `${what}: expected milliseconds or a duration such as "500ms", "30s", "10m", "1h" or "2d"`,
    );
  }
  return Math.round(Number(match[1]) * UNITS[match[2] as keyof typeof UNITS]);
}

/** A duration in its largest whole unit, as the engine words it. */
export function describeDuration(ms: number): string {
  for (const unit of ["h", "m", "s"] as const) {
    if (ms >= UNITS[unit] && ms % UNITS[unit] === 0) return `${ms / UNITS[unit]}${unit}`;
  }
  return `${ms}ms`;
}

/** How often to try a step, and for how long. */
interface Policy {
  attempts: number;
  /** Milliseconds between attempts. */
  retryDelay: number;
  /** Milliseconds one attempt may take. */
  timeout: number | undefined;
}

/** What `step(..., options)` asks for. */
function policyOf(options: unknown, what: string): Policy {
  if (options === undefined) return { attempts: 1, retryDelay: 0, timeout: undefined };
  if (isRecord(options) && "state" in options) {
    throw new TypeError(
      `${what}: steps take no \`state\`: give values to the task itself (a function step's or callback's variables, shell \`env\`) and read what it found from its result`,
    );
  }
  onlyKeys(options, ["retries", "retryDelay", "timeout"], what);
  const { retries = 0, retryDelay = "1s", timeout } = options as StepOptions;
  if (!Number.isInteger(retries) || retries < 0) {
    throw new TypeError(`${what}: retries must be a whole number, 0 or more`);
  }
  const limit = timeout === undefined ? undefined : milliseconds(timeout, `${what}: timeout`);
  if (limit === 0) throw new TypeError(`${what}: timeout must be more than 0`);
  return {
    attempts: retries + 1,
    retryDelay: milliseconds(retryDelay, `${what}: retryDelay`),
    timeout: limit,
  };
}

// -------------------------------------------------------------- runtime ---

/** A recorded step the body has issued again, waiting to settle. */
interface Replay {
  order: number;
  settle(): void;
}

/** What `createRuntime` returns: `codemod/workflow` for one run, and what its host drives. */
export type Runtime = ReturnType<typeof createRuntime>;

/** A tag made by `shell(options)`. */
type ShellTag = (strings: TemplateStringsArray, ...values: unknown[]) => HostTask;

function isTemplateStrings(value: unknown): value is TemplateStringsArray {
  return Array.isArray(value) && Array.isArray((value as { raw?: unknown }).raw);
}

/**
 * A value in a `shell` template, quoted for the shell: one word whatever it
 * holds. An array is one word per item.
 */
function shellQuote(value: unknown, index: number): string {
  if (Array.isArray(value)) return value.map((item) => shellQuote(item, index)).join(" ");
  if (typeof value !== "string" && typeof value !== "number" && typeof value !== "boolean") {
    throw new TypeError(
      `shell: value ${index + 1} in the command is ${value === null ? "null" : typeof value}; give a string, a number, a boolean, or an array of them`,
    );
  }
  const text = String(value);
  if (/^[\w@%+=:,./-]+$/.test(text)) return text;
  return `'${text.replaceAll("'", `'\\''`)}'`;
}

export function createRuntime(host: Host) {
  const tasks = createTasks(host);
  const { callbackOf } = tasks;

  // What earlier executions of the run recorded. A step is the one recorded
  // when it has the same label and content (its key), wherever and whenever
  // the body issues it: the order steps are issued in depends on how fast
  // other steps finish, so it cannot say which step is which. Steps that are
  // the same in both are interchangeable and take the records in turn.
  const recorded = new Map<string, StepRecord[]>();
  // Steps a changed step can match by label, including a decision to skip.
  const replaceable = new Set<StepRecord>();
  // A step keeps its position for the whole run; new steps go after.
  let nextPosition = 0;
  // Steps are numbered in the order they finish, across executions of the run.
  let nextSeq = 0;
  for (const entry of [...host.history()].sort((a, b) => a.position - b.position)) {
    const same = recorded.get(entry.key) ?? [];
    same.push(entry);
    recorded.set(entry.key, same);
    if (!finished(entry) || entry.status === "skipped") replaceable.add(entry);
    nextPosition = Math.max(nextPosition, entry.position + 1);
    if (typeof entry.seq === "number") nextSeq = Math.max(nextSeq, entry.seq + 1);
  }

  /**
   * The recorded step this one is, or the position of an unfinished step it
   * replaces: a step with a recorded name but new content is the failed step,
   * fixed. A finished step is never replaced; its record stays for a step
   * with its content.
   */
  function claim(
    label: string | undefined,
    key: string,
    content: TaskContent,
  ): { position: number; entry?: StepRecord } {
    const entry = recorded.get(key)?.shift();
    if (entry) {
      replaceable.delete(entry);
      return { position: entry.position, entry };
    }
    // Editing an interrupted step's content does not override a decision
    // to skip it. As with other unfinished steps, match it by name.
    for (const entry of replaceable) {
      if (entry.label !== (label ?? defaultLabel(entry.position, content))) continue;
      replaceable.delete(entry);
      const others = recorded.get(entry.key);
      others?.splice(others.indexOf(entry), 1);
      return entry.status === "skipped"
        ? { position: entry.position, entry }
        : { position: entry.position };
    }
    return { position: nextPosition++ };
  }

  // A test run can stop after one step (`until`) and skip steps with a given
  // result (`given`), both matched by label.
  const plan: TestPlan = host.testPlan() ?? {};
  const given = new Map<string, Json>(Object.entries(plan.given ?? {}));

  // Once closed, no step starts: steps issued from then on never settle. A
  // run closes when a test's `until` step starts, when a step is canceled or
  // waits for an approval, and when the host ends the run.
  let closed = false;

  // Recorded steps the body has issued again, waiting to settle. They settle
  // one at a time in the order they finished when they ran, so the body sees
  // results, the clock and promise races as it did then.
  const replaying: Replay[] = [];

  // Steps issued and not yet settled. A step issued while this is above
  // zero runs alongside others (`StartRequest.alongside`).
  let running = 0;

  /**
   * Settle the next replayed step. The host calls it whenever the workflow
   * has nothing left to run, until it returns false.
   */
  function replayNext(): boolean {
    if (closed) return false;
    let next: Replay | undefined;
    for (const replay of replaying) {
      if (!next || replay.order < next.order) next = replay;
    }
    if (!next) return false;
    replaying.splice(replaying.indexOf(next), 1);
    next.settle();
    return true;
  }

  /** The run is ending: no step starts from here on. */
  function close(): void {
    closed = true;
  }

  /** Whether steps issued now would never start. */
  function isClosed(): boolean {
    return closed;
  }

  // The body's clock only moves when a step finishes, to the time recorded
  // for it, so Date.now() in the body gives the same answer on every replay.
  function settleClock(entry: Pick<StepRecord, "finishedAt">): void {
    if (typeof entry.finishedAt === "number") host.advanceClock(entry.finishedAt);
  }

  /** Evaluate a workflow.yaml `${{ }}` expression; used by translated workflows. */
  function __evaluate(kind: string, expression: string, scope: unknown): unknown {
    return host.evaluate(kind, expression, scope);
  }

  // ----------------------------------------------------------------- step ---

  /**
   * Run a task as a durable step: `step(label?, task, options?)`. Starts
   * immediately; the returned promise resolves to the step's frozen result.
   * `options` may give `retries`, `retryDelay` and `timeout`; they say how to
   * run the step, not what it is, so changing them does not make it another
   * step.
   */
  function step(...args: unknown[]): Promise<Json> {
    const label = typeof args[0] === "string" ? (args.shift() as string) : undefined;
    const alongside = running > 0;
    running++;
    return runStep(label, args[0], args[1], alongside)
      .finally(() => running--)
      .then(freeze);
  }

  /** Wait for a time, as a step: a resumed run waits for what is left. */
  function sleep(duration: Duration): Promise<Json> {
    return step(tasks.sleep(duration));
  }

  /** Wait for an event sent to the run, as a step; resolves to the event's data. */
  function waitForEvent(name: string, options?: { timeout?: Duration }): Promise<Json> {
    return step(tasks.waitForEvent(name, options));
  }

  async function runStep(
    label: string | undefined,
    task: unknown,
    options: unknown,
    alongside: boolean,
  ): Promise<Json> {
    const described = label === undefined ? "step" : `step '${label}'`;
    const policy = policyOf(options, described);
    // Everything up to the first await runs synchronously inside step(), so
    // captures are a snapshot taken when the step is called.
    let content: TaskContent;
    let fn: Callback | undefined;
    let reducer: Callback | undefined;
    const callback = callbackOf(task);
    if (callback) {
      content = { kind: "function", callback: callback.id, captures: capturesOf(callback) };
      fn = callback.fn;
    } else if (typeof task === "function") {
      throw new TypeError(
        `${described}: write the function inline, as step(() => ...), so the build can run it in its own isolate`,
      );
    } else if (isTask(task) && task[TASK] === "forEachFile") {
      content = {
        kind: "forEachFile",
        selector: task.selector,
        callback: task.callback.id,
        captures: capturesOf(task.callback),
      };
      if (task.reducer) {
        content.reduce = {
          callback: task.reducer.callback.id,
          captures: capturesOf(task.reducer.callback) ?? {},
          initial: task.reducer.initial,
        };
        reducer = task.reducer.callback.fn;
      }
      fn = task.callback.fn;
    } else if (isTask(task) && task[TASK] === "dependencyGraph") {
      content = withoutUndefined({
        kind: "dependencyGraph",
        lockfiles: task.lockfiles,
        callback: task.callback.id,
        captures: capturesOf(task.callback),
      }) as TaskContent;
    } else if (isTask(task) && task[TASK] === "host") {
      content = task.content;
      for (const [field, callback] of Object.entries(task.callbacks ?? {})) {
        content = withField(content, field, {
          callback: callback.id,
          captures: capturesOf(callback) ?? {},
        });
      }
      // `forEachFile(selector, astGrep(rules), reducer, initial)`.
      if (task.reducer) {
        content = {
          ...content,
          reduce: {
            callback: task.reducer.callback.id,
            captures: capturesOf(task.reducer.callback) ?? {},
            initial: task.reducer.initial,
          },
        };
        reducer = task.reducer.callback.fn;
      }
    } else if (isHandler(task)) {
      throw new TypeError(
        `${described}: astGrep(...) is not a step on its own; run it on files with step(forEachFile(selector, astGrep(rules)))`,
      );
    } else {
      throw new TypeError(`${described}: expected a task such as forEachFile(...) or a function`);
    }

    const key = canonical([label ?? null, keyed(content, host)]);
    if (closed) return new Promise<Json>(() => {});
    const { position, entry: prior } = claim(label, key, content);
    const name = label ?? defaultLabel(position, content);
    if (plan.until !== undefined && name === plan.until) {
      closed = true;
      host.stop();
    }
    if (given.has(name)) {
      const result = given.get(name) ?? null;
      host.event({ type: "stepReplayed", position, label: name, kind: content.kind });
      host.record(
        { position, label: name, key, status: "succeeded", result, given: true, seq: nextSeq++ },
        0,
      );
      return JSON.parse(JSON.stringify(result)) as Json;
    }
    if (prior && finished(prior)) {
      return new Promise<Json>((resolve) => {
        replaying.push({
          // Steps recorded before finishing order was kept replay in the
          // order they were issued.
          order: prior.seq ?? prior.position,
          settle() {
            settleClock(prior);
            host.event({
              type: prior.status === "skipped" ? "stepSkipped" : "stepReplayed",
              position,
              label: name,
              kind: content.kind,
            });
            resolve(prior.result ?? null);
          },
        });
        host.wake?.();
      });
    }

    if (host.canceled()) {
      closed = true;
      throw new CanceledError();
    }
    host.event({ type: "stepStarted", position, label: name, kind: content.kind });
    const started = host.now();
    // A wait counts from when it first began, also when it was interrupted
    // and goes on now, so that is recorded before it starts. One that failed
    // ran out of time, and starts over.
    const since = !WAITS.has(content.kind)
      ? undefined
      : prior && prior.status !== "failed" && typeof prior.since === "number"
        ? prior.since
        : started;
    if (since !== undefined) {
      host.record({ position, label: name, key, status: "waiting", since }, 0);
    } else if (SIDE_EFFECTS.has(content.kind)) {
      // Persist this before entering the host, including for an HTTP request
      // that might reach the server but never have its response recorded.
      host.record({ position, label: name, key, status: "started" }, 0);
    }
    let attempt = 1;
    const record = (entry: Pick<StepRecord, "status"> & Partial<StepRecord>) =>
      host.record(
        {
          position,
          label: name,
          key,
          seq: nextSeq++,
          ...(since !== undefined && { since }),
          ...(attempt > 1 && { attempts: attempt }),
          ...entry,
        },
        host.now() - started,
      );
    const request: StartRequest = {
      position,
      label: name,
      task: content,
      fn,
      ...(reducer && { reducer }),
      ...(policy.timeout !== undefined && { timeoutMs: policy.timeout }),
      ...(since !== undefined && { since }),
      ...(alongside && { alongside }),
    };
    let outcome: Outcome;
    for (;;) {
      let error: Error;
      let failedFiles: StepRecord["files"];
      try {
        outcome = await host.start(request);
        break;
      } catch (cause) {
        error = asError(cause);
        if (
          isRecord(cause) &&
          isRecord(cause.files) &&
          typeof cause.files.failed === "number" &&
          typeof cause.files.total === "number"
        ) {
          failedFiles = { failed: cause.files.failed, total: cause.files.total };
        }
      }
      // A failed step runs again while it has attempts left and the run is
      // still going.
      if (!interruptionOf(error) && attempt < policy.attempts && !closed) {
        host.event({
          type: "stepRetrying",
          position,
          label: name,
          attempt,
          attempts: policy.attempts,
          error: messageOf(error),
        });
        try {
          if (policy.retryDelay > 0) {
            await host.start({
              position,
              label: name,
              task: { kind: "sleep", duration: policy.retryDelay },
            });
          }
          attempt++;
          continue;
        } catch (cause) {
          // Canceled between attempts.
          error = asError(cause);
        }
      }
      // A step that was canceled or waits for an approval runs again when
      // the run is resumed; nothing else starts in this execution.
      const interrupted = interruptionOf(error);
      if (interrupted) {
        closed = true;
        record({ status: interrupted, error: messageOf(error) });
        throw error;
      }
      record({
        status: "failed",
        error: messageOf(error),
        ...(failedFiles && { files: failedFiles }),
      });
      throw new StepError(name, error);
    }
    const result = outcome.result ?? null;
    const finishedAt = host.now();
    // Some files failed: the step finished, and the rest of the run goes on.
    if (outcome.partial !== undefined) {
      record({
        status: "partial",
        result,
        finishedAt,
        error: outcome.partial,
        ...(outcome.files && { files: outcome.files }),
      });
    } else {
      record({
        status: "succeeded",
        result,
        finishedAt,
        ...(outcome.files && { files: outcome.files }),
      });
    }
    settleClock({ finishedAt });
    return result;
  }

  /** Whether a recorded step finished, so a resume reuses its result. */
  function finished(entry: StepRecord): boolean {
    return entry.status === "succeeded" || entry.status === "partial" || entry.status === "skipped";
  }

  function interruptionOf(error: Error): "canceled" | "awaiting-approval" | "rejected" | null {
    if (error instanceof CanceledError) return "canceled";
    if (error instanceof AwaitingApprovalError) return "awaiting-approval";
    if (error instanceof RejectedError) return "rejected";
    return null;
  }

  /** Captured values of an extracted callback; none for callbacks run in place. */
  function capturesOf(callback: Extracted): Json | undefined {
    if (typeof callback.captures !== "function") return undefined;
    const captures = plainCapture(callback.captures(), "captures");
    checkJson(captures, "captures");
    return captures;
  }

  /** Turn a host rejection (`{ name, message }`) back into the runtime's errors. */
  function asError(cause: unknown): Error {
    if (cause instanceof Error) {
      if (cause.name === "CanceledError" && !(cause instanceof CanceledError)) {
        return new CanceledError(cause.message);
      }
      if (cause.name === "AwaitingApprovalError" && !(cause instanceof AwaitingApprovalError)) {
        return new AwaitingApprovalError(cause.message);
      }
      if (cause.name === "RejectedError" && !(cause instanceof RejectedError)) {
        return new RejectedError(cause.message);
      }
      return cause;
    }
    if (isRecord(cause) && typeof cause.message === "string") {
      if (cause.name === "CanceledError") return new CanceledError(cause.message);
      if (cause.name === "AwaitingApprovalError") return new AwaitingApprovalError(cause.message);
      if (cause.name === "RejectedError") return new RejectedError(cause.message);
      return new Error(cause.message);
    }
    return new Error(String(cause));
  }

  const { callbackOf: _, ...builders } = tasks;
  return {
    ...builders,
    __evaluate,
    step,
    sleep,
    waitForEvent,
    replayNext,
    close,
    isClosed,
  };
}

function isTask(value: unknown): value is Task {
  return isRecord(value) && TASK in value;
}

function isHandler(value: unknown): value is AstGrepHandler {
  return isRecord(value) && HANDLER in value;
}

/** `content` with `value` at a dotted `field` (`method.function`). */
function withField(content: TaskContent, field: string, value: Json): TaskContent {
  const [head, ...tail] = field.split(".");
  if (head === undefined) return content;
  if (tail.length === 0) return { ...content, [head]: value } as TaskContent;
  const inner = isRecord(content[head]) ? (content[head] as TaskContent) : ({} as TaskContent);
  return { ...content, [head]: withField(inner, tail.join("."), value) } as TaskContent;
}

/**
 * `value` without its `undefined` fields. A cycle is left in place (the
 * nested value as given), so `checkJson` reports it by its path.
 */
function withoutUndefined(value: unknown, seen: Set<object> = new Set()): unknown {
  if (typeof value !== "object" || value === null || seen.has(value)) return value;
  const plain = Array.isArray(value) || Object.getPrototypeOf(value) === Object.prototype;
  if (!plain) return value;
  seen.add(value);
  let result: unknown;
  if (Array.isArray(value)) {
    result = value.map((item) => withoutUndefined(item, seen));
  } else {
    const cleaned: Record<string, unknown> = {};
    for (const [key, item] of Object.entries(value)) {
      if (item !== undefined) cleaned[key] = withoutUndefined(item, seen);
    }
    result = cleaned;
  }
  seen.delete(value);
  return result;
}

function normalizeSelector(selector: unknown): Selector {
  if (selector === undefined) selector = {};
  if (typeof selector === "string" || Array.isArray(selector)) selector = { include: selector };
  if (!isRecord(selector)) {
    throw new TypeError(
      "forEachFile: the selector must be a glob, an array of globs, or an object",
    );
  }
  const known = new Set([
    "include",
    "exclude",
    "language",
    "containing",
    "concurrency",
    "semanticAnalysis",
    "capabilities",
  ]);
  for (const key of Object.keys(selector)) {
    if (!known.has(key)) throw new TypeError(`forEachFile: unknown selector field '${key}'`);
  }
  const normalized: Selector = {
    exclude: globs(selector.exclude, "exclude"),
  };
  if (selector.include !== undefined) normalized.include = globs(selector.include, "include");
  for (const field of ["language", "containing"] as const) {
    const value = selector[field];
    if (value === undefined) continue;
    if (typeof value !== "string") {
      throw new TypeError(`forEachFile: selector.${field} must be a string`);
    }
    normalized[field] = value;
  }
  const { concurrency } = selector;
  if (concurrency !== undefined) {
    if (typeof concurrency !== "number" || !Number.isInteger(concurrency) || concurrency < 1) {
      throw new TypeError("forEachFile: concurrency must be a whole number of at least 1");
    }
    normalized.concurrency = concurrency;
  }
  const { semanticAnalysis, capabilities } = selector;
  // Ignored since 2.1; passed on so the step's log can say where each setting moved.
  if (semanticAnalysis !== undefined) {
    checkJson(semanticAnalysis, "forEachFile: semanticAnalysis");
    normalized.semanticAnalysis = semanticAnalysis;
  }
  if (capabilities !== undefined) {
    const known = ["fs", "fetch", "child_process"];
    if (!Array.isArray(capabilities) || !capabilities.every((c) => known.includes(c))) {
      throw new TypeError(
        'forEachFile: capabilities must be an array of "fs", "fetch" and "child_process"',
      );
    }
    normalized.capabilities = [...capabilities];
  }
  // Neither include nor language: the package's languages from codemod.yaml.
  return normalized;
}

function globs(value: unknown, field: string, owner = "forEachFile: selector."): string[] {
  if (value === undefined) return [];
  if (typeof value === "string") return [value];
  if (Array.isArray(value) && value.every((item) => typeof item === "string")) return [...value];
  throw new TypeError(`${owner}${field} must be a glob or an array of globs`);
}

function defaultLabel(position: number, content: TaskContent): string {
  switch (content.kind) {
    case "forEachFile": {
      const { include, language } = content.selector as Selector;
      return `forEachFile ${include?.length ? include.join(", ") : (language ?? "")}`.trimEnd();
    }
    case "function":
      return `step #${position}`;
    case "shell":
      return `shell ${truncate(content.command)}`;
    case "http":
      return `http ${String(content.method ?? "GET")} ${truncate(content.url)}`;
    case "astGrep": {
      const ids = (content.rules as { id?: unknown }[]).map((rule) => rule.id).filter(Boolean);
      return ids.length ? `astGrep ${ids.join(", ")}` : "astGrep";
    }
    case "approval":
      return `approval: ${truncate(content.message)}`;
    case "choose":
      return `choose: ${truncate(content.message)}`;
    case "sleep":
      return `sleep ${describeDuration(Number(content.duration))}`;
    case "waitForEvent":
      return `wait for ${String(content.name)}`;
    case "codemod":
      return `codemod ${String(content.source)}`;
    case "dependencyGraph": {
      const lockfiles = content.lockfiles as string[] | undefined;
      return lockfiles ? `dependencyGraph ${lockfiles.join(", ")}` : "dependencyGraph";
    }
    case "agent":
      return `agent: ${truncate(content.prompt)}`;
    case "install":
      return content.frozen === true ? "install (frozen)" : "install";
    case "format":
      return `format ${Array.isArray(content.paths) ? content.paths.length : 0} files`;
    case "timeline":
      return `timeline ${String(content.target)}`;
    case "apiDiff":
      return `apiDiff ${String(content.from)} → ${content.to === null ? "working tree" : String(content.to)}`;
    default:
      return content.kind;
  }
}

function truncate(text: unknown, length = 60): string {
  const line = String(text ?? "").split("\n")[0] ?? "";
  return line.length > length ? `${line.slice(0, length - 1)}…` : line;
}

function canonical(value: unknown): string {
  return JSON.stringify(sortKeys(value));
}

/**
 * A task as its step's key has it: credentials left out, since the key is
 * recorded. An agent step's `apiKey`, and the values of an http step's
 * credential headers given as text (`Authorization`, `Cookie`, ...), do not
 * say which step it is; changing them does not make it another step. A
 * nested codemod's parameters may hold the codemod's own secrets, which are
 * not known as secrets until it is loaded, after the key is recorded: the
 * key holds a keyed fingerprint of them, so other parameters still make
 * another step.
 */
function keyed(content: TaskContent, host: Pick<Host, "fingerprint">): TaskContent {
  if (content.kind === "codemod" && content.params !== undefined) {
    return { ...content, params: host.fingerprint(canonical(content.params)) };
  }
  if (content.kind === "shell" && content.interpolated !== undefined) {
    const { interpolated: _, ...rest } = content;
    return rest as TaskContent;
  }
  if (content.kind === "agent" && content.apiKey !== undefined) {
    return { ...content, apiKey: "[redacted:agent.apiKey]" };
  }
  if (content.kind === "http" && isRecord(content.headers)) {
    const headers: Record<string, unknown> = {};
    let changed = false;
    for (const [name, value] of Object.entries(content.headers)) {
      if (typeof value === "string" && isCredentialHeader(name)) {
        headers[name] = "[redacted:http.header]";
        changed = true;
      } else {
        headers[name] = value;
      }
    }
    if (changed) return { ...content, headers };
  }
  return content;
}

/** Keep in step with `is_credential_header` in `tasks/http.rs`. */
function isCredentialHeader(name: string): boolean {
  const lower = name.toLowerCase();
  return (
    ["authorization", "proxy-authorization", "cookie", "x-api-key", "api-key"].includes(lower) ||
    lower.includes("token") ||
    lower.includes("secret")
  );
}

function sortKeys(value: unknown): unknown {
  if (Array.isArray(value)) return value.map(sortKeys);
  if (isRecord(value)) {
    // No prototype: an own `__proto__` key is kept as data, as JSON has it.
    const sorted = Object.create(null) as Record<string, unknown>;
    for (const key of Object.keys(value).sort()) sorted[key] = sortKeys(value[key]);
    return sorted;
  }
  return value;
}

/** Freeze a JSON value, all the way down. */
export function freeze<T>(value: T): T {
  if (isRecord(value) && !Object.isFrozen(value)) {
    Object.freeze(value);
    for (const key of Object.keys(value)) freeze(value[key]);
  }
  return value;
}

/**
 * An error as a step's failure says it. Changing a captured value or a step
 * result fails as a TypeError that does not say why; the hint does.
 */
export function describeError(error: unknown): string {
  if (!isRecord(error)) return String(error);
  let message = `${String(error.name || "Error")}: ${String(error.message)}`;
  if (
    error instanceof TypeError &&
    /extensible|read-only|read only|frozen|non-writable/i.test(error.message)
  ) {
    message += " (captured values and step results are frozen; copy one before changing it)";
  }
  return message;
}

/** What a `forEachFile` callback did to its file. */
export type FileEffect =
  | { op: "write"; text: string }
  | { op: "rename"; to: string }
  | { op: "delete" };

/** The `file` a `forEachFile` callback gets. */
export const MARK_SYNTAX_RECOVERY = Symbol.for("codemod.markSyntaxRecovery");

export interface WorkflowFile {
  readonly path: string;
  readonly text: string;
  readonly language: string | undefined;
  /**
   * Replace the file's text when the callback finishes. Text with syntax
   * errors the file didn't have throws, and the file fails; pass
   * `{ check: false }` for syntax the language's grammar doesn't know yet.
   */
  write(text: string, options?: { check?: boolean }): void;
  rename(to: string): void;
  delete(): void;
}

/** Why `after` can't replace `before`, from the CLI's parser; absent elsewhere. */
type CheckWrite = (
  language: string | undefined,
  path: string,
  before: string,
  after: string,
) => string | null;

/**
 * The `file` a `forEachFile` callback gets, and the effects it records on it.
 * After `close()`, when the callback has finished, the file takes no more.
 */
export function fileHandle(
  path: string,
  text: string,
  language?: string,
): { file: WorkflowFile; effects: FileEffect[]; recoveredSyntax(): boolean; close(): void } {
  const effects: FileEffect[] = [];
  let open = true;
  let recoveredSyntax = false;
  const guard = (name: string) => {
    if (!open) throw new Error(`file.${name}() was called after the callback finished`);
  };
  const file: WorkflowFile = Object.freeze({
    path,
    text,
    language,
    [MARK_SYNTAX_RECOVERY]() {
      guard("markSyntaxRecovery");
      recoveredSyntax = true;
    },
    write(next: string, options?: { check?: boolean }) {
      guard("write");
      if (typeof next !== "string") throw new TypeError("file.write(text) expects a string");
      const check = (globalThis as { __codemodCheckWrite?: CheckWrite }).__codemodCheckWrite;
      if (options?.check !== false && check && next !== text) {
        const problem = check(language, path, text, next);
        if (problem) throw new Error(`${path}: ${problem}`);
      }
      effects.push({ op: "write", text: next });
    },
    rename(to: string) {
      guard("rename");
      if (typeof to !== "string" || to === "") {
        throw new TypeError("file.rename(path) expects a non-empty path");
      }
      effects.push({ op: "rename", to });
    },
    delete() {
      guard("delete");
      effects.push({ op: "delete" });
    },
  });
  return {
    file,
    effects,
    recoveredSyntax: () => recoveredSyntax,
    close() {
      open = false;
    },
  };
}

// ------------------------------------------------------ pure callbacks ---

/** Where workflow code runs: the body, or a step's or `forEachFile`'s callback. */
export type CodeSite = "body" | "callback";

/**
 * Why workflow code cannot use `name` (`fetch`, `child_process`,
 * `setTimeout`, `process.env`, `fs.writeFileSync`, ...), and the declared
 * step to use instead. Both hosts throw this, so a test that runs on Node.js
 * fails as the CLI would.
 */
export function unavailable(name: string, site: CodeSite): string {
  const where =
    site === "body"
      ? "the workflow body, which runs again on every resume"
      : "workflow callbacks (function steps, forEachFile callbacks and reducers)";
  if (name === "fetch" || name === "XMLHttpRequest" || name === "WebSocket") {
    return `${name} is not available in ${where}: declare the request as a step, await step("label", http(url, options)), so it is recorded and not sent again on resume`;
  }
  if (name === "child_process" || name.startsWith("child_process.")) {
    return `${name} is not available in ${where}: run the command as a step, await step("label", shell("command"))`;
  }
  if (name === "setTimeout" || name === "setInterval" || name === "setImmediate") {
    return `${name} is not available in ${where}: wait between steps with await sleep("10s")`;
  }
  if (name === "process.env") {
    return `process.env cannot be changed in ${where}: give a step its variables, shell(command, { env })`;
  }
  if (name.startsWith("fs.") || name.startsWith("fs/promises.")) {
    return `${name} is not available in ${where}: use import { files } from "codemod/files" inside a callback`;
  }
  return `${name} is not available in ${where}`;
}

function messageOf(error: unknown): string {
  return isRecord(error) && "message" in error ? String(error.message) : String(error);
}

/**
 * A captured value as the callback gets it: what a step's result would be.
 * Class instances with `toJSON` become plain (a node its key, a lookup or a
 * crawl's result its edges, which `lookup(value)` makes a lookup again).
 * What a `toJSON` throws (a built-in lookup's) names the capture.
 */
function plainCapture(value: unknown, path: string): unknown {
  if (!value || typeof value !== "object" || value instanceof Date) return value;
  const prototype: unknown = Object.getPrototypeOf(value);
  if (Array.isArray(value))
    return value.map((item, index) => plainCapture(item, `${path}[${index}]`));
  if (prototype === Object.prototype || prototype === null) {
    const plain: Record<string, unknown> = {};
    for (const [key, item] of Object.entries(value)) {
      // defineProperty keeps a `__proto__` key as data.
      Object.defineProperty(plain, key, {
        value: plainCapture(item, `${path}.${key}`),
        enumerable: true,
        writable: true,
        configurable: true,
      });
    }
    return plain;
  }
  if ("toJSON" in value && typeof value.toJSON === "function") {
    let json: unknown;
    try {
      json = value.toJSON();
    } catch (error) {
      throw new TypeError(`${path}: ${messageOf(error)}`);
    }
    return plainCapture(json, path);
  }
  return value;
}

/** Throw a TypeError naming the first part of `value` that is not JSON. */
export function checkJson(
  value: unknown,
  path: string,
  seen: Set<object> = new Set(),
): asserts value is Json {
  if (value === null || typeof value === "string" || typeof value === "boolean") return;
  if (typeof value === "number") {
    if (!Number.isFinite(value)) throw new TypeError(`${path} is ${value}, which is not JSON`);
    return;
  }
  if (typeof value !== "object") {
    const what = value === undefined ? "undefined" : `a ${typeof value}`;
    throw new TypeError(`${path} is ${what}, which is not JSON`);
  }
  if (seen.has(value)) throw new TypeError(`${path} is a circular reference`);
  seen.add(value);
  if (Array.isArray(value)) {
    value.forEach((item, index) => checkJson(item, `${path}[${index}]`, seen));
  } else {
    const proto: unknown = Object.getPrototypeOf(value);
    if (proto !== Object.prototype && proto !== null) {
      const name = value.constructor?.name || "non-plain object";
      throw new TypeError(`${path} is a ${name}, which is not JSON`);
    }
    for (const [key, item] of Object.entries(value)) checkJson(item, `${path}.${key}`, seen);
  }
  seen.delete(value);
}
