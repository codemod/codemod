import { forEachFile, step } from "codemod/workflow";
import cliOrder from "./scripts/cli.ts";
import { resolveConfigs } from "./scripts/config.ts";
import { migrate, type Change } from "./scripts/migrate.ts";
import scanFile from "./scripts/scan.ts";

const exclude = [
  "**/node_modules/**",
  "**/.venv/**",
  "**/venv/**",
  "**/site-packages/**",
  "**/build/**",
  "**/dist/**",
];

// Where `celery worker -A proj` command lines usually live.
const commandFiles = [
  "**/Procfile",
  "**/Procfile.*",
  "**/*.sh",
  "**/Dockerfile",
  "**/Dockerfile.*",
  "**/*.dockerfile",
  "**/*.yml",
  "**/*.yaml",
  "**/Makefile",
  "**/*.mk",
  "**/*.conf",
  "**/*.ini",
  "**/*.service",
];

function summarize(changes: Change[]) {
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  for (const change of changes) {
    if (change.skipped) {
      const key = `${change.rule}: ${change.skipped}`;
      leftForReview[key] = (leftForReview[key] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  return { rewritten, leftForReview };
}

export default async function main() {
  // Which modules hold settings, and in which form, depends on the `config_from_object` calls.
  const scan = await step(
    "Find Celery config modules",
    forEachFile({ include: ["**/*.py"], exclude, language: "python" }, scanFile),
  );
  const configs = resolveConfigs(scan.outputs);

  const result = await step(
    "Move Celery 4 code to Celery 5",
    forEachFile({ include: ["**/*.py"], exclude, language: "python" }, (file) =>
      migrate(file, { config: configs.files[file.path], djangoRenamed: configs.djangoRenamed }),
    ),
  );
  const commands = await step(
    "Put global options before the sub-command",
    forEachFile({ include: commandFiles, exclude }, cliOrder),
  );
  return {
    files: result.changes.written.length + commands.changes.written.length,
    ...summarize([...result.outputs.flat(), ...commands.outputs.flat()]),
  };
}
