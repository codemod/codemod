#!/usr/bin/env bash
# Makes a published stable codemod release the latest on npm and on GitHub,
# together. npm's `latest` is what `npm install -g codemod` installs; GitHub's
# latest release is what script installs and `codemod self-update` install.
# Cargo Release moves both when it publishes a stable release; this is for
# putting them back in step by hand, such as after a rollback (RELEASING.md).
#
#   promote-cli.sh <version>
#
# Prereleases are refused, and so are releases without the manifest.json Cargo
# Release attaches: those predate `codemod self-update`, and a script install
# of one could never update itself. Running it again for the current latest
# is safe, and finishes a promotion that stopped halfway.
#
# Needs `gh` (contents: write on codemod/codemod) and `npm` signed in as a
# maintainer allowed to change codemod's dist-tags.
set -euo pipefail

fail() {
  echo "error: $*" >&2
  exit 1
}

[[ $# -eq 1 ]] || fail "usage: promote-cli.sh <version>"
version="$1"
[[ "$version" =~ ^([0-9]+)\.[0-9]+\.[0-9]+$ ]] ||
  fail "$version is not a stable version: prereleases are never latest"
((BASH_REMATCH[1] >= 2)) || fail "codemod $version predates script installs"

repo="${GH_REPO:-codemod/codemod}"
tag="codemod-cli@$version"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

[[ "$(gh release view "$tag" --repo "$repo" --json isPrerelease --jq .isPrerelease)" == false ]] ||
  fail "$tag is missing or marked as a prerelease on GitHub"
[[ "$(npm view "codemod@$version" version 2> /dev/null)" == "$version" ]] ||
  fail "codemod@$version is not on npm"

gh release download "$tag" --repo "$repo" --pattern manifest.json --dir "$work" 2> /dev/null ||
  fail "$tag has no manifest.json: it predates codemod self-update, so script installs of it could not update"
jq -e --arg v "$version" '.version == $v and (.targets | length) == 7' "$work/manifest.json" > /dev/null ||
  fail "The manifest on $tag is not a complete manifest for $version"

npm dist-tag add "codemod@$version" latest
gh release edit "$tag" --repo "$repo" --latest > /dev/null

npm_latest="$(npm view codemod dist-tags.latest)"
github_latest="$(gh api "repos/$repo/releases/latest" --jq .tag_name)"
[[ "$npm_latest" == "$version" ]] || fail "npm latest is $npm_latest, not $version"
[[ "$github_latest" == "$tag" ]] || fail "GitHub's latest release is $github_latest, not $tag"
echo "codemod $version is latest on npm and GitHub"
