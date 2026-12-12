import { forEachFile, step, type WorkflowContext } from "codemod/workflow";
import { upgrade } from "./scripts/upgrade.ts";

const skipped = [
  "**/node_modules/**",
  "**/.venv/**",
  "**/venv/**",
  "**/.tox/**",
  "**/site-packages/**",
  "**/build/**",
  "**/dist/**",
];

interface Params {
  /**
   * `report` (default) lists `.iteritems()` calls on values not known to be a DataFrame or
   * Series; `rewrite` renames those too, in files that import pandas.
   */
  "unknown-iteritems"?: string;
}

export default async function main({ params }: WorkflowContext<Params>) {
  const unknownIteritems = params["unknown-iteritems"] ?? "report";
  if (unknownIteritems !== "report" && unknownIteritems !== "rewrite") {
    throw new Error(`unknown-iteritems should be report or rewrite, not ${unknownIteritems}`);
  }
  const result = await step(
    "Replace pandas APIs removed in 2.0",
    forEachFile(
      { include: ["**/*.py", "**/*.pyi"], exclude: skipped, language: "python" },
      (file) => upgrade(file, { unknownIteritems }),
    ),
  );
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  for (const change of result.outputs.flat()) {
    if (change.skipped) {
      const reason = `${change.rule}: ${change.skipped}`;
      leftForReview[reason] = (leftForReview[reason] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  return { files: result.changes.written.length, rewritten, leftForReview };
}
