// What the shared modules of a step (crates/workflow/src/js) expect on the
// global object. Loaded before them, and before any code of the workflow.

import { host } from "codemod-internal:engine";
import { later } from "codemod-internal:later";
import { plainEdits } from "codemod-internal:nodes";

const globals = globalThis as unknown as Record<string, unknown>;

/** Calls whose answers are `ofType` or a `TypeError`, as Rust's were. */
const strict =
  (ofType: string, call: (...args: any[]) => unknown) =>
  (...args: unknown[]): unknown => {
    try {
      return call(...args);
    } catch (error) {
      throw new TypeError(
        `Error converting from js 'string' into type '${ofType}': ${(error as Error).message}`,
      );
    }
  };
const calling =
  (name: string) =>
  (...args: unknown[]): any =>
    host(name, ...args);

globals.__dependencyHost = {
  releases: (ecosystem: string, names: string) => {
    host("experimental", "codemod/deps.registry");
    return later("deps.releases", ecosystem, names);
  },
  semver: strict("ecosystem", (...args) => {
    host("experimental", "codemod/deps.semver");
    return host("semver", ...args);
  }),
  project: () => {
    host("experimental", "codemod/deps.dependencies");
    return host("deps.project");
  },
  edit: calling("deps.edit"),
  graph: calling("graph.load"),
  node: calling("graph.node"),
  nodes: calling("graph.nodes"),
  edges: calling("graph.edges"),
  chains: calling("graph.chains"),
};
globals.__codemodUpgradeHost = { plan: calling("upgrade.plan") };
globals.__codemodExperimentalAssess = () => host("experimental", "codemod/ai.ask");
globals.__codemodCheckWrite = (
  language: string | undefined,
  path: string,
  before: string,
  after: string,
) => host("edits.problem", language ?? null, path, before, after);
globals.__codemodCommit = (changes: unknown, options?: unknown) =>
  host("commit", plainEdits(changes), options);
globals.__codemodHostProcess = host("process");

/** The graph that a `dependencyGraph` step starts with is the program's first. */
export function installLoadedGraph(lockfiles: string, skipped: string): void {
  const value = (answer: string): string => {
    const read = JSON.parse(answer);
    if (typeof read.error === "string") throw new Error(read.error);
    return JSON.stringify(read.value ?? null);
  };
  globals.__graphHost = {
    lockfiles,
    skipped,
    node: (id: number) => host("graph.node", 0, id),
    nodes: (which: string, name: string) => host("graph.nodes", 0, which, name),
    edges: strict("kind", (...args) => value(host("graph.edges", 0, ...args))),
    chains: strict("kind", (...args) => value(host("graph.chains", 0, ...args))),
  };
}

/** `ask()`, for the steps that may. */
export function installAsk(): void {
  globals.__assessHost = { ask: (request: string) => later("ask", request) };
}

/** The state and metrics that 1.x transforms share in a workflow.yaml. */
export function installOldState(): void {
  globals.__codemodV1Host = {
    get: calling("v1.get"),
    set: calling("v1.set"),
    unset: calling("v1.unset"),
    lock: calling("v1.lock"),
    unlock: calling("v1.unlock"),
    releaseAll: calling("v1.release_all"),
    increment: calling("v1.increment"),
    entries: calling("v1.entries"),
  };
}

/** For `jssgFile` from `codemod/compat`, which transforms a callback's file. */
export function installFileTransforms(): void {
  globals.__jssgCompatHost = { begin: calling("own.begin"), end: calling("own.end") };
}
