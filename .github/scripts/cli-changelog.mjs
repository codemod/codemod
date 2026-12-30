#!/usr/bin/env node
// Writes a CLI release's entry in docs/changelog.mdx (CHANGELOG.md links to the docs).
// Release CLI runs `add`; the GitHub release body comes from `notes`.
//
//   cli-changelog.mjs add <version> [YYYY-MM-DD]
//   cli-changelog.mjs notes <version>
//
// An entry lists the feat, fix and perf commits under crates/ since the newest
// CLI version already in the changelog, so a failed release loses nothing.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const CHANGELOG = "docs/changelog.mdx";
const PULLS = "https://github.com/codemod/codemod/pull";
const HEADINGS = { breaking: "💥 Breaking changes", feature: "✨ New", fix: "🐛 Fixes" };
const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

const formatDate = (iso) => {
  const [year, month, day] = iso.split("-").map(Number);
  return `${MONTHS[month - 1]} ${day}, ${year}`;
};

const fail = (message) => {
  console.error(`::error::${message}`);
  process.exit(1);
};
const git = (...args) => execFileSync("git", args, { encoding: "utf8" }).trim();
const tagOf = (version) =>
  git("tag", "--list", `codemod-cli@${version}`, `cli-${version}`).split("\n")[0];

// Commit titles are plain text, which MDX would read as JSX or expressions.
const escapeMdx = (title) =>
  title
    .split(/(`[^`]*`)/)
    .map((part) => (part.startsWith("`") ? part : part.replace(/[<{]/g, "\\$&")))
    .join("");

export function describe(range) {
  const log = git("log", "--reverse", "--format=%s%x1f%b%x1e", range, "--", "crates");
  const notes = log.split("\x1e").flatMap((commit) => {
    const [subject, body = ""] = commit.trim().split("\x1f");
    const match = subject.match(/^(feat|fix|perf)(?:\([^)]*\))?(!)?: *(.+)$/);
    if (!match) return [];
    const [, type, bang, title] = match;
    const breaking = bang || /^BREAKING[ -]CHANGE: /m.test(body);
    // Leave a leading identifier such as getAllImports as it is.
    const text = escapeMdx(
      title.replace(/^[a-z]+(?=[\s,]|$)/, (w) => w[0].toUpperCase() + w.slice(1)),
    );
    return [
      {
        kind: breaking ? "breaking" : type === "feat" ? "feature" : "fix",
        text: text.replace(/\(#(\d+)\)$/, `([#$1](${PULLS}/$1))`),
      },
    ];
  });
  const groups = Object.entries(HEADINGS).flatMap(([kind, title]) => {
    const bullets = notes.filter((note) => note.kind === kind).map((note) => `- ${note.text}`);
    return bullets.length ? [`### ${title}\n\n${bullets.join("\n")}`] : [];
  });
  return groups.join("\n\n") || "No user-facing changes.";
}

function newNotes(changelog, version) {
  const previous = changelog.match(/<Update label="CLI ([^"]+)"/)?.[1];
  const from = previous && tagOf(previous);
  return from ? describe(`${from}..${tagOf(version) || "HEAD"}`) : null;
}

function findEntry(changelog, version) {
  const open = changelog.match(
    new RegExp(`<Update label="CLI ${version.replaceAll(".", "\\.")}"[^>]*>`),
  );
  if (!open) return null;
  const rest = changelog.slice(open.index + open[0].length);
  const end = rest.indexOf("</Update>");
  return (end === -1 ? rest : rest.slice(0, end)).trim();
}

function main([command, version, date = new Date().toISOString().slice(0, 10)]) {
  if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$/.test(version ?? ""))
    fail(`Not a release version: ${version}`);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) fail(`Not a date: ${date}`);
  const changelog = readFileSync(CHANGELOG, "utf8");
  const entry = findEntry(changelog, version);

  if (command === "notes") {
    // A branch without this changelog still gets its GitHub release.
    console.log(entry ?? newNotes(changelog, version) ?? "");
  } else if (command === "add") {
    if (entry !== null) return;
    const notes = newNotes(changelog, version);
    if (notes === null) fail(`${CHANGELOG} lists no released CLI version to start from`);
    const at = changelog.search(/^<Update /m);
    if (at === -1) fail(`${CHANGELOG} has no changelog entries to insert above`);
    writeFileSync(
      CHANGELOG,
      `${changelog.slice(0, at)}<Update label="CLI ${version}" description="${formatDate(date)}">\n\n${notes}\n\n</Update>\n\n${changelog.slice(at)}`,
    );
  } else fail("usage: cli-changelog.mjs add <version> [YYYY-MM-DD] | notes <version>");
}

if (import.meta.main ?? process.argv[1]?.endsWith("cli-changelog.mjs")) main(process.argv.slice(2));
