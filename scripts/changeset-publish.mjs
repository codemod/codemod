// `pnpm release`: runs `changeset publish`, but doesn't fail when npm refuses a version
// because that version is already on npm.
//
// changesets decides what to publish with `npm info`, and npm leaves a version out of it
// for a few minutes after it is published. So when main gets another push right after a
// release, that run publishes the same versions again and npm answers E409 "Cannot publish
// over previously staged version" (or E403 "cannot publish over the previously published
// versions"). The version is already released, so the run succeeds when every package that
// failed failed that way. Any other failure still fails the run.
import { spawnSync } from "node:child_process";

const result = spawnSync("pnpm", ["changeset", "publish"], {
  encoding: "utf8",
  stdio: ["inherit", "pipe", "pipe"],
});
// changesets/action reads the "New tag:" lines from stdout, so keep each stream on its own.
process.stdout.write(result.stdout ?? "");
process.stderr.write(result.stderr ?? "");

if (result.error) throw result.error;
if (result.status === 0) process.exit(0);

// oxlint-disable-next-line no-control-regex
const output = `${result.stdout}\n${result.stderr}`.replace(/\x1b\[[0-9;]*m/g, "");
const lines = output.split("\n");

const start = lines.findIndex((line) => line.includes("packages failed to publish:"));
const failed =
  start === -1
    ? []
    : lines
        .slice(start + 1)
        .map((line) => line.match(/^🦋\s+(\S+@\S+)\s*$/)?.[1])
        .filter(Boolean);

const alreadyOnNpm = new Set();
for (const line of lines) {
  const match = line.match(
    /an error occurred while publishing (\S+): E40[39]\b.*previously (?:staged|published) version/,
  );
  if (match) alreadyOnNpm.add(match[1]);
}

const realFailures = failed.filter((pkg) => !alreadyOnNpm.has(pkg.slice(0, pkg.lastIndexOf("@"))));
if (failed.length > 0 && realFailures.length === 0) {
  console.log(`Already on npm, nothing to publish: ${failed.join(", ")}`);
  process.exit(0);
}
process.exit(result.status ?? 1);
