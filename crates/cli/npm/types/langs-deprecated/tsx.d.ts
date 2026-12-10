// `codemod/langs/tsx`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/tsx`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/tsx.js";

/** @deprecated Import from `codemod/ast-grep/langs/tsx`. */
type Deprecated = Types;
export default Deprecated;
