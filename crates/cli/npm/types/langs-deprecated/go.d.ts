// `codemod/langs/go`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/go`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/go.js";

/** @deprecated Import from `codemod/ast-grep/langs/go`. */
type Deprecated = Types;
export default Deprecated;
