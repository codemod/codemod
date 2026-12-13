#!/usr/bin/env bash
set -u
cd /home/user/codemod
for pair in rvc:perf/rvc-on-base fileids:21adea8b0 callers:e9ae5e06f jssgexec:4d0460275; do
  label=${pair%%:*}; sha=${pair#*:}
  git checkout -q --detach $sha || { echo "checkout fail $label"; continue; }
  echo "== $label $sha $(date -u +%T)"
  if cargo build --release --locked -p codemod > /home/user/logs/build-$label.log 2>&1; then
    cp target/release/codemod /home/user/bins/$label; echo "ok $label $(date -u +%T)"
  else echo "FAIL $label"; tail -20 /home/user/logs/build-$label.log; fi
done
git checkout -q --detach 06c07e503
