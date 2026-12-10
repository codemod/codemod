// `codemod/langs/toml`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/toml`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/toml.js";

/** @deprecated Import from `codemod/ast-grep/langs/toml`. */
type Deprecated = Types;
export default Deprecated;
