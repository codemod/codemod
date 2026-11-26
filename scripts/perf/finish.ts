import type { SgRoot } from "codemod/ast-grep";
import { rename } from "./rename.ts";

export default function second(root: SgRoot) {
  return rename(root, "benchmarkSameValue", "baselineSameValue");
}
