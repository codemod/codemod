#!/usr/bin/env python3
"""Print Cargo packages whose tests should run for a change.

On a pull request, tests only need to run for packages that changed and for
packages that depend on those changes. `main` still runs the full workspace.

Prints one package name per line, or a single line `ALL` when the change can
affect every package (lockfile, workspace manifest, toolchain, shared Rust CI
configuration, or an unmapped Rust path).
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT_AFFECTS_ALL = {
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".github/workflows/ci.yml",
    ".github/rust-test-profile.toml",
    ".github/scripts/affected-packages.py",
    ".github/scripts/cargo-affected.sh",
    ".github/scripts/run-affected-test.sh",
}
ROOT_PREFIXES_AFFECT_ALL = (
    ".cargo/",
    ".github/actions/setup-rust/",
)

# Files that a package builds or tests with but Cargo does not know about,
# because they live outside the package and its dependencies.
OUTSIDE_INPUTS = {
    "crates/cli/npm/types/": "codemod-agents",
    "crates/cli/src/templates/": "codemod-workflow",
    "docs/": "codemod-mcp",
    "docs/community/workflows/reference.mdx": "codemod-agents",
    "skills/": "codemod",
}


def run(cmd: list[str], cwd: Path) -> str:
    return subprocess.check_output(cmd, cwd=cwd, text=True)


def workspace_packages(root: Path) -> tuple[dict[str, Path], dict[str, set[str]]]:
    meta = json.loads(run(["cargo", "metadata", "--format-version", "1", "--no-deps"], root))
    names = {pkg["name"] for pkg in meta["packages"]}
    dirs = {
        pkg["name"]: Path(pkg["manifest_path"]).resolve().parent
        for pkg in meta["packages"]
    }
    reverse: dict[str, set[str]] = defaultdict(set)
    for pkg in meta["packages"]:
        for dep in pkg["dependencies"]:
            if dep["name"] in names:
                reverse[dep["name"]].add(pkg["name"])
    return dirs, reverse


def changed_files(root: Path, base: str | None, files: list[str] | None) -> list[str]:
    if files is not None:
        return files
    if not base:
        raise SystemExit("pass --base SHA or --files")
    # --no-renames lists both ends of a move; -z keeps git from quoting names.
    out = run(["git", "diff", "--name-only", "--no-renames", "-z", f"{base}...HEAD"], root)
    return [path for path in out.split("\0") if path]


def package_for_path(path: str, dirs: dict[str, Path], root: Path) -> str | None:
    resolved = (root / path).resolve()
    matches: list[tuple[int, str]] = []
    for name, directory in dirs.items():
        try:
            resolved.relative_to(directory)
        except ValueError:
            continue
        matches.append((len(directory.parts), name))
    if not matches:
        return None
    matches.sort(reverse=True)
    return matches[0][1]


def affects_all(path: str) -> bool:
    if path in ROOT_AFFECTS_ALL:
        return True
    return path.startswith(ROOT_PREFIXES_AFFECT_ALL)


def closure(seeds: set[str], reverse: dict[str, set[str]]) -> set[str]:
    seen = set(seeds)
    stack = list(seeds)
    while stack:
        current = stack.pop()
        for dependent in reverse.get(current, ()):
            if dependent not in seen:
                seen.add(dependent)
                stack.append(dependent)
    return seen


def select(root: Path, files: list[str]) -> list[str] | None:
    dirs, reverse = workspace_packages(root)
    seeds: set[str] = set()
    for path in files:
        normalized = path.replace("\\", "/")
        if affects_all(normalized):
            return None
        seeds.update(
            package
            for prefix, package in OUTSIDE_INPUTS.items()
            if package in dirs and normalized.startswith(prefix)
        )
        package = package_for_path(normalized, dirs, root)
        if package:
            seeds.add(package)
            continue
        # Unmapped Rust or crate manifests can change compile or test behavior
        # without belonging to a package directory we know about.
        if normalized.endswith((".rs", "Cargo.toml")) or normalized.startswith("crates/"):
            return None
    if not seeds:
        return []
    return sorted(closure(seeds, reverse))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", default=".", help="workspace root")
    parser.add_argument("--base", help="git base SHA for pull requests")
    parser.add_argument(
        "--files",
        nargs="*",
        help="changed files; skips git diff when provided",
    )
    args = parser.parse_args()
    root = Path(args.root).resolve()
    files = changed_files(root, args.base, args.files)
    selected = select(root, files)
    if selected is None:
        print("ALL")
        return 0
    for name in selected:
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
