import { forEachFile, step } from "codemod/workflow";
import findSessions from "./scripts/find-sessions.ts";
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
  // Models, sessions and session factories usually live in other modules, so map them first.
  const scan = await step("Find mapped classes and sessions", forEachFile(files, findSessions));
  const known = resolveProject(scan.outputs);
  // Top-level packages of the project, so a new `sqlalchemy` import goes above the project's own.
  const local = [
    ...new Set(
      scan.outputs.map((f) =>
        f.path
          .replace(/^src\//, "")
          .split("/")[0]!
          .replace(/\.pyi?$/, ""),
      ),
    ),
  ];

  const result = await step(
    "Move session.query() to select()",
    forEachFile(files, (file) => migrate(file, known[file.path], local)),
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
