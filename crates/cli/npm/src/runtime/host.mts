// `codemod/host`: run a workflow in this Node.js or Bun process.
//
// The workflow module is imported here (or given already imported), so its
// body, function steps and `forEachFile` callbacks run in this process: they
// can be debugged, covered and mocked like any other code. What the engine
// owns goes through the native addon: the run store, host tasks (`shell`,
// `astGrep`, `shard`, `codemod`, ...), and selecting and committing files.
//
// The rules the CLI holds workflow code to hold here too (guards.mts), so a
// test cannot pass here and fail with the CLI: callbacks have no network,
// processes, file writes outside the file API, `process.env` changes or
// timers, and the body replays its clock and random numbers.

/**
 * Run a workflow in this Node.js or Bun process.
 *
 * ```ts
 * import { runWorkflow } from "codemod/host";
 *
 * const report = await runWorkflow("./my-codemod", { target: "./repo" });
 * if (report.status !== "succeeded") throw new Error(report.error ?? report.status);
 * ```
 *
 * The workflow's body, function steps and `forEachFile` callbacks run here,
 * so they can be debugged, covered and mocked. Host tasks (`shell`,
 * `astGrep`, `shard`, `codemod`, ...) and the run store go through the
 * native addon; `shard`'s functions run in the engine's isolates.
 *
 * The rules the CLI holds workflow code to hold here too. Function steps,
 * `forEachFile` callbacks and reducers use the `file` and `files` APIs,
 * reading files and the analysis APIs, but not `fetch`, `child_process`,
 * writing files (`fs.writeFile`, `fs.mkdir`, ...), changing
 * `process.env`, or timers; use `http()`, `shell()` and `sleep()` steps
 * instead. The body cannot either, and its `Date`, `performance.now`,
 * `Math.random` and `crypto.getRandomValues`/`randomUUID` are replayed, so
 * it issues the same steps on every resume. Code outside a run (the test
 * itself) is untouched. Run packages from the registry with the CLI.
 *
 * @module
 */

import "../register.mts";

