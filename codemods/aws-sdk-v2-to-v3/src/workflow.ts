import { forEachFile, step } from "codemod/workflow";
import findClientFiles from "./scripts/find-clients.ts";
import { migrate } from "./scripts/migrate.ts";
import { resolveProject } from "./scripts/project.ts";

// No `language`: each file is parsed by its extension (JavaScript, TypeScript or TSX).
const files = {
  include: ["**/*.{js,jsx,mjs,cjs,ts,tsx,mts,cts}"],
  exclude: [
    "**/node_modules/**",
    "**/dist/**",
    "**/build/**",
    "**/coverage/**",
    "**/.next/**",
    "**/.serverless/**",
    "**/*.d.ts",
  ],
};

export default async function main() {
  // A client is often created in one module and imported by the handlers that use it.
  const scan = await step("Find AWS SDK v2 clients", forEachFile(files, findClientFiles));
  const known = resolveProject(scan.outputs);

  const result = await step(
    "Move AWS SDK v2 S3 and DynamoDB code to v3",
    forEachFile(files, (file) => migrate(file, known[file.path])),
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
