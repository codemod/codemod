#!/usr/bin/env bash
# The npm dist-tag a CLI version publishes under. Prints `version=...` and
# `npm_tag=...` (for $GITHUB_OUTPUT). Anything it does not route exits 1,
# saying why: nothing falls through to another tag.
#
#   NPM_LATEST=2.1.0 release-route.sh 2.1.1
#
# NPM_LATEST is the version npm's latest tag points to now.
#
# Routes (see RELEASING.md):
#   2.x and later, stable, not older than NPM_LATEST  -> latest
#   2.x and later, stable, older than NPM_LATEST      -> maintenance-<major>.<minor>
#   2.x and later, prerelease                         -> alpha
#   1.18.x patch                                      -> v1
#   1.18.x prerelease                                 -> alpha
# A stable version may move latest by at most one major or minor, so a typo such
# as 3.2.4 for 2.2.4 is refused.
set -euo pipefail

fail() {
  echo "::error::$*" >&2
  exit 1
}

[[ $# -eq 1 ]] || fail "usage: NPM_LATEST=<version> release-route.sh <version>"
version="$1"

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
      IFS=. read -r now_major now_minor _ <<<"$current_core"
      if ! ((major == now_major && minor <= now_minor + 1 || major == now_major + 1 && minor == 0 && patch == 0)); then
        fail "codemod $version skips versions: latest is $current"
      fi
      npm_tag=latest
    fi
  fi
elif ((major == 1 && minor == 18)); then
  if [[ -n "$prerelease" ]]; then npm_tag=alpha; else npm_tag=v1; fi
else
  fail "codemod $version is not released by this workflow: it publishes 2.x and later, and 1.18.x patches"
fi

printf 'version=%s\nnpm_tag=%s\n' "$version" "$npm_tag"
