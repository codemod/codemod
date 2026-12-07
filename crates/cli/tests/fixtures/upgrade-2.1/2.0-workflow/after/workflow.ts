import { forEachFile, step } from "codemod/workflow";
import { parse, type DefinitionOptions } from "codemod/ast-grep";
import { generate } from "codemod/ai";
import type TS from "codemod/ast-grep/langs/typescript";

const options: DefinitionOptions = { resolveExternal: true };

export default async function workflow({ params }: { params: { globs: string[] } }) {
  await step(
    "Follow",
    forEachFile({}, (file) => {
      const call = parse<TS>("typescript", file.text).root().find("fetchUser($$$)");
      const def = call?.definition(options);
      for (const ref of call?.references() ?? []) void ref.nodes;
      void def?.root;
    }),
  );
  const found = await step(
    "Find",
    forEachFile({ include: "src/**/*.ts" }, (file) => {
      return parse<TS>("typescript", file.text).root().find("fetchUser($$$)");
    }),
  );
  await step(
    "Rewrite",
    forEachFile(
      {
        include: params.globs,
        language: "typescript",
      },
      (file) => {
        const root = parse<TS>("typescript", file.text).root();
        const edits = root.findAll("var $A = $B").map((node) => node.replace("let"));
        file.write(root.commitEdits(edits, { overlaps: "first-wins" }));
      },
    ),
  );
  await step("Name", () => generate({ prompt: "name" }));
  return found;
}
