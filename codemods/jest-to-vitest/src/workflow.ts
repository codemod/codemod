import { forEachFile, step } from "codemod/workflow";
import jestToVitest from "./scripts/jest-to-vitest.ts";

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
    "**/jest.config.*",
  ],
};

export default async function main() {
  const result = await step("Move Jest tests to Vitest", forEachFile(files, jestToVitest));

  const rewritten: Record<string, number> = {};
  const leftForReview: Record<string, number> = {};
  for (const change of result.outputs.flat()) {
    const key = change.skipped ? `${change.api}: ${change.skipped}` : change.api;
    const counts = change.skipped ? leftForReview : rewritten;
    counts[key] = (counts[key] ?? 0) + 1;
  }
  return { files: result.changes.written.length, rewritten, leftForReview };
}
