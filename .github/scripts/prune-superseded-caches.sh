#!/usr/bin/env bash
# Delete rust-cache entries left behind by the *-workspace key rename and by
# the rustc pin. Those leftovers still count against the repo cache quota.
set -euo pipefail

is_superseded() {
  local key=$1
  case "$key" in
    v0-rust-windows-jssg-workspace-*) return 1 ;;
    v0-rust-windows-jssg-*) return 0 ;;
    v0-rust-rust-test-lld-line-tables-workspace-*) return 1 ;;
    v0-rust-rust-test-*) return 0 ;;
    v0-rust-windows-runners-workspace-*) return 1 ;;
    v0-rust-windows-runners-*) return 0 ;;
    v0-rust-rust-lint-workspace-*) return 1 ;;
    v0-rust-rust-lint-*) return 0 ;;
    v0-rust-repo-health-workspace-*) return 1 ;;
    v0-rust-repo-health-*) return 0 ;;
    v0-rust-dynamic-parser-workspace-*) return 1 ;;
    v0-rust-dynamic-parser-*) return 0 ;;
    v0-rust-perf-release-cli-workspace-*) return 1 ;;
    v0-rust-perf-release-cli-*) return 0 ;;
    v0-rust-release-*-workspace-*) return 1 ;;
    # Tag-scoped Cargo Release caches. The next tag cannot restore them.
    v0-rust-x86_64-unknown-linux-gnu-build-*) return 0 ;;
    v0-rust-x86_64-unknown-linux-musl-build-*) return 0 ;;
    v0-rust-aarch64-unknown-linux-gnu-build-*) return 0 ;;
    v0-rust-aarch64-unknown-linux-musl-build-*) return 0 ;;
    v0-rust-aarch64-apple-darwin-build-*) return 0 ;;
    v0-rust-x86_64-apple-darwin-build-*) return 0 ;;
    v0-rust-x86_64-pc-windows-msvc-build-*) return 0 ;;
    # Pre-pin rustc hashes. Current jobs restore the pinned hashes only.
    v0-rust-*-169dcb6f-*) return 0 ;;
    v0-rust-*-408358bf-*) return 0 ;;
    v0-rust-*-0b9e38a8-*) return 0 ;;
  esac
  return 1
}

if [[ "${1:-}" == "--is-superseded" ]]; then
  if is_superseded "${2:-}"; then
    exit 0
  fi
  exit 1
fi

repo="${GITHUB_REPOSITORY:-}"
if [[ -z "$repo" ]]; then
  echo "GITHUB_REPOSITORY is required" >&2
  exit 2
fi

# Assign first: set -e ignores a failure inside a process substitution.
# Read every page: superseded entries are the least recently used, so they sort last.
caches=$(gh api --paginate "repos/$repo/actions/caches?per_page=100" \
  --jq '.actions_caches[] | [.id, .key] | @tsv')

deleted=0
while IFS=$'\t' read -r id key; do
  [[ -z "${key:-}" ]] && continue
  if is_superseded "$key"; then
    echo "Deleting superseded cache $key"
    gh cache delete "$id" --repo "$repo"
    deleted=$((deleted + 1))
  fi
done <<<"$caches"

echo "Deleted $deleted superseded cache(s)"
