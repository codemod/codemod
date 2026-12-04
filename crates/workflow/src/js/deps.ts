// The `codemod/deps` module of the engine's QuickJS context: `dependencyGraph`
// from the orchestrator, and `dependencies`, `registry` and `semver` in the
// workflow body.
// Inside steps and callbacks `codemod/deps` is `dependencies.ts`, which runs
// in the isolate.

import { depsTasks } from "codemod-internal:orchestrator";
import { makeSemver } from "codemod-internal:semver";
import { __dependencyGraph } from "codemod/workflow";

export const dependencyGraph = __dependencyGraph;

const OUTSIDE_STEP =
  "dependencies() must run inside a step, so what it reads is recorded: await step(() => dependencies()...)";

/**
 * In the workflow body, the steps of `dependencies()`: `install(options)`.
 * What it reads and edits only works inside a step, so what it reads is
 * recorded; using any of that here throws.
 */
const inBody: object = new Proxy(Object.freeze({ install: depsTasks.install }), {
  get(target, key) {
    if (key === "install") return target.install;
    // Not a thenable, and printable.
    if (typeof key === "symbol" || key === "then" || key === "toJSON") return undefined;
    throw new Error(OUTSIDE_STEP);
  },
});

/** In the body: `install()`. The rest reads the repository, only inside a step, so what it reads is recorded. */
export function dependencies(): object {
  return inBody;
}

/** Package releases from npm, crates.io and PyPI; only inside a step or callback, so the answer is recorded. */
export const registry = Object.freeze({
  npm: () => outsideStep("npm"),
  cargo: () => outsideStep("cargo"),
  pypi: () => outsideStep("pypi"),
});

function outsideStep(ecosystem: string): Promise<never> {
  return Promise.reject(
    new Error(`registry.${ecosystem}(...) must run inside a step, so its answer is recorded`),
  );
}

/** Versions and ranges, by npm rules, Cargo's (`{ ecosystem: "cargo" }`) or PEP 440 (`{ ecosystem: "pypi" }`). */
export const semver = makeSemver((op, ecosystem, a, b) =>
  JSON.parse(globalThis.__workflowHost.semver(op, ecosystem, a, b)),
);
