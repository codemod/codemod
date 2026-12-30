// node --test .github/scripts/cli-changelog.test.mjs
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const script = fileURLToPath(new URL("cli-changelog.mjs", import.meta.url));
const DOCS = "docs/community/workflows/changelog.mdx";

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
  commit("chore: start", {
    ".changelog/README.md": "How to write notes.",
    "CHANGELOG.md": "# Changelog\n\nAll changes.\n\n## [2.0.0] - 2026-12-01\n\n- First.\n",
    [DOCS]:
      'Intro.\n\n<Update label="2.0.0" description="December 1, 2026">\n- First.\n</Update>\n',
  });
  git("tag", "codemod-cli@2.0.0");
  return {
    commit,
    exists: (path) => existsSync(join(dir, path)),
    read: (path) => readFileSync(join(dir, path), "utf8"),
    run: (...args) => spawnSync("node", [script, ...args], { cwd: dir, encoding: "utf8" }),
  };
}

test("bump writes dated entries above the last release and uses up the notes", () => {
  const r = repo();
  r.commit("feat(cli): add a flag (#1)", {
    "crates/a.rs": "1",
    ".changelog/flag.feature.md": "**A flag.** See [flags](/community/cli).\n",
  });
  assert.equal(r.run("bump", "2.1.0", "2026-12-30").status, 0);
  assert.equal(
    r.read("CHANGELOG.md"),
    "# Changelog\n\nAll changes.\n\n## [2.1.0] - 2026-12-30\n\n### New\n\n- **A flag.** See [flags](https://docs.codemod.com/community/cli).\n\n## [2.0.0] - 2026-12-01\n\n- First.\n",
  );
  assert.equal(
    r.read(DOCS),
    'Intro.\n\n<Update label="2.1.0" description="December 30, 2026">\n**New**\n\n- **A flag.** See [flags](/community/cli).\n</Update>\n\n<Update label="2.0.0" description="December 1, 2026">\n- First.\n</Update>\n',
  );
  assert.equal(r.exists(".changelog/flag.feature.md"), false);
  assert.equal(r.exists(".changelog/README.md"), true);
});

test("a CLI commit without a note is listed by its title, and other commits are not", () => {
  const r = repo();
  r.commit("fix(cli): accept <package> and `{x}` (#2)", { "crates/a.rs": "1" });
  r.commit("ci: cache more (#3)", { "crates/b.rs": "1" });
  r.commit("fix(docs): typo (#4)", { "docs/x.mdx": "1" });
  r.commit("feat(cli)!: drop a flag (#5)", { "crates/c.rs": "1" });
  assert.equal(r.run("bump", "2.0.1", "2026-12-30").status, 0);
  assert.equal(
    r.run("notes", "2.0.1").stdout,
    "### Breaking changes\n\n- Drop a flag (#5)\n\n### Fixes\n\n- Accept \\<package> and `{x}` (#2)\n",
  );
});

test("a BREAKING CHANGE footer lists a commit under breaking changes", () => {
  const r = repo();
  r.commit("feat(cli): change the API (#6)\n\nWhy.\n\nBREAKING CHANGE: callers pass an object.", {
    "crates/a.rs": "1",
  });
  assert.equal(r.run("bump", "2.1.0", "2026-12-30").status, 0);
  assert.equal(r.run("notes", "2.1.0").stdout, "### Breaking changes\n\n- Change the API (#6)\n");
});

test("bump dates entries a release branch already wrote", () => {
  const r = repo();
  r.commit("docs: notes", {
    "CHANGELOG.md": "# Changelog\n\n## [2.1.0] - 2026-12-05\n\n- Own.\n\n## [2.0.0] - 2026-12-01\n",
    [DOCS]: '<Update label="2.1.0" description="December 5, 2026">\n- Own.\n</Update>\n',
  });
  assert.equal(r.run("bump", "2.1.0", "2026-12-30").status, 0);
  assert.match(r.read("CHANGELOG.md"), /^## \[2\.1\.0\] - 2026-12-30\n\n- Own\.$/m);
  assert.match(
    r.read(DOCS),
    /^<Update label="2\.1\.0" description="December 30, 2026">\n- Own\.$/m,
  );
});

test("bump refuses a note whose name has no kind", () => {
  const r = repo();
  r.commit("fix(cli): x", { "crates/a.rs": "1", ".changelog/flag.md": "Text." });
  const result = r.run("bump", "2.0.1");
  assert.equal(result.status, 1);
  assert.match(result.stderr, /\.changelog\/flag\.md/);
});

test("notes prints nothing for a version without an entry", () => {
  const result = repo().run("notes", "3.0.0");
  assert.deepEqual([result.status, result.stdout], [0, ""]);
});
