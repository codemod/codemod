// Throwaway copies of a target for `execute({ sandbox: true })`.
//
// Where: <state dir>/sandboxes/<id>/tree (state dir defaults to <tmpdir>/codemod-mcp). Not inside
// the target: a copy under the target would be picked up by the target's own tools (tsc, vitest,
// linters, editors and file watchers walk the tree, and not all of them read .gitignore), and it
// would need an ignore entry the user did not write. tmpdir and the user's checkouts are on the
// same APFS volume on a normal Mac, so files are cloned (copy-on-write) rather than copied.
//
// What is copied (for a git repository):
//   - every file git does not ignore (tracked and untracked, as they are on disk, dirty or not),
//     cloned one by one;
//   - git-ignored files (.env, generated files) and small ignored directories, cloned;
//   - git-ignored `node_modules` and `.pnpm-store` directories: SYMLINKED to the target's, because
//     cloning them takes minutes (5.9 GB / 270k files took 52 s for codemod-app). A command that
//     writes into node_modules (a cache, an install) writes into the real target's;
//   - build caches (.next, .turbo, .cache, .swc, target, coverage) are left out;
//   - .git: cloned, so `git status`/`git diff` work and never touch the target's index. For a
//     linked worktree (.git is a file), its per-worktree git dir is cloned and still shares the
//     main repository's objects and refs (read-only use).
// Not a git repository: the whole directory is cloned (`cp -c -R`), node_modules included.
import { execFileSync, spawnSync } from "node:child_process";
import { randomUUID } from "node:crypto";
import {
  appendFileSync,
  constants,
  copyFileSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { dirname, isAbsolute, join, resolve } from "node:path";

const LINK = new Set(["node_modules", ".pnpm-store"]);
const SKIP = new Set([".next", ".turbo", ".cache", ".swc", "target", "coverage", ".git"]);

const git = (cwd, args) =>
  execFileSync("git", args, {
    cwd,
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
    stdio: ["ignore", "pipe", "ignore"],
  });

function cloneFile(src, dst) {
  const st = lstatSync(src, { throwIfNoEntry: false });
  if (!st) return false; // deleted in the working tree
  mkdirSync(dirname(dst), { recursive: true });
  if (st.isSymbolicLink()) symlinkSync(readlinkSync(src), dst);
  else if (st.isFile()) copyFileSync(src, dst, constants.COPYFILE_FICLONE);
  else return false;
  return true;
}

function cloneDir(src, dst) {
  mkdirSync(dirname(dst), { recursive: true });
  const r = spawnSync("cp", ["-c", "-R", src, dst], { stdio: "ignore" });
  if (r.status !== 0) spawnSync("cp", ["-R", src, dst], { stdio: "ignore" });
}

export function createSandbox(target, stateDir) {
  const started = Date.now();
  const root = join(stateDir, "sandboxes", randomUUID());
  const tree = join(root, "tree");
  mkdirSync(tree, { recursive: true });
  const info = { linked: [], skipped: [], files: 0, mode: "git" };

  let top = null;
  try {
    top = git(target, ["rev-parse", "--show-toplevel"]).trim();
  } catch {}
  if (!top || resolve(top) !== resolve(target)) {
    info.mode = "copy";
    rmSync(tree, { recursive: true, force: true });
    cloneDir(target, tree);
    return {
      root,
      tree,
      info: { ...info, ms: Date.now() - started },
      cleanup: () => rmSync(root, { recursive: true, force: true }),
    };
  }

  for (const rel of git(target, ["ls-files", "-z", "-c", "-o", "--exclude-standard"]).split("\0")) {
    if (rel && cloneFile(join(target, rel), join(tree, rel))) info.files++;
  }
  const excludeLines = [];
  for (const entry of git(target, [
    "ls-files",
    "-z",
    "-o",
    "-i",
    "--exclude-standard",
    "--directory",
  ]).split("\0")) {
    if (!entry) continue;
    const rel = entry.replace(/\/$/, "");
    const name = rel.split("/").pop();
    const src = join(target, rel);
    if (!entry.endsWith("/")) {
      if (cloneFile(src, join(tree, rel))) info.files++;
      continue;
    }
    if (LINK.has(name)) {
      mkdirSync(dirname(join(tree, rel)), { recursive: true });
      symlinkSync(src, join(tree, rel));
      info.linked.push(rel);
      excludeLines.push(`/${rel}`); // a symlink is not a directory: `node_modules/` would not ignore it
    } else if (SKIP.has(name)) {
      info.skipped.push(rel);
    } else {
      cloneDir(src, join(tree, rel));
    }
  }

  const dotGit = join(target, ".git");
  if (statSync(dotGit).isDirectory()) {
    cloneDir(dotGit, join(tree, ".git"));
    mkdirSync(join(tree, ".git", "info"), { recursive: true });
    appendFileSync(
      join(tree, ".git", "info", "exclude"),
      `\n# codemod MCP sandbox\n${excludeLines.join("\n")}\n`,
    );
  } else {
    // Linked worktree: `.git` is "gitdir: <main>/.git/worktrees/<name>".
    const pointer = readFileSync(dotGit, "utf8")
      .match(/^gitdir:\s*(.+)$/m)?.[1]
      .trim();
    const wtDir = isAbsolute(pointer) ? pointer : resolve(target, pointer);
    const common = resolve(wtDir, readFileSync(join(wtDir, "commondir"), "utf8").trim());
    const sandboxGitDir = join(root, "gitdir");
    cloneDir(wtDir, sandboxGitDir);
    writeFileSync(join(sandboxGitDir, "commondir"), `${common}\n`);
    writeFileSync(join(sandboxGitDir, "gitdir"), `${join(tree, ".git")}\n`);
    writeFileSync(join(tree, ".git"), `gitdir: ${sandboxGitDir}\n`);
    info.mode = "git-worktree";
  }
  return {
    root,
    tree,
    info: { ...info, ms: Date.now() - started },
    cleanup: () => rmSync(root, { recursive: true, force: true }),
  };
}
