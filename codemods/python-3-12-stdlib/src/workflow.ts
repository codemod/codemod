import { forEachFile, step, type WorkflowContext } from "codemod/workflow";
import { migrate } from "./scripts/stdlib.ts";
import findTarget, { byDirectory, CONFIG_FILES, minorOf, targetFor } from "./scripts/target.ts";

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
  /** The oldest Python the code must run on, e.g. `3.10`. Read from the project when unset. */
  "target-version"?: string | number;
  /**
   * `naive` (default) keeps the naive datetimes utcnow() returned; `aware` returns
   * timezone-aware ones, which naive comparisons, arithmetic and DateTime columns reject.
   */
  utcnow?: string;
}

export default async function main({ params }: WorkflowContext<Params>) {
  const given = params["target-version"];
  const forced = given === undefined ? null : (minorOf(String(given)) ?? null);
  if (given !== undefined && forced === null) {
    throw new Error(`target-version should look like 3.10 or py310, not ${String(given)}`);
  }
  const mode = params.utcnow ?? "naive";
  if (mode !== "naive" && mode !== "aware") {
    throw new Error(`utcnow should be naive or aware, not ${String(mode)}`);
  }

  // datetime.UTC is new in 3.11, so read each project's oldest supported version first.
  const found = await step(
    "Read supported Python versions",
    forEachFile({ include: CONFIG_FILES, exclude: skipped }, findTarget),
  );
  const targets = byDirectory(found.outputs);

  const result = await step(
    "Replace deprecated and removed standard-library APIs",
    forEachFile({ include: ["**/*.py"], exclude: skipped, language: "python" }, (file) =>
      migrate(file, {
        minor: forced ?? targetFor(file.path, targets).minor,
        aware: mode === "aware",
      }),
    ),
  );
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  const changesBehaviour: Record<string, number> = {};
  const needsDependency = new Set<string>();
  for (const change of result.outputs.flat()) {
    if (change.skipped) {
      const reason = `${change.rule}: ${change.skipped}`;
      leftForReview[reason] = (leftForReview[reason] ?? 0) + 1;
      continue;
    }
    rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
    if (change.changes) {
      const reason = `${change.rule}: ${change.changes}`;
      changesBehaviour[reason] = (changesBehaviour[reason] ?? 0) + 1;
    }
    if (change.needs) needsDependency.add(change.needs);
  }
  const versions = forced
    ? { ".": `3.${forced} (target-version)` }
    : Object.fromEntries(
        Object.values(targets).map((t) => [t.dir || ".", `3.${t.minor} (${t.source})`]),
      );
  return {
    files: result.changes.written.length,
    versions,
    utcnow: mode,
    rewritten,
    changesBehaviour,
    leftForReview,
    needsDependency: [...needsDependency].sort(),
  };
}
