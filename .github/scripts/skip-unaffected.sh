#!/usr/bin/env bash
# Used by cargo-affected.sh as Cargo's test runner and as its rustdoc: does
# nothing for the packages in UNAFFECTED_PACKAGES.
# usage: skip-unaffected.sh run <binary> [args]   (test runner)
#        skip-unaffected.sh <rustdoc args>        (rustdoc)
set -euo pipefail

if [[ -n "${CARGO_PKG_NAME:-}" && " ${UNAFFECTED_PACKAGES:-} " == *" $CARGO_PKG_NAME "* ]]; then
  echo "skipped: $CARGO_PKG_NAME is not affected"
  exit 0
fi
if [[ "${1:-}" == "run" ]]; then
  shift
  exec "$@"
fi
exec rustdoc "$@"
