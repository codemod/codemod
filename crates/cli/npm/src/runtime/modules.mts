// The older `codemod:*` spelling of the codemod modules, and this package's
// Node.js implementations they resolve to. `codemod/workflow` and the rest
// need no mapping: they are this package's own exports.

import { builtinModules } from "node:module";

// Paths of the built files, next to the built form of this one.
const MODULES: Readonly<Record<string, string>> = {
  "codemod:workflow": "./workflow.mjs",
  "codemod:deps": "./deps.mjs",
  "codemod:git": "./git.mjs",
  "codemod:ai": "./ai.mjs",
  "codemod:files": "./files.mjs",
  "codemod:ast-grep": "./ast-grep.mjs",
  "codemod:semantic": "./semantic.mjs",
  "codemod:runtime": "./runtime.mjs",
  // Codemod 1.x's `codemod:llm`: `generate` is in `codemod/ai` now.
  "codemod:llm": "./ai.mjs",
  // What workflows `codemod workflow upgrade` wrote before `codemod/compat`
  // existed import `jssgFile` and `jssgWouldChange` from: the same module.
  "codemod-internal:jssg-compat": "./jssg-compat.mjs",
};

export const CODEMOD_MODULES: readonly string[] = Object.keys(MODULES);

/**
 * Throws, saying where it went, for a codemod module 2.0 replaced:
 * `codemod/assess` is `codemod/ai`, where `assess` is called `ask`, and
 * `generate` of `codemod/llm` is in `codemod/ai` too.
 * @internal
 */
export function refuseRemovedModule(specifier: string): void {
  if (specifier === "codemod/assess" || specifier === "codemod:assess") {
    throw new Error(
      `'${specifier}' moved to "codemod/ai", where assess is called ask: import { ask, yesNo, choice, number, list } from "codemod/ai"`,
    );
  }
  if (specifier === "codemod/llm") {
    throw new Error(`'${specifier}' moved to "codemod/ai": import { generate } from "codemod/ai"`);
  }
}

/**
 * The URL an older `codemod:*` specifier resolves to, or undefined.
 * @experimental
 */
export function resolveCodemodModule(specifier: string): string | undefined {
  const path = MODULES[specifier];
  return path ? new URL(path, import.meta.url).href : undefined;
}

// Node.js's built-in modules as workflow code may import them, as the CLI
// gives them (crates/workflow/src/build.rs). The workflow body has these:
const MODULES_IN_BODY: readonly string[] = [
  "path",
  "url",
  "util",
  "buffer",
  "string_decoder",
  "assert",
  "events",
  "zlib",
  "stream/web",
];
// and steps and callbacks also these (`child_process` only says to use `shell()`):
const MODULES_IN_CALLBACKS: readonly string[] = [
  "crypto",
  "os",
  "perf_hooks",
  "tty",
  "module",
  "child_process",
  "console",
];

/**
 * Why workflow code cannot import the built-in module `specifier`, or
 * undefined when it can (or it is not a built-in): the CLI's isolates have
 * no other built-in modules, so a workflow that imported one here would
 * fail there. The words of `unavailable_module` in
 * crates/workflow/src/build.rs.
 * @internal
 */
export function unavailableModule(specifier: string): string | undefined {
  const bare = specifier.startsWith("node:") ? specifier.slice(5) : specifier;
  if (MODULES_IN_BODY.includes(bare) || MODULES_IN_CALLBACKS.includes(bare)) return undefined;
  if (!specifier.startsWith("node:") && !builtinModules.includes(bare)) return undefined;
  if (bare === "fs" || bare === "fs/promises") return undefined;
  let instead: string;
  if (["net", "http", "https", "http2", "dns", "dns/promises", "dgram", "tls"].includes(bare)) {
    instead =
      'declare the request as a step, await step("label", http(url, options)), so it is recorded and not sent again on resume';
  } else if (bare === "timers" || bare === "timers/promises") {
    instead = 'wait between steps with await sleep("10s")';
  } else if (bare === "worker_threads" || bare === "cluster") {
    instead = 'run commands with await step("label", shell(command))';
  } else {
    const names = (list: readonly string[]) => list.map((name) => `node:${name}`).join(", ");
    instead = `the built-in modules it may import are ${names(MODULES_IN_BODY)}, and in steps and callbacks also ${names(MODULES_IN_CALLBACKS)}`;
  }
  return `'${specifier}' is not available to workflow code: ${instead}`;
}
