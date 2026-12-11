import { forEachFile, step } from "codemod/workflow";
import { convert } from "./scripts/convert.ts";
import { updatePackage } from "./scripts/package-json.ts";
import scan from "./scripts/scan.ts";
import type { Change, Project } from "./scripts/shared.ts";

const ignored = ["**/node_modules/**", "**/dist/**", "**/build/**", "**/coverage/**"];
const sources = {
  include: ["**/*.js", "**/*.cjs"],
  exclude: [...ignored, "**/*.min.js"],
  language: "javascript",
};

export default async function main() {
  // Importers need to know what each local module will export, so map them first.
  const scanned = await step("Find CommonJS modules", forEachFile(sources, scan));
  const project: Project = {};
  for (const info of scanned.outputs) project[info.path] = { ...info, names: [...info.names] };

  const converted = await step(
    "Move CommonJS modules to ES modules",
    forEachFile(sources, (file) => convert(file, project)),
  );
  const packages = await step(
    "Set the package type",
    forEachFile({ include: ["**/package.json"], exclude: ignored, language: "json" }, (file) =>
      updatePackage(file, project),
    ),
  );

  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  const outputs: Change[] = [...converted.outputs, ...packages.outputs].flat();
  for (const change of outputs) {
    if (change.skipped) {
      const key = `${change.rule}: ${change.skipped}`;
      leftForReview[key] = (leftForReview[key] ?? 0) + 1;
    } else rewritten[change.rule] = (rewritten[change.rule] ?? 0) + 1;
  }
  const changed = new Set([
    ...converted.changes.written,
    ...converted.changes.renamed.map((rename) => rename.to),
    ...packages.changes.written,
  ]);
  return { files: changed.size, rewritten, leftForReview };
}
