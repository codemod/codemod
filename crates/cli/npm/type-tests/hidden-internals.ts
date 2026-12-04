// @ts-expect-error The translation of workflow.yaml's install-skill steps has no module types.
import type { installSkill } from "codemod-internal:yaml-steps";
// @ts-expect-error `codemod/assess` became `codemod/ai`, with `ask` for `assess`; there is no alias.
import type { assess } from "codemod/assess";
// @ts-expect-error Nor is `assess` an alias of `ask`.
import type { assess as renamed } from "codemod/ai";
// @ts-expect-error `codemod/llm` became `generate` of `codemod/ai`; the subpath is gone.
import type { generate } from "codemod/llm";
// @ts-expect-error The YAML expression evaluator is not a public workflow API.
import type { __evaluate } from "codemod/workflow";
// @ts-expect-error The old name of `codemod/compat` has no module types: it is kept for workflows upgraded before it existed.
import type { jssgFile, jssgWouldChange } from "codemod-internal:jssg-compat";
// @ts-expect-error `jssgTransform` was removed from 2.0's `codemod/ast-grep`; only `codemod/compat` declares it, for 1.x transforms.
import type { jssgTransform } from "codemod/ast-grep";
// @ts-expect-error Nor is it on the older spelling, without `codemod/compat`.
import type { jssgTransform as legacyTransform } from "codemod:ast-grep";

export type PrivateHelpers = [
  typeof installSkill,
  typeof assess,
  typeof renamed,
  typeof generate,
  typeof __evaluate,
  typeof jssgFile,
  typeof jssgWouldChange,
  typeof jssgTransform,
  typeof legacyTransform,
];
