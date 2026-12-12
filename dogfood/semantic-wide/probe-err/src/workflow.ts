import { parse } from "codemod/ast-grep";
import { forEachFile, step, type WorkflowContext } from "codemod/workflow";

export default async function main(ctx: WorkflowContext<{ files: string; lang: string }>) {
  const files = ctx.params.files.split(",");
  await step(
    "errors",
    forEachFile({ include: files, language: ctx.params.lang as any }, async (file) => {
      const root = parse(file).root();
      const rel = root.getRoot().relativeFilename();
      for (const n of root.findAll({ rule: { kind: "ERROR" } })) {
        console.log(`ERR ${rel}:${n.range().start.line + 1}:${n.range().start.column + 1} ${n.text().replace(/\s+/g, " ").slice(0, 100)}`);
      }
      console.log(`DONE ${rel}`);
    }),
  );
}
