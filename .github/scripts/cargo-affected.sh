#!/usr/bin/env bash
# Run cargo for packages affected by a pull request, or the full workspace
# on main, lockfile-wide changes, or when selection cannot be computed.
# Runs nothing when the change reaches no package.
#
# Selection uses `--workspace --exclude` so Cargo keeps the same feature
# unification as `cargo test` on main. After a full workspace build, `-p`
# rebuilt 224 crates (71s locally); `--exclude` reused the existing artifacts.
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "usage: cargo-affected.sh <cargo args>" >&2
  exit 2
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

split_dd() {
  before=()
  after=()
  seen_dd=0
  for arg in "$@"; do
    if [[ $seen_dd -eq 1 ]]; then
      after+=("$arg")
    elif [[ "$arg" == "--" ]]; then
      seen_dd=1
    else
      before+=("$arg")
    fi
  done
}

run_cargo() {
  split_dd "$@"
  local -a cmd=("${before[@]}")
  if [[ ${#extra[@]} -gt 0 ]]; then
    cmd+=("${extra[@]}")
  fi
  if [[ $seen_dd -eq 1 ]]; then
    cmd+=("--")
    if [[ ${#after[@]} -gt 0 ]]; then
      cmd+=("${after[@]}")
    fi
  fi
  exec cargo "${cmd[@]}"
}

extra=()

if [[ "${GITHUB_EVENT_NAME:-}" != "pull_request" ]]; then
  echo "Running cargo $* (full workspace)"
  run_cargo "$@"
fi

pkgs=()
if [[ -n "${AFFECTED_FILES:-}" ]]; then
  # Newline-separated paths, used by the selection tests.
  file_args=()
  while IFS= read -r path; do
    [[ -n "$path" ]] && file_args+=("$path")
  done <<< "$AFFECTED_FILES"
  selector=(python3 "$ROOT/.github/scripts/affected-packages.py" --files "${file_args[@]}")
else
  base="${BASE_SHA:-}"
  if [[ -z "$base" ]]; then
    echo "BASE_SHA is required on pull_request" >&2
    exit 1
  fi
  if ! git rev-parse --verify "${base}^{commit}" >/dev/null 2>&1; then
    git fetch --no-tags --depth=1 origin "$base"
  fi
  selector=(python3 "$ROOT/.github/scripts/affected-packages.py" --base "$base")
fi
# Assign first: a failure inside a process substitution would look like an
# empty selection, and skip the tests.
if ! selection="$("${selector[@]}")"; then
  echo "::warning::Could not select affected packages"
  selection=ALL
fi
while IFS= read -r line; do
  [[ -n "$line" ]] && pkgs+=("$line")
done <<< "$selection"

if [[ ${#pkgs[@]} -eq 0 ]]; then
  echo "No Rust package is affected: skipping cargo $*"
  exit 0
fi

if [[ "${pkgs[0]}" == "ALL" ]]; then
  echo "Running cargo $* (full workspace)"
  run_cargo "$@"
fi

echo "Running cargo $* for affected packages: ${pkgs[*]}"

selected=" ${pkgs[*]} "
extra=(--workspace)
while IFS= read -r name; do
  [[ -z "$name" ]] && continue
  if [[ "$selected" != *" $name "* ]]; then
    extra+=(--exclude "$name")
  fi
done < <(cargo metadata --format-version 1 --no-deps --offline | python3 -c 'import json,sys; print("\n".join(sorted(p["name"] for p in json.load(sys.stdin)["packages"])))')

run_cargo "$@"
