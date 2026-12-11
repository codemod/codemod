import { forEachFile, step } from "codemod/workflow";
import findModels from "./scripts/find-models.ts";
import { migrate } from "./scripts/migrate.ts";
import { resolveProject } from "./scripts/project.ts";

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
};

export default async function main() {
  // Models often subclass or import a model from another module, so map classes and imports first.
  const scan = await step("Find Pydantic models", forEachFile(files, findModels));
  const known = resolveProject(scan.outputs);

  const result = await step(
    "Move Pydantic v1 code to v2",
    forEachFile(files, (file) => migrate(file, known[file.path])),
  );
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  for (const change of result.outputs.flat()) {
    if (change.skipped) {
      const key = `${change.rule}: ${change.skipped}`;
      leftForReview[key] = (leftForReview[key] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  return { files: result.changes.written.length, rewritten, leftForReview };
}
