#!/bin/sh
# Build the Rust engines and put the library where Blood can link it: a
# package's libraries have to be files of its own.
set -e
cd "$(dirname "$0")/../.."
cargo build -p codemod-engines --release "$@"
mkdir -p blood/engines/lib
# A new file, not new bytes in the old one: other folders may link to that.
cp target/release/libcodemod_engines.a blood/engines/lib/.new
mv blood/engines/lib/.new blood/engines/lib/libcodemod_engines.a
