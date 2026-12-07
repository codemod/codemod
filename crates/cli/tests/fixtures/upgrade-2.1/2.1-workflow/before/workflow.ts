import { forEachFile, step } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import type TS from "codemod/ast-grep/langs/typescript";

export default async function workflow({ params }: { params: { globs: string[] } }) {
  await step(
    "Rewrite",
    forEachFile({ include: params.globs, language: "typescript" }, (file) => {
      const root = parse<TS>("typescript", file.text).root();
      const edits = root.findAll("var $A = $B").map((node) => node.replace("let"));
      file.write(root.commitEdits(edits));
    }),
  );
  await step("Nothing", forEachFile({ include: [] }, (file) => file.path));
}
