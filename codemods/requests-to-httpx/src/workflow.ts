import { forEachFile, step, type WorkflowContext } from "codemod/workflow";
import { migrate, type Change } from "./scripts/migrate.ts";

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

interface Params {
  /** Convert the files that can be converted even when others can't. Off by default. */
  "allow-partial"?: boolean | string;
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
  const partial = params["allow-partial"] === true || params["allow-partial"] === "true";
  // A module that still raises requests exceptions doesn't match an `except httpx...` in a
  // converted caller, so by default nothing is written while any file has to stay on requests.
  const check = await step(
    "Find code that can't move to httpx",
    forEachFile(files, (file) => migrate(file, false)),
  );
  const blocked = check.outputs.filter((changes) => changes?.some((c) => c.blocks)).length;
  if (blocked && !partial) {
    const blockers = check.outputs.flat().filter((c) => c?.blocks);
    return { files: 0, blockedFiles: blocked, ...summarize(blockers), rewritten: {} };
  }

  const result = await step(
    "Move requests code to httpx",
    forEachFile(files, (file) => migrate(file)),
  );
  return {
    files: result.changes.written.length,
    blockedFiles: blocked,
    ...summarize(result.outputs.flat()),
  };
}
