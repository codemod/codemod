import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback } from "codemod/workflow";
import { scanFile } from "./names.ts";
import type { ScannedFile } from "./project.ts";

/** Each class's bases and columns, module-level assignment and import, so bases and models defined in other modules can be found. */
const scan: FileCallback<ScannedFile> = (file) => {
  if (!/\b(class|import)\b|=/.test(file.text)) return;
  return scanFile(parse<Python>(file).root(), file.path);
};

export default scan;
