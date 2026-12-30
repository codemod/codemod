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
expect keep v0-rust-rust-format-Linux-x64-e8b3ee54-4388b97c
expect superseded v0-rust-rust-format-Linux-x64-169dcb6f-4388b97c
expect keep v0-rust-x86_64-unknown-linux-gnu-build-Linux-x64-a5909f1c-4388b97c
expect keep node-cache-Linux-x64-pnpm-deadbeef

exit "$failures"
