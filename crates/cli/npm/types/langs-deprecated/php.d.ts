// `codemod/langs/php`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/php`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/php.js";

/** @deprecated Import from `codemod/ast-grep/langs/php`. */
type Deprecated = Types;
export default Deprecated;
