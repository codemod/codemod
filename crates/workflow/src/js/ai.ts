// The `codemod/ai` module of the engine's QuickJS context: `agent`, the
// coding-agent step, from the orchestrator, and `ask` with its question
// builders (`codemod-internal:ask`). Inside steps and callbacks
// `codemod/ai` is `isolate_ai.ts`.

import { aiTasks } from "codemod-internal:orchestrator";

export { ask, choice, list, number, yesNo } from "codemod-internal:ask";

export const { agent } = aiTasks;
