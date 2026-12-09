#!/usr/bin/env bash
# Rebuild this crate's grammar sources and generated parsers from upstream
# tree-sitter-typescript v0.23.2 plus patches/codemod.patch.
#
# Needs git and Node.js (npm). Uses the tree-sitter-cli version pinned by
# upstream's package-lock.json (0.24.4) and its tree-sitter-javascript (0.23.1).
#
#   vendor/tree-sitter-typescript/regenerate.sh
#
# To change the grammar: edit common/define-grammar.js here, refresh the patch
# with `./regenerate.sh --update-patch`, then run this script again.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
upstream=https://github.com/tree-sitter/tree-sitter-typescript.git
tag=v0.23.2

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$tag" "$upstream" "$work/grammar"
cd "$work/grammar"

if [[ "${1:-}" == "--update-patch" ]]; then
  cp "$here/common/define-grammar.js" common/define-grammar.js
  git diff -- common/define-grammar.js >"$here/patches/codemod.patch"
  echo "updated patches/codemod.patch"
  exit 0
fi

git apply "$here/patches/codemod.patch"
npm ci --ignore-scripts --no-audit --no-fund --silent
# npm ci skipped install scripts; fetch the CLI binary on its own.
(cd node_modules/tree-sitter-cli && node install.js)
cli="$PWD/node_modules/tree-sitter-cli/tree-sitter"
"$cli" --version

for dialect in typescript tsx; do
  (cd "$dialect" && "$cli" generate)
done
"$cli" test

cp common/define-grammar.js "$here/common/define-grammar.js"
for dialect in typescript tsx; do
  for file in parser.c grammar.json node-types.json; do
    cp "$dialect/src/$file" "$here/$dialect/src/$file"
  done
  cp "$dialect"/src/tree_sitter/*.h "$here/$dialect/src/tree_sitter/"
done
echo "regenerated $here"
