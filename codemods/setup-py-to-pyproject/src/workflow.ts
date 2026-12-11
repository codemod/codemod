import { forEachFile, step } from "codemod/workflow";
import type { Change } from "./scripts/build.ts";
import migrate from "./scripts/migrate.ts";

const setupFiles = {
  include: ["**/setup.py"],
  exclude: [
    "**/node_modules/**",
    "**/.venv/**",
    "**/venv/**",
    "**/.tox/**",
    "**/site-packages/**",
    "**/build/**",
    "**/dist/**",
  ],
  language: "python",
};

export default async function main() {
  const moved = await step(
    "Move setup.py metadata to pyproject.toml",
    forEachFile(setupFiles, migrate),
  );

  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  const outputs: Change[] = moved.outputs.flat();
  for (const change of outputs) {
    if (change.skipped) {
      const key = `${change.rule}: ${change.skipped}`;
      leftForReview[key] = (leftForReview[key] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  const changed = new Set([...moved.changes.written, ...moved.changes.deleted]);
  return { files: changed.size, rewritten, leftForReview };
}
