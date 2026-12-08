#!/usr/bin/env bash
# The version Cargo Release publishes and the npm dist-tag it publishes it
# under, for a release tag or a manual dispatch. Prints `version=...` and
# `npm_tag=...` (for $GITHUB_OUTPUT). Anything it does not route exits 1,
# saying why: nothing falls through to another tag.
#
#   NPM_LATEST=2.1.0 release-route.sh tag codemod-cli@2.1.1
#   NPM_LATEST=2.1.0 release-route.sh dispatch 2.1.1 latest
#
# NPM_LATEST is the version npm's latest tag points to now.
#
# Routes (see RELEASING.md):
#   2.x and later, stable, not older than NPM_LATEST  -> latest
#   2.x and later, stable, older than NPM_LATEST      -> maintenance-<major>.<minor>
#   2.x and later, prerelease                         -> alpha
#   1.18.x patch                                      -> v1
#   1.18.x prerelease                                 -> alpha
# A dispatch names the tag it expects; it must be the route's, except that a
# stable dispatch under latest may land on its maintenance tag. Nothing that
# is a prerelease, 1.x, or older than the current latest publishes under latest.
set -euo pipefail

fail() {
  echo "::error::$*" >&2
  exit 1
}

usage="usage: NPM_LATEST=<version> release-route.sh tag codemod-cli@<version> | release-route.sh dispatch <version> <dist-tag>"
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
patch="${BASH_REMATCH[3]}"
[[ ${#major} -le 4 && ${#minor} -le 4 && ${#patch} -le 6 ]] || fail "Not a release version: $version"

# Prints "lt", "eq" or "gt" comparing two stable major.minor.patch versions.
compare_core() {
  local -a a b
  IFS=. read -r -a a <<<"$1"
  IFS=. read -r -a b <<<"$2"
  for i in 0 1 2; do
    if ((10#${a[i]} < 10#${b[i]})); then echo lt; return; fi
    if ((10#${a[i]} > 10#${b[i]})); then echo gt; return; fi
  done
  echo eq
}

if ((major >= 2)); then
  if [[ -n "$prerelease" ]]; then
    npm_tag=alpha
  else
    current="${NPM_LATEST:-}"
    [[ "$current" =~ $semver ]] || fail "NPM_LATEST must be the version npm's latest tag points to, got '${current}'"
    current_core="${BASH_REMATCH[1]}.${BASH_REMATCH[2]}.${BASH_REMATCH[3]}"
    if [[ "$(compare_core "$major.$minor.$patch" "$current_core")" == lt ]]; then
      npm_tag="maintenance-$major.$minor"
    else
      npm_tag=latest
    fi
  fi
elif ((major == 1 && minor == 18)); then
  if [[ -n "$prerelease" ]]; then npm_tag=alpha; else npm_tag=v1; fi
else
  fail "codemod $version is not released by this workflow: it publishes 2.x and later, and 1.18.x patches"
fi

if [[ -n "$requested" && "$requested" != "$npm_tag" ]]; then
  case "$requested" in
    latest)
      if [[ "$npm_tag" == maintenance-* ]]; then
        echo "::notice::codemod $version is older than latest ($NPM_LATEST), so it publishes under $npm_tag" >&2
      else
        fail "codemod $version is not published under latest: it publishes under $npm_tag"
      fi
      ;;
    alpha | v1)
      fail "codemod $version is published under $npm_tag, not $requested"
      ;;
    *)
      fail "Unknown npm tag: $requested"
      ;;
  esac
fi

printf 'version=%s\nnpm_tag=%s\n' "$version" "$npm_tag"
