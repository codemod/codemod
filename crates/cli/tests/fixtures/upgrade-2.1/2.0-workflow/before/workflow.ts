import { forEachFile, step } from "codemod/workflow";
import { parse, type DefinitionOptions } from "codemod/main";
import generate from "codemod/llm";
import type TS from "codemod/langs/typescript";

const options: DefinitionOptions = { resolveExternal: true };

export default async function workflow({ params }: { params: { globs: string[] } }) {
  await step(
    "Follow",
    forEachFile({ include: [], semanticAnalysis: "file" }, (file) => {
      const call = parse<TS>("typescript", file.text).root().find("fetchUser($$$)");
      const def = call?.definition(options);
      for (const ref of call?.references() ?? []) void ref.nodes;
      void def?.root;
    }),
  );
  const found = await step(
    "Find",
    forEachFile({ include: "src/**/*.ts", semanticAnalysis: "workspace" }, (file) => {
      return parse<TS>("typescript", file.text).root().find("fetchUser($$$)");
    }),
  );
  await step(
    "Rewrite",
    forEachFile(
      {
        include: params.globs,
        semanticAnalysis: "none",
        language: "typescript",
      },
      (file) => {
        const root = parse<TS>("typescript", file.text).root();
        const edits = root.findAll("var $A = $B").map((node) => node.replace("let"));
        file.write(root.commitEdits(edits));
      },
    ),
  );
  await step("Name", () => generate({ prompt: "name" }));
  return found;
}
