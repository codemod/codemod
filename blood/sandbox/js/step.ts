// The JavaScript of one step: a function the build took out of the workflow,
// called once, or for every file. `steps` in Blood gives it its work.

import { host } from "codemod-internal:engine";
import { described } from "codemod-internal:arguments";
import "codemod-internal:nodes";
import "codemod-internal:console";
import {
  installAsk,
  installFileTransforms,
  installLoadedGraph,
  installOldState,
} from "codemod-internal:step-globals";
import "codemod-internal:callback-globals";
export { wake } from "codemod-internal:later";

/** What the program wants, in the order it is done. */
interface Work {
  kind: "load" | "step" | "call" | "graph" | "files" | "fold";
  module: string;
  /** JSON. */
  captures: string;
  language: string | null;
  ask: boolean;
  /** JSON: the arguments of a call, or what a fold starts with. */
  given: string;
  /** JSON, of a graph. */
  lockfiles: string;
  skipped: string;
  /** Files come one at a time, so a 1.x transform may change others too. */
  alone: boolean;
  /** The run is of a workflow.yaml. */
  yaml: boolean;
}

/** What `callback_prelude.ts` exports from every module of a function. */
interface Extracted {
  __init(captures: string, language: string | null): void;
  __runStep(): Promise<string>;
  __runCall(args: string): Promise<string>;
  __runGraph(): Promise<string>;
  __runBatch(paths: string[], texts: string[]): Promise<string>;
  __reduceStart(initial: string): void;
  __reduceOne(output: string, path: string): Promise<void>;
  __reduceEnd(): string;
}

export async function run(): Promise<void> {
  const work: Work = host("step.work");
  if (work.kind === "load") {
    await import(work.module);
    return;
  }
  if (work.ask) installAsk();
  if (work.kind === "graph") {
    installLoadedGraph(work.lockfiles, work.skipped);
    const { __graph } = await import("codemod-internal:dependencies" as string);
    (globalThis as { __dependencyGraph?: unknown }).__dependencyGraph = __graph();
  }
  if (work.kind === "files") {
    if (work.yaml) installOldState();
    if (work.alone) installFileTransforms();
  }
  const code: Extracted = await import(work.module);
  code.__init(work.captures, work.language);
  switch (work.kind) {
    case "step":
      return host("step.done", await code.__runStep());
    case "call":
      return host("step.done", await code.__runCall(work.given));
    case "graph":
      return host("step.done", await code.__runGraph());
    case "files":
      return files(code);
    case "fold":
      return fold(code, work.given);
  }
}

async function files(code: Extracted): Promise<void> {
  for (;;) {
    const batch = host("batch.take");
    if (!batch) return;
    let ran: string;
    try {
      ran = await code.__runBatch(batch.paths, batch.texts);
    } catch (error) {
      host("batch.threw", described(error));
      continue;
    }
    host("batch.ran", ran);
  }
}

async function fold(code: Extracted, initial: string): Promise<void> {
  code.__reduceStart(initial);
  for (;;) {
    const entry = host("fold.take");
    if (!entry) break;
    await code.__reduceOne(entry.output, entry.path);
  }
  host("step.done", code.__reduceEnd());
}
