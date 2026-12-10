// oxlint-disable triple-slash-reference
/// <reference path="modules/ast-grep.d.ts" />

// `codemod/main`: deprecated, the same module as `codemod/ast-grep`. Import
// from `codemod/ast-grep`; `codemod workflow upgrade` rewrites the imports.
// Kept for 2.x: it was a stable export of 2.0.
export * from "codemod:ast-grep";
