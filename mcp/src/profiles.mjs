// Three shapes of one server, chosen with CODEMOD_MCP_PROFILE:
//   codefirst  api_docs + execute; one-line repo.* helpers shown first          (default)
//   lookup     api_docs + execute + definition/references/callers/grep/outline
//   bench      lookup's tools, with descriptions and instructions for a coding agent working on a task
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { compactRecipe, INSTRUCTION_RECIPES } from "./cookbook.mjs";

export const PROFILES = ["codefirst", "lookup", "bench"];

export function profileFromEnv(value) {
  const p = (value ?? "codefirst").trim().toLowerCase() || "codefirst";
  if (!PROFILES.includes(p)) throw new Error(`CODEMOD_MCP_PROFILE must be one of ${PROFILES.join(", ")}, not ${JSON.stringify(value)}`);
  return p;
}

export const hasLookupTools = (profile) => profile === "lookup" || profile === "bench";

/** The server's instructions for a profile, built from the frame, the profile's sections and the cookbook. */
export function buildInstructions(profile, { dir, recipes, defaultTarget }) {
  const read = (name) => readFileSync(join(dir, name), "utf8").trim();
  const byId = new Map(recipes.map((r) => [r.id, r]));
  const picked = INSTRUCTION_RECIPES.map((id) => byId.get(id)).filter(Boolean).map(compactRecipe).join("\n\n");
  const others = recipes.filter((r) => !INSTRUCTION_RECIPES.includes(r.id)).map((r) => `${r.id} ${r.title}`);
  const recipesText = `${picked}\n\nMore recipes in \`api_docs\` (e.g. \`api_docs({ query: "recipe 14" })\`): ${others.join("; ")}.`;
  const lookup = hasLookupTools(profile);
  const helpers = lookup ? `\n${read("lookup.md")}\n` : `\n${read("codefirst.md")}\n`;
  const profileText = profile === "bench" ? `${read("bench.md")}\n` : "";
  return read("frame.md")
    .replace("{{target}}", defaultTarget ? `\`${defaultTarget}\`` : "the server's working directory")
    .replace("{{codemode}}", lookup ? ", and the lookup tools the same way (`tools.codemod.references({ symbol })`)" : "")
    .replace("{{helpers}}", helpers)
    .replace("{{recipes}}", recipesText)
    .replace("{{profile}}\n", profileText)
    .trim();
}

const EXECUTE_BASE =
  "Runs TypeScript as the body of main() against a local repo, with the codemod APIs and repo.* helpers bound. `return` JSON. Dry run by default: output, logs and one diff per file, nothing written. sandbox: true applies to a throwaway copy and runs commands there; apply: true writes; allow grants shell/network/ai. approval() returns status 'pending' with how to continue.";

/** Tool descriptions per profile. */
export function descriptions(profile) {
  const api_docs =
    "Codemod API reference: functions, types, worked examples and recipes for writing execute() code. It does not search your codebase: to search the codebase, use execute()" +
    (hasLookupTools(profile) ? " or the grep/definition/references tools." : ".");
  if (profile === "bench") {
    return {
      api_docs,
      execute:
        "Search, understand and change the repo with a short program: forEachFile over files (text + structural matches), symbols/callGraph/dataflow across files, multi-file edits reviewed as one diff, tests in a sandbox. Use it when a question spans several files or conditions, or the same edit goes in many places. " +
        EXECUTE_BASE,
      definition:
        "Jump to where a symbol is declared. `symbol`: a name (\"CsrfViewMiddleware\") or a position (\"src/app.ts:42\", \"pkg/views.py:4:Name\"), which follows imports to the declaration. JS/TS and Python. Answer: path:line: text.",
      references:
        "Every place a symbol is used, across files, through imports, aliases and re-exports; same-name locals are not mixed in. Use before changing a function, class or setting so the change covers every use. `symbol`: a name or \"file:line[:col|:name]\". Paged, 50 per page.",
      callers:
        "Call sites of a function, method or class, with the function each call is in. Use before changing a signature or behavior. `symbol`: a name or \"file:line\". JS/TS and Python. Paged, 50 per page.",
      grep: "Fast text search over the repo, skipping git-ignored files: path:line: text. `pattern` is plain text unless regex: true; `glob` narrows the files (\"**/*.py\"). Paged, 50 per page.",
      outline: "A file's classes, functions, methods and top-level names with their lines, so you read only the part you need. JS/TS and Python.",
    };
  }
  if (profile === "lookup") {
    return {
      api_docs,
      execute:
        "Use it for questions that span many files (forEachFile: text plus structural matches in one call), references/callers through aliases and re-exports, dataflow, and multi-file edits reviewed as one diff. " +
        EXECUTE_BASE,
      definition: "Where a symbol is declared: by name, or at a use (\"file:line[:col|:name]\"), following imports. JS/TS and Python. Compact path:line answers.",
      references: "Every reference to a symbol across files (semantic: imports, aliases, re-exports). By name or \"file:line[:col|:name]\". Paged, 50 per page.",
      callers: "Call sites of a function or class, with the calling function. By name or \"file:line\". Paged, 50 per page.",
      grep: "Text search, ignore-aware, on forEachFile: path:line: text. Plain text unless regex: true; glob narrows files. Paged, 50 per page.",
      outline: "Declarations in one file with their lines (classes with members). JS/TS and Python.",
    };
  }
  return {
    api_docs,
    execute:
      "Use it to search the codebase (forEachFile: text plus structural matches, compact file:line rows; or the one-line helpers repo.grep/def/refs/callers/outline), for references and callers through aliases and re-exports, dataflow, multi-file edits reviewed as one diff, and testing an edit in a sandbox; plain read/grep is fine for one known file. " +
      EXECUTE_BASE,
  };
}
