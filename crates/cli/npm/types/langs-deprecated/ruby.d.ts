// `codemod/langs/ruby`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/ruby`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/ruby.js";

/** @deprecated Import from `codemod/ast-grep/langs/ruby`. */
type Deprecated = Types;
export default Deprecated;
