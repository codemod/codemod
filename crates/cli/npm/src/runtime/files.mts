import { join } from "node:path";

import { current, deprecated } from "./context.mts";
import { installGuards } from "./guards.mts";

// The fs functions as they were before the guards wrapped them: workflow
// code may not read files, but packageFiles reads the package for it.
const { lstatSync, readdirSync, readFileSync, statSync } = installGuards().fs;

function target() {
  const api = current("files").files;
  if (!api) throw new Error("files is only available in workflow callbacks");
  return api;
}

export const files = Object.freeze({
  read: (path: string) => target().read(path),
  exists: (path: string) => target().exists(path),
  list: (glob: string) => target().list(glob),
  /** @deprecated `commitChanges([createFile(path, text)])`. */
  create: (path: string, text: string) => {
    deprecated("files.create");
    return target().create(path, text);
  },
});

function packageRoot(call: string): string {
  const scope = current(`packageFiles.${call}()`);
  if (!scope.step || !scope.packageDir) {
    throw new Error(
      "packageFiles works inside a function step, a forEachFile callback or its reducer of a workflow",
    );
  }
  return scope.packageDir;
}

/**
 * A path of the package, as the CLI resolves it (PackageFiles in
 * crates/codemod-sandbox/src/sandbox/engine/target_files.rs): relative, no
 * `..`, no symlink or node_modules on the way.
 */
function packagePath(call: string, input: string): string {
  const root = packageRoot(call);
  const outside = () =>
    new Error(
      `packageFiles.${call}('${input}'): the path must be relative to the package and stay inside it (symlinks and node_modules are not part of it)`,
    );
  const slashed = String(input).replaceAll("\\", "/");
  if (slashed.startsWith("/") || slashed[1] === ":") throw outside();
  let full = root;
  for (const part of slashed.split("/")) {
    if (part === "" || part === ".") continue;
    if (part === ".." || part === "node_modules") throw outside();
    full = join(full, part);
    try {
      if (lstatSync(full).isSymbolicLink()) throw outside();
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") continue;
      throw error;
    }
  }
  return full;
}

/** A glob as the CLI reads it: `*` and `?` stay within a path part, `**` crosses them. */
function globRegExp(glob: string): RegExp {
  let source = "";
  for (let i = 0; i < glob.length; i++) {
    const c = glob[i]!;
    if (c === "*" && glob[i + 1] === "*") {
      i++;
      if (glob[i + 1] === "/") {
        i++;
        source += "(?:.*/)?";
      } else {
        source += ".*";
      }
    } else if (c === "*") source += "[^/]*";
    else if (c === "?") source += "[^/]";
    else if (c === "{") {
      const end = glob.indexOf("}", i);
      if (end < 0) source += "\\{";
      else {
        source += `(?:${glob
          .slice(i + 1, end)
          .split(",")
          .map((alt) => alt.replace(/[.+^$()|[\]\\]/g, "\\$&"))
          .join("|")})`;
        i = end;
      }
    } else if (c === "[") {
      const end = glob.indexOf("]", i + 1);
      if (end < 0) source += "\\[";
      else {
        source += `[${glob.slice(i + 1, end).replace(/^!/, "^")}]`;
        i = end;
      }
    } else source += c.replace(/[.+^$()|\]\\]/g, "\\$&");
  }
  return new RegExp(`^${source}$`);
}

/** The workflow package's own files, read-only: those it ships next to the workflow. */
export const packageFiles = Object.freeze({
  read(path: string): string {
    const full = packagePath("read", path);
    let stats;
    try {
      stats = statSync(full);
    } catch {
      throw new Error(`packageFiles.read('${path}'): no such file in the package`);
    }
    if (!stats.isFile()) throw new Error(`packageFiles.read('${path}'): not a file`);
    return readFileSync(full, "utf8");
  },
  exists(path: string): boolean {
    try {
      return statSync(packagePath("exists", path)).isFile();
    } catch (error) {
      if (error instanceof Error && error.message.startsWith("packageFiles.")) throw error;
      return false;
    }
  },
  list(glob: string): string[] {
    const root = packageRoot("list");
    const pattern = String(glob).replaceAll("\\", "/");
    if (pattern.startsWith("/") || pattern[1] === ":" || pattern.split("/").includes("..")) {
      throw new Error(`packageFiles.list('${pattern}'): the glob must stay inside the package`);
    }
    const matcher = globRegExp(pattern.replace(/^\.\//, ""));
    const found: string[] = [];
    const walk = (dir: string, prefix: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        if (entry.name === ".git" || entry.name === "node_modules") continue;
        const relative = prefix + entry.name;
        // Symlinks are not followed: neither files nor directories.
        if (entry.isDirectory()) walk(join(dir, entry.name), `${relative}/`);
        else if (entry.isFile() && matcher.test(relative)) found.push(relative);
      }
    };
    walk(root, "");
    return found.sort();
  },
});

// The whole-file changes `commitChanges()` takes: plain values, as in the
// CLI (crates/codemod-sandbox/src/sandbox/engine/target_files.rs).

function pathArgument(call: string, value: unknown): string {
  if (typeof value !== "string" || value === "") {
    throw new TypeError(`${call} expects a non-empty path relative to the target`);
  }
  return value;
}

export function createFile(path: string, text: string) {
  pathArgument("createFile(path, text)", path);
  if (typeof text !== "string") throw new TypeError("createFile(path, text) expects text");
  return Object.freeze({ op: "create", path, text } as const);
}

export function moveFile(from: string, to: string) {
  pathArgument("moveFile(from, to)", from);
  pathArgument("moveFile(from, to)", to);
  return Object.freeze({ op: "move", from, to } as const);
}

export function deleteFile(path: string) {
  pathArgument("deleteFile(path)", path);
  return Object.freeze({ op: "delete", path } as const);
}
