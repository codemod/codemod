import { forEachFile, step } from "codemod/workflow";
import rewriteAsserts from "./scripts/rewrite-asserts.ts";

// unittest test modules; the callback skips files without a `self.assert*`/`self.fail` call.
const files = {
  include: ["**/*.py"],
  exclude: [
    "**/node_modules/**",
    "**/.venv/**",
    "**/venv/**",
    "**/site-packages/**",
    "**/build/**",
    "**/dist/**",
  ],
  language: "python",
  containing: "self.",
};

export default async function main() {
  const result = await step(
    "Rewrite self.assert* calls to assert statements",
    forEachFile(files, rewriteAsserts),
  );
  const changes = result.outputs.flat();
  const byKind: Record<string, number> = {};
  const skipped: Record<string, number> = {};
  for (const change of changes) {
    if (change.skipped)
      skipped[`${change.method}: ${change.skipped}`] =
        (skipped[`${change.method}: ${change.skipped}`] ?? 0) + 1;
    else byKind[change.kind] = (byKind[change.kind] ?? 0) + 1;
  }
  return { files: result.changes.written.length, rewritten: byKind, leftForReview: skipped };
}
