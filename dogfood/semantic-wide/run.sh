#!/bin/bash
# usage: run.sh <repo> [target-subdir]   (spec: specs/<repo>.json, target: targets/<dir>)
repo=$1; tgt=/home/user/wide/targets/${2:-$repo}
C=${CODEMOD_BIN:-/home/user/wide/codemod-81d2c95}
L=${LOGDIR:-/home/user/wide/logs}/$repo.log
spec=$(python3 -c "import json,sys;print(json.dumps(json.load(open(sys.argv[1]))))" /home/user/wide/specs/$repo.json)
{
  echo "# $(date -u +%FT%TZ) $($C --version) target=$tgt commit=$(git -C $tgt rev-parse HEAD 2>/dev/null)"
  echo "# cmd: codemod workflow run -w src/workflow.ts -t $tgt --param spec=@specs/$repo.json --no-interactive --allow-dirty --disable-analytics"
} > $L
cd /home/user/wide/probe
start=$(date +%s.%N)
timeout 1800 $C workflow run -w src/workflow.ts -t $tgt --param "spec=$spec" --no-interactive --allow-dirty --disable-analytics >> $L 2>&1
rc=$?
echo "# WALL $(echo "$(date +%s.%N) - $start" | bc) s  EXIT $rc" >> $L
tail -1 $L
