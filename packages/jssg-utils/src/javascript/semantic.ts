// `codemod/semantic` where the runtime has it: the codemod CLI from 2.1.
// Imported dynamically on purpose, so these helpers still load where it is
// missing (older CLIs, the Node.js host without `codemod/register`) and
// answer null there instead of failing at import. Codemods run as ES
// modules, where a top-level await is fine.
type Semantic = typeof import("codemod/semantic");

export const semantic: Semantic | null = await import("codemod:semantic").then(
  (module) => module as Semantic,
  () => null,
);
