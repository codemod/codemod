// `codemod/langs/cpp`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/cpp`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/cpp.js";

/** @deprecated Import from `codemod/ast-grep/langs/cpp`. */
type Deprecated = Types;
export default Deprecated;
