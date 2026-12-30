#!/usr/bin/env bash
# Build the CLI and Node addon for one release target.
# musl CLI stays statically linked; Node on musl loads addons dynamically.
set -euo pipefail

target="${1:-}"
if [[ -z "$target" ]]; then
  echo "usage: release-build.sh <target>" >&2
  exit 2
fi

if [[ "$target" == *-musl ]]; then
  cargo build --release -p codemod --target "$target"
  RUSTFLAGS="-C target-feature=-crt-static" cargo build --release -p codemod-node --target "$target"
else
  cargo build --release -p codemod -p codemod-node --target "$target"
fi
