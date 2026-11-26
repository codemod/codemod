// The older `codemod:*` spelling of the codemod modules, and this package's
// Node.js implementations they resolve to. `codemod/workflow` and the rest
// need no mapping: they are this package's own exports.

// Paths of the built files, next to the built form of this one.
const MODULES: Readonly<Record<string, string>> = {
  "codemod:workflow": "./workflow.mjs",
  "codemod:deps": "./deps.mjs",
  "codemod:git": "./git.mjs",
  "codemod:assess": "./assess.mjs",
  "codemod:files": "./files.mjs",
  "codemod:ast-grep": "./ast-grep.mjs",
  "codemod:runtime": "./runtime.mjs",
  "codemod:llm": "./llm.mjs",
  // What workflows `codemod workflow upgrade` wrote before `codemod/compat`
  // existed import `jssgFile` and `jssgWouldChange` from: the same module.
  "codemod-internal:jssg-compat": "./jssg-compat.mjs",
};

export const CODEMOD_MODULES: readonly string[] = Object.keys(MODULES);

/**
 * The URL an older `codemod:*` specifier resolves to, or undefined.
 * @experimental
 */
export function resolveCodemodModule(specifier: string): string | undefined {
  const path = MODULES[specifier];
  return path ? new URL(path, import.meta.url).href : undefined;
}
