import { forEachFile, step, type WorkflowContext } from "codemod/workflow";
import scanApps, { dirOf, type ScannedApps } from "./scripts/apps.ts";
import { migrate, type Change } from "./scripts/migrate.ts";

const exclude = [
  "**/node_modules/**",
  "**/.venv/**",
  "**/venv/**",
  "**/site-packages/**",
  "**/build/**",
  "**/dist/**",
];

interface Params {
  /**
   * Also turn `[0-9]+`, `\d+` and UUID groups into `<int:...>` and `<uuid:...>` routes. Off by
   * default: views then get an `int` or `UUID` where they got a `str`.
   */
  "typed-converters"?: boolean | string;
}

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

export default async function main({ params }: WorkflowContext<Params>) {
  const typedConverters =
    params["typed-converters"] === true || params["typed-converters"] === "true";
  // `default_app_config` can only go when Django would pick the same config from apps.py itself.
  const scan = await step(
    "Find app configs",
    forEachFile({ include: ["**/apps.py"], exclude, language: "python" }, scanApps),
  );
  const apps: Record<string, ScannedApps> = Object.fromEntries(scan.outputs.map((a) => [a.dir, a]));

  const result = await step(
    "Move Django 3.2 code to 4.2",
    forEachFile({ include: ["**/*.py"], exclude, language: "python" }, (file) =>
      migrate(file, { apps: apps[dirOf(file.path)] ?? null, typedConverters }),
    ),
  );
  return { files: result.changes.written.length, ...summarize(result.outputs.flat()) };
}
