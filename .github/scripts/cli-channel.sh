#!/usr/bin/env bash
# Points a script-install channel at a published release.
#
#   cli-channel.sh <version> <stable|next|alpha>
#
# A channel is `<channel>.json` on the `codemod-cli-channels` GitHub release:
# a copy of the `codemod-cli@<version>` release's manifest.json. Script
# installs and `codemod self-update` read it. A release without a manifest
# (published before script installs existed) gets one first, built from its
# binaries. Moving `stable` also marks the release as GitHub's latest and
# publishes install.sh and install.ps1 next to the channel files.
#
# Needs `gh` with GH_TOKEN (contents: write) and GH_REPO.
set -euo pipefail

fail() {
  echo "::error::$*" >&2
  exit 1
}

[[ $# -eq 2 ]] || fail "usage: cli-channel.sh <version> <stable|next|alpha>"
version="$1"
channel="$2"
scripts="$(cd "$(dirname "$0")" && pwd)"
repo_root="$(cd "$scripts/../.." && pwd)"

semver='^([0-9]+)\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$'
[[ "$version" =~ $semver ]] || fail "Not a release version: $version"
major="${BASH_REMATCH[1]}"
prerelease="${BASH_REMATCH[2]}"
((major >= 2)) || fail "codemod $version predates script installs"
case "$channel" in
  stable | next) [[ -z "$prerelease" ]] || fail "$version is a prerelease: publish it to alpha" ;;
  alpha) ;;
  *) fail "Unknown channel: $channel (stable, next or alpha)" ;;
esac

tag="codemod-cli@$version"
channels_tag="codemod-cli-channels"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

gh release view "$tag" > /dev/null || fail "No GitHub release $tag"
if ! gh release download "$tag" --pattern manifest.json --dir "$work" 2> /dev/null; then
  echo "$tag has no manifest.json; building one from its binaries"
  gh release download "$tag" --dir "$work/binaries" \
    --pattern 'codemod-darwin-*' --pattern 'codemod-linux-*' --pattern 'codemod-windows-*'
  find "$work/binaries" -name '*.gz' -delete
  bash "$scripts/cli-release-assets.sh" "$version" "$work/binaries" "$work/assets"
  gh release upload "$tag" "$work"/assets/*
  cp "$work/assets/manifest.json" "$work/manifest.json"
fi
jq -e --arg v "$version" '.version == $v and (.targets | length) > 0' "$work/manifest.json" > /dev/null ||
  fail "The manifest on $tag is not for $version"

if ! gh release view "$channels_tag" > /dev/null 2>&1; then
  gh release create "$channels_tag" --prerelease --target main \
    --title "Codemod CLI update channels" \
    --notes "Channel manifests for script installs and \`codemod self-update\`, replaced as releases are published and promoted. Not a release: download codemod from the codemod-cli@<version> releases."
fi
cp "$work/manifest.json" "$work/$channel.json"
gh release upload "$channels_tag" "$work/$channel.json" --clobber

if [[ "$channel" == stable ]]; then
  gh release upload "$channels_tag" \
    "$repo_root/crates/cli/install/install.sh" "$repo_root/crates/cli/install/install.ps1" --clobber
  gh release edit "$tag" --latest
fi
echo "The $channel channel now installs codemod $version"
