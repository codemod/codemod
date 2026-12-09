// `codemod/langs/elixir`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/elixir`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/elixir.js";

/** @deprecated Import from `codemod/ast-grep/langs/elixir`. */
type Deprecated = Types;
export default Deprecated;
