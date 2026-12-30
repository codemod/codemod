#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SCRIPT="$ROOT/.github/scripts/prune-superseded-caches.sh"
failures=0

expect() {
  local want=$1
  local key=$2
  if bash "$SCRIPT" --is-superseded "$key"; then
    got=superseded
  else
    got=keep
  fi
  if [[ "$got" == "$want" ]]; then
    echo "ok   $key -> $want"
  else
    echo "FAIL $key -> expected $want, got $got"
    failures=$((failures + 1))
  fi
}

expect superseded v0-rust-windows-jssg-Windows_NT-x64-408358bf-1dadd209
expect keep v0-rust-windows-jssg-workspace-Windows_NT-x64-af4551b0-1dadd209
expect superseded v0-rust-rust-test-lld-line-tables-Linux-x64-0b9e38a8-4388b97c
expect keep v0-rust-rust-test-lld-line-tables-workspace-Linux-x64-09f32a93-4388b97c
expect superseded v0-rust-rust-lint-Linux-x64-169dcb6f-4388b97c
expect keep v0-rust-rust-lint-workspace-Linux-x64-e8b3ee54-4388b97c
expect superseded v0-rust-repo-health-Linux-x64-169dcb6f-4388b97c
expect keep v0-rust-repo-health-workspace-Linux-x64-e8b3ee54-4388b97c
expect superseded v0-rust-dynamic-parser-Windows_NT-x64-408358bf-1dadd209
expect keep v0-rust-dynamic-parser-workspace-Linux-x64-e8b3ee54-4388b97c
expect keep v0-rust-windows-runners-workspace-Windows_NT-x64-a9cac15b-1dadd209
expect superseded v0-rust-windows-runners-lld-line-tables-Windows_NT-x64-a9cac15b-1dadd209
expect superseded v0-rust-windows-runners-Windows_NT-x64-a9cac15b-1dadd209
expect superseded v0-rust-rust-test-Linux-x64-09f32a93-4388b97c
expect keep v0-rust-rust-format-Linux-x64-e8b3ee54-4388b97c
expect superseded v0-rust-rust-format-Linux-x64-169dcb6f-4388b97c
expect superseded v0-rust-x86_64-unknown-linux-gnu-build-Linux-x64-a5909f1c-4388b97c
expect superseded v0-rust-x86_64-apple-darwin-build-Darwin-arm64-8e22847a-4388b97c
expect superseded v0-rust-x86_64-pc-windows-msvc-build-Windows_NT-x64-95163b7f-1dadd209
expect keep v0-rust-release-x86_64-unknown-linux-gnu-workspace-Linux-x64-e8b3ee54-4388b97c
expect keep v0-rust-release-x86_64-apple-darwin-workspace-Darwin-arm64-8e22847a-4388b97c
expect keep node-cache-Linux-x64-pnpm-deadbeef

check() {
  local name=$1
  shift
  if "$@"; then
    echo "ok   $name"
  else
    echo "FAIL $name"
    failures=$((failures + 1))
  fi
}

# Stub gh: 100 current caches on the first page, one superseded cache on the second.
stub_dir=$(mktemp -d)
trap 'rm -rf "$stub_dir"' EXIT
export GH_STUB_DELETED="$stub_dir/deleted"
touch "$GH_STUB_DELETED"
cat >"$stub_dir/gh" <<'STUB'
#!/usr/bin/env bash
if [[ "$1 $2" == "cache delete" ]]; then
  echo "$3" >>"$GH_STUB_DELETED"
  exit 0
fi
if [[ -n "${GH_STUB_FAIL:-}" ]]; then
  echo "HTTP 403" >&2
  exit 1
fi
for id in {1..100}; do
  printf '%s\tv0-rust-windows-jssg-workspace-%s\n' "$id" "$id"
done
if [[ " $* " == *" --paginate "* ]]; then
  printf '101\tv0-rust-windows-jssg-old\n'
fi
STUB
chmod +x "$stub_dir/gh"

prune() {
  PATH="$stub_dir:$PATH" GITHUB_REPOSITORY=owner/repo bash "$SCRIPT" >/dev/null 2>&1
}
deletes_only_superseded_cache() {
  prune && [[ "$(cat "$GH_STUB_DELETED")" == 101 ]]
}
fails_when_listing_fails() {
  ! GH_STUB_FAIL=1 prune
}

check "deletes a superseded cache listed after the first 100" deletes_only_superseded_cache
check "fails when the cache list cannot be read" fails_when_listing_fails

exit "$failures"
