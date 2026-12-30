// node --test .github/scripts/cli-changelog.test.mjs
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const script = fileURLToPath(new URL("cli-changelog.mjs", import.meta.url));
const CHANGELOG = "docs/changelog.mdx";

const OLD =
  '<Update label="December 2026">\n\n- Site.\n\n</Update>\n\n<Update label="CLI 2.0.0" description="December 1, 2026">\n\n- First.\n\n</Update>\n';

function repo() {
  const dir = mkdtempSync(join(tmpdir(), "cli-changelog-"));
  const git = (...args) =>
    execFileSync(
      "git",
      ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false", ...args],
      { cwd: dir },
    );
  const write = (path, text) => {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), text);
  };
  const commit = (message, files) => {
    for (const [path, text] of Object.entries(files)) write(path, text);
    git("add", "-A");
    git("commit", "-qm", message);
  };
  git("init", "-q");
  commit("chore: start", { [CHANGELOG]: `Intro.\n\n${OLD}` });
  git("tag", "codemod-cli@2.0.0");
  return {
    commit,
    tag: (name) => git("tag", name),
    changelog: () => readFileSync(join(dir, CHANGELOG), "utf8"),
    run: (...args) => spawnSync("node", [script, ...args], { cwd: dir, encoding: "utf8" }),
  };
}

test("add writes a dated entry for the CLI commits, above everything else", () => {
  const r = repo();
  r.commit("fix(cli): accept <package> and `{x}` (#2)", { "crates/a.rs": "1" });
  r.commit("ci: cache more (#3)", { "crates/b.rs": "1" });
  r.commit("fix(docs): typo (#4)", { "docs/x.mdx": "1" });
  r.commit("feat(cli)!: drop a flag (#5)", { "crates/c.rs": "1" });
  r.commit("feat: getAll works", { "crates/d.rs": "1" });
  assert.equal(r.run("add", "2.1.0", "2026-12-30").status, 0);
  const pull = (n) => `([#${n}](https://github.com/codemod/codemod/pull/${n}))`;
  const notes = `### 💥 Breaking changes\n\n- Drop a flag ${pull(5)}\n\n### ✨ New\n\n- getAll works\n\n### 🐛 Fixes\n\n- Accept \\<package> and \`{x}\` ${pull(2)}`;
  assert.equal(
    r.changelog(),
    `Intro.\n\n<Update label="CLI 2.1.0" description="December 30, 2026">\n\n${notes}\n\n</Update>\n\n${OLD}`,
  );
  assert.equal(r.run("notes", "2.1.0").stdout, `${notes}\n`);
});

test("a BREAKING CHANGE footer lists a commit under breaking changes", () => {
  const r = repo();
  r.commit("feat(cli): change the API\n\nWhy.\n\nBREAKING CHANGE: callers pass an object.", {
    "crates/a.rs": "1",
  });
  assert.equal(r.run("notes", "2.1.0").stdout, "### 💥 Breaking changes\n\n- Change the API\n");
});

test("an entry stops at its version's tag and covers a failed release before it", () => {
  const r = repo();
  r.commit("fix: one", { "crates/a.rs": "1" });
  r.tag("codemod-cli@2.0.1");
  r.commit("fix: two", { "crates/a.rs": "2" });
  r.tag("codemod-cli@2.0.2");
  r.commit("fix: three", { "crates/a.rs": "3" });
  assert.equal(r.run("notes", "2.0.2").stdout, "### 🐛 Fixes\n\n- One\n- Two\n");
});

test("add keeps an entry that already exists", () => {
  const r = repo();
  assert.equal(r.run("add", "2.0.0").status, 0);
  assert.equal(r.changelog(), `Intro.\n\n${OLD}`);
});

test("notes is empty on a branch whose changelog lists no released version", () => {
  const r = repo();
  r.commit("docs: old format", { [CHANGELOG]: "## [2.0.0]\n" });
  const result = r.run("notes", "2.0.1");
  assert.deepEqual([result.status, result.stdout], [0, "\n"]);
});
