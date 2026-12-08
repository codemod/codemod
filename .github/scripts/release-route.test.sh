#!/usr/bin/env bash
# Checks release-route.sh: every route, and refusals for everything else.
# Local logic only: no network, no npm, no git.
#   bash .github/scripts/release-route.test.sh
set -uo pipefail
route="$(dirname "$0")/release-route.sh"
failures=0
errfile="$(mktemp)"
trap 'rm -f "$errfile"' EXIT
# npm's latest tag, as the workflow reads it before routing.
export NPM_LATEST=2.1.0

expect() {
  local want="$1"
  shift
  local out err status
  # stdout is the route, as the workflow captures it; stderr carries notices and errors.
  out="$(bash "$route" "$@" 2>"$errfile")"
  status=$?
  err="$(<"$errfile")"
  if [[ "$want" == refuse ]]; then
    if [[ $status -ne 0 && "$err" == *"::error::"* && "$out" != *npm_tag=* ]]; then
      echo "ok   refuse  $*"
    else
      echo "FAIL refuse  $*: exit $status, $out"
      failures=$((failures + 1))
    fi
  else
    local version="${want%%:*}" tag="${want#*:}"
    if [[ $status -eq 0 && "$out" == "version=$version"$'\n'"npm_tag=$tag" ]]; then
      echo "ok   $tag $*"
    else
      echo "FAIL $want $*: exit $status, $out"
      failures=$((failures + 1))
    fi
  fi
}

# Tag pushes (codemod-cli@<version>, e.g. from Tag on Version Bump).
expect 2.1.0:latest tag codemod-cli@2.1.0
expect 2.1.1:latest tag codemod-cli@2.1.1
expect 2.2.0:latest tag codemod-cli@2.2.0
expect 3.0.0:latest tag codemod-cli@3.0.0
expect 2.0.0:maintenance-2.0 tag codemod-cli@2.0.0
expect 2.0.9:maintenance-2.0 tag codemod-cli@2.0.9
expect 2.0.0-rc.1:alpha tag codemod-cli@2.0.0-rc.1
expect 2.1.0-alpha.1:alpha tag codemod-cli@2.1.0-alpha.1
expect 2.0.0-alpha.12:alpha tag codemod-cli@2.0.0-alpha.12
expect 1.18.8:v1 tag codemod-cli@1.18.8
expect 1.18.8-rc.1:alpha tag codemod-cli@1.18.8-rc.1
expect refuse tag codemod-cli@1.17.9
expect refuse tag codemod-cli@1.19.0
expect refuse tag codemod-cli@0.9.0
expect refuse tag codemod-cli@latest
expect refuse tag codemod-cli@v2.0.0
expect refuse tag codemod-cli@2.0
expect refuse tag codemod-cli@02.0.0
expect refuse tag codemod-cli@2.0.0-
expect refuse tag codemod-cli@2.0.0-rc..1
expect refuse tag codemod-cli@2.0.0+build.1
expect refuse tag "codemod-cli@2.0.0 "
expect refuse tag codemod-cli@
expect refuse tag 2.0.0
expect refuse tag other@2.0.0
expect refuse tag
expect refuse tag codemod-cli@2.0.0 extra

# Manual dispatch (version, dist-tag).
expect 2.1.1:latest dispatch 2.1.1 latest
expect 2.2.0:latest dispatch 2.2.0 latest
expect 2.0.9:maintenance-2.0 dispatch 2.0.9 latest
expect 2.0.0-rc.1:alpha dispatch 2.0.0-rc.1 alpha
expect 2.1.0-alpha.1:alpha dispatch 2.1.0-alpha.1 alpha
expect 1.18.8:v1 dispatch 1.18.8 v1
expect refuse dispatch 2.1.1 next
expect refuse dispatch 2.0.0-rc.1 latest
expect refuse dispatch 2.1.0-alpha.1 latest
expect refuse dispatch 1.18.8 latest
expect refuse dispatch 2.1.1 alpha
expect refuse dispatch 2.1.1 v1
expect refuse dispatch 2.0.0-rc.1 next
expect refuse dispatch 2.1.0-alpha.1 next
expect refuse dispatch 1.18.8 next
expect refuse dispatch 1.18.8 alpha
expect refuse dispatch 2.0.1 beta
expect refuse dispatch 2.0.1 ""
expect refuse dispatch 2.0.1
expect refuse dispatch next 2.0.1
expect refuse dispatch "2.0.1;latest" latest
expect refuse dispatch 1.17.9 v1
expect refuse
expect refuse publish 2.0.1 latest

# Comparisons against npm's latest are numeric, and a stable release needs to know it.
NPM_LATEST=2.9.0 expect 2.10.0:latest tag codemod-cli@2.10.0
NPM_LATEST=2.10.0 expect 2.9.1:maintenance-2.9 tag codemod-cli@2.9.1
NPM_LATEST=1.18.7 expect 2.0.1:latest tag codemod-cli@2.0.1
NPM_LATEST=2.2.0-rc.1 expect 2.2.0:latest tag codemod-cli@2.2.0
NPM_LATEST='' expect refuse tag codemod-cli@2.1.1
NPM_LATEST=garbage expect refuse tag codemod-cli@2.1.1
NPM_LATEST='' expect 2.2.0-rc.1:alpha tag codemod-cli@2.2.0-rc.1

if [[ $failures -ne 0 ]]; then
  echo "$failures release routing check(s) failed"
  exit 1
fi
echo "all release routing checks passed"
