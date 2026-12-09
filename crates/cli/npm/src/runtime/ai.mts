// `codemod:ai` in Node.js and Bun: `agent`, the coding-agent step, from the
// shared orchestrator; the question builders; and `ask`, which asks through
// the native addon for the step the calling code runs in. The engine answers
// as it does for the CLI (crates/workflow/src/assess): the same context,
// providers and usage.

import * as core from "./ask-core.mts";
import { context, experimental } from "./context.mts";
import { aiTasks } from "./orchestrator.mts";

export const { agent } = aiTasks;

function question<Args extends unknown[], Answer>(build: (...args: Args) => Answer) {
  return (...args: Args): Answer => {
    experimental("codemod/ai.ask");
    return build(...args);
  };
}

export const choice: typeof core.choice = question(core.choice);
export const list: typeof core.list = question(core.list);
export const number = question(core.number);
export const yesNo = question(core.yesNo);

/** `generate`, from what was `codemod/llm`: not on the Node.js host yet. */
export function generate(_request?: unknown): Promise<never> {
  experimental("codemod/ai.generate");
  return Promise.reject(
    new Error(
      "generate() from codemod/ai is not available when Node.js runs the workflow; run it with the codemod CLI",
    ),
  );
}

export const ask = core.makeAsk(() => {
  experimental("codemod/ai.ask");
  const scope = context.getStore();
  const step = scope?.step;
  if (!scope || !step) return undefined;
  return (request: string) => scope.run.assess(step.position, request);
});
