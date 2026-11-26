// The `codemod/ast-grep` module of the engine's QuickJS contexts, in the
// workflow body and in TypeScript workflows' isolates: the native module
// (`parse`, `kind`, the roots and nodes), which this module imports by its
// own name and gets as the runtime has it, and `astGrep`, the rule handler
// `forEachFile` runs on each selected file.

export * from "codemod/ast-grep";
export { default } from "codemod/ast-grep";
export { astGrep } from "codemod-internal:orchestrator";
