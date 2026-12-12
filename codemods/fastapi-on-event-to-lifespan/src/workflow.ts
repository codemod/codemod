import { forEachFile, step } from "codemod/workflow";
import { migrate } from "./scripts/migrate.ts";
import { resolveProject } from "./scripts/project.ts";
import scan from "./scripts/scan.ts";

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
  // A lifespan makes FastAPI ignore the app's on_event handlers, including ones other modules
  // register on it, so find those first.
  const found = await step("Find FastAPI apps and their event handlers", forEachFile(files, scan));
  const project = resolveProject(found.outputs);

  const result = await step(
    "Move startup and shutdown handlers into lifespan",
    forEachFile(files, (file) => migrate(file, project[file.path])),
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
