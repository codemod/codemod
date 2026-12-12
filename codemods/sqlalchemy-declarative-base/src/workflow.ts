import { forEachFile, step } from "codemod/workflow";
import { migrate } from "./scripts/migrate.ts";
import { resolveProject } from "./scripts/project.ts";
import scan from "./scripts/scan.ts";
import findTarget, { byDirectory, CONFIG_FILES, targetFor } from "./scripts/target.ts";

const skipped = [
  "**/node_modules/**",
  "**/.venv/**",
  "**/venv/**",
  "**/.tox/**",
  "**/site-packages/**",
  "**/build/**",
  "**/dist/**",
];
const files = { include: ["**/*.py"], exclude: skipped, language: "python" };

export default async function main() {
  // `X | None` needs Python 3.10 where SQLAlchemy evaluates the annotation, so read each
  // project's oldest supported version first.
  const found = await step(
    "Read supported Python versions",
    forEachFile({ include: CONFIG_FILES, exclude: skipped }, findTarget),
  );
  const targets = byDirectory(found.outputs);
  // Bases and models usually live in other modules than the classes that use them.
  const scanned = await step("Find declarative bases and mapped classes", forEachFile(files, scan));
  const { files: known, tables } = resolveProject(scanned.outputs);
  // Top-level packages of the project, so a new `sqlalchemy.orm` import goes above the project's own.
  const local = [
    ...new Set(
      scanned.outputs.map((f) =>
        f.path
          .replace(/^src\//, "")
          .split("/")[0]!
          .replace(/\.pyi?$/, ""),
      ),
    ),
  ];

  const result = await step(
    "Move to DeclarativeBase and Mapped[] columns",
    forEachFile(files, (file) =>
      migrate(file, {
        project: known[file.path] ?? { names: {}, modules: {} },
        tables,
        minor: targetFor(file.path, targets)?.minor,
        local,
      }),
    ),
  );
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  for (const change of result.outputs.flat()) {
    if (change.skipped) {
      const key = `${change.rule}: ${change.skipped}`;
      leftForReview[key] = (leftForReview[key] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  const versions = Object.fromEntries(
    Object.values(targets).map((t) => [t.dir || ".", `3.${t.minor} (${t.source})`]),
  );
  return { files: result.changes.written.length, versions, rewritten, leftForReview };
}