import { createHash } from "node:crypto";
import { isAbsolute, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import type { JsonValue } from "../testing/index.mts";
import { addon } from "./addon.mts";
import type { Addon, DecisionModelOptions, FileEffects, NativeRun } from "./addon.mts";
import { context, stepScope, typedCallbacks } from "./context.mts";
import type { BodyClock, RunScope, StepScope } from "./context.mts";
import { bodyClockFor, installGuards } from "./guards.mts";
import { ORCHESTRATOR_VERSION } from "./orchestrator-version.mts";
import {
  AwaitingApprovalError,
  CanceledError,
  WorkflowFailure,
  checkJson,
  createRuntime,
  describeDuration,
  describeError,
  fileHandle,
} from "./orchestrator.mts";
import type {
  Callback,
  Host,
  Json,
  Outcome,
  Runtime,
  Selector,
  StartRequest,
} from "./orchestrator.mts";
import { stepSemantic } from "./semantic.mts";
import { importWorkflow } from "./transforms.mts";
import { callbackId } from "./workflow.mts";

/**
 * A `URL` (`new URL("./workflow.ts", import.meta.url)`); only `file:` URLs are paths.
 * @experimental
 */
export interface UrlLike {
  readonly href: string;
}

/**
 * An `AbortSignal`, or what a test environment has in its place.
 * @experimental
 */
export interface AbortSignalLike {
  readonly aborted: boolean;
  addEventListener?(type: "abort", listener: () => void, options?: { once?: boolean }): void;
  removeEventListener?(type: "abort", listener: () => void): void;
}

/**
 * A workflow module: what `import("./workflow.ts")` gives.
 * @experimental
 */
export interface WorkflowModule {
  default: (context: {
    params: Record<string, JsonValue>;
    target: string;
    dryRun: boolean;
    platform: string;
  }) => unknown;
}

/** @experimental */
export interface HostRunOptions {
  /** The directory the workflow changes. Default: the current directory. */
  target?: string;
  /**
   * The workflow's parameters. With `resume`, the secret ones (`@secret`)
   * again: a run does not store them.
   */
  params?: Record<string, JsonValue>;
  /** A name for the run, where runs are listed. */
  name?: string;
  /** Run every step but change no files. */
  dryRun?: boolean;
  /** Stop after the step with this label (a test run). */
  until?: string;
  /** Results for steps that should not run, by label (a test run). */
  given?: Record<string, JsonValue>;
  /** Give every approval the workflow asks for. Default `true`. */
  approve?: boolean;
  /**
   * With `approve: false`: the questions to approve all the same, by id
   * (`"http:0"`, `"shell:2"`: the kind and the step's key), as
   * `codemod workflow resume --approve <id>` does. Steps that run or send
   * something (`shell`, `agent`, `http`, `pullRequest`) fail unapproved.
   */
  approved?: string[];
  /**
   * @deprecated Capabilities for host tasks' transforms, on top of those
   * codemod.yaml declares. Workflow callbacks get none of them: they are
   * pure, whatever this says.
   */
  capabilities?: ("fs" | "fetch" | "child_process")[];
  /** Which workflow to run when codemod.yaml defines several. */
  workflowName?: string;
  /**
   * `"memory"` (the default) keeps nothing; `"local"` records the run where
   * `codemod workflow list` and `status` show it.
   */
  store?: "memory" | "local";
  /**
   * Continue this run (with `store: "local"`). A run is resumed by the host
   * that started it: one started here cannot be resumed with
   * `codemod workflow resume`, nor one the CLI started here.
   */
  resume?: string;
  /** On resume, repeat an interrupted side-effect step by its position. */
  rerunSteps?: number[];
  /** On resume, skip an interrupted side-effect step and give it a null result. */
  skipSteps?: number[];
  /** The workflow file, when `workflow` is the module itself. */
  path?: string;
  /** Instead of `path`: the directory relative task paths resolve against. */
  workflowDir?: string;
  /** Send `console` output of the workflow's code to the report's events. */
  captureConsole?: boolean;
  /** Stops the run. */
  signal?: AbortSignalLike;
  /**
   * The decision model `ask` of `codemod/ai` asks, over what the workflow's
   * codemod.yaml, the user config and the environment choose. `apiKey` and
   * `baseUrl` are for the provider named here, else the one the run's calls
   * resolve to: a call or nested codemod that picks another provider needs
   * that provider's own key.
   */
  decisionModel?: DecisionModelOptions;
}

/** @experimental */
export type { DecisionModelOptions };

/** @experimental */
export interface HostStepReport {
  readonly position: number;
  readonly label: string;
  /** `"partial"`: the step finished, but some of its files failed. */
  readonly status: "succeeded" | "partial" | "failed";
  readonly result: JsonValue | null;
  readonly error: string | null;
  readonly given: boolean;
}

/** @experimental */
export interface HostRunReport {
  readonly runId: string;
  readonly status:
    | "succeeded"
    | "failed"
    | "canceled"
    | "paused"
    | "rejected"
    | "awaiting-approval"
    | "stopped";
  readonly output: JsonValue | null;
  readonly error: string | null;
  /** The approval the run waits for. */
  readonly awaiting: string | null;
  /** The `until` step the run stopped after. */
  readonly stoppedAt: string | null;
  /**
   * The exit code the CLI ends such a run with, when it is not 0 or 1: the
   * one the workflow gave `fail()`, or 2 for a run that `"succeeded"` with
   * files failed in its steps (they are `"partial"`). `null` otherwise.
   */
  readonly exitCode: number | null;
  readonly steps: readonly HostStepReport[];
  readonly stats: {
    readonly filesModified: number;
    readonly filesUnmodified: number;
    readonly filesWithErrors: number;
  };
  /** What the engine reported while the run progressed. */
  readonly events: readonly ({ readonly event: string } & Record<string, unknown>)[];
}

/**
 * How the workflow's body ended, as `Run.finish` takes it (`Ending` in
 * crates/workflow/src/run.rs); `null` when it cannot end any more.
 */
type BodyEnding =
  | { status: "succeeded"; detail: Json }
  | { status: "failed" | "awaiting-approval" | "rejected"; detail: string }
  | { status: "failed-with-output"; detail: { error: string; output: Json; exitCode: number } }
  | { status: "canceled" }
  | null;

/**
 * Run a workflow (a workflow file, a package directory, or the workflow
 * module itself). Resolves for every outcome; rejects when the workflow
 * cannot be loaded. YAML workflows run only with the CLI.
 *
 * A module (`await import("./workflow.ts")`), for test runners that should
 * load it through their own module system, needs `options.path` (or
 * `options.workflowDir`) so relative task paths resolve. Such a module (and
 * any workflow on Bun) is loaded without the build's changes: imported
 * callbacks load with it and run as plain functions, and `shard`'s
 * `method.function` and `filter` fail. Give those workflows by path.
 * @experimental
 */
export async function runWorkflow(
  workflow: string | UrlLike | WorkflowModule,
  options: HostRunOptions = {},
): Promise<HostRunReport> {
  const native = addon();
  checkAddon(native);
  const { path, load } = locate(workflow, options);
  // A workflow that cannot be loaded is not a run: reject.
  const module = await load();
  const main = module?.default;
  if (typeof main !== "function") {
    throw new TypeError(`${path} must export a default function`);
  }
  if (options.captureConsole) captureConsole();
  const run = native.Run.open({
    workflow: path,
    target: resolve(options.target ?? "."),
    params: options.params ?? {},
    name: options.name,
    dryRun: options.dryRun ?? false,
    until: options.until,
    given: options.given,
    approve: options.approve ?? true,
    approved: options.approved,
    capabilities: options.capabilities ?? [],
    store: options.store,
    resume: options.resume,
    rerunSteps: options.rerunSteps,
    skipSteps: options.skipSteps,
    decisionModel: options.decisionModel,
  });

  run.experimental("codemod/host");

  const body = bodyClockFor(run.startedAt, runSeed(run.runId));
  const flight = inFlight();
  const runtime: Runtime = createRuntime(host(run, flight, body, () => runtime));
  flight.closed = () => runtime.isClosed();
  const scope: RunScope = {
    run,
    runtime,
    captureConsole: options.captureConsole ?? false,
    body,
  };
  const abort = () => run.cancel();
  if (options.signal?.aborted) abort();
  options.signal?.addEventListener?.("abort", abort, { once: true });

  let ending: BodyEnding;
  try {
    const input = {
      params: run.params,
      target: run.target,
      dryRun: run.dryRun,
      platform: process.platform,
    };
    const ended = context
      .run(scope, async () => main(input))
      .then((output): BodyEnding => ({ status: "succeeded", detail: toJson(output) }));
    ending = await Promise.race([ended, flight.stalled]);
  } catch (error) {
    ending = endingOf(error);
  }
  // Steps still running finish and are recorded before the run reports;
  // none starts from here on.
  runtime.close();
  await flight.idle();
  options.signal?.removeEventListener?.("abort", abort);
  const report = run.finish(JSON.stringify(ending));
  return { ...report, events: run.takeEvents() };
}

// Wrapped before any workflow module loads, so one that keeps `fetch` or
// `setTimeout` from its top level gets the wrapper too. The host's own code
// runs inside runs, so it uses the real ones.
const real = installGuards();

/** The body's seed, as the CLI's (`run_seed` in crates/workflow/src/run.rs). */
function runSeed(runId: string): number {
  return createHash("sha256").update(runId).digest().readUInt32LE(0);
}

let addonChecked = false;

/**
 * The addon and this package share the orchestrator: one from another
 * version would record and replay steps differently.
 */
function checkAddon(native: Addon): void {
  if (addonChecked) return;
  // An addon from before the check by version has no `orchestratorVersion`.
  const built =
    typeof native.orchestratorVersion === "function" ? native.orchestratorVersion() : undefined;
  if (built !== ORCHESTRATOR_VERSION) {
    throw new Error(
      "the codemod native addon is from another version than the codemod package; reinstall codemod so both match (in a checkout, rebuild both: `cargo build -p codemod-node` and `pnpm --filter codemod build`)",
    );
  }
  addonChecked = true;
}

const CONSOLE_METHODS = ["log", "info", "debug", "warn", "error"] as const;

/**
 * Route `console` output of code that runs in a run started with
 * `captureConsole` to the run's logs, by step. Other code is untouched.
 */
function captureConsole(): void {
  const key = Symbol.for("codemod.host.console");
  const shared = globalThis as { [key: symbol]: unknown };
  if (shared[key]) return;
  shared[key] = true;
  for (const method of CONSOLE_METHODS) {
    const original = console[method].bind(console);
    console[method] = (...items: unknown[]) => {
      const store = context.getStore();
      if (!store?.captureConsole) return original(...items);
      store.run.log(
        store.step?.position ?? null,
        items.map(formatLogItem).join(" "),
        method !== "warn" && method !== "error",
      );
    };
  }
}

function formatLogItem(value: unknown): string {
  if (typeof value === "string") return value;
  if (value instanceof Error) return value.stack || `${value.name}: ${value.message}`;
  try {
    return JSON.stringify(value) ?? String(value);
  } catch {
    return String(value);
  }
}

/** Where the workflow is, and how to load it. */
function locate(
  workflow: string | UrlLike | WorkflowModule,
  options: HostRunOptions,
): { path: string; load(): Promise<Partial<WorkflowModule> | undefined> } {
  if (typeof workflow !== "string" && !isUrl(workflow)) {
    if (!options.path && !options.workflowDir) {
      throw new TypeError(
        "runWorkflow(module, { path }): give the workflow file's path, so relative task paths resolve",
      );
    }
    // The file need not exist: only its directory matters here.
    const file = options.path
      ? resolve(String(options.path))
      : resolve(String(options.workflowDir), "workflow.ts");
    return { path: file, load: async () => workflow };
  }
  const source = isUrl(workflow) ? fileURLToPath(workflow.href) : String(workflow);
  const path = addon().resolveWorkflow(
    isAbsolute(source) ? source : resolve(source),
    options.workflowName ?? null,
  );
  if (!/\.m?ts$|\.m?js$/.test(path)) {
    throw new Error(
      `${path} is not a TypeScript workflow; run YAML workflows with the codemod CLI, or upgrade them with \`codemod workflow upgrade\``,
    );
  }
  // Marked for the load hook, which applies the build's changes to what
  // the engine runs (see transforms.mts).
  return { path, load: () => importWorkflow(path) as Promise<Partial<WorkflowModule>> };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object";
}

// Not `instanceof URL`: test environments may have their own URL class.
function isUrl(value: unknown): value is UrlLike {
  return isRecord(value) && typeof value.href === "string";
}

/** Steps in flight. */
interface Flight {
  /** Whether the run is closed: set once the runtime exists. */
  closed: () => boolean;
  /**
   * Resolves (with `null`) when the run is closed and nothing is running:
   * the body may be waiting on steps that will never start, as after a
   * test's `until` step.
   */
  readonly stalled: Promise<null>;
  begin(): void;
  end(): void;
  /** Look again once the body has reacted to whatever just happened. */
  check(): void;
  /** Resolves once nothing is running. */
  idle(): Promise<void>;
}

function inFlight(): Flight {
  let count = 0;
  let stall: (ending: null) => void = () => {};
  const waiters: (() => void)[] = [];
  const flight: Flight = {
    closed: () => false,
    stalled: new Promise<null>((resolvePromise) => (stall = resolvePromise)),
    begin() {
      count++;
    },
    end() {
      count--;
      flight.check();
    },
    check() {
      real.setImmediate(() => {
        if (count !== 0) return;
        if (flight.closed()) stall(null);
        for (const waiter of waiters.splice(0)) waiter();
      });
    },
    idle() {
      return new Promise<void>((resolvePromise) => {
        waiters.push(resolvePromise);
        flight.check();
      });
    },
  };
  return flight;
}

function host(run: NativeRun, flight: Flight, body: BodyClock, runtime: () => Runtime): Host {
  // Replayed steps settle one per turn of the event loop, so the body reacts
  // to each before the next.
  let replaying = false;
  const replay = () => {
    replaying = runtime().replayNext();
    if (replaying) real.setImmediate(replay);
  };
  return {
    history: () => run.history(),
    record: (entry, ms) => run.record(JSON.stringify(entry), ms),
    event: (event) => run.event(JSON.stringify(event)),
    canceled: () => run.refusesSteps(),
    // The real time, for records; the body's clock moves to what they say.
    now: () => real.dateNow(),
    advanceClock: (ms) => body.advance(ms),
    testPlan: () => run.testPlan(),
    stop() {
      run.stop();
      flight.check();
    },
    wake() {
      if (replaying) return;
      replaying = true;
      real.setImmediate(replay);
    },
    evaluate: (kind, expression, scope) => run.evaluate(kind, expression, JSON.stringify(scope)),
    fingerprint: (text) => run.fingerprint(text),
    callbackId,
    async start(request) {
      const { fn, ...task } = request;
      flight.begin();
      try {
        if (fn) return await within(task.timeoutMs, (limit) => runInPlace(run, task, fn, limit));
        if (task.reducer && task.task.kind === "astGrep") {
          return await within(task.timeoutMs, (limit) => astGrepReduced(run, task, limit));
        }
        return await runNative(run, task);
      } finally {
        flight.end();
      }
    },
  };
}

async function runNative(run: NativeRun, task: InPlaceTask): Promise<Outcome> {
  try {
    return await run.runTask(JSON.stringify(task));
  } catch (error) {
    throw payloadOf(error);
  }
}

/** A host task rejected with `{ name, message }` as JSON in the message. */
function payloadOf(error: unknown): { name: string; message: string } {
  const message = isRecord(error) && typeof error.message === "string" ? error.message : undefined;
  try {
    const payload: unknown = JSON.parse(message ?? "");
    if (isRecord(payload) && typeof payload.message === "string") {
      return { name: String(payload.name ?? "Error"), message: payload.message };
    }
  } catch {
    // a plain message
  }
  return { name: "Error", message: message ?? String(error) };
}

// ----------------------------------------------------------- in place ---

/** A task this process runs itself: its request, without the function. */
type InPlaceTask = Omit<StartRequest, "fn">;

/** Set when a step's time is up, for work that can stop between two things. */
interface Limit {
  expired: boolean;
  /** Also checks elapsed time when synchronous work has delayed the timer. */
  check(): void;
}

/**
 * Run `work` for at most `ms`. JavaScript that is running cannot be stopped
 * from outside: when the time is up the step fails, `limit.expired` tells
 * the work to stop where it can, and whatever it still does is discarded.
 */
async function within<T>(ms: number | undefined, work: (limit: Limit) => Promise<T>): Promise<T> {
  const started = real.performanceNow();
  const timeout = (ms: number) => ({
    name: "Error",
    message: `timed out after ${describeDuration(ms)}`,
  });
  const limit: Limit = {
    expired: false,
    check() {
      if (ms !== undefined && (limit.expired || real.performanceNow() - started >= ms))
        throw timeout(ms);
    },
  };
  if (ms === undefined) return work(limit);
  let timer: ReturnType<typeof setTimeout> | undefined;
  const late = new Promise<never>((_, reject) => {
    timer = real.setTimeout(() => {
      limit.expired = true;
      reject(timeout(ms));
    }, ms);
  });
  try {
    const value = await Promise.race([work(limit), late]);
    // Work that never waited kept the timer from firing: still too late.
    limit.check();
    return value;
  } finally {
    real.clearTimeout(timer);
  }
}

async function runInPlace(
  run: NativeRun,
  task: InPlaceTask,
  fn: Callback,
  limit: Limit,
): Promise<Outcome> {
  const outer = context.getStore();
  if (!outer) throw new Error("a step started outside its run");
  if (task.task.kind === "function") {
    const step = stepScope(task.position, task.label);
    step.semantic = stepSemantic(
      run,
      step,
      undefined,
      String(fn),
      undefined,
      undefined,
      typedCallbacks.has(fn),
    );
    const files = run.targetFiles();
    let value: unknown;
    try {
      value = await context.run({ ...outer, step, files }, () => fn());
    } finally {
      step.semantic.close();
    }
    const syntaxErrors = syntaxErrorsLine(step.syntaxErrors);
    if (syntaxErrors) run.log(task.position, syntaxErrors);
    // A failure reported with failStep() stands even if the code caught it.
    if (step.failure !== undefined) throw new Error(step.failure);
    const result = value === undefined ? null : value;
    checkJson(result, "the step's result");
    const created = files.created();
    limit.check();
    if (created.length) {
      await run.commitFiles(task.position, task.label, "[]", JSON.stringify(created));
    }
    return { result };
  }
  if (task.task.kind === "forEachFile") return forEachFile(run, outer, task, fn, limit);
  throw new Error(`cannot run a ${task.task.kind} task in place`);
}

/**
 * The step's log line naming the files whose syntax tree had errors, as the
 * CLI writes it (`syntax_errors_line` in crates/workflow/src/tasks/isolate.rs).
 */
function syntaxErrorsLine(files: Set<string>): string | undefined {
  const NAMED = 10;
  if (files.size === 0) return undefined;
  const paths = [...files].sort();
  const one = paths.length === 1;
  const more = paths.length - NAMED;
  return `${paths.length} ${one ? "file has" : "files have"} syntax errors; patterns and lookups may miss code in ${one ? "it" : "them"}: ${paths.slice(0, NAMED).join(", ")}${more > 0 ? ` and ${more} more` : ""}`;
}

async function forEachFile(
  run: NativeRun,
  outer: RunScope,
  task: InPlaceTask,
  fn: Callback,
  limit: Limit,
): Promise<Outcome> {
  const selector = task.task.selector as Selector;
  const { language, files } = await run.selectFiles(JSON.stringify(selector));
  const step = stepScope(task.position, task.label, language ?? undefined);
  step.semantic = stepSemantic(
    run,
    step,
    files.map(([path]) => path),
    String(fn),
    selector.semanticScope,
    typeof task.task.callback === "string" ? task.task.callback : undefined,
    typedCallbacks.has(fn),
  );
  try {
    return await forEachFileIn(run, outer, task, fn, limit, step, files);
  } finally {
    step.semantic.close();
  }
}

async function forEachFileIn(
  run: NativeRun,
  outer: RunScope,
  task: InPlaceTask,
  fn: Callback,
  limit: Limit,
  step: StepScope,
  files: [path: string, text: string][],
): Promise<Outcome> {
  const selector = task.task.selector as Selector;
  const total = files.length;
  const every = Math.max(1, Math.floor(total / 100));
  let processed = 0;
  const outputs: ({ output: Json } | undefined)[] = Array.from({ length: total });
  const failures: { path: string; error: string }[] = [];
  const effects: FileEffects[] = [];
  // What the reducer creates.
  const created: [string, string][] = [];
  const concurrency = selector.concurrency ?? 1;
  const fold = task.reducer ? inOrderFold(task, outer, step, concurrency, created) : undefined;

  const one = async (index: number, [path, text]: [path: string, text: string]) => {
    const { file, effects: done, recoveredSyntax, close } = fileHandle(path, text, step.language);
    const targetFiles = run.targetFiles();
    try {
      step.failure = undefined;
      const output = await context.run({ ...outer, step, files: targetFiles }, () => fn(file));
      // A failure reported with failFile() stands even if the callback
      // caught it. With files in flight together it cannot be told whose it
      // was, as in the CLI.
      if (step.failure !== undefined && concurrency === 1) {
        failures.push({ path, error: step.failure });
        return;
      }
      if (output !== undefined) {
        checkJson(output, "return value");
        if (fold) fold.output(index, path, output);
        else outputs[index] = { output };
      }
      // Its new files go with its changes: refused, it keeps neither.
      const made = targetFiles.created();
      if (done.length || made.length)
        effects.push({ path, original: text, effects: done, created: made });
      if (recoveredSyntax()) step.syntaxErrors.add(path);
    } catch (error) {
      failures.push({ path, error: describeError(error) });
    } finally {
      fold?.done(index);
      close();
      processed++;
      if (processed === total || processed % every === 0) {
        run.progress(task.position, processed, total);
      }
    }
  };

  let next = 0;
  let sinceTurn = 0;
  const worker = async () => {
    for (;;) {
      const index = next++;
      const file = files[index];
      if (!file) return;
      // Callbacks that never wait would keep the event loop to themselves:
      // give it a turn now and then, so a cancel can arrive.
      if (++sinceTurn >= 64) {
        sinceTurn = 0;
        await new Promise((turn) => real.setImmediate(turn));
      }
      if (run.refusesSteps()) throw new CanceledError();
      if (limit.expired || fold?.failed) return;
      // Stay within the fold's window, as the engine does.
      if (fold) await fold.room(index);
      if (limit.expired || fold?.failed) return;
      await one(index, file);
    }
  };
  await Promise.all(Array.from({ length: Math.min(concurrency, total) }, worker));
  // Out of time: the step has already failed, and nothing it did is written.
  if (limit.expired) throw new CanceledError("the step ran out of time");
  // A reducer that failed fails the step before anything is written.
  const reduced = fold ? await fold.end() : undefined;
  // The reducer may have finished after the step ran out of time.
  if (limit.expired) throw new CanceledError("the step ran out of time");

  effects.sort((a, b) => comparePaths(a.path, b.path));
  const committed = await run.commitFiles(
    task.position,
    task.label,
    JSON.stringify(effects),
    JSON.stringify(created),
  );
  const allFailures = [...failures, ...committed.failures].sort((a, b) =>
    comparePaths(a.path, b.path),
  );
  // A callback whose changes the commit refused (they clash with another
  // callback's, or rename outside the target) failed: its output is not
  // part of the step's result, as in the CLI.
  const refused = new Set(committed.failures.map((failure) => failure.path));
  files.forEach(([path], index) => {
    if (refused.has(path)) outputs[index] = undefined;
  });
  const syntaxErrors = syntaxErrorsLine(step.syntaxErrors);
  if (syntaxErrors) run.log(task.position, syntaxErrors);
  // As the CLI does: each file that failed, then its error.
  for (const { path, error } of allFailures) {
    run.log(task.position, path);
    for (const line of error.split("\n")) run.log(task.position, `  ${line}`);
  }
  // The step fails when the callback failed on every file, and is partial
  // when it failed on some.
  const [first] = allFailures;
  if (first && allFailures.length === total) {
    throw Object.assign(
      new Error(`${total} of ${total} files failed; first error: ${first.path}: ${first.error}`),
      { files: { failed: total, total } },
    );
  }
  const result: Outcome = {
    result: fold
      ? { reduced: reduced ?? null, changes: committed.changes, failures: allFailures }
      : {
          outputs: outputs.flatMap((entry) => (entry ? [entry.output] : [])),
          changes: committed.changes,
          failures: allFailures,
        },
  };
  // What the step's `ask()` calls used, as the CLI reports it.
  if (committed.assessed !== undefined) {
    (result.result as Record<string, Json>).assessed = committed.assessed;
  }
  if (!allFailures.length) return result;
  return {
    ...result,
    partial: `${allFailures.length} of ${total} ${total === 1 ? "file" : "files"} failed`,
  };
}

/**
 * `forEachFile(selector, astGrep(rules), reducer, initial)` here: the rules
 * run in the engine, which stages their edits (`stage`) instead of writing
 * them; the reducer, which runs in place, folds each file's `matchesByFile`
 * entry in path order with the fold callback reducers use; then the staged
 * edits and the files the reducer created are committed together, through
 * the engine's usual checks. A reducer that throws, or a step that runs out
 * of time, drops the staged edits: nothing is written, as with the CLI.
 */
async function astGrepReduced(run: NativeRun, task: InPlaceTask, limit: Limit): Promise<Outcome> {
  const outer = context.getStore();
  if (!outer) throw new Error("a step started outside its run");
  const { reduce: _, ...rules } = task.task;
  // The engine lists each file's counts for the fold; the result keeps
  // them only when the rules asked for them (`byFile: true`).
  const outcome = await runNative(run, {
    ...task,
    task: { ...rules, stage: true, byFile: true } as InPlaceTask["task"],
  });
  let committed = false;
  try {
    limit.check();
    const { matchesByFile = [], ...counts } = (outcome.result ?? {}) as Record<string, Json>;
    const result: Record<string, Json> =
      rules.byFile === true ? { ...counts, matchesByFile } : counts;
    const entries = matchesByFile as { path: string }[];
    const created: [string, string][] = [];
    const fold = inOrderFold(task, outer, stepScope(task.position, task.label), 1, created);
    entries.forEach((entry, index) => {
      fold.output(index, entry.path, entry as unknown as Json);
      fold.done(index);
    });
    const reduced = await fold.end();
    limit.check();
    committed = true;
    const changes = await run.commitStaged(task.position, task.label, JSON.stringify(created));
    return { ...outcome, result: { ...result, changes, reduced } };
  } finally {
    if (!committed) run.discardStaged(task.position);
  }
}

/** Folds a `forEachFile` step's outputs, in the order of its files. */
interface InOrderFold {
  /** What the callback returned for file `index`. */
  output(index: number, path: string, output: Json): void;
  /** File `index` is done: its output, if it has one, can be folded. */
  done(index: number): void;
  /** Resolves once file `index` is within the window of the fold, or it failed. */
  room(index: number): Promise<void>;
  /** Set once the reducer threw: process no more files. */
  readonly failed: boolean;
  /** The folded value, once every file is done; rejects with the reducer's error. */
  end(): Promise<Json>;
}

/**
 * The reducer's fold, as the engine does it: outputs are folded in the
 * order of the step's files (sorted by path) as they arrive, holding only
 * those that arrive before an earlier file's.
 */
function inOrderFold(
  task: InPlaceTask,
  outer: RunScope,
  step: StepScope,
  concurrency: number,
  created: [string, string][],
): InOrderFold {
  const reducer = task.reducer as Callback;
  const reduce = task.task.reduce as { initial: Json };
  let folded: unknown = JSON.parse(JSON.stringify(reduce.initial));
  // How far workers may get ahead of the fold, as in the engine.
  const window = Math.max(concurrency * 4, 1024);
  // The reducer's own scope: a failStep() it catches still fails the step.
  const reducing = stepScope(step.position, step.label, step.language);
  // The step's analysis, as the engine's reducer has it.
  reducing.semantic = step.semantic;
  const files = outer.run.targetFiles();
  const waiting: { index: number; go: () => void }[] = [];
  const wake = () => {
    for (let i = waiting.length - 1; i >= 0; i--) {
      const one = waiting[i]!;
      if (error || one.index < next + window) {
        one.go();
        waiting.splice(i, 1);
      }
    }
  };
  let next = 0;
  const early = new Map<number, { path: string; output: Json } | null>();
  const outputs = new Map<number, { path: string; output: Json }>();
  let chain: Promise<void> = Promise.resolve();
  let error: { error: unknown } | undefined;
  const drain = async () => {
    for (;;) {
      if (error || !early.has(next)) return;
      const entry = early.get(next);
      early.delete(next);
      next++;
      wake();
      if (!entry) continue;
      try {
        reducing.failure = undefined;
        folded = await context.run({ ...outer, step: reducing, files }, () =>
          reducer(folded, entry.output, entry.path),
        );
        if (reducing.failure !== undefined) error = { error: new Error(reducing.failure) };
      } catch (cause) {
        error = { error: cause };
      }
      if (error) wake();
    }
  };
  return {
    output(index, path, output) {
      outputs.set(index, { path, output });
    },
    done(index) {
      early.set(index, outputs.get(index) ?? null);
      outputs.delete(index);
      chain = chain.then(drain);
    },
    room(index) {
      if (error || index < next + window) return Promise.resolve();
      return new Promise((go) => waiting.push({ index, go }));
    },
    get failed() {
      return error !== undefined;
    },
    async end() {
      await chain;
      if (error) throw new Error(`the reducer failed: ${describeError(error.error)}`);
      const result = folded === undefined ? null : folded;
      checkJson(result, "the reducer's result");
      created.push(...files.created());
      return result;
    },
  };
}

// -------------------------------------------------------------- ending ---

/** How a body that threw ended. */
function endingOf(error: unknown): BodyEnding {
  const name = isRecord(error) ? error.name : undefined;
  if (error instanceof CanceledError || name === "CanceledError") {
    return { status: "canceled" };
  }
  if (error instanceof AwaitingApprovalError || name === "AwaitingApprovalError") {
    return { status: "awaiting-approval", detail: String((error as Error).message) };
  }
  if (name === "RejectedError") {
    return { status: "rejected", detail: String((error as Error).message) };
  }
  // `fail()`, which checked both; by name too, for another copy of this package.
  if (
    error instanceof WorkflowFailure ||
    (name === "WorkflowFailure" && isRecord(error) && typeof error.exitCode === "number")
  ) {
    const failure = error as WorkflowFailure;
    return {
      status: "failed-with-output",
      detail: { error: failure.message, output: failure.output, exitCode: failure.exitCode },
    };
  }
  const message =
    isRecord(error) && "message" in error
      ? `${String(name ?? "Error")}: ${String(error.message)}`
      : String(error);
  return { status: "failed", detail: message };
}

/**
 * Paths in the engine's order (`path_order` in tasks/for_each_file.rs): a
 * directory at a time, by UTF-8 bytes, so `a/x` comes before `a-b/x`.
 * A `/` that sorts below every other character compares the same way.
 */
function comparePaths(a: string, b: string): number {
  return Buffer.compare(Buffer.from(a.replaceAll("/", "\0")), Buffer.from(b.replaceAll("/", "\0")));
}

/** A value as JSON keeps it; what JSON has no form for (a function) is null. */
function toJson(value: unknown): Json {
  const text = JSON.stringify(value);
  return text === undefined ? null : (JSON.parse(text) as Json);
}
