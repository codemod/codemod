import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback } from "codemod/workflow";
import { baseNames, importBindings, pydanticNames } from "./imports.ts";
import type { ScannedFile } from "./project.ts";

/** Each class's bases and each import, so models defined or re-exported in other modules can be found. */
const findModels: FileCallback<ScannedFile> = (file) => {
  if (!/\b(class|import)\b/.test(file.text)) return;
  const root = parse<Python>(file).root();
  const names = pydanticNames(root);
  if (names.usesV1Shim) return;
  const classes = root
    .findAll({ rule: { kind: "class_definition" } })
    .map((c) => ({ name: c.field("name")?.text() ?? "", bases: baseNames(c, names) }))
    .filter((c) => c.name && c.bases.length > 0);
  return { path: file.path, classes, imports: importBindings(root) };
};

export default findModels;
