#!/usr/bin/env bash
# The version Cargo Release publishes and the npm dist-tag it publishes it
# under, for a release tag or a manual dispatch. Prints `version=...` and
# `npm_tag=...` (for $GITHUB_OUTPUT). Anything it does not route exits 1,
# saying why: nothing falls through to another tag.
#
#   release-route.sh tag codemod-cli@2.0.1
#   release-route.sh dispatch 2.0.1 next
#
# Routes (see RELEASING.md):
#   2.x and later, stable      -> next   (moved to latest with npm dist-tag after the soak)
#   2.x and later, prerelease  -> alpha
#   1.18.x patch               -> v1
#   1.18.x prerelease          -> alpha
# A dispatch names the tag it expects; it must be the route's. Cargo Release
# never publishes under latest.
set -euo pipefail

fail() {
  echo "::error::$*" >&2
  exit 1
}

usage="usage: release-route.sh tag codemod-cli@<version> | release-route.sh dispatch <version> <dist-tag>"
mode="${1:-}"
case "$mode" in
  tag)
    [[ $# -eq 2 ]] || fail "$usage"
    [[ "$2" == codemod-cli@* ]] || fail "Not a release tag: $2"
    version="${2#codemod-cli@}"
    requested=""
    ;;
  dispatch)
    [[ $# -eq 3 ]] || fail "$usage"
    version="$2"
    requested="$3"
    [[ -n "$requested" ]] || fail "Select the npm tag to publish under"
    ;;
  *)
    fail "$usage"
    ;;
esac

semver='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z]+(\.[0-9A-Za-z]+)*)?$'
[[ "$version" =~ $semver ]] || fail "Not a release version: $version"
major="${BASH_REMATCH[1]}"
minor="${BASH_REMATCH[2]}"
prerelease="${BASH_REMATCH[4]}"
[[ ${#major} -le 4 && ${#minor} -le 4 ]] || fail "Not a release version: $version"

if ((major >= 2)); then
  if [[ -n "$prerelease" ]]; then npm_tag=alpha; else npm_tag=next; fi
elif ((major == 1 && minor == 18)); then
  if [[ -n "$prerelease" ]]; then npm_tag=alpha; else npm_tag=v1; fi
else
  fail "codemod $version is not released by this workflow: it publishes 2.x and later, and 1.18.x patches"
fi

if [[ -n "$requested" && "$requested" != "$npm_tag" ]]; then
  case "$requested" in
    latest)
      fail "codemod $version is not published under latest: publish it under $npm_tag, then move latest with npm dist-tag after the soak (RELEASING.md)"
      ;;
    alpha | next | v1)
      fail "codemod $version is published under $npm_tag, not $requested"
      ;;
    *)
      fail "Unknown npm tag: $requested"
      ;;
  esac
fi

printf 'version=%s\nnpm_tag=%s\n' "$version" "$npm_tag"
