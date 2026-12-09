// `codemod/langs/css`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/css`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/css.js";

/** @deprecated Import from `codemod/ast-grep/langs/css`. */
type Deprecated = Types;
export default Deprecated;
