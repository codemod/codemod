// `codemod/langs/kotlin`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/kotlin`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/kotlin.js";

/** @deprecated Import from `codemod/ast-grep/langs/kotlin`. */
type Deprecated = Types;
export default Deprecated;
