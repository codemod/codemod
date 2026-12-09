// `codemod/ai` inside steps and callbacks, and the files they import: `ask`
// and its question builders work here; `agent` only starts a step from the
// workflow body, so calling it here says so. Importing it still works, for
// helpers the body and callbacks share.

export { ask, choice, list, number, yesNo } from "codemod-internal:ask";

/**
 * `generate`: the engine's LLM client, which was `codemod/llm`. That module
 * exists where the run grants the fetch capability; elsewhere importing it
 * fails, saying so.
 */
export async function generate(request: unknown): Promise<unknown> {
  const specifier = "codemod/llm";
  const llm = (await import(specifier)) as { generate(request: unknown): Promise<unknown> };
  return llm.generate(request);
}

export function agent(): never {
  throw new Error(
    "agent() can only be called in the workflow body, not inside a step or forEachFile callback",
  );
}
