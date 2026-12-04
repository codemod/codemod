// `codemod/langs/c_sharp`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/c_sharp`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/c_sharp.js";

/** @deprecated Import from `codemod/ast-grep/langs/c_sharp`. */
type Deprecated = Types;
export default Deprecated;
