#!/bin/sh
# Build the engines for this machine, which the tests link: `sh native.sh`,
# then `blood test playground`. Blood keeps a copy of the old library: delete
# `.blood` after a change.
set -e
cd "$(dirname "$0")"
crate=../../crates/engines/web
cargo build --manifest-path "$crate/Cargo.toml"
mkdir -p lib
# A new file, not new bytes in the old one: other folders may link to that.
cp "${CARGO_TARGET_DIR:-$crate/target}/debug/libcodemod_engines_web.a" lib/.new
mv lib/.new lib/libcodemod_engines_web.a
