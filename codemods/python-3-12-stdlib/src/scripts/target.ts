import type { FileCallback } from "codemod/workflow";

/** The oldest Python 3 minor version a directory's code must run on, and where it was read. */
export interface Target {
  dir: string;
  minor: number;
  source: string;
}

/** Used when no configuration names a version. */
export const DEFAULT_MINOR = 12;

/** `3.10`, `py310` or `>=3.10` as a minor version. */
export function minorOf(value: string): number | undefined {
  const match = /^\s*(?:py3|3\.)(\d+)\s*$/.exec(value);
  return match ? Number(match[1]) : undefined;
}

/** The lowest Python 3 minor version a `requires-python` specifier allows, if it has a lower bound. */
export function lowerBound(specifier: string): number | undefined {
  let lowest: number | undefined;
  for (const clause of specifier.split(",")) {
    const match = /^\s*(>=|>|~=|==|===)\s*3\.(\d+)/.exec(clause);
    if (!match) continue;
    const minor = Number(match[2]);
    lowest = lowest === undefined ? minor : Math.max(lowest, minor);
  }
  return lowest;
}

/** The value of `key` in `[section]` of a TOML or INI file, without quotes. */
function setting(text: string, section: string, key: string): string | undefined {
  let inSection = false;
  for (const line of text.split("\n")) {
    const header = /^\s*\[([^\]]+)\]\s*$/.exec(line);
    if (header) {
      inSection = header[1]!.trim() === section;
      continue;
    }
    if (!inSection) continue;
    const match = new RegExp(`^\\s*${key.replace(/[-.]/g, "[-_]")}\\s*[=:]\\s*(.+?)\\s*$`).exec(
      line,
    );
    if (match) return match[1]!.replace(/\s+#.*$/, "").replace(/^["']|["']$/g, "");
  }
  return undefined;
}

function topLevel(text: string, key: string): string | undefined {
  return setting(`[]\n${text}`, "", key);
}

/** Where each kind of file keeps its version, most authoritative first. */
function readTarget(path: string, text: string): { minor: number; source: string } | undefined {
  const name = path.split("/").at(-1)!;
  const found: [string, number | undefined][] = [];
  if (name === "pyproject.toml") {
    const requires = setting(text, "project", "requires-python");
    found.push(["requires-python", requires === undefined ? undefined : lowerBound(requires)]);
    const poetry = setting(text, "tool.poetry.dependencies", "python");
    if (poetry) {
      const caret = /^\s*[\^~]\s*3\.(\d+)/.exec(poetry);
      found.push(["poetry python", caret ? Number(caret[1]) : lowerBound(poetry)]);
    }
    const ruff = setting(text, "tool.ruff", "target-version");
    found.push(["ruff target-version", ruff === undefined ? undefined : minorOf(ruff)]);
    const mypy = setting(text, "tool.mypy", "python_version");
    found.push(["mypy python_version", mypy === undefined ? undefined : minorOf(mypy)]);
    const black = setting(text, "tool.black", "target-version");
    if (black) {
      const minors = [...black.matchAll(/py3(\d+)/g)].map((m) => Number(m[1]));
      found.push(["black target-version", minors.length ? Math.min(...minors) : undefined]);
    }
  } else if (name === "setup.cfg") {
    const requires = setting(text, "options", "python_requires");
    found.push(["python_requires", requires === undefined ? undefined : lowerBound(requires)]);
    const mypy = setting(text, "mypy", "python_version");
    found.push(["mypy python_version", mypy === undefined ? undefined : minorOf(mypy)]);
  } else if (name === "setup.py") {
    const requires = /python_requires\s*=\s*["']([^"']+)["']/.exec(text)?.[1];
    found.push(["python_requires", requires === undefined ? undefined : lowerBound(requires)]);
  } else if (name === "ruff.toml" || name === ".ruff.toml") {
    const ruff = topLevel(text, "target-version");
    found.push(["ruff target-version", ruff === undefined ? undefined : minorOf(ruff)]);
  } else if (name === "mypy.ini") {
    const mypy = setting(text, "mypy", "python_version");
    found.push(["mypy python_version", mypy === undefined ? undefined : minorOf(mypy)]);
  }
  for (const [key, minor] of found) {
    if (minor !== undefined) return { minor, source: `${name} ${key}` };
  }
  return undefined;
}

export const CONFIG_FILES = [
  "**/pyproject.toml",
  "**/setup.cfg",
  "**/setup.py",
  "**/ruff.toml",
  "**/.ruff.toml",
  "**/mypy.ini",
];

// Package metadata outranks tool settings: it is what installers enforce.
const RANK = ["pyproject.toml", "setup.cfg", "setup.py", "ruff.toml", ".ruff.toml", "mypy.ini"];

const findTarget: FileCallback<Target> = (file) => {
  const target = readTarget(file.path, file.text);
  if (!target) return undefined;
  const dir = file.path.includes("/") ? file.path.slice(0, file.path.lastIndexOf("/")) : "";
  return { dir, ...target };
};

export default findTarget;

/** One version per directory, the most authoritative file's. */
export function byDirectory(targets: readonly Target[]): Record<string, Target> {
  const rank = (t: Target) =>
    (/requires|poetry/.test(t.source) ? 0 : RANK.length) + RANK.indexOf(t.source.split(" ")[0]!);
  const result: Record<string, Target> = {};
  for (const target of targets) {
    const current = result[target.dir];
    if (!current || rank(target) < rank(current)) result[target.dir] = target;
  }
  return result;
}

/** The version that applies to a file: its nearest directory's, else the default. */
export function targetFor(
  path: string,
  targets: Readonly<Record<string, Target>>,
): { minor: number; source: string } {
  let dir = path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "";
  for (;;) {
    const target = targets[dir];
    if (target) return target;
    if (dir === "") return { minor: DEFAULT_MINOR, source: "default" };
    dir = dir.includes("/") ? dir.slice(0, dir.lastIndexOf("/")) : "";
  }
}
