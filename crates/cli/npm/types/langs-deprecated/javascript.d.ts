// `codemod/langs/javascript`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/javascript`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/javascript.js";

/** @deprecated Import from `codemod/ast-grep/langs/javascript`. */
type Deprecated = Types;
export default Deprecated;
