#!/usr/bin/env bash
# The release assets script installs and `codemod self-update` read, built
# from the seven release binaries:
#
#   codemod-<platform>.gz  each binary, gzipped (what installs download)
#   SHA256SUMS             checksums of the raw and gzipped binaries
#   manifest.json          {version, minimum_version, targets: {<target>: {url, sha256}}}
#
#   cli-release-assets.sh <version> <binaries-dir> <out-dir>
#
# <binaries-dir> is searched recursively, so it can be the download-artifact
# directory. URLs point at the `codemod-cli@<version>` GitHub release;
# CODEMOD_RELEASES_URL replaces https://github.com/codemod/codemod/releases/download
# to test against a local server. The minimum version comes from
# .github/cli-minimum-version unless MINIMUM_VERSION is set.
#
# TODO(signing): sign SHA256SUMS (minisign/ed25519) once a signing key secret
# exists, publish SHA256SUMS.minisig, and verify it in install.sh,
# install.ps1 and `codemod self-update`. Until then installs verify the
# SHA-256 from the manifest, which is served over HTTPS from GitHub.
set -euo pipefail

fail() {
  echo "::error::$*" >&2
  exit 1
}

[[ $# -eq 3 ]] || fail "usage: cli-release-assets.sh <version> <binaries-dir> <out-dir>"
version="$1"
binaries="$2"
out="$3"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || fail "Not a release version: $version"

minimum="${MINIMUM_VERSION:-$(tr -d '[:space:]' < "$(dirname "$0")/../cli-minimum-version")}"
[[ "$minimum" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || fail "Not a minimum version: $minimum"

releases="${CODEMOD_RELEASES_URL:-https://github.com/codemod/codemod/releases/download}"
base="${releases%/}/codemod-cli%40$version"

# Release binary name -> target triple, as the CLI names its own target.
assets=(
  "codemod-darwin-aarch64 aarch64-apple-darwin"
  "codemod-darwin-x86_64 x86_64-apple-darwin"
  "codemod-linux-aarch64-gnu aarch64-unknown-linux-gnu"
  "codemod-linux-aarch64-musl aarch64-unknown-linux-musl"
  "codemod-linux-x86_64-gnu x86_64-unknown-linux-gnu"
  "codemod-linux-x86_64-musl x86_64-unknown-linux-musl"
  "codemod-windows-x86_64.exe x86_64-pc-windows-msvc"
)

if command -v sha256sum > /dev/null; then
  sha256() { sha256sum "$1" | cut -d' ' -f1; }
else
  sha256() { shasum -a 256 "$1" | cut -d' ' -f1; }
fi

mkdir -p "$out"
: > "$out/SHA256SUMS"
entries=()
for entry in "${assets[@]}"; do
  name="${entry% *}"
  target="${entry#* }"
  binary="$(find "$binaries" -type f -name "$name" | head -n 1)"
  [[ -n "$binary" ]] || fail "Missing release binary $name in $binaries"
  gzip -9 -n -c "$binary" > "$out/$name.gz"
  raw_sum="$(sha256 "$binary")"
  gz_sum="$(sha256 "$out/$name.gz")"
  printf '%s  %s\n%s  %s\n' "$raw_sum" "$name" "$gz_sum" "$name.gz" >> "$out/SHA256SUMS"
  entries+=("    \"$target\": {\"url\": \"$base/$name.gz\", \"sha256\": \"$gz_sum\"}")
done

# One target per line, so the POSIX install script can read it without jq.
{
  printf '{\n  "version": "%s",\n  "minimum_version": "%s",\n  "targets": {\n' "$version" "$minimum"
  last=$((${#entries[@]} - 1))
  for i in "${!entries[@]}"; do
    if ((i < last)); then printf '%s,\n' "${entries[$i]}"; else printf '%s\n' "${entries[$i]}"; fi
  done
  printf '  }\n}\n'
} > "$out/manifest.json"

if command -v jq > /dev/null; then
  jq -e --arg v "$version" '.version == $v and (.targets | length) == 7' "$out/manifest.json" > /dev/null ||
    fail "manifest.json is not what this script meant to write"
fi
echo "Wrote $out/manifest.json, $out/SHA256SUMS and ${#entries[@]} gzipped binaries"
