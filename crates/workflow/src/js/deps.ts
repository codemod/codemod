// The `codemod/deps` module of the engine's QuickJS context: `dependencyGraph`
// from the orchestrator, and `dependencies`, `registry` and `semver` in the
// workflow body.
// Inside steps and callbacks `codemod/deps` is `dependencies.ts`, which runs
// in the isolate.

import { makeSemver } from "codemod-internal:semver";
import { __dependencyGraph } from "codemod/workflow";

export const dependencyGraph = __dependencyGraph;

/** Reads the repository's dependencies; only inside a step, so what it reads is recorded. */
export function dependencies(): never {
  throw new Error(
    "dependencies() must run inside a step, so what it reads is recorded: await step(() => dependencies()...)",
  );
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
