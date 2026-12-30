#!/usr/bin/env bash
# Release tags restore main caches only when the seed and release jobs agree
# on runner, target, and rust-cache key.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RELEASE="$ROOT/.github/workflows/cargo-release.yml"
SEED="$ROOT/.github/workflows/release-cache.yml"
failures=0

extract_matrix() {
  local file=$1
  awk '
    $1 == "-" && $2 == "os:" { os=$3 }
    $1 == "target:" { print os, $2 }
  ' "$file" | sort
}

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

same_matrix() {
  diff -u <(extract_matrix "$RELEASE") <(extract_matrix "$SEED")
}

release_restores_without_saving() {
  grep -F 'shared-key: release-${{ matrix.target }}-workspace' "$RELEASE" >/dev/null &&
    grep -F 'cache-workspace-crates: true' "$RELEASE" >/dev/null &&
    grep -F 'save-if: false' "$RELEASE" >/dev/null
}

seed_saves_on_main() {
  grep -F 'shared-key: release-${{ matrix.target }}-workspace' "$SEED" >/dev/null &&
    grep -F 'cache-workspace-crates: true' "$SEED" >/dev/null &&
    grep -F "save-if: \${{ github.ref == 'refs/heads/main' }}" "$SEED" >/dev/null
}

seed_skips_failed_builds() {
  ! grep -E 'cache-on-failure:[[:space:]]*"?true' "$SEED" >/dev/null
}

both_use_release_build() {
  grep -F 'bash .github/scripts/release-build.sh ${{ matrix.target }}' "$RELEASE" >/dev/null &&
    grep -F 'bash .github/scripts/release-build.sh ${{ matrix.target }}' "$SEED" >/dev/null
}

check "seed and release matrices match" same_matrix
check "release restores the shared key and does not save" release_restores_without_saving
check "seed writes the shared key on main" seed_saves_on_main
check "seed does not save after a failed build" seed_skips_failed_builds
check "both workflows use the shared release build script" both_use_release_build

exit "$failures"
