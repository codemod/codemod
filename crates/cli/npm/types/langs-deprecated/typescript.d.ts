// `codemod/langs/typescript`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/typescript`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/typescript.js";

/** @deprecated Import from `codemod/ast-grep/langs/typescript`. */
type Deprecated = Types;
export default Deprecated;
