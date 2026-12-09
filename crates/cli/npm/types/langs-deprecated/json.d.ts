// `codemod/langs/json`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/json`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/json.js";

/** @deprecated Import from `codemod/ast-grep/langs/json`. */
type Deprecated = Types;
export default Deprecated;
