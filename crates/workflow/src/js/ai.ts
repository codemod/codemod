// The `codemod/ai` module of the engine's QuickJS context: `agent`, the
// coding-agent step, from the orchestrator, and `ask` with its question
// builders (`codemod-internal:ask`). Inside steps and callbacks
// `codemod/ai` is `isolate_ai.ts`.

import { aiTasks } from "codemod-internal:orchestrator";

export { ask, choice, list, number, yesNo } from "codemod-internal:ask";

export const { agent } = aiTasks;

/** `generate` asks the LLM from a step; the body says where to call it. */
export function generate(): Promise<never> {
  return Promise.reject(
    new Error(
      "generate() works inside a function step or a forEachFile callback, not in the workflow body",
    ),
  );
}
