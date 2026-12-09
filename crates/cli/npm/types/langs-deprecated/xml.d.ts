// `codemod/langs/xml`: deprecated, kept for 2.x (it was a stable export of
// 2.0). Import `codemod/ast-grep/langs/xml`; `codemod workflow upgrade`
// rewrites the imports.
import type Types from "../langs/xml.js";

/** @deprecated Import from `codemod/ast-grep/langs/xml`. */
type Deprecated = Types;
export default Deprecated;
