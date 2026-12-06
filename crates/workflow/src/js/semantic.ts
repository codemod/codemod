// The `codemod/semantic` module of the engine's QuickJS context in the
// workflow body: the native module (the analyses and the node and file
// queries), which this module imports by its own name and gets as the
// runtime has it, and `languageServer` and `apiDiff`, which return steps
// the orchestrator describes. Inside steps and callbacks `codemod/semantic`
// is `isolate_semantic.ts`.

import * as native from "codemod/semantic";
import { __apiDiff, __languageServer, __timeline } from "codemod/workflow";

export * from "codemod/semantic";

export const languageServer = __languageServer;

export const apiDiff = __apiDiff;

export const timeline = __timeline;

export default { ...(native as { default?: object }).default, languageServer, apiDiff, timeline };
