// The body of a workflow, which runs again on every resume. `workflow` in
// Blood runs the steps it starts and keeps the records.

import { host } from "codemod-internal:engine";
import { described } from "codemod-internal:arguments";
import "codemod-internal:nodes";

/** What the program wants. The texts are JSON. */
interface Opening {
  /** What the body is called with. */
  input: string;
  /** The steps that earlier executions recorded. */
  history: string;
  testPlan: string;
  startedAt: number;
  seed: number;
}

/** `Ending.read` in js.blood reads it. */
type Ending = { how: string; [detail: string]: unknown };

const globals = globalThis as unknown as Record<string, any>;

/** The body's promise, once it runs. */
let body: Promise<unknown> | undefined;
/** How the body's promise ended, before that is the ending. */
let settled: (() => Ending) | undefined;
let ended = false;
let inFlight = 0;
let finish: () => void;
const over = new Promise<void>((resolve) => (finish = resolve));

/**
 * An async function that is interrupted never settles its promise, so the body
 * does not start in this one.
 */
export function run(): Promise<void> {
  Promise.resolve()
    .then(start)
    .catch((error) => {
      end(() => failed(described(error)));
      finish();
    });
  return over;
}

async function start(): Promise<void> {
  const opening: Opening = host("body.opening");
  installHost(opening);
  await import("codemod-internal:body-globals" as string);
  globals.__codemodExperimentalAssess = () => host("experimental", "codemod/ai.ask");
  // The runtime, even when the workflow never imports it.
  await import("codemod/workflow" as string);
  const { default: main } = await import("workflow.js" as string);
  const returned = main(JSON.parse(opening.input));
  if (!(returned instanceof Promise)) {
    end(() => ({ how: "succeeded", value: returned }));
    return finish();
  }
  body = returned;
  returned.then(
    (value) => (settled = () => ({ how: "succeeded", value })),
    (error) => (settled = () => rejection(error)),
  );
}

/**
 * What happened while nothing could run: `true` for nothing, `"canceled"`, or
 * how a task ended.
 */
export function wake(news: true | "canceled" | [number, boolean, string]): void {
  if (!body) {
    // It has not started, and nothing can start it.
    end(() =>
      news === "canceled"
        ? { how: "canceled" }
        : failed("Error blocking on a promise resulted in a dead lock"),
    );
    return finish();
  }
  if (Array.isArray(news)) {
    inFlight--;
    try {
      globals.__workflowSettle(...news);
    } catch (error) {
      end(() => failed(described(error)));
    }
    return;
  }
  if (news === "canceled") end(() => ({ how: "canceled" }));
  else if (!ended) {
    // Replayed steps settle one at a time, each after the body has reacted to
    // the one before.
    try {
      if (globals.__workflowReplayNext()) return;
    } catch (error) {
      settled = () => failed(described(error));
    }
    if (settled) end(settled);
  }
  // Tasks still running are waited for, so their outcomes are recorded before
  // the run reports. Without an ending, the body waits for what nothing will
  // settle.
  if (inFlight === 0) finish();
  else host("body.asleep");
}

/** Say how the run ends; no step starts from here on. */
function end(how: () => Ending): void {
  if (ended) return;
  ended = true;
  let told: string;
  try {
    told = JSON.stringify(how());
  } catch (error) {
    told = JSON.stringify(failed(described(error)));
  }
  host("body.ended", told);
  try {
    globals.__workflowClose?.();
  } catch {
    // The ending is known already.
  }
}

const failed = (error: string): Ending => ({ how: "failed", error });

/**
 * A rejected body, by the error's `name`. The message is `Name: message`, as
 * the Node.js host reports it.
 */
function rejection(error: any): Ending {
  if ((typeof error !== "object" && typeof error !== "function") || error === null) {
    return failed(String(error));
  }
  const text = (value: unknown, otherwise: string) =>
    typeof value === "string" ? value : otherwise;
  const name = text(error.name, "Error");
  const message = text(error.message, "");
  switch (name) {
    case "CanceledError":
      return { how: "canceled" };
    case "AwaitingApprovalError":
      return { how: "awaiting_approval", message };
    case "RejectedError":
      return { how: "rejected", message };
    case "WorkflowFailure": {
      // `fail()` checked both.
      const { output = null, exitCode } = error;
      if (Number.isInteger(exitCode) && exitCode >= 1 && exitCode <= 125) {
        return { how: "failed_with_output", error: message, output, exit_code: exitCode };
      }
    }
  }
  return failed(`${name}: ${message}`);
}

/** `RawHost` in crates/workflow/src/js/globals.d.ts. */
function installHost(opening: Opening): void {
  const realNow = Date.now;
  let clock = opening.startedAt;
  let last = 0;
  /** A call whose error is one of reading its argument, as Rust's was. */
  const reading =
    (from: string, to: string, call: (...args: any[]) => unknown) =>
    (...args: unknown[]): unknown => {
      try {
        return call(...args);
      } catch (error) {
        throw new TypeError(
          `Error converting from js '${from}' into type '${to}': ${(error as Error).message}`,
        );
      }
    };
  globals.__workflowHost = {
    history: () => opening.history,
    testPlan: () => opening.testPlan,
    seed: () => opening.seed,
    now: () => realNow(),
    clock: () => clock,
    advanceClock: (ms: number) => void (clock = Math.max(clock, Math.trunc(ms))),
    record: (entry: string, ms: number) => {
      try {
        host("record", entry, Math.trunc(Math.max(ms, 0)));
      } catch (error) {
        throw new Error(`IO Error: ${(error as Error).message}`);
      }
    },
    event: reading("event", "step event", (event) => void host("event-of-step", event)),
    fingerprint: reading("fingerprint", "string", (text) => host("fingerprint", text)),
    evaluate: reading("expression", "value", (...args) => host("evaluate", ...args)),
    semver: (...args: unknown[]) => host("semver", ...args),
    canceled: () => host("step-canceled") !== false,
    log: (line: string) => host("log", line),
    stop: () => host("stop"),
    start: (request: string) => {
      inFlight++;
      host("start", ++last, request);
      return last;
    },
  };
}
