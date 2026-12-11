import { forEachFile, step, type WorkflowContext } from "codemod/workflow";
import { modernize } from "./scripts/modernize.ts";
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
}

export default async function main({ params }: WorkflowContext<Params>) {
  const given = params["target-version"];
  const forced = given === undefined ? null : (minorOf(String(given)) ?? null);
  if (given !== undefined && forced === null) {
    throw new Error(`target-version should look like 3.10 or py310, not ${String(given)}`);
  }

  // The new syntax is only safe where every supported Python can run it, so read each
  // project's oldest supported version first.
  const found = await step(
    "Read supported Python versions",
    forEachFile({ include: CONFIG_FILES, exclude: skipped }, findTarget),
  );
  const targets = byDirectory(found.outputs);

  const result = await step(
    "Modernize typing annotations",
    forEachFile(
      { include: ["**/*.py", "**/*.pyi"], exclude: skipped, language: "python" },
      (file) => modernize(file, forced ?? targetFor(file.path, targets).minor),
    ),
  );
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  // Uses the supported Python can't run yet: not a review item, but what a version bump unlocks.
  const needsNewerPython: Record<string, number> = {};
  for (const change of result.outputs.flat()) {
    const needs = /^needs-python-(3\.\d+)$/.exec(change.skipped ?? "")?.[1];
    if (needs) needsNewerPython[needs] = (needsNewerPython[needs] ?? 0) + 1;
    else if (change.skipped) {
      const reason = `${change.rule}: ${change.skipped}`;
      leftForReview[reason] = (leftForReview[reason] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  const versions = forced
    ? { ".": `3.${forced} (target-version)` }
    : Object.fromEntries(
        Object.values(targets).map((t) => [t.dir || ".", `3.${t.minor} (${t.source})`]),
      );
  return {
    files: result.changes.written.length,
    versions,
    rewritten,
    leftForReview,
    needsNewerPython,
  };
}
