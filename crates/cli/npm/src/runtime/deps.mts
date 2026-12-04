// `codemod:deps` in Node.js and Bun. The dependency APIs need the engine's
// lockfile reader and registry client, which only the codemod CLI has. They
// are exported here so a workflow that imports them still loads, and fail
// with a clear message when used. `dependencies().install()` is a step,
// which the engine runs on both hosts.

import { context, experimental } from "./context.mts";
import { depsTasks } from "./orchestrator.mts";

const QUICKJS_ONLY =
  'is not available on the Node.js host yet: run the workflow with the codemod CLI, or test it with { host: "quickjs" }';

function unavailable(what: string, api = "codemod/deps.semver"): never {
  experimental(api);
  throw new Error(`${what} ${QUICKJS_ONLY}`);
}

export function dependencyGraph(..._args: unknown[]): never {
  return unavailable("dependencyGraph()", "codemod/deps.dependencyGraph");
}

/** `install(options)`, a step of the workflow body. */
function install(options?: unknown): unknown {
  if (context.getStore()?.step) {
    throw new Error(
      "install() is a step: await step(dependencies().install()) in the workflow body",
    );
  }
  return depsTasks.install(options);
}

/** `install()`; the rest of `dependencies()` says it needs the CLI. */
const dependenciesObject: object = new Proxy(Object.freeze({ install }), {
  get(target, key) {
    if (key === "install") return target.install;
    // Not a thenable, and printable.
    if (typeof key === "symbol" || key === "then" || key === "toJSON") return undefined;
    return unavailable("dependencies()", "codemod/deps.dependencies");
  },
});

export function dependencies(..._args: unknown[]): object {
  return dependenciesObject;
}

function registryLookup(ecosystem: string): Promise<never> {
  experimental("codemod/deps.registry");
  return Promise.reject(new Error(`registry.${ecosystem}() ${QUICKJS_ONLY}`));
}

export const registry = Object.freeze({
  npm: (_name: string): Promise<never> => registryLookup("npm"),
  cargo: (_name: string): Promise<never> => registryLookup("cargo"),
  pypi: (_name: string): Promise<never> => registryLookup("pypi"),
});

export const semver = Object.freeze({
  satisfies: (): never => unavailable("semver.satisfies()"),
  compare: (): never => unavailable("semver.compare()"),
  gt: (): never => unavailable("semver.gt()"),
  gte: (): never => unavailable("semver.gte()"),
  lt: (): never => unavailable("semver.lt()"),
  lte: (): never => unavailable("semver.lte()"),
  isBreaking: (): never => unavailable("semver.isBreaking()"),
  isPrerelease: (): never => unavailable("semver.isPrerelease()"),
  minVersion: (): never => unavailable("semver.minVersion()"),
  major: (): never => unavailable("semver.major()"),
  coerce: (): never => unavailable("semver.coerce()"),
  maxSatisfying: (): never => unavailable("semver.maxSatisfying()"),
  validRange: (): never => unavailable("semver.validRange()"),
});
