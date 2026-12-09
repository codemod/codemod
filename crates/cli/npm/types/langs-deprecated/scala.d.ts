// `codemod/langs/scala`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/scala`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/scala.js";

/** @deprecated Import from `codemod/ast-grep/langs/scala`. */
type Deprecated = Types;
export default Deprecated;
