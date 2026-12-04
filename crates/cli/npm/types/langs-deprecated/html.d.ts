// `codemod/langs/html`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/html`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/html.js";

/** @deprecated Import from `codemod/ast-grep/langs/html`. */
type Deprecated = Types;
export default Deprecated;
