import path from "path";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);

export default path.dirname(require.resolve("lodash/package.json"));
