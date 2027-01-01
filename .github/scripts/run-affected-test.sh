#!/usr/bin/env bash
# Cargo test runner for cargo-affected.sh: run a test binary unless it belongs
# to a package that the change cannot reach.
# usage: run-affected-test.sh "<unaffected packages>" <binary> [args]
set -euo pipefail

unaffected=" $1 "
shift
if [[ -n "${CARGO_PKG_NAME:-}" && "$unaffected" == *" $CARGO_PKG_NAME "* ]]; then
  echo "skipped: $CARGO_PKG_NAME is not affected"
  exit 0
fi
exec "$@"
