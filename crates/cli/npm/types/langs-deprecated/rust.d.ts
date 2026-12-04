// `codemod/langs/rust`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/rust`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/rust.js";

/** @deprecated Import from `codemod/ast-grep/langs/rust`. */
type Deprecated = Types;
export default Deprecated;
