// `codemod/langs/java`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/java`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/java.js";

/** @deprecated Import from `codemod/ast-grep/langs/java`. */
type Deprecated = Types;
export default Deprecated;
