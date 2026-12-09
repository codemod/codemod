// oxlint-disable triple-slash-reference
/// <reference path="modules/ai.d.ts" />
/// <reference path="modules/llm.d.ts" />

// Codemod 1.x's `codemod:llm`. Not an export of the `codemod` package any
// more (`generate` is in `codemod/ai`); `@codemod.com/jssg-types/llm`,
// which mirrors these files for 1.x transforms, still points here.
export * from "codemod:llm";
export { default } from "codemod:llm";
