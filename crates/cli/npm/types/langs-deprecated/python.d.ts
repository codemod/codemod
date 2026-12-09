// `codemod/langs/python`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/python`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/python.js";

/** @deprecated Import from `codemod/ast-grep/langs/python`. */
type Deprecated = Types;
export default Deprecated;
