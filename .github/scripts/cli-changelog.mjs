#!/usr/bin/env node
// Writes a CLI release's notes into CHANGELOG.md and the docs changelog.
// Version Bump runs `bump`; the GitHub release body comes from `notes`.
//
//   cli-changelog.mjs bump <version> [YYYY-MM-DD]
//   cli-changelog.mjs notes <version>
//
// Notes come from .changelog/<name>.<breaking|feature|fix>.md. A feat, fix or
// perf commit under crates/ that added no note is listed by its title, so
// nothing released goes unmentioned.
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const NOTES = ".changelog";
const CHANGELOG = "CHANGELOG.md";
const DOCS_CHANGELOG = "docs/community/workflows/changelog.mdx";
const DOCS_URL = "https://docs.codemod.com";
const HEADINGS = { breaking: "Breaking changes", feature: "New", fix: "Fixes" };

const fail = (message) => {
  console.error(`::error::${message}`);
  process.exit(1);
};
const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trim();
const lines = (text) => text.split("\n").filter(Boolean);
const escapeRegExp = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

function readNotes() {
  const names = readdirSync(NOTES)
    .filter((name) => name !== "README.md")
    .sort();
  return names.map((name) => {
    const kind = name.match(/^[^.]+\.(breaking|feature|fix)\.md$/)?.[1];
    if (!kind) fail(`${NOTES}/${name}: name it <name>.<breaking|feature|fix>.md`);
    const text = readFileSync(join(NOTES, name), "utf8").trim();
    if (!text) fail(`${NOTES}/${name} is empty`);
    return { kind, text, path: join(NOTES, name) };
  });
}

// Commit titles are plain text, which MDX would read as JSX or expressions.
const escapeMdx = (title) =>
  title
    .split(/(`[^`]*`)/)
    .map((part) => (part.startsWith("`") ? part : part.replace(/[<{]/g, "\\$&")))
    .join("");

function unnotedCommits() {
  const last = git("describe", "--tags", "--match", "codemod-cli@*", "--abbrev=0");
  const log = git("log", "--reverse", "--format=%H%x09%s", `${last}..HEAD`, "--", "crates");
  return lines(log).flatMap((line) => {
    const [sha, subject] = line.split("\t");
    const match = subject.match(/^(feat|fix|perf)(?:\([^)]*\))?(!)?: (.+)$/);
    if (!match) return [];
    const added = git(
      "diff-tree",
      "--no-commit-id",
      "--name-only",
      "--diff-filter=A",
      "-r",
      sha,
      "--",
      NOTES,
    );
    if (added) return [];
    const [, type, breaking, title] = match;
    const footer = /^BREAKING[ -]CHANGE: /m.test(git("show", "-s", "--format=%b", sha));
    const kind = breaking || footer ? "breaking" : type === "feat" ? "feature" : "fix";
    return [{ kind, text: escapeMdx(title[0].toUpperCase() + title.slice(1)) }];
  });
}

function render(notes, heading) {
  const groups = Object.entries(HEADINGS).flatMap(([kind, title]) => {
    const bullets = notes
      .filter((note) => note.kind === kind)
      .map((note) => `- ${note.text.replace(/\n(?=.)/g, "\n  ")}`);
    return bullets.length ? [`${heading(title)}\n\n${bullets.join("\n")}`] : [];
  });
  return groups.join("\n\n") || "No user-facing changes.";
}

function insertBefore(path, marker, entry) {
  const text = readFileSync(path, "utf8");
  const at = text.search(marker);
  if (at < 0) fail(`${path} has no release entry to insert before`);
  writeFileSync(path, `${text.slice(0, at)}${entry}\n\n${text.slice(at)}`);
}

const entryHeading = (version) => new RegExp(`^## \\[${escapeRegExp(version)}\\].*$`, "m");
const docsLabel = (version) =>
  new RegExp(`^<Update label="${escapeRegExp(version)}" description="[^"]*">$`, "m");

function bump(version, date) {
  const longDate = new Date(`${date}T00:00:00Z`).toLocaleDateString("en-US", {
    dateStyle: "long",
    timeZone: "UTC",
  });
  const heading = `## [${version}] - ${date}`;
  const label = `<Update label="${version}" description="${longDate}">`;
  const notes = readNotes();
  const changelog = readFileSync(CHANGELOG, "utf8");
  const docs = readFileSync(DOCS_CHANGELOG, "utf8");
  const written = [entryHeading(version).test(changelog), docsLabel(version).test(docs)];

  // A long-running release branch can bring its own entries: only date them.
  if (written.every(Boolean)) {
    if (notes.length)
      fail(`${version} already has changelog entries: move ${NOTES} notes into them`);
    writeFileSync(CHANGELOG, changelog.replace(entryHeading(version), heading));
    writeFileSync(DOCS_CHANGELOG, docs.replace(docsLabel(version), label));
    return;
  }
  if (written.some(Boolean))
    fail(`${version} is in only one of ${CHANGELOG} and ${DOCS_CHANGELOG}`);

  const all = [...notes, ...unnotedCommits()];
  const markdown = render(all, (title) => `### ${title}`).replaceAll("](/", `](${DOCS_URL}/`);
  insertBefore(CHANGELOG, /^## \[/m, `${heading}\n\n${markdown}`);
  insertBefore(
    DOCS_CHANGELOG,
    /^<Update /m,
    `${label}\n${render(all, (title) => `**${title}**`)}\n</Update>`,
  );
  for (const note of notes) rmSync(note.path);
}

function printNotes(version) {
  const text = readFileSync(CHANGELOG, "utf8");
  const start = text.match(entryHeading(version));
  // A release from another branch may have no entry; GitHub still lists its PRs.
  if (!start) return;
  const rest = text.slice(start.index + start[0].length);
  const end = rest.search(/^## \[/m);
  console.log((end < 0 ? rest : rest.slice(0, end)).trim());
}

const [command, version, date = new Date().toISOString().slice(0, 10)] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/.test(version ?? ""))
  fail(`Not a release version: ${version}`);
if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) fail(`Not a date: ${date}`);
if (command === "bump") bump(version, date);
else if (command === "notes") printNotes(version);
else fail("usage: cli-changelog.mjs bump <version> [YYYY-MM-DD] | notes <version>");
