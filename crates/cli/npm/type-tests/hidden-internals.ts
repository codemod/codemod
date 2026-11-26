// @ts-expect-error The YAML expression evaluator is not a public workflow API.
import type { __evaluate } from "codemod/workflow";
// @ts-expect-error The old name of `codemod/compat` has no module types: it is kept for workflows upgraded before it existed.
import type { jssgFile, jssgWouldChange } from "codemod-internal:jssg-compat";
// @ts-expect-error `jssgTransform` was removed from 2.0's `codemod/ast-grep`; only `codemod/compat` declares it, for 1.x transforms.
import type { jssgTransform } from "codemod/ast-grep";
// @ts-expect-error Nor is it on the older spelling, without `codemod/compat`.
import type { jssgTransform as legacyTransform } from "codemod:ast-grep";

export type PrivateHelpers = [
  typeof __evaluate,
  typeof jssgFile,
  typeof jssgWouldChange,
  typeof jssgTransform,
  typeof legacyTransform,
];
