#!/usr/bin/env bash
set -u
while pgrep -f 'rtime.py' >/dev/null; do sleep 15; done
cd /home/user/codemod
git checkout -q --detach origin/dev/2.2.2-perf-simplify
echo "== simplify $(git rev-parse --short HEAD) $(date -u +%T)"
if cargo build --release --locked -p codemod > /home/user/logs/build-simplify.log 2>&1; then
  cp target/release/codemod /home/user/bins/simplify; echo "ok simplify $(date -u +%T)"
else echo "FAIL simplify"; tail -20 /home/user/logs/build-simplify.log; fi
git checkout -q --detach 06c07e503
rm -f /home/user/bench/PAUSE
