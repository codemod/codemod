import { parse } from "codemod/ast-grep";
import { forEachFile, step } from "codemod/workflow";
import first from "./rename.ts";
import second from "./finish.ts";

export default async function main() {
  const selector = { language: "javascript", include: "**/*.js", concurrency: 4 } as const;

  await step(
    "Rename assertions",
    forEachFile(selector, (file) => {
      const edit = first(parse(file));
      if (edit !== null) file.write(edit);
    }),
  );
  await step(
    "Normalize renamed assertions",
    forEachFile(selector, (file) => {
      const edit = second(parse(file));
      if (edit !== null) file.write(edit);
    }),
  );
}
