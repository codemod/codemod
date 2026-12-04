// `codemod/langs/angular`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/angular`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/angular.js";

/** @deprecated Import from `codemod/ast-grep/langs/angular`. */
type Deprecated = Types;
export default Deprecated;
