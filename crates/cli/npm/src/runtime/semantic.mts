// `codemod/semantic` in Node.js and Bun. The analyses and the node and file
// queries need the engine's semantic provider, which roots parsed here have
// none of. Each throws when called, so a codemod that uses one fails with
// what to do instead of reading "no callers" from a missing export.

import { context } from "./context.mts";
import { createTasks } from "./orchestrator.mts";

const tasks = createTasks();

/**
 * The language server of `language`: `format(paths)` is a step of the
 * workflow body, which the engine runs on this host too.
 */
export function languageServer(language: string): ReturnType<typeof tasks.languageServer> {
  if (context.getStore()?.step) {
    throw new Error(
      "languageServer() can only be called in the workflow body, not inside a step or forEachFile callback",
    );
  }
  return tasks.languageServer(language);
}

/**
 * The public API changes between two git refs, as a step of the workflow
 * body; the engine computes them on this host too.
 */
export function apiDiff(
  ...args: Parameters<typeof tasks.apiDiff>
): ReturnType<typeof tasks.apiDiff> {
  if (context.getStore()?.step) {
    throw new Error(
      "apiDiff() can only be called in the workflow body, not inside a step or forEachFile callback",
    );
  }
  return tasks.apiDiff(...args);
}

/** Semantic events for a TypeScript file or symbol, as a workflow step. */
export function timeline(
  ...args: Parameters<typeof tasks.timeline>
): ReturnType<typeof tasks.timeline> {
  if (context.getStore()?.step) {
    throw new Error(
      "timeline() can only be called in the workflow body, not inside a step or forEachFile callback",
    );
  }
  return tasks.timeline(...args);
}

function needsTheCli(what: string): never {
  throw new Error(
    `${what} is not available on the Node.js host yet: run the workflow with the codemod CLI, or test it with { host: "quickjs" }`,
  );
}

export function callGraph(..._args: unknown[]): never {
  return needsTheCli("callGraph()");
}
export function dataflow(..._args: unknown[]): never {
  return needsTheCli("dataflow()");
}
export function symbols(..._args: unknown[]): never {
  return needsTheCli("symbols()");
}
export function types(..._args: unknown[]): never {
  return needsTheCli("types()");
}
export function entryPoints(..._args: unknown[]): never {
  return needsTheCli("entryPoints()");
}
export function lookup(..._args: unknown[]): never {
  return needsTheCli("lookup()");
}
export function join(..._args: unknown[]): never {
  return needsTheCli("join()");
}
export function crawl(..._args: unknown[]): never {
  return needsTheCli("crawl()");
}
export function mutations(..._args: unknown[]): never {
  return needsTheCli("mutations()");
}
export function resolveExport(..._args: unknown[]): never {
  return needsTheCli("resolveExport()");
}
export function publicSpecifiers(..._args: unknown[]): never {
  return needsTheCli("publicSpecifiers()");
}
export function hasTopLevelEffects(..._args: unknown[]): never {
  return needsTheCli("hasTopLevelEffects()");
}

export default {
  apiDiff,
  timeline,
  callGraph,
  dataflow,
  symbols,
  types,
  entryPoints,
  lookup,
  join,
  crawl,
  mutations,
  resolveExport,
  publicSpecifiers,
  hasTopLevelEffects,
};
