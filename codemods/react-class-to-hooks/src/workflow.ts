import { forEachFile, step } from "codemod/workflow";
import { convert } from "./scripts/convert.ts";
import findRefs from "./scripts/find-refs.ts";
import { resolveRefTargets } from "./scripts/project.ts";

// No `language`: each file is parsed by its extension (JavaScript, TypeScript or TSX).
const files = {
  include: ["**/*.{js,jsx,mjs,cjs,ts,tsx,mts,cts}"],
  exclude: [
    "**/node_modules/**",
    "**/dist/**",
    "**/build/**",
    "**/coverage/**",
    "**/.next/**",
    "**/*.d.ts",
  ],
};

export default async function main() {
  // A parent that renders a class with `ref` holds its instance, so that class stays a class.
  const scan = await step("Find components rendered with a ref", forEachFile(files, findRefs));
  const refTargets = resolveRefTargets(scan.outputs);

  const result = await step(
    "Convert React class components to function components",
    forEachFile(files, (file) => convert(file, refTargets[file.path])),
  );
  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  const checkAfter: Record<string, number> = {};
  const count = (record: Record<string, number>, key: string) =>
    (record[key] = (record[key] ?? 0) + 1);
  for (const change of result.outputs.flat()) {
    if (change.skipped) count(leftForReview, `${change.rule}: ${change.skipped}`);
    else if (change.check) count(checkAfter, `${change.rule}: ${change.check}`);
    else count(rewritten, change.rule);
  }
  return { files: result.changes.written.length, rewritten, leftForReview, checkAfter };
}
