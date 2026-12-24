#!/bin/sh
# Build the add-on: `sh build.sh codemod.node`, with `blood` on the PATH. Any
# further arguments are for `blood build`.
set -e
out=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
shift
cd "$(dirname "$0")/.."
PATH=$PWD/node_addon/linker:$PATH BLOOD_DIRECT_LD=0 blood build node_addon --emit cdylib -o "$out" "$@"
